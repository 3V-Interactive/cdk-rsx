use super::*;
use crate::wire::{Origin, Segment};
use std::{cell::RefCell, ops::Range};

fn origin() -> Origin {
    Origin {
        caller: Principal::from_slice(&[1; 29]),
        issuer: Principal::from_slice(&[2]),
        operation: vec![0, 255, 17],
    }
}
fn payloads() -> Vec<Payload> {
    vec![
        Payload::Request {
            origin: origin(),
            id: u64::MAX,
            route: "é.route".into(),
            body: vec![0, 255, 1],
            expires_at: Some(u64::MAX),
        },
        Payload::Request {
            origin: origin(),
            id: 8,
            route: String::new(),
            body: vec![],
            expires_at: None,
        },
        Payload::Response {
            id: 9,
            route: "reply".into(),
            outcome: Outcome::Reply(vec![3; 4097]),
        },
        Payload::Response {
            id: 10,
            route: "expired".into(),
            outcome: Outcome::Expired,
        },
        Payload::Notify {
            origin: origin(),
            route: "notify".into(),
            body: vec![4; 65537],
        },
        Payload::Event {
            id: 11,
            body: vec![5; 513],
        },
    ]
}
fn batch(payloads: Vec<Payload>) -> Batch {
    Batch {
        version: u32::MAX,
        segments: vec![Segment {
            priority: Priority::Interactive,
            frames: payloads
                .into_iter()
                .enumerate()
                .map(|(index, payload)| Frame {
                    sequence: u64::MAX - index as u64,
                    required_reader: u32::MAX - index as u32,
                    payload,
                })
                .collect(),
        }],
    }
}
struct Spy<'a> {
    bytes: &'a [u8],
    reads: RefCell<Vec<Range<usize>>>,
    destinations: RefCell<Vec<usize>>,
}
impl Source for Spy<'_> {
    fn len(&self) -> usize {
        self.bytes.len()
    }
    fn copy_range(&self, offset: usize, out: &mut [u8]) -> std::result::Result<(), Error> {
        let end = offset.checked_add(out.len()).ok_or(Error::Bounds)?;
        out.copy_from_slice(self.bytes.get(offset..end).ok_or(Error::Bounds)?);
        self.reads.borrow_mut().push(offset..end);
        self.destinations.borrow_mut().push(out.as_ptr() as usize);
        Ok(())
    }
}
fn spy(bytes: &[u8]) -> Spy<'_> {
    Spy {
        bytes,
        reads: RefCell::new(vec![]),
        destinations: RefCell::new(vec![]),
    }
}
fn packet(rows: &[u8], count: u32, data: &[u8]) -> Vec<u8> {
    let mut segments = [0; 9];
    segments[0] = 1;
    segments[5..].copy_from_slice(&count.to_le_bytes());
    BatchPacketArgs {
        version: 1,
        segment_count: 1,
        frame_count: count,
        segments: &segments,
        frames: rows,
        data,
    }
    .encode()
    .unwrap()
}

#[test]
fn all_variant_rows_preserve_values_exact_bounds_and_padded_business_origins() {
    let original = batch(payloads());
    let shared = SharedBatch::from(original.clone());
    let raw = encode_batch(&shared);
    let widths = [114, 114, 37, 29, 97, 29];
    let data_len: usize = shared.segments[0].frames.iter().map(payload_len).sum();
    assert_eq!(raw.len(), 17 + 9 + widths.iter().sum::<usize>() + data_len);
    assert_eq!(u32_at(&raw, 9), 9);
    assert_eq!(u32_at(&raw, 13), 9 + widths.iter().sum::<usize>() as u32);
    let mut cursor = 26;
    for (index, width) in widths.into_iter().enumerate() {
        let row = &raw[cursor..cursor + width];
        assert_eq!(row[12], [0, 0, 1, 2, 3, 4][index]);
        assert_eq!(
            validate_row_fields(row, row[12], data_len).unwrap(),
            original.segments[0].frames[index].wire_bound()
        );
        if row[12] == 0 || row[12] == 3 {
            assert_eq!(row[13], 29);
            assert_eq!(&row[14..43], &[1; 29]);
            assert_eq!(
                &row[43..73],
                &[
                    1, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                    0, 0, 0, 0
                ]
            );
        }
        cursor += width;
    }
    let source = spy(&raw);
    let decoded = BatchPacket::with_source(&source, MAX, |packet| {
        BatchRef::from_packet(packet)
            .unwrap()
            .with_materialized(|value| {
                let mut retained = RetainedPacket::new();
                let mut remaining = data_len;
                let segment = value.segments.into_iter().next().unwrap();
                assert_eq!(segment.frames.len(), 6);
                assert_eq!(segment.frames.last_sequence(), Some(u64::MAX - 5));
                let decoded = segment
                    .frames
                    .into_iter()
                    .map(|frame| {
                        let bound = frame.wire_bound();
                        let result = retained.frame(frame, bound, remaining).to_owned();
                        remaining -= bound as usize - 512;
                        result
                    })
                    .collect::<Vec<_>>();
                assert_eq!(remaining, 0);
                Ok(decoded)
            })
            .unwrap()
    })
    .unwrap();
    assert_eq!(decoded, original.segments[0].frames);
    let empty = SharedBatch {
        version: 1,
        segments: vec![],
    };
    assert_eq!(
        encode_batch(&empty),
        BatchPacketArgs {
            version: 1,
            segment_count: 0,
            frame_count: 0,
            segments: &[],
            frames: &[],
            data: &[]
        }
        .encode()
        .unwrap()
    );
}

#[test]
fn event_row_has_only_common_fields_address_and_body_span() {
    let frame = SharedFrame::from(Frame {
        sequence: u64::MAX,
        required_reader: u32::MAX,
        payload: Payload::Event {
            id: 7,
            body: vec![9, 8, 7],
        },
    });
    let mut row = [0; 29];
    let mut data = [0; 3];
    let mut next = 0;
    encode_row(&frame, &mut row, &mut data, &mut next);
    assert_eq!(
        &row[..13],
        &[
            255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 4
        ]
    );
    assert_eq!(
        &row[13..],
        &[7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0]
    );
    assert_eq!(data, [9, 8, 7]);
    assert_eq!(next, 3);
    assert_eq!(frame.wire_bytes, 515);
}

#[test]
fn every_row_rejects_truncation_unknown_tags_bad_spans_and_count_geometry_before_admission() {
    for payload in payloads() {
        let shared = SharedBatch::from(batch(vec![payload]));
        let frame = &shared.segments[0].frames[0];
        let mut row = vec![0; row_len(frame)];
        let mut data = vec![0; payload_len(frame)];
        let mut next = 0;
        encode_row(frame, &mut row, &mut data, &mut next);
        let spans: &[usize] = match row[12] {
            0 => &[90, 98, 106],
            1 => &[21, 29],
            2 | 4 => &[21],
            3 => &[73, 81, 89],
            _ => unreachable!(),
        };
        let mut cases = vec![
            (row[..row.len() - 1].to_vec(), 1),
            (row.clone(), 0),
            (row.clone(), 2),
        ];
        let mut unknown = row.clone();
        unknown[12] = 255;
        cases.push((unknown, 1));
        for &span in spans {
            for (offset, length) in [
                (data.len() + 1, 0),
                (data.len(), 1),
                (u32::MAX as usize, u32::MAX as usize),
            ] {
                let mut invalid = row.clone();
                put_span(&mut invalid, span, offset, length);
                cases.push((invalid, 1));
            }
        }
        if row[12] == 0 || row[12] == 3 {
            for at in [13, 43] {
                let mut invalid = row.clone();
                invalid[at] = 30;
                cases.push((invalid, 1));
            }
        }
        if row[12] == 0 {
            let mut invalid = row.clone();
            invalid[81] = 2;
            cases.push((invalid, 1));
        }
        for (invalid, count) in cases {
            let raw = packet(&invalid, count, &data);
            let source = spy(&raw);
            let result = BatchPacket::with_source(&source, MAX, |packet| {
                BatchRef::from_packet(packet)
                    .unwrap()
                    .with_materialized::<()>(|_| panic!("invalid row admitted"))
            })
            .unwrap();
            assert!(result.is_err());
            assert!(
                source
                    .reads
                    .borrow()
                    .iter()
                    .all(|range| range.end <= 26 + invalid.len())
            );
        }
    }
    for short in 0..13 {
        let raw = packet(&vec![0; short], 1, &[]);
        let result = BatchPacket::with_slice(&raw, MAX, |packet| {
            BatchRef::from_packet(packet)
                .unwrap()
                .with_materialized::<()>(|_| panic!("short row admitted"))
        })
        .unwrap();
        assert!(result.is_err());
    }
}

#[test]
fn admitted_notify_fields_share_final_chunk_without_fetching_unaccepted_suffix() {
    let notify = || Payload::Notify {
        origin: origin(),
        route: "é.route".into(),
        body: vec![0, 255, 17],
    };
    let shared = SharedBatch::from(batch(vec![notify(), notify()]));
    let raw = encode_batch(&shared);
    let source = spy(&raw);
    let accepted = payload_len(&shared.segments[0].frames[0]);
    let start = 17 + 9 + 2 * 97;
    let saved = BatchPacket::with_source(&source, MAX, |packet| {
        BatchRef::from_packet(packet)
            .unwrap()
            .with_materialized(|value| {
                let frame = value
                    .segments
                    .into_iter()
                    .next()
                    .unwrap()
                    .frames
                    .into_iter()
                    .next()
                    .unwrap();
                let mut retained = RetainedPacket::new();
                Ok(retained.frame(frame, frame.wire_bound(), accepted * 2))
            })
            .unwrap()
    })
    .unwrap();
    let SharedPayload::Notify {
        origin,
        route,
        body,
    } = &saved.payload
    else {
        panic!("notify")
    };
    assert_eq!(origin.operation.as_slice(), [0, 255, 17]);
    assert_eq!(route.as_str(), "é.route");
    assert!(PayloadBytes::shares_owner(&origin.operation, body));
    let reads: Vec<_> = source
        .reads
        .borrow()
        .iter()
        .filter(|range| range.start >= start)
        .cloned()
        .collect();
    assert_eq!(
        reads,
        [
            start..start + 3,
            start + 3..start + 11,
            start + 11..start + accepted
        ]
    );
    assert_eq!(
        body.as_ptr() as usize,
        *source.destinations.borrow().last().unwrap()
    );
}

#[test]
fn control_retention_reads_only_route_and_body_and_constructs_no_origin() {
    for payload in [
        Payload::Response {
            id: 7,
            route: "r".into(),
            outcome: Outcome::Reply(vec![9; 4097]),
        },
        Payload::Response {
            id: 8,
            route: String::new(),
            outcome: Outcome::Expired,
        },
        Payload::Event {
            id: 9,
            body: vec![8; 4097],
        },
    ] {
        let original = batch(vec![payload]);
        let shared = SharedBatch::from(original.clone());
        let raw = encode_batch(&shared);
        let source = spy(&raw);
        let start = 26 + row_len(&shared.segments[0].frames[0]);
        let length = payload_len(&shared.segments[0].frames[0]);
        let saved = BatchPacket::with_source(&source, MAX, |packet| {
            BatchRef::from_packet(packet)
                .unwrap()
                .with_materialized(|value| {
                    assert!(source.reads.borrow().iter().all(|range| range.end <= start));
                    let frame = value
                        .segments
                        .into_iter()
                        .next()
                        .unwrap()
                        .frames
                        .into_iter()
                        .next()
                        .unwrap();
                    let mut retained = RetainedPacket::new();
                    Ok(retained.frame(frame, frame.wire_bound(), length))
                })
                .unwrap()
        })
        .unwrap();
        assert_eq!(saved.to_owned(), original.segments[0].frames[0]);
        assert_eq!(saved.wire_bytes, 512 + length as u64);
        let copied = source
            .reads
            .borrow()
            .iter()
            .filter(|range| range.start >= start)
            .map(|range| range.len())
            .sum::<usize>();
        assert_eq!(copied, length);
        match saved.payload {
            SharedPayload::Response { .. } | SharedPayload::Event { .. } => (),
            _ => panic!("control unexpectedly has a business origin"),
        }
    }
}

#[test]
fn variable_rows_keep_segment_counts_last_sequences_empty_segments_and_scratch_ownership() {
    for count in [16usize, 17, 64, 1024] {
        let mut original = batch(
            (0..count)
                .map(|index| Payload::Event {
                    id: index as u64,
                    body: vec![],
                })
                .collect(),
        );
        original.segments.insert(
            0,
            Segment {
                priority: Priority::Control,
                frames: vec![],
            },
        );
        original.segments.push(Segment {
            priority: Priority::Maintenance,
            frames: vec![],
        });
        let raw = encode_batch(&SharedBatch::from(original));
        let source = spy(&raw);
        BatchPacket::with_source(&source, MAX, |packet| BatchRef::from_packet(packet).unwrap().with_materialized(|value| {
            assert_eq!(value.segments[0].frames.len(), 0); assert_eq!(value.segments[0].frames.last_sequence(), None);
            assert_eq!(value.segments[1].frames.len(), count); assert_eq!(value.segments[1].frames.last_sequence(), Some(u64::MAX - count as u64 + 1)); assert_eq!(value.segments[1].frames.wire_bound(), 512 * count as u64);
            assert_eq!(value.segments[2].frames.last_sequence(), None);
            for (index, frame) in value.segments.into_iter().nth(1).unwrap().frames.into_iter().enumerate() { assert_eq!(frame.sequence, u64::MAX - index as u64); assert!(matches!(frame.payload, PayloadRef::Event { id, body } if id == index as u64 && body.len() == 0)); }
            Ok(())
        }).unwrap()).unwrap();
        assert_eq!(source.reads.borrow().len(), 3);
        assert_eq!(source.reads.borrow().last().unwrap().len(), count * 29);
    }
}

#[test]
fn retained_chunks_are_bounded_and_large_frames_never_share_with_following_empty_frames() {
    let sizes = [CHUNK_BYTES - 1, 1, 1, CHUNK_BYTES + 1, 0, 1];
    let frames: Vec<_> = sizes
        .iter()
        .enumerate()
        .map(|(index, size)| Frame {
            sequence: index as u64 + 1,
            required_reader: 1,
            payload: Payload::Event {
                id: index as u64,
                body: vec![index as u8; *size],
            },
        })
        .collect();
    let mut remaining: usize = sizes.iter().sum();
    let mut retained = RetainedPacket::new();
    let mut bodies = Vec::new();
    for (index, frame) in frames.iter().enumerate() {
        let frame = FrameRef::from(frame);
        let saved = retained.frame(frame, frame.wire_bound(), remaining);
        remaining -= sizes[index];
        let capacity = retained.chunk.as_ref().unwrap().capacity();
        assert!(capacity <= CHUNK_BYTES || capacity == sizes[index]);
        let SharedPayload::Event { body, .. } = saved.payload else {
            panic!("event")
        };
        assert_eq!(body.as_slice(), vec![index as u8; sizes[index]]);
        bodies.push(body);
    }
    assert!(PayloadBytes::shares_owner(&bodies[0], &bodies[1]));
    assert!(!PayloadBytes::shares_owner(&bodies[1], &bodies[2]));
    assert!(!PayloadBytes::shares_owner(&bodies[2], &bodies[3]));
    assert!(!PayloadBytes::shares_owner(&bodies[3], &bodies[4]));
    assert!(PayloadBytes::shares_owner(&bodies[4], &bodies[5]));
}

#[test]
fn ack_and_turn_contracts_keep_compact_sizes_and_reject_malformed_bytes() {
    assert_eq!(AckPacket::FIXED_LEN, 1);
    assert_eq!(TurnPacket::FIXED_LEN, 0);
    assert_eq!(TurnReply::FIXED_LEN, 1);
    let ack = Acknowledgement::Accepted(vec![Prefix {
        priority: Priority::Interactive,
        accepted: u64::MAX,
    }]);
    let bytes = encode_ack(&ack);
    assert_eq!(decode_ack(&bytes), Some(ack));
    let mut trailing = bytes;
    trailing.push(0);
    assert_eq!(decode_ack(&trailing), None);
    assert_eq!(decode_ack(&[255]), None);
    assert_eq!(decode_ack(&[1, 0]), None);
    assert!(encode_turn().is_empty());
    assert!(decode_turn(&encode_turn()));
    assert!(!decode_turn(&[0]));
    assert_eq!(encode_turn_reply(false), [0]);
    assert_eq!(encode_turn_reply(true), [1]);
    assert_eq!(decode_turn_reply(&encode_turn_reply(false)), Some(false));
    assert_eq!(decode_turn_reply(&[2]), None);
    assert_eq!(decode_turn_reply(&[0, 0]), None);
}

#[test]
fn acknowledgement_response_capacity_covers_every_prefix_count() {
    let capacity = AckPacket::FIXED_LEN + 3 * (1 + std::mem::size_of::<u64>());
    for count in 0..=3 {
        let prefixes = Priority::ALL
            .into_iter()
            .take(count)
            .map(|priority| Prefix {
                priority,
                accepted: u64::MAX,
            })
            .collect();
        let ack = Acknowledgement::Accepted(prefixes);
        let bytes = encode_ack(&ack);
        assert!(bytes.len() <= capacity);
        assert_eq!(decode_ack(&bytes), Some(ack));
    }
    for reason in [
        Rejection::Unauthorized,
        Rejection::Version,
        Rejection::TooLarge,
    ] {
        let ack = Acknowledgement::Rejected(reason);
        let bytes = encode_ack(&ack);
        assert!(bytes.len() <= capacity);
        assert_eq!(decode_ack(&bytes), Some(ack));
    }
}
