//! Sparse peer records over stock Wire, borrowing retained frames during writes.
use super::{
    ACK_LIMITS, Acknowledgement, BatchRef, FRAME_BASE_BYTES, MAX_TURN_WIRE_BYTES, MAX_WIRE_BYTES,
    PAYLOAD_LIMITS, Prefix, RECEIVE_METHOD_ID, Rejection, TURN_LIMITS, TURN_METHOD_ID,
    borrowed::{FrameRef, SegmentRef},
    payload,
};
use crate::{SharedBatch, SharedFrame, SharedSegment, transport::BATCH_BASE_BYTES};
use cdk_rsx::page_profile::scope_block;
use cdk_rsx::wire::upstream::{
    Direction, Encoding, Error, Limits,
    evolution::{
        Extensions, OpaqueOpen, Projected, WriteContext, decode_projected,
        encode_projected_to_slice, encode_projected_to_slice_with, inline::preserve_incompatible,
    },
};
use serde::{
    Deserialize, Serialize, Serializer,
    ser::{Error as _, SerializeSeq},
};
use std::cell::RefCell;

pub(super) const fn frame(method: u64, direction: Direction) -> Encoding {
    Encoding::Frame { method, direction }
}

// A reply inside two open cases charges nine copies of its byte length to the
// producer ledger: three byte visits, two scratch writes and twice the unsized
// Bytes value size at each open carrier. Each charge uses Wire's 8x geometry.
// Receiver admission and both physical message limits retain their own caps.
const SEND_LIMITS: Limits = Limits {
    allocation: 144_000_000,
    ..PAYLOAD_LIMITS
};
// The current largest scalar overhead is 112 bytes for a Request: two
// 29-byte principals and their lengths, maximum sequence, reader, ID and
// expiry, length headers and empty extension blocks. Variable field contents
// are counted separately. Keep the business admission allowance independent.
const PEER_FRAME_BYTES: u64 = 128;

struct Segments<'a, 'meter, 'scratch> {
    segments: &'a [SharedSegment],
    context: WriteContext<'meter>,
    scratch: &'a RefCell<&'scratch mut [u8]>,
}

struct Frames<'a, 'meter, 'scratch> {
    frames: &'a [SharedFrame],
    context: WriteContext<'meter>,
    scratch: &'a RefCell<&'scratch mut [u8]>,
}

impl Serialize for Segments<'_, '_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut output = serializer.serialize_seq(Some(self.segments.len()))?;
        let context = self.context.child().child();
        for segment in self.segments {
            output.serialize_element(&(
                segment.priority,
                Frames {
                    frames: &segment.frames,
                    context: context.child(),
                    scratch: self.scratch,
                },
                Extensions::empty(),
            ))?;
        }
        output.end()
    }
}

impl Serialize for Frames<'_, '_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut output = serializer.serialize_seq(Some(self.frames.len()))?;
        let mut scratch = self.scratch.borrow_mut();
        let context = self.context.child().child();
        for frame in self.frames {
            let payload = payload::prepare(&frame.payload, &context, &mut scratch)
                .map_err(S::Error::custom)?;
            output.serialize_element(&(
                frame.sequence,
                frame.required_reader,
                payload,
                Extensions::empty(),
            ))?;
        }
        output.end()
    }
}

/// Serialize retained peer frames with sparse records and stable open cases.
pub fn encode_receive_batch(batch: &SharedBatch) -> Result<Vec<u8>, Error> {
    encode_receive_batch_with_limits(batch, SEND_LIMITS)
}

fn encode_receive_batch_with_limits(batch: &SharedBatch, limits: Limits) -> Result<Vec<u8>, Error> {
    scope_block!(cdk_rsx::page_profile::labels::WIRE_ENCODE, {
        let (mut output_bytes, mut scratch_bytes) = (BATCH_BASE_BYTES, 0);
        for frame in batch.segments.iter().flat_map(|segment| &segment.frames) {
            let bound = PEER_FRAME_BYTES + frame.wire_bound().saturating_sub(FRAME_BASE_BYTES);
            output_bytes = output_bytes.saturating_add(bound);
            let nested = matches!(
                frame.payload,
                crate::SharedPayload::Response {
                    outcome: crate::SharedOutcome::Reply(_),
                    ..
                }
            );
            scratch_bytes = scratch_bytes.max(if nested {
                bound.saturating_mul(2)
            } else {
                bound
            });
        }
        // Ignore conservative slack above the hard output limit. A valid
        // frame can only use that much of each of the two staging spans.
        let mut output = zeroed(output_bytes.min(MAX_WIRE_BYTES as u64) as usize)?;
        let scratch_bytes = scratch_bytes.min(2 * MAX_WIRE_BYTES as u64) as usize;
        let mut local = [0; 1024];
        let mut overflow;
        let scratch = RefCell::new(if let Some(scratch) = local.get_mut(..scratch_bytes) {
            scratch
        } else {
            overflow = zeroed(scratch_bytes)?;
            overflow.as_mut_slice()
        });
        let len = encode_projected_to_slice_with(
            &mut output,
            frame(RECEIVE_METHOD_ID, Direction::Request),
            limits,
            |out| {
                let segments = Segments {
                    segments: &batch.segments,
                    context: out.context(),
                    scratch: &scratch,
                };
                out.write(&Projected::empty((batch.version, segments)))
            },
        )?
        .len();
        output.truncate(len);
        Ok(output)
    })
}

fn zeroed(len: usize) -> Result<Vec<u8>, Error> {
    let mut storage = Vec::new();
    storage
        .try_reserve_exact(len)
        .map_err(|_| Error::Allocation)?;
    storage.resize(len, 0);
    Ok(storage)
}

#[derive(Deserialize)]
pub(super) struct BatchRecord<'a> {
    pub version: u32,
    #[serde(borrow)]
    pub segments: Vec<SegmentRecord<'a>>,
}

#[derive(Deserialize)]
pub(super) struct SegmentRecord<'a> {
    pub priority: super::Priority,
    #[serde(borrow)]
    pub frames: Vec<FrameRecord<'a>>,
    #[serde(borrow)]
    pub extensions: Extensions<'a>,
}

#[derive(Deserialize)]
pub(super) struct FrameRecord<'a> {
    pub sequence: u64,
    pub required_reader: u32,
    #[serde(borrow)]
    pub payload: OpaqueOpen<'a>,
    #[serde(borrow)]
    pub extensions: Extensions<'a>,
}

pub(crate) fn decode_receive_batch(input: &[u8]) -> Result<BatchRef<'_>, Error> {
    decode_batch(
        input,
        frame(RECEIVE_METHOD_ID, Direction::Request),
        PAYLOAD_LIMITS,
    )
}

pub(super) fn decode_batch(
    input: &[u8],
    encoding: Encoding,
    limits: Limits,
) -> Result<BatchRef<'_>, Error> {
    scope_block!(cdk_rsx::page_profile::labels::WIRE_DECODE, {
        decode_projected(
            input,
            encoding,
            limits,
            |batch: Projected<'_, BatchRecord<'_>>, context| {
                batch.extensions.visit(context, |_, _| Ok(()))?;
                let batch = batch.core;
                // Each step crosses a sequence field and then its record element.
                let segment_context = context.child().child();
                let frame_context = segment_context.child().child();
                context.admit_allocation::<SegmentRef<'_>>(batch.segments.len())?;
                let mut segments = Vec::new();
                segments
                    .try_reserve_exact(batch.segments.len())
                    .map_err(|_| Error::Allocation)?;
                let mut incompatible = false;
                for segment in batch.segments {
                    segment.extensions.visit(&segment_context, |_, _| Ok(()))?;
                    segment_context.admit_allocation::<FrameRef<'_>>(segment.frames.len())?;
                    let mut frames = Vec::new();
                    frames
                        .try_reserve_exact(segment.frames.len())
                        .map_err(|_| Error::Allocation)?;
                    for frame in segment.frames {
                        frame.extensions.visit(&frame_context, |_, _| Ok(()))?;
                        if let Some(payload) = preserve_incompatible(
                            payload::project(frame.payload, &frame_context.child()),
                            &mut incompatible,
                        )? {
                            frames.push(FrameRef {
                                sequence: frame.sequence,
                                required_reader: frame.required_reader,
                                payload,
                            });
                        }
                    }
                    segments.push(SegmentRef {
                        priority: segment.priority,
                        frames,
                    });
                }
                if incompatible {
                    return Err(Error::Incompatible);
                }
                Ok(BatchRef {
                    version: batch.version,
                    segments,
                })
            },
        )
    })
}

/// Encode an acknowledgement for a Reactor receive request.
pub fn encode_ack(value: &Acknowledgement) -> Result<Vec<u8>, Error> {
    scope_block!(cdk_rsx::page_profile::labels::WIRE_ENCODE, {
        let mut output = [0; ACK_LIMITS.bytes];
        let mut scratch = [0; ACK_LIMITS.bytes];
        let completed = encode_projected_to_slice(
            &mut output,
            frame(RECEIVE_METHOD_ID, Direction::Response),
            // Writing an open case adds projection depth to Serde's depth.
            Limits {
                depth: 10,
                ..ACK_LIMITS
            },
            |context| {
                let context = context.child();
                let extensions = Extensions::empty();
                let open = match value {
                    Acknowledgement::Accepted(prefixes) => {
                        let accepted = (PrefixRecords(prefixes), extensions);
                        OpaqueOpen::write(&context, ACK_ACCEPTED, &accepted, &mut scratch)?
                    }
                    Acknowledgement::Rejected(reason) => {
                        let reason = OpaqueOpen::unit(match reason {
                            Rejection::Unauthorized => 1,
                            Rejection::Version => 2,
                            Rejection::TooLarge => 3,
                        })?;
                        OpaqueOpen::write(
                            &context,
                            ACK_REJECTED,
                            &(reason, extensions),
                            &mut scratch,
                        )?
                    }
                };
                Ok(Projected::new(open, extensions))
            },
        )?;
        own_completed(completed)
    })
}

/// Decode an acknowledgement for a Reactor receive request.
pub fn decode_ack(input: &[u8]) -> Result<Acknowledgement, Error> {
    scope_block!(cdk_rsx::page_profile::labels::WIRE_DECODE, {
        decode_projected(
            input,
            frame(RECEIVE_METHOD_ID, Direction::Response),
            ACK_LIMITS,
            |ack: Projected<'_, OpaqueOpen<'_>>, context| {
                payload::skip_additions(ack.extensions, context)?;
                ack.core
                    .visit(&context.child(), |id, field| match id {
                        ACK_ACCEPTED => field.project(
                            |(prefixes, extensions): (Vec<PrefixRecord<'_>>, Extensions<'_>),
                             context| {
                                payload::skip_additions(extensions, context)?;
                                let prefix_context = context.child().child();
                                context.admit_allocation::<Prefix>(prefixes.len())?;
                                let mut accepted = Vec::new();
                                accepted
                                    .try_reserve_exact(prefixes.len())
                                    .map_err(|_| Error::Allocation)?;
                                for prefix in prefixes {
                                    payload::skip_additions(prefix.extensions, &prefix_context)?;
                                    accepted.push(Prefix {
                                        priority: prefix.priority,
                                        accepted: prefix.accepted,
                                    });
                                }
                                Ok(Acknowledgement::Accepted(accepted))
                            },
                        ),
                        ACK_REJECTED => field.project(
                            |(reason, extensions): (OpaqueOpen<'_>, Extensions<'_>), context| {
                                payload::skip_additions(extensions, context)?;
                                let reason = reason
                                    .visit(&context.child(), |id, field| {
                                        let reason = match id {
                                            1 => Rejection::Unauthorized,
                                            2 => Rejection::Version,
                                            3 => Rejection::TooLarge,
                                            _ => return Err(Error::Incompatible),
                                        };
                                        field.decode::<()>()?;
                                        Ok(reason)
                                    })?
                                    .ok_or(Error::Malformed)?;
                                Ok(Acknowledgement::Rejected(reason))
                            },
                        ),
                        _ => Err(Error::Incompatible),
                    })?
                    .ok_or(Error::Malformed)
            },
        )
    })
}

const ACK_ACCEPTED: u32 = 1;
const ACK_REJECTED: u32 = 2;

struct PrefixRecords<'a>(&'a [Prefix]);

impl Serialize for PrefixRecords<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut output = serializer.serialize_seq(Some(self.0.len()))?;
        for prefix in self.0 {
            output.serialize_element(&(prefix.priority, prefix.accepted, Extensions::empty()))?;
        }
        output.end()
    }
}

#[derive(Deserialize)]
struct PrefixRecord<'a> {
    priority: super::Priority,
    accepted: u64,
    #[serde(borrow)]
    extensions: Extensions<'a>,
}

pub(crate) fn encode_turn_request() -> Result<Vec<u8>, Error> {
    encode_control::<_, MAX_TURN_WIRE_BYTES>(
        &(),
        frame(TURN_METHOD_ID, Direction::Request),
        TURN_LIMITS,
    )
}

pub(crate) fn decode_turn_request(input: &[u8]) -> Result<(), Error> {
    decode_control(
        input,
        frame(TURN_METHOD_ID, Direction::Request),
        TURN_LIMITS,
    )
}

pub(crate) fn encode_turn_reply(value: bool) -> Result<Vec<u8>, Error> {
    encode_control::<_, MAX_TURN_WIRE_BYTES>(
        &value,
        frame(TURN_METHOD_ID, Direction::Response),
        TURN_LIMITS,
    )
}

pub(crate) fn decode_turn_reply(input: &[u8]) -> Result<bool, Error> {
    decode_control(
        input,
        frame(TURN_METHOD_ID, Direction::Response),
        TURN_LIMITS,
    )
}

fn encode_control<T: Serialize, const MAX: usize>(
    value: &T,
    encoding: Encoding,
    limits: Limits,
) -> Result<Vec<u8>, Error> {
    scope_block!(cdk_rsx::page_profile::labels::WIRE_ENCODE, {
        let mut output = [0; MAX];
        let completed = encode_projected_to_slice(&mut output, encoding, limits, |_| {
            Ok(Projected::empty(value))
        })?;
        own_completed(completed)
    })
}

fn own_completed(completed: &[u8]) -> Result<Vec<u8>, Error> {
    let mut output = Vec::new();
    output
        .try_reserve_exact(completed.len())
        .map_err(|_| Error::Allocation)?;
    output.extend_from_slice(completed);
    Ok(output)
}

fn decode_control<'de, T: Deserialize<'de>>(
    input: &'de [u8],
    encoding: Encoding,
    limits: Limits,
) -> Result<T, Error> {
    scope_block!(cdk_rsx::page_profile::labels::WIRE_DECODE, {
        decode_projected(
            input,
            encoding,
            limits,
            |message: Projected<'_, T>, context| {
                message.extensions.visit(context, |_, _| Ok(()))?;
                Ok(message.core)
            },
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wire::{Batch, Frame, Origin, Outcome, Payload, Priority, Segment, WIRE_VERSION};
    use cdk_rsx::Principal;

    #[test]
    fn bounded_control_records_round_trip_with_sparse_blocks() {
        let turn = encode_turn_request().unwrap();
        assert_eq!(&turn[10..], [0, 0]);
        assert_eq!(decode_turn_request(&turn), Ok(()));
        assert_eq!(decode_turn_reply(&turn), Err(Error::Identity));

        let reply = encode_turn_reply(true).unwrap();
        assert_eq!(&reply[10..], [1, 1, 0]);
        assert_eq!(decode_turn_reply(&reply), Ok(true));

        let ack = Acknowledgement::Accepted(
            [
                Priority::Control,
                Priority::Interactive,
                Priority::Maintenance,
            ]
            .into_iter()
            .map(|priority| Prefix {
                priority,
                accepted: u64::MAX,
            })
            .collect(),
        );
        let bytes = encode_ack(&ack).unwrap();
        assert_eq!(bytes.last(), Some(&0));
        assert_eq!(decode_ack(&bytes), Ok(ack));

        let unauthorized = Acknowledgement::Rejected(Rejection::Unauthorized);
        let bytes = encode_ack(&unauthorized).unwrap();
        assert_eq!(
            bytes,
            [
                b'I', b'W', 1, 0x43, 0x54, 0x52, 0, 0, 0, 0, 1, 5, 2, 2, 0, 0
            ]
        );
        assert_eq!(decode_ack(&bytes), Ok(unauthorized));
    }

    #[test]
    fn maximum_body_and_widest_request_fit_the_staging_bound() {
        let encode = |payload| {
            SharedBatch::from(Batch {
                version: WIRE_VERSION,
                segments: vec![Segment {
                    priority: Priority::Interactive,
                    frames: vec![Frame {
                        sequence: u64::MAX,
                        required_reader: u32::MAX,
                        payload,
                    }],
                }],
            })
        };
        let body_len = 1_899_000;
        let reply = encode(Payload::Response {
            id: u64::MAX,
            route: "max-reply".into(),
            outcome: Outcome::Reply(vec![17; body_len]),
        });
        assert!(matches!(
            encode_receive_batch_with_limits(&reply, PAYLOAD_LIMITS),
            Err(Error::Limit(cdk_rsx::wire::LimitKind::Allocation))
        ));
        let reply = encode_receive_batch(&reply).unwrap();
        assert!(reply.len() <= MAX_WIRE_BYTES);
        let decoded = decode_receive_batch(&reply).unwrap();
        let super::super::PayloadRef::Response {
            outcome: super::super::OutcomeRef::Reply(body),
            ..
        } = decoded.segments[0].frames[0].payload
        else {
            panic!("expected the full reply");
        };
        assert_eq!((body.len(), body[0]), (body_len, 17));
        assert!((reply.as_ptr_range()).contains(&body.as_ptr()));

        let request = encode(Payload::Request {
            origin: Origin {
                caller: Principal::from_slice(&[1; 29]),
                issuer: Principal::from_slice(&[2; 29]),
                operation: vec![3; 20_000],
            },
            id: u64::MAX,
            route: "r".repeat(20_000),
            body: vec![19; body_len - 40_000],
            expires_at: Some(u64::MAX),
        });
        let request = encode_receive_batch(&request).unwrap();
        assert!(request.len() <= MAX_WIRE_BYTES);
        let decoded = decode_receive_batch(&request).unwrap();
        let frame = &decoded.segments[0].frames[0];
        let super::super::PayloadRef::Request {
            origin,
            id,
            route,
            body,
            expires_at,
        } = frame.payload
        else {
            panic!("expected the full request");
        };
        assert_eq!(
            (frame.sequence, frame.required_reader),
            (u64::MAX, u32::MAX)
        );
        assert_eq!(id, u64::MAX);
        assert_eq!(expires_at, Some(u64::MAX));
        assert_eq!(
            (origin.caller.as_slice(), origin.issuer.as_slice()),
            (&[1; 29][..], &[2; 29][..])
        );
        assert_eq!(origin.operation.len() + route.len() + body.len(), body_len);
    }

    #[test]
    fn accepted_prefix_additions_are_skipped_and_extent_errors_reject_ack() {
        use cdk_rsx::wire::upstream::evolution::{ExtensionsWriter, encode_projected_into};

        let mut output = Vec::new();
        let mut scratch = [0; 128];
        let mut extension = [0; 16];
        encode_projected_into(
            &mut output,
            frame(RECEIVE_METHOD_ID, Direction::Response),
            Limits {
                depth: 10,
                ..ACK_LIMITS
            },
            |context| {
                let open_context = context.child();
                let prefix_context = open_context.child().child().child().child();
                let mut fields = ExtensionsWriter::new(&mut extension);
                fields.push(&prefix_context, 41, &17u8)?;
                let prefixes = vec![(Priority::Interactive, 27u64, fields.finish())];
                let case = OpaqueOpen::write(
                    &open_context,
                    ACK_ACCEPTED,
                    &(prefixes, Extensions::empty()),
                    &mut scratch,
                )?;
                Ok(Projected::empty(case))
            },
        )
        .unwrap();
        assert_eq!(
            decode_ack(&output),
            Ok(Acknowledgement::Accepted(vec![Prefix {
                priority: Priority::Interactive,
                accepted: 27,
            }]))
        );
        let start = output
            .windows(4)
            .position(|bytes| bytes == [3, 41, 1, 17])
            .unwrap();
        output[start + 2] = 2;
        assert_eq!(decode_ack(&output), Err(Error::Malformed));
    }
}
