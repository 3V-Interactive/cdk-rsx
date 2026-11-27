//! Transient views of one receive argument. Nothing here owns payload storage.
use super::{Batch, Frame, Outcome, Payload, Priority};
use cdk_rsx::Principal;
use cdk_rsx::wire::upstream::evolution::Extensions;
use serde::{Deserialize, Serialize};

/// A bounded decoded receive packet. Borrowed fields remain valid only while
/// the caller owns its argument buffer. Queues store copied immutable owners.
#[derive(Debug, Serialize, Deserialize)]
pub struct BatchRef<'a> {
    pub(crate) version: u32,
    #[serde(borrow)]
    pub(crate) segments: Vec<SegmentRef<'a>>,
    #[serde(borrow)]
    pub(super) extensions: Extensions<'a>,
}
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct SegmentRef<'a> {
    pub priority: Priority,
    #[serde(borrow)]
    pub frames: Vec<FrameRef<'a>>,
    #[serde(borrow)]
    pub(super) extensions: Extensions<'a>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct OriginRef<'a> {
    pub caller: Principal,
    pub issuer: Principal,
    #[serde(borrow, with = "cdk_rsx::wire::bytes")]
    pub operation: &'a [u8],
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) enum OutcomeRef<'a> {
    Reply(#[serde(borrow, with = "cdk_rsx::wire::bytes")] &'a [u8]),
    Expired,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) enum PayloadRef<'a> {
    Request {
        #[serde(borrow)]
        origin: OriginRef<'a>,
        id: u64,
        route: &'a str,
        #[serde(borrow, with = "cdk_rsx::wire::bytes")]
        body: &'a [u8],
        expires_at: Option<u64>,
    },
    Response {
        id: u64,
        route: &'a str,
        #[serde(borrow)]
        outcome: OutcomeRef<'a>,
    },
    Notify {
        #[serde(borrow)]
        origin: OriginRef<'a>,
        route: &'a str,
        #[serde(borrow, with = "cdk_rsx::wire::bytes")]
        body: &'a [u8],
    },
    Event {
        id: u64,
        #[serde(borrow, with = "cdk_rsx::wire::bytes")]
        body: &'a [u8],
    },
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct FrameRef<'a> {
    pub sequence: u64,
    pub required_reader: u32,
    #[serde(borrow)]
    pub payload: PayloadRef<'a>,
    #[serde(borrow)]
    pub(super) extensions: Extensions<'a>,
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
        512 + size as u64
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
                    extensions: Extensions::empty(),
                })
                .collect(),
            extensions: Extensions::empty(),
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
            extensions: Extensions::empty(),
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
        evolution::{ExtensionsWriter, encode_projected_into},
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
    fn every_payload_matches_producer_bytes_and_borrows_only_the_argument() {
        let owned = batch();
        let raw = peer::encode_receive_batch(&SharedBatch::from(owned.clone())).unwrap();
        let borrowed = peer::decode_receive_batch(&raw).unwrap();
        let encoding = peer::frame(RECEIVE_METHOD_ID, Direction::Request);
        let mut output = Vec::new();
        assert_eq!(
            encode_projected_into(&mut output, encoding, PAYLOAD_LIMITS, |_| Ok(&borrowed))
                .unwrap(),
            raw
        );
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
        let projection = BatchRef::from(&owned);
        assert_eq!(
            encode_projected_into(&mut output, encoding, PAYLOAD_LIMITS, |_| Ok(&projection))
                .unwrap(),
            raw
        );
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
            cdk_rsx::wire::Limits {
                allocation: 0,
                ..PAYLOAD_LIMITS
            },
            cdk_rsx::wire::Limits {
                nodes: 0,
                ..PAYLOAD_LIMITS
            },
            cdk_rsx::wire::Limits {
                depth: 0,
                ..PAYLOAD_LIMITS
            },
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
        let batch = batch();
        let mut projected = BatchRef::from(&batch);
        let mut packet_fields = [0; 16];
        let mut segment_fields = [0; 16];
        let mut frame_fields = [0; 16];
        let mut bytes = Vec::new();
        encode_projected_into(
            &mut bytes,
            peer::frame(RECEIVE_METHOD_ID, Direction::Request),
            PAYLOAD_LIMITS,
            |context| {
                let mut packet = ExtensionsWriter::new(&mut packet_fields);
                packet.push(context, 41, &97u8)?;
                projected.extensions = packet.finish();

                let segment_context = context.child().child();
                let mut segment = ExtensionsWriter::new(&mut segment_fields);
                segment.push(&segment_context, 42, &98u8)?;
                projected.segments[0].extensions = segment.finish();

                let mut frame = ExtensionsWriter::new(&mut frame_fields);
                frame.push(&segment_context.child().child(), 43, &99u8)?;
                projected.segments[0].frames[0].extensions = frame.finish();
                Ok(projected)
            },
        )
        .unwrap();
        let borrowed = peer::decode_receive_batch(&bytes).unwrap();
        assert_eq!(
            borrowed.segments[0].frames.len(),
            batch.segments[0].frames.len()
        );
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

        for (id, value) in [(41, 97), (42, 98), (43, 99)] {
            let span = [3, id, 1, value];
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
}

impl BatchRef<'_> {
    #[inline]
    pub(crate) fn segment_count(&self) -> usize {
        self.segments.len()
    }
}
