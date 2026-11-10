use super::*;
use crate::{Arena, NodeBuffer};
use cdk_rsx_platform::memory::VecMemory;

fn config() -> DDSketchConfig {
    DDSketchConfig {
        relative_accuracy: 0.01,
        minimum: 0.001,
        maximum: 1e9,
    }
}

#[test]
fn lazy_rooted_descriptor_and_geometry() {
    fn retained<T: NyxusData>() {}
    retained::<DDSketch>();
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut sketch = DDSketch::<2048>::new(&mut arena, config()).unwrap();
    assert_eq!(sketch.allocated_blocks(), 0);
    let mut buffer = NodeBuffer::new();
    let mut ws = buffer.workspace();
    assert_eq!(sketch.quantile(&arena, 1, 2, &mut ws), Ok(None));
    sketch.observe(&mut arena, 0.0, &mut ws).unwrap();
    assert_eq!(sketch.quantile(&arena, 1, 2, &mut ws), Ok(Some(0.0)));
    assert_eq!(sketch.allocated_blocks(), 0);
    sketch.observe(&mut arena, 2.0, &mut ws).unwrap();
    assert_eq!(sketch.allocated_blocks(), 1);
    sketch.clear(&mut arena).unwrap();
    assert!(sketch.is_empty());
    assert_eq!(sketch.allocated_blocks(), 0);
    assert_ne!(DDSketch::<2048>::CONTRACT, DDSketch::<4096>::CONTRACT);
}

#[test]
fn validates_configuration_without_claiming_payload() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    for c in [
        DDSketchConfig {
            relative_accuracy: f64::NAN,
            ..config()
        },
        DDSketchConfig {
            relative_accuracy: 0.0,
            ..config()
        },
        DDSketchConfig {
            minimum: 0.0,
            ..config()
        },
        DDSketchConfig {
            maximum: f64::INFINITY,
            ..config()
        },
        DDSketchConfig {
            minimum: 10.0,
            maximum: 1.0,
            ..config()
        },
    ] {
        assert!(DDSketch::<2048>::new(&mut arena, c).is_err());
    }
    assert!(matches!(
        DDSketch::<1>::new(&mut arena, config()),
        Err(Error::Capacity)
    ));
}

fn assert_quantiles(sketch: &DDSketch, arena: &Arena<VecMemory>, values: &mut [f64]) {
    values.sort_unstable_by(f64::total_cmp);
    let mut b = NodeBuffer::new();
    let mut ws = b.workspace();
    let mut scalar = Vec::new();
    for numerator in 0..=100 {
        let expected = values[(values.len() - 1) * numerator / 100];
        let got = sketch
            .quantile(arena, numerator as u64, 100, &mut ws)
            .unwrap()
            .unwrap();
        scalar.push(Some(got));
        if expected == 0.0 {
            assert_eq!(got, 0.0);
        } else {
            assert!(
                (got / expected - 1.0).abs() <= 0.01000000001,
                "q={numerator}: {got} vs {expected}"
            );
        }
    }
    let probabilities: Vec<_> = (0..=100).map(|n| (n, 100)).collect();
    let mut batched = vec![None; probabilities.len()];
    sketch
        .quantiles_many(arena, &probabilities, &mut batched, &mut ws)
        .unwrap();
    assert_eq!(batched, scalar);
}

#[test]
fn quantiles_match_sorted_truth_over_six_orders_of_magnitude() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut sketch = DDSketch::<2048>::new(&mut arena, config()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut ws = buffer.workspace();
    let mut values = vec![0.0, config().minimum, config().maximum];
    let mut random = 0x243f6a8885a308d3u64;
    for _ in 0..10_000 {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        values.push(10f64.powf(-3.0 + (random as f64 / u64::MAX as f64) * 12.0));
    }
    for &value in &values {
        sketch.observe(&mut arena, value, &mut ws).unwrap();
    }
    assert_quantiles(&sketch, &arena, &mut values);
}

#[test]
fn batch_and_merge_match_all_scalar_counter_bytes() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut scalar = DDSketch::<2048>::new(&mut arena, config()).unwrap();
    let mut batched = DDSketch::<2048>::new(&mut arena, config()).unwrap();
    let mut left = DDSketch::<2048>::new(&mut arena, config()).unwrap();
    let mut right = DDSketch::<2048>::new(&mut arena, config()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut ws = buffer.workspace();
    let entries: Vec<_> = (0..1000)
        .map(|i| {
            (
                if i % 17 == 0 {
                    0.0
                } else {
                    (i % 211 + 1) as f64
                },
                i % 9 + 1,
            )
        })
        .collect();
    for (i, &(value, weight)) in entries.iter().enumerate() {
        scalar.add(&mut arena, value, weight, &mut ws).unwrap();
        (if i % 2 == 0 { &mut left } else { &mut right })
            .add(&mut arena, value, weight, &mut ws)
            .unwrap();
    }
    for group in entries.chunks(31) {
        batched.observe_many(&mut arena, group, &mut ws).unwrap();
    }
    left.merge(&mut arena, &right, &mut ws).unwrap();
    assert_eq!(scalar.len(), batched.len());
    assert_eq!(scalar.len(), left.len());
    let mut expected = vec![0; scalar.bins() as usize];
    scalar
        .read_counters(&arena, &mut expected, false, &mut ws)
        .unwrap();
    for sketch in [&left, &batched] {
        let mut actual = vec![0; sketch.bins() as usize];
        sketch
            .read_counters(&arena, &mut actual, false, &mut ws)
            .unwrap();
        assert_eq!(actual, expected);
        assert_eq!(sketch.zeros, scalar.zeros);
    }
}

#[test]
fn invalid_batch_and_overflow_leave_counts_and_bytes_unchanged() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut sketch = DDSketch::<2048>::new(&mut arena, config()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut ws = buffer.workspace();
    sketch.add(&mut arena, 1.0, u64::MAX - 1, &mut ws).unwrap();
    let mut baseline = vec![0; sketch.bins() as usize];
    sketch
        .read_counters(&arena, &mut baseline, false, &mut ws)
        .unwrap();
    for entries in [
        vec![(2.0, 1), (f64::NAN, 1)],
        vec![(2.0, 1), (3.0, 1)],
        vec![(2.0, 0)],
    ] {
        assert!(sketch.observe_many(&mut arena, &entries, &mut ws).is_err());
        assert_eq!(sketch.len(), u64::MAX - 1);
        let mut actual = vec![0; sketch.bins() as usize];
        sketch
            .read_counters(&arena, &mut actual, false, &mut ws)
            .unwrap();
        assert_eq!(actual, baseline);
    }
    assert!(sketch.add(&mut arena, 0.0, 2, &mut ws).is_err());
    assert!(sketch.observe(&mut arena, -1.0, &mut ws).is_err());
    assert!(sketch.observe(&mut arena, 1e10, &mut ws).is_err());
    assert!(sketch.quantile(&arena, 0, 0, &mut ws).is_err());
    assert!(sketch.quantile(&arena, 2, 1, &mut ws).is_err());
}

#[test]
fn exact_large_weight_rank_avoids_float_rank_rounding() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut sketch = DDSketch::<2048>::new(&mut arena, config()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut ws = buffer.workspace();
    sketch.add(&mut arena, 0.0, 1u64 << 63, &mut ws).unwrap();
    sketch
        .add(&mut arena, 100.0, (1u64 << 63) - 1, &mut ws)
        .unwrap();
    assert_eq!(sketch.quantile(&arena, 1, 2, &mut ws), Ok(Some(0.0)));
    assert!((sketch.quantile(&arena, 1, 1, &mut ws).unwrap().unwrap() / 100.0 - 1.0).abs() < 0.01);
}

#[test]
fn many_quantiles_match_scalar_exact_ranks_and_read_each_node_once() {
    let reads = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let mut arena = Arena::format(ObservedMemory {
        memory: VecMemory::new(),
        reads: reads.clone(),
        writes: Default::default(),
        write_budget: std::rc::Rc::new(std::cell::Cell::new(None)),
    })
    .unwrap();
    let mut sketch = DDSketch::<2048>::new(&mut arena, config()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut ws = buffer.workspace();
    let probabilities = [
        (0, 1),
        (1, 4),
        (1, 2),
        (2, 4),
        (3, 4),
        (u64::MAX - 1, u64::MAX),
        (1, 1),
    ];
    let mut output = [Some(-1.0); 7];
    sketch
        .quantiles_many(&arena, &probabilities, &mut output, &mut ws)
        .unwrap();
    assert_eq!(output, [None; 7]);
    sketch.add(&mut arena, 0.0, 1u64 << 63, &mut ws).unwrap();
    sketch
        .quantiles_many(&arena, &probabilities, &mut output, &mut ws)
        .unwrap();
    assert_eq!(output, [Some(0.0); 7]);
    sketch.add(&mut arena, 1.0, 1u64 << 62, &mut ws).unwrap();
    sketch
        .add(&mut arena, config().maximum, (1u64 << 62) - 1, &mut ws)
        .unwrap();
    let expected = probabilities.map(|(n, d)| sketch.quantile(&arena, n, d, &mut ws).unwrap());
    reads.borrow_mut().clear();
    sketch
        .quantiles_many(&arena, &probabilities, &mut output, &mut ws)
        .unwrap();
    assert_eq!(output, expected);
    let reads = reads.borrow();
    assert_eq!(
        reads.len(),
        (sketch.used_bins as usize * 8).div_ceil(NODE_BYTES)
    );
    assert!(
        reads
            .iter()
            .all(|&(at, len)| at % NODE_BYTES as u64 == 0 && len <= NODE_BYTES)
    );
    assert_eq!(
        reads.iter().map(|r| r.1).sum::<usize>(),
        sketch.used_bins as usize * 8
    );
}

#[test]
fn many_quantiles_validate_whole_request_before_changing_output() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let sketch = DDSketch::<2048>::new(&mut arena, config()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut ws = buffer.workspace();
    let mut output = [Some(-1.0); 2];
    for probabilities in [[(0, 1), (0, 0)], [(0, 1), (2, 1)], [(1, 1), (1, 2)]] {
        assert!(
            sketch
                .quantiles_many(&arena, &probabilities, &mut output, &mut ws)
                .is_err()
        );
        assert_eq!(output, [Some(-1.0); 2]);
    }
    assert!(
        sketch
            .quantiles_many(&arena, &[(0, 1)], &mut output, &mut ws)
            .is_err()
    );
    let requests = [(0, 1); DDSKETCH_MAX_BATCH + 1];
    assert!(
        sketch
            .quantiles_many(&arena, &requests, &mut output, &mut ws)
            .is_err()
    );
    sketch
        .quantiles_many(&arena, &[], &mut [], &mut ws)
        .unwrap();
    let foreign = Arena::format(VecMemory::new()).unwrap();
    assert!(
        sketch
            .quantiles_many(&foreign, &[(0, 1), (1, 1)], &mut output, &mut ws)
            .is_err()
    );
    assert_eq!(output, [Some(-1.0); 2]);
}

#[test]
fn boundary_indices_are_monotone_and_representative_has_relative_accuracy() {
    let accuracy = 0.01;
    let log_gamma = (2.0f64 * accuracy / (1.0 - accuracy)).ln_1p();
    for i in -1000..1000 {
        let boundary = (f64::from(i) * log_gamma).exp();
        for value in [boundary.next_down(), boundary, boundary.next_up()] {
            let index = bin_index(value, log_gamma);
            assert!(index >= i - 1 && index <= i + 1);
            let estimate = (f64::from(index) * log_gamma).exp() * (1.0 - accuracy);
            assert!((estimate / value - 1.0).abs() <= accuracy + 1e-12);
        }
    }
}

#[test]
fn wrong_owner_and_merge_configuration_reject() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut foreign = Arena::format(VecMemory::new()).unwrap();
    let mut sketch = DDSketch::<2048>::new(&mut arena, config()).unwrap();
    let other = DDSketch::<2048>::new(
        &mut arena,
        DDSketchConfig {
            relative_accuracy: 0.02,
            ..config()
        },
    )
    .unwrap();
    let mut b = NodeBuffer::new();
    let mut ws = b.workspace();
    assert!(sketch.merge(&mut arena, &other, &mut ws).is_err());
    assert!(sketch.observe(&mut foreign, 0.0, &mut ws).is_err());
    assert!(sketch.quantile(&foreign, 1, 2, &mut ws).is_err());
    assert!(sketch.clear(&mut foreign).is_err());
}

#[test]
fn descriptor_reopens_over_the_same_root_and_zero_only_merge_works() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut sketch = DDSketch::<2048>::new(&mut arena, config()).unwrap();
    let mut zeros = DDSketch::<2048>::new(&mut arena, config()).unwrap();
    let mut b = NodeBuffer::new();
    let mut ws = b.workspace();
    sketch.observe(&mut arena, 50.0, &mut ws).unwrap();
    zeros.add(&mut arena, 0.0, 4, &mut ws).unwrap();
    sketch.merge(&mut arena, &zeros, &mut ws).unwrap();
    let root = arena.root();
    let memory = arena.into_memory().unwrap();
    let reopened = Arena::open(memory, root).unwrap();
    assert_eq!(sketch.quantile(&reopened, 1, 2, &mut ws), Ok(Some(0.0)));
    assert!(sketch.quantile(&reopened, 1, 1, &mut ws).unwrap().unwrap() > 49.0);
}

#[test]
fn extreme_supported_range_and_multiblock_configuration() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut ws = buffer.workspace();
    let mut wide = DDSketch::<2048>::new(
        &mut arena,
        DDSketchConfig {
            relative_accuracy: 0.5,
            minimum: 1e-300,
            maximum: 1e300,
        },
    )
    .unwrap();
    for value in [1e-300, 1.0, 1e300] {
        wide.observe(&mut arena, value, &mut ws).unwrap();
    }
    for (n, value) in [(0, 1e-300), (1, 1.0), (2, 1e300)] {
        let estimate = wide.quantile(&arena, n, 2, &mut ws).unwrap().unwrap();
        assert!((estimate / value - 1.0).abs() <= 0.50000000001);
    }
    let mut precise = DDSketch::<65_536>::new(
        &mut arena,
        DDSketchConfig {
            relative_accuracy: 1e-6,
            minimum: 1.0,
            maximum: 1.1,
        },
    )
    .unwrap();
    precise.observe(&mut arena, 1.1, &mut ws).unwrap();
    assert!(precise.bins() > 8192);
    assert_eq!(
        precise.allocated_blocks(),
        (precise.bins() as usize * 8).div_ceil(65_536)
    );
    let estimate = precise.quantile(&arena, 1, 1, &mut ws).unwrap().unwrap();
    assert!((estimate / 1.1 - 1.0).abs() <= 1.00001e-6);
}

struct ObservedMemory {
    memory: VecMemory,
    reads: std::rc::Rc<std::cell::RefCell<Vec<(u64, usize)>>>,
    writes: std::rc::Rc<std::cell::RefCell<Vec<(u64, usize)>>>,
    write_budget: std::rc::Rc<std::cell::Cell<Option<u32>>>,
}
// SAFETY: forwards the sole byte provider; shared diagnostics own no byte view.
unsafe impl cdk_rsx_platform::memory::Memory for ObservedMemory {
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
fn scalar_is_narrow_batch_reads_a_shared_span_and_late_write_fault_traps() {
    let reads = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let budget = std::rc::Rc::new(std::cell::Cell::new(None));
    let mut arena = Arena::format(ObservedMemory {
        memory: VecMemory::new(),
        reads: reads.clone(),
        writes: Default::default(),
        write_budget: budget.clone(),
    })
    .unwrap();
    let mut sketch = DDSketch::<2048>::new(&mut arena, config()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut ws = buffer.workspace();
    sketch.observe(&mut arena, 2.0, &mut ws).unwrap();
    reads.borrow_mut().clear();
    sketch.observe(&mut arena, 2.0, &mut ws).unwrap();
    assert_eq!(
        reads
            .borrow()
            .iter()
            .map(|entry| entry.1)
            .collect::<Vec<_>>(),
        [8]
    );
    reads.borrow_mut().clear();
    sketch
        .observe_many(&mut arena, &[(2.0, 1), (2.02, 1), (2.0, 1)], &mut ws)
        .unwrap();
    assert_eq!(reads.borrow().len(), 1);
    assert!(reads.borrow()[0].1 <= 16);
    budget.set(Some(1));
    let fault = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = sketch.observe_many(&mut arena, &[(2.0, 1), (5.0, 1)], &mut ws);
    }));
    assert!(
        fault.is_err(),
        "late provider failure must trap; native bytes intentionally have no undo journal"
    );
}

#[test]
fn merge_overflow_leaves_destination_unchanged() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut left = DDSketch::<2048>::new(&mut arena, config()).unwrap();
    let mut right = DDSketch::<2048>::new(&mut arena, config()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut ws = buffer.workspace();
    left.add(&mut arena, 3.0, u64::MAX, &mut ws).unwrap();
    right.observe(&mut arena, 4.0, &mut ws).unwrap();
    let before = left.quantile(&arena, 1, 2, &mut ws).unwrap();
    assert!(left.merge(&mut arena, &right, &mut ws).is_err());
    assert_eq!(left.len(), u64::MAX);
    assert_eq!(left.quantile(&arena, 1, 2, &mut ws).unwrap(), before);
}

#[test]
fn batch_coalesces_adjacent_bins_without_overwriting_gaps() {
    let reads = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let writes = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let mut arena = Arena::format(ObservedMemory {
        memory: VecMemory::new(),
        reads: reads.clone(),
        writes: writes.clone(),
        write_budget: Default::default(),
    })
    .unwrap();
    let mut sketch = DDSketch::<2048>::new(&mut arena, config()).unwrap();
    let value = |slot: u32| {
        ((f64::from(sketch.first_index) + f64::from(slot)) * sketch.log_gamma).exp()
            * (1.0 - sketch.accuracy)
    };
    let slots = [100, 101, 103, 511, 512, 513, 100];
    let observations: Vec<_> = slots
        .iter()
        .enumerate()
        .map(|(i, &slot)| {
            let value = value(slot);
            assert_eq!(sketch.slot(value), Ok(Some(slot)));
            (value, i as u64 + 1)
        })
        .collect();
    let gap = value(102);
    let mut buffer = NodeBuffer::new();
    let mut ws = buffer.workspace();
    sketch.add(&mut arena, gap, 19, &mut ws).unwrap();
    reads.borrow_mut().clear();
    writes.borrow_mut().clear();
    sketch
        .observe_many(&mut arena, &observations, &mut ws)
        .unwrap();
    assert_eq!(reads.borrow().len(), 2);
    assert_eq!(
        writes.borrow().iter().map(|r| r.1).collect::<Vec<_>>(),
        [16, 8, 24]
    );
    let mut actual = vec![0; sketch.bins() as usize];
    sketch
        .read_counters(&arena, &mut actual, false, &mut ws)
        .unwrap();
    let mut expected = vec![0; actual.len()];
    expected[102] = 19;
    for (i, slot) in slots.into_iter().enumerate() {
        expected[slot as usize] += i as u64 + 1;
    }
    assert_eq!(actual, expected);
    assert_eq!(sketch.len(), 47);
}

#[test]
fn merge_writes_exact_counter_bytes_once_per_physical_block() {
    let writes = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let mut arena = Arena::format(ObservedMemory {
        memory: VecMemory::new(),
        reads: Default::default(),
        writes: writes.clone(),
        write_budget: Default::default(),
    })
    .unwrap();
    let config = DDSketchConfig {
        relative_accuracy: 1e-6,
        minimum: 1.0,
        maximum: 1.025,
    };
    let mut left = DDSketch::<65_536>::new(&mut arena, config).unwrap();
    let mut right = DDSketch::<65_536>::new(&mut arena, config).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut ws = buffer.workspace();
    left.add(&mut arena, 1.0, 7, &mut ws).unwrap();
    right.add(&mut arena, 1.025, 11, &mut ws).unwrap();
    let mut expected = vec![0; left.bins() as usize];
    left.read_counters(&arena, &mut expected, false, &mut ws)
        .unwrap();
    right
        .read_counters(&arena, &mut expected, true, &mut ws)
        .unwrap();
    writes.borrow_mut().clear();
    left.merge(&mut arena, &right, &mut ws).unwrap();
    let bytes = left.bins() as usize * 8;
    assert!(bytes > 65_536);
    assert_eq!(writes.borrow().len(), bytes.div_ceil(65_536));
    assert_eq!(writes.borrow().iter().map(|r| r.1).sum::<usize>(), bytes);
    let mut actual = vec![0; expected.len()];
    left.read_counters(&arena, &mut actual, false, &mut ws)
        .unwrap();
    assert_eq!(actual, expected);
    assert_eq!(left.len(), 18);
}
