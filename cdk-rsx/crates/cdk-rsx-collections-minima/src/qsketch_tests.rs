use super::*;
use crate::hash::xxh64;
use crate::{Arena, FixedBytes, NodeBuffer};
use cdk_rsx_platform::VecMemory;

struct Weights;
impl ImmutableWeight<u64> for Weights {
    const CONTRACT: [u8; 32] = crate::contract("test-weights", &["1+(key%31)/4"], &[]);
    fn weight(key: &u64) -> f64 {
        1.0 + (key % 31) as f64 / 4.0
    }
}
struct BadWeights;
impl ImmutableWeight<u64> for BadWeights {
    const CONTRACT: [u8; 32] = crate::contract("bad-test-weights", &["invalid"], &[]);
    fn weight(key: &u64) -> f64 {
        [0.0, -1.0, f64::NAN, f64::INFINITY][(*key % 4) as usize]
    }
}
struct ExtremeWeights;
impl ImmutableWeight<u64> for ExtremeWeights {
    const CONTRACT: [u8; 32] = crate::contract("extreme-test-weights", &["subnormal-or-max"], &[]);
    fn weight(key: &u64) -> f64 {
        if *key == 0 {
            f64::from_bits(1)
        } else {
            f64::MAX
        }
    }
}

// Unconditionally evaluate the original two-logarithm definition: this
// deliberately does not use either observation gate or the production helper.
fn reference_rank(uniform: f64, log_weight: f64) -> u8 {
    let log_exponential = (-uniform.ln()).log2() - log_weight;
    let rank = (-log_exponential).floor().clamp(-127.0, 127.0) as i16;
    (rank + 127) as u8
}

fn bytes<K: FixedKey, const M: usize, W: ImmutableWeight<K>>(
    sketch: &QSketch<K, M, W>,
    storage: &dyn Storage,
) -> Vec<u8> {
    let mut bytes = vec![0; M];
    if sketch.allocated_blocks() != 0 {
        sketch.collection.read_at(storage, 0, &mut bytes).unwrap();
    }
    bytes
}

#[test]
fn immutable_weights_follow_paper_quantization_and_duplicates() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut sketch = QSketch::<u64, 64, Weights>::new(&mut arena, 7).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut reference = vec![0u8; 64];
    for key in 0..100u64 {
        sketch.observe(&mut arena, &key, &mut workspace).unwrap();
        let hash = xxh64(&key.to_le_bytes(), 7);
        for register in 0..64u64 {
            let mut input = hash.to_le_bytes().to_vec();
            input.extend(register.to_le_bytes());
            let hash = xxh64(&input, 7 ^ 0x5153_6b65_7463_6831);
            let u = ((hash >> 12) as f64 + 0.5) / 2f64.powi(52);
            let sample = -u.ln() / Weights::weight(&key);
            let rank = (-sample.log2()).floor() as i16;
            reference[register as usize] = reference[register as usize].max((rank + 127) as u8);
        }
    }
    assert_eq!(bytes(&sketch, &arena), reference);
    let before = sketch.estimate(&arena, &mut workspace).unwrap();
    for key in (0..100).rev() {
        assert_eq!(
            sketch
                .observe(&mut arena, &key, &mut workspace)
                .unwrap()
                .pages_written,
            0
        );
    }
    assert_eq!(sketch.estimate(&arena, &mut workspace).unwrap(), before);
}

#[test]
fn conservative_uniform_bound_preserves_all_rank_and_weight_ranges() {
    type Q = QSketch<u64, 16>;
    for weight in [
        f64::from_bits(1),
        f64::MIN_POSITIVE,
        2f64.powi(-130),
        2f64.powi(-127),
        0.001,
        0.75,
        1.0,
        8.0,
        2f64.powi(127),
        2f64.powi(130),
        f64::MAX,
    ] {
        for old in 0..254u8 {
            let threshold = weight * 2f64.powi(126 - i32::from(old));
            let lane = ((-threshold).exp() * 4_503_599_627_370_496.0) as u64;
            for lane in [
                0,
                1,
                lane.saturating_sub(2),
                lane.saturating_sub(1),
                lane,
                lane.saturating_add(1),
                lane.saturating_add(2),
                (1 << 51) - 1,
                (1 << 52) - 1,
            ] {
                if lane >= 1 << 52 {
                    continue;
                }
                let uniform = (lane as f64 + 0.5) / 4_503_599_627_370_496.0;
                let bound = weight * Q::increase_scale(old);
                if 1.0 - uniform > bound || -uniform.ln() > bound {
                    assert!(reference_rank(uniform, weight.log2()) <= old);
                }
            }
        }
    }
}

#[test]
fn multi_page_observations_match_unskipped_hash_and_rank_bytes() {
    type Q = QSketch<u64, 4099, Weights>;
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut sketch = Q::new(&mut arena, 91).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut reference = vec![0; Q::REGISTER_COUNT];
    for key in (0..80u64).chain((0..80u64).rev()) {
        let key_hash = xxh64(&key.to_le_bytes(), 91);
        let log_weight = Weights::weight(&key).log2();
        for (index, old) in reference.iter_mut().enumerate() {
            let mut identity = [0; 16];
            identity[..8].copy_from_slice(&key_hash.to_le_bytes());
            identity[8..].copy_from_slice(&(index as u64).to_le_bytes());
            let hash = xxh64(&identity, 91 ^ 0x5153_6b65_7463_6831);
            let uniform = ((hash >> 12) as f64 + 0.5) / 4_503_599_627_370_496.0;
            *old = (*old).max(reference_rank(uniform, log_weight));
        }
        let stats = sketch.observe(&mut arena, &key, &mut workspace).unwrap();
        assert_eq!(stats.pages_read, 2);
        assert_eq!(bytes(&sketch, &arena), reference);
    }
}

#[test]
fn second_log_gate_matches_ungated_ranks_at_quantization_boundaries() {
    type Q = QSketch<u64, 16>;
    for exponent in [-1074, -1022, -512, -128, -1, 0, 1, 128, 512, 1023] {
        let weight = 2f64.powi(exponent);
        for weight in [weight.next_down(), weight, weight.next_up()] {
            if !weight.is_finite() || weight <= 0.0 {
                continue;
            }
            let log_weight = weight.log2();
            for old in 0..254u8 {
                let bound = weight * Q::increase_scale(old);
                let threshold = weight * 2f64.powi(126 - i32::from(old));
                let uniform = (-threshold).exp();
                for uniform in [
                    uniform.next_down(),
                    uniform,
                    uniform.next_up(),
                    f64::from_bits(0x3fefffffffffffff),
                    0.5,
                    0.1,
                ] {
                    if !(0.0..1.0).contains(&uniform) || uniform == 0.0 {
                        continue;
                    }
                    let expected = reference_rank(uniform, log_weight);
                    let exponential = -uniform.ln();
                    if 1.0 - uniform > bound || exponential > bound {
                        assert!(expected <= old, "weight={weight:e} old={old} u={uniform:e}");
                    } else {
                        assert_eq!(Q::rank_exponential(exponential, log_weight), expected);
                    }
                }
            }
        }
    }
}

#[test]
fn seeded_heterogeneous_weight_estimates_match_distinct_sum() {
    let truth: f64 = (0..600u64).map(|key| Weights::weight(&key)).sum();
    let mut squared_error = 0.0;
    let mut bias = 0.0;
    for seed in 0..24 {
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let mut sketch = QSketch::<u64, 256, Weights>::new(&mut arena, seed).unwrap();
        let mut buffer = NodeBuffer::new();
        let mut workspace = buffer.workspace();
        for key in 0..600 {
            sketch.observe(&mut arena, &key, &mut workspace).unwrap();
        }
        let estimate = sketch.estimate(&arena, &mut workspace).unwrap();
        assert_eq!(estimate.status, QSketchStatus::Estimated);
        let error = estimate.estimate / truth - 1.0;
        squared_error += error * error;
        bias += error;
    }
    assert!((squared_error / 24.0).sqrt() < 0.10);
    assert!((bias / 24.0).abs() < 0.035);
}

#[test]
fn exact_merge_and_contract_rejection_preserve_state() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut a = QSketch::<u64, 128, Weights>::new(&mut arena, 4).unwrap();
    let mut b = QSketch::<u64, 128, Weights>::new(&mut arena, 4).unwrap();
    let mut union = QSketch::<u64, 128, Weights>::new(&mut arena, 4).unwrap();
    let unit = QSketch::<u64, 128>::new(&mut arena, 4).unwrap();
    let other_count = QSketch::<u64, 256, Weights>::new(&mut arena, 4).unwrap();
    let other_key = QSketch::<FixedBytes<8>, 128>::new(&mut arena, 4).unwrap();
    let seed = QSketch::<u64, 128, Weights>::new(&mut arena, 5).unwrap();
    let mut first = NodeBuffer::new();
    let mut second = NodeBuffer::new();
    let (mut wa, mut wb) = (first.workspace(), second.workspace());
    for key in 0..200 {
        a.observe(&mut arena, &key, &mut wa).unwrap();
    }
    for key in 100..300 {
        b.observe(&mut arena, &key, &mut wa).unwrap();
    }
    for key in 0..300 {
        union.observe(&mut arena, &key, &mut wa).unwrap();
    }
    a.merge(&mut arena, &b, &mut wb, &mut wa).unwrap();
    assert_eq!(bytes(&a, &arena), bytes(&union, &arena));
    assert_eq!(
        a.merge(&mut arena, &b, &mut wb, &mut wa)
            .unwrap()
            .pages_written,
        0
    );
    let before = bytes(&a, &arena);
    assert!(a.merge(&mut arena, &unit, &mut wb, &mut wa).is_err());
    assert!(a.merge(&mut arena, &other_count, &mut wb, &mut wa).is_err());
    assert!(a.merge(&mut arena, &other_key, &mut wb, &mut wa).is_err());
    assert!(a.merge(&mut arena, &seed, &mut wb, &mut wa).is_err());
    let mut foreign = Arena::format(VecMemory::new()).unwrap();
    let external = QSketch::<u64, 128, Weights>::new(&mut foreign, 4).unwrap();
    assert!(a.merge(&mut arena, &external, &mut wb, &mut wa).is_err());
    assert!(a.observe(&mut foreign, &0, &mut wa).is_err());
    assert_eq!(bytes(&a, &arena), before);
    assert_ne!(
        QSketch::<u64, 128>::CONTRACT,
        QSketch::<u64, 128, Weights>::CONTRACT
    );
    assert_ne!(QSketch::<u64, 128>::CONTRACT, QSketch::<u64, 256>::CONTRACT);
    assert_ne!(
        QSketch::<u64, 128>::CONTRACT,
        QSketch::<FixedBytes<8>, 128>::CONTRACT
    );
}

#[test]
fn finite_positive_validation_and_censored_ranges() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut invalid = QSketch::<u64, 32, BadWeights>::new(&mut arena, 0).unwrap();
    let mut extreme = QSketch::<u64, 32, ExtremeWeights>::new(&mut arena, 0).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    for key in 0..4 {
        assert!(invalid.observe(&mut arena, &key, &mut workspace).is_err());
    }
    assert_eq!(invalid.allocated_blocks(), 0);
    assert_eq!(arena.root().allocated_blocks(), 0);
    assert_eq!(
        extreme.estimate(&arena, &mut workspace).unwrap().status,
        QSketchStatus::Estimated
    );
    extreme.observe(&mut arena, &0, &mut workspace).unwrap();
    assert_eq!(
        extreme.estimate(&arena, &mut workspace).unwrap().status,
        QSketchStatus::BelowRegisterRange
    );
    extreme.observe(&mut arena, &1, &mut workspace).unwrap();
    let estimate = extreme.estimate(&arena, &mut workspace).unwrap();
    assert_eq!(estimate.status, QSketchStatus::AboveRegisterRange);
    assert_eq!(estimate.estimate, f64::INFINITY);
    extreme.collection.write_at(&mut arena, 0, &[255]).unwrap();
    assert_eq!(
        extreme.estimate(&arena, &mut workspace).unwrap_err(),
        Error::Corrupt("QSketch register")
    );
    extreme.clear(&mut arena).unwrap();
    assert_eq!(arena.root().allocated_blocks(), 0);
}

#[test]
fn truncated_mle_matches_independent_likelihood_maxima() {
    fn log_likelihood(hist: &[u32; 255], c: f64) -> f64 {
        hist.iter()
            .enumerate()
            .filter(|(_, n)| **n != 0)
            .map(|(encoded, n)| {
                let r = encoded as i32 - 127;
                let log_p = if encoded == 0 {
                    -c * 2f64.powi(126)
                } else if encoded == 254 {
                    (-(-c * 2f64.powi(-127)).exp_m1()).ln()
                } else {
                    let z = c * 2f64.powi(-r - 1);
                    -z + (-(-z).exp_m1()).ln()
                };
                f64::from(*n) * log_p
            })
            .sum()
    }
    for bins in [[127usize, 128, 129], [0, 1, 2], [252, 253, 254]] {
        let mut hist = [0u32; 255];
        for (bin, count) in bins.into_iter().zip([100, 200, 100]) {
            hist[bin] = count;
        }
        let estimate = estimate_histogram(&hist, 400).estimate;
        let best = log_likelihood(&hist, estimate);
        for scale in [0.99, 0.99999, 1.00001, 1.01] {
            assert!(best >= log_likelihood(&hist, estimate * scale) - 1e-10);
        }
    }
}

#[test]
fn physical_floor_retained_admission_and_maximum_geometry() {
    fn admitted<T: NyxusData>() {}
    admitted::<QSketch<u64, 64, Weights>>();
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut sketch = QSketch::<u64, 65_536>::new(&mut arena, 0).unwrap();
    let mut buffer = NodeBuffer::new();
    let stats = sketch
        .observe(&mut arena, &0, &mut buffer.workspace())
        .unwrap();
    assert_eq!(stats.pages_read, 16);
    assert_eq!(sketch.allocated_blocks(), 1);
    assert_eq!(arena.root().allocated_blocks(), 1);
}

#[test]
fn partial_register_page_leaves_unused_workspace_bytes_untouched() {
    type Q = QSketch<u64, 19>;
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut left = Q::new(&mut arena, 11).unwrap();
    let mut right = Q::new(&mut arena, 11).unwrap();
    let mut a = NodeBuffer::new();
    let mut b = NodeBuffer::new();
    let (mut wa, mut wb) = (a.workspace(), b.workspace());
    wa.bytes_mut().fill(0xa5);
    left.observe(&mut arena, &42, &mut wa).unwrap();
    assert!(wa.bytes()[19..].iter().all(|&byte| byte == 0xa5));
    wa.bytes_mut().fill(0xa5);
    left.estimate(&arena, &mut wa).unwrap();
    assert!(wa.bytes()[19..].iter().all(|&byte| byte == 0xa5));
    right.observe(&mut arena, &43, &mut wb).unwrap();
    wa.bytes_mut().fill(0xa5);
    wb.bytes_mut().fill(0x5a);
    left.merge(&mut arena, &right, &mut wb, &mut wa).unwrap();
    assert!(wa.bytes()[19..].iter().all(|&byte| byte == 0xa5));
    assert!(wb.bytes()[19..].iter().all(|&byte| byte == 0x5a));
}

#[test]
fn batches_preserve_scalar_weighted_ranks_counts_and_reject_before_allocation() {
    fn check<const M: usize, W: ImmutableWeight<u64>>() {
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let mut scalar = QSketch::<u64, M, W>::new(&mut arena, 91).unwrap();
        let mut batch = QSketch::<u64, M, W>::new(&mut arena, 91).unwrap();
        let mut buffer = NodeBuffer::new();
        let mut w = buffer.workspace();
        let keys: Vec<_> = (0..151).map(|i| i * 197 % 73).collect();
        let mut scratch: [QSketchBatchEntry; 17] = core::array::from_fn(|_| Default::default());
        for keys in keys.chunks(scratch.len()) {
            let mut increases = 0;
            for key in keys {
                increases += scalar
                    .observe(&mut arena, key, &mut w)
                    .unwrap()
                    .registers_increased;
            }
            let stats = batch
                .observe_many(&mut arena, keys, &mut scratch, &mut w)
                .unwrap();
            assert_eq!(stats.registers_increased, increases);
            assert_eq!(stats.pages_read as usize, QSketch::<u64, M, W>::PAGE_COUNT);
            assert!(stats.pages_written <= stats.pages_read);
            assert_eq!(bytes(&batch, &arena), bytes(&scalar, &arena));
        }
        assert_eq!(
            batch.estimate(&arena, &mut w).unwrap(),
            scalar.estimate(&arena, &mut w).unwrap()
        );
        let before = bytes(&batch, &arena);
        assert!(
            batch
                .observe_many(&mut arena, &[1, 2], &mut scratch[..1], &mut w)
                .is_err()
        );
        assert!(
            batch
                .observe_many(
                    &mut arena,
                    &vec![0; QSKETCH_MAX_BATCH + 1],
                    &mut scratch,
                    &mut w
                )
                .is_err()
        );
        let mut foreign = Arena::format(VecMemory::new()).unwrap();
        assert!(
            batch
                .observe_many(&mut foreign, &[1], &mut scratch, &mut w)
                .is_err()
        );
        assert_eq!(bytes(&batch, &arena), before);
        assert_eq!(
            batch
                .observe_many(&mut arena, &[], &mut [], &mut w)
                .unwrap(),
            QSketchUpdate::default()
        );
    }
    check::<19, UnitWeight>();
    check::<4099, Weights>();
    check::<19, ExtremeWeights>();
    struct LaterBad;
    impl ImmutableWeight<u64> for LaterBad {
        const CONTRACT: [u8; 32] = [0; 32];
        fn weight(key: &u64) -> f64 {
            if *key == 1 { f64::NAN } else { 1.0 }
        }
    }
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut q = QSketch::<u64, 19, LaterBad>::new(&mut arena, 0).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut scratch: [QSketchBatchEntry; 2] = core::array::from_fn(|_| Default::default());
    assert!(
        q.observe_many(&mut arena, &[0, 1], &mut scratch, &mut buffer.workspace())
            .is_err()
    );
    assert_eq!(q.allocated_blocks(), 0);
}
