//! Collection behavior and measurements; the actor root only attaches this owner.
pub mod baseline;
pub mod memory;
mod operations;
use crate::{api::Measurement, root::Provider};
use cdk_rsx_collections_minima::{
    BlockedBloomFilter, FrozenHashMap, FrozenHashSet, FrozenPrefixSums, FrozenSortedMap,
    HashBuildConfig, NodeBuffer, SlotId, SortedBuildConfig, Workspace,
};
use cdk_rsx_store::{Access, Error, ModuleRef, Result, Scope};
use memory::current as Mem;
pub(crate) const POPULATION: u64 = 100_000;
pub(crate) fn key(index: u64) -> u64 {
    index * 2 + 2
}
pub(crate) fn value(index: u64) -> u64 {
    index.rotate_left(17) ^ 0xd6e8_feb8_6659_fd93
}
pub(crate) fn checked<T>(result: cdk_rsx_engine_minima::Result<T>) -> Result<T> {
    result.map_err(|_| Error::Arena)
}
#[cdk_rsx::service(memory = Mem, view = View)]
pub(crate) struct Tables {
    provider: Provider,
    #[service]
    baseline: baseline::Baseline,
}
impl Tables {
    pub(crate) fn open(
        access: &impl Access,
        reference: ModuleRef<Mem::Memory>,
        provider: Provider,
    ) -> Result<Self> {
        let baseline = reference
            .children(access, &Mem::KEY)?
            .baseline
            .reference(access)?
            .ok_or(Error::NotInstalled)?;
        Ok(Self::bind(
            reference,
            provider,
            baseline::Baseline::bind(baseline),
        ))
    }
}
pub(crate) fn descriptor(
    access: &impl Access,
    reference: ModuleRef<Mem::Memory>,
) -> Result<cdk_rsx_engine_minima::Root> {
    Ok(reference.read(access, &Mem::KEY)?.arena.clone())
}
fn indices(pattern: u8, start: u64, count: u32) -> Vec<u64> {
    (0..u64::from(count))
        .map(|i| match pattern {
            0 => start % POPULATION,
            1 => (start + i) % POPULATION,
            _ => (start + i * 104729) % POPULATION,
        })
        .collect()
}
impl<A: Access> View<'_, A> {
    pub(crate) fn bloom_lookup(
        &self,
        start: u64,
        count: u32,
        miss_percent: u8,
        grouped: bool,
        filtered: bool,
    ) -> Result<Measurement> {
        if count == 0 || count > 256 || miss_percent > 100 {
            return Err(Error::Arena);
        }
        let started = cdk_rsx::api::performance_counter(0);
        let data = self.memory.read()?;
        let arena = self.service.provider.borrow();
        let hash = data.hash.as_ref().ok_or(Error::NotInstalled)?;
        let bloom = data.bloom.as_ref().ok_or(Error::NotInstalled)?;
        let mut buffer = NodeBuffer::new();
        let mut ws = Workspace::borrowed(&mut buffer);
        let keys: Vec<u64> = (0..u64::from(count))
            .map(|i| {
                let index = (start + i * 104729) % POPULATION;
                key(index) + u64::from((start + i * 37) % 100 < u64::from(miss_percent))
            })
            .collect();
        let mut checksum = 0u64;
        let mut found = 0u64;
        let mut exact_lookups = 0u64;
        let mut exact = |key: u64, ws: &mut Workspace| -> Result<()> {
            exact_lookups += 1;
            if let Some(value) = checked(hash.get(&*arena, &key, ws))? {
                checksum = checksum.wrapping_add(value);
                found += 1;
            }
            Ok(())
        };
        if filtered && grouped {
            let mut prepared: Vec<_> = keys
                .iter()
                .map(|key| (bloom.prepare(key, &mut ws), *key))
                .collect();
            prepared.sort_unstable_by_key(|(probe, _)| probe.page());
            let probes: Vec<_> = prepared.iter().map(|(probe, _)| *probe).collect();
            let mut out = vec![false; probes.len()];
            checked(bloom.may_contain_grouped(&*arena, &probes, &mut out, &mut ws))?;
            for ((_, key), possible) in prepared.into_iter().zip(out) {
                if possible {
                    exact(key, &mut ws)?;
                }
            }
        } else {
            for key in keys {
                if !filtered || checked(bloom.may_contain(&*arena, &key, &mut ws))? {
                    exact(key, &mut ws)?;
                }
            }
        }
        Ok(Measurement {
            checksum,
            found,
            exact_lookups,
            body_instructions: cdk_rsx::api::performance_counter(0) - started,
        })
    }
    pub(crate) fn scan(&self, kind: u8, start: u64, count: u32) -> Result<Measurement> {
        if count == 0 || count > 4096 {
            return Err(Error::Arena);
        }
        let started = cdk_rsx::api::performance_counter(0);
        let start = start % POPULATION;
        let data = self.memory.read()?;
        let arena = self.service.provider.borrow();
        let mut buffer = NodeBuffer::new();
        let mut ws = buffer.workspace();
        let mut checksum = 0u64;
        let mut found = 0u64;
        let mut add = |value: u64| {
            checksum = checksum.wrapping_add(value);
            found += 1;
        };
        match kind {
            0 => {
                checked(data.values.scan(
                    &*arena,
                    start..(start + u64::from(count)).min(POPULATION),
                    |_, value| {
                        add(value);
                        true
                    },
                    &mut ws,
                ))?;
            }
            4 => {
                checked(data.sorted.as_ref().ok_or(Error::NotInstalled)?.scan(
                    &*arena,
                    Some(&key(start)),
                    count as usize,
                    |_, value| {
                        add(value);
                        true
                    },
                    &mut ws,
                ))?;
            }
            5 | 6 => {
                let (sum, n) = self.baseline().scan(kind, start, count)?;
                checksum = sum;
                found = n;
            }
            8 => {
                for (_, value) in data.native.range(key(start)..).take(count as usize) {
                    add(*value);
                }
            }
            _ => return Err(Error::Arena),
        }
        Ok(Measurement {
            checksum,
            found,
            exact_lookups: 0,
            body_instructions: cdk_rsx::api::performance_counter(0) - started,
        })
    }
    pub(crate) fn hll_estimate(&self, precision: u8) -> Result<crate::api::HllReport> {
        let started = cdk_rsx::api::performance_counter(0);
        let data = self.memory.read()?;
        let arena = self.service.provider.borrow();
        let mut buffer = NodeBuffer::new();
        let mut ws = buffer.workspace();
        let report = checked(match precision {
            12 => data.hll12.estimate(&*arena, &mut ws),
            14 => data.hll14.estimate(&*arena, &mut ws),
            16 => data.hll16.estimate(&*arena, &mut ws),
            _ => return Err(Error::Arena),
        })?;
        Ok(crate::api::HllReport {
            estimate: report.estimate,
            nominal_relative_error: report.nominal_relative_error,
            zero_registers: report.zero_registers,
            saturated: report.status
                == cdk_rsx_collections_minima::HllEstimateStatus::HashSpaceSaturated,
            body_instructions: cdk_rsx::api::performance_counter(0) - started,
        })
    }
    pub(crate) fn layout(&self) -> Result<Vec<u64>> {
        let data = self.memory.read()?;
        Ok(vec![
            data.values.len(),
            data.values.block_count() as u64,
            data.slots.block_count() as u64,
            data.bitmap.block_count() as u64,
            data.hash.as_ref().map_or(0, |x| x.block_count() as u64),
            data.sorted.as_ref().map_or(0, |x| x.block_count() as u64),
            data.prefix.as_ref().map_or(0, |x| x.block_count() as u64),
            data.bloom.as_ref().map_or(0, |x| x.block_count() as u64),
            data.hll12.allocated_blocks() as u64,
            data.hll14.allocated_blocks() as u64,
            data.hll16.allocated_blocks() as u64,
            data.arena.allocated_blocks(),
            data.set.as_ref().map_or(0, |x| x.block_count() as u64),
        ])
    }
    pub(crate) fn snapshot(&self, index: u64) -> Result<Vec<u64>> {
        let data = self.memory.read()?;
        let arena = self.service.provider.borrow();
        let mut buffer = NodeBuffer::new();
        let mut ws = Workspace::borrowed(&mut buffer);
        let slot = checked(SlotId::new(data.slots.identity(), index, 1))?;
        Ok(vec![
            data.values.len(),
            checked(data.values.get(&*arena, index, &mut ws))?.unwrap_or(0),
            checked(data.slots.get(&*arena, slot, &mut ws))?.unwrap_or(0),
            self.baseline().get(index)?.unwrap_or(0),
        ])
    }
    pub(crate) fn lookup(
        &self,
        kind: u8,
        pattern: u8,
        start: u64,
        count: u32,
        grouped: bool,
    ) -> Result<Measurement> {
        if count == 0 || count > 256 || kind > 10 {
            return Err(Error::Arena);
        }
        let started = operations::counter0();
        let data = self.memory.read()?;
        let arena = self.service.provider.borrow();
        let mut buffer = NodeBuffer::new();
        let mut ws = Workspace::borrowed(&mut buffer);
        let mut ids = indices(pattern, start, count);
        let mut checksum = 0u64;
        let mut found = 0u64;
        let mut add = |value: Option<u64>| {
            if let Some(value) = value {
                checksum = checksum.wrapping_add(value);
                found += 1;
            }
        };
        match (kind, grouped) {
            (0, true) => {
                ids.sort_unstable();
                checked(data.values.get_many(
                    &*arena,
                    &ids,
                    |_, value| {
                        add(Some(value));
                        true
                    },
                    &mut ws,
                ))?;
            }
            (1, true) => {
                ids.sort_unstable();
                let slots = ids
                    .iter()
                    .map(|&index| checked(SlotId::new(data.slots.identity(), index, 1)))
                    .collect::<Result<Vec<_>>>()?;
                checked(data.slots.get_many(
                    &*arena,
                    &slots,
                    |_, value| {
                        add(value);
                        true
                    },
                    &mut ws,
                ))?;
            }
            (9, true) => {
                let prefix = data.prefix.as_ref().ok_or(Error::NotInstalled)?;
                let mut endpoints: Vec<_> = ids
                    .iter()
                    .flat_map(|&index| [(index, false), ((index + 4096).min(POPULATION), true)])
                    .collect();
                endpoints.sort_unstable_by_key(|&(end, _)| end);
                let ends: Vec<_> = endpoints.iter().map(|&(end, _)| end).collect();
                let mut totals = vec![0; ends.len()];
                checked(prefix.prefix_many(&*arena, &ends, &mut totals, &mut ws))?;
                for ((_, positive), total) in endpoints.into_iter().zip(totals) {
                    checksum = if positive {
                        checksum.wrapping_add(total)
                    } else {
                        checksum.wrapping_sub(total)
                    };
                }
                found = u64::from(count);
            }
            (2, true) => {
                let mut bits: Vec<u64> = ids
                    .iter()
                    .map(|id| id * 2 + u64::from(pattern == 3))
                    .collect();
                bits.sort_unstable();
                let mut out = vec![false; bits.len()];
                checked(
                    data.bitmap
                        .contains_grouped(&*arena, &bits, &mut out, &mut ws),
                )?;
                for value in out {
                    add(value.then_some(1));
                }
            }
            (3 | 4, true) => {
                let keys: Vec<_> = ids
                    .iter()
                    .map(|&index| key(index) + u64::from(pattern == 3))
                    .collect();
                let mut out = vec![None; keys.len()];
                if kind == 3 {
                    checked(
                        data.hash
                            .as_ref()
                            .ok_or(Error::NotInstalled)?
                            .get_many(&*arena, &keys, &mut out, &mut ws),
                    )?;
                } else {
                    checked(
                        data.sorted
                            .as_ref()
                            .ok_or(Error::NotInstalled)?
                            .get_many(&*arena, &keys, &mut out, &mut ws),
                    )?;
                }
                for value in out {
                    add(value);
                }
            }
            (10, true) => {
                let keys: Vec<_> = ids
                    .iter()
                    .map(|&index| key(index) + u64::from(pattern == 3))
                    .collect();
                let mut out = vec![false; keys.len()];
                checked(
                    data.set
                        .as_ref()
                        .ok_or(Error::NotInstalled)?
                        .contains_many(&*arena, &keys, &mut out, &mut ws),
                )?;
                for value in out {
                    add(value.then_some(1));
                }
            }
            _ => {
                for index in ids {
                    let result = match kind {
                        0 => checked(data.values.get(&*arena, index, &mut ws))?,
                        1 => checked(data.slots.get(
                            &*arena,
                            checked(SlotId::new(data.slots.identity(), index, 1))?,
                            &mut ws,
                        ))?,
                        2 => checked(data.bitmap.contains(
                            &*arena,
                            index * 2 + u64::from(pattern == 3),
                            &mut ws,
                        ))?
                        .then_some(1),
                        3 => checked(data.hash.as_ref().ok_or(Error::NotInstalled)?.get(
                            &*arena,
                            &(key(index) + u64::from(pattern == 3)),
                            &mut ws,
                        ))?,
                        4 => checked(data.sorted.as_ref().ok_or(Error::NotInstalled)?.get(
                            &*arena,
                            &(key(index) + u64::from(pattern == 3)),
                            &mut ws,
                        ))?,
                        5 => self
                            .baseline()
                            .get_key(key(index) + u64::from(pattern == 3))?,
                        6 => self.baseline().value(index)?,
                        7 => self
                            .baseline()
                            .contains(index * 2 + u64::from(pattern == 3))?
                            .then_some(1),
                        8 => data
                            .native
                            .get(&(key(index) + u64::from(pattern == 3)))
                            .copied(),
                        9 => Some(checked(
                            data.prefix.as_ref().ok_or(Error::NotInstalled)?.sum(
                                &*arena,
                                index,
                                (index + 4096).min(POPULATION),
                                &mut ws,
                            ),
                        )?),
                        10 => checked(data.set.as_ref().ok_or(Error::NotInstalled)?.contains(
                            &*arena,
                            &(key(index) + u64::from(pattern == 3)),
                            &mut ws,
                        ))?
                        .then_some(1),
                        _ => return Err(Error::Arena),
                    };
                    add(result);
                }
            }
        }
        Ok(Measurement {
            checksum,
            found,
            exact_lookups: u64::from(count),
            body_instructions: operations::counter0() - started,
        })
    }
}
impl View<'_, Scope<'_>> {
    pub(crate) fn seed(&self, start: u64, count: u32) -> Result<()> {
        let mut data = self.memory.write()?;
        if start != data.values.len() || count > 1000 || start + u64::from(count) > POPULATION {
            return Err(Error::Arena);
        }
        let mut arena = self.service.provider.borrow_mut();
        let mut buffer = NodeBuffer::new();
        let mut ws = Workspace::borrowed(&mut buffer);
        for i in start..start + u64::from(count) {
            checked(data.values.push(&mut *arena, &value(i), &mut ws))?;
            checked(data.slots.allocate(&mut *arena, &value(i), &mut ws))?;
            checked(data.bitmap.insert(&mut *arena, i * 2, &mut ws))?;
            data.native.insert(key(i), value(i));
        }
        let keys: Vec<u64> = (start..start + u64::from(count)).map(key).collect();
        checked(data.hll12.observe_many(&mut *arena, &keys, &mut ws))?;
        checked(data.hll14.observe_many(&mut *arena, &keys, &mut ws))?;
        checked(data.hll16.observe_many(&mut *arena, &keys, &mut ws))?;
        drop(data);
        drop(arena);
        self.baseline().seed(start, count)
    }
    pub(crate) fn freeze(&self) -> Result<()> {
        let mut data = self.memory.write()?;
        if data.values.len() != POPULATION || data.hash.is_some() {
            return Err(Error::Arena);
        }
        let mut arena = self.service.provider.borrow_mut();
        let mut buffer = NodeBuffer::new();
        let mut ws = Workspace::borrowed(&mut buffer);
        let entries: Vec<_> = (0..POPULATION).map(|i| (key(i), value(i))).collect();
        data.hash = Some(cdk_rsx_collections::nyxus::Box::new(checked(
            FrozenHashMap::build(
                &mut *arena,
                entries.clone(),
                HashBuildConfig::default(),
                &mut ws,
            ),
        )?));
        let keys: Vec<u64> = (0..POPULATION).map(key).collect();
        data.bloom = Some(cdk_rsx_collections::nyxus::Box::new(checked(
            BlockedBloomFilter::from_keys(&mut *arena, &keys, 4096, &mut ws),
        )?));
        data.set = Some(cdk_rsx_collections::nyxus::Box::new(checked(
            FrozenHashSet::build(&mut *arena, keys, HashBuildConfig::default(), &mut ws),
        )?));
        data.sorted = Some(cdk_rsx_collections::nyxus::Box::new(checked(
            FrozenSortedMap::from_sorted(
                &mut *arena,
                entries,
                SortedBuildConfig::default(),
                &mut ws,
            ),
        )?));
        let counts: Vec<_> = (0..POPULATION).map(|i| i % 17 + 1).collect();
        data.prefix = Some(cdk_rsx_collections::nyxus::Box::new(checked(
            FrozenPrefixSums::from_slice(&mut *arena, &counts, &mut ws),
        )?));
        Ok(())
    }
    pub(crate) fn hll_observe(
        &self,
        precision: u8,
        start: u64,
        count: u32,
        batched: bool,
    ) -> Result<Measurement> {
        if count == 0 || count > 4096 {
            return Err(Error::Arena);
        }
        let started = cdk_rsx::api::performance_counter(0);
        let mut data = self.memory.write()?;
        let mut arena = self.service.provider.borrow_mut();
        let mut buffer = NodeBuffer::new();
        let mut ws = buffer.workspace();
        let keys: Vec<u64> = (start..start + u64::from(count)).map(key).collect();
        fn update<const P: u8>(
            hll: &mut cdk_rsx_collections_minima::MinimaHll<u64, P>,
            arena: &mut dyn cdk_rsx_engine_minima::Storage,
            keys: &[u64],
            batched: bool,
            ws: &mut Workspace,
        ) -> Result<u32> {
            if batched {
                Ok(checked(hll.observe_many(arena, keys, ws))?.registers_increased)
            } else {
                let mut changed = 0;
                for key in keys {
                    changed += u32::from(checked(hll.observe(arena, key, ws))?);
                }
                Ok(changed)
            }
        }
        let changed = match precision {
            12 => update(&mut data.hll12, &mut *arena, &keys, batched, &mut ws)?,
            14 => update(&mut data.hll14, &mut *arena, &keys, batched, &mut ws)?,
            16 => update(&mut data.hll16, &mut *arena, &keys, batched, &mut ws)?,
            _ => return Err(Error::Arena),
        };
        Ok(Measurement {
            checksum: u64::from(changed),
            found: u64::from(count),
            exact_lookups: 0,
            body_instructions: cdk_rsx::api::performance_counter(0) - started,
        })
    }
    pub(crate) fn modify(&self, kind: u8, index: u64, value: u64) -> Result<Measurement> {
        if index >= POPULATION || ![0, 1, 5, 6, 8].contains(&kind) {
            return Err(Error::Arena);
        }
        let started = cdk_rsx::api::performance_counter(0);
        let mut data = self.memory.write()?;
        let mut arena = self.service.provider.borrow_mut();
        let mut buffer = NodeBuffer::new();
        let mut ws = buffer.workspace();
        match kind {
            0 => checked(data.values.set(&mut *arena, index, &value, &mut ws))?,
            1 => {
                let id = checked(SlotId::new(data.slots.identity(), index, 1))?;
                checked(data.slots.set(&mut *arena, id, &value, &mut ws))?;
            }
            5 | 6 => self.baseline().modify(kind, index, value)?,
            8 => {
                data.native.insert(key(index), value);
            }
            _ => unreachable!(),
        }
        Ok(Measurement {
            checksum: value,
            found: 1,
            exact_lookups: 0,
            body_instructions: cdk_rsx::api::performance_counter(0) - started,
        })
    }
    pub(crate) fn hll_reset(&self, precision: u8) -> Result<()> {
        let mut data = self.memory.write()?;
        let mut arena = self.service.provider.borrow_mut();
        let mut buffer = NodeBuffer::new();
        let mut ws = buffer.workspace();
        fn reset<const P: u8>(
            hll: &mut cdk_rsx_collections_minima::MinimaHll<u64, P>,
            arena: &mut dyn cdk_rsx_engine_minima::Storage,
            ws: &mut Workspace,
        ) -> Result<()> {
            checked(hll.clear(arena))?;
            for start in (0..POPULATION).step_by(4096) {
                let keys: Vec<u64> = (start..(start + 4096).min(POPULATION)).map(key).collect();
                checked(hll.observe_many(arena, &keys, ws))?;
            }
            Ok(())
        }
        match precision {
            12 => reset(&mut data.hll12, &mut *arena, &mut ws),
            14 => reset(&mut data.hll14, &mut *arena, &mut ws),
            16 => reset(&mut data.hll16, &mut *arena, &mut ws),
            _ => Err(Error::Arena),
        }
    }
    pub(crate) fn reuse_slot(&self) -> Result<Vec<u64>> {
        let mut data = self.memory.write()?;
        let mut arena = self.service.provider.borrow_mut();
        let mut buffer = NodeBuffer::new();
        let mut ws = Workspace::borrowed(&mut buffer);
        let old = checked(data.slots.allocate(&mut *arena, &123, &mut ws))?;
        checked(data.slots.remove(&mut *arena, old, &mut ws))?;
        let new = checked(data.slots.allocate(&mut *arena, &456, &mut ws))?;
        let stale = checked(data.slots.get(&*arena, old, &mut ws))?.is_some();
        let value = checked(data.slots.get(&*arena, new, &mut ws))?.unwrap_or(0);
        checked(data.slots.remove(&mut *arena, new, &mut ws))?;
        Ok(vec![
            old.index(),
            old.generation(),
            new.index(),
            new.generation(),
            u64::from(stale),
            value,
        ])
    }
    pub(crate) fn replace(&self, index: u64, value: u64) -> Result<()> {
        let mut data = self.memory.write()?;
        if index >= data.values.len() {
            return Err(Error::Arena);
        }
        let mut arena = self.service.provider.borrow_mut();
        let mut buffer = NodeBuffer::new();
        let mut ws = Workspace::borrowed(&mut buffer);
        checked(data.values.set(&mut *arena, index, &value, &mut ws))?;
        let id = checked(SlotId::new(data.slots.identity(), index, 1))?;
        checked(data.slots.set(&mut *arena, id, &value, &mut ws))?;
        data.native.insert(key(index), value);
        drop(data);
        drop(arena);
        self.baseline().replace(index, value)
    }
}
