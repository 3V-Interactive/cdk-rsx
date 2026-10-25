//! Research-only characterization of the frozen embedded growth policy.
//! This deliberately records an undesirable reservation; it is not a permanent
//! product expectation or a new production policy. Run on embedded25c6e38a plus
//! the approved Hash hint overlay, after the measurement owner grants a lease.
use cdk_rsx_collections::hash_map::HashMap;
use cdk_rsx_store::{
    HybridMemory, OwnerId, Result, Storage, Store, StoreWrite, VecMemory, codec::BoundedBytes,
};

#[test]
fn sparse_new_entry_classes_in_a_large_map() -> Result<()> {
    const OWNER: OwnerId = OwnerId(0x535041525345);
    type Value = BoundedBytes<3500>;
    for placement in [Storage::Retained, Storage::Stable] {
        for expected in [0, 100_000] {
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let map = store.write(OWNER, |write| {
                write.with_storage(placement, |write| {
                    let map = HashMap::<u64, Value>::with_expected_len(write, expected)?;
                    for key in 0..5_000 {
                        assert!(map.insert(write, key, Value::new([])?)?);
                    }
                    Ok(map)
                })
            })?;
            let initial = store.stats()?;
            // Entry header + u64 key + raw bounded-byte payload make these
            // five values occupy five previously unused power-of-two classes.
            // Replacing an existing key avoids a trie split or extra node.
            for (key, len) in [40usize, 100, 300, 700, 1500].into_iter().enumerate() {
                let before = store.stats()?;
                let before_retained = store.storage_stats(Storage::Retained)?;
                let before_stable = store.storage_stats(Storage::Stable)?;
                store.write(OWNER, |write| {
                    assert!(!map.insert(write, key as u64, Value::new(vec![0x63; len])?)?);
                    Ok(())
                })?;
                let after = store.stats()?;
                let retained = store.storage_stats(Storage::Retained)?;
                let stable = store.storage_stats(Storage::Stable)?;
                let reserved_delta = after.pool_reserved_bytes - before.pool_reserved_bytes;
                let allocated_delta = after.allocated_bytes - before.allocated_bytes;
                assert_eq!(reserved_delta, if expected == 0 { 4096 } else { 65_536 });
                assert_eq!(allocated_delta, 4096 + 256);
                assert_eq!(after.group_reserved_bytes, 0);
                assert_eq!(store.read(OWNER, |read| map.len(read))?, 5_000);
                assert_eq!(
                    store.read(OWNER, |read| map.get(read, &(key as u64)))?,
                    Some(Value::new(vec![0x63; len])?)
                );
                println!(
                    "{{\"placement\":\"{placement:?}\",\"expected\":{expected},\"actual_entries\":5000,\"new_value_bytes\":{len},\"pool_reserved_delta\":{reserved_delta},\"allocated_delta\":{allocated_delta},\"retained_capacity_delta\":{},\"stable_capacity_delta\":{}}}",
                    retained.physical_bytes - before_retained.physical_bytes,
                    stable.physical_bytes - before_stable.physical_bytes,
                );
            }
            assert_eq!(
                store.stats()?.pool_reserved_bytes - initial.pool_reserved_bytes,
                5 * if expected == 0 { 4096 } else { 65_536 }
            );
            store.write(OWNER, |write| map.dispose(write))?;
            while store.stats()?.retired_resources != 0 {
                store.write(OWNER, |write| write.reclaim_step(32))?;
            }
            assert_eq!(store.stats()?.pool_reserved_bytes, 0);
            assert_eq!(store.stats()?.private_slots, 0);
        }
    }
    Ok(())
}
