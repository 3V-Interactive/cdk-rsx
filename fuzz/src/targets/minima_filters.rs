//! Approximate Minima filters hold one hard rule: a present key is never denied.
//!
//! Each input builds one filter from a selector and key program. Header: kind%7,
//! size byte, seed byte. Fixed operations (op,a,b): op%4 inserts key(a,b), removes
//! a model key, queries keys, or runs a batch. Bloom has no removal; Cuckoo may
//! report Full, after which the key stays out of the model; static filters build
//! once from the program's keys. Ribbon retrieval must return each stored value.
use crate::{MAX_STEPS, input::Input};
use cdk_rsx_collections_minima::{
    Arena, BinaryFuseBuildConfig, BinaryFuseBuildError, BlockedBloomFilter, BlockedCountingBloom,
    CuckooFilter, CuckooInsert, FrozenBinaryFuse, FrozenHashSet, FrozenRibbon, HashBuildConfig,
    NodeBuffer, RibbonBuildConfig, RibbonBuildError,
};
use cdk_rsx_collections_minima::counting_bloom::COUNTING_BLOOM_MAX_BATCH_KEYS;
use cdk_rsx_platform::memory::VecMemory;
use std::collections::{BTreeMap, BTreeSet};

fn key(a: u8, b: u8) -> u64 {
    ((a as u64) << 8 | b as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
}
pub fn run(data: &[u8]) {
    let mut input = Input::new(data);
    let (kind, size, seed) = (input.byte() % 7, input.byte(), input.byte() as u64);
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let w = &mut buffer.workspace();
    let blocks = 1 + size as u32 % 16;
    let mut ops = Vec::new();
    for _ in 0..MAX_STEPS {
        let Some(op) = input.next() else { break };
        ops.push((op % 4, input.byte(), input.byte()));
    }
    match kind {
        0 => {
            let mut filter = BlockedBloomFilter::<u64>::new(&mut arena, blocks).unwrap();
            let mut model = BTreeSet::new();
            for (op, a, b) in ops {
                let k = key(a, b);
                match op {
                    0 | 1 => {
                        filter.insert(&mut arena, &k, w).unwrap();
                        model.insert(k);
                    }
                    2 => {
                        for k in &model {
                            assert!(filter.may_contain(&arena, k, w).unwrap(), "bloom denied key");
                        }
                    }
                    _ => {
                        let mut probes: Vec<_> =
                            model.iter().map(|k| filter.prepare(k, w)).collect();
                        probes.sort_by_key(|p| p.page());
                        let mut out = vec![false; probes.len()];
                        filter.may_contain_grouped(&arena, &probes, &mut out, w).unwrap();
                        assert!(out.iter().all(|v| *v), "grouped bloom denied key");
                    }
                }
            }
            let keys: Vec<u64> = model.iter().copied().collect();
            let built = BlockedBloomFilter::<u64>::from_keys(&mut arena, &keys, blocks, w).unwrap();
            for k in &keys {
                assert!(built.may_contain(&arena, k, w).unwrap(), "from_keys denied key");
            }
            built.retire(&mut arena).unwrap();
            filter.retire(&mut arena).unwrap();
        }
        1 => {
            let mut filter = BlockedCountingBloom::<u64>::new(&mut arena, blocks, seed).unwrap();
            let mut model = BTreeSet::new();
            for (op, a, b) in ops {
                let k = key(a, b);
                match op {
                    0 => {
                        if model.insert(k) {
                            filter.insert(&mut arena, &k, w).unwrap();
                        }
                    }
                    1 => {
                        if let Some(old) = model.iter().nth(a as usize % model.len().max(1)).copied() {
                            model.remove(&old);
                            filter.remove_known_present(&mut arena, &old, w).unwrap();
                        }
                    }
                    2 => {
                        let fresh: Vec<u64> = (0..b % 80)
                            .map(|i| key(a.wrapping_add(i), i))
                            .filter(|k| !model.contains(k))
                            .collect::<BTreeSet<_>>()
                            .into_iter()
                            .collect();
                        filter.insert_many(&mut arena, &fresh, w).unwrap();
                        model.extend(fresh);
                    }
                    _ => {
                        let gone: Vec<u64> = model.iter().copied().take(b as usize % 40).collect();
                        filter.remove_known_present_many(&mut arena, &gone, w).unwrap();
                        for k in &gone {
                            model.remove(k);
                        }
                    }
                }
                let keys: Vec<u64> = model.iter().copied().collect();
                for chunk in keys.chunks(COUNTING_BLOOM_MAX_BATCH_KEYS) {
                    let mut out = vec![false; chunk.len()];
                    filter.may_contain_many(&arena, chunk, &mut out, w).unwrap();
                    assert!(out.iter().all(|v| *v), "counting batch denied key");
                }
                for k in keys.iter().take(8) {
                    assert!(filter.may_contain(&arena, k, w).unwrap(), "counting denied key");
                }
            }
            filter.retire(&mut arena).unwrap();
        }
        2 => {
            let mut filter = CuckooFilter::<u64>::new(&mut arena, 8 << (size % 6), seed).unwrap();
            let mut model = BTreeSet::new();
            for (op, a, b) in ops {
                let k = key(a, b);
                match op {
                    0 | 1 => {
                        if !model.contains(&k) {
                            match filter.try_insert(&mut arena, &k, w).unwrap() {
                                CuckooInsert::Inserted => {
                                    model.insert(k);
                                }
                                CuckooInsert::Full => {}
                            }
                        }
                    }
                    2 => {
                        if let Some(old) = model.iter().nth(a as usize % model.len().max(1)).copied() {
                            model.remove(&old);
                            assert!(filter.remove_known_present(&mut arena, &old, w).unwrap());
                        }
                    }
                    _ => {}
                }
                assert_eq!(filter.len(), model.len() as u64);
                for k in &model {
                    assert!(filter.may_contain(&arena, k, w).unwrap(), "cuckoo denied key");
                }
            }
            filter.retire(&mut arena).unwrap();
        }
        3 => {
            let keys: BTreeSet<u64> =
                ops.iter().flat_map(|(_, a, b)| (0..*a as u64 % 32).map(move |i| key(*b, i as u8))).collect();
            let keys: Vec<u64> = keys.into_iter().collect();
            let config = BinaryFuseBuildConfig { seed, ..BinaryFuseBuildConfig::default() };
            match FrozenBinaryFuse::<u64>::build(&mut arena, keys.clone(), config.clone(), w) {
                Ok(mut filter) => {
                    assert_eq!(filter.len(), keys.len() as u64);
                    let mut out = vec![false; keys.len()];
                    filter.may_contain_many(&arena, &keys, &mut out, w).unwrap();
                    assert!(out.iter().all(|v| *v), "binary fuse batch denied key");
                    for k in &keys {
                        assert!(filter.may_contain(&arena, k, w).unwrap(), "binary fuse denied key");
                    }
                    let half: Vec<u64> = keys.iter().copied().step_by(2).collect();
                    if filter.replace(&mut arena, half.clone(), config, w).is_ok() {
                        for k in &half {
                            assert!(filter.may_contain(&arena, k, w).unwrap(), "replace denied key");
                        }
                    }
                    filter.retire(&mut arena).unwrap();
                }
                Err(BinaryFuseBuildError::AttemptsExhausted { .. }) => {}
                Err(error) => panic!("valid distinct keys refused: {error:?}"),
            }
            if let Some(first) = keys.first() {
                let mut twice = keys.clone();
                twice.push(*first);
                assert!(matches!(
                    FrozenBinaryFuse::<u64>::build(&mut arena, twice, BinaryFuseBuildConfig::default(), w),
                    Err(BinaryFuseBuildError::DuplicateKey)
                ));
            }
        }
        4 => {
            let model: BTreeMap<u64, [u8; 3]> = ops
                .iter()
                .flat_map(|(_, a, b)| (0..*a as u64 % 32).map(move |i| (key(*b, i as u8), [*a, *b, i as u8])))
                .collect();
            let entries: Vec<(u64, [u8; 3])> = model.iter().map(|(k, v)| (*k, *v)).collect();
            let config = RibbonBuildConfig { seed, ..RibbonBuildConfig::default() };
            match FrozenRibbon::<u64, 3>::build(&mut arena, entries, config, w) {
                Ok(ribbon) => {
                    assert_eq!(ribbon.len(), model.len() as u64);
                    for (k, v) in &model {
                        assert_eq!(ribbon.retrieve(&arena, k, w).unwrap(), *v, "ribbon value");
                    }
                    drop(ribbon);
                }
                Err(RibbonBuildError::AttemptsExhausted { .. }) => {}
                Err(error) => panic!("valid distinct entries refused: {error:?}"),
            }
        }
        _ => {
            let keys: BTreeSet<u64> = ops.iter().map(|(_, a, b)| key(*a, *b)).collect();
            let config = HashBuildConfig { seed, ..HashBuildConfig::default() };
            let list: Vec<u64> = keys.iter().copied().collect();
            let set = FrozenHashSet::<u64>::build(&mut arena, list.clone(), config, w).unwrap();
            assert_eq!(set.len(), keys.len() as u64);
            let mut probes = list.clone();
            probes.extend((0..32).map(|i| key(i, seed as u8)));
            let mut out = vec![false; probes.len()];
            set.contains_many(&arena, &probes, &mut out, w).unwrap();
            for (k, got) in probes.iter().zip(&out) {
                assert_eq!(*got, keys.contains(k), "exact hash set differs");
                assert_eq!(set.contains(&arena, k, w).unwrap(), keys.contains(k));
            }
            set.retire(&mut arena).unwrap();
        }
    }
}
