//! Workflow-owned immutable heap payloads; exact remote requests belong to Takt tasks.
use cdk_rsx::Principal;
use hrrt_common::PayloadSize;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub caller: Principal,
    pub run: u64,
    pub job: u64,
    pub left: Principal,
    pub right: Principal,
    pub child: Principal,
    pub units: u64,
    pub wake_at: u64,
    pub created_at: u64,
    pub expires_at: u64,
    pub topic: Vec<u8>,
    pub blocks: Vec<u64>,
    pub observations: u64,
    pub observed_total: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Branch {
    pub request: Request,
    pub target: Principal,
    pub slot: u64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reply {
    pub total: u64,
    pub caller: Principal,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Rejected,
    Unavailable,
    Transport,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Progress {
    Request(Request),
    Branch(Branch),
    Reply(Reply),
}
#[allow(non_snake_case)]
pub mod Mem {
    pub use super::{Branch, Error, Progress, Reply, Request};
}

// Logical admission sizes preserve the source record/variant framing without encoding.
impl PayloadSize for Request {
    fn payload_bytes(&self) -> usize {
        124usize
            .saturating_add(30)
            .saturating_add(8)
            .saturating_add(8)
            .saturating_add(30)
            .saturating_add(30)
            .saturating_add(30)
            .saturating_add(8)
            .saturating_add(8)
            .saturating_add(8)
            .saturating_add(8)
            .saturating_add(self.topic.len())
            .saturating_add(4usize.saturating_add(self.blocks.len().saturating_mul(12)))
            .saturating_add(8)
            .saturating_add(8)
    }
}
impl PayloadSize for Branch {
    fn payload_bytes(&self) -> usize {
        36usize
            .saturating_add(self.request.payload_bytes())
            .saturating_add(30)
            .saturating_add(8)
    }
}
impl PayloadSize for Reply {
    fn payload_bytes(&self) -> usize {
        28usize.saturating_add(8).saturating_add(30)
    }
}
impl PayloadSize for Error {
    const FIXED_BYTES: Option<usize> = Some(16);
    fn payload_bytes(&self) -> usize {
        16
    }
}
impl PayloadSize for Progress {
    fn payload_bytes(&self) -> usize {
        match self {
            Self::Request(v) => 16usize.saturating_add(v.payload_bytes()),
            Self::Branch(v) => 16usize.saturating_add(v.payload_bytes()),
            Self::Reply(v) => 16usize.saturating_add(v.payload_bytes()),
        }
    }
}
