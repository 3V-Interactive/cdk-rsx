//! Growth estimates guide later refills without reserving capacity up front.
use cdk_rsx_collections::{blob::Blob, hash_map::HashMap};
use cdk_rsx_store::{
    Error, HybridMemory, OwnerId, Result, Storage, Store, StoreRead, StoreWrite, VecMemory,
    storage::{Stats, StorageStats},
};
use std::collections::BTreeSet;

const OWNER: OwnerId = OwnerId(0x4849_4e54);
type Image = HybridMemory<VecMemory, VecMemory>;
type Values = HashMap<u64, [u8; 32]>;
fn fresh() -> Result<Store<Image>> {
    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))
}
fn counters(store: &Store<Image>) -> Result<(Stats, StorageStats, StorageStats)> {
    Ok((
        store.stats()?,
        store.storage_stats(Storage::Retained)?,
        store.storage_stats(Storage::Stable)?,
    ))
}
fn payload(key: u64) -> [u8; 32] {
    let mut bytes = [(key % 251) as u8; 32];
    bytes[..8].copy_from_slice(&key.to_le_bytes());
    bytes
}

#[test]
fn empty_and_sparse_maps_do_not_reserve_for_large_estimates() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut baseline = None;
        for estimate in [None, Some(0), Some(100_000), Some(u64::MAX)] {
            let mut store = fresh()?;
            let map = store.write(OWNER, |tx| {
                tx.with_storage(placement, |tx| match estimate {
                    None => Values::new(tx),
                    Some(expected) => Values::with_expected_len(tx, expected),
                })
            })?;
            let empty = counters(&store)?;
            store = Store::open(store.into_memory())?;
            store.read(OWNER, |read| {
                assert_eq!(map.expected_len(read)?, estimate.unwrap_or(0));
                assert_eq!(read.meta(map.id())?.aux[0], estimate.unwrap_or(0));
                assert!(map.is_empty(read)?);
                Ok(())
            })?;
            store.write(OWNER, |tx| {
                for key in 0..40 {
                    map.put(tx, key, payload(key))?;
                }
                Ok(())
            })?;
            let sparse = counters(&store)?;
            let snapshot = (empty, sparse.clone());
            if let Some(expected) = &baseline {
                assert_eq!(&snapshot, expected);
            } else {
                baseline = Some(snapshot);
            }

            let saved_root = store.read(OWNER, |read| Ok(read.meta(map.id())?.root))?;
            let mut unchanged = store.read(OWNER, |read| map.cursor(read))?;
            store.write(OWNER, |tx| map.set_expected_len(tx, estimate.unwrap_or(0)))?;
            assert!(store.read(OWNER, |read| unchanged.next(read))?.is_some());
            let mut changed = store.read(OWNER, |read| map.cursor(read))?;
            store.write(OWNER, |tx| map.set_expected_len(tx, 4_096))?;
            assert_eq!(
                store.read(OWNER, |read| changed.next(read)),
                Err(Error::StaleCursor)
            );
            assert_eq!(counters(&store)?, sparse);
            store = Store::open(store.into_memory())?;
            assert_eq!(store.read(OWNER, |read| map.expected_len(read))?, 4_096);
            store.write(OWNER, |tx| map.set_expected_len(tx, 0))?;
            assert_eq!(counters(&store)?, sparse);
            let store = Store::open(store.into_memory())?;
            store.read(OWNER, |read| {
                assert_eq!(map.expected_len(read)?, 0);
                assert_eq!(read.meta(map.id())?.root, saved_root);
                assert_eq!(map.len(read)?, 40);
                for key in 0..40 {
                    assert_eq!(map.get(read, &key)?, Some(payload(key)));
                }
                Ok(())
            })?;
        }
    }
    Ok(())
}

#[test]
fn underestimate_does_not_limit_growth_or_disappear_during_clear_and_reuse() -> Result<()> {
    const COUNT: u64 = 4_129;
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| Values::with_expected_len(tx, 3))
        })?;
        store.write(OWNER, |tx| {
            for key in 0..COUNT {
                assert!(map.insert(tx, key, payload(key))?);
            }
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            assert_eq!(map.expected_len(read)?, 3);
            assert_eq!(map.len(read)?, COUNT);
            for key in 0..COUNT {
                assert_eq!(map.get(read, &key)?, Some(payload(key)));
            }
            let mut cursor = map.cursor(read)?;
            let mut seen = BTreeSet::new();
            while let Some((key, value)) = cursor.next(read)? {
                assert_eq!(value, payload(key));
                assert!(seen.insert(key));
            }
            assert_eq!(seen, (0..COUNT).collect());
            Ok(())
        })?;
        let mut removed = 0;
        while removed != COUNT {
            let count = store.write(OWNER, |tx| map.clear_step(tx, 113))?;
            assert_eq!(count, 113.min(COUNT - removed));
            removed += count;
            assert_eq!(store.read(OWNER, |read| map.expected_len(read))?, 3);
            if removed == 113 {
                store = Store::open(store.into_memory())?;
            }
        }
        store = Store::open(store.into_memory())?;
        assert_eq!(store.read(OWNER, |read| map.expected_len(read))?, 3);
        assert!(store.read(OWNER, |read| map.is_empty(read))?);
        store.write(OWNER, |tx| {
            for key in [0, COUNT - 1, COUNT + 1] {
                map.put(tx, key, payload(key + 77))?;
            }
            Ok(())
        })?;
        let store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            assert_eq!(map.expected_len(read)?, 3);
            assert_eq!(map.len(read)?, 3);
            for key in [0, COUNT - 1, COUNT + 1] {
                assert_eq!(map.get(read, &key)?, Some(payload(key + 77)));
            }
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn hinted_refills_keep_reference_counts_and_release_owned_pools_on_disposal() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let other = if placement == Storage::Retained {
            Storage::Stable
        } else {
            Storage::Retained
        };
        let detached = store.write(OWNER, |tx| {
            tx.with_storage(other, |tx| Blob::new(tx, b"detached"))
        })?;
        let baseline = store.stats()?;
        let (map, owned) = store.write(OWNER, |tx| {
            let owned = tx.with_storage(other, |tx| Blob::new(tx, b"owned"))?;
            let map = tx.with_storage(placement, |tx| {
                HashMap::<u64, Blob>::with_expected_len(tx, 100_000)
            })?;
            for key in 0..512 {
                map.put(tx, key, owned)?;
            }
            Ok((map, owned))
        })?;
        store.read(OWNER, |read| {
            assert_eq!(read.inbound_refs(owned.resource_id())?, 512);
            assert_eq!(read.inbound_refs(detached.resource_id())?, 0);
            Ok(())
        })?;
        store.write(OWNER, |tx| {
            for key in 0..128 {
                map.put(tx, key, detached)?;
            }
            for key in 128..192 {
                assert!(map.remove(tx, &key)?);
            }
            assert_eq!(map.take(tx, &0)?, Some(detached));
            map.put(tx, 1, detached)?;
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            assert_eq!(map.expected_len(read)?, 100_000);
            assert_eq!(read.inbound_refs(owned.resource_id())?, 320);
            assert_eq!(read.inbound_refs(detached.resource_id())?, 127);
            Ok(())
        })?;
        store.write(OWNER, |tx| {
            for key in 1..128 {
                assert!(map.remove(tx, &key)?);
            }
            assert_eq!(map.len(tx)?, 320);
            assert_eq!(tx.inbound_refs(detached.resource_id())?, 0);
            map.dispose(tx)
        })?;
        for _ in 0..2_000 {
            if store.stats()?.retired_resources == 0 {
                break;
            }
            assert!(store.write(OWNER, |tx| tx.reclaim_step(32))? > 0);
        }
        let final_stats = store.stats()?;
        assert_eq!(final_stats.retired_resources, 0);
        assert_eq!(final_stats.live_resources, baseline.live_resources);
        assert_eq!(final_stats.private_slots, baseline.private_slots);
        assert_eq!(final_stats.private_slot_bytes, baseline.private_slot_bytes);
        assert_eq!(
            final_stats.pool_reserved_bytes,
            baseline.pool_reserved_bytes
        );
        assert_eq!(final_stats.allocation_groups, baseline.allocation_groups);
        assert_eq!(
            final_stats.group_reserved_bytes,
            baseline.group_reserved_bytes
        );
        assert!(matches!(
            store.read(OWNER, |read| map.len(read)),
            Err(Error::Retired | Error::StaleHandle)
        ));
        assert!(matches!(
            store.read(OWNER, |read| owned.len(read)),
            Err(Error::Retired | Error::StaleHandle)
        ));
        store.read(OWNER, |read| {
            assert_eq!(detached.len(read)?, 8);
            assert_eq!(read.inbound_refs(detached.resource_id())?, 0);
            Ok(())
        })?;
    }
    Ok(())
}
