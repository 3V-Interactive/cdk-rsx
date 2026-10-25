//! Dedicated sketch owner. Exact filter membership is the admitted ID interval.
pub mod memory;
use crate::{api::Measurement, root::Provider};
use cdk_rsx_collections_minima::{
    BinaryFuseBuildConfig, BlockedBloomFilter, CountMinSketch, CuckooInsert, FrozenBinaryFuse,
    FrozenHashSet, HashBuildConfig, NodeBuffer,
};
use cdk_rsx_store::{Access, Error, Result, Scope};
use memory::current as Mem;
const N: u64 = 100_000;
fn key(i: u64) -> u64 {
    i * 2 + 2
}
fn keys(start: u64, count: u32, miss: u8) -> Vec<u64> {
    (0..u64::from(count))
        .map(|i| {
            key((start + i * 104729) % N) + u64::from((start + i * 37) % 100 < u64::from(miss))
        })
        .collect()
}
#[cdk_rsx::service(memory = Mem, view = View)]
pub(crate) struct Sketches {
    provider: Provider,
}
impl<A: Access> View<'_, A> {
    pub(crate) fn lookup(
        &self,
        kind: u8,
        start: u64,
        count: u32,
        miss: u8,
        batched: bool,
        filtered: bool,
    ) -> Result<Measurement> {
        if kind > 6 || count == 0 || count > 1024 || miss > 100 {
            return Err(Error::Arena);
        }
        let began = cdk_rsx::api::performance_counter(0);
        let data = self.memory.read()?;
        let storage = self.service.provider.borrow();
        let mut buffer = NodeBuffer::new();
        let mut ws = buffer.workspace();
        let input = keys(start, count, miss);
        let mut checksum = 0u64;
        let mut found = 0u64;
        let mut exact_lookups = 0u64;
        if kind == 5 {
            exact_lookups = u64::from(count);
        }
        if kind == 0 {
            if batched {
                let mut output = vec![0; input.len()];
                data.frequency
                    .estimate_many(&*storage, &input, &mut output, &mut ws)
                    .expect("frequency grouped lookup");
                checksum = output.into_iter().fold(0u64, u64::wrapping_add);
            } else {
                for k in &input {
                    checksum = checksum.wrapping_add(
                        data.frequency
                            .estimate(&*storage, k, &mut ws)
                            .expect("frequency lookup"),
                    );
                }
            }
            found = u64::from(count);
        } else {
            let mut out = vec![false; input.len()];
            if batched && kind == 1 {
                data.counting
                    .may_contain_many(&*storage, &input, &mut out, &mut ws)
                    .expect("counting batch");
            } else if batched && kind == 3 {
                data.fuse
                    .as_ref()
                    .ok_or(Error::NotInstalled)?
                    .may_contain_many(&*storage, &input, &mut out, &mut ws)
                    .expect("fuse batch");
            } else if batched && (kind == 4 || kind == 6) {
                let filter = if kind == 4 {
                    data.bloom.as_ref()
                } else {
                    data.bloom_tight.as_ref()
                }
                .ok_or(Error::NotInstalled)?;
                let mut order: Vec<_> = input
                    .iter()
                    .enumerate()
                    .map(|(i, k)| (filter.prepare(k, &mut ws), i))
                    .collect();
                order.sort_unstable_by_key(|(p, _)| p.page());
                let probes: Vec<_> = order.iter().map(|(p, _)| *p).collect();
                let mut sorted = vec![false; input.len()];
                filter
                    .may_contain_grouped(&*storage, &probes, &mut sorted, &mut ws)
                    .expect("Bloom batch");
                for ((_, i), yes) in order.into_iter().zip(sorted) {
                    out[i] = yes;
                }
            } else {
                for (i, k) in input.iter().enumerate() {
                    out[i] = match kind {
                        1 => data
                            .counting
                            .may_contain(&*storage, k, &mut ws)
                            .expect("counting read"),
                        2 => data
                            .cuckoo
                            .may_contain(&*storage, k, &mut ws)
                            .expect("cuckoo read"),
                        3 => data
                            .fuse
                            .as_ref()
                            .ok_or(Error::NotInstalled)?
                            .may_contain(&*storage, k, &mut ws)
                            .expect("fuse read"),
                        4 => data
                            .bloom
                            .as_ref()
                            .ok_or(Error::NotInstalled)?
                            .may_contain(&*storage, k, &mut ws)
                            .expect("Bloom read"),
                        6 => data
                            .bloom_tight
                            .as_ref()
                            .ok_or(Error::NotInstalled)?
                            .may_contain(&*storage, k, &mut ws)
                            .expect("tight Bloom read"),
                        5 => data
                            .exact
                            .as_ref()
                            .ok_or(Error::NotInstalled)?
                            .contains(&*storage, k, &mut ws)
                            .expect("exact set read"),
                        _ => unreachable!(),
                    };
                }
            }
            for (i, (k, yes)) in input.iter().zip(out).enumerate() {
                assert!(yes || k % 2 == 1, "filter lost known member");
                if !yes {
                    continue;
                }
                let yes = if filtered {
                    exact_lookups += 1;
                    data.exact
                        .as_ref()
                        .ok_or(Error::NotInstalled)?
                        .contains(&*storage, k, &mut ws)
                        .expect("exact follow-up")
                } else {
                    yes
                };
                if yes {
                    found += 1;
                    checksum = checksum.wrapping_add((i + 1) as u64);
                }
            }
        }
        Ok(Measurement {
            checksum,
            found,
            exact_lookups,
            body_instructions: cdk_rsx::api::performance_counter(0) - began,
        })
    }
    pub(crate) fn members(&self, kind: u8, start: u64, count: u32) -> Result<Vec<bool>> {
        if !(kind == 1 || kind == 2) || count > 1024 || start > 200_000 {
            return Err(Error::Arena);
        }
        let data = self.memory.read()?;
        let storage = self.service.provider.borrow();
        let mut buffer = NodeBuffer::new();
        let mut ws = buffer.workspace();
        let mut out = Vec::with_capacity(count as usize);
        for i in start..start + u64::from(count) {
            out.push(if kind == 1 {
                data.counting
                    .may_contain(&*storage, &key(i), &mut ws)
                    .expect("raw counting member")
            } else {
                data.cuckoo
                    .may_contain(&*storage, &key(i), &mut ws)
                    .expect("raw cuckoo member")
            });
        }
        Ok(out)
    }
    pub(crate) fn status(&self) -> Result<Vec<u64>> {
        let data = self.memory.read()?;
        let mut out = vec![
            data.seeded,
            data.counting_end,
            data.cuckoo_end,
            data.frequency.allocated_blocks() as u64,
            data.counting.block_count() as u64,
            data.cuckoo.block_count() as u64,
        ];
        if let Some(f) = data.fuse.as_ref() {
            let s = f.stats();
            out.extend([
                f.fingerprint_bytes(),
                f.block_count() as u64,
                u64::from(s.attempts),
                s.work_bytes as u64,
            ]);
        }
        out.extend([
            data.source.allocated_blocks() as u64,
            data.exact.as_ref().map_or(0, |c| c.block_count() as u64),
            data.bloom.as_ref().map_or(0, |c| c.block_count() as u64),
            data.bloom_tight
                .as_ref()
                .map_or(0, |c| c.block_count() as u64),
            self.service.provider.borrow().root().allocated_blocks(),
        ]);
        Ok(out)
    }
}
impl View<'_, Scope<'_>> {
    pub(crate) fn seed(&self, start: u64, count: u32) -> Result<()> {
        let mut data = self.memory.write()?;
        if count == 0 || count > 1000 || start != data.seeded || start + u64::from(count) > N {
            return Err(Error::Arena);
        }
        let mut storage = self.service.provider.borrow_mut();
        let mut buffer = NodeBuffer::new();
        let mut ws = buffer.workspace();
        let input: Vec<_> = (start..start + u64::from(count)).map(key).collect();
        let weighted: Vec<_> = (start..start + u64::from(count))
            .map(|i| (key(i), i % 7 + 1))
            .collect();
        data.frequency
            .add_many(&mut *storage, &weighted, &mut ws)
            .expect("frequency seed");
        data.source
            .add_many(&mut *storage, &weighted, &mut ws)
            .expect("source seed");
        data.counting
            .insert_many(&mut *storage, &input, &mut ws)
            .expect("counting seed");
        for k in &input {
            assert_eq!(
                data.cuckoo
                    .try_insert(&mut *storage, k, &mut ws)
                    .expect("cuckoo seed"),
                CuckooInsert::Inserted
            );
        }
        data.seeded += u64::from(count);
        data.counting_end = data.seeded;
        data.cuckoo_end = data.seeded;
        Ok(())
    }
    pub(crate) fn edges(&self) -> Result<Vec<u64>> {
        let mut storage = self.service.provider.borrow_mut();
        let mut buffer = NodeBuffer::new();
        let mut ws = buffer.workspace();
        let mut destination = CountMinSketch::<u64>::new(&mut *storage, 0).expect("overflow owner");
        destination
            .add(&mut *storage, &143, u64::MAX, &mut ws)
            .expect("maximum weight");
        assert_eq!(
            destination.add(&mut *storage, &10101, 1, &mut ws),
            Err(cdk_rsx_collections_minima::Error::Overflow)
        );
        assert_eq!(
            destination
                .estimate(&*storage, &143, &mut ws)
                .expect("maximum unchanged"),
            u64::MAX
        );
        assert_eq!(
            destination
                .estimate(&*storage, &10101, &mut ws)
                .expect("other rows unchanged"),
            0
        );
        let mut source = CountMinSketch::<u64>::new(&mut *storage, 0).expect("overflow source");
        source
            .add(&mut *storage, &10101, 1, &mut ws)
            .expect("source weight");
        assert_eq!(
            destination
                .merge(&mut *storage, &source, &mut ws)
                .unwrap_err(),
            cdk_rsx_collections_minima::Error::Overflow
        );
        assert_eq!(
            destination
                .estimate(&*storage, &143, &mut ws)
                .expect("merge maximum unchanged"),
            u64::MAX
        );
        assert_eq!(
            destination
                .estimate(&*storage, &10101, &mut ws)
                .expect("merge other rows unchanged"),
            0
        );
        let mut small = cdk_rsx_collections_minima::CuckooFilter::<u64>::new(&mut *storage, 2, 0)
            .expect("small owner");
        let mut admitted = Vec::new();
        let mut rejected = false;
        for i in 0..64 {
            match small
                .try_insert(&mut *storage, &i, &mut ws)
                .expect("small insertion")
            {
                CuckooInsert::Inserted => admitted.push(i),
                CuckooInsert::Full => {
                    rejected = true;
                    break;
                }
            }
        }
        assert!(rejected);
        assert_eq!(small.len(), admitted.len() as u64);
        for k in &admitted {
            assert!(
                small
                    .may_contain(&*storage, k, &mut ws)
                    .expect("retained member")
            );
        }
        Ok(vec![1, 1, 1, admitted.len() as u64])
    }
    pub(crate) fn freeze(&self) -> Result<()> {
        let mut data = self.memory.write()?;
        if data.seeded != N || data.fuse.is_some() {
            return Err(Error::Arena);
        }
        let mut storage = self.service.provider.borrow_mut();
        let mut buffer = NodeBuffer::new();
        let mut ws = buffer.workspace();
        data.fuse = Some(cdk_rsx_collections::nyxus::Box::new(
            FrozenBinaryFuse::build(
                &mut *storage,
                (0..N).map(key).collect(),
                BinaryFuseBuildConfig::default(),
                &mut ws,
            )
            .expect("binary fuse construction"),
        ));
        data.exact = Some(cdk_rsx_collections::nyxus::Box::new(
            FrozenHashSet::build(
                &mut *storage,
                (0..N).map(key).collect(),
                HashBuildConfig::default(),
                &mut ws,
            )
            .expect("exact construction"),
        ));
        data.bloom = Some(cdk_rsx_collections::nyxus::Box::new(
            BlockedBloomFilter::from_keys(
                &mut *storage,
                &(0..N).map(key).collect::<Vec<_>>(),
                4096,
                &mut ws,
            )
            .expect("Bloom construction"),
        ));
        data.bloom_tight = Some(cdk_rsx_collections::nyxus::Box::new(
            BlockedBloomFilter::from_keys(
                &mut *storage,
                &(0..N).map(key).collect::<Vec<_>>(),
                16384,
                &mut ws,
            )
            .expect("tight Bloom construction"),
        ));
        Ok(())
    }
    pub(crate) fn frequency_reset(&self) -> Result<()> {
        let mut data = self.memory.write()?;
        let mut storage = self.service.provider.borrow_mut();
        let mut buffer = NodeBuffer::new();
        let mut ws = buffer.workspace();
        data.frequency = CountMinSketch::new(&mut *storage, 0).expect("frequency reset owner");
        for start in (0..N).step_by(1000) {
            let input: Vec<_> = (start..start + 1000).map(|i| (key(i), i % 7 + 1)).collect();
            data.frequency
                .add_many(&mut *storage, &input, &mut ws)
                .expect("frequency reset batch");
        }
        Ok(())
    }
    pub(crate) fn mutate(
        &self,
        kind: u8,
        count: u32,
        batched: bool,
        remove: bool,
        trap: bool,
    ) -> Result<Measurement> {
        if kind > 5 || count == 0 || count > 1024 || ((kind < 2 || kind >= 4) && remove) {
            return Err(Error::Arena);
        }
        let began = cdk_rsx::api::performance_counter(0);
        let mut data = self.memory.write()?;
        let mut storage = self.service.provider.borrow_mut();
        let mut buffer = NodeBuffer::new();
        let mut ws = buffer.workspace();
        let checksum;
        let found;
        if kind == 0 || kind >= 4 {
            // Repeated positive weights are valid supplied frequency updates.
            let input: Vec<_> = (0..u64::from(count)).map(|i| (key(i), 1)).collect();
            if kind == 4 {
                let mut scratch = vec![
                    cdk_rsx_collections_minima::CountMinBatchEntry::default();
                    input.len() * 4
                ];
                data.frequency
                    .add_many_with_scratch(&mut *storage, &input, &mut scratch, &mut ws)
                    .expect("frequency sparse");
            } else if kind == 5 {
                let mut scratch = vec![0u64; 8192];
                data.frequency
                    .add_many_dense_with_scratch(&mut *storage, &input, &mut scratch, &mut ws)
                    .expect("frequency dense");
            } else if batched {
                data.frequency
                    .add_many(&mut *storage, &input, &mut ws)
                    .expect("frequency batch");
            } else {
                for (k, w) in &input {
                    data.frequency
                        .add(&mut *storage, k, *w, &mut ws)
                        .expect("frequency update");
                }
            }
            checksum = u64::from(count);
            found = u64::from(count);
        } else if kind == 1 {
            let Mem::Data {
                frequency, source, ..
            } = &mut *data;
            frequency
                .merge(&mut *storage, source, &mut ws)
                .expect("frequency merge");
            checksum = 1;
            found = 1;
        } else {
            let end = if kind == 2 {
                data.counting_end
            } else {
                data.cuckoo_end
            };
            if remove && end < N + u64::from(count) {
                return Err(Error::Arena);
            }
            let start = if remove { end - u64::from(count) } else { end };
            let input: Vec<_> = (start..start + u64::from(count)).map(key).collect();
            if kind == 2 {
                match (remove, batched) {
                    (false, true) => {
                        data.counting
                            .insert_many(&mut *storage, &input, &mut ws)
                            .expect("counting insert batch");
                    }
                    (true, true) => {
                        data.counting
                            .remove_known_present_many(&mut *storage, &input, &mut ws)
                            .expect("counting remove batch");
                    }
                    (false, false) => {
                        for k in &input {
                            data.counting
                                .insert(&mut *storage, k, &mut ws)
                                .expect("counting insert");
                        }
                    }
                    (true, false) => {
                        for k in &input {
                            data.counting
                                .remove_known_present(&mut *storage, k, &mut ws)
                                .expect("counting remove");
                        }
                    }
                }
                data.counting_end = if remove {
                    start
                } else {
                    end + u64::from(count)
                };
            } else {
                for k in &input {
                    if remove {
                        assert!(
                            data.cuckoo
                                .remove_known_present(&mut *storage, k, &mut ws)
                                .expect("cuckoo remove")
                        );
                    } else {
                        assert_eq!(
                            data.cuckoo
                                .try_insert(&mut *storage, k, &mut ws)
                                .expect("cuckoo insert"),
                            CuckooInsert::Inserted
                        );
                    }
                }
                data.cuckoo_end = if remove {
                    start
                } else {
                    end + u64::from(count)
                };
            }
            checksum = input.iter().fold(0u64, |s, k| s.wrapping_add(*k));
            found = u64::from(count);
        }
        if trap {
            cdk_rsx::trap("sketch mutation rollback");
        }
        Ok(Measurement {
            checksum,
            found,
            exact_lookups: 0,
            body_instructions: cdk_rsx::api::performance_counter(0) - began,
        })
    }
}
