use super::*;
use crate::{Arena, NodeBuffer};
use cdk_rsx_platform::memory::{Memory, VecMemory};
use std::collections::{BTreeMap, BTreeSet};

fn config() -> AerisConfig {
    AerisConfig {
        quotient_bits: 8,
        remainder_bits: 2,
        max_range_len: 16,
        max_keys: 2048,
        max_shift_slots: 256,
        max_fingerprint_bits: 128,
        seed: 99,
    }
}
fn image(arena: &Arena<VecMemory>) -> Vec<u8> {
    arena.with_memory(|m| {
        let mut out = vec![0; m.len() as usize];
        m.read(0, &mut out).unwrap();
        out
    })
}
fn backing(exact: &BTreeSet<u64>) -> Vec<u64> {
    exact.iter().copied().collect()
}

#[test]
fn sorted_prefix_lookup_matches_linear_intervals_at_all_hash_boundaries() {
    let widths = [8u8, 16, 32, 64, 65, 95, 127, 128];
    let boxes: Vec<_> = (0..=255u128)
        .filter(|tag| tag % 3 != 0)
        .map(|tag| Keepsake {
            fingerprint: prefix(
                (tag << 120) | (tag.wrapping_mul(0x9e37_79b9_7f4a_7c15) << 32) | tag,
                widths[tag as usize % widths.len()],
            ),
            mementos: vec![0],
        })
        .collect();
    let check = |hash| {
        assert_eq!(
            matching_box(&boxes, hash),
            boxes.iter().position(|b| matches(b.fingerprint, hash)),
            "hash={hash:032x}"
        );
    };
    check(0);
    check(u128::MAX);
    for b in &boxes {
        let start = b.fingerprint.value << (128 - b.fingerprint.bits);
        let end = start | mask128(128 - b.fingerprint.bits);
        check(start);
        check(end);
        if let Some(before) = start.checked_sub(1) {
            check(before);
        }
        if let Some(after) = end.checked_add(1) {
            check(after);
        }
    }
    let mut random = 0x9e37_79b9_7f4a_7c15_a076_1d64_78bd_642fu128;
    for _ in 0..4096 {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        check(random);
    }
}

#[test]
fn complete_backing_still_checks_every_identity_and_preserves_error_priority() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut filter = AerisFilter::new(&mut arena, config()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let keys: Vec<_> = (0..64).map(|key| key * 37).collect();
    assert!(
        filter
            .try_insert_many(&mut arena, &keys, &mut w)
            .unwrap()
            .iter()
            .all(|result| *result == AerisInsert::Inserted)
    );
    let boxes = filter.read_boxes(&arena, &mut w).unwrap();
    filter.validate_backing(&boxes, &keys).unwrap();
    let missing = (10_000..100_000)
        .find(|key| {
            boxes.iter().all(|b| {
                !matches(
                    b.fingerprint,
                    filter.partition_hash(*key >> filter.memento_bits),
                )
            })
        })
        .unwrap();
    let mut wrong = keys.clone();
    wrong[0] = 1; // Same partition and fingerprint, wrong memento.
    assert_eq!(
        filter.validate_backing(&boxes, &wrong),
        Err(Error::InvalidInput("Aeris backing-key memento mismatch"))
    );
    wrong[1] = missing;
    assert_eq!(
        filter.validate_backing(&boxes, &wrong),
        Err(Error::InvalidInput(
            "Aeris backing-key fingerprint mismatch"
        ))
    );
    wrong[2] = missing;
    assert_eq!(
        filter.validate_backing(&boxes, &wrong),
        Err(Error::InvalidInput("Aeris exact-set duplicate"))
    );
    let before = image(&arena);
    assert!(
        filter
            .remove_known_present(&mut arena, keys[0], &wrong, &mut w)
            .is_err()
    );
    assert_eq!(filter.len(), keys.len() as u64);
    assert_eq!(image(&arena), before);
}

#[test]
fn complete_decoder_streams_packed_slots_across_nodes_at_every_byte_width() {
    for width in 1..=8u8 {
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let bits = width * 8;
        let remainder_bits = (bits - 1).min(32);
        let mut filter = AerisFilter::new(
            &mut arena,
            AerisConfig {
                quotient_bits: 14,
                remainder_bits,
                max_range_len: 1u64 << (bits - remainder_bits),
                ..config()
            },
        )
        .unwrap();
        let boxes: Vec<_> = [
            0,
            NODE_BYTES / width as usize - 1,
            NODE_BYTES * 2 / width as usize + 1,
        ]
        .into_iter()
        .enumerate()
        .map(|(index, canonical)| {
            let mut fingerprint = AerisFingerprint {
                value: (canonical as u128) << remainder_bits | 1,
                bits: filter.initial_bits(),
            };
            if index == 1 {
                fingerprint.value <<= filter.memento_bits;
                fingerprint.bits += filter.memento_bits;
            }
            Keepsake {
                fingerprint,
                mementos: if filter.memento_bits == 1 {
                    vec![0, 1]
                } else {
                    vec![0, 1, 3, 127, 200]
                },
            }
        })
        .collect();
        let proposed = filter.encode(&boxes).unwrap().unwrap();
        let mut buffer = NodeBuffer::new();
        filter.publish(&mut arena, &proposed, &mut buffer.workspace());
        filter.used_slots = proposed.used;
        filter.len = boxes.iter().map(|b| b.mementos.len() as u64).sum();
        buffer.workspace().bytes_mut().fill(0xa5);
        assert_eq!(
            filter.read_boxes(&arena, &mut buffer.workspace()).unwrap(),
            boxes,
            "slot bytes={width}"
        );
        assert_eq!(
            filter.encode(&boxes).unwrap().unwrap().slots,
            proposed.slots
        );
    }
}

#[test]
fn publisher_preserves_complete_image_and_zero_padding_at_all_slot_widths() {
    for width in 1..=8u8 {
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let bits = width * 8;
        let remainder_bits = (bits - 1).min(32);
        let mut filter = AerisFilter::new(
            &mut arena,
            AerisConfig {
                quotient_bits: 14,
                remainder_bits,
                max_range_len: 1u64 << (bits - remainder_bits),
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
fn assert_model(
    filter: &AerisFilter,
    arena: &Arena<VecMemory>,
    exact: &BTreeSet<u64>,
    w: &mut Workspace,
) {
    assert_eq!(filter.len(), exact.len() as u64);
    for key in exact {
        assert!(filter.may_contain(arena, *key, w).unwrap(), "lost {key}");
    }
    let boxes = filter.read_boxes(arena, w).unwrap();
    filter.validate_backing(&boxes, &backing(exact)).unwrap();
    for lower in [0u64, 1, 15, 16, 127, 511, 4095, u64::MAX - 15] {
        let upper = lower + (filter.config.max_range_len.min(16) - 1);
        assert_eq!(
            filter.may_contain_range(arena, lower, upper, w).unwrap(),
            filter.query_boxes(&boxes, lower, upper)
        );
    }
    assert!(
        boxes
            .iter()
            .all(|b| b.mementos.windows(2).all(|p| p[0] < p[1]))
    );
    assert!(boxes.iter().enumerate().all(|(i, b)| {
        boxes[i + 1..]
            .iter()
            .all(|c| !overlaps(b.fingerprint, c.fingerprint))
    }));
}
fn colliding_partitions(filter: &AerisFilter) -> (u64, u64) {
    let mut seen = BTreeMap::new();
    for partition in 0..100_000u64 {
        let initial = prefix(filter.partition_hash(partition), filter.initial_bits());
        if let Some(old) = seen.insert(initial, partition) {
            return (old, partition);
        }
    }
    panic!("no small independent collision fixture");
}

#[test]
fn paper_three_metadata_bits_extension_quanta_and_padding_have_bit_fixtures() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    for (value, bits, expected) in [
        (19u128, 6, vec![3, 57]),
        (78, 8, vec![35, 36, 3]),
        (5037, 14, vec![35, 45, 36, 3]),
    ] {
        let mut filter = AerisFilter::new(
            &mut arena,
            AerisConfig {
                quotient_bits: 2,
                remainder_bits: 4,
                max_range_len: 4,
                max_keys: 100,
                max_shift_slots: 64,
                max_fingerprint_bits: 128,
                ..config()
            },
        )
        .unwrap();
        // These boxes need more payload than this deliberately tiny quotient
        // universe's 95% load, so test the codec with a larger nominal geometry.
        filter.config.quotient_bits = 6;
        let adjusted = AerisFingerprint {
            value,
            bits: bits + 4,
        };
        let boxes = vec![Keepsake {
            fingerprint: adjusted,
            mementos: vec![0, 1, 2, 3],
        }];
        let proposed = filter.encode(&boxes).unwrap().unwrap();
        let start = filter.canonical(adjusted) as usize;
        assert_eq!(&proposed.slots[start..start + expected.len()], expected);
        assert!(flag(&proposed.metadata, start as u32, 0));
        assert!(flag(
            &proposed.metadata,
            (start + expected.len() - 1) as u32,
            1
        ));
        assert!(flag(
            &proposed.metadata,
            (start + expected.len() - 1) as u32,
            2
        ));
        assert_eq!(flag(&proposed.metadata, start as u32, 2), bits > 6);
        filter.publish(&mut arena, &proposed, &mut w);
        filter.len = 4;
        filter.used_slots = proposed.used;
        assert_eq!(filter.read_boxes(&arena, &mut w).unwrap(), boxes);
    }
}

#[test]
fn adaptation_splits_colliding_partitions_including_real_keys_outside_range() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut filter = AerisFilter::new(&mut arena, config()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let (p, other) = colliding_partitions(&filter);
    assert_eq!((p, other), (17, 56));
    let query = p * 16 + 5;
    let keys = [p * 16, other * 16 + 5];
    let exact = BTreeSet::from(keys);
    for key in keys {
        assert_eq!(
            filter.try_insert(&mut arena, key, &mut w).unwrap(),
            AerisInsert::Inserted
        );
    }
    assert!(filter.may_contain(&arena, query, &mut w).unwrap());
    assert_eq!(
        filter
            .refine_false_positive(&mut arena, query, query, &backing(&exact), &mut w)
            .unwrap(),
        AerisRefinement::Refined
    );
    assert!(!filter.may_contain(&arena, query, &mut w).unwrap());
    assert_eq!(filter.refinement_count(), 1);
    assert_model(&filter, &arena, &exact, &mut w);
    // Neither a true negative nor a true positive causes another refinement.
    let before = image(&arena);
    assert_eq!(
        filter
            .refine_false_positive(&mut arena, query, query, &backing(&exact), &mut w)
            .unwrap(),
        AerisRefinement::NotFalsePositive
    );
    assert_eq!(
        filter
            .refine_false_positive(&mut arena, keys[0], keys[0], &backing(&exact), &mut w)
            .unwrap(),
        AerisRefinement::NotFalsePositive
    );
    assert_eq!(image(&arena), before);
    assert_eq!(filter.refinement_count(), 1);
    // Insertion after adaptation must choose a prefix disjoint from every
    // existing extended box, rather than reintroduce a shorter ambiguous box.
    let initial = prefix(filter.partition_hash(p), filter.initial_bits());
    let boxes = filter.read_boxes(&arena, &mut w).unwrap();
    let next = (0..1_000_000u64)
        .find(|candidate| {
            prefix(filter.partition_hash(*candidate), filter.initial_bits()) == initial
                && boxes
                    .iter()
                    .all(|b| !matches(b.fingerprint, filter.partition_hash(*candidate)))
        })
        .unwrap()
        * 16
        + 2;
    assert_eq!(
        filter.try_insert(&mut arena, next, &mut w).unwrap(),
        AerisInsert::Inserted
    );
    let mut exact = exact;
    exact.insert(next);
    assert_model(&filter, &arena, &exact, &mut w);
}

#[test]
fn distinct_memento_deletion_consults_complete_backing_to_preserve_shared_identity() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut filter = AerisFilter::new(&mut arena, config()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let (p, q) = colliding_partitions(&filter);
    let keys = [p * 16 + 5, q * 16 + 5];
    for key in keys {
        assert_eq!(
            filter.try_insert(&mut arena, key, &mut w).unwrap(),
            AerisInsert::Inserted
        );
    }
    assert_eq!(filter.read_boxes(&arena, &mut w).unwrap()[0].mementos, [5]);
    assert!(
        filter
            .remove_known_present(&mut arena, keys[0], &keys, &mut w)
            .unwrap()
    );
    assert!(filter.may_contain(&arena, keys[1], &mut w).unwrap());
    assert_eq!(filter.len(), 1);
    assert!(
        filter
            .remove_known_present(&mut arena, keys[1], &keys[1..], &mut w)
            .unwrap()
    );
    assert!(filter.is_empty());
    assert!(!filter.may_contain(&arena, keys[1], &mut w).unwrap());
}

#[test]
fn inclusive_two_partition_false_positive_refines_both_endpoints() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut filter = AerisFilter::new(&mut arena, config()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let target = prefix(filter.partition_hash(18), filter.initial_bits());
    let other = (0..100_000u64)
        .find(|p| {
            ![17, 18, 56].contains(p)
                && prefix(filter.partition_hash(*p), filter.initial_bits()) == target
        })
        .unwrap();
    let exact = BTreeSet::from([272, 293, 911, other * 16]);
    for key in &exact {
        assert_eq!(
            filter.try_insert(&mut arena, *key, &mut w).unwrap(),
            AerisInsert::Inserted
        );
    }
    assert!(exact.range(287..=288).next().is_none());
    assert!(filter.may_contain_range(&arena, 287, 288, &mut w).unwrap());
    assert_eq!(
        filter
            .refine_false_positive(&mut arena, 287, 288, &backing(&exact), &mut w)
            .unwrap(),
        AerisRefinement::Refined
    );
    assert!(!filter.may_contain_range(&arena, 287, 288, &mut w).unwrap());
    assert_model(&filter, &arena, &exact, &mut w);
}

#[test]
fn capacity_fingerprint_and_bad_backing_rejections_preserve_every_byte() {
    for fingerprint_limit in [true, false] {
        let cfg = AerisConfig {
            quotient_bits: if fingerprint_limit { 8 } else { 2 },
            remainder_bits: 1,
            max_fingerprint_bits: if fingerprint_limit { 9 } else { 128 },
            ..config()
        };
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let mut filter = AerisFilter::new(&mut arena, cfg).unwrap();
        let mut buffer = NodeBuffer::new();
        let mut w = buffer.workspace();
        let (p, q) = colliding_partitions(&filter);
        let keys = [p * 16, q * 16 + 5];
        let query = p * 16 + 5;
        for key in keys {
            assert_eq!(
                filter.try_insert(&mut arena, key, &mut w).unwrap(),
                AerisInsert::Inserted
            );
        }
        let before = image(&arena);
        let control = (
            filter.len(),
            filter.encoded_slots(),
            filter.refinement_count(),
            filter.block_count(),
        );
        assert_eq!(
            filter
                .refine_false_positive(&mut arena, query, query, &keys, &mut w)
                .unwrap(),
            if fingerprint_limit {
                AerisRefinement::FingerprintLimit
            } else {
                AerisRefinement::Full
            }
        );
        assert_eq!(image(&arena), before);
        assert_eq!(
            (
                filter.len(),
                filter.encoded_slots(),
                filter.refinement_count(),
                filter.block_count()
            ),
            control
        );
        assert!(
            filter
                .refine_false_positive(&mut arena, query, query, &keys[..1], &mut w)
                .is_err()
        );
        assert!(
            filter
                .refine_false_positive(&mut arena, query, query, &[keys[0], keys[0]], &mut w)
                .is_err()
        );
        assert!(
            filter
                .remove_known_present(&mut arena, keys[0], &[], &mut w)
                .is_err()
        );
        assert_eq!(image(&arena), before);
    }
}

#[test]
fn randomized_updates_refinement_and_range_oracle_never_lose_real_keys() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut filter = AerisFilter::new(
        &mut arena,
        AerisConfig {
            quotient_bits: 6,
            ..config()
        },
    )
    .unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let mut exact = BTreeSet::new();
    let mut random = 11u64;
    let mut refined = 0;
    for step in 0..240 {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        if step % 4 == 3 && !exact.is_empty() {
            let key = *exact.iter().nth(random as usize % exact.len()).unwrap();
            assert!(
                filter
                    .remove_known_present(&mut arena, key, &backing(&exact), &mut w)
                    .unwrap()
            );
            exact.remove(&key);
        } else {
            let key = random % 4096;
            if !exact.contains(&key) {
                let before = image(&arena);
                let len = filter.len();
                match filter.try_insert(&mut arena, key, &mut w).unwrap() {
                    AerisInsert::Inserted => {
                        exact.insert(key);
                    }
                    _ => {
                        assert_eq!(image(&arena), before);
                        assert_eq!(filter.len(), len);
                    }
                }
            }
        }
        if step % 7 == 0 {
            for query in (random % 4096)..(random % 4096 + 64) {
                if !exact.contains(&query) && filter.may_contain(&arena, query, &mut w).unwrap() {
                    let before = image(&arena);
                    match filter
                        .refine_false_positive(&mut arena, query, query, &backing(&exact), &mut w)
                        .unwrap()
                    {
                        AerisRefinement::Refined => {
                            refined += 1;
                            assert!(!filter.may_contain(&arena, query, &mut w).unwrap());
                        }
                        _ => assert_eq!(image(&arena), before),
                    }
                    break;
                }
            }
        }
        assert_model(&filter, &arena, &exact, &mut w);
        let lower = random % 4096;
        let upper = lower + 15;
        if exact.range(lower..=upper).next().is_some() {
            assert!(
                filter
                    .may_contain_range(&arena, lower, upper, &mut w)
                    .unwrap()
            );
        }
    }
    assert!(refined > 0);
}

#[test]
fn long_fingerprint_128_bits_encoding_and_maximum_integer_ranges_are_bounded() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let mut filter = AerisFilter::new(
        &mut arena,
        AerisConfig {
            quotient_bits: 8,
            remainder_bits: 4,
            ..config()
        },
    )
    .unwrap();
    let boxes = vec![Keepsake {
        fingerprint: AerisFingerprint {
            value: u128::MAX,
            bits: 128,
        },
        mementos: vec![0, 1, 15],
    }];
    let encoded = filter.encode(&boxes).unwrap().unwrap();
    filter.publish(&mut arena, &encoded, &mut w);
    filter.len = 3;
    filter.used_slots = encoded.used;
    assert_eq!(filter.read_boxes(&arena, &mut w).unwrap(), boxes);
    let run = {
        let g = filter.geometry();
        let mut metadata = RunMetadata::new(&filter.nodes, &arena, g.slots, 3, &mut w);
        let (start, end) = metadata
            .locate(255, filter.config.max_shift_slots)
            .unwrap()
            .unwrap();
        QueryRun::read(&mut metadata, start, end).unwrap()
    };
    for (low, high, expected) in [(0, 0, true), (2, 14, false), (15, 15, true)] {
        let g = filter.geometry();
        let mut slots = SlotReader::new(
            &filter.nodes,
            &arena,
            &mut w,
            g.data_at,
            run.start,
            run.end,
            g.width,
        );
        assert_eq!(
            filter
                .query_run(&mut slots, &run, 255, u128::MAX, low, high)
                .unwrap(),
            expected
        );
    }
    for maximum in [1, 2, 3, 16, 17, 1u64 << 32] {
        let mut filter = AerisFilter::new(
            &mut arena,
            AerisConfig {
                max_range_len: maximum,
                ..config()
            },
        )
        .unwrap();
        let keys = [0, 1, u64::MAX - 1, u64::MAX];
        for key in keys {
            assert_eq!(
                filter.try_insert(&mut arena, key, &mut w).unwrap(),
                AerisInsert::Inserted
            );
        }
        for key in keys {
            assert!(
                filter
                    .may_contain_range(&arena, key.saturating_sub(maximum - 1), key, &mut w)
                    .unwrap()
            );
        }
        assert!(
            filter
                .may_contain_range(&arena, 0, maximum, &mut w)
                .is_err()
        );
        assert!(
            filter
                .may_contain_range(&arena, u64::MAX, 0, &mut w)
                .is_err()
        );
    }
}

#[test]
fn retained_contract_provider_reopen_and_foreign_storage_rejection() {
    fn admitted<T: NyxusData>() {}
    admitted::<AerisFilter>();
    admitted::<AerisConfig>();
    assert_ne!(
        config().contract(),
        AerisConfig {
            max_fingerprint_bits: 64,
            ..config()
        }
        .contract()
    );
    assert_ne!(
        config().contract(),
        AerisConfig {
            seed: 100,
            ..config()
        }
        .contract()
    );
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut filter = AerisFilter::new(&mut arena, config()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    assert_eq!(filter.block_count(), 0);
    assert_eq!(
        filter.try_insert(&mut arena, 42, &mut w).unwrap(),
        AerisInsert::Inserted
    );
    let root = arena.root();
    let memory = arena.into_memory().unwrap();
    let mut arena = Arena::open(memory, root.clone()).unwrap();
    assert!(filter.may_contain(&arena, 42, &mut w).unwrap());
    let mut foreign = Arena::format(VecMemory::new()).unwrap();
    let before = image(&arena);
    assert!(filter.try_insert(&mut foreign, 43, &mut w).is_err());
    assert!(
        filter
            .refine_false_positive(&mut foreign, 0, 0, &[42], &mut w)
            .is_err()
    );
    assert!(
        filter
            .remove_known_present(&mut foreign, 42, &[42], &mut w)
            .is_err()
    );
    assert_eq!(image(&arena), before);
    filter.retire(&mut arena).unwrap();
    assert_eq!(root.allocated_blocks(), 0);
}

#[test]
fn bulk_mutations_match_scalar_capacity_collision_and_backing_results() {
    for config in [
        config(),
        AerisConfig {
            quotient_bits: 4,
            max_shift_slots: 7,
            max_keys: 31,
            ..config()
        },
    ] {
        let mut batch_arena = Arena::format(VecMemory::new()).unwrap();
        let mut scalar_arena = Arena::format(VecMemory::new()).unwrap();
        let mut batch = AerisFilter::new(&mut batch_arena, config).unwrap();
        let mut scalar = AerisFilter::new(&mut scalar_arena, config).unwrap();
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
        assert_eq!(
            batch
                .try_insert_many(&mut batch_arena, &keys, &mut w)
                .unwrap(),
            expected
        );
        assert_eq!(
            (batch.len(), batch.used_slots),
            (scalar.len(), scalar.used_slots)
        );
        assert_eq!(
            batch.read_boxes(&batch_arena, &mut w).unwrap(),
            scalar.read_boxes(&scalar_arena, &mut w).unwrap()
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
        let admitted: Vec<_> = keys
            .iter()
            .zip(&expected)
            .filter_map(|(key, result)| (*result == AerisInsert::Inserted).then_some(*key))
            .collect();
        let mut remaining = admitted.clone();
        let removes: Vec<_> = admitted
            .iter()
            .rev()
            .copied()
            .chain(admitted.first().copied())
            .collect();
        let expected: Vec<_> = removes
            .iter()
            .map(|key| {
                let yes = scalar
                    .remove_known_present(&mut scalar_arena, *key, &remaining, &mut w)
                    .unwrap();
                if yes {
                    remaining.retain(|other| other != key);
                }
                yes
            })
            .collect();
        let before = image(&batch_arena);
        assert!(
            batch
                .remove_known_present_many(
                    &mut batch_arena,
                    &removes,
                    &admitted[..admitted.len() - 1],
                    &mut w
                )
                .is_err()
        );
        assert_eq!(before, image(&batch_arena));
        assert_eq!(
            batch
                .remove_known_present_many(&mut batch_arena, &removes, &admitted, &mut w)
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
    }
}

#[test]
fn singleton_batches_match_scalar_full_backing_and_complete_bytes() {
    let payload = |filter: &AerisFilter, arena: &Arena<VecMemory>| {
        let mut bytes = vec![0; filter.payload_bytes() as usize];
        filter.nodes.read_at(arena, 0, &mut bytes).unwrap();
        bytes
    };
    for cfg in [
        config(),
        AerisConfig {
            max_keys: 4,
            ..config()
        },
    ] {
        let mut scalar_arena = Arena::format(VecMemory::new()).unwrap();
        let mut batch_arena = Arena::format(VecMemory::new()).unwrap();
        let mut scalar = AerisFilter::new(&mut scalar_arena, cfg).unwrap();
        let mut batch = AerisFilter::new(&mut batch_arena, cfg).unwrap();
        let mut buffer = NodeBuffer::new();
        let mut w = buffer.workspace();
        let mut exact = Vec::new();
        for key in [0, 16, 32, 48, 64] {
            let result = scalar.try_insert(&mut scalar_arena, key, &mut w).unwrap();
            assert_eq!(
                batch
                    .try_insert_many(&mut batch_arena, &[key], &mut w)
                    .unwrap(),
                [result]
            );
            if result == AerisInsert::Inserted {
                exact.push(key);
            }
            assert!(payload(&scalar, &scalar_arena) == payload(&batch, &batch_arena));
            assert_eq!(
                (scalar.len(), scalar.used_slots),
                (batch.len(), batch.used_slots)
            );
        }
        let before = image(&batch_arena);
        assert_eq!(
            batch.remove_known_present_many(&mut batch_arena, &[16], &[], &mut w),
            Err(Error::InvalidInput("Aeris complete backing-key bound"))
        );
        assert_eq!(image(&batch_arena), before);
        for key in [16, 16, 9999, 0, 32, 48, 64] {
            let result = scalar
                .remove_known_present(&mut scalar_arena, key, &exact, &mut w)
                .unwrap();
            assert_eq!(
                batch
                    .remove_known_present_many(&mut batch_arena, &[key], &exact, &mut w)
                    .unwrap(),
                [result]
            );
            if result {
                exact.retain(|old| *old != key);
            }
            assert!(payload(&scalar, &scalar_arena) == payload(&batch, &batch_arena));
            assert_eq!(
                (scalar.len(), scalar.used_slots),
                (batch.len(), batch.used_slots)
            );
        }
        assert!(batch.is_empty());
    }
}

#[test]
fn bulk_size_preflight_and_unchanged_full_preserve_complete_image() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut x = AerisFilter::new(
        &mut arena,
        AerisConfig {
            max_keys: 1,
            ..config()
        },
    )
    .unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    assert_eq!(
        x.try_insert_many(&mut arena, &[1], &mut w).unwrap(),
        [AerisInsert::Inserted]
    );
    let before = image(&arena);
    assert_eq!(
        x.try_insert_many(&mut arena, &[2, 3], &mut w).unwrap(),
        [AerisInsert::Full; 2]
    );
    assert_eq!(
        x.try_insert_many(&mut arena, &vec![2; AERIS_MAX_BATCH_KEYS + 1], &mut w),
        Err(Error::Capacity)
    );
    assert_eq!(before, image(&arena));
}

#[test]
fn bulk_full_does_not_hide_later_compressed_aeris_success() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut x = AerisFilter::new(
        &mut arena,
        AerisConfig {
            quotient_bits: 2,
            max_keys: 8,
            max_shift_slots: 64,
            ..config()
        },
    )
    .unwrap();
    let other = (1..1024)
        .find(|p| {
            prefix(x.partition_hash(*p), x.initial_bits())
                != prefix(x.partition_hash(0), x.initial_bits())
        })
        .unwrap();
    let keys = [0, 1, 2, other * 16, 3];
    let mut w = NodeBuffer::new();
    assert_eq!(
        x.try_insert_many(&mut arena, &keys, &mut w.workspace())
            .unwrap(),
        [
            AerisInsert::Inserted,
            AerisInsert::Inserted,
            AerisInsert::Inserted,
            AerisInsert::Full,
            AerisInsert::Inserted
        ]
    );
    assert_eq!(x.len(), 4);
    let before = image(&arena);
    assert_eq!(
        x.try_insert_many(&mut arena, &[other * 16], &mut w.workspace())
            .unwrap(),
        [AerisInsert::Full]
    );
    assert_eq!(before, image(&arena));
    assert_eq!(
        x.remove_known_present_many(&mut arena, &[0, 1, 2, 3], &[0, 1, 2, 3], &mut w.workspace())
            .unwrap(),
        [true; 4]
    );
    assert!(x.is_empty());
}
