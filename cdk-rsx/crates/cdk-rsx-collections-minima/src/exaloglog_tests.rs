use super::*;
use crate::{Arena, FixedBytes, NodeBuffer};
use cdk_rsx_platform::VecMemory;

fn state<const P: u8>(sketch: &ExaLogLog<u64, P>, storage: &dyn Storage) -> Vec<u32> {
    let mut encoded = vec![0; ExaLogLog::<u64, P>::PAYLOAD_BYTES];
    if sketch.allocated_blocks() != 0 {
        sketch.collection.read_at(storage, 0, &mut encoded).unwrap();
    }
    encoded
        .chunks_exact(4)
        .map(|x| u32::from_le_bytes(x.try_into().unwrap()))
        .collect()
}

#[test]
fn hash_split_and_finite_probability_distribution_match_paper() {
    type E = ExaLogLog<u64, 10>;
    let max_leading = 64 - 10 - 2;
    for leading in 0..=max_leading {
        for index in [0u64, 1, 1023] {
            for suffix in 0..4u64 {
                let hash = (if leading == max_leading {
                    0
                } else {
                    1u64 << (63 - leading)
                }) | (index << 2)
                    | suffix;
                assert_eq!(
                    E::split_hash(hash),
                    (index as usize, leading * 4 + suffix as u32 + 1)
                );
            }
        }
    }
    let total: f64 = (1..=E::MAX_UPDATE)
        .map(|k| 2f64.powi(-(E::phi(k) as i32)))
        .sum();
    assert!((total - 1.0).abs() < 1e-15);
    assert_eq!(E::split_hash(0), (0, E::MAX_UPDATE - 3));
    assert_eq!(E::split_hash(3), (0, E::MAX_UPDATE));
}

#[test]
fn register_updates_equal_exact_event_set_and_are_commutative() {
    let mut seen = [false; 256];
    seen[0] = true; // Algorithm 2's initial sentinel, ignored by the PMF.
    let mut register = 0;
    let mut order: Vec<u32> = (1..=220).collect();
    let mut rng = 0x2e3f_6d88_1177_5291u64;
    for index in (1..order.len()).rev() {
        rng = rng.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        order.swap(index, (rng as usize) % (index + 1));
    }
    for update in order {
        seen[update as usize] = true;
        register = update_register(register, update);
        let max = seen.iter().rposition(|&s| s).unwrap();
        let mut reference = (max as u32) << 24;
        for distance in 1..=24usize {
            if max >= distance && seen[max - distance] {
                reference |= 1 << (24 - distance);
            }
        }
        assert_eq!(register, reference);
        assert!(ExaLogLog::<u64, 8>::valid_register(register));
        assert_eq!(update_register(register, update), register);
    }
    // Equal maxima with different history are combined by OR, while a plain
    // numeric maximum loses real information in the second register.
    let a = update_register(update_register(0, 31), 29);
    let b = update_register(update_register(0, 31), 30);
    assert_ne!(merge_register(a, b), a.max(b));
    assert_eq!(merge_register(a, b), merge_register(b, a));
}

#[test]
fn stable_observation_matches_independent_per_register_event_sets() {
    type E = ExaLogLog<u64, 8>;
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut sketch = E::new(&mut arena, 19).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut events = vec![std::collections::BTreeSet::from([0u32]); E::REGISTER_COUNT];
    for key in 0..5000u64 {
        sketch.observe(&mut arena, &key, &mut workspace).unwrap();
        let hash = crate::hash::xxh64(&key.to_le_bytes(), 19);
        let index = ((hash / 4) % 256) as usize;
        let high = hash / 1024;
        let leading = if high == 0 {
            54
        } else {
            high.leading_zeros() - 10
        };
        let value = leading * 4 + (hash % 4) as u32 + 1;
        events[index].insert(value);
    }
    let reference: Vec<u32> = events
        .into_iter()
        .map(|events| {
            let max = *events.last().unwrap();
            if max == 0 {
                return 0;
            }
            let mut encoded = max << 24;
            for &k in events.range(max.saturating_sub(24)..max) {
                encoded |= 1 << (24 - (max - k));
            }
            encoded
        })
        .collect();
    assert_eq!(state(&sketch, &arena), reference);
    for key in (0..5000).rev() {
        assert!(!sketch.observe(&mut arena, &key, &mut workspace).unwrap());
    }
    assert_eq!(state(&sketch, &arena), reference);
}

#[test]
fn grouped_observations_preserve_scalar_registers_estimates_and_rejections() {
    fn check<const P: u8>() {
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let mut scalar = ExaLogLog::<u64, P>::new(&mut arena, 19).unwrap();
        let mut batch = ExaLogLog::<u64, P>::new(&mut arena, 19).unwrap();
        let mut buffer = NodeBuffer::new();
        let mut workspace = buffer.workspace();
        let mut scratch = [ExaLogLogBatchEntry::default(); 137];
        let keys: Vec<_> = (0..5000).map(|i| (i * 197) % 1231).collect();
        for keys in keys.chunks(scratch.len()) {
            let before = state(&batch, &arena);
            for key in keys {
                scalar.observe(&mut arena, key, &mut workspace).unwrap();
            }
            let stats = batch
                .observe_many(&mut arena, keys, &mut scratch, &mut workspace)
                .unwrap();
            let after = state(&batch, &arena);
            assert_eq!(stats.observations as usize, keys.len());
            assert_eq!(
                stats.registers_changed as usize,
                before.iter().zip(&after).filter(|(a, b)| a != b).count()
            );
            assert_eq!(after, state(&scalar, &arena));
            assert_eq!(
                batch.estimate(&arena, &mut workspace).unwrap(),
                scalar.estimate(&arena, &mut workspace).unwrap()
            );
        }
        let before = state(&batch, &arena);
        assert!(
            batch
                .observe_many(&mut arena, &[1, 2], &mut scratch[..1], &mut workspace)
                .is_err()
        );
        let oversized = vec![0; EXALOGLOG_MAX_BATCH + 1];
        assert!(
            batch
                .observe_many(&mut arena, &oversized, &mut scratch, &mut workspace)
                .is_err()
        );
        assert_eq!(state(&batch, &arena), before);
        let mut foreign = Arena::format(VecMemory::new()).unwrap();
        assert!(
            batch
                .observe_many(&mut foreign, &[1], &mut scratch, &mut workspace)
                .is_err()
        );
        assert_eq!(
            batch
                .observe_many(&mut arena, &[], &mut [], &mut workspace)
                .unwrap(),
            ExaLogLogBatch::default()
        );
    }
    check::<4>();
    check::<10>();
    check::<14>();
}

struct ObservedMemory {
    memory: VecMemory,
    reads: std::rc::Rc<std::cell::RefCell<Vec<(u64, usize)>>>,
    writes: std::rc::Rc<std::cell::RefCell<Vec<(u64, usize)>>>,
    write_budget: std::rc::Rc<std::cell::Cell<Option<usize>>>,
}
// SAFETY: owns the sole provider; shared fields are diagnostics/fault injection.
unsafe impl cdk_rsx_platform::Memory for ObservedMemory {
    fn len(&self) -> u64 {
        self.memory.len()
    }
    fn grow_to(&mut self, bytes: u64) -> Result<()> {
        self.memory.grow_to(bytes)
    }
    fn read(&self, at: u64, output: &mut [u8]) -> Result<()> {
        self.reads.borrow_mut().push((at, output.len()));
        self.memory.read(at, output)
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> Result<()> {
        if let Some(left) = self.write_budget.get() {
            if left == 0 {
                return Err(Error::Capacity);
            }
            self.write_budget.set(Some(left - 1));
        }
        self.writes.borrow_mut().push((at, bytes.len()));
        self.memory.write(at, bytes)
    }
}

#[test]
fn grouped_observations_read_each_page_once_and_late_write_faults_trap() {
    type E = ExaLogLog<u64, 14>;
    let reads = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let writes = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let budget = std::rc::Rc::new(std::cell::Cell::new(None));
    let mut arena = Arena::format(ObservedMemory {
        memory: VecMemory::new(),
        reads: reads.clone(),
        writes: writes.clone(),
        write_budget: budget.clone(),
    })
    .unwrap();
    let mut sketch = E::new(&mut arena, 19).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    sketch
        .observe(&mut arena, &u64::MAX, &mut workspace)
        .unwrap();
    let keys: Vec<u64> = (0..1000).collect();
    let mut scratch = vec![ExaLogLogBatchEntry::default(); keys.len()];
    let mut bounds = std::collections::BTreeMap::<usize, (usize, usize)>::new();
    for key in &keys {
        let (index, _) = E::split_hash(crate::hash::xxh64(&key.to_le_bytes(), 19));
        bounds
            .entry(index / (NODE_BYTES / 4))
            .and_modify(|(low, high)| {
                *low = (*low).min(index);
                *high = (*high).max(index);
            })
            .or_insert((index, index));
    }
    reads.borrow_mut().clear();
    writes.borrow_mut().clear();
    let stats = sketch
        .observe_many(&mut arena, &keys, &mut scratch, &mut workspace)
        .unwrap();
    assert_eq!(stats.pages_read as usize, bounds.len());
    assert_eq!(reads.borrow().len(), bounds.len());
    assert_eq!(writes.borrow().len(), stats.pages_written as usize);
    for (&(at, len), &(low, high)) in reads.borrow().iter().zip(bounds.values()) {
        assert_eq!(at % 65536, low as u64 * 4);
        assert_eq!(len, (high - low + 1) * 4);
    }
    writes.borrow_mut().clear();
    let duplicate = sketch
        .observe_many(&mut arena, &keys, &mut scratch, &mut workspace)
        .unwrap();
    assert_eq!(duplicate.registers_changed, 0);
    assert_eq!(duplicate.pages_written, 0);
    assert!(writes.borrow().is_empty());
    budget.set(Some(1));
    let fresh: Vec<u64> = (10000..11000).collect();
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = sketch.observe_many(&mut arena, &fresh, &mut scratch, &mut workspace);
        }))
        .is_err(),
        "late mutation failure must trap; native bytes have no undo journal"
    );
}

#[test]
fn estimates_read_only_active_register_bytes_at_every_precision() {
    fn check<const P: u8>() {
        let reads = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let mut arena = Arena::format(ObservedMemory {
            memory: VecMemory::new(),
            reads: reads.clone(),
            writes: std::rc::Rc::new(std::cell::RefCell::new(Vec::new())),
            write_budget: std::rc::Rc::new(std::cell::Cell::new(None)),
        })
        .unwrap();
        let mut sketch = ExaLogLog::<u64, P>::new(&mut arena, 17).unwrap();
        let mut buffer = NodeBuffer::new();
        let mut workspace = buffer.workspace();
        sketch.observe(&mut arena, &1, &mut workspace).unwrap();
        reads.borrow_mut().clear();
        assert!(sketch.estimate(&arena, &mut workspace).unwrap().estimate > 0.0);
        let reads = reads.borrow();
        assert_eq!(reads.len(), ExaLogLog::<u64, P>::PAGE_COUNT);
        assert_eq!(
            reads.iter().map(|r| r.1).sum::<usize>(),
            ExaLogLog::<u64, P>::PAYLOAD_BYTES
        );
        assert!(
            reads
                .iter()
                .all(|&(at, len)| at % NODE_BYTES as u64 == 0 && len <= NODE_BYTES)
        );
    }
    check::<4>();
    check::<8>();
    check::<9>();
    check::<10>();
    check::<14>();
}

#[test]
fn likelihood_coefficients_equal_direct_pmf() {
    type E = ExaLogLog<u64, 8>;
    let mut registers = Vec::new();
    for list in [
        vec![],
        vec![1],
        vec![9, 7, 3],
        vec![40, 39, 25],
        vec![E::MAX_UPDATE, E::MAX_UPDATE - 1],
    ] {
        registers.push(list.into_iter().fold(0, update_register));
    }
    for rate in [0.001f64, 0.25, 1.0, 10.0, 1000.0] {
        let mut coefficients = Coefficients::default();
        let mut direct = 0.0;
        for &r in &registers {
            E::add_coefficients(r, &mut coefficients);
            let max = r >> 24;
            if max == 0 {
                direct -= rate;
                continue;
            }
            let probability = |k: u32| 2f64.powi(-(E::phi(k) as i32));
            direct += (-(-rate * probability(max)).exp_m1()).ln();
            direct -= rate * ((max + 1)..=E::MAX_UPDATE).map(probability).sum::<f64>();
            for k in max.saturating_sub(24).max(1)..max {
                let p = rate * probability(k);
                if r & (1 << (24 - (max - k))) != 0 {
                    direct += (-(-p).exp_m1()).ln();
                } else {
                    direct -= p;
                }
            }
        }
        let alpha = coefficients.alpha as f64 / 2f64.powi(56);
        let compressed = -rate * alpha
            + coefficients
                .beta
                .iter()
                .enumerate()
                .filter(|(_, count)| **count != 0)
                .map(|(j, count)| {
                    f64::from(*count) * (-(-rate * 2f64.powi(-(j as i32))).exp_m1()).ln()
                })
                .sum::<f64>();
        assert!((compressed - direct).abs() < 1e-10, "rate={rate}");
    }
}

#[test]
fn overlapping_union_matches_replay_and_rejects_config_changes() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut a = ExaLogLog::<u64, 8>::new(&mut arena, 3).unwrap();
    let mut b = ExaLogLog::<u64, 8>::new(&mut arena, 3).unwrap();
    let mut union = ExaLogLog::<u64, 8>::new(&mut arena, 3).unwrap();
    let mut first = NodeBuffer::new();
    let mut second = NodeBuffer::new();
    let (mut wa, mut wb) = (first.workspace(), second.workspace());
    for key in 0..5000 {
        a.observe(&mut arena, &key, &mut wa).unwrap();
    }
    for key in 2500..7500 {
        b.observe(&mut arena, &key, &mut wa).unwrap();
    }
    for key in 0..7500 {
        union.observe(&mut arena, &key, &mut wa).unwrap();
    }
    a.merge(&mut arena, &b, &mut wb, &mut wa).unwrap();
    assert_eq!(state(&a, &arena), state(&union, &arena));
    assert_eq!(
        a.merge(&mut arena, &b, &mut wb, &mut wa)
            .unwrap()
            .pages_written,
        0
    );
    let before = state(&a, &arena);
    let seed = ExaLogLog::<u64, 8>::new(&mut arena, 4).unwrap();
    let count = ExaLogLog::<u64, 9>::new(&mut arena, 3).unwrap();
    let key = ExaLogLog::<FixedBytes<8>, 8>::new(&mut arena, 3).unwrap();
    assert!(a.merge(&mut arena, &seed, &mut wb, &mut wa).is_err());
    assert!(a.merge(&mut arena, &count, &mut wb, &mut wa).is_err());
    assert!(a.merge(&mut arena, &key, &mut wb, &mut wa).is_err());
    let mut foreign = Arena::format(VecMemory::new()).unwrap();
    let external = ExaLogLog::<u64, 8>::new(&mut foreign, 3).unwrap();
    assert!(a.merge(&mut arena, &external, &mut wb, &mut wa).is_err());
    assert!(a.observe(&mut foreign, &2, &mut wa).is_err());
    assert_eq!(state(&a, &arena), before);
}

#[test]
fn empty_saturated_corrupt_and_physical_boundaries() {
    fn admitted<T: NyxusData>() {}
    admitted::<ExaLogLog<u64>>();
    type E = ExaLogLog<u64, 14>;
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut sketch = E::new(&mut arena, 0).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    assert_eq!(
        sketch.estimate(&arena, &mut workspace).unwrap().estimate,
        0.0
    );
    assert_eq!(sketch.allocated_blocks(), 0);
    sketch.observe(&mut arena, &0, &mut workspace).unwrap();
    assert_eq!(E::PAYLOAD_BYTES, 65_536);
    assert_eq!(sketch.allocated_blocks(), 1);
    let saturated = (E::MAX_UPDATE << 24) | 0xff_ffff;
    for page in 0..16 {
        for encoded in workspace.bytes_mut().chunks_exact_mut(4) {
            encoded.copy_from_slice(&saturated.to_le_bytes());
        }
        sketch
            .collection
            .write_node(&mut arena, page, workspace.bytes())
            .unwrap();
    }
    let estimate = sketch.estimate(&arena, &mut workspace).unwrap();
    assert_eq!(estimate.status, ExaLogLogStatus::HashSpaceSaturated);
    assert_eq!(estimate.saturated_registers, E::REGISTER_COUNT as u32);
    assert_eq!(estimate.estimate, f64::INFINITY);
    sketch
        .collection
        .write_at(&mut arena, 0, &1u32.to_le_bytes())
        .unwrap();
    assert_eq!(
        sketch.estimate(&arena, &mut workspace).unwrap_err(),
        Error::Corrupt("ExaLogLog register")
    );
    sketch.clear(&mut arena).unwrap();
    assert_eq!(arena.root().allocated_blocks(), 0);
    assert_ne!(E::CONTRACT, ExaLogLog::<u64, 8>::CONTRACT);
}

#[test]
fn seeded_ensemble_cardinality_estimation() {
    for count in [1u64, 100, 10_000] {
        let mut error = 0.0;
        let mut squared_error = 0.0;
        for seed in 0..32u64 {
            let mut arena = Arena::format(VecMemory::new()).unwrap();
            let mut sketch = ExaLogLog::<u64, 8>::new(&mut arena, seed).unwrap();
            let mut buffer = NodeBuffer::new();
            let mut workspace = buffer.workspace();
            for key in 0..count {
                sketch.observe(&mut arena, &key, &mut workspace).unwrap();
            }
            let estimate = sketch.estimate(&arena, &mut workspace).unwrap().estimate;
            let delta = estimate / count as f64 - 1.0;
            error += delta;
            squared_error += delta * delta;
        }
        assert!(
            (error / 32.0).abs() < 0.025,
            "n={count}, bias={}",
            error / 32.0
        );
        assert!((squared_error / 32.0).sqrt() < 0.055, "n={count}");
    }
}

#[test]
fn grouped_history_coefficients_equal_scalar_integer_oracle() {
    fn check<const P: u8>() {
        type E<const P: u8> = ExaLogLog<u64, P>;
        let bits = 64 - u32::from(P);
        let mut rng = 0x682e_4c1a_d937_b50fu64;
        for maximum in 0..=E::<P>::MAX_UPDATE {
            for sample in 0..128 {
                rng = rng.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                let mut history = match sample {
                    0 => 0,
                    1 => HISTORY_MASK,
                    2..=25 => 1 << (sample - 2),
                    _ => rng as u32 & HISTORY_MASK,
                };
                if maximum == 0 {
                    history = 0;
                } else if maximum <= D {
                    let sentinel = 1 << (D - maximum);
                    history = (history & !(sentinel - 1)) | sentinel;
                }
                let register = (maximum << D) | history;
                assert!(E::<P>::valid_register(register));
                let mut grouped = Coefficients::default();
                E::<P>::add_coefficients(register, &mut grouped);
                let mut reference = Coefficients::default();
                if maximum == 0 {
                    reference.alpha += 1u128 << bits;
                } else {
                    let j = E::<P>::phi(maximum);
                    let remaining = ((1 - i32::from(T) + j as i32) << T) as u32 - maximum;
                    reference.alpha += u128::from(remaining) << (bits - j);
                    reference.beta[j as usize] += 1;
                    for k in maximum.saturating_sub(D).max(1)..maximum {
                        let j = E::<P>::phi(k);
                        if register & (1 << (D - (maximum - k))) == 0 {
                            reference.alpha += 1u128 << (bits - j);
                        } else {
                            reference.beta[j as usize] += 1;
                        }
                    }
                }
                assert_eq!(
                    grouped.alpha, reference.alpha,
                    "P={P}, register={register:#x}"
                );
                assert_eq!(
                    grouped.beta, reference.beta,
                    "P={P}, register={register:#x}"
                );
            }
        }
    }
    check::<4>();
    check::<8>();
    check::<10>();
    check::<14>();
}
