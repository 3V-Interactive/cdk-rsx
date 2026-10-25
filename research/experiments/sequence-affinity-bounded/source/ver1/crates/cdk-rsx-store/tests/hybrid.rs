//! Public contracts for one identity/transaction graph backed by two byte stores.
//! These counters measure requested bytes, not IC page faults or wall-clock speed.
mod support;
use cdk_rsx_store::codec::BoundedBytes;
use cdk_rsx_store::collections::{blob::Blob, cell::Cell, map::Map};
use cdk_rsx_store::storage::AllocationRole;
use cdk_rsx_store::{
    Error, HybridMemory, Memory, OwnerId, ResourceId, Result, Storage, Store, StoreId, StoreRead,
    StoreWrite, VecMemory,
};
use std::cell::Cell as Counter;
use std::rc::Rc;

const OWNER: OwnerId = OwnerId(710);
type Backing = HybridMemory<VecMemory, VecMemory>;

fn store() -> Store<Backing> {
    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new())).unwrap()
}

fn snapshot(store: Store<Backing>) -> Store<Backing> {
    let (retained, stable) = store.into_memory().into_parts();
    // Rebuild from independently saved byte images, with no transient router state.
    Store::open(HybridMemory::new(
        VecMemory::from_bytes(retained.into_bytes()),
        VecMemory::from_bytes(stable.into_bytes()),
    ))
    .unwrap()
}

#[derive(Default)]
struct Counts {
    reads: Counter<usize>,
    read_bytes: Counter<usize>,
    writes: Counter<usize>,
    grows: Counter<usize>,
}
impl Counts {
    fn reset(&self) {
        self.reads.set(0);
        self.read_bytes.set(0);
        self.writes.set(0);
        self.grows.set(0);
    }
    fn assert_untouched(&self) {
        assert_eq!(self.reads.get(), 0, "unexpected backing reads");
        assert_eq!(self.writes.get(), 0, "unexpected backing writes");
        assert_eq!(self.grows.get(), 0, "unexpected backing growth");
    }
}
struct CountedMemory {
    memory: VecMemory,
    counts: Rc<Counts>,
    fail_next_write: Rc<Counter<bool>>,
}
impl CountedMemory {
    fn new() -> (Self, Rc<Counts>) {
        let counts = Rc::new(Counts::default());
        (
            Self {
                memory: VecMemory::new(),
                counts: counts.clone(),
                fail_next_write: Rc::new(Counter::new(false)),
            },
            counts,
        )
    }
}
impl support::SnapshotMemory for CountedMemory {
    type Snapshot = VecMemory;
    fn checkpoint(&self) -> VecMemory {
        self.memory.clone()
    }
    fn restore(&self, saved: VecMemory) -> Self {
        Self {
            memory: saved,
            counts: self.counts.clone(),
            fail_next_write: self.fail_next_write.clone(),
        }
    }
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
        self.counts.grows.set(self.counts.grows.get() + 1);
        self.memory.grow_to(len)
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        self.counts.reads.set(self.counts.reads.get() + 1);
        self.counts
            .read_bytes
            .set(self.counts.read_bytes.get() + out.len());
        self.memory.read(offset, out)
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        self.counts.writes.set(self.counts.writes.get() + 1);
        if self.fail_next_write.replace(false) {
            return Err(Error::Capacity);
        }
        self.memory.write(offset, bytes)
    }
}

#[test]
fn format_and_open_require_one_matching_pair_without_silent_replacement() {
    for (retained, stable) in [
        (VecMemory::from_bytes(vec![0xa5; 4096]), VecMemory::new()),
        (VecMemory::new(), VecMemory::from_bytes(vec![0xa5; 4096])),
    ] {
        assert!(Store::format(HybridMemory::new(retained, stable)).is_err());
    }
    let first = store();
    let first_id = first.store_id();
    let (retained, stable) = first.into_memory().into_parts();
    let saved_retained = retained.clone();
    let saved_stable = stable.clone();
    assert!(Store::open(retained.clone()).is_err());
    let single = Store::format(VecMemory::new()).unwrap().into_memory();
    assert!(Store::open(HybridMemory::new(single, VecMemory::new())).is_err());
    assert!(Store::format(HybridMemory::new(retained.clone(), stable.clone())).is_err());
    assert!(Store::open(HybridMemory::new(retained.clone(), VecMemory::new())).is_err());
    assert!(Store::open(HybridMemory::new(VecMemory::new(), stable.clone())).is_err());
    let (_, foreign_stable) = store().into_memory().into_parts();
    assert!(matches!(
        Store::open(HybridMemory::new(retained, foreign_stable)),
        Err(Error::WrongStore)
    ));
    assert_eq!(
        Store::open(HybridMemory::new(saved_retained, saved_stable))
            .unwrap()
            .store_id(),
        first_id
    );
}

#[test]
fn retained_operations_do_not_consult_stable_storage_after_open() {
    let (retained, retained_counts) = CountedMemory::new();
    let (stable, stable_counts) = CountedMemory::new();
    let mut store = Store::format(HybridMemory::new(retained, stable)).unwrap();
    let (hot, cold) = store
        .write(OWNER, |tx| {
            let hot = Map::<u64, u64>::new(tx)?;
            let cold = tx.with_storage(Storage::Stable, Map::<u64, u64>::new)?;
            hot.put(tx, 7, 10)?;
            cold.put(tx, 7, 20)?;
            Ok((hot, cold))
        })
        .unwrap();
    let mut store = Store::open(store.into_memory()).unwrap();
    stable_counts.reset();
    retained_counts.reset();
    assert_eq!(store.read(OWNER, |read| hot.get(read, &7)), Ok(Some(10)));
    store.write(OWNER, |tx| hot.put(tx, 7, 11)).unwrap();
    // Splits, payload allocations and free lists must also remain in the saved tier.
    for key in 0..72 {
        store.write(OWNER, |tx| hot.put(tx, key, key * 3)).unwrap();
    }
    stable_counts.assert_untouched();
    assert!(retained_counts.reads.get() > 0);
    assert!(retained_counts.writes.get() > 0);
    assert_eq!(store.read(OWNER, |read| cold.get(read, &7)), Ok(Some(20)));
    assert!(stable_counts.reads.get() > 0);
}

#[test]
fn physical_payloads_and_later_allocations_follow_the_saved_resource_placement() {
    type Value = BoundedBytes<8192>;
    let mut store = store();
    let retained_tag = vec![0x93; 1021];
    let stable_tag = vec![0x6b; 2039];
    let (hot, cold) = store
        .write(OWNER, |tx| {
            let hot = Cell::new(tx, Value::new(vec![1])?)?;
            let cold =
                tx.with_storage(Storage::Stable, |tx| Cell::new(tx, Value::new(vec![2])?))?;
            Ok((hot, cold))
        })
        .unwrap();
    store = snapshot(store);
    store
        .write(OWNER, |tx| {
            // Opposite ambient defaults must not move an existing object's bytes.
            tx.with_storage(Storage::Stable, |tx| {
                hot.set(tx, Value::new(retained_tag.clone())?)
            })?;
            cold.set(tx, Value::new(stable_tag.clone())?)
        })
        .unwrap();
    store
        .read(OWNER, |read| {
            assert_eq!(read.storage(hot.resource())?, Storage::Retained);
            assert_eq!(read.storage(cold.resource())?, Storage::Stable);
            assert_eq!(hot.get(read)?.as_slice(), retained_tag);
            assert_eq!(cold.get(read)?.as_slice(), stable_tag);
            Ok(())
        })
        .unwrap();
    let memory = store.memory();
    let contains = |bytes: &[u8], tag: &[u8]| bytes.windows(tag.len()).any(|part| part == tag);
    assert!(contains(memory.retained().as_bytes(), &retained_tag));
    assert!(!contains(memory.stable().as_bytes(), &retained_tag));
    assert!(contains(memory.stable().as_bytes(), &stable_tag));
    assert!(!contains(memory.retained().as_bytes(), &stable_tag));
}

#[test]
fn trapped_error_restores_both_stores_after_growth_and_descriptor_expansion() {
    type Large = BoundedBytes<{ 256 * 1024 }>;
    let mut store = store();
    let (hot, cold) = store
        .write(OWNER, |tx| {
            Ok((
                Cell::new(tx, Large::new(vec![1; 32])?)?,
                tx.with_storage(Storage::Stable, |tx| {
                    Cell::new(tx, Large::new(vec![2; 32])?)
                })?,
            ))
        })
        .unwrap();
    let before = store.stats().unwrap();
    let mut escaped = Vec::new();
    let failed: Result<()> = support::write(&mut store, OWNER, |tx| {
        hot.set(tx, Large::new(vec![3; 256 * 1024])?)?;
        cold.set(tx, Large::new(vec![4; 256 * 1024])?)?;
        // Force descriptor-page expansion and multiple new stable allocator extents.
        for n in 0..140 {
            let tier = if n % 2 == 0 {
                Storage::Stable
            } else {
                Storage::Retained
            };
            let cell = tx.with_storage(tier, |tx| Cell::new(tx, n as u64))?;
            escaped.push(cell.resource());
        }
        for _ in 0..8 {
            tx.with_storage(Storage::Stable, |tx| {
                Cell::new(tx, Large::new(vec![9; 256 * 1024])?)
            })?;
        }
        Err(Error::InvalidInput("cancel changes to both arenas"))
    });
    assert_eq!(
        failed,
        Err(Error::InvalidInput("cancel changes to both arenas"))
    );
    assert_eq!(store.stats().unwrap(), before);
    store = snapshot(store);
    assert_eq!(store.stats().unwrap(), before);
    store
        .read(OWNER, |read| {
            assert_eq!(hot.get(read)?.as_slice(), [1; 32]);
            assert_eq!(cold.get(read)?.as_slice(), [2; 32]);
            for id in &escaped {
                assert!(read.meta(*id).is_err());
            }
            Ok(())
        })
        .unwrap();
    let replacement = store
        .write(OWNER, |tx| {
            tx.with_storage(Storage::Stable, |tx| {
                Cell::new(tx, Large::new(vec![7; 256 * 1024])?)
            })
        })
        .unwrap();
    assert_eq!(
        store
            .read(OWNER, |read| replacement.get(read))
            .unwrap()
            .len(),
        256 * 1024
    );
}

#[test]
fn caught_cross_tier_cycle_failure_aborts_successful_writes_to_both_stores() {
    let mut store = store();
    let (a, b, marker_hot, marker_cold) = store
        .write(OWNER, |tx| {
            let a = Cell::<Option<ResourceId>>::new(tx, None)?;
            let b = tx.with_storage(Storage::Stable, |tx| Cell::new(tx, Some(a.resource())))?;
            let marker_hot = Cell::new(tx, 10u64)?;
            let marker_cold = tx.with_storage(Storage::Stable, |tx| Cell::new(tx, 20u64))?;
            Ok((a, b, marker_hot, marker_cold))
        })
        .unwrap();
    assert!(
        support::write(&mut store, OWNER, |tx| {
            marker_hot.set(tx, 100)?;
            marker_cold.set(tx, 200)?;
            assert!(a.set(tx, Some(b.resource())).is_err());
            Ok(())
        })
        .is_err()
    );
    let store = snapshot(store);
    store
        .read(OWNER, |read| {
            assert_eq!(a.get(read)?, None);
            assert_eq!(b.get(read)?, Some(a.resource()));
            assert_eq!(marker_hot.get(read)?, 10);
            assert_eq!(marker_cold.get(read)?, 20);
            assert_eq!(read.inbound_refs(a.resource())?, 1);
            assert_eq!(read.inbound_refs(b.resource())?, 0);
            Ok(())
        })
        .unwrap();
}

#[test]
fn native_host_unwind_restores_both_stores() {
    let mut store = store();
    let (hot, cold) = store
        .write(OWNER, |tx| {
            Ok((
                Cell::new(tx, 10u64)?,
                tx.with_storage(Storage::Stable, |tx| Cell::new(tx, 20u64))?,
            ))
        })
        .unwrap();
    let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _: Result<()> = support::write(&mut store, OWNER, |tx| {
            hot.set(tx, 100)?;
            cold.set(tx, 200)?;
            panic!("abort a mixed-store command");
        });
    }));
    assert!(unwound.is_err());
    let store = snapshot(store);
    assert_eq!(store.read(OWNER, |read| hot.get(read)), Ok(10));
    assert_eq!(store.read(OWNER, |read| cold.get(read)), Ok(20));
}

#[test]
fn cross_tier_pins_and_bounded_retirement_do_not_delete_referenced_children() {
    for parent_storage in [Storage::Retained, Storage::Stable] {
        let child_storage = if parent_storage == Storage::Retained {
            Storage::Stable
        } else {
            Storage::Retained
        };
        let mut store = store();
        let (parent, child) = store
            .write(OWNER, |tx| {
                let child = tx.with_storage(child_storage, |tx| Cell::new(tx, 81u64))?;
                let parent = tx.with_storage(parent_storage, Map::<u64, Cell<u64>>::new)?;
                parent.put(tx, 1, child)?;
                parent.put(tx, 2, child)?;
                Ok((parent, child))
            })
            .unwrap();
        assert_eq!(
            support::write(&mut store, OWNER, |tx| child.retire(tx)),
            Err(Error::Busy)
        );
        store.write(OWNER, |tx| parent.remove(tx, &1)).unwrap();
        store = snapshot(store);
        assert_eq!(
            store.read(OWNER, |read| read.inbound_refs(child.resource())),
            Ok(1)
        );
        assert_eq!(
            support::write(&mut store, OWNER, |tx| child.retire(tx)),
            Err(Error::Busy)
        );
        store.write(OWNER, |tx| tx.retire(parent.id())).unwrap();
        for _ in 0..128 {
            store = snapshot(store);
            let work = store.write(OWNER, |tx| tx.reclaim_step(1)).unwrap();
            assert!(work <= 1);
            if store.stats().unwrap().retired_resources == 0 {
                break;
            }
        }
        assert_eq!(store.stats().unwrap().retired_resources, 0);
        assert_eq!(store.read(OWNER, |read| child.get(read)), Ok(81));
        assert_eq!(
            store.read(OWNER, |read| read.inbound_refs(child.resource())),
            Ok(0)
        );
        store.write(OWNER, |tx| child.retire(tx)).unwrap();
        for _ in 0..32 {
            assert!(store.write(OWNER, |tx| tx.reclaim_step(1)).unwrap() <= 1);
            if store.stats().unwrap().retired_resources == 0 {
                break;
            }
        }
        assert_eq!(store.stats().unwrap().live_resources, 0);
        assert_eq!(store.stats().unwrap().retired_resources, 0);
    }
}

#[test]
fn foreign_and_stale_handles_cannot_alias_resources_in_either_store() {
    let mut left = store();
    let mut right = store();
    let foreign = left
        .write(OWNER, |tx| {
            tx.with_storage(Storage::Stable, |tx| Cell::new(tx, 77u64))
        })
        .unwrap();
    let local = right.write(OWNER, |tx| Cell::new(tx, 33u64)).unwrap();
    assert_eq!(
        right.read(OWNER, |read| foreign.get(read)),
        Err(Error::WrongStore)
    );
    assert_eq!(
        support::write(&mut right, OWNER, |tx| Cell::new(tx, foreign)),
        Err(Error::WrongStore)
    );
    assert_eq!(right.read(OWNER, |read| local.get(read)), Ok(33));
    left.write(OWNER, |tx| foreign.retire(tx)).unwrap();
    for _ in 0..32 {
        assert!(left.write(OWNER, |tx| tx.reclaim_step(1)).unwrap() <= 1);
        if left.stats().unwrap().retired_resources == 0 {
            break;
        }
    }
    assert_eq!(left.stats().unwrap().retired_resources, 0);
    let replacement = left.write(OWNER, |tx| Cell::new(tx, 99u64)).unwrap();
    assert_ne!(foreign.resource(), replacement.resource());
    let left = snapshot(left);
    assert!(left.read(OWNER, |read| foreign.get(read)).is_err());
    assert_eq!(left.read(OWNER, |read| replacement.get(read)), Ok(99));
}

#[test]
fn allocation_groups_and_foreign_blocks_never_cross_resource_storage() {
    let mut store = store();
    let (hot, hot_block, cold, cold_group, cold_block) = store
        .write(OWNER, |tx| {
            let hot = tx.create(900, 1)?;
            let hot_block = tx.alloc(hot, 64)?;
            tx.write_block(hot, hot_block, 0, b"retained block")?;
            let cold = tx.with_storage(Storage::Stable, |tx| tx.create(900, 1))?;
            let cold_group = tx.new_group(cold, AllocationRole::Payload)?;
            let cold_block = tx.alloc_in(cold, cold_group, 64)?;
            tx.write_block(cold, cold_block, 0, b"stable block!!")?;
            Ok((hot, hot_block, cold, cold_group, cold_block))
        })
        .unwrap();
    assert!(
        store
            .read(OWNER, |read| read.block_len(hot, cold_block))
            .is_err()
    );
    assert!(
        store
            .read(OWNER, |read| read.block_len(cold, hot_block))
            .is_err()
    );
    assert!(
        support::write(&mut store, OWNER, |tx| {
            tx.write_block(hot, hot_block, 0, b"overwritten!!!")?;
            tx.write_block(cold, hot_block, 0, b"crossed stores")
        })
        .is_err()
    );
    store = snapshot(store);
    let mut current = cold_block;
    for n in 0..4 {
        current = store
            .write(OWNER, |tx| {
                tx.free(cold, current)?;
                assert!(tx.trim_group(cold, cold_group, 1)? <= 1);
                let block = tx.alloc_in(cold, cold_group, 2048)?;
                tx.write_block(cold, block, 0, &vec![0x90 + n; 2048])?;
                Ok(block)
            })
            .unwrap();
        store = snapshot(store);
        assert!(
            store
                .read(OWNER, |read| read.block_len(hot, current))
                .is_err()
        );
        store
            .read(OWNER, |read| {
                let mut hot_value = [0; 14];
                read.read_block(hot, hot_block, 0, &mut hot_value)?;
                assert_eq!(&hot_value, b"retained block");
                let mut cold_value = [0; 2048];
                read.read_block(cold, current, 0, &mut cold_value)?;
                assert_eq!(cold_value, [0x90 + n; 2048]);
                assert_eq!(read.storage(cold)?, Storage::Stable);
                Ok(())
            })
            .unwrap();
    }
}

#[test]
fn retained_key_searches_skip_stable_blob_payloads_and_selected_reads_are_bounded() {
    let (retained, _) = CountedMemory::new();
    let (stable, stable_counts) = CountedMemory::new();
    let mut store = Store::format(HybridMemory::new(retained, stable)).unwrap();
    let map = store.write(OWNER, |tx| Map::<u64, Blob>::new(tx)).unwrap();
    for key in 0..40 {
        store
            .write(OWNER, |tx| {
                let blob =
                    tx.with_storage(Storage::Stable, |tx| Blob::new(tx, &vec![key as u8; 32768]))?;
                map.put(tx, key, blob)
            })
            .unwrap();
    }
    let store = Store::open(store.into_memory()).unwrap();
    stable_counts.reset();
    store
        .read(OWNER, |read| {
            assert!(map.contains_key(read, &21)?);
            assert!(!map.contains_key(read, &99)?);
            assert_eq!(
                map.keys(
                    read,
                    std::ops::Bound::Included(&18),
                    std::ops::Bound::Included(&22),
                    5
                )?,
                vec![18, 19, 20, 21, 22]
            );
            Ok(())
        })
        .unwrap();
    stable_counts.assert_untouched();
    let selected = store
        .read(OWNER, |read| map.get(read, &21))
        .unwrap()
        .unwrap();
    stable_counts.assert_untouched();
    let mut bytes = [0; 16];
    assert_eq!(
        store.read(OWNER, |read| selected.read_range(read, 1234, &mut bytes)),
        Ok(16)
    );
    assert_eq!(bytes, [21; 16]);
    assert!(stable_counts.reads.get() > 0);
    assert!(
        stable_counts.read_bytes.get() < 8192,
        "reading 16 selected bytes must not fetch an entire 32KiB blob"
    );
}

#[test]
fn a_failed_backend_write_rolls_back_prior_successful_changes_in_both_stores() {
    for failing_storage in [Storage::Retained, Storage::Stable] {
        let (retained, _) = CountedMemory::new();
        let (stable, _) = CountedMemory::new();
        let mut store = Store::format(HybridMemory::new(retained, stable)).unwrap();
        let (hot, cold) = store
            .write(OWNER, |tx| {
                Ok((
                    Cell::new(tx, 10u64)?,
                    tx.with_storage(Storage::Stable, |tx| Cell::new(tx, 20u64))?,
                ))
            })
            .unwrap();
        let fail = match failing_storage {
            Storage::Retained => store.memory().retained().fail_next_write.clone(),
            Storage::Stable => store.memory().stable().fail_next_write.clone(),
        };
        let failed = support::write(&mut store, OWNER, |tx| {
            hot.set(tx, 100)?;
            cold.set(tx, 200)?;
            fail.set(true);
            let _ignored = match failing_storage {
                Storage::Retained => hot.set(tx, 300),
                Storage::Stable => cold.set(tx, 400),
            };
            // Catching the backend error cannot commit earlier changes.
            Ok(())
        });
        assert_eq!(failed, Err(Error::Capacity));
        assert!(!fail.get(), "the chosen backing actually rejected a write");
        let store = Store::open(store.into_memory()).unwrap();
        assert_eq!(store.read(OWNER, |read| hot.get(read)), Ok(10));
        assert_eq!(store.read(OWNER, |read| cold.get(read)), Ok(20));
    }
}

#[test]
fn disposal_finalization_failure_aborts_after_the_write_body_succeeded() {
    let (retained, _) = CountedMemory::new();
    let (stable, _) = CountedMemory::new();
    let mut store = Store::format(HybridMemory::new(retained, stable)).unwrap();
    let (hot, cold, disposable) = store
        .write(OWNER, |tx| {
            Ok((
                Cell::new(tx, 10u64)?,
                tx.with_storage(Storage::Stable, |tx| Cell::new(tx, 20u64))?,
                Cell::new(tx, 30u64)?,
            ))
        })
        .unwrap();
    let retained_before = store.memory().retained().memory.as_bytes().to_vec();
    let stable_before = store.memory().stable().memory.as_bytes().to_vec();
    let fail = store.memory().retained().fail_next_write.clone();
    let mut completed_body = false;
    let result = support::write(&mut store, OWNER, |tx| {
        hot.set(tx, 100)?;
        cold.set(tx, 200)?;
        tx.dispose(disposable.resource())?;
        completed_body = true;
        fail.set(true);
        Ok(())
    });
    assert!(completed_body);
    assert!(!fail.get());
    assert_eq!(result, Err(Error::Capacity));
    assert_eq!(store.memory().retained().memory.as_bytes(), retained_before);
    assert_eq!(store.memory().stable().memory.as_bytes(), stable_before);
    assert_eq!(store.read(OWNER, |read| disposable.get(read)), Ok(30));
}
