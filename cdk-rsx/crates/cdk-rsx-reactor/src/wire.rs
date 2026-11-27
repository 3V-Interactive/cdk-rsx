//! Internal Wire DTOs; heap frames retain exact immutable payloads.
pub use crate::transport::memory::v1::{IncomingKey, Priority};
use crate::{Address, CompletionKind};
use cdk_rsx::Principal;
use serde::{Deserialize, Serialize};

#[cfg(not(feature = "tripwire"))]
mod borrowed;
#[cfg(not(feature = "tripwire"))]
mod payload;
#[cfg(not(feature = "tripwire"))]
pub(crate) mod peer;
#[cfg(feature = "tripwire")]
use crate::transport::tripwire as borrowed;
pub use borrowed::BatchRef;
pub(crate) use borrowed::{FrameRef, OutcomeRef, PayloadRef};
#[cfg(not(feature = "tripwire"))]
pub use peer::{decode_ack, encode_ack, encode_receive_batch};

pub const WIRE_VERSION: u32 = 1;
pub const RECEIVE_METHOD_ID: u64 = 0x52544301;
pub const TURN_METHOD_ID: u64 = 0x52544302;
pub const MAX_WIRE_BYTES: usize = 2_000_000;
pub const MAX_TURN_WIRE_BYTES: usize = 64;
pub(crate) const FRAME_BASE_BYTES: u64 = 512;
pub const PAYLOAD_LIMITS: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: MAX_WIRE_BYTES,
    allocation: 66_000_000,
    nodes: 2_000_000,
    depth: 128,
};
pub const TURN_LIMITS: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: MAX_TURN_WIRE_BYTES,
    allocation: 1024,
    nodes: 16,
    depth: 4,
};
pub const ACK_LIMITS: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 1024,
    allocation: 32_768,
    nodes: 128,
    depth: 8,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkPriority {
    Interactive,
    Maintenance,
}
impl From<WorkPriority> for Priority {
    fn from(p: WorkPriority) -> Self {
        match p {
            WorkPriority::Interactive => Self::Interactive,
            WorkPriority::Maintenance => Self::Maintenance,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Origin {
    pub caller: Principal,
    pub issuer: Principal,
    #[serde(with = "cdk_rsx::wire::bytes")]
    pub operation: Vec<u8>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Reply(#[serde(with = "cdk_rsx::wire::bytes")] Vec<u8>),
    Expired,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Payload {
    Request {
        origin: Origin,
        id: u64,
        route: String,
        #[serde(with = "cdk_rsx::wire::bytes")]
        body: Vec<u8>,
        expires_at: Option<u64>,
    },
    Response {
        id: u64,
        route: String,
        outcome: Outcome,
    },
    Notify {
        origin: Origin,
        route: String,
        #[serde(with = "cdk_rsx::wire::bytes")]
        body: Vec<u8>,
    },
    Event {
        id: u64,
        #[serde(with = "cdk_rsx::wire::bytes")]
        body: Vec<u8>,
    },
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Frame {
    pub sequence: u64,
    pub required_reader: u32,
    pub payload: Payload,
}
impl Frame {
    pub fn wire_bound(&self) -> u64 {
        frame_bound(&self.payload)
    }
}
pub fn frame_bound(payload: &Payload) -> u64 {
    let size = match payload {
        Payload::Request {
            origin,
            route,
            body,
            ..
        }
        | Payload::Notify {
            origin,
            route,
            body,
        } => origin.operation.len() + route.len() + body.len(),
        Payload::Response { route, outcome, .. } => {
            route.len()
                + match outcome {
                    Outcome::Reply(v) => v.len(),
                    Outcome::Expired => 0,
                }
        }
        Payload::Event { body, .. } => body.len(),
    };
    FRAME_BASE_BYTES + size as u64
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Segment {
    pub priority: Priority,
    pub frames: Vec<Frame>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Batch {
    pub version: u32,
    pub segments: Vec<Segment>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Prefix {
    pub priority: Priority,
    pub accepted: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rejection {
    Unauthorized,
    Version,
    TooLarge,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Acknowledgement {
    Accepted(Vec<Prefix>),
    Rejected(Rejection),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SendError {
    UnknownPeer,
    TooLarge,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    pub peer: Principal,
    pub origin: Origin,
    pub priority: Priority,
    pub request: Option<Address>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decision<T> {
    Reply(T),
    Later,
    Blocked,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InboxEntry {
    pub key: IncomingKey,
    pub blocked: bool,
    pub waiting_for_upgrade: Option<u32>,
    pub due: Option<u64>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InboxPage {
    pub entries: Vec<InboxEntry>,
    pub next: Option<IncomingKey>,
}
// Address is shared by local completions and network contexts.
const _: Option<CompletionKind> = None;
