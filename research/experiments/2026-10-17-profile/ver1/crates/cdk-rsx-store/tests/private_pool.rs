//! Collection-private slots share physical allocations but retain resource ownership.
//! Unsafe calls below use only live slots allocated by the same resource; invalid
//! addresses are tested exclusively through the checked public block API.
mod support;

use cdk_rsx_store::storage::PrivateWrite;
use cdk_rsx_store::{
    BlockId, Error, HybridMemory, OwnerId, ResourceId, Result, Storage, Store, StoreRead,
    StoreWrite, VecMemory,
};

const OWNER: OwnerId = OwnerId(217);
const FOREIGN: OwnerId = OwnerId(218);
const TIERS: [Storage; 2] = [Storage::Retained, Storage::Stable];
type Backing = HybridMemory<VecMemory, VecMemory>;

fn store() -> Result<Store<Backing>> {
    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))
}

fn resource(store: &mut Store<Backing>, storage: Storage) -> Result<ResourceId> {
    store.write(OWNER, |tx| {
        tx.set_storage(storage)?;
        tx.create(93, 1)
    })
}

fn bytes(read: &impl StoreRead, resource: ResourceId, address: u64, len: usize) -> Result<Vec<u8>> {
    // All callers retain the live resource and the exact allocation address.
    read.meta(resource)?;
    let mut out = vec![0; len];
    unsafe { read.read_private_block(resource, address, 0, &mut out)? };
    Ok(out)
}

#[test]
fn slots_zero_reused_bytes_and_survive_reopen() -> Result<()> {
    for tier in TIERS {
        let mut store = store()?;
        let id = resource(&mut store, tier)?;
        let first = store.write(OWNER, |tx| tx.alloc_private(id, 71, b"prefix"))?;
        assert_eq!(
            store.read(OWNER, |read| bytes(read, id, first, 71))?,
            [b"prefix".as_slice(), &[0; 65]].concat()
        );
        store.write(OWNER, |tx| {
            unsafe {
                tx.write_private_blocks(
                    id,
                    &[PrivateWrite {
                        address: first,
                        offset: 0,
                        data: &[0xa5; 71],
                    }],
                    None,
                )?;
                tx.free_private_slot(id, first)?;
            }
            Ok(())
        })?;
        assert_eq!(store.stats()?.private_slots, 0);
        assert_eq!(store.stats()?.private_slot_bytes, 0);
        assert_eq!(store.stats()?.pool_reserved_bytes, 4096);
        store = Store::open(store.into_memory())?;
        // Both lengths belong to the same 72-byte stride class. The previous
        // allocation's bytes must not leak even when the requested length shrinks.
        let reused = store.write(OWNER, |tx| tx.alloc_private(id, 65, b"new"))?;
        assert_eq!(reused, first);
        assert_eq!(store.stats()?.private_slots, 1);
        assert_eq!(store.stats()?.private_slot_bytes, 72);
        assert_eq!(
            store.read(OWNER, |read| bytes(read, id, reused, 65))?,
            [b"new".as_slice(), &[0; 62]].concat()
        );
        store = Store::open(store.into_memory())?;
        assert_eq!(
            store.read(OWNER, |read| bytes(read, id, reused, 65))?,
            [b"new".as_slice(), &[0; 62]].concat()
        );
    }
    Ok(())
}

#[test]
fn overflowing_one_class_releases_extra_empty_slabs_and_reuses_capacity() -> Result<()> {
    for tier in TIERS {
        let mut store = store()?;
        let id = resource(&mut store, tier)?;
        let mut slots = Vec::new();
        let mut peak_capacity = None;
        for pass in 0..6 {
            slots.clear();
            store.write(OWNER, |tx| {
                for index in 0..150_u64 {
                    slots.push(tx.alloc_private(id, 64, &index.to_le_bytes())?);
                }
                Ok(())
            })?;
            let full = store.stats()?;
            assert_eq!(full.private_slots, 150);
            assert_eq!(full.private_slot_bytes, 150 * 64);
            assert_eq!(full.pool_reserved_bytes, 3 * 4096);
            if let Some((physical, logical)) = peak_capacity {
                assert_eq!(
                    (full.physical_bytes, full.logical_bytes),
                    (physical, logical)
                );
            } else {
                peak_capacity = Some((full.physical_bytes, full.logical_bytes));
            }
            store.read(OWNER, |read| {
                for (index, address) in slots.iter().copied().enumerate() {
                    assert_eq!(bytes(read, id, address, 8)?, (index as u64).to_le_bytes());
                }
                Ok(())
            })?;
            // Alternate removal order so the retained empty slab is not tied
            // to construction order or the most recently allocated slab.
            if pass % 2 == 0 {
                slots.reverse();
            }
            store.write(OWNER, |tx| {
                for address in slots.iter().copied() {
                    unsafe { tx.free_private_slot(id, address)? };
                }
                Ok(())
            })?;
            let empty = store.stats()?;
            assert_eq!(empty.private_slots, 0);
            assert_eq!(empty.private_slot_bytes, 0);
            assert_eq!(empty.pool_reserved_bytes, 4096);
            assert_eq!(full.allocated_blocks - empty.allocated_blocks, 2);
            assert_eq!(full.allocated_bytes - empty.allocated_bytes, 2 * 4096);
            store = Store::open(store.into_memory())?;
        }
    }
    Ok(())
}

#[test]
fn distinct_classes_and_tiers_keep_independent_slots() -> Result<()> {
    let mut store = store()?;
    let mut saved = Vec::new();
    for tier in TIERS {
        let id = resource(&mut store, tier)?;
        store.write(OWNER, |tx| {
            for (len, marker) in [(64, 0x11), (72, 0x22), (513, 0x33)] {
                let value = vec![marker; len];
                let address = tx.alloc_private(id, len as u64, &value)?;
                saved.push((id, address, value));
            }
            Ok(())
        })?;
    }
    let full = store.stats()?;
    assert_eq!(full.private_slots, 6);
    assert_eq!(full.private_slot_bytes, 2 * (64 + 72 + 520));
    assert_eq!(full.pool_reserved_bytes, 6 * 4096);
    store = Store::open(store.into_memory())?;
    store.read(OWNER, |read| {
        for (id, address, value) in &saved {
            assert_eq!(bytes(read, *id, *address, value.len())?, *value);
        }
        Ok(())
    })?;
    store.write(OWNER, |tx| {
        for (id, address, _) in &saved {
            tx.meta(*id)?;
            unsafe { tx.free_private_slot(*id, *address)? };
        }
        Ok(())
    })?;
    let empty = store.stats()?;
    assert_eq!(empty.private_slots, 0);
    assert_eq!(empty.private_slot_bytes, 0);
    assert_eq!(empty.pool_reserved_bytes, 6 * 4096);
    Ok(())
}

#[test]
fn retirement_reclaims_slots_and_pool_metadata_with_one_unit_budgets() -> Result<()> {
    for tier in TIERS {
        let mut store = store()?;
        let live = resource(&mut store, tier)?;
        let keep = store.write(OWNER, |tx| tx.alloc_private(live, 72, b"keep"))?;
        let before = store.stats()?;
        let retiring = resource(&mut store, tier)?;
        store.write(OWNER, |tx| {
            // Additional size classes interleave control allocations and slabs
            // on the owner's ordinary allocation chain.
            for _ in 0..150 {
                tx.alloc_private(retiring, 64, b"small")?;
            }
            for _ in 0..23 {
                tx.alloc_private(retiring, 513, b"large")?;
            }
            tx.alloc_private(retiring, 72, b"last class")?;
            tx.retire(retiring)
        })?;
        assert_eq!(store.stats()?.private_slots, before.private_slots + 174);
        assert_eq!(store.write(OWNER, |tx| tx.reclaim_step(0))?, 0);
        assert_eq!(store.write(FOREIGN, |tx| tx.reclaim_step(100))?, 0);
        let mut progressed = 0;
        for _ in 0..128 {
            store = Store::open(store.into_memory())?;
            let done = store.write(OWNER, |tx| tx.reclaim_step(1))?;
            assert!(done <= 1, "reclamation exceeded its budget");
            progressed += done;
            assert_eq!(
                store.read(OWNER, |read| bytes(read, live, keep, 4))?,
                b"keep"
            );
            if store.stats()?.retired_resources == 0 {
                break;
            }
        }
        assert!(progressed > 0);
        let after = store.stats()?;
        assert_eq!(after.retired_resources, 0);
        assert_eq!(after.private_slots, before.private_slots);
        assert_eq!(after.private_slot_bytes, before.private_slot_bytes);
        assert_eq!(after.pool_reserved_bytes, before.pool_reserved_bytes);
        assert_eq!(after.allocated_blocks, before.allocated_blocks);
        assert_eq!(after.allocated_bytes, before.allocated_bytes);
        assert!(store.read(OWNER, |read| read.meta(retiring)).is_err());
        assert_eq!(store.write(OWNER, |tx| tx.reclaim_step(1))?, 0);
    }
    Ok(())
}

#[test]
fn private_slot_interiors_cannot_be_used_as_public_blocks_or_roots() -> Result<()> {
    for tier in TIERS {
        let mut store = store()?;
        let id = resource(&mut store, tier)?;
        let slot = store.write(OWNER, |tx| tx.alloc_private(id, 64, b"protected"))?;
        let forged = BlockId {
            offset: slot,
            incarnation: 0,
        };
        assert!(
            store
                .read(OWNER, |read| read.block_len(id, forged))
                .is_err()
        );
        assert!(
            store
                .read(OWNER, |read| read.read_block(id, forged, 0, &mut [0; 1]))
                .is_err()
        );
        assert!(support::write(&mut store, OWNER, |tx| tx.free(id, forged)).is_err());
        assert!(
            support::write(&mut store, OWNER, |tx| tx
                .write_block(id, forged, 0, b"bad"))
            .is_err()
        );
        assert!(
            support::write(&mut store, OWNER, |tx| {
                let mut meta = tx.meta(id)?;
                meta.root = Some(forged);
                tx.set_meta(id, meta)
            })
            .is_err()
        );
        assert_eq!(
            store.read(OWNER, |read| bytes(read, id, slot, 9))?,
            b"protected"
        );
        assert_eq!(store.stats()?.private_slots, 1);
        assert_eq!(store.stats()?.private_slot_bytes, 64);
    }
    Ok(())
}

#[test]
fn invalid_prefix_traps_without_publishing_partial_pool_allocation() -> Result<()> {
    for tier in TIERS {
        let mut store = store()?;
        let id = resource(&mut store, tier)?;
        let before = store.stats()?;
        assert_eq!(
            support::write(&mut store, OWNER, |tx| tx.alloc_private(id, 2, b"too long")),
            Err(Error::Bounds)
        );
        assert_eq!(store.stats()?, before);
        assert_eq!(store.read(OWNER, |read| read.meta(id))?.len, 0);
    }
    Ok(())
}
