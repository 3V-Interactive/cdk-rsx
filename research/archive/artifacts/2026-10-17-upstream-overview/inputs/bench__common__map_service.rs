use cdk_rsx_store::binding::{Access, Memory, MutAccess};
use cdk_rsx_store::{Bindings, Result, Storage};
use map_bench_protocol::search::{Operation, Output, Request, checksum_step};
use std::ops::Bound;

#[path = "map_api.rs"]
mod api;
#[path = "map_memory/mod.rs"]
pub mod memory;
use memory::current as Mem;

#[derive(Bindings)]
pub struct Bench {
    memory: Memory<Mem::Memory>,
}
impl<A: Access> BenchView<'_, A> {
    pub fn get(&self, key: &u64) -> Result<Option<u64>> {
        self.memory.entries()?.get(key)
    }
    pub fn len(&self) -> Result<u64> {
        self.memory.entries()?.len()
    }
    pub fn storage(&self) -> Result<Storage> {
        self.memory.entries()?.storage()
    }
    pub fn search(&self, request: &Request) -> Result<Output> {
        let entries = self.memory.entries()?;
        let mut output = Output::default();
        match request.operation {
            Operation::Entries => {
                let mut cursor = entries.iter_from(Bound::Included(&request.lower))?;
                output.entries = Vec::with_capacity(request.limit as usize);
                for _ in 0..request.limit {
                    let Some(entry) = cursor.try_next()? else {
                        break;
                    };
                    output.examined += 1;
                    output.checksum =
                        checksum_step(checksum_step(output.checksum, entry.0), entry.1);
                    output.entries.push(entry);
                }
            }
            Operation::Keys => {
                let mut cursor =
                    entries.keys_range(Bound::Included(&request.lower), Bound::Unbounded)?;
                output.keys = Vec::with_capacity(request.limit as usize);
                for _ in 0..request.limit {
                    let Some(key) = cursor.try_next()? else {
                        break;
                    };
                    output.examined += 1;
                    output.checksum = checksum_step(output.checksum, key);
                    output.keys.push(key);
                }
            }
            Operation::Find => {
                let mut cursor = entries.iter()?;
                while let Some((key, value)) = cursor.try_next()? {
                    output.examined += 1;
                    if request.target == Some(key) {
                        output.checksum = checksum_step(checksum_step(0, key), value);
                        output.found = Some((key, value));
                        break;
                    }
                }
            }
        }
        Ok(output)
    }
}
impl<A: MutAccess> BenchView<'_, A> {
    pub fn put(&self, key: u64, value: u64) -> Result<()> {
        self.memory.entries()?.put(key, value)
    }
    pub fn remove(&self, key: &u64) -> Result<bool> {
        self.memory.entries()?.remove(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cdk_rsx_store::{HybridMemory, Store, VecMemory};
    use map_bench_protocol::{HIGH, key_of, ordinal};

    #[test]
    fn ordered_search_covers_bounds_predicates_and_unchanged_map() -> Result<()> {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let app = crate::root::create(&mut store, ())?;
        app.update(&mut store, |map| {
            // Deliberately alternate across the high bit while inserting.
            for index in 0..100 {
                let key = key_of(index);
                map.put(key, ordinal(key))?;
            }
            Ok(())
        })?;
        app.read(&store, |map| {
            for operation in [Operation::Entries, Operation::Keys] {
                for (lower, limit, expected) in [
                    (0, 3, vec![0, 1, 2]),
                    (48, 4, vec![48, 49, HIGH, HIGH + 1]),
                    (50, 3, vec![HIGH, HIGH + 1, HIGH + 2]),
                    (HIGH + 48, 8, vec![HIGH + 48, HIGH + 49]),
                    (u64::MAX, 8, vec![]),
                    (0, 0, vec![]),
                ] {
                    let output = map.search(&Request {
                        operation,
                        lower,
                        limit,
                        target: None,
                    })?;
                    assert_eq!(output.examined, expected.len() as u64);
                    assert!(output.found.is_none());
                    let mut expected_checksum = 0u64;
                    for key in &expected {
                        expected_checksum = expected_checksum.wrapping_mul(1_099_511_628_211) ^ key;
                        if operation == Operation::Entries {
                            expected_checksum =
                                expected_checksum.wrapping_mul(1_099_511_628_211) ^ ordinal(*key);
                        }
                    }
                    assert_eq!(output.checksum, expected_checksum);
                    if operation == Operation::Entries {
                        assert!(output.keys.is_empty());
                        assert_eq!(
                            output.entries,
                            expected
                                .iter()
                                .map(|key| (*key, ordinal(*key)))
                                .collect::<Vec<_>>()
                        );
                    } else {
                        assert!(output.entries.is_empty());
                        assert_eq!(output.keys, expected);
                    }
                }
            }
            for (target, examined) in [
                (Some(0), 1),
                (Some(HIGH), 51),
                (Some(HIGH + 49), 100),
                (Some(50), 100),
                (None, 100),
            ] {
                let output = map.search(&Request {
                    operation: Operation::Find,
                    lower: u64::MAX,
                    limit: 0,
                    target,
                })?;
                assert_eq!(output.examined, examined);
                assert!(output.entries.is_empty() && output.keys.is_empty());
                assert_eq!(
                    output.found,
                    target
                        .filter(|key| *key != 50)
                        .map(|key| (key, ordinal(key)))
                );
                assert_eq!(
                    output.checksum,
                    output
                        .found
                        .map_or(0, |(key, value)| key.wrapping_mul(1_099_511_628_211)
                            ^ value)
                );
            }
            assert_eq!(map.len()?, 100);
            for index in 0..100 {
                let key = key_of(index);
                assert_eq!(map.get(&key)?, Some(ordinal(key)));
            }
            Ok(())
        })
    }
}
