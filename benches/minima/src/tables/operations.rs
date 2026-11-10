//! Bounded supplemental operations. Temporary owners are verified and dropped
//! inside the measured endpoint; setup of the indexed read fixture is separate.
use super::{POPULATION, Scope, View, checked, key, value};
use crate::api::OperationReport;
use cdk_rsx_collections_minima::{
    BlockedBloomFilter, CountMinSketch, CuckooFilter, CuckooInsert, FixedVec, FrozenHashMap,
    FrozenHashSet, FrozenPrefixSums, FrozenSortedMap, HashBuildConfig, MinimaHll, NodeBuffer,
    SortedBuildConfig, Storage, Workspace,
};
use cdk_rsx_store::{Error, Result};

#[inline(always)]
pub(super) fn counter0() -> u64 {
    #[cfg(target_family = "wasm")]
    {
        cdk_rsx::api::performance_counter(0)
    }
    #[cfg(not(target_family = "wasm"))]
    {
        0
    }
}

impl View<'_, Scope<'_>> {
    pub(crate) fn seed_operations(&self, start: u64, count: u32) -> Result<()> {
        let mut data = self.memory.write()?;
        if count == 0
            || count > 1000
            || start != data.values.len()
            || start + u64::from(count) > POPULATION
            || data.prefix.is_some()
        {
            return Err(Error::Arena);
        }
        let mut arena = self.service.provider.borrow_mut();
        let mut buffer = NodeBuffer::new();
        let mut ws = buffer.workspace();
        for index in start..start + u64::from(count) {
            checked(data.values.push(&mut *arena, &value(index), &mut ws))?;
            checked(data.slots.allocate(&mut *arena, &value(index), &mut ws))?;
        }
        if data.values.len() == POPULATION {
            let weights: Vec<_> = (0..POPULATION).map(|index| index % 17 + 1).collect();
            data.prefix = Some(cdk_rsx_collections::nyxus::Box::new(checked(
                FrozenPrefixSums::from_slice(&mut *arena, &weights, &mut ws),
            )?));
        }
        Ok(())
    }

    pub(crate) fn exercise(&self, kind: u8, start: u64, count: u32) -> Result<OperationReport> {
        if count == 0
            || count > 8192
            || start >= POPULATION
            || kind > 9
            || (kind <= 6 && count > 4097)
            || (kind == 6 && count > 640)
        {
            return Err(Error::Arena);
        }
        let started = counter0();
        let mut arena = self.service.provider.borrow_mut();
        let before = arena.root().allocated_blocks();
        let mut buffer = NodeBuffer::new();
        let mut ws = buffer.workspace();
        let input: Vec<_> = (start..start + u64::from(count)).map(key).collect();
        let mut report = OperationReport {
            checksum: 0,
            accepted: u64::from(count),
            rejected: 0,
            verified: 0,
            temporary_blocks: 0,
            body_instructions: 0,
        };
        match kind {
            0 | 1 => {
                let values: Vec<_> = input.iter().map(|&key| value(key)).collect();
                let mut vector = checked(FixedVec::<u64>::new(&mut *arena))?;
                if kind == 0 {
                    let range = checked(vector.extend_from_slice(&mut *arena, &values, &mut ws))?;
                    assert_eq!(range, 0..u64::from(count));
                } else {
                    for _ in &values {
                        checked(vector.push(&mut *arena, &0, &mut ws))?;
                    }
                    checked(vector.set_slice(&mut *arena, 0, &values, &mut ws))?;
                }
                for (index, expected) in values.iter().enumerate() {
                    let actual = checked(vector.get(&*arena, index as u64, &mut ws))?.unwrap();
                    assert_eq!(actual, *expected);
                    report.checksum = report.checksum.wrapping_add(actual);
                }
                report.verified = u64::from(count);
                report.temporary_blocks = vector.block_count() as u64;
            }
            2 => {
                let filter = checked(BlockedBloomFilter::from_keys(
                    &mut *arena,
                    &input,
                    256,
                    &mut ws,
                ))?;
                for key in &input {
                    assert!(checked(filter.may_contain(&*arena, key, &mut ws))?);
                    report.checksum = report.checksum.wrapping_add(*key);
                }
                report.verified = u64::from(count);
                report.temporary_blocks = filter.block_count() as u64;
            }
            3 => hll_merge::<8>(&mut *arena, &input, &mut ws, &mut report)?,
            4 => hll_merge::<12>(&mut *arena, &input, &mut ws, &mut report)?,
            5 => {
                let mut destination = checked(CountMinSketch::<u64>::new(&mut *arena, 0))?;
                let mut source = checked(CountMinSketch::<u64>::new(&mut *arena, 0))?;
                for (index, key) in input.iter().enumerate() {
                    checked(destination.add(&mut *arena, key, index as u64 % 17 + 1, &mut ws))?;
                }
                let source_key = key(POPULATION + start);
                checked(source.add(&mut *arena, &source_key, 7, &mut ws))?;
                checked(destination.merge(&mut *arena, &source, &mut ws))?;
                for key in input.iter().chain(core::iter::once(&source_key)) {
                    report.checksum = report
                        .checksum
                        .wrapping_add(checked(destination.estimate(&*arena, key, &mut ws))?);
                    report.verified += 1;
                }
                report.temporary_blocks =
                    (destination.allocated_blocks() + source.allocated_blocks()) as u64;
            }
            6 => {
                let mut filter = checked(CuckooFilter::<u64>::new(&mut *arena, 128, 0))?;
                let mut admitted = Vec::new();
                report.accepted = 0;
                for key in &input {
                    let before = filter.len();
                    match checked(filter.try_insert(&mut *arena, key, &mut ws))? {
                        CuckooInsert::Inserted => {
                            admitted.push(*key);
                            report.accepted += 1;
                            report.checksum = report.checksum.wrapping_add(*key);
                            assert_eq!(filter.len(), before + 1);
                        }
                        CuckooInsert::Full => {
                            report.rejected += 1;
                            assert_eq!(filter.len(), before);
                        }
                    }
                }
                assert_eq!(filter.len(), report.accepted);
                if count > 512 {
                    assert!(report.rejected > 0);
                }
                for key in admitted {
                    assert!(checked(filter.may_contain(&*arena, &key, &mut ws))?);
                    report.verified += 1;
                }
                report.temporary_blocks = filter.block_count() as u64;
            }
            7 | 9 => {
                let mut entries: Vec<_> = input.iter().map(|&key| (key, value(key))).collect();
                // Two rotated runs provide the same unique unsorted build input
                // in both versions, including its preparation inside the call.
                entries.rotate_left(input.len() / 2);
                if kind == 7 {
                    let map = checked(FrozenHashMap::build(
                        &mut *arena,
                        entries,
                        HashBuildConfig::default(),
                        &mut ws,
                    ))?;
                    let mut actual = vec![None; input.len()];
                    checked(map.get_many(&*arena, &input, &mut actual, &mut ws))?;
                    for (key, actual) in input.iter().zip(actual) {
                        let actual = actual.unwrap();
                        assert_eq!(actual, value(*key));
                        report.checksum = report.checksum.wrapping_add(actual);
                    }
                    report.temporary_blocks = map.block_count() as u64;
                } else {
                    let map = checked(FrozenSortedMap::build(
                        &mut *arena,
                        entries,
                        SortedBuildConfig::default(),
                        &mut ws,
                    ))?;
                    // The bulk API sorts a transient permutation inside this
                    // measured call and restores every original result position.
                    // Still decode and verify every original stored key/value.
                    let mut actual = vec![None; input.len()];
                    checked(map.get_many(&*arena, &input, &mut actual, &mut ws))?;
                    for (key, actual) in input.iter().zip(actual) {
                        let actual = actual.unwrap();
                        assert_eq!(actual, value(*key));
                        report.checksum = report.checksum.wrapping_add(actual);
                    }
                    report.temporary_blocks = map.block_count() as u64;
                }
                report.verified = u64::from(count);
            }
            8 => {
                let mut keys = input.clone();
                keys.rotate_left(input.len() / 2);
                let set = checked(FrozenHashSet::build(
                    &mut *arena,
                    keys,
                    HashBuildConfig::default(),
                    &mut ws,
                ))?;
                let mut present = vec![false; input.len()];
                checked(set.contains_many(&*arena, &input, &mut present, &mut ws))?;
                for (key, present) in input.iter().zip(present) {
                    assert!(present);
                    report.checksum = report.checksum.wrapping_add(*key);
                }
                report.verified = u64::from(count);
                report.temporary_blocks = set.block_count() as u64;
            }
            _ => unreachable!(),
        }
        assert_eq!(
            arena.root().allocated_blocks(),
            before,
            "temporary owner leaked"
        );
        report.body_instructions = counter0() - started;
        Ok(report)
    }
}

fn hll_merge<const P: u8>(
    storage: &mut dyn Storage,
    input: &[u64],
    ws: &mut Workspace<'_>,
    report: &mut OperationReport,
) -> Result<()> {
    let mut source = checked(MinimaHll::<u64, P>::new(storage, 0))?;
    let mut destination = checked(MinimaHll::<u64, P>::new(storage, 0))?;
    for key in input {
        checked(source.observe(storage, key, ws))?;
    }
    let mut second = NodeBuffer::new();
    checked(destination.merge(storage, &source, ws, &mut second.workspace()))?;
    let expected = checked(source.estimate(storage, ws))?;
    let actual = checked(destination.estimate(storage, ws))?;
    assert_eq!(actual.estimate.to_bits(), expected.estimate.to_bits());
    assert_eq!(actual.zero_registers, expected.zero_registers);
    assert_eq!(actual.saturated_registers, expected.saturated_registers);
    report.checksum = u64::from(actual.zero_registers);
    report.verified = 2;
    report.temporary_blocks = (source.allocated_blocks() + destination.allocated_blocks()) as u64;
    Ok(())
}
