mod indexed_support;
use cdk_rsx_collections_minima::{Error, FixedVec};
use indexed_support::{random, storage};

type Ten = [u8; 10];

#[test]
fn fixed_vec_slice_appends_and_replacements_respect_encoded_node_tails() {
    let (mut storage, counter) = storage();
    let mut buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut values = FixedVec::<Ten>::new(&mut storage).unwrap();
    let encode = |i: u64| {
        let mut bytes = [0xd7; 10];
        bytes[..8].copy_from_slice(&i.to_le_bytes());
        bytes
    };
    for i in 0..407 {
        values
            .push(&mut storage, &encode(i), &mut workspace)
            .unwrap();
    }
    let appended: Vec<_> = (407..427).map(encode).collect();
    counter.reset();
    workspace.bytes_mut().fill(0xa5);
    assert_eq!(
        values
            .extend_from_slice(&mut storage, &appended, &mut workspace)
            .unwrap(),
        407..427
    );
    let counts = counter.counts();
    assert!(counts.reads.is_empty());
    assert_eq!(counts.grows, 0);
    assert_eq!(
        counts
            .writes
            .iter()
            .map(|(at, len)| (at % 4096, *len))
            .collect::<Vec<_>>(),
        [(4070, 20), (0, 180)]
    );
    let replacement: Vec<_> = (1000..1006).map(encode).collect();
    counter.reset();
    values
        .set_slice(&mut storage, 408, &replacement, &mut workspace)
        .unwrap();
    assert_eq!(
        counter
            .counts()
            .writes
            .iter()
            .map(|(at, len)| (at % 4096, *len))
            .collect::<Vec<_>>(),
        [(4080, 10), (0, 50)]
    );
    assert!(counter.counts().reads.is_empty());
    for i in 0..427 {
        let expected = if (408..414).contains(&i) {
            encode(1000 + i - 408)
        } else {
            encode(i)
        };
        assert_eq!(
            values.get(&storage, i, &mut workspace).unwrap(),
            Some(expected)
        );
    }
    counter.reset();
    assert_eq!(
        values.set_slice(&mut storage, 428, &[], &mut workspace),
        Err(Error::Bounds)
    );
    assert_eq!(
        values.set_slice(&mut storage, 426, &replacement, &mut workspace),
        Err(Error::Bounds)
    );
    assert_eq!(
        values.set_slice(&mut storage, u64::MAX, &replacement, &mut workspace),
        Err(Error::Bounds)
    );
    assert!(counter.counts().reads.is_empty() && counter.counts().writes.is_empty());
    assert_eq!(
        values
            .extend_from_slice(&mut storage, &[], &mut workspace)
            .unwrap(),
        427..427
    );
    values
        .set_slice(&mut storage, 427, &[], &mut workspace)
        .unwrap();
    let (mut other, _) = indexed_support::storage();
    assert!(
        values
            .extend_from_slice(&mut other, &[], &mut workspace)
            .is_err()
    );
    assert!(
        values
            .set_slice(&mut other, 427, &[], &mut workspace)
            .is_err()
    );
}

#[test]
fn fixed_vec_mixed_scalar_and_slice_operations_match_transient_model() {
    let (mut storage, _) = storage();
    let mut buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut values = FixedVec::<u64>::new(&mut storage).unwrap();
    let mut model = Vec::new();
    let mut seed = 0x92ef_04b3_18ac_659d;
    for step in 0..6000 {
        match random(&mut seed) % 5 {
            0 | 1 => {
                let n = (random(&mut seed) % 65) as usize;
                let batch: Vec<_> = (0..n).map(|_| random(&mut seed)).collect();
                let start = model.len() as u64;
                assert_eq!(
                    values
                        .extend_from_slice(&mut storage, &batch, &mut workspace)
                        .unwrap(),
                    start..start + n as u64
                );
                model.extend(batch);
            }
            2 => {
                assert_eq!(
                    values.pop(&mut storage, &mut workspace).unwrap(),
                    model.pop()
                );
            }
            3 => {
                let start = (random(&mut seed) as usize) % (model.len() + 1);
                let n = ((random(&mut seed) % 65) as usize).min(model.len() - start);
                let batch: Vec<_> = (0..n).map(|_| random(&mut seed)).collect();
                values
                    .set_slice(&mut storage, start as u64, &batch, &mut workspace)
                    .unwrap();
                model[start..start + n].copy_from_slice(&batch);
            }
            _ => {
                let i = (random(&mut seed) as usize) % (model.len() + 3);
                assert_eq!(
                    values.get(&storage, i as u64, &mut workspace).unwrap(),
                    model.get(i).copied()
                );
            }
        }
        assert_eq!(values.len(), model.len() as u64);
        if step % 137 == 0 {
            let mut got = Vec::new();
            values
                .scan(
                    &storage,
                    0..values.len(),
                    |_, value| {
                        got.push(value);
                        true
                    },
                    &mut workspace,
                )
                .unwrap();
            assert_eq!(got, model);
        }
    }
    while let Some(expected) = model.pop() {
        assert_eq!(
            values.pop(&mut storage, &mut workspace).unwrap(),
            Some(expected)
        );
    }
    assert_eq!(values.block_count(), 0);
}

#[test]
fn fixed_vec_boundaries_nondivisor_width_and_whole_block_release() {
    let (mut storage, counter) = storage();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let mut values = FixedVec::<Ten>::new(&mut storage).unwrap();
    assert_eq!(values.block_count(), 0);
    assert_eq!(FixedVec::<Ten>::VALUES_PER_NODE, 409);
    let per_block = 409 * 16;
    for index in 0..=per_block {
        let value = [(index % 251) as u8; 10];
        assert_eq!(
            values.push(&mut storage, &value, &mut workspace).unwrap(),
            index
        );
    }
    assert_eq!(values.block_count(), 2);
    assert_eq!(values.allocated_bytes(), 2 * 65536);
    counter.reset();
    for index in [0, 408, 409, per_block - 1, per_block] {
        assert_eq!(
            values.get(&storage, index, &mut workspace).unwrap(),
            Some([(index % 251) as u8; 10])
        );
    }
    counter.counts().assert_span_reads(10, 5);
    counter.reset();
    values
        .set(&mut storage, 408, &[77; 10], &mut workspace)
        .unwrap();
    values
        .set(&mut storage, 409, &[78; 10], &mut workspace)
        .unwrap();
    let counts = counter.counts();
    counts.assert_node_reads(0);
    counts.assert_record_writes(10, 2);
    assert_eq!(counts.writes[0].0 % 4096, 4080);
    assert_eq!(counts.writes[1].0 % 4096, 0);
    assert_eq!(
        values.pop(&mut storage, &mut workspace).unwrap(),
        Some([(per_block % 251) as u8; 10])
    );
    assert_eq!(values.block_count(), 1);
    while !values.is_empty() {
        values.pop(&mut storage, &mut workspace).unwrap();
    }
    assert_eq!(values.block_count(), 0);
    assert_eq!(values.allocated_bytes(), 0);
    assert_eq!(values.pop(&mut storage, &mut workspace).unwrap(), None);
}

#[test]
fn fixed_vec_matches_transient_model_under_mixed_operations() {
    let (mut storage, _) = storage();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let mut values = FixedVec::<u64>::new(&mut storage).unwrap();
    let mut model = Vec::new();
    let mut state = 0xa57e_9d31_b846_0123;
    for step in 0..20_000 {
        let choice = random(&mut state) % 7;
        match choice {
            0..=2 => {
                let value = random(&mut state);
                assert_eq!(
                    values.push(&mut storage, &value, &mut workspace).unwrap(),
                    model.len() as u64
                );
                model.push(value);
            }
            3 => assert_eq!(
                values.pop(&mut storage, &mut workspace).unwrap(),
                model.pop()
            ),
            4 if !model.is_empty() => {
                let index = random(&mut state) as usize % model.len();
                let value = random(&mut state);
                values
                    .set(&mut storage, index as u64, &value, &mut workspace)
                    .unwrap();
                model[index] = value;
            }
            _ => {
                let index = random(&mut state) as usize % (model.len() + 3);
                assert_eq!(
                    values.get(&storage, index as u64, &mut workspace).unwrap(),
                    model.get(index).copied()
                );
            }
        }
        assert_eq!(values.len(), model.len() as u64);
        if step % 173 == 0 {
            let mut scanned = Vec::new();
            assert_eq!(
                values
                    .scan(
                        &storage,
                        0..values.len(),
                        |_, value| {
                            scanned.push(value);
                            true
                        },
                        &mut workspace
                    )
                    .unwrap(),
                values.len()
            );
            assert_eq!(scanned, model);
        }
    }
}

#[test]
fn fixed_vec_grouped_reads_fetch_each_node_once_and_share_workspace() {
    let (mut storage, counter) = storage();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let mut first = FixedVec::<u64>::new(&mut storage).unwrap();
    let mut second = FixedVec::<u64>::new(&mut storage).unwrap();
    for value in 0..1600 {
        first.push(&mut storage, &value, &mut workspace).unwrap();
    }
    second
        .push(&mut storage, &u64::MAX, &mut workspace)
        .unwrap();
    counter.reset();
    let mut found = Vec::new();
    let indices = [0, 1, 511, 512, 513, 1023, 1024, 1024];
    assert_eq!(
        first
            .get_many(
                &storage,
                &indices,
                |index, value| {
                    assert_eq!(index, value);
                    found.push(value);
                    true
                },
                &mut workspace
            )
            .unwrap(),
        indices.len()
    );
    assert_eq!(found, indices);
    let reads = counter.counts().reads;
    assert_eq!(
        reads
            .iter()
            .map(|(at, len)| (at % 4096, *len))
            .collect::<Vec<_>>(),
        [(0, 4096), (0, 4096), (0, 8)]
    );
    assert_eq!(
        reads
            .iter()
            .map(|(at, _)| at / 4096)
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        3
    );
    assert_eq!(
        second.get(&storage, 0, &mut workspace).unwrap(),
        Some(u64::MAX)
    );
    assert_eq!(first.get(&storage, 0, &mut workspace).unwrap(), Some(0));
    counter.reset();
    let mut found = Vec::new();
    assert_eq!(
        first
            .scan(
                &storage,
                509..1026,
                |index, value| {
                    assert_eq!(index, value);
                    found.push(value);
                    true
                },
                &mut workspace
            )
            .unwrap(),
        517
    );
    assert_eq!(found, (509..1026).collect::<Vec<_>>());
    let reads = counter.counts().reads;
    assert_eq!(
        reads
            .iter()
            .map(|(at, len)| (at % 4096, *len))
            .collect::<Vec<_>>(),
        [(4072, 24), (0, 4096), (0, 16)]
    );
    counter.reset();
    assert_eq!(
        first
            .scan(&storage, 509..1026, |_, _| false, &mut workspace)
            .unwrap(),
        1
    );
    counter.counts().assert_span_reads(24, 1);
    counter.reset();
    assert_eq!(
        first
            .get_many(&storage, &indices, |_, _| false, &mut workspace)
            .unwrap(),
        1
    );
    counter.counts().assert_node_reads(1);
}

#[test]
fn fixed_vec_invalid_bounds_and_empty_reads_touch_no_payload() {
    let (mut storage, counter) = storage();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let mut values = FixedVec::<u64>::new(&mut storage).unwrap();
    values.push(&mut storage, &3, &mut workspace).unwrap();
    counter.reset();
    assert_eq!(values.get(&storage, 1, &mut workspace).unwrap(), None);
    assert_eq!(
        values.set(&mut storage, 1, &4, &mut workspace),
        Err(Error::Bounds)
    );
    assert_eq!(
        values.scan(&storage, 1..0, |_, _| true, &mut workspace),
        Err(Error::Bounds)
    );
    assert_eq!(
        values.scan(&storage, 0..2, |_, _| true, &mut workspace),
        Err(Error::Bounds)
    );
    assert_eq!(
        values
            .scan(&storage, 1..1, |_, _| true, &mut workspace)
            .unwrap(),
        0
    );
    assert!(matches!(
        values.get_many(&storage, &[1, 0], |_, _| true, &mut workspace),
        Err(Error::InvalidInput(_))
    ));
    assert_eq!(
        values.get_many(&storage, &[0, 1], |_, _| true, &mut workspace),
        Err(Error::Bounds)
    );
    assert_eq!(
        values
            .get_many(&storage, &[], |_, _| true, &mut workspace)
            .unwrap(),
        0
    );
    counter.counts().assert_node_reads(0);
    assert!(counter.counts().writes.is_empty());
}

#[test]
fn fixed_vec_ordinary_write_counts_exclude_block_allocation() {
    let (mut storage, counter) = storage();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let mut values = FixedVec::<u64>::new(&mut storage).unwrap();
    values.push(&mut storage, &1, &mut workspace).unwrap();
    counter.reset();
    values.push(&mut storage, &2, &mut workspace).unwrap();
    let counts = counter.counts();
    counts.assert_node_reads(0);
    counts.assert_record_writes(8, 1);
    assert_eq!(counts.grows, 0);
    assert_eq!(counts.write_bytes(), 8);
    counter.reset();
    assert_eq!(values.pop(&mut storage, &mut workspace).unwrap(), Some(2));
    counter.counts().assert_span_reads(8, 1);
    assert!(counter.counts().writes.is_empty());
}

#[test]
fn fixed_vec_collection_payload_blocks_are_exclusive() {
    let (mut storage, counter) = storage();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let mut first = FixedVec::<u64>::new(&mut storage).unwrap();
    let mut second = FixedVec::<u64>::new(&mut storage).unwrap();
    first.push(&mut storage, &1, &mut workspace).unwrap();
    second.push(&mut storage, &2, &mut workspace).unwrap();
    counter.reset();
    assert_eq!(first.get(&storage, 0, &mut workspace).unwrap(), Some(1));
    assert_eq!(second.get(&storage, 0, &mut workspace).unwrap(), Some(2));
    let counts = counter.counts();
    counts.assert_span_reads(8, 2);
    assert_ne!(counts.reads[0].0 / 65536, counts.reads[1].0 / 65536);
}

#[test]
fn fixed_vec_grouped_reads_use_minimal_spans_with_poisoned_workspace() {
    let (mut storage, counter) = storage();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let mut values = FixedVec::<u64>::new(&mut storage).unwrap();
    for index in 0..32 * 512 {
        values
            .push(&mut storage, &(index ^ 0x9e37_79b9_u64), &mut workspace)
            .unwrap();
    }
    let indices = [7, 7, 7, 37, 41, 510, 513, 513, 514, 1059, 1059];
    workspace.bytes_mut().fill(0xa5);
    counter.reset();
    let mut seen = Vec::new();
    assert_eq!(
        values
            .get_many(
                &storage,
                &indices,
                |index, value| {
                    seen.push(index);
                    assert_eq!(value, index ^ 0x9e37_79b9_u64);
                    true
                },
                &mut workspace
            )
            .unwrap(),
        indices.len()
    );
    assert_eq!(seen, indices);
    let reads = counter.counts().reads;
    assert_eq!(
        reads
            .iter()
            .map(|(at, len)| (at % 4096, *len))
            .collect::<Vec<_>>(),
        [(56, 4032), (8, 16), (280, 8)]
    );
    assert_eq!(
        reads
            .iter()
            .map(|(at, _)| at / 4096)
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        3
    );
    let distant: Vec<u64> = (0..32).map(|node| node * 512 + 17).collect();
    workspace.bytes_mut().fill(0x5a);
    counter.reset();
    assert_eq!(
        values
            .get_many(
                &storage,
                &distant,
                |index, value| {
                    assert_eq!(value, index ^ 0x9e37_79b9_u64);
                    true
                },
                &mut workspace
            )
            .unwrap(),
        32
    );
    counter.counts().assert_span_reads(8, 32);
    assert_eq!(counter.counts().read_bytes(), 256);
    workspace.bytes_mut().fill(0xff);
    counter.reset();
    assert_eq!(
        values
            .get_many(
                &storage,
                &[37, 37, 37],
                |index, value| {
                    assert_eq!(value, index ^ 0x9e37_79b9_u64);
                    true
                },
                &mut workspace
            )
            .unwrap(),
        3
    );
    counter.counts().assert_span_reads(8, 1);
}

#[test]
fn fixed_vec_minimal_spans_preserve_ten_byte_node_tails_and_scan_offsets() {
    let (mut storage, counter) = storage();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let mut values = FixedVec::<Ten>::new(&mut storage).unwrap();
    for index in 0..1230_u64 {
        let mut value = [0; 10];
        value[..8].copy_from_slice(&index.to_le_bytes());
        value[8..].fill(0xd7);
        values.push(&mut storage, &value, &mut workspace).unwrap();
    }
    let check = |index: u64, value: Ten| {
        assert_eq!(u64::from_le_bytes(value[..8].try_into().unwrap()), index);
        assert_eq!(value[8..], [0xd7; 2]);
    };
    workspace.bytes_mut().fill(0xa5);
    counter.reset();
    let indices = [407, 408, 408, 409, 411, 817, 818, 820];
    assert_eq!(
        values
            .get_many(
                &storage,
                &indices,
                |index, value| {
                    check(index, value);
                    true
                },
                &mut workspace
            )
            .unwrap(),
        indices.len()
    );
    let reads = counter.counts().reads;
    assert_eq!(
        reads
            .iter()
            .map(|(at, len)| (at % 4096, *len))
            .collect::<Vec<_>>(),
        [(4070, 20), (0, 4090), (0, 30)]
    );
    workspace.bytes_mut().fill(0x5a);
    counter.reset();
    let mut seen = Vec::new();
    assert_eq!(
        values
            .scan(
                &storage,
                407..821,
                |index, value| {
                    check(index, value);
                    seen.push(index);
                    true
                },
                &mut workspace
            )
            .unwrap(),
        414
    );
    assert_eq!(seen, (407..821).collect::<Vec<_>>());
    let reads = counter.counts().reads;
    assert_eq!(
        reads
            .iter()
            .map(|(at, len)| (at % 4096, *len))
            .collect::<Vec<_>>(),
        [(4070, 20), (0, 4096), (0, 30)]
    );
    workspace.bytes_mut().fill(0xff);
    counter.reset();
    assert_eq!(
        values
            .scan(
                &storage,
                411..413,
                |index, value| {
                    check(index, value);
                    true
                },
                &mut workspace
            )
            .unwrap(),
        2
    );
    counter.counts().assert_span_reads(20, 1);
    assert_eq!(counter.counts().reads[0].0 % 4096, 20);
}
