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
pub(super) fn payloads() -> Vec<Payload> {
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
pub(super) fn batch(payloads: Vec<Payload>) -> Batch {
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
fn layout(batch: &SharedBatch) -> Layout {
    let (sequence, reader, id) = batch.segments.iter().flat_map(|s| &s.frames).fold(
        (0, 0, 0),
        |(sequence, reader, id), frame| {
            (
                sequence | frame.sequence,
                reader | frame.required_reader,
                id | row_tag_id(frame).1,
            )
        },
    );
    Layout::new(sequence, reader, id)
}
fn frame_layout(frame: &SharedFrame) -> Layout {
    Layout::new(frame.sequence, frame.required_reader, row_tag_id(frame).1)
}
fn packet(rows: &[u8], count: u32, data: &[u8], layout: Layout) -> Vec<u8> {
    let mut segments = [0; 9];
    segments[0] = 1;
    segments[5..].copy_from_slice(&count.to_le_bytes());
    BatchPacketArgs {
        version: 1,
        segment_count: 1,
        frame_count: count,
        integer_widths: layout.to_byte(),
        segments: &segments,
        frames: rows,
        data,
    }
    .encode()
    .unwrap()
}

#[test]
fn all_variant_rows_preserve_values_exact_bounds_and_principal_tails() {
    let original = batch(payloads());
    let shared = SharedBatch::from(original.clone());
    let raw = encode_batch(&shared);
    let layout = layout(&shared);
    let widths = [74, 74, 29, 25, 57, 25];
    let data_len: usize = shared.segments[0].frames.iter().map(payload_len).sum();
    assert_eq!(raw.len(), 18 + 9 + widths.iter().sum::<usize>() + data_len);
    assert_eq!(u32_at(&raw, 10), 9);
    assert_eq!(u32_at(&raw, 14), 9 + widths.iter().sum::<usize>() as u32);
    let mut cursor = 27;
    let mut data_cursor = 0;
    for (index, width) in widths.into_iter().enumerate() {
        let row = &raw[cursor..cursor + width];
        assert_eq!(row[12], [0, 0, 1, 2, 3, 4][index]);
        let (bound, end) =
            validate_row_fields(row, row[12], data_cursor, data_len, layout).unwrap();
        assert_eq!(bound, original.segments[0].frames[index].wire_bound());
        data_cursor = end;
        if row[12] == 0 || row[12] == 3 {
            let (lengths, tail) = if row[12] == 0 { (30, 44) } else { (13, 27) };
            assert_eq!(&row[lengths..lengths + 2], &[29, 1]);
            assert_eq!(&row[tail..tail + 29], &[1; 29]);
            assert_eq!(row[tail + 29], 2);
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
                        let result = retained.frame(frame, bound, remaining).unwrap().to_owned();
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
            integer_widths: 0,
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
    let layout = frame_layout(&frame);
    let mut row = vec![0; row_len(&frame, layout)];
    let mut data = [0; 3];
    let mut next = 0;
    encode_row(&frame, &mut row, &mut data, &mut next, layout);
    assert_eq!(
        &row[..13],
        &[
            255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 4
        ]
    );
    assert_eq!(&row[13..], &[7, 3, 0, 0, 0]);
    assert_eq!(data, [9, 8, 7]);
    assert_eq!(next, 3);
    assert_eq!(frame.wire_bytes, 515);
}

#[test]
fn every_row_rejects_truncation_unknown_tags_bad_spans_and_count_geometry_before_admission() {
    for payload in payloads() {
        let shared = SharedBatch::from(batch(vec![payload]));
        let frame = &shared.segments[0].frames[0];
        let layout = layout(&shared);
        let mut row = vec![0; row_len(frame, layout)];
        let mut data = vec![0; payload_len(frame)];
        let mut next = 0;
        encode_row(frame, &mut row, &mut data, &mut next, layout);
        let kind = row[layout.kind_at()];
        let prefix = layout.prefix(kind);
        let spans: &[usize] = match kind {
            0 => &[11, 15, 19],
            1 => &[0, 4],
            2 | 4 => &[0],
            3 => &[2, 6, 10],
            _ => unreachable!(),
        };
        let mut cases = vec![
            (row[..row.len() - 1].to_vec(), 1),
            (row.clone(), 0),
            (row.clone(), 2),
        ];
        let mut unknown = row.clone();
        unknown[layout.kind_at()] = 255;
        cases.push((unknown, 1));
        for &relative in spans {
            let span = prefix + relative;
            for end in [data.len() + 1, u32::MAX as usize] {
                let mut invalid = row.clone();
                invalid[span..span + 4].copy_from_slice(&(end as u32).to_le_bytes());
                cases.push((invalid, 1));
            }
        }
        if spans.len() > 1 {
            let mut invalid = row.clone();
            invalid[prefix + spans[0]..prefix + spans[0] + 4]
                .copy_from_slice(&(data.len() as u32).to_le_bytes());
            invalid[prefix + spans[1]..prefix + spans[1] + 4].copy_from_slice(&0u32.to_le_bytes());
            cases.push((invalid, 1));
        }
        if kind == 0 || kind == 3 {
            let first = prefix + if kind == 0 { 9 } else { 0 };
            for at in [first, first + 1] {
                let mut invalid = row.clone();
                invalid[at] = 30;
                cases.push((invalid, 1));
            }
        }
        if kind == 0 {
            let mut invalid = row.clone();
            invalid[prefix] = 2;
            cases.push((invalid, 1));
        }
        for (invalid, count) in cases {
            let raw = packet(&invalid, count, &data, layout);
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
                    .all(|range| range.end <= 27 + invalid.len())
            );
        }
    }
    let layout = Layout::new(u64::MAX, u32::MAX, u64::MAX);
    for short in 0..=layout.kind_at() {
        let raw = packet(&vec![0; short], 1, &[], layout);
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
    let start = 18 + 9 + 2 * row_len(&shared.segments[0].frames[0], layout(&shared));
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
                retained.frame(frame, frame.wire_bound(), accepted * 2)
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
        let start = 27 + row_len(&shared.segments[0].frames[0], layout(&shared));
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
                    retained.frame(frame, frame.wire_bound(), length)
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
        let shared = SharedBatch::from(original);
        let batch_layout = layout(&shared);
        let rows_len: usize = shared
            .segments
            .iter()
            .flat_map(|s| &s.frames)
            .map(|frame| row_len(frame, batch_layout))
            .sum();
        let raw = encode_batch(&shared);
        let source = spy(&raw);
        BatchPacket::with_source(&source, MAX, |packet| BatchRef::from_packet(packet).unwrap().with_materialized(|value| {
            assert_eq!(value.segments[0].frames.len(), 0); assert_eq!(value.segments[0].frames.last_sequence(), None);
            assert_eq!(value.segments[1].frames.len(), count); assert_eq!(value.segments[1].frames.last_sequence(), Some(u64::MAX - count as u64 + 1)); assert_eq!(value.segments[1].frames.wire_bound(), 512 * count as u64);
            assert_eq!(value.segments[2].frames.last_sequence(), None);
            for (index, frame) in value.segments.into_iter().nth(1).unwrap().frames.into_iter().enumerate() { assert_eq!(frame.sequence, u64::MAX - index as u64); assert!(matches!(frame.payload, PayloadRef::Event { id, body } if id == index as u64 && body.len() == 0)); }
            Ok(())
        }).unwrap()).unwrap();
        assert_eq!(source.reads.borrow().len(), 3);
        assert_eq!(source.reads.borrow().last().unwrap().len(), rows_len);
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
        let saved = retained
            .frame(frame, frame.wire_bound(), remaining)
            .unwrap();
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

#[test]
fn every_principal_length_is_lossless_and_never_reads_business_data_for_headers() {
    for request in [false, true] {
        for caller_len in 0..=29 {
            for issuer_len in 0..=29 {
                let origin = Origin {
                    caller: Principal::from_slice(&vec![17; caller_len]),
                    issuer: Principal::from_slice(&vec![29; issuer_len]),
                    operation: vec![1, 2],
                };
                let payload = if request {
                    Payload::Request {
                        origin,
                        id: u64::MAX,
                        route: "λ".into(),
                        body: vec![3],
                        expires_at: Some(0),
                    }
                } else {
                    Payload::Notify {
                        origin,
                        route: "λ".into(),
                        body: vec![3],
                    }
                };
                let original = batch(vec![payload]);
                let raw = encode_batch(&SharedBatch::from(original.clone()));
                let source = spy(&raw);
                let shared = SharedBatch::from(original.clone());
                let header_end = 27 + row_len(&shared.segments[0].frames[0], layout(&shared));
                assert_eq!(raw.len(), header_end + 5);
                let saved = BatchPacket::with_source(&source, MAX, |packet| {
                    BatchRef::from_packet(packet)
                        .unwrap()
                        .with_materialized(|batch| {
                            let frame = batch
                                .segments
                                .into_iter()
                                .next()
                                .unwrap()
                                .frames
                                .into_iter()
                                .next()
                                .unwrap();
                            assert!(
                                source
                                    .reads
                                    .borrow()
                                    .iter()
                                    .all(|range| range.end <= header_end)
                            );
                            let mut retained = RetainedPacket::new();
                            Ok(retained.frame(frame, frame.wire_bound(), 5)?.to_owned())
                        })
                        .unwrap()
                })
                .unwrap();
                assert_eq!(saved, original.segments[0].frames[0]);
            }
        }
    }
}

#[test]
fn reordered_segments_keep_their_original_data_cursors_and_exact_payloads() {
    let original = Batch {
        version: 1,
        segments: vec![
            Segment {
                priority: Priority::Maintenance,
                frames: vec![Frame {
                    sequence: 1,
                    required_reader: 7,
                    payload: Payload::Notify {
                        origin: origin(),
                        route: "first".into(),
                        body: vec![1, 2, 3],
                    },
                }],
            },
            Segment {
                priority: Priority::Control,
                frames: vec![Frame {
                    sequence: 2,
                    required_reader: 9,
                    payload: Payload::Response {
                        id: 8,
                        route: "second".into(),
                        outcome: Outcome::Reply(vec![4, 5]),
                    },
                }],
            },
            Segment {
                priority: Priority::Interactive,
                frames: vec![Frame {
                    sequence: 3,
                    required_reader: 11,
                    payload: Payload::Request {
                        origin: origin(),
                        id: 12,
                        route: "third".into(),
                        body: vec![6, 7, 8, 9],
                        expires_at: Some(0),
                    },
                }],
            },
        ],
    };
    let raw = encode_batch(&SharedBatch::from(original.clone()));
    BatchPacket::with_slice(&raw, MAX, |packet| {
        BatchRef::from_packet(packet)
            .unwrap()
            .with_materialized(|mut batch| {
                batch
                    .segments
                    .sort_by_key(|segment| segment.priority.rank());
                for segment in batch.segments {
                    let expected = original
                        .segments
                        .iter()
                        .find(|value| value.priority == segment.priority)
                        .unwrap();
                    assert_eq!(
                        segment.frames.last_sequence(),
                        Some(expected.frames[0].sequence)
                    );
                    let frame = segment.frames.into_iter().next().unwrap();
                    let mut retained = RetainedPacket::new();
                    assert_eq!(
                        retained
                            .frame(frame, frame.wire_bound(), frame.wire_bound() as usize - 512)?
                            .to_owned(),
                        expected.frames[0]
                    );
                }
                Ok(())
            })
            .unwrap()
    })
    .unwrap();
}

#[test]
fn backward_cross_row_ends_and_unconsumed_data_reject_before_any_admission() {
    let shared = SharedBatch::from(batch(vec![
        Payload::Event {
            id: 1,
            body: vec![1, 2, 3],
        },
        Payload::Event {
            id: 2,
            body: vec![4, 5],
        },
    ]));
    let raw = encode_batch(&shared);
    let layout = layout(&shared);
    let row_len = row_len(&shared.segments[0].frames[0], layout);
    for case in 0..2 {
        let mut changed = raw.clone();
        if case == 0 {
            changed[27 + row_len + layout.prefix(4)..27 + 2 * row_len]
                .copy_from_slice(&2u32.to_le_bytes());
        } else {
            changed.push(9);
        }
        let source = spy(&changed);
        let result = BatchPacket::with_source(&source, MAX, |packet| {
            BatchRef::from_packet(packet)
                .unwrap()
                .with_materialized::<()>(|_| panic!("invalid cumulative data geometry admitted"))
        })
        .unwrap();
        assert!(result.is_err());
        assert!(
            source
                .reads
                .borrow()
                .iter()
                .all(|range| range.end <= 27 + 2 * row_len)
        );
    }
}

#[test]
fn principal_and_end_directory_match_an_independent_request_byte_vector() {
    let frame = SharedFrame::from(Frame {
        sequence: 1,
        required_reader: 2,
        payload: Payload::Request {
            origin: Origin {
                caller: Principal::from_slice(&[17, 18]),
                issuer: Principal::from_slice(&[19]),
                operation: vec![20, 21],
            },
            id: 3,
            route: "r".into(),
            body: vec![22, 23],
            expires_at: Some(u64::MAX),
        },
    });
    let layout = frame_layout(&frame);
    let mut actual = vec![0; row_len(&frame, layout)];
    let mut data = [0; 5];
    let mut next = 0;
    encode_row(&frame, &mut actual, &mut data, &mut next, layout);
    let mut expected = Vec::new();
    expected.extend_from_slice(&[1, 2, 0, 3]);
    expected.push(1);
    expected.extend_from_slice(&u64::MAX.to_le_bytes());
    expected.extend_from_slice(&[2, 1]);
    for end in [2u32, 3, 5] {
        expected.extend_from_slice(&end.to_le_bytes());
    }
    expected.extend_from_slice(&[17, 18, 19]);
    assert_eq!(actual, expected);
    assert_eq!(actual.len(), 30);
    assert_eq!(data, [20, 21, 114, 22, 23]);
    assert_eq!(next, 5);
}

#[test]
fn batch_widths_preserve_every_integer_boundary_across_all_row_kinds() {
    let values = [
        0,
        255,
        256,
        65535,
        65536,
        u32::MAX as u64,
        u32::MAX as u64 + 1,
        u64::MAX,
    ];
    let readers = [0, 255, 256, 65535, 65536, u32::MAX];
    for sequence in values {
        for reader in readers {
            for id in values {
                let original = Batch {
                    version: u32::MAX,
                    segments: vec![Segment {
                        priority: Priority::Control,
                        frames: vec![
                            Payload::Request {
                                origin: origin(),
                                id,
                                route: "r".into(),
                                body: vec![1],
                                expires_at: Some(u64::MAX),
                            },
                            Payload::Response {
                                id,
                                route: "r".into(),
                                outcome: Outcome::Reply(vec![2]),
                            },
                            Payload::Response {
                                id,
                                route: "r".into(),
                                outcome: Outcome::Expired,
                            },
                            Payload::Notify {
                                origin: origin(),
                                route: "r".into(),
                                body: vec![3],
                            },
                            Payload::Event { id, body: vec![4] },
                        ]
                        .into_iter()
                        .map(|payload| Frame {
                            sequence,
                            required_reader: reader,
                            payload,
                        })
                        .collect(),
                    }],
                };
                let shared = SharedBatch::from(original.clone());
                let raw = encode_batch(&shared);
                assert_eq!(raw[9], Layout::new(sequence, reader, id).to_byte());
                let decoded = BatchPacket::with_slice(&raw, MAX, |packet| {
                    BatchRef::from_packet(packet)
                        .unwrap()
                        .with_materialized(|batch| {
                            let mut retained = RetainedPacket::new();
                            let mut remaining: usize =
                                shared.segments[0].frames.iter().map(payload_len).sum();
                            Ok(batch
                                .segments
                                .into_iter()
                                .next()
                                .unwrap()
                                .frames
                                .into_iter()
                                .map(|frame| {
                                    let bound = frame.wire_bound();
                                    let saved =
                                        retained.frame(frame, bound, remaining).unwrap().to_owned();
                                    remaining -= bound as usize - 512;
                                    saved
                                })
                                .collect::<Vec<_>>())
                        })
                        .unwrap()
                })
                .unwrap();
                assert_eq!(decoded, original.segments[0].frames);
            }
        }
    }
}

#[test]
fn invalid_width_codes_reject_before_row_or_payload_reads() {
    let raw = encode_batch(&SharedBatch::from(batch(payloads())));
    for code in 0..=u8::MAX {
        if Layout::from_byte(code).is_some() {
            continue;
        }
        let mut invalid = raw.clone();
        invalid[9] = code;
        let source = spy(&invalid);
        assert!(
            BatchPacket::with_source(&source, MAX, |packet| BatchRef::from_packet(packet)
                .map(|_| ()))
            .unwrap()
            .is_err()
        );
        assert_eq!(*source.reads.borrow(), [0..BatchPacket::FIXED_LEN]);
    }
}

#[test]
fn validated_iteration_preserves_nonminimal_widths_and_boundary_principal_lengths() {
    for code in 0..=u8::MAX {
        let Some(layout) = Layout::from_byte(code) else {
            continue;
        };
        for caller_length in [0, 29] {
            for issuer_length in [0, 29] {
                let mut original = batch(payloads());
                let frames = &mut original.segments[0].frames;
                for frame in frames.iter_mut() {
                    frame.sequence = 17;
                    frame.required_reader = 23;
                    match &mut frame.payload {
                        Payload::Request { origin, id, .. } => {
                            origin.caller = Principal::from_slice(&[7; 29][..caller_length]);
                            origin.issuer = Principal::from_slice(&[8; 29][..issuer_length]);
                            *id = 31;
                        }
                        Payload::Notify { origin, .. } => {
                            origin.caller = Principal::from_slice(&[7; 29][..caller_length]);
                            origin.issuer = Principal::from_slice(&[8; 29][..issuer_length]);
                        }
                        Payload::Response { id, .. } | Payload::Event { id, .. } => *id = 31,
                    }
                }
                let shared = SharedBatch::from(original.clone());
                let frames = &shared.segments[0].frames;
                let rows_len: usize = frames.iter().map(|f| row_len(f, layout)).sum();
                let data_len: usize = frames.iter().map(payload_len).sum();
                let mut rows = vec![0; rows_len];
                let mut data = vec![0; data_len];
                let mut cursor = 0;
                let mut data_cursor = 0;
                for frame in frames {
                    let end = cursor + row_len(frame, layout);
                    encode_row(
                        frame,
                        &mut rows[cursor..end],
                        &mut data,
                        &mut data_cursor,
                        layout,
                    );
                    cursor = end;
                }
                let raw = packet(&rows, frames.len() as u32, &data, layout);
                let source = spy(&raw);
                let decoded = BatchPacket::with_source(&source, MAX, |packet| {
                    BatchRef::from_packet(packet)
                        .unwrap()
                        .with_materialized(|batch| {
                            let mut retained = RetainedPacket::new();
                            let mut remaining = data_len;
                            Ok(batch
                                .segments
                                .into_iter()
                                .next()
                                .unwrap()
                                .frames
                                .into_iter()
                                .map(|frame| {
                                    let bound = frame.wire_bound();
                                    let saved =
                                        retained.frame(frame, bound, remaining).unwrap().to_owned();
                                    remaining -= bound as usize - 512;
                                    saved
                                })
                                .collect::<Vec<_>>())
                        })
                        .unwrap()
                })
                .unwrap();
                assert_eq!(
                    decoded, original.segments[0].frames,
                    "width code {code}, principals {caller_length}/{issuer_length}"
                );
            }
        }
    }
}

#[test]
fn malformed_suffix_and_cross_row_data_reversal_reject_before_consuming_any_frame() {
    let original = batch(vec![
        Payload::Event {
            id: 1,
            body: vec![1, 2, 3],
        },
        Payload::Notify {
            origin: origin(),
            route: "r".into(),
            body: vec![4, 5],
        },
    ]);
    let shared = SharedBatch::from(original);
    let layout = layout(&shared);
    let valid = encode_batch(&shared);
    let first_width = row_len(&shared.segments[0].frames[0], layout);
    let second_start = 27 + first_width;
    let second_fixed = second_start + layout.prefix(3);
    let rows_end = 18 + u32_at(&valid, 14) as usize;
    let reject = |raw: Vec<u8>| {
        let source = spy(&raw);
        let result = BatchPacket::with_source(&source, MAX, |packet| {
            BatchRef::from_packet(packet)
                .unwrap()
                .with_materialized::<()>(|_| panic!("invalid suffix admitted"))
        })
        .unwrap();
        assert!(result.is_err());
        assert!(source.reads.borrow().iter().all(|r| r.end <= rows_end));
    };
    // The second row's operation end is monotone within its own fields, but
    // precedes the first row's final data end. Validate the whole wire order.
    let mut reversed = valid.clone();
    let operation_at = second_fixed + NotifyRow::SCALAR_OFFSETS[2].unwrap();
    reversed[operation_at..operation_at + 4].copy_from_slice(&2u32.to_le_bytes());
    reject(reversed);
    // A later malformed principal cannot expose an earlier valid descriptor.
    let mut bad_principal = valid.clone();
    bad_principal[second_fixed + NotifyRow::SCALAR_OFFSETS[1].unwrap()] = 30;
    reject(bad_principal);
    // Removing each possible byte of the final fixed area or principal tail
    // must fail before a consumer can observe the valid first frame.
    for removed in 1..=rows_end - second_start {
        let mut truncated = valid.clone();
        truncated.drain(rows_end - removed..rows_end);
        let shortened_rows_end = u32_at(&valid, 14) - removed as u32;
        truncated[14..18].copy_from_slice(&shortened_rows_end.to_le_bytes());
        reject(truncated);
    }
}
