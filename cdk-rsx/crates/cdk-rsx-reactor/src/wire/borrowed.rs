//! Transient views of one receive argument. Nothing here owns payload storage.
use super::{Batch, FRAME_BASE_BYTES, Frame, Outcome, Payload, Priority};
use cdk_rsx::Principal;

/// A bounded decoded receive packet. Borrowed fields remain valid only while
/// the caller owns its argument buffer. Queues store copied immutable owners.
#[derive(Debug)]
pub struct BatchRef<'a> {
    pub(crate) version: u32,
    pub(crate) segments: Vec<SegmentRef<'a>>,
}
#[derive(Debug)]
pub(crate) struct SegmentRef<'a> {
    pub priority: Priority,
    pub frames: Vec<FrameRef<'a>>,
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct OriginRef<'a> {
    pub caller: Principal,
    pub issuer: Principal,
    pub operation: &'a [u8],
}
#[derive(Clone, Copy, Debug)]
pub(crate) enum OutcomeRef<'a> {
    Reply(&'a [u8]),
    Expired,
}
#[derive(Clone, Copy, Debug)]
pub(crate) enum PayloadRef<'a> {
    Request {
        origin: OriginRef<'a>,
        id: u64,
        route: &'a str,
        body: &'a [u8],
        expires_at: Option<u64>,
    },
    Response {
        id: u64,
        route: &'a str,
        outcome: OutcomeRef<'a>,
    },
    Notify {
        origin: OriginRef<'a>,
        route: &'a str,
        body: &'a [u8],
    },
    Event {
        id: u64,
        body: &'a [u8],
    },
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct FrameRef<'a> {
    pub sequence: u64,
    pub required_reader: u32,
    pub payload: PayloadRef<'a>,
}
impl FrameRef<'_> {
    pub fn wire_bound(&self) -> u64 {
        let size = match self.payload {
            PayloadRef::Request {
                origin,
                route,
                body,
                ..
            }
            | PayloadRef::Notify {
                origin,
                route,
                body,
            } => origin.operation.len() + route.len() + body.len(),
            PayloadRef::Response { route, outcome, .. } => {
                route.len()
                    + match outcome {
                        OutcomeRef::Reply(b) => b.len(),
                        OutcomeRef::Expired => 0,
                    }
            }
            PayloadRef::Event { body, .. } => body.len(),
        };
        FRAME_BASE_BYTES + size as u64
    }
}

// Native transport fixtures can project the ordinary producer DTO through the
// same receive core. This is not a second wire reader or a retained old format.
impl<'a> From<&'a Batch> for BatchRef<'a> {
    fn from(batch: &'a Batch) -> Self {
        Self {
            version: batch.version,
            segments: batch
                .segments
                .iter()
                .map(|segment| SegmentRef {
                    priority: segment.priority,
                    frames: segment.frames.iter().map(FrameRef::from).collect(),
                })
                .collect(),
        }
    }
}
impl<'a> From<&'a Frame> for FrameRef<'a> {
    fn from(frame: &'a Frame) -> Self {
        let payload = match &frame.payload {
            Payload::Request {
                origin,
                id,
                route,
                body,
                expires_at,
            } => PayloadRef::Request {
                origin: OriginRef {
                    caller: origin.caller,
                    issuer: origin.issuer,
                    operation: &origin.operation,
                },
                id: *id,
                route,
                body,
                expires_at: *expires_at,
            },
            Payload::Response { id, route, outcome } => PayloadRef::Response {
                id: *id,
                route,
                outcome: match outcome {
                    Outcome::Reply(b) => OutcomeRef::Reply(b),
                    Outcome::Expired => OutcomeRef::Expired,
                },
            },
            Payload::Notify {
                origin,
                route,
                body,
            } => PayloadRef::Notify {
                origin: OriginRef {
                    caller: origin.caller,
                    issuer: origin.issuer,
                    operation: &origin.operation,
                },
                route,
                body,
            },
            Payload::Event { id, body } => PayloadRef::Event { id: *id, body },
        };
        Self {
            sequence: frame.sequence,
            required_reader: frame.required_reader,
            payload,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        SharedBatch,
        wire::{Origin, Outcome, PAYLOAD_LIMITS, RECEIVE_METHOD_ID, Segment, WIRE_VERSION, peer},
    };
    use cdk_rsx::wire::upstream::{
        Direction, Error,
        evolution::{ExtensionsWriter, Projected, encode_projected_into},
    };
    fn batch() -> Batch {
        let origin = Origin {
            caller: Principal::from_slice(&[1]),
            issuer: Principal::from_slice(&[2]),
            operation: vec![3, 4],
        };
        let payloads = [
            Payload::Request {
                origin: origin.clone(),
                id: 7,
                route: "é.route".into(),
                body: vec![0, 255, 1],
                expires_at: Some(u64::MAX),
            },
            Payload::Request {
                origin: origin.clone(),
                id: 8,
                route: String::new(),
                body: vec![],
                expires_at: None,
            },
            Payload::Response {
                id: 7,
                route: "é.route".into(),
                outcome: Outcome::Reply(vec![5; 32769]),
            },
            Payload::Response {
                id: 8,
                route: String::new(),
                outcome: Outcome::Expired,
            },
            Payload::Notify {
                origin: origin.clone(),
                route: "notify".into(),
                body: vec![6, 7],
            },
            Payload::Event {
                id: u64::MAX,
                body: vec![8, 9],
            },
        ];
        Batch {
            version: WIRE_VERSION,
            segments: vec![Segment {
                priority: Priority::Maintenance,
                frames: payloads
                    .into_iter()
                    .enumerate()
                    .map(|(n, payload)| Frame {
                        sequence: n as u64 + 1,
                        required_reader: 2,
                        payload,
                    })
                    .collect(),
            }],
        }
    }
    fn within(raw: &[u8], field: &[u8]) {
        if field.is_empty() {
            return;
        }
        assert!(
            (raw.as_ptr() as usize..raw.as_ptr() as usize + raw.len())
                .contains(&(field.as_ptr() as usize))
        );
        assert!((field.as_ptr() as usize + field.len()) <= raw.as_ptr() as usize + raw.len());
    }
    #[test]
    fn mixed_lane_batch_matches_ic_wire_034_bytes() {
        // Captured with ic-wire 0.34.0 at SDK commit
        // 7424dae2dd82bf09d70579250b90e91164cb8dac, before the staged encoder.
        const CANONICAL: &[u8] = &[
            0x49, 0x57, 0x01, 0x43, 0x54, 0x52, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x03, 0x00,
            0x02, 0x7f, 0x02, 0x05, 0x0e, 0x82, 0x01, 0x07, 0xc3, 0xa9, 0x2e, 0x77, 0x6f, 0x72,
            0x6b, 0x05, 0x01, 0x00, 0x00, 0x00, 0x80, 0x01, 0x02, 0x05, 0x0f, 0x83, 0x01, 0x07,
            0xc3, 0xa9, 0x2e, 0x77, 0x6f, 0x72, 0x6b, 0x03, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x01, 0x01, 0x7f, 0x02, 0x03, 0x23, 0x01, 0x01, 0x01, 0x02, 0x03, 0x80, 0x00, 0xfe,
            0x00, 0x81, 0x01, 0x07, 0xc3, 0xa9, 0x2e, 0x77, 0x6f, 0x72, 0x6b, 0x03, 0x00, 0xff,
            0x01, 0x01, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x01, 0x00, 0x00,
            0x00, 0x02, 0x01, 0x7f, 0x02, 0x05, 0x13, 0x84, 0x01, 0x07, 0xc3, 0xa9, 0x2e, 0x77,
            0x6f, 0x72, 0x6b, 0x03, 0x06, 0x04, 0xff, 0x80, 0x00, 0x7f, 0x00, 0x00, 0x00, 0x00,
            0x00,
        ];

        let origin = Origin {
            caller: Principal::from_slice(&[1]),
            issuer: Principal::from_slice(&[2]),
            operation: vec![0x80, 0x00, 0xfe],
        };
        let frames = |priority, payloads: Vec<_>| Segment {
            priority,
            frames: payloads
                .into_iter()
                .enumerate()
                .map(|(index, payload)| Frame {
                    sequence: 127 + index as u64,
                    required_reader: 2,
                    payload,
                })
                .collect(),
        };
        let request = Payload::Request {
            origin,
            id: 129,
            route: "é.work".into(),
            body: vec![0, 0xff, 1],
            expires_at: Some(u64::MAX),
        };
        let response = |id, outcome| Payload::Response {
            id,
            route: "é.work".into(),
            outcome,
        };
        let outbound = SharedBatch::from(Batch {
            version: WIRE_VERSION,
            segments: vec![
                frames(
                    Priority::Control,
                    vec![
                        response(130, Outcome::Expired),
                        response(131, Outcome::Reply(vec![])),
                    ],
                ),
                frames(Priority::Interactive, vec![request]),
                frames(
                    Priority::Maintenance,
                    vec![response(132, Outcome::Reply(vec![0xff, 0x80, 0, 0x7f]))],
                ),
            ],
        });
        assert_eq!(peer::encode_receive_batch(&outbound).unwrap(), CANONICAL);
        let decoded = peer::decode_receive_batch(CANONICAL).unwrap();
        assert_eq!(decoded.version, WIRE_VERSION);
        let [control, interactive, maintenance] = decoded.segments.as_slice() else {
            panic!("expected all three priority lanes");
        };
        assert_eq!(control.priority, Priority::Control);
        assert_eq!(interactive.priority, Priority::Interactive);
        assert_eq!(maintenance.priority, Priority::Maintenance);
        let [expired, empty_reply] = control.frames.as_slice() else {
            panic!("expected both control frames");
        };
        assert_eq!((expired.sequence, empty_reply.sequence), (127, 128));
        assert!(matches!(
            expired.payload,
            PayloadRef::Response {
                id: 130,
                route: "é.work",
                outcome: OutcomeRef::Expired,
            },
        ));
        assert!(matches!(
            empty_reply.payload,
            PayloadRef::Response {
                id: 131,
                route: "é.work",
                outcome: OutcomeRef::Reply([]),
            },
        ));
        let [request] = interactive.frames.as_slice() else {
            panic!("expected the interactive request");
        };
        assert_eq!(request.required_reader, 2);
        let PayloadRef::Request {
            origin,
            id: 129,
            route: "é.work",
            body,
            expires_at: Some(u64::MAX),
        } = request.payload
        else {
            panic!("expected the full request");
        };
        assert_eq!(origin.caller, Principal::from_slice(&[1]));
        assert_eq!(origin.issuer, Principal::from_slice(&[2]));
        assert_eq!(origin.operation, &[0x80, 0, 0xfe]);
        assert_eq!(body, &[0, 0xff, 1]);
        within(CANONICAL, origin.operation);
        within(CANONICAL, body);
        let [reply] = maintenance.frames.as_slice() else {
            panic!("expected the maintenance reply");
        };
        let PayloadRef::Response {
            id: 132,
            route: "é.work",
            outcome: OutcomeRef::Reply(body),
        } = reply.payload
        else {
            panic!("expected the full reply");
        };
        assert_eq!(body, &[0xff, 0x80, 0, 0x7f]);
        within(CANONICAL, body);
    }

    #[test]
    fn every_payload_matches_producer_bytes_and_borrows_only_the_argument() {
        let owned = batch();
        let raw = peer::encode_receive_batch(&SharedBatch::from(owned.clone())).unwrap();
        let borrowed = peer::decode_receive_batch(&raw).unwrap();
        for (reference, owned) in borrowed.segments[0]
            .frames
            .iter()
            .zip(&owned.segments[0].frames)
        {
            assert_eq!(reference.wire_bound(), owned.wire_bound());
            match reference.payload {
                PayloadRef::Request {
                    origin,
                    route,
                    body,
                    ..
                }
                | PayloadRef::Notify {
                    origin,
                    route,
                    body,
                } => {
                    within(&raw, origin.operation);
                    within(&raw, route.as_bytes());
                    within(&raw, body);
                }
                PayloadRef::Response { route, outcome, .. } => {
                    within(&raw, route.as_bytes());
                    if let OutcomeRef::Reply(body) = outcome {
                        within(&raw, body);
                    }
                }
                PayloadRef::Event { body, .. } => within(&raw, body),
            }
        }
    }
    #[test]
    fn borrowed_batch_still_rejects_framing_truncation_trailing_and_zero_budgets() {
        let raw = peer::encode_receive_batch(&SharedBatch::from(batch())).unwrap();
        assert!(
            peer::decode_batch(
                &raw,
                peer::frame(RECEIVE_METHOD_ID, Direction::Response),
                PAYLOAD_LIMITS
            )
            .is_err()
        );
        assert!(
            peer::decode_batch(
                &raw,
                peer::frame(RECEIVE_METHOD_ID + 1, Direction::Request),
                PAYLOAD_LIMITS
            )
            .is_err()
        );
        for end in [0, 10, 11, raw.len() - 1] {
            assert!(peer::decode_receive_batch(&raw[..end]).is_err());
        }
        let mut trailing = raw.clone();
        trailing.push(0);
        assert!(peer::decode_receive_batch(&trailing).is_err());
        for refused in [
            cdk_rsx::wire::Limits::new(0),
            cdk_rsx::wire::Limits::new(raw.len() - 1),
        ] {
            assert!(
                peer::decode_batch(
                    &raw,
                    peer::frame(RECEIVE_METHOD_ID, Direction::Request),
                    refused
                )
                .is_err()
            );
        }
    }

    #[test]
    fn nested_peer_extensions_are_skipped_and_all_extents_are_checked() {
        use crate::wire::payload::{OriginRecord, REQUEST, RequestRecord};
        use cdk_rsx::wire::upstream::evolution::{
            Extensions, OpaqueOpen, WriteContext, decode_projected,
        };

        fn field<'a>(context: &WriteContext<'_>, output: &'a mut [u8], id: u32) -> Extensions<'a> {
            let mut writer = ExtensionsWriter::new(output);
            writer.push(context, id, &(id as u8 + 56)).unwrap();
            writer.finish()
        }

        let mut packet_fields = [0; 16];
        let mut segment_fields = [0; 16];
        let mut frame_fields = [0; 16];
        let mut request_fields = [0; 16];
        let mut origin_fields = [0; 16];
        let mut scratch = [0; 128];
        let mut bytes = Vec::new();
        encode_projected_into(
            &mut bytes,
            peer::frame(RECEIVE_METHOD_ID, Direction::Request),
            PAYLOAD_LIMITS,
            |context| {
                let segment_ctx = context.child().child();
                let frame_ctx = segment_ctx.child().child();
                let payload_ctx = frame_ctx.child();
                let request_ctx = payload_ctx.child().child();
                let request = RequestRecord {
                    origin: OriginRecord {
                        caller: Principal::from_slice(&[1]),
                        issuer: Principal::from_slice(&[2]),
                        operation: &[3, 4],
                        extensions: field(&request_ctx.child(), &mut origin_fields, 45),
                    },
                    id: 7,
                    route: "work",
                    body: &[0, 255, 1],
                    expires_at: None,
                    extensions: field(&request_ctx, &mut request_fields, 44),
                };
                let payload = OpaqueOpen::write(&payload_ctx, REQUEST, &request, &mut scratch)?;
                let frame = (
                    1u64,
                    1u32,
                    payload,
                    field(&frame_ctx, &mut frame_fields, 43),
                );
                let segment = (
                    Priority::Interactive,
                    vec![frame],
                    field(&segment_ctx, &mut segment_fields, 42),
                );
                Ok(Projected::new(
                    (WIRE_VERSION, vec![segment]),
                    field(context, &mut packet_fields, 41),
                ))
            },
        )
        .unwrap();
        let borrowed = peer::decode_receive_batch(&bytes).unwrap();
        assert_eq!(borrowed.segments[0].frames.len(), 1);
        let PayloadRef::Request {
            origin,
            route,
            body,
            ..
        } = borrowed.segments[0].frames[0].payload
        else {
            panic!("expected request");
        };
        assert_eq!(body, [0, 255, 1]);
        within(&bytes, origin.operation);
        within(&bytes, route.as_bytes());
        within(&bytes, body);

        // A newer reader knows the optional request field at ID 44.
        let read_hint = |input: &[u8]| {
            decode_projected(
                input,
                peer::frame(RECEIVE_METHOD_ID, Direction::Request),
                PAYLOAD_LIMITS,
                |packet: Projected<'_, peer::BatchRecord<'_>>, context| {
                    let payload = packet.core.segments[0].frames[0].payload;
                    let payload_context = context.child().child().child().child().child();
                    payload
                        .visit(&payload_context, |id, field| {
                            assert_eq!(id, REQUEST);
                            field.project(|request: RequestRecord<'_>, context| {
                                let mut hint = None;
                                request.extensions.visit(context, |id, field| {
                                    if id == 44 {
                                        hint = Some(field.decode::<u8>()?);
                                    }
                                    Ok(())
                                })?;
                                Ok(hint)
                            })
                        })
                        .map(Option::flatten)
                },
            )
        };
        let old = peer::encode_receive_batch(&SharedBatch::from(batch())).unwrap();
        assert_eq!(read_hint(&old), Ok(None));
        assert_eq!(read_hint(&bytes), Ok(Some(100)));

        for id in 41..=45u8 {
            let span = [3, id, 1, id + 56];
            let start = bytes
                .windows(span.len())
                .position(|part| part == span)
                .unwrap();
            let mut malformed = bytes.clone();
            malformed[start + 2] = 2;
            assert!(matches!(
                peer::decode_receive_batch(&malformed),
                Err(Error::Malformed)
            ));
        }
    }

    #[test]
    fn unknown_required_cases_reject_and_do_not_hide_malformed_known_siblings() {
        use crate::wire::payload::{EVENT, RESPONSE, ResponseRecord};
        use cdk_rsx::wire::upstream::evolution::{Extensions, OpaqueOpen};

        for (unknown, malformed_case) in [
            (OpaqueOpen::absent(), true),
            (OpaqueOpen::unit(127).unwrap(), false),
        ] {
            for unknown_outcome in [false, true] {
                for malformed_sibling in [false, true] {
                    let (mut response_scratch, mut event_scratch) = ([0; 64], [0; 64]);
                    let mut bytes = Vec::new();
                    encode_projected_into(
                        &mut bytes,
                        peer::frame(RECEIVE_METHOD_ID, Direction::Request),
                        PAYLOAD_LIMITS,
                        |context| {
                            let payload_ctx = context.child().child().child().child().child();
                            let first = if unknown_outcome {
                                let response = ResponseRecord {
                                    id: 1,
                                    route: "work",
                                    outcome: unknown,
                                    extensions: Extensions::empty(),
                                };
                                OpaqueOpen::write(
                                    &payload_ctx,
                                    RESPONSE,
                                    &response,
                                    &mut response_scratch,
                                )?
                            } else {
                                unknown
                            };
                            let mut frames = vec![(1u64, 1u32, first, Extensions::empty())];
                            if malformed_sibling {
                                let malformed = OpaqueOpen::write(
                                    &payload_ctx,
                                    EVENT,
                                    &17u8,
                                    &mut event_scratch,
                                )?;
                                frames.push((2, 1, malformed, Extensions::empty()));
                            }
                            Ok(Projected::empty((
                                WIRE_VERSION,
                                vec![(Priority::Interactive, frames, Extensions::empty())],
                            )))
                        },
                    )
                    .unwrap();
                    let expected = if malformed_sibling || malformed_case {
                        Error::Malformed
                    } else {
                        Error::Incompatible
                    };
                    assert!(
                        matches!(peer::decode_receive_batch(&bytes), Err(error) if error == expected)
                    );
                }
            }
        }
    }
}

impl BatchRef<'_> {
    #[inline]
    pub(crate) fn segment_count(&self) -> usize {
        self.segments.len()
    }
}
