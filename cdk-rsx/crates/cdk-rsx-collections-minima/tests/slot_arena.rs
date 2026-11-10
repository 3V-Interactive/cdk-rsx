mod indexed_support;
use cdk_rsx_collections_minima::{Error, Fixed, SlotArena, SlotId};
use indexed_support::{random, storage};

#[test]
fn fresh_slice_allocation_groups_complete_slots_without_stable_reads() {
    let (mut storage, counter) = storage();
    let mut buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut w = buffer.workspace();
    let mut slots = SlotArena::<u64>::new(&mut storage).unwrap();
    let values: Vec<_> = (0..2721).map(|index| index * 17).collect();
    counter.reset();
    let ids = slots
        .allocate_from_slice(&mut storage, &values, &mut w)
        .unwrap();
    let counts = counter.counts();
    assert!(counts.reads.is_empty());
    assert_eq!(counts.grows, 1);
    assert_eq!(counts.writes.len(), 17);
    assert_eq!(counts.write_bytes(), values.len() * 24);
    assert!(
        counts
            .writes
            .iter()
            .all(|(at, len)| *len <= 4080 && at / 4096 == (at + *len as u64 - 1) / 4096)
    );
    assert_eq!(slots.block_count(), 2);
    assert_eq!(slots.high_water(), values.len() as u64);
    for (index, (id, value)) in ids.into_iter().zip(values).enumerate() {
        assert_eq!((id.index(), id.generation()), (index as u64, 1));
        assert_eq!(slots.get(&storage, id, &mut w).unwrap(), Some(value));
    }
}

#[test]
fn slice_allocation_preserves_free_order_generations_and_input_values() {
    let (mut storage, counter) = storage();
    let mut buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut w = buffer.workspace();
    let mut slots = SlotArena::<u64>::new(&mut storage).unwrap();
    let values: Vec<_> = (0..400).collect();
    let old = slots
        .allocate_from_slice(&mut storage, &values, &mut w)
        .unwrap();
    for index in [17, 200, 169, 168, 399, 0] {
        assert_eq!(
            slots.remove(&mut storage, old[index], &mut w).unwrap(),
            Some(index as u64)
        );
    }
    counter.reset();
    let values: Vec<_> = (90..100).collect();
    let new = slots
        .allocate_from_slice(&mut storage, &values, &mut w)
        .unwrap();
    let counts = counter.counts();
    counts.assert_span_reads(16, 6);
    assert_eq!(counts.writes.len(), 5);
    assert_eq!(counts.write_bytes(), values.len() * 24);
    assert_eq!(counts.grows, 0);
    assert_eq!(
        new.iter().map(|id| id.index()).collect::<Vec<_>>(),
        [0, 399, 168, 169, 200, 17, 400, 401, 402, 403]
    );
    for (at, id) in new.iter().enumerate() {
        assert_eq!(id.generation(), if at < 6 { 2 } else { 1 });
        assert_eq!(slots.get(&storage, *id, &mut w).unwrap(), Some(values[at]));
    }
    for index in [1, 167, 170, 398] {
        assert_eq!(
            slots.get(&storage, old[index], &mut w).unwrap(),
            Some(index as u64)
        );
    }
    assert_eq!(slots.high_water(), 404);
    assert_eq!(slots.len(), 404);
    assert!(
        slots
            .allocate_from_slice(&mut storage, &[], &mut w)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn slot_batches_check_every_generation_and_preserve_sorted_visits() {
    let (mut storage, counter) = storage();
    let mut buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut slots = SlotArena::<u64>::new(&mut storage).unwrap();
    let ids: Vec<_> = (0..400)
        .map(|i| {
            slots
                .allocate(&mut storage, &(i * 3), &mut workspace)
                .unwrap()
        })
        .collect();
    assert_eq!(
        slots
            .remove(&mut storage, ids[168], &mut workspace)
            .unwrap(),
        Some(504)
    );
    let reused = slots.allocate(&mut storage, &7777, &mut workspace).unwrap();
    let outside = SlotId::new(slots.identity(), 400, 1).unwrap();
    let requested = [
        ids[167], ids[168], reused, reused, ids[169], ids[170], ids[171], ids[399], outside,
    ];
    let expected = [
        Some(501),
        None,
        Some(7777),
        Some(7777),
        Some(507),
        Some(510),
        Some(513),
        Some(1197),
        None,
    ];
    counter.reset();
    workspace.bytes_mut().fill(0xa5);
    let mut seen = Vec::new();
    assert_eq!(
        slots
            .get_many(
                &storage,
                &requested,
                |id, value| {
                    seen.push((id, value));
                    true
                },
                &mut workspace
            )
            .unwrap(),
        requested.len()
    );
    assert_eq!(
        seen,
        requested.into_iter().zip(expected).collect::<Vec<_>>()
    );
    assert_eq!(
        counter
            .counts()
            .reads
            .iter()
            .map(|(at, len)| (at % 4096, *len))
            .collect::<Vec<_>>(),
        [(4008, 72), (0, 48), (1416, 24)]
    );
    assert!(counter.counts().writes.is_empty());
    counter.reset();
    assert_eq!(
        slots
            .get_many(&storage, &requested, |_, _| false, &mut workspace)
            .unwrap(),
        1
    );
    counter.counts().assert_span_reads(72, 1);
}

#[test]
fn slot_batches_reject_foreign_and_unsorted_inputs_before_reads_or_visits() {
    let (mut storage, counter) = storage();
    let mut buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut slots = SlotArena::<u64>::new(&mut storage).unwrap();
    let first = slots.allocate(&mut storage, &7, &mut workspace).unwrap();
    let second = slots.allocate(&mut storage, &8, &mut workspace).unwrap();
    let mut other = SlotArena::<u64>::new(&mut storage).unwrap();
    let foreign = other.allocate(&mut storage, &9, &mut workspace).unwrap();
    counter.reset();
    for requested in [&[first, foreign][..], &[second, first][..]] {
        assert!(matches!(
            slots.get_many(
                &storage,
                requested,
                |_, _| panic!("invalid batch visited"),
                &mut workspace
            ),
            Err(Error::InvalidInput(_))
        ));
    }
    assert_eq!(
        slots
            .get_many(
                &storage,
                &[],
                |_, _| panic!("empty batch visited"),
                &mut workspace
            )
            .unwrap(),
        0
    );
    let outside = SlotId::new(slots.identity(), u64::MAX, 1).unwrap();
    assert_eq!(
        slots
            .get_many(
                &storage,
                &[outside; 3],
                |_, value| {
                    assert_eq!(value, None);
                    true
                },
                &mut workspace
            )
            .unwrap(),
        3
    );
    assert!(counter.counts().reads.is_empty());
    let (other_storage, _) = indexed_support::storage();
    assert!(
        slots
            .get_many(&other_storage, &[], |_, _| true, &mut workspace)
            .is_err()
    );
    assert!(
        slots
            .get_many(&other_storage, &[outside], |_, _| true, &mut workspace)
            .is_err()
    );
}

#[test]
fn random_slot_batches_match_scalar_live_and_stale_results() {
    let (mut storage, _) = storage();
    let mut buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut slots = SlotArena::<u64>::new(&mut storage).unwrap();
    let mut known: Vec<_> = (0..3000)
        .map(|i| {
            slots
                .allocate(&mut storage, &(i * 17), &mut workspace)
                .unwrap()
        })
        .collect();
    for id in known.clone().into_iter().step_by(3) {
        slots.remove(&mut storage, id, &mut workspace).unwrap();
        known.push(
            slots
                .allocate(&mut storage, &id.index(), &mut workspace)
                .unwrap(),
        );
    }
    known.push(SlotId::new(slots.identity(), u64::MAX, 1).unwrap());
    let mut seed = 0x9d1a_9f12_589c_b472;
    for _ in 0..512 {
        let mut requested: Vec<_> = (0..48)
            .map(|_| known[random(&mut seed) as usize % known.len()])
            .collect();
        requested.sort_by_key(|id| id.index());
        let expected: Vec<_> = requested
            .iter()
            .map(|id| slots.get(&storage, *id, &mut workspace).unwrap())
            .collect();
        workspace.bytes_mut().fill(0xff);
        let mut got = Vec::new();
        slots
            .get_many(
                &storage,
                &requested,
                |_, value| {
                    got.push(value);
                    true
                },
                &mut workspace,
            )
            .unwrap();
        assert_eq!(got, expected);
    }
}

#[test]
fn slot_arena_generation_reuse_and_precise_operation_counts() {
    let (mut storage, counter) = storage();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let mut slots = SlotArena::<u64>::new(&mut storage).unwrap();
    assert_eq!(slots.block_count(), 0);
    let first = slots.allocate(&mut storage, &71, &mut workspace).unwrap();
    assert_eq!(first.index(), 0);
    assert_eq!(first.generation(), 1);
    counter.reset();
    let second = slots.allocate(&mut storage, &72, &mut workspace).unwrap();
    let counts = counter.counts();
    counts.assert_node_reads(0);
    counts.assert_record_writes(24, 1);
    assert_eq!(counts.grows, 0);
    counter.reset();
    assert_eq!(
        slots.get(&storage, first, &mut workspace).unwrap(),
        Some(71)
    );
    counter.counts().assert_span_reads(24, 1);
    assert!(counter.counts().writes.is_empty());
    counter.reset();
    assert!(slots.set(&mut storage, first, &73, &mut workspace).unwrap());
    let counts = counter.counts();
    counts.assert_span_reads(16, 1);
    counts.assert_record_writes(8, 1);
    counter.reset();
    assert_eq!(
        slots.remove(&mut storage, first, &mut workspace).unwrap(),
        Some(73)
    );
    let counts = counter.counts();
    counts.assert_span_reads(24, 1);
    counts.assert_record_writes(16, 1);
    counter.reset();
    assert_eq!(slots.get(&storage, first, &mut workspace).unwrap(), None);
    assert_eq!(
        slots.remove(&mut storage, first, &mut workspace).unwrap(),
        None
    );
    assert!(!slots.set(&mut storage, first, &74, &mut workspace).unwrap());
    let stale_counts = counter.counts();
    assert_eq!(
        stale_counts
            .reads
            .iter()
            .map(|(_, len)| *len)
            .collect::<Vec<_>>(),
        [24, 24, 16]
    );
    assert!(counter.counts().writes.is_empty());
    counter.reset();
    let reused = slots.allocate(&mut storage, &75, &mut workspace).unwrap();
    let counts = counter.counts();
    counts.assert_span_reads(16, 1);
    counts.assert_record_writes(24, 1);
    assert_eq!(counts.grows, 0);
    assert_eq!(reused.index(), first.index());
    assert_eq!(reused.generation(), first.generation() + 1);
    assert_eq!(slots.get(&storage, first, &mut workspace).unwrap(), None);
    assert_eq!(
        slots.get(&storage, reused, &mut workspace).unwrap(),
        Some(75)
    );
    assert_eq!(
        slots.get(&storage, second, &mut workspace).unwrap(),
        Some(72)
    );
    assert_eq!(slots.high_water(), 2);
    assert_eq!(slots.len(), 2);
}

#[test]
fn slot_arena_node_and_block_boundaries_never_straddle() {
    let (mut storage, counter) = storage();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let mut slots = SlotArena::<u64>::new(&mut storage).unwrap();
    assert_eq!(SlotArena::<u64>::SLOT_BYTES, 24);
    assert_eq!(SlotArena::<u64>::SLOTS_PER_NODE, 170);
    let mut ids = Vec::new();
    for value in 0..=170 * 16 {
        ids.push(
            slots
                .allocate(&mut storage, &value, &mut workspace)
                .unwrap(),
        );
    }
    assert_eq!(slots.block_count(), 2);
    counter.reset();
    assert!(
        slots
            .set(&mut storage, ids[169], &79, &mut workspace)
            .unwrap()
    );
    assert!(
        slots
            .set(&mut storage, ids[170], &80, &mut workspace)
            .unwrap()
    );
    let counts = counter.counts();
    counts.assert_span_reads(16, 2);
    counts.assert_record_writes(8, 2);
    assert_eq!(counts.writes[0].0 % 4096, 169 * 24 + 16);
    assert_eq!(counts.writes[1].0 % 4096, 16);
    counter.reset();
    for id in ids {
        assert!(
            slots
                .remove(&mut storage, id, &mut workspace)
                .unwrap()
                .is_some()
        );
    }
    assert!(slots.is_empty());
    assert_eq!(
        slots.block_count(),
        2,
        "free slots retain generations until arena retirement"
    );
    assert_eq!(slots.allocated_bytes(), 2 * 65536);
    for value in 0..=170 * 16 {
        let id = slots
            .allocate(&mut storage, &value, &mut workspace)
            .unwrap();
        assert_eq!(id.generation(), 2);
    }
    assert_eq!(slots.high_water(), 170 * 16 + 1);
    assert_eq!(slots.block_count(), 2);
}

#[test]
fn slot_arena_matches_transient_model_with_stale_handles() {
    let (mut storage, _) = storage();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let mut slots = SlotArena::<u64>::new(&mut storage).unwrap();
    let mut model: Vec<Option<(SlotId, u64)>> = Vec::new();
    let mut stale = Vec::new();
    let mut state = 0xd348_2631_6ace_0f35;
    let mut live = 0;
    for step in 0..20_000 {
        let choice = random(&mut state) % 5;
        if choice <= 1 || model.is_empty() {
            let value = random(&mut state);
            let id = slots
                .allocate(&mut storage, &value, &mut workspace)
                .unwrap();
            if id.index() as usize == model.len() {
                model.push(Some((id, value)));
            } else {
                assert!(model[id.index() as usize].is_none());
                model[id.index() as usize] = Some((id, value));
            }
            live += 1;
        } else {
            let index = random(&mut state) as usize % model.len();
            if let Some((id, value)) = model[index] {
                match choice {
                    2 => {
                        assert_eq!(
                            slots.remove(&mut storage, id, &mut workspace).unwrap(),
                            Some(value)
                        );
                        stale.push(id);
                        model[index] = None;
                        live -= 1;
                    }
                    3 => {
                        let next = random(&mut state);
                        assert!(slots.set(&mut storage, id, &next, &mut workspace).unwrap());
                        model[index] = Some((id, next));
                    }
                    _ => assert_eq!(
                        slots.get(&storage, id, &mut workspace).unwrap(),
                        Some(value)
                    ),
                }
            }
        }
        assert_eq!(slots.len(), live);
        assert_eq!(slots.high_water(), model.len() as u64);
        if step % 29 == 0 && !stale.is_empty() {
            let id = stale[random(&mut state) as usize % stale.len()];
            assert_eq!(slots.get(&storage, id, &mut workspace).unwrap(), None);
        }
    }
    for (id, value) in model.into_iter().flatten() {
        assert_eq!(
            slots.get(&storage, id, &mut workspace).unwrap(),
            Some(value)
        );
    }
    for id in stale {
        assert_eq!(
            slots.remove(&mut storage, id, &mut workspace).unwrap(),
            None
        );
    }
}

#[test]
fn slot_arena_rejects_foreign_owners_and_bounds_before_payload_read() {
    let (mut storage, counter) = storage();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let mut first = SlotArena::<u64>::new(&mut storage).unwrap();
    let mut second = SlotArena::<u64>::new(&mut storage).unwrap();
    let id = first.allocate(&mut storage, &7, &mut workspace).unwrap();
    second.allocate(&mut storage, &8, &mut workspace).unwrap();
    counter.reset();
    assert!(matches!(
        second.get(&storage, id, &mut workspace),
        Err(Error::InvalidInput(_))
    ));
    assert!(matches!(
        second.remove(&mut storage, id, &mut workspace),
        Err(Error::InvalidInput(_))
    ));
    assert!(matches!(
        second.set(&mut storage, id, &9, &mut workspace),
        Err(Error::InvalidInput(_))
    ));
    let outside = SlotId::new(first.identity(), u64::MAX, 1).unwrap();
    assert_eq!(first.get(&storage, outside, &mut workspace).unwrap(), None);
    assert_eq!(
        first.remove(&mut storage, outside, &mut workspace).unwrap(),
        None
    );
    assert!(
        !first
            .set(&mut storage, outside, &9, &mut workspace)
            .unwrap()
    );
    assert!(matches!(
        SlotId::new(first.identity(), 0, 0),
        Err(Error::InvalidInput(_))
    ));
    counter.counts().assert_node_reads(0);
    assert!(counter.counts().writes.is_empty());
}

#[test]
fn slot_ids_are_fixed_roundtrippable_checked_addresses() {
    let (mut storage, _) = storage();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let mut slots = SlotArena::<u64>::new(&mut storage).unwrap();
    let id = slots.allocate(&mut storage, &11, &mut workspace).unwrap();
    assert_eq!(SlotId::WIDTH, 40);
    let mut bytes = [0; 40];
    id.encode(&mut bytes);
    assert_eq!(SlotId::decode(&bytes).unwrap(), id);
    assert_eq!(SlotId::new(slots.identity(), id.index(), 1).unwrap(), id);
    bytes[32..].fill(0);
    assert!(matches!(SlotId::decode(&bytes), Err(Error::Corrupt(_))));
    assert!(SlotId::decode(&bytes[..39]).is_err());
}

#[test]
fn retired_arena_reuse_cannot_revive_old_addresses() {
    let (mut storage, counter) = storage();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let mut first = SlotArena::<u64>::new(&mut storage).unwrap();
    let old = first.allocate(&mut storage, &7, &mut workspace).unwrap();
    first.retire(&mut storage).unwrap();
    let mut next = SlotArena::<u64>::new(&mut storage).unwrap();
    let current = next.allocate(&mut storage, &8, &mut workspace).unwrap();
    assert_ne!(old.collection(), current.collection());
    counter.reset();
    assert!(matches!(
        next.get(&storage, old, &mut workspace),
        Err(Error::InvalidInput(_))
    ));
    counter.counts().assert_node_reads(0);
    assert_eq!(
        next.get(&storage, current, &mut workspace).unwrap(),
        Some(8)
    );
}
