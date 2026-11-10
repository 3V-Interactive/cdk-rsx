use super::*;
use crate::hash::xxh64;
use crate::{Arena, FixedBytes, NodeBuffer};
use cdk_rsx_platform::VecMemory;

fn records(start: u64, end: u64) -> Vec<(u64, [u64; 3])> {
    (start..end)
        .map(|id| (id, [id % 4, (id / 4) % 3, (id / 12) % 2]))
        .collect()
}

struct ObservedMemory {
    memory: VecMemory,
    reads: std::rc::Rc<std::cell::RefCell<Vec<(u64, usize)>>>,
    writes: std::rc::Rc<std::cell::RefCell<Vec<(u64, usize)>>>,
}
// SAFETY: owns the sole byte provider; the shared log contains only diagnostics.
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
        self.writes.borrow_mut().push((at, bytes.len()));
        self.memory.write(at, bytes)
    }
}

#[test]
fn query_groups_packed_cells_and_matches_bottom_sample_oracle_in_any_predicate_order() {
    check_grouped_query::<2>();
    check_grouped_query::<16>();
    check_grouped_query::<64>();
    check_grouped_query::<128>();
    check_grouped_query::<510>();
}

fn model_selected<const R: usize, const W: usize>(
    seed: u64,
    predicates: &[OmniPredicate<u64>],
) -> Vec<usize> {
    predicates
        .iter()
        .flat_map(|p| {
            let hash = xxh64(&p.value.to_le_bytes(), seed ^ 0x4f6d_6e69_4174_7472);
            (0..R).map(move |row| {
                let domain = p.attribute * R + row;
                let bucket = xxh64(
                    &hash.to_le_bytes(),
                    seed ^ 0x4f6d_6e69_4365_6c6c
                        ^ (domain as u64).wrapping_mul(0x9e37_79b1_85eb_ca87),
                ) % W as u64;
                domain * W + bucket as usize
            })
        })
        .collect()
}

fn check_grouped_query<const B: usize>() {
    type O<const B: usize> = OmniSketch<u64, u64, 3, 3, 8, B>;
    const SEED: u64 = 17;
    let reads = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let writes = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let mut arena = Arena::format(ObservedMemory {
        memory: VecMemory::new(),
        reads: reads.clone(),
        writes: writes.clone(),
    })
    .unwrap();
    let mut sketch = O::<B>::new(&mut arena, SEED).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut reference = vec![(0u64, std::collections::BTreeSet::<u64>::new()); 3 * 3 * 8];
    for (id, attributes) in records(0, 1600) {
        sketch
            .append(&mut arena, &id, &attributes, &mut workspace)
            .unwrap();
        let signature = xxh64(&id.to_le_bytes(), SEED ^ 0x4f6d_6e69_5361_6d70);
        let predicates: Vec<_> = attributes
            .iter()
            .enumerate()
            .map(|(attribute, &value)| OmniPredicate { attribute, value })
            .collect();
        for cell in model_selected::<3, 8>(SEED, &predicates) {
            reference[cell].0 += 1;
            reference[cell].1.insert(signature);
            if reference[cell].1.len() > B {
                reference[cell].1.pop_last();
            }
        }
    }
    let reference: Vec<_> = reference
        .into_iter()
        .map(|(count, sample)| (count, sample.into_iter().collect::<Vec<_>>()))
        .collect();
    assert_eq!(cells(&sketch, &arena), reference);
    let writes_before = writes.borrow().len();
    for attributes in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        for selected_attributes in 1..=3 {
            // Equal values across attributes are valid; only a repeated
            // attribute is invalid. Include absent and colliding values.
            for values in [[0u64; 3], [1; 3], [3, 2, 1], [5; 3]] {
                let predicates: Vec<_> = attributes[..selected_attributes]
                    .iter()
                    .map(|&attribute| OmniPredicate {
                        attribute,
                        value: values[attribute],
                    })
                    .collect();
                let selected = model_selected::<3, 8>(SEED, &predicates);
                let max_count = selected.iter().map(|&i| reference[i].0).max().unwrap();
                let intersection = reference[selected[0]]
                    .1
                    .iter()
                    .filter(|hash| selected.iter().all(|&i| reference[i].1.contains(hash)))
                    .count();
                reads.borrow_mut().clear();
                let got = sketch.query(&arena, &predicates, &mut workspace).unwrap();
                assert_eq!(got.intersection_samples, intersection as u32);
                assert_eq!(got.max_cell_count, max_count);
                assert_eq!(
                    got.estimate,
                    intersection as f64 * (max_count as f64 / B as f64).max(1.0)
                );
                assert_eq!(got.sampled, max_count > B as u64);
                assert_eq!(got.cells_read as usize, selected.len());
                // Form expected node spans independently from selected-cell
                // positions. No source node may be fetched a second time.
                let cell_bytes = HEADER + B * 8;
                let per_node = NODE_BYTES / cell_bytes;
                let mut spans = std::collections::BTreeMap::<usize, (usize, usize)>::new();
                for cell in selected {
                    let offset = cell % per_node * cell_bytes;
                    let span = spans.entry(cell / per_node).or_insert((offset, offset));
                    span.0 = span.0.min(offset);
                    span.1 = span.1.max(offset);
                }
                let reads = reads.borrow();
                assert_eq!(reads.len(), spans.len());
                assert_eq!(
                    reads
                        .iter()
                        .map(|&(at, len)| (at as usize % NODE_BYTES, len))
                        .collect::<Vec<_>>(),
                    spans
                        .values()
                        .map(|&(first, last)| (first, last - first + cell_bytes))
                        .collect::<Vec<_>>()
                );
                assert_eq!(
                    reads
                        .iter()
                        .map(|&(at, _)| at / NODE_BYTES as u64)
                        .collect::<std::collections::BTreeSet<_>>()
                        .len(),
                    reads.len()
                );
                assert!(
                    reads
                        .iter()
                        .all(|&(at, len)| at as usize % NODE_BYTES + len <= NODE_BYTES
                            && len >= cell_bytes)
                );
            }
        }
    }
    assert_eq!(writes.borrow().len(), writes_before);
    assert_eq!(sketch.count(), 1600);
}

#[test]
fn grouped_query_covers_all_64_selected_cells_without_repeated_node_reads() {
    type O = OmniSketch<u64, u64, 8, 8, 1, 16>;
    let reads = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let mut arena = Arena::format(ObservedMemory {
        memory: VecMemory::new(),
        reads: reads.clone(),
        writes: Default::default(),
    })
    .unwrap();
    let mut sketch = O::new(&mut arena, 19).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    for id in 0..100 {
        sketch
            .append(&mut arena, &id, &[0; 8], &mut workspace)
            .unwrap();
    }
    let predicates: Vec<_> = (0..8)
        .rev()
        .map(|attribute| OmniPredicate {
            attribute,
            value: 0,
        })
        .collect();
    reads.borrow_mut().clear();
    let result = sketch.query(&arena, &predicates, &mut workspace).unwrap();
    assert_eq!(result.cells_read, 64);
    assert_eq!(result.max_cell_count, 100);
    assert_eq!(result.intersection_samples, 16);
    assert_eq!(result.estimate, 100.0);
    assert!(result.sampled);
    let reads = reads.borrow();
    assert_eq!(reads.len(), 3);
    assert_eq!(
        reads.iter().map(|&(_, len)| len).collect::<Vec<_>>(),
        [4032, 4032, 1152]
    );
}

#[test]
fn grouped_query_checks_every_selected_header_and_ignores_unselected_gap_cells() {
    type O = OmniSketch<u64, u64, 3, 3, 1, 16>;
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut sketch = O::new(&mut arena, 23).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    for id in 0..32 {
        sketch
            .append(&mut arena, &id, &[0; 3], &mut workspace)
            .unwrap();
    }
    let predicates = [
        OmniPredicate {
            attribute: 2,
            value: 0,
        },
        OmniPredicate {
            attribute: 0,
            value: 0,
        },
    ];
    // Selected cells 0..=2 and 6..=8 share a node. The read includes cell 3,
    // but that unselected header must not acquire a validation obligation.
    sketch
        .collection
        .write_at(&mut arena, O::cell_offset(3) + 8, &17u32.to_le_bytes())
        .unwrap();
    assert_eq!(
        sketch
            .query(&arena, &predicates, &mut workspace)
            .unwrap()
            .estimate,
        32.0
    );
    // A zero first cell empties the intersection; later selected headers still
    // contribute their count and must still reject malformed sample lengths.
    sketch
        .collection
        .write_at(&mut arena, O::cell_offset(0), &[0; 12])
        .unwrap();
    let empty = sketch.query(&arena, &predicates, &mut workspace).unwrap();
    assert_eq!(empty.intersection_samples, 0);
    assert_eq!(empty.max_cell_count, 32);
    assert_eq!(empty.cells_read, 6);
    sketch
        .collection
        .write_at(&mut arena, O::cell_offset(8) + 8, &17u32.to_le_bytes())
        .unwrap();
    assert_eq!(
        sketch
            .query(&arena, &predicates, &mut workspace)
            .unwrap_err(),
        Error::Corrupt("OmniSketch cell count or sample length")
    );
}

#[test]
fn grouped_query_rejects_duplicate_attributes_and_foreign_storage_before_reads() {
    type O = OmniSketch<u64, u64, 3, 3, 8, 16>;
    let reads = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let writes = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let mut arena = Arena::format(ObservedMemory {
        memory: VecMemory::new(),
        reads: reads.clone(),
        writes: writes.clone(),
    })
    .unwrap();
    let mut sketch = O::new(&mut arena, 29).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let predicate = OmniPredicate {
        attribute: 0,
        value: 1,
    };
    reads.borrow_mut().clear();
    assert_eq!(
        sketch
            .query(&arena, &[predicate], &mut workspace)
            .unwrap()
            .cells_read,
        0
    );
    assert!(reads.borrow().is_empty());
    sketch
        .append(&mut arena, &1, &[1; 3], &mut workspace)
        .unwrap();
    reads.borrow_mut().clear();
    let writes_before = writes.borrow().len();
    assert_eq!(
        sketch.query(&arena, &[], &mut workspace).unwrap().estimate,
        1.0
    );
    for values in [[0, 1], [1, 0], [1, 1]] {
        let predicates = values.map(|value| OmniPredicate {
            attribute: 0,
            value,
        });
        assert_eq!(
            sketch
                .query(&arena, &predicates, &mut workspace)
                .unwrap_err(),
            Error::InvalidInput("OmniSketch predicate attribute missing or repeated")
        );
    }
    assert_eq!(
        sketch
            .query(
                &arena,
                &[OmniPredicate {
                    attribute: 3,
                    value: 0
                }],
                &mut workspace
            )
            .unwrap_err(),
        Error::InvalidInput("OmniSketch predicate attribute missing or repeated")
    );
    assert_eq!(
        sketch
            .query(&arena, &[predicate; 4], &mut workspace)
            .unwrap_err(),
        Error::Capacity
    );
    let foreign = Arena::format(VecMemory::new()).unwrap();
    assert_eq!(
        sketch.query(&foreign, &[], &mut workspace).unwrap_err(),
        Error::InvalidInput("foreign Minima storage")
    );
    assert!(reads.borrow().is_empty());
    assert_eq!(writes.borrow().len(), writes_before);
}
fn cells<const R: usize, const W: usize, const B: usize>(
    sketch: &OmniSketch<u64, u64, 3, R, W, B>,
    storage: &dyn Storage,
) -> Vec<(u64, Vec<u64>)> {
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    (0..OmniSketch::<u64, u64, 3, R, W, B>::CELL_COUNT)
        .map(|cell| {
            let cell_bytes = HEADER + B * 8;
            let per_node = NODE_BYTES / cell_bytes;
            let at = cell / per_node * NODE_BYTES + cell % per_node * cell_bytes;
            sketch
                .collection
                .read_at(storage, at as u64, &mut workspace.bytes_mut()[..cell_bytes])
                .unwrap();
            let bytes = workspace.bytes();
            let count = u64::from_le_bytes(bytes[..8].try_into().unwrap());
            let len = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
            (count, (0..len).map(|index| sample(bytes, index)).collect())
        })
        .collect()
}

#[test]
fn cells_match_independent_bottom_sample_oracle() {
    const SEED: u64 = 17;
    type O = OmniSketch<u64, u64, 3, 3, 8, 16>;
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut sketch = O::new(&mut arena, SEED).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut reference = vec![(0u64, std::collections::BTreeSet::<u64>::new()); O::CELL_COUNT];
    for (id, attributes) in records(0, 1000) {
        sketch
            .append(&mut arena, &id, &attributes, &mut workspace)
            .unwrap();
        let signature = xxh64(&id.to_le_bytes(), SEED ^ 0x4f6d_6e69_5361_6d70);
        for (attribute, value) in attributes.into_iter().enumerate() {
            let hash = xxh64(&value.to_le_bytes(), SEED ^ 0x4f6d_6e69_4174_7472);
            for row in 0..3 {
                let domain = (attribute * 3 + row) as u64;
                let bucket = xxh64(
                    &hash.to_le_bytes(),
                    SEED ^ 0x4f6d_6e69_4365_6c6c ^ domain.wrapping_mul(0x9e37_79b1_85eb_ca87),
                ) % 8;
                let cell = (attribute * 3 + row) * 8 + bucket as usize;
                reference[cell].0 += 1;
                reference[cell].1.insert(signature);
                if reference[cell].1.len() > 16 {
                    reference[cell].1.pop_last();
                }
            }
        }
    }
    let reference: Vec<_> = reference
        .into_iter()
        .map(|(count, sample)| (count, sample.into_iter().collect::<Vec<_>>()))
        .collect();
    assert_eq!(cells(&sketch, &arena), reference);
    assert_eq!(sketch.count(), 1000);
    // Query equation (4) directly from reference samples, separately from the
    // implementation's in-place sorted intersection / shortest-cell choice.
    let predicates: [OmniPredicate<u64>; 2] = [
        OmniPredicate {
            attribute: 0,
            value: 1,
        },
        OmniPredicate {
            attribute: 2,
            value: 0,
        },
    ];
    let mut selected = Vec::new();
    for predicate in &predicates {
        let hash = xxh64(&predicate.value.to_le_bytes(), SEED ^ 0x4f6d_6e69_4174_7472);
        for row in 0..3 {
            selected.push(O::cell(&Xxh64Word::new(hash), predicate.attribute, row, SEED) as usize);
        }
    }
    let nmax = selected
        .iter()
        .map(|&cell| reference[cell].0)
        .max()
        .unwrap();
    let intersection = reference[selected[0]]
        .1
        .iter()
        .filter(|hash| {
            selected
                .iter()
                .all(|&cell| reference[cell].1.contains(hash))
        })
        .count();
    let result = sketch.query(&arena, &predicates, &mut workspace).unwrap();
    assert_eq!(result.intersection_samples, intersection as u32);
    assert_eq!(result.max_cell_count, nmax);
    assert_eq!(result.estimate, intersection as f64 * nmax as f64 / 16.0);
}

#[test]
fn unsampled_equality_conjunctions_and_empty_predicates() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut sketch = OmniSketch::<u64, u64, 3, 3, 32, 128>::new(&mut arena, 5).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    assert_eq!(
        sketch.query(&arena, &[], &mut workspace).unwrap().estimate,
        0.0
    );
    assert_eq!(sketch.allocated_blocks(), 0);
    for (id, attributes) in records(0, 48) {
        sketch
            .append(&mut arena, &id, &attributes, &mut workspace)
            .unwrap();
    }
    for a in 0..4 {
        for b in 0..3 {
            let result = sketch
                .query(
                    &arena,
                    &[
                        OmniPredicate {
                            attribute: 0,
                            value: a,
                        },
                        OmniPredicate {
                            attribute: 1,
                            value: b,
                        },
                    ],
                    &mut workspace,
                )
                .unwrap();
            assert!(!result.sampled);
            assert_eq!(result.estimate, 4.0);
        }
    }
    assert_eq!(
        sketch.query(&arena, &[], &mut workspace).unwrap().estimate,
        48.0
    );
    assert_eq!(
        sketch
            .query(
                &arena,
                &[OmniPredicate {
                    attribute: 0,
                    value: 99
                }],
                &mut workspace
            )
            .unwrap()
            .estimate,
        0.0
    );
}

#[test]
fn disjoint_merge_matches_replay_without_discarding_cell_counts() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut left = OmniSketch::<u64, u64, 3, 3, 8, 64>::new(&mut arena, 3).unwrap();
    let mut right = OmniSketch::<u64, u64, 3, 3, 8, 64>::new(&mut arena, 3).unwrap();
    let mut direct = OmniSketch::<u64, u64, 3, 3, 8, 64>::new(&mut arena, 3).unwrap();
    let mut first = NodeBuffer::new();
    let mut second = NodeBuffer::new();
    let (mut wa, mut wb) = (first.workspace(), second.workspace());
    for (id, attr) in records(0, 300) {
        left.append(&mut arena, &id, &attr, &mut wa).unwrap();
    }
    for (id, attr) in records(300, 1000) {
        right.append(&mut arena, &id, &attr, &mut wa).unwrap();
    }
    for (id, attr) in records(0, 1000) {
        direct.append(&mut arena, &id, &attr, &mut wa).unwrap();
    }
    left.merge_disjoint(&mut arena, &right, &mut wb, &mut wa)
        .unwrap();
    assert_eq!(left.count(), 1000);
    assert_eq!(cells(&left, &arena), cells(&direct, &arena));
    let predicate = [OmniPredicate {
        attribute: 1,
        value: 2,
    }];
    assert_eq!(
        left.query(&arena, &predicate, &mut wa).unwrap(),
        direct.query(&arena, &predicate, &mut wa).unwrap()
    );
}

#[test]
fn append_and_disjoint_merge_only_transfer_live_cell_bytes() {
    type O = OmniSketch<u64, u64, 1, 1, 1, 4>;
    let reads = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let writes = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let mut arena = Arena::format(ObservedMemory {
        memory: VecMemory::new(),
        reads: reads.clone(),
        writes: writes.clone(),
    })
    .unwrap();
    let mut left = O::new(&mut arena, 17).unwrap();
    let mut right = O::new(&mut arena, 17).unwrap();
    let mut first = NodeBuffer::new();
    let mut second = NodeBuffer::new();
    let (mut wa, mut wb) = (first.workspace(), second.workspace());
    left.append(&mut arena, &0, &[9], &mut wa).unwrap();
    let mut unchanged = false;
    for id in 1..100 {
        reads.borrow_mut().clear();
        writes.borrow_mut().clear();
        // Workspace tails must not become persisted cell padding.
        wa.bytes_mut().fill(0xa5);
        let stats = left.append(&mut arena, &id, &[9], &mut wa).unwrap();
        assert_eq!((stats.cells_read, stats.cells_written), (1, 1));
        assert_eq!(reads.borrow().iter().map(|r| r.1).collect::<Vec<_>>(), [48]);
        let written = writes.borrow()[0].1;
        if stats.samples_changed == 0 {
            unchanged = true;
            assert_eq!(written, 8);
        } else {
            assert_eq!(written, HEADER + ((id + 1) as usize).min(4) * 8);
        }
        assert_eq!(writes.borrow().len(), 1);
    }
    assert!(
        unchanged,
        "the test must exercise rejected bottom-k samples"
    );
    for id in 100..120 {
        right.append(&mut arena, &id, &[9], &mut wa).unwrap();
    }
    reads.borrow_mut().clear();
    writes.borrow_mut().clear();
    let stats = left
        .merge_disjoint(&mut arena, &right, &mut wb, &mut wa)
        .unwrap();
    assert_eq!((stats.cells_read, stats.cells_written), (2, 1));
    assert_eq!(
        reads.borrow().iter().map(|r| r.1).collect::<Vec<_>>(),
        [48, 48]
    );
    assert_eq!(
        writes.borrow().iter().map(|r| r.1).collect::<Vec<_>>(),
        [48]
    );
    let image = left.collection.read_node(&arena, 0, &mut wa).unwrap();
    assert!(image[48..].iter().all(|&byte| byte == 0));
    assert_eq!(left.header(image).unwrap(), (120, 4));
    let mut expected: Vec<_> = (0u64..120)
        .map(|id| xxh64(&id.to_le_bytes(), 17 ^ 0x4f6d_6e69_5361_6d70))
        .collect();
    expected.sort_unstable();
    expected.dedup();
    assert_eq!(
        (0..4).map(|i| sample(image, i)).collect::<Vec<_>>(),
        expected[..4]
    );
}

#[test]
fn expected_rejections_and_count_overflow_leave_payload_unchanged() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut left = OmniSketch::<u64, u64, 3, 2, 4, 16>::new(&mut arena, 7).unwrap();
    let mut right = OmniSketch::<u64, u64, 3, 2, 4, 16>::new(&mut arena, 7).unwrap();
    let seed = OmniSketch::<u64, u64, 3, 2, 4, 16>::new(&mut arena, 8).unwrap();
    let config = OmniSketch::<u64, u64, 3, 2, 4, 32>::new(&mut arena, 7).unwrap();
    let key = OmniSketch::<FixedBytes<8>, u64, 3, 2, 4, 16>::new(&mut arena, 7).unwrap();
    let mut first = NodeBuffer::new();
    let mut second = NodeBuffer::new();
    let (mut wa, mut wb) = (first.workspace(), second.workspace());
    left.append(&mut arena, &0, &[0, 0, 0], &mut wa).unwrap();
    right.append(&mut arena, &1, &[1, 1, 1], &mut wa).unwrap();
    let before = cells(&left, &arena);
    assert!(
        left.query(
            &arena,
            &[OmniPredicate {
                attribute: 3,
                value: 0
            }],
            &mut wa
        )
        .is_err()
    );
    assert!(
        left.query(
            &arena,
            &[
                OmniPredicate {
                    attribute: 0,
                    value: 0
                },
                OmniPredicate {
                    attribute: 0,
                    value: 1
                }
            ],
            &mut wa
        )
        .is_err()
    );
    assert!(
        left.merge_disjoint(&mut arena, &seed, &mut wb, &mut wa)
            .is_err()
    );
    assert!(
        left.merge_disjoint(&mut arena, &config, &mut wb, &mut wa)
            .is_err()
    );
    assert!(
        left.merge_disjoint(&mut arena, &key, &mut wb, &mut wa)
            .is_err()
    );
    let mut foreign = Arena::format(VecMemory::new()).unwrap();
    let external = OmniSketch::<u64, u64, 3, 2, 4, 16>::new(&mut foreign, 7).unwrap();
    assert!(left.append(&mut foreign, &9, &[0, 0, 0], &mut wa).is_err());
    assert!(
        left.merge_disjoint(&mut arena, &external, &mut wb, &mut wa)
            .is_err()
    );
    assert_eq!(cells(&left, &arena), before);
    left.count = u64::MAX;
    assert_eq!(
        left.append(&mut arena, &2, &[2, 2, 2], &mut wa)
            .unwrap_err(),
        Error::Overflow
    );
    assert_eq!(
        left.merge_disjoint(&mut arena, &right, &mut wb, &mut wa)
            .unwrap_err(),
        Error::Overflow
    );
    assert_eq!(left.count(), u64::MAX);
    assert_eq!(cells(&left, &arena), before);
}

#[test]
fn seeded_conjunction_estimation_ensemble() {
    let mut squared_error = 0.0;
    let mut bias = 0.0;
    for seed in 0..24 {
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let mut sketch = OmniSketch::<u64, u64, 3, 3, 16, 256>::new(&mut arena, seed).unwrap();
        let mut buffer = NodeBuffer::new();
        let mut workspace = buffer.workspace();
        for (id, attr) in records(0, 2400) {
            sketch
                .append(&mut arena, &id, &attr, &mut workspace)
                .unwrap();
        }
        let result = sketch
            .query(
                &arena,
                &[
                    OmniPredicate {
                        attribute: 0,
                        value: 1,
                    },
                    OmniPredicate {
                        attribute: 1,
                        value: 1,
                    },
                    OmniPredicate {
                        attribute: 2,
                        value: 1,
                    },
                ],
                &mut workspace,
            )
            .unwrap();
        assert!(result.sampled);
        let error = result.estimate / 100.0 - 1.0;
        squared_error += error * error;
        bias += error;
    }
    assert!((squared_error / 24.0).sqrt() < 0.26);
    assert!((bias / 24.0).abs() < 0.10);
}

#[test]
fn bounded_samples_full_signatures_corruption_and_rooted_geometry() {
    fn admitted<T: NyxusData>() {}
    admitted::<OmniSketch<u64, u64, 3>>();
    let mut bytes = [0u8; NODE_BYTES];
    for (index, hash) in [u64::MAX, 0, 1, 1, 7, 3, 2].into_iter().enumerate() {
        let len = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
        insert_sample::<3>(&mut bytes, len, hash);
        bytes[..8].copy_from_slice(&(index as u64 + 1).to_le_bytes());
    }
    assert_eq!(
        (0..3)
            .map(|index| sample(&bytes, index))
            .collect::<Vec<_>>(),
        vec![0, 1, 2]
    );
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut sketch = OmniSketch::<u64, u64, 3, 2, 4, 16>::new(&mut arena, 0).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    sketch
        .append(&mut arena, &0, &[0, 0, 0], &mut workspace)
        .unwrap();
    assert_eq!(sketch.allocated_blocks(), 1); // 24 cells fit in one packed node.
    let hash = hash_key(&0u64, 0x4f6d_6e69_4174_7472, &mut workspace);
    let cell = OmniSketch::<u64, u64, 3, 2, 4, 16>::cell(&Xxh64Word::new(hash), 0, 0, 0);
    sketch
        .collection
        .write_at(
            &mut arena,
            OmniSketch::<u64, u64, 3, 2, 4, 16>::cell_offset(cell) + 8,
            &17u32.to_le_bytes(),
        )
        .unwrap();
    assert_eq!(
        sketch
            .query(
                &arena,
                &[OmniPredicate {
                    attribute: 0,
                    value: 0
                }],
                &mut workspace
            )
            .unwrap_err(),
        Error::Corrupt("OmniSketch cell count or sample length")
    );
    sketch.clear(&mut arena).unwrap();
    assert_eq!(sketch.count(), 0);
    assert_eq!(arena.root().allocated_blocks(), 0);
    assert_ne!(
        OmniSketch::<u64, u64, 3, 2, 4, 16>::CONTRACT,
        OmniSketch::<u64, u64, 3, 2, 4, 32>::CONTRACT
    );
}

#[test]
fn packed_geometry_keeps_complete_disjoint_cells_inside_each_node() {
    fn check<const B: usize>() {
        type O<const B: usize> = OmniSketch<u64, u64, 3, 3, 32, B>;
        let cell_bytes = 16 + B * 8;
        let per_node = 4096 / cell_bytes;
        assert_eq!(O::<B>::CELL_BYTES, cell_bytes);
        assert_eq!(O::<B>::CELLS_PER_NODE, per_node);
        assert_eq!(O::<B>::NODE_COUNT, 288usize.div_ceil(per_node));
        let mut previous_end = 0;
        for cell in 0..288 {
            let at = O::<B>::cell_offset(cell);
            assert_eq!(
                at,
                cell / per_node as u64 * 4096 + cell % per_node as u64 * cell_bytes as u64
            );
            assert!(at >= previous_end);
            assert!(at % 4096 + cell_bytes as u64 <= 4096);
            previous_end = at + cell_bytes as u64;
        }
        assert!(previous_end <= O::<B>::NODE_COUNT as u64 * 4096);
    }
    check::<2>();
    check::<16>();
    check::<64>();
    check::<128>();
    check::<510>();

    type O = OmniSketch<u64, u64, 3>;
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut sketch = O::new(&mut arena, 23).unwrap();
    let mut buffer = NodeBuffer::new();
    sketch
        .append(&mut arena, &1, &[1, 2, 3], &mut buffer.workspace())
        .unwrap();
    assert_eq!(O::CELL_BYTES, 1040);
    assert_eq!(O::CELLS_PER_NODE, 3);
    assert_eq!(O::NODE_COUNT, 96);
    assert_eq!(sketch.allocated_blocks(), 6);
    assert_eq!(arena.root().allocated_blocks(), 6);
}
