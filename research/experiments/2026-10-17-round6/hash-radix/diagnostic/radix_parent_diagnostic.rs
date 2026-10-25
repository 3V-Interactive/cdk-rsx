//! Counts public backing requests; this is not an IC instruction measurement.
#[path = "../../cdk-rsx-bench/src/counting.rs"]
mod counting;

use cdk_rsx_collections::RadixMap;
use cdk_rsx_store::{HybridMemory, OwnerId, Result, Storage, Store, StoreWrite};
use counting::CountingMemory;
use std::collections::BTreeMap;

#[test]
fn parent_diagnostic() -> Result<()> {
    const OWNER: OwnerId = OwnerId(861);
    let cases: [(&str, &[&[u8]], &[u8], bool); 4] = [
        ("insert_same_link", &[b"a0", b"a1", b"z"], b"a2", true),
        (
            "insert_relocated_child",
            &[b"a0", b"a1", b"a2", b"a3", b"z"],
            b"a4",
            true,
        ),
        ("remove_same_link", &[b"a", b"a0", b"a1", b"z"], b"a", false),
        (
            "remove_collapsed_child",
            &[b"a0", b"a1", b"z"],
            b"a0",
            false,
        ),
    ];
    for placement in [Storage::Retained, Storage::Stable] {
        for (name, keys, target, insert) in cases {
            let (retained, retained_meter) = CountingMemory::new();
            let (stable, stable_meter) = CountingMemory::new();
            let mut store = Store::format(HybridMemory::new(retained, stable))?;
            let mut expected = BTreeMap::new();
            let map = store.write(OWNER, |tx| {
                tx.with_storage(placement, |tx| {
                    let map = RadixMap::<u64>::new(tx)?;
                    for (index, key) in keys.iter().enumerate() {
                        map.put(tx, key, index as u64)?;
                        expected.insert(key.to_vec(), index as u64);
                    }
                    Ok(map)
                })
            })?;
            retained_meter.reset();
            stable_meter.reset();
            let changed = store.write(OWNER, |tx| {
                if insert {
                    map.insert(tx, target, 99)
                } else {
                    map.remove(tx, target)
                }
            })?;
            let retained = retained_meter.snapshot();
            let stable = stable_meter.snapshot();
            println!(
                "parent_diagnostic case={name} placement={placement:?} retained={retained:?} stable={stable:?}"
            );
            assert!(changed);
            if insert {
                expected.insert(target.to_vec(), 99);
            } else {
                expected.remove(target);
            }
            store.read(OWNER, |read| {
                assert_eq!(map.len(read)?, expected.len() as u64);
                for (key, value) in &expected {
                    assert_eq!(map.get(read, key)?, Some(*value));
                }
                if !insert {
                    assert_eq!(map.get(read, target)?, None);
                }
                Ok(())
            })?;
            println!(
                "parent_diagnostic final case={name} placement={placement:?} stats={:?}",
                store.stats()?
            );
        }
    }
    Ok(())
}
