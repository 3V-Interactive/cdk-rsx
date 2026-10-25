//! Matched public Map/Set constructor qualification; ordinary generated lifecycle.
pub mod catalog;
pub mod root;

#[cdk_rsx::update]
fn seed(start: u64, count: u64) {
    root::with(|catalog| catalog.seed(start, count));
}

#[cdk_rsx::update]
fn construct(op: u8) -> u64 {
    let before = cdk_rsx::api::instruction_counter();
    root::with(|catalog| catalog.clear_result(op));
    while root::reclaim(128).pending {}
    root::with(|catalog| catalog.construct(op));
    while root::reclaim(128).pending {}
    cdk_rsx::api::instruction_counter() - before
}

#[cdk_rsx::query]
fn info(op: u8) -> (u64, Vec<u8>) {
    root::read(|catalog| catalog.info(op))
}

#[cdk_rsx::query]
fn dump(op: u8) -> Vec<u64> {
    root::read(|catalog| catalog.dump(op))
}

#[cdk_rsx::query]
fn verify(op: u8) -> Vec<u64> {
    root::read(|catalog| catalog.verify(op))
}

#[cdk_rsx::query]
fn read(op: u8, key: u64) -> Vec<u64> {
    let before = cdk_rsx::api::instruction_counter();
    let (found, value, checksum) = root::read(|catalog| catalog.read(op, key));
    vec![
        cdk_rsx::api::instruction_counter() - before,
        found,
        value,
        checksum,
    ]
}

#[cdk_rsx::update]
fn edit(op: u8, remove: bool, key: u64, large_variant: bool) -> u64 {
    let before = cdk_rsx::api::instruction_counter();
    root::with(|catalog| catalog.edit(op, remove, key, large_variant));
    cdk_rsx::api::instruction_counter() - before
}

#[cdk_rsx::query]
fn stats() -> Vec<u64> {
    let (s, r, t) = cdk_rsx::storage_statistics().unwrap();
    vec![
        s.live_resources,
        s.retired_resources,
        s.allocated_blocks,
        s.allocated_bytes,
        r.physical_bytes,
        r.logical_bytes,
        t.physical_bytes,
        t.logical_bytes,
        s.descriptor_pages,
        s.group_reserved_bytes,
        s.private_slots,
        s.private_slot_bytes,
        s.pool_reserved_bytes,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use cdk_rsx_store::{HybridMemory, Result, Store, VecMemory, binding::Actor, module::Module};
    use std::collections::BTreeSet;

    #[test]
    fn public_construction_attaches_independent_results_and_preserves_sources() -> Result<()> {
        for population in [0, 1, 193] {
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let root = Module::create(&mut store, |write| root::memory::current::new(write))?;
            let actor = Actor::bind(&store, root, |module, saved| root::bind(module, saved))?;
            actor.update(&mut store, |catalog| catalog.seed(0, population))?;
            let left: BTreeSet<_> = (0..population).map(|i| i * 4).collect();
            let right: BTreeSet<_> = (0..population).map(|i| i * 6).collect();
            let source_ids = actor.read(&store, |catalog| {
                Ok([
                    catalog.info(128)?.1,
                    catalog.info(129)?.1,
                    catalog.info(130)?.1,
                    catalog.info(134)?.1,
                ])
            })?;
            for operation in 0..6 {
                actor.update(&mut store, |catalog| catalog.construct(operation))?;
                let expected: Vec<_> = match operation {
                    0..=2 => left.iter().copied().collect(),
                    3 => left.union(&right).copied().collect(),
                    4 => left.intersection(&right).copied().collect(),
                    5 => left.difference(&right).copied().collect(),
                    _ => unreachable!(),
                };
                actor.read(&store, |catalog| {
                    assert_eq!(catalog.dump(operation)?, expected);
                    assert_eq!(catalog.verify(operation)?[0], expected.len() as u64);
                    assert_eq!(catalog.info(operation)?.0, expected.len() as u64);
                    assert_ne!(catalog.info(operation)?.1, catalog.info(operation | 128)?.1);
                    for key in &expected {
                        let (found, value, checksum) = catalog.read(operation, *key)?;
                        assert_eq!(found, 1);
                        match operation {
                            0 => {
                                assert_eq!(value, catalog::scalar_value(*key, false));
                                assert_eq!(checksum, value);
                            }
                            1 => {
                                let expected = catalog::payload_value(*key, false)?;
                                assert_eq!(value, expected.as_slice().len() as u64);
                                assert_eq!(
                                    checksum,
                                    expected
                                        .as_slice()
                                        .iter()
                                        .map(|v| u64::from(*v))
                                        .sum::<u64>()
                                );
                            }
                            _ => {
                                assert_eq!(value, 1);
                                assert_eq!(checksum, *key);
                            }
                        }
                    }
                    Ok(())
                })?;
                actor.update(&mut store, |catalog| {
                    catalog.edit(operation, false, 1_000_001, true)
                })?;
                actor.read(&store, |catalog| {
                    assert_eq!(catalog.read(operation, 1_000_001)?.0, 1);
                    assert_eq!(catalog.read(operation | 128, 1_000_001)?.0, 0);
                    Ok(())
                })?;
                actor.update(&mut store, |catalog| catalog.clear_result(operation))?;
                while actor.reclaim(&mut store, 128)?.pending {}
                actor.update(&mut store, |catalog| catalog.construct(operation))?;
                actor.read(&store, |catalog| {
                    assert_eq!(catalog.dump(operation)?, expected);
                    assert_eq!(
                        [
                            catalog.info(128)?.1,
                            catalog.info(129)?.1,
                            catalog.info(130)?.1,
                            catalog.info(134)?.1
                        ],
                        source_ids
                    );
                    Ok(())
                })?;
            }
            store = Store::open(store.into_memory())?;
            assert!(store.stats()?.retired_resources == 0);
        }
        Ok(())
    }
}

#[cdk_rsx::query]
fn scan(op:u8)->Vec<u64> {
    let before=cdk_rsx::api::instruction_counter();
    let keys=root::read(|catalog|catalog.dump(op));
    let instructions=cdk_rsx::api::instruction_counter()-before;
    vec![instructions,keys.len() as u64,keys.iter().sum()]
}
