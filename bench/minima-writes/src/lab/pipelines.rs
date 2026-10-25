//! Complete temporary pipelines. Every assertion and retirement is measured.
use super::{AERIS, AERIS_PROBE, BREADCRUMB, MEMENTO, UnitWeight};
use crate::api::Report;
use cdk_rsx_collections_minima::*;
type Set = SetSketch<u64, 128>;
type Weighted = QSketch<u64, 128, UnitWeight>;
type Omni = OmniSketch<u64, u64, 1, 2, 8, 32>;
fn checked(r: &mut Report, key: u64) {
    r.checksum = r.checksum.wrapping_add(key);
    r.verified += 1;
}
fn reserve(s: &dyn Storage, before: u64, r: &mut Report) {
    r.reserved_blocks = r.reserved_blocks.max(s.root().allocated_blocks() - before);
}
pub(super) fn run(s: &mut dyn Storage, kind: u8, mode: u8, n: usize, start: u64) -> Report {
    let before = s.root().allocated_blocks();
    let mut r = Report {
        checksum: 0,
        items: n as u32,
        verified: 0,
        work: 0,
        reserved_blocks: 0,
        body_instructions: 0,
        estimate: 0.0,
    };
    let mut a = NodeBuffer::new();
    let mut b = NodeBuffer::new();
    let mut w = a.workspace();
    let mut v = b.workspace();
    let keys: Vec<u64> = (0..n).map(|i| 2 * (start + i as u64) + 2).collect();
    match kind {
        0 => {
            let mut x = FixedVec::<u64>::new(s).unwrap();
            if mode == 0 {
                for k in &keys {
                    x.push(s, k, &mut w).unwrap();
                }
            } else {
                assert_eq!(x.extend_from_slice(s, &keys, &mut w).unwrap(), 0..n as u64);
            }
            let values: Vec<_> = keys.iter().map(|k| k + 1).collect();
            if mode == 0 {
                for (i, k) in values.iter().enumerate() {
                    x.set(s, i as u64, k, &mut w).unwrap();
                }
            } else {
                x.set_slice(s, 0, &values, &mut w).unwrap();
            }
            reserve(s, before, &mut r);
            for (i, k) in keys.iter().enumerate().rev() {
                assert_eq!(x.get(s, i as u64, &mut w).unwrap(), Some(k + 1));
                assert_eq!(x.pop(s, &mut w).unwrap(), Some(k + 1));
                checked(&mut r, *k);
            }
            assert!(x.is_empty());
            assert_eq!(x.pop(s, &mut w).unwrap(), None);
        }
        1 => {
            let mut x = SlotArena::<u64>::new(s).unwrap();
            let ids: Vec<_> = if mode == 0 {
                keys.iter().map(|k| x.allocate(s, k, &mut w).unwrap()).collect()
            } else {
                x.allocate_from_slice(s, &keys, &mut w).unwrap()
            };
            for (&id, &k) in ids.iter().zip(&keys) {
                assert!(x.set(s, id, &(k + 1), &mut w).unwrap());
            }
            reserve(s, before, &mut r);
            for (&id, &k) in ids.iter().zip(&keys) {
                assert_eq!(x.remove(s, id, &mut w).unwrap(), Some(k + 1));
                assert_eq!(x.get(s, id, &mut w).unwrap(), None);
                assert!(!x.set(s, id, &k, &mut w).unwrap());
                checked(&mut r, k);
            }
            assert!(x.is_empty());
            let new: Vec<_> = if mode == 0 {
                keys.iter().map(|k| x.allocate(s, k, &mut w).unwrap()).collect()
            } else {
                x.allocate_from_slice(s, &keys, &mut w).unwrap()
            };
            for id in ids {
                assert_eq!(x.get(s, id, &mut w).unwrap(), None);
            }
            for (id, k) in new.into_iter().zip(&keys) {
                assert_eq!(x.get(s, id, &mut w).unwrap(), Some(*k));
            }
        }
        2 => {
            let mut x = BitmapSet::new(s, keys[n - 1] + 1).unwrap();
            if mode == 1 {
                assert_eq!(x.insert_grouped(s, &keys, &mut w).unwrap(), n as u64);
                assert_eq!(x.insert_grouped(s, &keys, &mut w).unwrap(), 0);
            } else {
                for k in &keys {
                    assert!(x.insert(s, *k, &mut w).unwrap());
                    assert!(!x.insert(s, *k, &mut w).unwrap());
                }
            }
            reserve(s, before, &mut r);
            assert_eq!(x.len(), n as u64);
            if mode == 1 {
                for k in &keys {
                    assert!(x.contains(s, *k, &mut w).unwrap());
                }
                assert_eq!(x.remove_grouped(s, &keys, &mut w).unwrap(), n as u64);
                for k in &keys {
                    assert!(!x.contains(s, *k, &mut w).unwrap());
                    checked(&mut r, *k);
                }
                assert_eq!(x.remove_grouped(s, &keys, &mut w).unwrap(), 0);
            } else {
                for k in &keys {
                    assert!(x.contains(s, *k, &mut w).unwrap());
                    assert!(x.remove(s, *k, &mut w).unwrap());
                    assert!(!x.contains(s, *k, &mut w).unwrap());
                    assert!(!x.remove(s, *k, &mut w).unwrap());
                    checked(&mut r, *k);
                }
            }
            assert!(x.is_empty());
        }
        3 => {
            let entries = |epoch| {
                let mut e: Vec<_> = keys.iter().map(|&k| (k, k + epoch)).collect();
                e.rotate_left(n / 2);
                e
            };
            let mut x =
                FrozenHashMap::build(s, entries(1), HashBuildConfig::default(), &mut w).unwrap();
            for k in &keys {
                assert_eq!(x.get(s, k, &mut w).unwrap(), Some(k + 1));
            }
            let replacement =
                FrozenHashMap::build(s, entries(2), HashBuildConfig::default(), &mut w).unwrap();
            reserve(s, before, &mut r);
            drop(core::mem::replace(&mut x, replacement));
            for k in &keys {
                assert_eq!(x.get(s, k, &mut w).unwrap(), Some(k + 2));
                checked(&mut r, *k);
            }
        }
        4 => {
            let mut x =
                FrozenHashSet::build(s, keys.clone(), HashBuildConfig::default(), &mut w).unwrap();
            for k in &keys {
                assert!(x.contains(s, k, &mut w).unwrap());
            }
            let replacement_keys: Vec<_> = keys.iter().map(|k| k + 1).collect();
            let replacement =
                FrozenHashSet::build(s, replacement_keys, HashBuildConfig::default(), &mut w)
                    .unwrap();
            reserve(s, before, &mut r);
            drop(core::mem::replace(&mut x, replacement));
            for k in &keys {
                assert!(!x.contains(s, k, &mut w).unwrap());
                assert!(x.contains(s, &(k + 1), &mut w).unwrap());
                checked(&mut r, *k);
            }
        }
        5 => {
            let entries = |epoch| {
                let mut e: Vec<_> = keys.iter().map(|&k| (k, k + epoch)).collect();
                e.rotate_left(n / 2);
                e
            };
            let mut x = FrozenSortedMap::build(s, entries(1), SortedBuildConfig::default(), &mut w)
                .unwrap();
            for k in &keys {
                assert_eq!(x.get(s, k, &mut w).unwrap(), Some(k + 1));
            }
            let replacement =
                FrozenSortedMap::build(s, entries(2), SortedBuildConfig::default(), &mut w)
                    .unwrap();
            reserve(s, before, &mut r);
            drop(core::mem::replace(&mut x, replacement));
            for k in &keys {
                assert_eq!(x.get(s, k, &mut w).unwrap(), Some(k + 2));
                checked(&mut r, *k);
            }
        }
        6 => {
            let mut x = FrozenPrefixSums::from_slice(s, &keys, &mut w).unwrap();
            for (i, k) in keys.iter().enumerate() {
                assert_eq!(x.sum(s, i as u64, i as u64 + 1, &mut w).unwrap(), *k);
            }
            let values: Vec<_> = keys.iter().map(|k| k + 1).collect();
            let replacement = FrozenPrefixSums::from_slice(s, &values, &mut w).unwrap();
            reserve(s, before, &mut r);
            drop(core::mem::replace(&mut x, replacement));
            for (i, k) in keys.iter().enumerate() {
                assert_eq!(x.sum(s, i as u64, i as u64 + 1, &mut w).unwrap(), k + 1);
                checked(&mut r, *k);
            }
            assert_eq!(x.total(), values.iter().sum::<u64>());
        }
        7 => {
            let mut x = if mode == 0 {
                BlockedBloomFilter::new(s, 256).unwrap()
            } else {
                BlockedBloomFilter::from_keys(s, &keys, 256, &mut w).unwrap()
            };
            if mode == 0 {
                for k in &keys {
                    x.insert(s, k, &mut w).unwrap();
                }
            }
            reserve(s, before, &mut r);
            assert_eq!(x.insertions(), n as u64);
            for k in &keys {
                assert!(x.may_contain(s, k, &mut w).unwrap());
                checked(&mut r, *k);
            }
        }
        8 => {
            let mut x = MinimaHll::<u64, 12>::new(s, 0).unwrap();
            let mut y = MinimaHll::<u64, 12>::new(s, 0).unwrap();
            let mut reference = MinimaHll::<u64, 12>::new(s, 0).unwrap();
            if mode == 0 {
                for k in &keys[..n / 2] {
                    x.observe(s, k, &mut w).unwrap();
                }
                for k in &keys[n / 2..] {
                    y.observe(s, k, &mut w).unwrap();
                }
            } else {
                x.observe_many(s, &keys[..n / 2], &mut w).unwrap();
                y.observe_many(s, &keys[n / 2..], &mut w).unwrap();
            }
            for k in &keys {
                reference.observe(s, k, &mut w).unwrap();
            }
            x.merge(s, &y, &mut w, &mut v).unwrap();
            reserve(s, before, &mut r);
            let actual = x.estimate(s, &mut w).unwrap();
            assert_eq!(actual, reference.estimate(s, &mut w).unwrap());
            r.estimate = actual.estimate;
            for k in &keys {
                assert!(!x.observe(s, k, &mut w).unwrap());
                checked(&mut r, *k);
            }
            x.clear(s).unwrap();
            assert_eq!(x.allocated_blocks(), 0);
            assert_eq!(x.estimate(s, &mut w).unwrap().zero_registers, 4096);
        }
        9 => {
            let mut x = CountMinSketch::<u64>::new(s, 0).unwrap();
            let mut y = CountMinSketch::<u64>::new(s, 0).unwrap();
            let mut reference = CountMinSketch::<u64>::new(s, 0).unwrap();
            let updates: Vec<_> = keys
                .iter()
                .enumerate()
                .map(|(i, &k)| (k, i as u64 % 17 + 1))
                .collect();
            if mode == 0 {
                for (k, weight) in &updates[..n / 2] {
                    x.add(s, k, *weight, &mut w).unwrap();
                }
                for (k, weight) in &updates[n / 2..] {
                    y.add(s, k, *weight, &mut w).unwrap();
                }
            } else {
                x.add_many(s, &updates[..n / 2], &mut w).unwrap();
                y.add_many(s, &updates[n / 2..], &mut w).unwrap();
            }
            for (k, weight) in &updates {
                reference.add(s, k, *weight, &mut w).unwrap();
            }
            let merged = x.merge(s, &y, &mut w).unwrap();
            r.work = merged.pages_written as u64;
            reserve(s, before, &mut r);
            for (k, weight) in &updates {
                let actual = x.estimate(s, k, &mut w).unwrap();
                assert_eq!(actual, reference.estimate(s, k, &mut w).unwrap());
                assert!(actual >= *weight);
                r.estimate += actual as f64;
                checked(&mut r, *k);
            }
        }
        10 => {
            let mut x = BlockedCountingBloom::<u64>::new(s, 128, 0).unwrap();
            if mode == 0 {
                for k in &keys {
                    x.insert(s, k, &mut w).unwrap();
                }
            } else {
                x.insert_many(s, &keys, &mut w).unwrap();
            }
            reserve(s, before, &mut r);
            for k in &keys {
                assert!(x.may_contain(s, k, &mut w).unwrap());
                checked(&mut r, *k);
            }
            if mode == 0 {
                for k in &keys {
                    x.remove_known_present(s, k, &mut w).unwrap();
                }
            } else {
                x.remove_known_present_many(s, &keys, &mut w).unwrap();
            }
            for k in &keys {
                assert!(!x.may_contain(s, k, &mut w).unwrap());
            }
        }
        11 => {
            let mut x = CuckooFilter::<u64>::new(s, 1024, 0).unwrap();
            for k in &keys {
                assert_eq!(x.try_insert(s, k, &mut w).unwrap(), CuckooInsert::Inserted);
            }
            reserve(s, before, &mut r);
            assert_eq!(x.len(), n as u64);
            for k in &keys {
                assert!(x.may_contain(s, k, &mut w).unwrap());
                assert!(x.remove_known_present(s, k, &mut w).unwrap());
                checked(&mut r, *k);
            }
            assert!(x.is_empty());
            for k in &keys {
                assert!(!x.may_contain(s, k, &mut w).unwrap());
            }
        }
        12 => {
            let mut x =
                FrozenBinaryFuse::build(s, keys.clone(), BinaryFuseBuildConfig::default(), &mut w)
                    .unwrap();
            for k in &keys {
                assert!(x.may_contain(s, k, &mut w).unwrap());
            }
            let old = x.identity();
            let replacement: Vec<_> = keys.iter().map(|k| k + 1).collect();
            x.replace(s, replacement, BinaryFuseBuildConfig::default(), &mut w)
                .unwrap();
            assert_ne!(x.identity(), old);
            assert!(s.validate(old).is_err());
            reserve(s, before, &mut r);
            r.work = x.stats().attempts as u64;
            for k in &keys {
                assert!(x.may_contain(s, &(k + 1), &mut w).unwrap());
                checked(&mut r, *k);
            }
        }
        13 => {
            let entries = |epoch: u64| {
                keys.iter()
                    .map(|&k| (k, (k + epoch).to_le_bytes()))
                    .collect()
            };
            let mut x =
                FrozenRibbon::<u64, 8>::build(s, entries(1), RibbonBuildConfig::default(), &mut w)
                    .unwrap();
            for k in &keys {
                assert_eq!(x.retrieve(s, k, &mut w).unwrap(), (k + 1).to_le_bytes());
            }
            let old = x.identity();
            x.replace(s, entries(2), RibbonBuildConfig::default(), &mut w)
                .unwrap();
            assert_ne!(x.identity(), old);
            assert!(s.validate(old).is_err());
            reserve(s, before, &mut r);
            r.work = x.stats().reductions;
            for k in &keys {
                assert_eq!(x.retrieve(s, k, &mut w).unwrap(), (k + 2).to_le_bytes());
                checked(&mut r, *k);
            }
        }
        14 => rateless(s, &keys, &mut w, &mut r, before),
        15 => {
            let mut x = MementoFilter::new(s, MEMENTO).unwrap();
            if mode == 1 {
                assert!(
                    x.try_insert_many(s, &keys, &mut w)
                        .unwrap()
                        .iter()
                        .all(|result| *result == MementoInsert::Inserted)
                );
            } else {
                for k in &keys {
                    assert_eq!(
                        x.try_insert(s, *k, &mut w).unwrap(),
                        MementoInsert::Inserted
                    );
                }
            }
            reserve(s, before, &mut r);
            assert_eq!(x.len(), n as u64);
            if mode == 1 {
                for k in &keys {
                    assert!(x.may_contain(s, *k, &mut w).unwrap());
                    checked(&mut r, *k);
                }
                assert!(
                    x.remove_known_present_many(s, &keys, &mut w)
                        .unwrap()
                        .iter()
                        .all(|yes| *yes)
                );
            } else {
                for k in &keys {
                    assert!(x.may_contain(s, *k, &mut w).unwrap());
                    assert!(x.remove_known_present(s, *k, &mut w).unwrap());
                    checked(&mut r, *k);
                }
            }
            assert!(x.is_empty());
            for k in &keys {
                assert!(!x.may_contain(s, *k, &mut w).unwrap());
            }
        }
        16 => {
            let mut x = Set::new(s, 97).unwrap();
            let mut y = Set::new(s, 97).unwrap();
            let mut reference = Set::new(s, 97).unwrap();
            if mode == 0 {
                for k in &keys[..n / 2] {
                    x.observe(s, k, &mut w).unwrap();
                }
                for k in &keys[n / 2..] {
                    y.observe(s, k, &mut w).unwrap();
                }
            } else {
                let mut scratch: Vec<_> = (0..n)
                    .map(|_| set_sketch::SetSketchBatchEntry::default())
                    .collect();
                x.observe_many(s, &keys[..n / 2], &mut scratch, &mut w)
                    .unwrap();
                y.observe_many(s, &keys[n / 2..], &mut scratch, &mut w)
                    .unwrap();
            }
            for k in &keys {
                reference.observe(s, k, &mut w).unwrap();
            }
            x.merge(s, &y, &mut v, &mut w).unwrap();
            reserve(s, before, &mut r);
            let actual = x.estimate(s, &mut w).unwrap();
            assert_eq!(actual, reference.estimate(s, &mut w).unwrap());
            r.estimate = actual.estimate;
            for k in &keys {
                assert_eq!(x.observe(s, k, &mut w).unwrap().registers_increased, 0);
                checked(&mut r, *k);
            }
            x.clear(s).unwrap();
            assert_eq!(x.allocated_blocks(), 0);
            assert_eq!(x.estimate(s, &mut w).unwrap().zero_registers, 128);
        }
        17 => {
            let mut x = BreadcrumbFilter::<u64>::new(s, BREADCRUMB).unwrap();
            for k in &keys {
                assert_eq!(
                    x.try_insert(s, k, &mut w).unwrap(),
                    BreadcrumbInsert::Inserted
                );
            }
            reserve(s, before, &mut r);
            assert_eq!(x.len(), n as u64);
            for k in &keys {
                assert!(x.may_contain(s, k, &mut w).unwrap());
                assert!(x.count(s, k, &mut w).unwrap() >= 1);
                assert!(x.remove_known_present(s, k, &mut w).unwrap());
                checked(&mut r, *k);
            }
            assert!(x.is_empty());
            for k in &keys {
                assert_eq!(x.count(s, k, &mut w).unwrap(), 0);
            }
        }
        18 => {
            let mut x = Weighted::new(s, 101).unwrap();
            let mut y = Weighted::new(s, 101).unwrap();
            let mut reference = Weighted::new(s, 101).unwrap();
            if mode == 0 {
                for k in &keys[..n / 2] {
                    x.observe(s, k, &mut w).unwrap();
                }
                for k in &keys[n / 2..] {
                    y.observe(s, k, &mut w).unwrap();
                }
            } else {
                let mut scratch: Vec<_> = (0..n)
                    .map(|_| qsketch::QSketchBatchEntry::default())
                    .collect();
                x.observe_many(s, &keys[..n / 2], &mut scratch, &mut w)
                    .unwrap();
                y.observe_many(s, &keys[n / 2..], &mut scratch, &mut w)
                    .unwrap();
            }
            for k in &keys {
                reference.observe(s, k, &mut w).unwrap();
            }
            x.merge(s, &y, &mut v, &mut w).unwrap();
            reserve(s, before, &mut r);
            let actual = x.estimate(s, &mut w).unwrap();
            assert_eq!(actual, reference.estimate(s, &mut w).unwrap());
            r.estimate = actual.estimate;
            for k in &keys {
                assert_eq!(x.observe(s, k, &mut w).unwrap().registers_increased, 0);
                checked(&mut r, *k);
            }
            x.clear(s).unwrap();
            assert_eq!(x.allocated_blocks(), 0);
            assert_eq!(x.estimate(s, &mut w).unwrap().lower_registers, 128);
        }
        19 => {
            let mut x = Omni::new(s, 113).unwrap();
            let mut y = Omni::new(s, 113).unwrap();
            let mut reference = Omni::new(s, 113).unwrap();
            for k in &keys[..n / 2] {
                x.append(s, k, &[7], &mut w).unwrap();
            }
            for k in &keys[n / 2..] {
                y.append(s, k, &[7], &mut w).unwrap();
            }
            for k in &keys {
                reference.append(s, k, &[7], &mut w).unwrap();
            }
            x.merge_disjoint(s, &y, &mut v, &mut w).unwrap();
            reserve(s, before, &mut r);
            assert_eq!(x.count(), n as u64);
            let p = [OmniPredicate {
                attribute: 0,
                value: 7,
            }];
            assert_eq!(
                x.query(s, &p, &mut w).unwrap(),
                reference.query(s, &p, &mut w).unwrap()
            );
            assert_eq!(x.query(s, &[], &mut w).unwrap().estimate, n as f64);
            for k in &keys {
                checked(&mut r, *k);
            }
            x.clear(s).unwrap();
            assert_eq!(x.count(), 0);
            assert_eq!(x.allocated_blocks(), 0);
            assert_eq!(x.query(s, &[], &mut w).unwrap().estimate, 0.0);
        }
        20 => {
            let config = DDSketchConfig {
                relative_accuracy: 0.01,
                minimum: 1.0,
                maximum: 4096.0,
            };
            let mut x = DDSketch::<2048>::new(s, config).unwrap();
            let mut y = DDSketch::<2048>::new(s, config).unwrap();
            let mut reference = DDSketch::<2048>::new(s, config).unwrap();
            let observations: Vec<_> = (0..n)
                .map(|i| ((i + 1) as f64, (i % 3 + 1) as u64))
                .collect();
            if mode == 0 {
                for &(value, weight) in &observations[..n / 2] {
                    x.add(s, value, weight, &mut w).unwrap();
                }
                for &(value, weight) in &observations[n / 2..] {
                    y.add(s, value, weight, &mut w).unwrap();
                }
            } else {
                x.observe_many(s, &observations[..n / 2], &mut w).unwrap();
                y.observe_many(s, &observations[n / 2..], &mut w).unwrap();
            }
            for &(value, weight) in &observations {
                reference.add(s, value, weight, &mut w).unwrap();
            }
            x.merge(s, &y, &mut w).unwrap();
            reserve(s, before, &mut r);
            assert_eq!(x.len(), observations.iter().map(|x| x.1).sum::<u64>());
            for i in 0..=16 {
                let actual = x.quantile(s, i, 16, &mut w).unwrap().unwrap();
                assert_eq!(Some(actual), reference.quantile(s, i, 16, &mut w).unwrap());
                let rank = (x.len() - 1) * i / 16;
                let mut cumulative = 0;
                let mut truth = 0.0;
                for &(value, weight) in &observations {
                    cumulative += weight;
                    if cumulative > rank {
                        truth = value;
                        break;
                    }
                }
                assert!(
                    (actual - truth).abs() <= truth * 0.0100000001,
                    "DDS quantile error at exact weighted rank"
                );
                r.estimate += actual;
            }
            for k in &keys {
                checked(&mut r, *k);
            }
            x.clear(s).unwrap();
            assert!(x.is_empty());
            assert_eq!(x.quantile(s, 1, 2, &mut w).unwrap(), None);
            assert_eq!(x.allocated_blocks(), 0);
        }
        21 => {
            let mut x = ExaLogLog::<u64, 8>::new(s, 103).unwrap();
            let mut y = ExaLogLog::<u64, 8>::new(s, 103).unwrap();
            let mut reference = ExaLogLog::<u64, 8>::new(s, 103).unwrap();
            if mode == 0 {
                for k in &keys[..n / 2] {
                    x.observe(s, k, &mut w).unwrap();
                }
                for k in &keys[n / 2..] {
                    y.observe(s, k, &mut w).unwrap();
                }
            } else {
                let mut scratch = vec![exaloglog::ExaLogLogBatchEntry::default(); n];
                x.observe_many(s, &keys[..n / 2], &mut scratch, &mut w)
                    .unwrap();
                y.observe_many(s, &keys[n / 2..], &mut scratch, &mut w)
                    .unwrap();
            }
            for k in &keys {
                reference.observe(s, k, &mut w).unwrap();
            }
            x.merge(s, &y, &mut v, &mut w).unwrap();
            reserve(s, before, &mut r);
            let actual = x.estimate(s, &mut w).unwrap();
            assert_eq!(actual, reference.estimate(s, &mut w).unwrap());
            r.estimate = actual.estimate;
            for k in &keys {
                assert!(!x.observe(s, k, &mut w).unwrap());
                checked(&mut r, *k);
            }
            x.clear(s).unwrap();
            assert_eq!(x.allocated_blocks(), 0);
            assert_eq!(x.estimate(s, &mut w).unwrap().zero_registers, 256);
        }
        22 => {
            let mut x =
                FrozenZor::build(s, keys.clone(), ZorBuildConfig::default(), &mut w).unwrap();
            for k in &keys {
                assert!(x.may_contain(s, k, &mut w).unwrap());
            }
            let old = x.identity();
            let replacement: Vec<_> = keys.iter().map(|k| k + 1).collect();
            x.replace(s, replacement, ZorBuildConfig::default(), &mut w)
                .unwrap();
            assert_ne!(x.identity(), old);
            assert!(s.validate(old).is_err());
            reserve(s, before, &mut r);
            r.work = x.stats().auxiliary_entries as u64;
            for k in &keys {
                assert!(x.may_contain(s, &(k + 1), &mut w).unwrap());
                checked(&mut r, *k);
            }
        }
        23 => {
            let mut x = AerisFilter::new(s, AERIS).unwrap();
            if mode == 1 {
                assert!(
                    x.try_insert_many(s, &keys, &mut w)
                        .unwrap()
                        .iter()
                        .all(|result| *result == AerisInsert::Inserted)
                );
            } else {
                for k in &keys {
                    assert_eq!(x.try_insert(s, *k, &mut w).unwrap(), AerisInsert::Inserted);
                }
            }
            reserve(s, before, &mut r);
            assert_eq!(x.len(), n as u64);
            if mode == 1 {
                for k in &keys {
                    assert!(x.may_contain(s, *k, &mut w).unwrap());
                    checked(&mut r, *k);
                }
                assert!(
                    x.remove_known_present_many(s, &keys, &keys, &mut w)
                        .unwrap()
                        .iter()
                        .all(|yes| *yes)
                );
            } else {
                for (i, k) in keys.iter().enumerate() {
                    assert!(x.may_contain(s, *k, &mut w).unwrap());
                    assert!(x.remove_known_present(s, *k, &keys[i..], &mut w).unwrap());
                    checked(&mut r, *k);
                }
            }
            assert!(x.is_empty());
            let mut probe = AerisFilter::new(s, AERIS_PROBE).unwrap();
            let backing = [272, 901];
            for k in backing {
                assert_eq!(
                    probe.try_insert(s, k, &mut w).unwrap(),
                    AerisInsert::Inserted
                );
            }
            assert!(probe.may_contain(s, 277, &mut w).unwrap());
            assert_eq!(
                probe
                    .refine_false_positive(s, 277, 277, &backing, &mut w)
                    .unwrap(),
                AerisRefinement::Refined
            );
            assert!(!probe.may_contain(s, 277, &mut w).unwrap());
            for k in backing {
                assert!(probe.may_contain(s, k, &mut w).unwrap());
            }
            reserve(s, before, &mut r);
            r.work = probe.refinement_count();
        }
        24 => graph(s, &keys, mode, &mut w, &mut r, before),
        25 => {
            let mut x =
                FrozenPhobic::build(s, keys.clone(), PhobicBuildConfig::default(), &mut w).unwrap();
            verify_phobic(s, &x, &keys, &mut w);
            let old = x.identity();
            let replacement: Vec<_> = keys.iter().map(|k| k + 1).collect();
            x.replace(s, replacement.clone(), PhobicBuildConfig::default(), &mut w)
                .unwrap();
            assert_ne!(x.identity(), old);
            assert!(s.validate(old).is_err());
            reserve(s, before, &mut r);
            r.work = x.stats().key_checks;
            verify_phobic(s, &x, &replacement, &mut w);
            for k in &keys {
                checked(&mut r, *k);
            }
        }
        _ => unreachable!(),
    }
    assert_eq!(r.verified, n as u32);
    r
}
fn verify_phobic(s: &dyn Storage, x: &FrozenPhobic<u64>, keys: &[u64], w: &mut Workspace) {
    let mut indices: Vec<_> = keys
        .iter()
        .map(|k| x.index(s, k, w).unwrap().unwrap())
        .collect();
    indices.sort_unstable();
    assert_eq!(indices, (0..keys.len() as u64).collect::<Vec<_>>());
}
fn rateless(s: &mut dyn Storage, keys: &[u64], w: &mut Workspace, r: &mut Report, before: u64) {
    let n = keys.len() as u32;
    let mut source = RatelessEncoder::new(s, 40, 1234, n, 2048).unwrap();
    let mut target = RatelessEncoder::new(s, 41, 1234, n, 2048).unwrap();
    let targets: Vec<_> = keys
        .iter()
        .skip(1)
        .copied()
        .chain([keys[keys.len() - 1] + 2])
        .collect();
    source.add_sorted(s, keys, w).unwrap();
    target.add_sorted(s, &targets, w).unwrap();
    let mut decoder = RatelessDecoder::new(
        s,
        DecodeConfig {
            source_version: 40,
            target_version: 41,
            seed: 1234,
            source_items: n,
            target_items: n,
            max_symbols: 2048,
            max_differences: 2,
        },
    )
    .unwrap();
    let mut pending = None;
    for _ in 0..16384 {
        match decoder.status() {
            DecodeStatus::Complete => break,
            DecodeStatus::AwaitingSymbol => {
                if pending.is_none() {
                    let p = source.next(s, 4096, w).unwrap();
                    assert!(p.work <= 4096);
                    r.work += p.work as u64;
                    pending = p.symbol;
                }
                if let Some(left) = pending {
                    let p = target.next(s, 4096, w).unwrap();
                    assert!(p.work <= 4096);
                    r.work += p.work as u64;
                    if let Some(right) = p.symbol {
                        decoder.feed(s, left, right, w).unwrap();
                        pending = None;
                    }
                }
            }
            DecodeStatus::Working => {
                let p = decoder.advance(s, 4096, w).unwrap();
                assert!(p.work <= 4096);
                r.work += p.work as u64;
            }
            other => panic!("unexpected bounded decode outcome {other:?}"),
        }
    }
    assert_eq!(decoder.status(), DecodeStatus::Complete);
    assert_eq!(decoder.recovered(), 2);
    let mut actual: Vec<_> = (0..2)
        .map(|i| decoder.difference(s, i, w).unwrap().unwrap())
        .collect();
    actual.sort_unstable();
    assert_eq!(actual, vec![(keys[0], 1), (targets[targets.len() - 1], -1)]);
    reserve(s, before, r);
    for k in keys {
        checked(r, *k);
    }
}
fn graph(
    s: &mut dyn Storage,
    keys: &[u64],
    mode: u8,
    w: &mut Workspace,
    r: &mut Report,
    before: u64,
) {
    let n = keys.len();
    let mut x = ExternalGraphSketch::new(s, n as u32 + 1, 107).unwrap();
    let updates: Vec<_> = (0..n)
        .map(|i| EdgeUpdate {
            u: if mode == 0 { i as u32 } else { 0 },
            v: i as u32 + 1,
            change: EdgeChange::Insert,
        })
        .collect();
    for chunk in updates.chunks(256) {
        r.work += x.ingest(s, chunk, w).unwrap().endpoint_updates as u64;
    }
    while x.pending_endpoints() != 0 {
        let p = x.flush(s, 128, w).unwrap();
        assert!(p.groups_visited <= 128);
        r.work += p.groups_visited as u64;
    }
    reserve(s, before, r);
    verify_graph(s, &x, n, mode, true, w);
    let deletions: Vec<_> = updates
        .iter()
        .map(|e| EdgeUpdate {
            change: EdgeChange::Delete,
            ..*e
        })
        .collect();
    for chunk in deletions.chunks(256) {
        r.work += x.ingest(s, chunk, w).unwrap().endpoint_updates as u64;
    }
    while x.pending_endpoints() != 0 {
        let p = x.flush(s, 128, w).unwrap();
        r.work += p.groups_visited as u64;
    }
    verify_graph(s, &x, n, mode, false, w);
    assert_eq!(x.revision(), 2 * n.div_ceil(256) as u64);
    for k in keys {
        checked(r, *k);
    }
}
fn verify_graph(
    s: &dyn Storage,
    x: &ExternalGraphSketch,
    n: usize,
    mode: u8,
    live: bool,
    w: &mut Workspace,
) {
    let mut scratch = CutScratch::new();
    if mode == 0 {
        let vertices: Vec<_> = (0..n as u32).collect();
        let prefixes: Vec<_> = (1..=n as u32).collect();
        let mut actual = vec![CutSample::NoSample; n];
        x.sample_prefixes(s, &vertices, &prefixes, &mut actual, &mut scratch, w)
            .unwrap();
        for (i, sample) in actual.into_iter().enumerate() {
            assert_eq!(
                sample,
                if live {
                    CutSample::Edge {
                        u: i as u32,
                        v: i as u32 + 1,
                    }
                } else {
                    CutSample::NoSample
                }
            );
        }
    } else {
        for leaf in 1..=n as u32 {
            let sample = x.sample_cut(s, &[leaf], &mut scratch, w).unwrap().sample;
            assert_eq!(
                sample,
                if live {
                    CutSample::Edge { u: 0, v: leaf }
                } else {
                    CutSample::NoSample
                }
            );
        }
    }
}

#[cfg(test)]
mod bulk_tests {
    use super::*;
    #[test]
    fn range_bulk_mode_one_preserves_reports_and_reclaims_blocks() {
        let mut arena = Arena::format(cdk_rsx_platform::VecMemory::new()).unwrap();
        for kind in [2, 15, 23] {
            for n in [1, 32, 256, 1024] {
                for start in [17, 7999, 96784] {
                    let actual = run(&mut arena, kind, 1, n, start);
                    assert_eq!(actual.items, n as u32);
                    assert_eq!(actual.verified, n as u32);
                    assert_eq!(
                        actual.checksum,
                        (0..n as u64).map(|i| 2 * (start + i) + 2).sum::<u64>()
                    );
                    assert!(actual.reserved_blocks > 0);
                    assert_eq!(arena.root().allocated_blocks(), 0);
                    if n <= 32 {
                        let scalar = run(&mut arena, kind, 0, n, start);
                        assert_eq!(
                            (
                                actual.items,
                                actual.verified,
                                actual.checksum,
                                actual.work,
                                actual.reserved_blocks
                            ),
                            (
                                scalar.items,
                                scalar.verified,
                                scalar.checksum,
                                scalar.work,
                                scalar.reserved_blocks
                            )
                        );
                        assert_eq!(arena.root().allocated_blocks(), 0);
                    }
                }
            }
        }
    }
}
