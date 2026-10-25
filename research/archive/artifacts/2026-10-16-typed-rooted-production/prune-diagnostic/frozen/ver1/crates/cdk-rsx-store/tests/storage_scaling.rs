//! Scaling and lifecycle contracts for the persistent metadata indexes.
//!
//! Read counters measure requested bytes, not IC page faults or elapsed time.
mod support;
use cdk_rsx_store::{
    Error, HybridMemory, Memory, OwnerId, ResourceId, Result, Storage, Store, StoreId, StoreRead,
    StoreWrite, VecMemory,
};
use std::cell::Cell;
use std::rc::Rc;

const OWNER: OwnerId = OwnerId(810);
const OTHER: OwnerId = OwnerId(811);

#[derive(Default)]
struct Reads {
    calls: Cell<u64>,
    bytes: Cell<u64>,
}

impl Reads {
    fn reset(&self) {
        self.calls.set(0);
        self.bytes.set(0);
    }

    fn snapshot(&self) -> (u64, u64) {
        (self.calls.get(), self.bytes.get())
    }
}

struct CountedMemory {
    memory: VecMemory,
    reads: Rc<Reads>,
}

impl Memory for CountedMemory {
    fn fresh_store_id(&self) -> Result<StoreId> {
        self.memory.fresh_store_id()
    }

    fn expected_store_id(&self) -> Option<StoreId> {
        self.memory.expected_store_id()
    }

    fn len(&self) -> u64 {
        self.memory.len()
    }

    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.memory.grow_to(len)
    }

    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        self.reads.calls.set(self.reads.calls.get() + 1);
        self.reads
            .bytes
            .set(self.reads.bytes.get() + out.len() as u64);
        self.memory.read(offset, out)
    }

    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        self.memory.write(offset, bytes)
    }
}

fn reopen_counted(
    store: Store<CountedMemory>,
    reads: &Reads,
) -> Result<(Store<CountedMemory>, (u64, u64))> {
    let memory = store.into_memory();
    reads.reset();
    let store = Store::open(memory)?;
    let count = reads.snapshot();
    Ok((store, count))
}

#[test]
fn opening_does_not_scan_seventy_thousand_resources_or_retirement_backlogs() -> Result<()> {
    let reads = Rc::new(Reads::default());
    let store = Store::format(CountedMemory {
        memory: VecMemory::new(),
        reads: reads.clone(),
    })?;
    let (mut store, empty_open) = reopen_counted(store, &reads)?;
    assert!(empty_open.0 > 0, "opening must check the persisted header");

    let mut resources = Vec::with_capacity(70_000);
    for _ in 0..280 {
        let batch = store.write(OWNER, |write| {
            (0..250)
                .map(|_| write.create(7, 1))
                .collect::<Result<Vec<_>>>()
        })?;
        resources.extend(batch);
    }
    assert_eq!(store.stats()?.live_resources, 70_000);
    let last = *resources.last().unwrap();
    assert!(last.slot() >= 65_536, "exercise the old directory limit");
    let (reopened, full_open) = reopen_counted(store, &reads)?;
    store = reopened;
    assert_eq!(full_open, empty_open);
    assert_eq!(store.find_resource(OWNER, 7, 1)?, Some(last));
    assert_eq!(store.read(OWNER, |read| read.meta(last))?.kind, 7);

    for batch in resources[..8192].chunks(128) {
        store.write(OWNER, |write| {
            for &id in batch {
                write.retire(id)?;
            }
            Ok(())
        })?;
    }
    assert_eq!(store.stats()?.retired_resources, 8192);
    let (reopened, retired_open) = reopen_counted(store, &reads)?;
    store = reopened;
    assert_eq!(retired_open, empty_open);
    assert_eq!(store.find_resource(OWNER, 7, 1)?, Some(last));
    assert_eq!(store.read(OWNER, |read| read.meta(last))?.schema, 1);

    // Raw resources have no allocations or edges: each step completes one.
    assert_eq!(store.write(OWNER, |write| write.reclaim_step(17))?, 17);
    assert_eq!(store.stats()?.retired_resources, 8192 - 17);
    let (store, reclaimed_open) = reopen_counted(store, &reads)?;
    assert_eq!(reclaimed_open, empty_open);
    assert_eq!(store.find_resource(OWNER, 7, 1)?, Some(last));
    assert_eq!(store.read(OWNER, |read| read.meta(last))?.kind, 7);
    Ok(())
}

#[test]
fn owner_kind_indexes_survive_unlink_rollback_reopen_and_slot_reuse() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    let (oldest, middle, newest, another_kind) = store.write(OWNER, |write| {
        Ok((
            write.create(7, 1)?,
            write.create(7, 1)?,
            write.create(7, 1)?,
            write.create(8, 2)?,
        ))
    })?;
    let other_owner = store.write(OTHER, |write| write.create(7, 3))?;
    assert_eq!(store.find_resource(OWNER, 7, 1)?, Some(newest));
    assert_eq!(
        store.find_resource(OWNER, 7, 99),
        Err(Error::SchemaMismatch)
    );

    store.write(OWNER, |write| write.retire(middle))?;
    store = Store::open(store.into_memory())?;
    assert_eq!(store.find_resource(OWNER, 7, 1)?, Some(newest));
    store.write(OWNER, |write| write.retire(newest))?;
    store = Store::open(store.into_memory())?;
    assert_eq!(store.find_resource(OWNER, 7, 1)?, Some(oldest));

    // Roll back both insertion of a new kind and removal of a kind's last head.
    assert_eq!(
        support::write(&mut store, OWNER, |write| {
            write.create(900, 1)?;
            write.retire(oldest)?;
            Err::<(), _>(Error::InvalidInput("abort index changes"))
        }),
        Err(Error::InvalidInput("abort index changes"))
    );
    store = Store::open(store.into_memory())?;
    assert_eq!(store.find_resource(OWNER, 900, 1)?, None);
    assert_eq!(store.find_resource(OWNER, 7, 1)?, Some(oldest));
    assert_eq!(store.find_resource(OWNER, 8, 2)?, Some(another_kind));
    assert_eq!(store.find_resource(OTHER, 7, 3)?, Some(other_owner));

    assert_eq!(store.write(OWNER, |write| write.reclaim_step(2))?, 2);
    let replacement = store.write(OWNER, |write| write.create(7, 1))?;
    assert!([middle.slot(), newest.slot()].contains(&replacement.slot()));
    assert_ne!(replacement.serial(), middle.serial());
    assert_ne!(replacement.serial(), newest.serial());
    store = Store::open(store.into_memory())?;
    assert_eq!(store.find_resource(OWNER, 7, 1)?, Some(replacement));
    for stale in [middle, newest] {
        assert_eq!(
            store.read(OWNER, |read| read.meta(stale)),
            Err(Error::StaleHandle)
        );
    }

    store.write(OWNER, |write| {
        write.retire(oldest)?;
        write.retire(replacement)
    })?;
    store = Store::open(store.into_memory())?;
    assert_eq!(store.find_resource(OWNER, 7, 1)?, None);
    assert_eq!(store.find_resource(OWNER, 8, 2)?, Some(another_kind));
    assert_eq!(store.find_resource(OTHER, 7, 3)?, Some(other_owner));
    Ok(())
}

type Hybrid = HybridMemory<VecMemory, VecMemory>;

fn hybrid() -> Result<Store<Hybrid>> {
    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))
}

fn drain_one_at_a_time(mut store: Store<Hybrid>) -> Result<Store<Hybrid>> {
    for _ in 0..256 {
        store = Store::open(store.into_memory())?;
        if store.stats()?.retired_resources == 0 {
            return Ok(store);
        }
        assert_eq!(store.write(OWNER, |write| write.reclaim_step(1))?, 1);
    }
    panic!("small graph reclamation did not terminate");
}

fn assert_active(store: &Store<Hybrid>, resource: ResourceId, inbound: u64) -> Result<()> {
    store.read(OWNER, |read| {
        read.meta(resource)?;
        assert_eq!(read.inbound_refs(resource)?, inbound);
        Ok(())
    })
}

#[test]
fn hybrid_disposal_keeps_shared_children_live_then_cascades_on_final_release() -> Result<()> {
    let mut store = hybrid()?;
    let (root, child, leaf, external) = store.write(OWNER, |write| {
        let root = write.create(71, 1)?;
        let child = write.with_storage(Storage::Stable, |write| write.create(72, 1))?;
        let leaf = write.create(73, 1)?;
        let external = write.create(74, 1)?;
        Ok((root, child, leaf, external))
    })?;
    // Persistent index nodes outlive their resource occupants. Distinguish them
    // from the payload and retention allocations that disposal must release.
    let metadata_blocks = store.stats()?.allocated_blocks;
    store.write(OWNER, |write| {
        for id in [root, child, leaf] {
            let block = write.alloc(id, 8)?;
            write.write_block(id, block, 0, &id.serial().to_le_bytes())?;
        }
        write.retain(root, child)?;
        write.retain(child, leaf)?;
        write.retain(external, child)?;
        Ok(())
    })?;
    store.read(OWNER, |read| {
        assert_eq!(read.storage(root)?, Storage::Retained);
        assert_eq!(read.storage(child)?, Storage::Stable);
        assert_eq!(read.storage(leaf)?, Storage::Retained);
        Ok(())
    })?;

    store.write(OWNER, |write| write.dispose(root))?;
    store = drain_one_at_a_time(store)?;
    assert_eq!(
        store.read(OWNER, |read| read.meta(root)),
        Err(Error::StaleHandle)
    );
    assert_active(&store, child, 1)?;
    assert_active(&store, leaf, 1)?;
    assert_eq!(store.stats()?.live_resources, 3);

    store.write(OWNER, |write| write.release(external, child))?;
    assert_eq!(
        store.read(OWNER, |read| read.meta(child)),
        Err(Error::Retired)
    );
    store = drain_one_at_a_time(store)?;
    for reclaimed in [root, child, leaf] {
        assert_eq!(
            store.read(OWNER, |read| read.meta(reclaimed)),
            Err(Error::StaleHandle)
        );
    }
    assert_active(&store, external, 0)?;
    assert_eq!(store.stats()?.live_resources, 1);
    assert_eq!(store.stats()?.allocated_blocks, metadata_blocks);
    Ok(())
}

#[test]
fn disposal_intent_survives_repeated_and_later_aliases_until_final_release() -> Result<()> {
    let mut store = hybrid()?;
    let (root, child, external) = store.write(OWNER, |write| {
        let root = write.create(71, 1)?;
        let child = write.with_storage(Storage::Stable, |write| write.create(72, 1))?;
        let external = write.create(74, 1)?;
        write.retain(root, child)?;
        write.retain(root, child)?;
        write.retain(external, child)?;
        Ok((root, child, external))
    })?;
    assert_active(&store, child, 3)?;
    store.write(OWNER, |write| write.dispose(root))?;
    store = drain_one_at_a_time(store)?;
    assert_active(&store, child, 1)?;

    // Disposal is deferred while pinned; an existing module can still acquire
    // another alias and use the child until all aliases have been released.
    let late_alias = store.write(OWNER, |write| {
        let late = write.create(74, 1)?;
        write.retain(late, child)?;
        write.retain(late, child)?;
        Ok(late)
    })?;
    store.write(OWNER, |write| write.release(external, child))?;
    store = Store::open(store.into_memory())?;
    assert_active(&store, child, 2)?;
    store.write(OWNER, |write| write.release(late_alias, child))?;
    assert_active(&store, child, 1)?;
    store.write(OWNER, |write| write.release(late_alias, child))?;
    assert_eq!(
        store.read(OWNER, |read| read.meta(child)),
        Err(Error::Retired)
    );
    store = drain_one_at_a_time(store)?;
    assert_eq!(
        store.read(OWNER, |read| read.meta(child)),
        Err(Error::StaleHandle)
    );
    assert_active(&store, external, 0)?;
    assert_active(&store, late_alias, 0)?;
    Ok(())
}

#[test]
fn rolled_back_disposal_does_not_turn_ordinary_release_into_collection() -> Result<()> {
    let mut store = hybrid()?;
    let (root, child) = store.write(OWNER, |write| {
        let root = write.create(71, 1)?;
        let child = write.with_storage(Storage::Stable, |write| write.create(72, 1))?;
        write.retain(root, child)?;
        Ok((root, child))
    })?;
    assert_eq!(
        support::write(&mut store, OWNER, |write| {
            write.dispose(child)?;
            Err::<(), _>(Error::InvalidInput("abort disposal"))
        }),
        Err(Error::InvalidInput("abort disposal"))
    );
    store = Store::open(store.into_memory())?;
    store.write(OWNER, |write| write.release(root, child))?;
    store = Store::open(store.into_memory())?;
    assert_active(&store, child, 0)?;
    assert_eq!(store.stats()?.retired_resources, 0);
    assert_eq!(store.write(OWNER, |write| write.reclaim_step(10))?, 0);
    assert_active(&store, root, 0)?;
    Ok(())
}

#[test]
fn partial_plain_retirement_cannot_be_reinterpreted_as_graph_disposal() -> Result<()> {
    let mut store = hybrid()?;
    let (root, child, leaf) = store.write(OWNER, |write| {
        let root = write.create(71, 1)?;
        let child = write.with_storage(Storage::Stable, |write| write.create(72, 1))?;
        let leaf = write.create(73, 1)?;
        write.retain(root, child)?;
        write.retain(child, leaf)?;
        Ok((root, child, leaf))
    })?;
    store.write(OWNER, |write| write.retire(root))?;
    assert_eq!(store.write(OWNER, |write| write.reclaim_step(1))?, 1);
    store = Store::open(store.into_memory())?;
    assert_eq!(
        store.read(OWNER, |read| read.meta(root)),
        Err(Error::Retired)
    );
    assert_active(&store, child, 0)?;
    assert_active(&store, leaf, 1)?;

    // The already removed edge cannot be recovered to discover its descendants.
    // Reject the policy change instead of promising incomplete disposal.
    let before = store.stats()?;
    assert_eq!(
        support::write(&mut store, OWNER, |write| write.dispose(root)),
        Err(Error::Retired)
    );
    assert_eq!(store.stats()?, before);
    store = drain_one_at_a_time(store)?;
    assert_active(&store, child, 0)?;
    assert_active(&store, leaf, 1)?;
    assert_eq!(store.stats()?.live_resources, 2);
    Ok(())
}

#[test]
fn removing_and_reattaching_a_disposable_map_value_in_one_command_preserves_it() -> Result<()> {
    use cdk_rsx_store::collections::{cell::Cell as PersistentCell, map::Map};

    let mut store = hybrid()?;
    let (map, child) = store.write(OWNER, |write| {
        let map = Map::<u64, PersistentCell<u64>>::new(write)?;
        let child = write.with_storage(Storage::Stable, |write| PersistentCell::new(write, 19))?;
        map.put(write, 1, child)?;
        write.dispose(child.resource())?;
        Ok((map, child))
    })?;
    store.write(OWNER, |write| {
        assert!(map.remove(write, &1)?);
        // Zero persistent pins is provisional until this command commits.
        assert_eq!(child.get(write)?, 19);
        map.put(write, 2, child)
    })?;
    store = Store::open(store.into_memory())?;
    assert_active(&store, child.resource(), 1)?;
    store.read(OWNER, |read| {
        assert!(map.get(read, &1)?.is_none());
        assert_eq!(map.get(read, &2)?.unwrap().get(read)?, 19);
        Ok(())
    })?;
    store.write(OWNER, |write| map.remove(write, &2))?;
    assert_eq!(
        store.read(OWNER, |read| child.get(read)),
        Err(Error::Retired)
    );
    Ok(())
}

#[test]
fn unrelated_allocations_preserve_checked_live_blocks() -> Result<()> {
    use cdk_rsx_store::storage::AllocationRole;
    for observed_storage in [Storage::Retained, Storage::Stable] {
        for allocation_storage in [Storage::Retained, Storage::Stable] {
            let reads = Rc::new(Reads::default());
            let counted = || CountedMemory {
                memory: VecMemory::new(),
                reads: reads.clone(),
            };
            let mut store = Store::format(HybridMemory::new(counted(), counted()))?;
            store.write(OWNER, |write| {
                let (observed, block) = write.with_storage(observed_storage, |write| {
                    let resource = write.create(41, 3)?;
                    Ok((resource, write.alloc(resource, 8)?))
                })?;
                let (other, group) = write.with_storage(allocation_storage, |write| {
                    let resource = write.create(42, 3)?;
                    Ok((
                        resource,
                        write.new_group(resource, AllocationRole::General)?,
                    ))
                })?;
                assert_eq!(write.block_len(observed, block)?, 8);
                for length in [8, 32768] {
                    write.alloc(other, length)?;
                    reads.reset();
                    assert_eq!(write.block_len(observed, block)?, 8);
                    assert_eq!(reads.snapshot(), (0, 0));
                    write.alloc_in(other, group, length)?;
                    reads.reset();
                    assert_eq!(write.block_len(observed, block)?, 8);
                    assert_eq!(reads.snapshot(), (0, 0));
                }
                Ok(())
            })?;
        }
    }
    Ok(())
}
