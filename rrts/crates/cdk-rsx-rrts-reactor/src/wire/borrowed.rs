//! Transient views of one receive argument. Nothing here owns payload storage.
use super::{Batch, Frame, Outcome, Payload, Priority};
use cdk_rsx::Principal;
use serde::{Deserialize, Serialize};

/// A bounded decoded receive packet. Borrowed fields remain valid only while
/// the caller owns its argument buffer. Queues store copied immutable owners.
#[derive(Debug, Serialize, Deserialize)]
pub struct BatchRef<'a> {
    pub(crate) version: u32,
    #[serde(borrow)]
    pub(crate) segments: Vec<SegmentRef<'a>>,
}
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct SegmentRef<'a> {
    pub priority: Priority,
    #[serde(borrow)]
    pub frames: Vec<FrameRef<'a>>,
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
    #[serde(borrow)]
    pub origin: OriginRef<'a>,
    pub required_reader: u32,
    #[serde(borrow)]
    pub payload: PayloadRef<'a>,
}
impl FrameRef<'_> {
    pub fn wire_bound(&self) -> u64 {
        let size = match self.payload {
            PayloadRef::Request { route, body, .. } | PayloadRef::Notify { route, body } => {
                route.len() + body.len()
            }
            PayloadRef::Response { route, outcome, .. } => {
                route.len()
                    + match outcome {
                        OutcomeRef::Reply(b) => b.len(),
                        OutcomeRef::Expired => 0,
                    }
            }
            PayloadRef::Event { body, .. } => body.len(),
        };
        512 + size as u64 + self.origin.operation.len() as u64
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
                id,
                route,
                body,
                expires_at,
            } => PayloadRef::Request {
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
            Payload::Notify { route, body } => PayloadRef::Notify { route, body },
            Payload::Event { id, body } => PayloadRef::Event { id: *id, body },
        };
        Self {
            sequence: frame.sequence,
            origin: OriginRef {
                caller: frame.origin.caller,
                issuer: frame.origin.issuer,
                operation: &frame.origin.operation,
            },
            required_reader: frame.required_reader,
            payload,
        }
    }
}

#[cfg(test)]
#[path="borrowed_tests.rs"]
mod tests;
