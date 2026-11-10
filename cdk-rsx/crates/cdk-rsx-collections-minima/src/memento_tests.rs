use super::*;
use crate::{Arena, NodeBuffer};
use cdk_rsx_platform::memory::{Memory, VecMemory};
use std::collections::BTreeSet;

fn config() -> MementoConfig {
    MementoConfig {
        quotient_bits: 8,
        fingerprint_bits: 8,
        max_range_len: 16,
        max_keys: 2048,
        max_shift_slots: 256,
        seed: 29,
    }
}
fn image(arena: &Arena<VecMemory>) -> Vec<u8> {
    arena.with_memory(|m| {
        let mut bytes = vec![0; m.len() as usize];
        m.read(0, &mut bytes).unwrap();
        bytes
    })
}

fn oracle_runs(filter: &MementoFilter, keys: &[u64]) -> Vec<Run> {
    let mut groups =
        std::collections::BTreeMap::<u32, std::collections::BTreeMap<u64, Vec<u64>>>::new();
    for key in keys {
        let (canonical, fingerprint) = filter.identity(key >> filter.memento_bits);
        groups
            .entry(canonical)
            .or_default()
            .entry(fingerprint)
            .or_default()
            .push(key & bitmask(filter.memento_bits));
    }
    groups
        .into_iter()
        .map(|(canonical, boxes)| Run {
            canonical,
            boxes: boxes
                .into_iter()
                .map(|(fingerprint, mut mementos)| {
                    mementos.sort_unstable();
                    Keepsake {
                        fingerprint,
                        mementos,
                    }
                })
                .collect(),
        })
        .collect()
}

#[test]
fn local_scalar_edits_match_full_reference_encoding_and_full_decisions() {
    for (quotient_bits, fingerprint_bits, max_range_len) in [(5, 1, 1), (8, 8, 16), (12, 17, 1024)]
    {
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let mut filter = MementoFilter::new(
            &mut arena,
            MementoConfig {
                quotient_bits,
                fingerprint_bits,
                max_range_len,
                ..config()
            },
        )
        .unwrap();
        let mut buffer = NodeBuffer::new();
        let mut w = buffer.workspace();
        let mut keys = Vec::new();
        let mut random = 0x98a1_32f9_59ab_8401u64;
        for step in 0..600 {
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            if step % 3 == 2 && !keys.is_empty() {
                let at = random as usize % keys.len();
                let key = keys.remove(at);
                assert!(
                    filter
                        .remove_known_present(&mut arena, key, &mut w)
                        .unwrap()
                );
            } else {
                let key = if step % 4 == 0 { random % 256 } else { random };
                let mut proposed = keys.clone();
                proposed.push(key);
                let expected = filter.encode(&oracle_runs(&filter, &proposed)).unwrap();
                let before = image(&arena);
                let result = filter.try_insert(&mut arena, key, &mut w).unwrap();
                assert_eq!(
                    result,
                    if expected.is_some() {
                        MementoInsert::Inserted
                    } else {
                        MementoInsert::Full
                    }
                );
                if result == MementoInsert::Inserted {
                    keys = proposed;
                } else {
                    assert_eq!(image(&arena), before, "Full changed bytes");
                }
            }
            assert_eq!(filter.len(), keys.len() as u64);
            filter.check_integrity(&arena, &mut w).unwrap();
            if filter.block_count() != 0 {
                let reference = filter
                    .encode(&oracle_runs(&filter, &keys))
                    .unwrap()
                    .unwrap();
                assert_eq!(filter.used_slots, reference.used);
                let g = filter.geometry();
                let mut actual = vec![0; g.bytes() as usize];
                filter.nodes.read_at(&arena, 0, &mut actual).unwrap();
                let mut expected = vec![0; actual.len()];
                expected[..reference.metadata.len()].copy_from_slice(&reference.metadata);
                for (index, value) in reference.slots.iter().enumerate() {
                    let at = g.data_at as usize + index * g.slot_bytes;
                    expected[at..at + g.slot_bytes]
                        .copy_from_slice(&value.to_le_bytes()[..g.slot_bytes]);
                }
                assert_eq!(actual, expected, "step={step}, quotient={quotient_bits}");
            }
        }
    }
}

#[test]
fn scalar_edits_leave_unrelated_payload_validation_to_explicit_integrity_check() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut filter = MementoFilter::new(&mut arena, config()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let partition = (0..1000).find(|p| filter.identity(*p).1 != 0).unwrap();
    let (canonical, fingerprint) = filter.identity(partition);
    for memento in [1, 2] {
        assert_eq!(
            filter
                .try_insert(
                    &mut arena,
                    (partition << filter.memento_bits) | memento,
                    &mut w
                )
                .unwrap(),
            MementoInsert::Inserted
        );
    }
    let layout = filter.read_layout(&arena, &mut w).unwrap();
    let run = layout.runs[0];
    let g = filter.geometry();
    let invalid = fingerprint << filter.memento_bits;
    filter
        .nodes
        .write_at(
            &mut arena,
            g.data_at + u64::from(run.start + 1) * g.slot_bytes as u64,
            &invalid.to_le_bytes()[..g.slot_bytes],
        )
        .unwrap();
    assert!(filter.check_integrity(&arena, &mut w).is_err());
    let other = (0..10000)
        .find(|p| filter.identity(*p).0.abs_diff(canonical) > 8)
        .unwrap();
    assert_eq!(
        filter
            .try_insert(&mut arena, other << filter.memento_bits, &mut w)
            .unwrap(),
        MementoInsert::Inserted
    );
    assert!(
        filter
            .may_contain(&arena, other << filter.memento_bits, &mut w)
            .unwrap()
    );
    assert!(filter.check_integrity(&arena, &mut w).is_err());
    assert!(
        filter
            .remove_known_present(&mut arena, partition << filter.memento_bits | 1, &mut w)
            .is_err()
    );
}

#[test]
fn scalar_local_edits_bound_payload_traffic_independently_of_other_runs() {
    use std::{cell::RefCell, rc::Rc};
    #[derive(Default)]
    struct Traffic {
        reads: Vec<(u64, usize)>,
        writes: Vec<(u64, usize)>,
        grows: usize,
    }
    struct Counted {
        bytes: VecMemory,
        traffic: Rc<RefCell<Traffic>>,
    }
    // SAFETY: Counted uniquely owns the byte authority and only shares counters.
    unsafe impl Memory for Counted {
        fn len(&self) -> u64 {
            self.bytes.len()
        }
        fn grow_to(&mut self, end: u64) -> Result<()> {
            self.traffic.borrow_mut().grows += 1;
            self.bytes.grow_to(end)
        }
        fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
            self.traffic.borrow_mut().reads.push((at, out.len()));
            self.bytes.read(at, out)
        }
        fn write(&mut self, at: u64, bytes: &[u8]) -> Result<()> {
            self.traffic.borrow_mut().writes.push((at, bytes.len()));
            self.bytes.write(at, bytes)
        }
    }
    let traffic = Rc::new(RefCell::new(Traffic::default()));
    let mut arena = Arena::format(Counted {
        bytes: VecMemory::new(),
        traffic: traffic.clone(),
    })
    .unwrap();
    let mut filter = MementoFilter::new(
        &mut arena,
        MementoConfig {
            quotient_bits: 12,
            fingerprint_bits: 17,
            max_range_len: 1024,
            ..config()
        },
    )
    .unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    for key in 0..512 {
        assert_eq!(
            filter
                .try_insert(&mut arena, key * 104_729, &mut w)
                .unwrap(),
            MementoInsert::Inserted
        );
    }
    for inserting in [true, false] {
        *traffic.borrow_mut() = Traffic::default();
        if inserting {
            assert_eq!(
                filter.try_insert(&mut arena, u64::MAX - 3, &mut w).unwrap(),
                MementoInsert::Inserted
            );
        } else {
            assert!(
                filter
                    .remove_known_present(&mut arena, u64::MAX - 3, &mut w)
                    .unwrap()
            );
        }
        let observed = traffic.borrow();
        assert!(observed.reads.len() <= 3, "{} reads", observed.reads.len());
        assert!(
            observed
                .writes
                .iter()
                .map(|(_, bytes)| bytes)
                .sum::<usize>()
                < 64
        );
        assert_eq!(observed.grows, 0);
    }
    assert_eq!(filter.len(), 512);
    filter.check_integrity(&arena, &mut w).unwrap();
}

#[test]
fn publisher_preserves_complete_image_and_zero_padding_at_all_slot_widths() {
    for width in 1..=8u8 {
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let bits = width * 8;
        let fingerprint_bits = bits.min(32);
        let mut filter = MementoFilter::new(
            &mut arena,
            MementoConfig {
                quotient_bits: 14,
                fingerprint_bits,
                max_range_len: 1u64 << (bits - fingerprint_bits),
                ..config()
            },
        )
        .unwrap();
        let geometry = filter.geometry();
        assert_eq!(geometry.slot_bytes, width as usize);
        let mut buffer = NodeBuffer::new();
        for round in 0..2 {
            let proposed = Image {
                metadata: (0..geometry.metadata_bytes())
                    .map(|i| if round == 0 { (i * 157) as u8 } else { 0 })
                    .collect(),
                slots: (0..geometry.slots)
                    .map(|i| {
                        if round == 0 {
                            u64::from(i).wrapping_mul(0x91f3_3b27_516d_fa15)
                        } else {
                            0
                        }
                    })
                    .collect(),
                used: 0,
            };
            buffer.workspace().bytes_mut().fill(0xa5);
            filter.publish(&mut arena, &proposed, &mut buffer.workspace());
            let mut expected = vec![0; geometry.bytes() as usize];
            for (at, byte) in expected.iter_mut().enumerate() {
                if at < proposed.metadata.len() {
                    *byte = proposed.metadata[at];
                } else if at >= geometry.data_at as usize {
                    let payload = at - geometry.data_at as usize;
                    if let Some(slot) = proposed.slots.get(payload / width as usize) {
                        *byte = (slot >> (payload % width as usize * 8)) as u8;
                    }
                }
            }
            let mut actual = vec![0; expected.len()];
            filter.nodes.read_at(&arena, 0, &mut actual).unwrap();
            assert_eq!(actual, expected, "width={width}, round={round}");
        }
    }
}

#[test]
fn borrowed_spans_decode_every_width_at_node_and_window_edges() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut nodes = Collection::new(&mut arena).unwrap();
    let data: Vec<u8> = (0..NODE_BYTES * 3)
        .map(|i| ((i * 157 + i / 7) & 255) as u8)
        .collect();
    nodes.ensure_nodes(&mut arena, 3).unwrap();
    nodes.write_at(&mut arena, 0, &data).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    for (first, end) in [(0, data.len()), (NODE_BYTES - 3, NODE_BYTES * 2 + 3)] {
        let mut span = ReadSpan::new(&nodes, &arena, &mut w, first as u64, end as u64);
        let probes = (first..end).step_by(131).chain(
            (NODE_BYTES - 8..NODE_BYTES + 8)
                .chain(NODE_BYTES * 2 - 8..NODE_BYTES * 2 + 8)
                .filter(|&at| first <= at && at < end),
        );
        for at in probes {
            for width in 0..=8.min(end - at) {
                let expected = data[at..at + width]
                    .iter()
                    .enumerate()
                    .fold(0, |value, (i, &byte)| value | (u64::from(byte) << (i * 8)));
                assert_eq!(span.value(at as u64, width).unwrap(), expected);
            }
        }
        assert!(span.value(end as u64, 1).is_err());
        assert!(span.value(first as u64, 9).is_err());
        assert!(span.value(u64::MAX - 3, 8).is_err());
    }
    let mut span = ReadSpan::new(&nodes, &arena, &mut w, 0, data.len() as u64);
    for at in (0..data.len()).step_by(8) {
        assert_eq!(
            span.word(at as u64).unwrap(),
            u64::from_le_bytes(data[at..at + 8].try_into().unwrap())
        );
    }
}

#[test]
fn paper_keepsake_cases_and_base_counter_have_independent_bit_fixtures() {
    for (mementos, expected) in [
        (vec![1], vec![21]),
        (vec![1, 3], vec![21, 23]),
        (vec![0, 1, 2, 3], vec![20, 3, 38]),
    ] {
        let boxes = vec![Keepsake {
            fingerprint: 5,
            mementos,
        }];
        assert_eq!(encode_boxes(&boxes, 2, 4), expected);
        assert_eq!(decode_boxes(&expected, 2, 4, 100).unwrap(), boxes);
    }
    // l'=3 in radix 3 has digits [1,0], prefixed with [3].
    // r-bit chunks [3,1,0,1,1,1] => 6-bit slots [7,21].
    let boxes = vec![Keepsake {
        fingerprint: 5,
        mementos: vec![0, 1, 1, 1, 3],
    }];
    assert_eq!(encode_boxes(&boxes, 2, 4), [20, 3, 7, 21]);
    assert_eq!(decode_boxes(&[20, 3, 7, 21], 2, 4, 100).unwrap(), boxes);
    // Zero fingerprints use the paper's uncompressed special case.
    let zero = vec![Keepsake {
        fingerprint: 0,
        mementos: vec![0, 1, 2, 3],
    }];
    assert_eq!(encode_boxes(&zero, 2, 4), [0, 1, 2, 3]);
    assert_eq!(decode_boxes(&[0, 1, 2, 3], 2, 4, 100).unwrap(), zero);
}

#[test]
fn all_encoding_widths_and_repeated_mementos_round_trip() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut nodes = Collection::new(&mut arena).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    for r in 0..=32 {
        for f in [1, 4, 8, 32] {
            for count in [1, 2, 3, 4, 5, 17, 31, 32, 127, 257] {
                let mut boxes = Vec::new();
                for fingerprint in [0, 1, bitmask(f)] {
                    if boxes
                        .last()
                        .is_some_and(|b: &Keepsake| b.fingerprint == fingerprint)
                    {
                        continue;
                    }
                    boxes.push(Keepsake {
                        fingerprint,
                        mementos: (0..count).map(|i| i as u64 & bitmask(r)).collect(),
                    });
                    boxes.last_mut().unwrap().mementos.sort();
                }
                let encoded = encode_boxes(&boxes, r, f);
                assert_eq!(
                    decode_boxes(&encoded, r, f, 10000).unwrap(),
                    boxes,
                    "r={r} f={f}"
                );
                // Start across a logical node edge, independently packing the
                // fixed slots. Compare the allocation-free query decoder with
                // the full codec for every supported width and multiplicity.
                let slot_bytes = (r as usize + f as usize).div_ceil(8);
                let bytes: Vec<_> = encoded
                    .iter()
                    .flat_map(|v| v.to_le_bytes().into_iter().take(slot_bytes))
                    .collect();
                let data_at = NODE_BYTES as u64 - 3;
                nodes
                    .ensure_nodes(
                        &mut arena,
                        (data_at + bytes.len() as u64).div_ceil(NODE_BYTES as u64),
                    )
                    .unwrap();
                nodes.write_at(&mut arena, data_at, &bytes).unwrap();
                for query in [0, 1, bitmask(f)] {
                    for (low, high) in [(0, 0), (bitmask(r) / 2, bitmask(r)), (0, bitmask(r))] {
                        let expected = boxes.iter().any(|b| {
                            b.fingerprint == query
                                && b.mementos.iter().any(|m| low <= *m && *m <= high)
                        });
                        let mut slots = SlotReader::new(
                            &nodes,
                            &arena,
                            &mut w,
                            data_at,
                            0,
                            encoded.len() as u32 - 1,
                            r + f,
                        );
                        assert_eq!(
                            query_slots(&mut slots, r, f, 10000, query, low, high).unwrap(),
                            expected,
                            "r={r} f={f} count={count} query={query} range={low}..={high}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn word_rank_select_matches_serial_run_positions_across_metadata_nodes() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut nodes = Collection::new(&mut arena).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let slots = (1 << 16) + 4096u32;
    for lanes in [2u64, 3] {
        let mut bytes = vec![0u8; slots.div_ceil(64) as usize * lanes as usize * 8];
        let mut expected = Vec::new();
        let mut position = 0u32;
        let mut set = |slot: u32, lane: usize| {
            let at = slot as usize / 64 * lanes as usize * 8 + lane * 8 + slot as usize % 64 / 8;
            bytes[at] |= 1 << (slot % 8);
        };
        for canonical in (0..1u32 << 16).step_by(2) {
            let count = if canonical < 512 {
                3
            } else {
                1 + u32::from(canonical % 7 == 0)
            };
            let start = position.max(canonical);
            let end = start + count - 1;
            set(canonical, 0);
            set(end, 1);
            if lanes == 3 {
                // Extra keepsake ends must not count as quotient-run ends.
                for slot in start..end {
                    set(slot, 1);
                }
                set(end, 2);
            }
            expected.push((canonical, start, end));
            position = end + 1;
        }
        nodes
            .ensure_nodes(&mut arena, (bytes.len() as u64).div_ceil(NODE_BYTES as u64))
            .unwrap();
        nodes.write_at(&mut arena, 0, &bytes).unwrap();
        let mut metadata = RunMetadata::new(&nodes, &arena, slots, lanes, &mut w);
        for (canonical, start, end) in expected
            .iter()
            .step_by(53)
            .copied()
            .chain(expected.last().copied())
        {
            assert_eq!(
                metadata.locate(canonical, 4096).unwrap(),
                Some((start, end)),
                "lanes={lanes} canonical={canonical}"
            );
            assert_eq!(metadata.locate(canonical + 1, 4096).unwrap(), None);
        }
    }
}

#[test]
fn retained_contract_and_invalid_geometry_are_explicit() {
    fn admitted<T: NyxusData>() {}
    admitted::<MementoFilter>();
    admitted::<MementoConfig>();
    const CONTRACT: [u8; 32] = MementoConfig {
        quotient_bits: 8,
        fingerprint_bits: 8,
        max_range_len: 16,
        max_keys: 2048,
        max_shift_slots: 256,
        seed: 29,
    }
    .contract();
    assert_eq!(CONTRACT, config().contract());
    let mut changed = config();
    changed.seed += 1;
    assert_ne!(CONTRACT, changed.contract());
    changed = config();
    changed.max_range_len -= 1;
    assert_ne!(CONTRACT, changed.contract());
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    for bad in [
        MementoConfig {
            quotient_bits: 0,
            ..config()
        },
        MementoConfig {
            quotient_bits: 17,
            ..config()
        },
        MementoConfig {
            max_range_len: 0,
            ..config()
        },
        MementoConfig {
            max_range_len: (1u64 << 32) + 1,
            ..config()
        },
        MementoConfig {
            fingerprint_bits: 33,
            ..config()
        },
        MementoConfig {
            max_keys: 0,
            ..config()
        },
        MementoConfig {
            max_shift_slots: 4097,
            ..config()
        },
    ] {
        assert!(MementoFilter::new(&mut arena, bad).is_err());
    }
    assert_eq!(arena.root().allocated_blocks(), 0);
}

#[test]
fn randomized_exact_oracle_has_no_false_negatives_after_each_supported_delete() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut filter = MementoFilter::new(&mut arena, config()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let mut exact = BTreeSet::new();
    let mut random = 7u64;
    let mut full = 0;
    for step in 0..500 {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        if step % 4 == 3 && !exact.is_empty() {
            let key = *exact.iter().nth(random as usize % exact.len()).unwrap();
            assert!(
                filter
                    .remove_known_present(&mut arena, key, &mut w)
                    .unwrap()
            );
            exact.remove(&key);
        } else if !exact.contains(&random) {
            let before = image(&arena);
            let len = filter.len();
            let used = filter.encoded_slots();
            match filter.try_insert(&mut arena, random, &mut w).unwrap() {
                MementoInsert::Inserted => {
                    exact.insert(random);
                }
                MementoInsert::Full => {
                    full += 1;
                    assert_eq!(image(&arena), before);
                    assert_eq!((filter.len(), filter.encoded_slots()), (len, used));
                }
            }
        }
        assert_eq!(filter.len(), exact.len() as u64);
        for key in &exact {
            assert!(filter.may_contain(&arena, *key, &mut w).unwrap());
        }
        for _ in 0..8 {
            random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
            let lo = random.saturating_sub(8);
            let hi = lo.saturating_add(15);
            if exact.range(lo..=hi).next().is_some() {
                assert!(filter.may_contain_range(&arena, lo, hi, &mut w).unwrap());
            }
        }
    }
    assert!(full > 0);
}

#[test]
fn range_partition_and_integer_maximum_boundaries_are_safe() {
    for maximum in [1, 2, 3, 4, 15, 16, 17, 1u64 << 32] {
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let mut filter = MementoFilter::new(
            &mut arena,
            MementoConfig {
                max_range_len: maximum,
                ..config()
            },
        )
        .unwrap();
        let mut buffer = NodeBuffer::new();
        let mut w = buffer.workspace();
        let keys = [0, 1, 2, 15, 16, 17, 31, 32, u64::MAX - 1, u64::MAX];
        for key in keys {
            assert_eq!(
                filter.try_insert(&mut arena, key, &mut w).unwrap(),
                MementoInsert::Inserted
            );
        }
        for key in keys {
            let lo = key.saturating_sub(maximum - 1);
            assert!(filter.may_contain_range(&arena, lo, key, &mut w).unwrap());
            assert!(filter.may_contain(&arena, key, &mut w).unwrap());
        }
        assert!(filter.may_contain_range(&arena, 1, 0, &mut w).is_err());
        assert!(
            filter
                .may_contain_range(&arena, 0, maximum, &mut w)
                .is_err()
        );
        for key in keys {
            assert!(
                filter
                    .remove_known_present(&mut arena, key, &mut w)
                    .unwrap()
            );
        }
        assert!(filter.is_empty());
        assert!(!filter.may_contain(&arena, 0, &mut w).unwrap());
    }
}

#[test]
fn collision_multiplicity_full_and_shift_rejection_preserve_members() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut filter = MementoFilter::new(
        &mut arena,
        MementoConfig {
            quotient_bits: 4,
            fingerprint_bits: 1,
            max_keys: 100,
            max_shift_slots: 2,
            max_range_len: 1,
            ..config()
        },
    )
    .unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    // Same exact key is used as a multiset occurrence to exercise partial-hash
    // collisions independently of any exact-set duplicate admission policy.
    for _ in 0..3 {
        assert_eq!(
            filter.try_insert(&mut arena, 9, &mut w).unwrap(),
            MementoInsert::Inserted
        );
    }
    let before = image(&arena);
    assert_eq!(
        filter.try_insert(&mut arena, 9, &mut w).unwrap(),
        MementoInsert::Full
    );
    assert_eq!(image(&arena), before);
    assert_eq!(filter.len(), 3);
    for left in (0..3).rev() {
        assert!(filter.remove_known_present(&mut arena, 9, &mut w).unwrap());
        assert_eq!(filter.may_contain(&arena, 9, &mut w).unwrap(), left != 0);
    }
}

#[test]
fn authoritative_descriptor_reopens_and_rejects_other_roots() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut filter = MementoFilter::new(&mut arena, config()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    assert_eq!(
        filter.try_insert(&mut arena, 42, &mut w).unwrap(),
        MementoInsert::Inserted
    );
    let root = arena.root();
    let memory = arena.into_memory().unwrap();
    let mut arena = Arena::open(memory, root.clone()).unwrap();
    assert!(filter.may_contain(&arena, 42, &mut w).unwrap());
    let mut foreign = Arena::format(VecMemory::new()).unwrap();
    let before = image(&arena);
    assert!(filter.may_contain(&foreign, 42, &mut w).is_err());
    assert!(filter.try_insert(&mut foreign, 43, &mut w).is_err());
    assert!(
        filter
            .remove_known_present(&mut foreign, 42, &mut w)
            .is_err()
    );
    assert_eq!(image(&arena), before);
    filter.retire(&mut arena).unwrap();
    assert_eq!(root.allocated_blocks(), 0);
}

#[test]
fn bulk_capacity_arithmetic_matches_encoder_across_keepsake_cases() {
    for r in [0, 1, 2, 4, 8, 32] {
        for quotient_bits in [4, 8] {
            for max_shift_slots in [1, 7, 64] {
                let mut arena = Arena::format(VecMemory::new()).unwrap();
                let x = MementoFilter::new(
                    &mut arena,
                    MementoConfig {
                        quotient_bits,
                        max_shift_slots,
                        max_range_len: 1u64 << r,
                        ..config()
                    },
                )
                .unwrap();
                for n in 1..80 {
                    for fingerprint in [0, 1] {
                        let runs = [Run {
                            canonical: (1 << quotient_bits) - 2,
                            boxes: vec![Keepsake {
                                fingerprint,
                                mementos: vec![0; n],
                            }],
                        }];
                        assert_eq!(
                            x.bulk_fits_runs(&runs).unwrap(),
                            x.encode(&runs).unwrap().is_some(),
                            "r={r} q={quotient_bits} shift={max_shift_slots} n={n} f={fingerprint}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn bulk_mutations_match_scalar_outcomes_and_complete_payloads() {
    for config in [
        config(),
        MementoConfig {
            quotient_bits: 4,
            max_shift_slots: 7,
            max_keys: 17,
            ..config()
        },
    ] {
        let mut batch_arena = Arena::format(VecMemory::new()).unwrap();
        let mut scalar_arena = Arena::format(VecMemory::new()).unwrap();
        let mut batch = MementoFilter::new(&mut batch_arena, config).unwrap();
        let mut scalar = MementoFilter::new(&mut scalar_arena, config).unwrap();
        let mut buffer = NodeBuffer::new();
        let mut w = buffer.workspace();
        let keys: Vec<_> = (0..128u64)
            .rev()
            .map(|n| n.wrapping_mul(0x9e3779b97f4a7c15))
            .collect();
        let expected: Vec<_> = keys
            .iter()
            .map(|key| scalar.try_insert(&mut scalar_arena, *key, &mut w).unwrap())
            .collect();
        let actual = batch
            .try_insert_many(&mut batch_arena, &keys, &mut w)
            .unwrap();
        assert_eq!(actual, expected);
        assert_eq!(
            (batch.len(), batch.used_slots),
            (scalar.len(), scalar.used_slots)
        );
        assert_eq!(
            batch.read_runs(&batch_arena, &mut w).unwrap(),
            scalar.read_runs(&scalar_arena, &mut w).unwrap()
        );
        let mut batch_bytes = vec![0; batch.payload_bytes() as usize];
        let mut scalar_bytes = vec![0; scalar.payload_bytes() as usize];
        batch
            .nodes
            .read_at(&batch_arena, 0, &mut batch_bytes)
            .unwrap();
        scalar
            .nodes
            .read_at(&scalar_arena, 0, &mut scalar_bytes)
            .unwrap();
        assert_eq!(batch_bytes, scalar_bytes);
        let removes: Vec<_> = keys
            .iter()
            .zip(&expected)
            .filter_map(|(key, result)| (*result == MementoInsert::Inserted).then_some(*key))
            .rev()
            .collect();
        let expected: Vec<_> = removes
            .iter()
            .map(|key| {
                scalar
                    .remove_known_present(&mut scalar_arena, *key, &mut w)
                    .unwrap()
            })
            .collect();
        assert_eq!(
            batch
                .remove_known_present_many(&mut batch_arena, &removes, &mut w)
                .unwrap(),
            expected
        );
        batch
            .nodes
            .read_at(&batch_arena, 0, &mut batch_bytes)
            .unwrap();
        scalar
            .nodes
            .read_at(&scalar_arena, 0, &mut scalar_bytes)
            .unwrap();
        assert_eq!(batch_bytes, scalar_bytes);
        assert!(batch.is_empty());
        let before = image(&batch_arena);
        assert_eq!(
            batch.try_insert_many(
                &mut batch_arena,
                &vec![0; MEMENTO_MAX_BATCH_KEYS + 1],
                &mut w
            ),
            Err(Error::Capacity)
        );
        assert_eq!(before, image(&batch_arena));
    }
}

#[test]
fn bulk_full_rejects_only_that_input_before_a_later_compressed_success() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut x = MementoFilter::new(
        &mut arena,
        MementoConfig {
            quotient_bits: 2,
            max_keys: 8,
            max_shift_slots: 64,
            ..config()
        },
    )
    .unwrap();
    let partition = (0..1024).find(|p| x.identity(*p).1 != 0).unwrap();
    let other = (0..1024)
        .find(|p| x.identity(*p) != x.identity(partition))
        .unwrap();
    let keys = [
        partition * 16,
        partition * 16 + 1,
        partition * 16 + 2,
        other * 16,
        partition * 16 + 3,
    ];
    let mut w = NodeBuffer::new();
    assert_eq!(
        x.try_insert_many(&mut arena, &keys, &mut w.workspace())
            .unwrap(),
        [
            MementoInsert::Inserted,
            MementoInsert::Inserted,
            MementoInsert::Inserted,
            MementoInsert::Full,
            MementoInsert::Inserted
        ]
    );
    assert_eq!(x.len(), 4);
    let before = image(&arena);
    assert_eq!(
        x.try_insert_many(&mut arena, &[other * 16], &mut w.workspace())
            .unwrap(),
        [MementoInsert::Full]
    );
    assert_eq!(before, image(&arena));
}
