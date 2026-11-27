//! Sparse peer records over stock Wire, borrowing retained frames during writes.
use super::{
    ACK_LIMITS, Acknowledgement, BatchRef, MAX_TURN_WIRE_BYTES, PAYLOAD_LIMITS, RECEIVE_METHOD_ID,
    TURN_LIMITS, TURN_METHOD_ID,
};
use crate::{SharedBatch, SharedFrame, SharedSegment};
use cdk_rsx::page_profile::scope_block;
use cdk_rsx::wire::upstream::{
    Direction, Encoding, Error, Limits,
    evolution::{Extensions, decode_projected, encode_projected_into, encode_projected_to_slice},
};
use serde::{Deserialize, Serialize, Serializer, ser::SerializeSeq};

pub(super) const fn frame(method: u64, direction: Direction) -> Encoding {
    Encoding::Frame { method, direction }
}

struct Segments<'a>(&'a [SharedSegment]);
struct Frames<'a>(&'a [SharedFrame]);

impl Serialize for Segments<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut output = serializer.serialize_seq(Some(self.0.len()))?;
        for segment in self.0 {
            output.serialize_element(&(
                segment.priority,
                Frames(&segment.frames),
                Extensions::empty(),
            ))?;
        }
        output.end()
    }
}

impl Serialize for Frames<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut output = serializer.serialize_seq(Some(self.0.len()))?;
        for frame in self.0 {
            output.serialize_element(&(
                frame.sequence,
                frame.required_reader,
                &frame.payload,
                Extensions::empty(),
            ))?;
        }
        output.end()
    }
}

/// Serialize the retained peer frames with additive batch, segment and frame fields.
pub fn encode_receive_batch(batch: &SharedBatch) -> Result<Vec<u8>, Error> {
    scope_block!(cdk_rsx::page_profile::labels::WIRE_ENCODE, {
        let mut output = Vec::new();
        encode_projected_into(
            &mut output,
            frame(RECEIVE_METHOD_ID, Direction::Request),
            PAYLOAD_LIMITS,
            |_| {
                Ok((
                    batch.version,
                    Segments(&batch.segments),
                    Extensions::empty(),
                ))
            },
        )?;
        Ok(output)
    })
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
        decode_projected(input, encoding, limits, |batch: BatchRef<'_>, context| {
            batch.extensions.visit(context, |_, _| Ok(()))?;
            // Each step crosses a sequence field and then its record element.
            let segment_context = context.child().child();
            let frame_context = segment_context.child().child();
            for segment in &batch.segments {
                segment.extensions.visit(&segment_context, |_, _| Ok(()))?;
                for frame in &segment.frames {
                    frame.extensions.visit(&frame_context, |_, _| Ok(()))?;
                }
            }
            Ok(batch)
        })
    })
}

/// Encode an acknowledgement for a Reactor receive request.
pub fn encode_ack(value: &Acknowledgement) -> Result<Vec<u8>, Error> {
    encode_control::<_, { ACK_LIMITS.bytes }>(
        value,
        frame(RECEIVE_METHOD_ID, Direction::Response),
        ACK_LIMITS,
    )
}

/// Decode an acknowledgement for a Reactor receive request.
pub fn decode_ack(input: &[u8]) -> Result<Acknowledgement, Error> {
    decode_control(
        input,
        frame(RECEIVE_METHOD_ID, Direction::Response),
        ACK_LIMITS,
    )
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
            Ok((value, Extensions::empty()))
        })?;
        let mut bytes = Vec::new();
        bytes
            .try_reserve_exact(completed.len())
            .map_err(|_| Error::Allocation)?;
        bytes.extend_from_slice(completed);
        Ok(bytes)
    })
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
            |(value, extensions): (T, Extensions<'_>), context| {
                extensions.visit(context, |_, _| Ok(()))?;
                Ok(value)
            },
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wire::{Prefix, Priority};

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
    }
}
