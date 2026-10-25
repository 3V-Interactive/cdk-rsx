//! Internal Wire DTOs; heap frames retain exact immutable payloads.
use crate::{Address, CompletionKind};
use cdk_rsx::Principal;
use serde::{Deserialize, Serialize};

mod borrowed;
pub use borrowed::BatchRef;
pub(crate) use borrowed::{FrameRef, OutcomeRef, PayloadRef};

pub const WIRE_VERSION: u32 = 1;
pub const RECEIVE_METHOD_ID: u64 = 0x52544301;
pub const TURN_METHOD_ID: u64 = 0x52544302;
pub const MAX_WIRE_BYTES: usize = 2_000_000;
pub const MAX_TURN_WIRE_BYTES: usize = 64;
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

/// Serialize immutable byte owners without a per-byte sequence traversal.
pub(crate) fn serialize_bytes<T: AsRef<[u8]> + ?Sized, S: serde::Serializer>(
    value: &T,
    serializer: S,
) -> core::result::Result<S::Ok, S::Error> {
    serializer.serialize_bytes(value.as_ref())
}

#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    cdk_rsx::WireType,
    Serialize,
    serde::Deserialize,
)]
pub enum Priority {
    Control,
    Interactive,
    Maintenance,
}
impl Priority {
    pub const ALL: [Self; 3] = [Self::Control, Self::Interactive, Self::Maintenance];
    pub const fn rank(self) -> usize {
        self as usize
    }
}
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
    pub origin: Origin,
    pub required_reader: u32,
    pub payload: Payload,
}
impl Frame {
    pub fn wire_bound(&self) -> u64 {
        frame_bound(&self.origin, &self.payload)
    }
}
pub fn frame_bound(origin: &Origin, payload: &Payload) -> u64 {
    let size = match payload {
        Payload::Request { route, body, .. } | Payload::Notify { route, body } => {
            route.len() + body.len()
        }
        Payload::Response { route, outcome, .. } => {
            route.len()
                + match outcome {
                    Outcome::Reply(v) => v.len(),
                    Outcome::Expired => 0,
                }
        }
        Payload::Event { body, .. } => body.len(),
    };
    512 + size as u64 + origin.operation.len() as u64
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IncomingKey {
    pub sender: Principal,
    pub priority: Priority,
    pub sequence: u64,
}
impl Ord for IncomingKey {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.sender
            .as_slice()
            .cmp(other.sender.as_slice())
            .then(self.priority.cmp(&other.priority))
            .then(self.sequence.cmp(&other.sequence))
    }
}
impl PartialOrd for IncomingKey {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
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
