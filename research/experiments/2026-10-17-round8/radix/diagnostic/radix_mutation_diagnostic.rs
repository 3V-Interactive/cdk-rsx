//! Successful backing requests only; these are not IC instructions or page faults.
#[path = "../../cdk-rsx-bench/src/counting.rs"]
mod counting;

use cdk_rsx_collections::RadixMap;
use cdk_rsx_store::{HybridMemory, OwnerId, Result, Storage, Store, StoreWrite};
use counting::CountingMemory;
use std::collections::BTreeMap;

#[test]
fn mutation_diagnostic() -> Result<()> {
    const OWNER: OwnerId = OwnerId(947);
    for placement in [Storage::Retained, Storage::Stable] {
        for internal in [false, true] {
            for operation in ["overwrite", "insert_terminal", "remove_terminal"] {
                let (retained, retained_meter) = CountingMemory::new();
                let (stable, stable_meter) = CountingMemory::new();
                let mut store = Store::format(HybridMemory::new(retained, stable))?;
                let mut prefix = vec![0x80];
                prefix.extend_from_slice(&[0, 0xff].repeat(48));
                let mut expected = BTreeMap::new();
                if internal {
                    expected.insert(vec![0x10], 7u64);
                }
                for rank in 0..65u8 {
                    let mut child = prefix.clone();
                    child.extend_from_slice(&[rank.wrapping_mul(157), 0xff, 0]);
                    expected.insert(child, u64::from(rank));
                }
                if operation != "insert_terminal" {
                    expected.insert(prefix.clone(), 111);
                }
                let map = store.write(OWNER, |tx| {
                    tx.with_storage(placement, |tx| {
                        let map = RadixMap::<u64>::new(tx)?;
                        for (key, &value) in &expected {
                            map.put(tx, key, value)?;
                        }
                        Ok(map)
                    })
                })?;
                store = Store::open(store.into_memory())?;
                let before = store.stats()?;
                retained_meter.reset();
                stable_meter.reset();
                let changed = store.write(OWNER, |tx| {
                    if operation == "remove_terminal" {
                        map.remove(tx, &prefix)
                    } else {
                        map.insert(tx, &prefix, 999)
                    }
                })?;
                let retained = retained_meter.snapshot();
                let stable = stable_meter.snapshot();
                println!(
                    "mutation_diagnostic operation={operation} internal={internal} placement={placement:?} retained={retained:?} stable={stable:?}"
                );
                assert_eq!(changed, operation != "overwrite");
                if operation == "remove_terminal" {
                    expected.remove(&prefix);
                } else {
                    expected.insert(prefix, 999);
                }
                store = Store::open(store.into_memory())?;
                store.read(OWNER, |read| {
                    assert_eq!(map.len(read)?, expected.len() as u64);
                    assert_eq!(
                        map.page(read, None, usize::MAX)?,
                        expected.into_iter().collect::<Vec<_>>()
                    );
                    Ok(())
                })?;
                let after = store.stats()?;
                println!(
                    "mutation_diagnostic final operation={operation} internal={internal} placement={placement:?} before={before:?} after={after:?}"
                );
            }
        }
    }
    Ok(())
}
