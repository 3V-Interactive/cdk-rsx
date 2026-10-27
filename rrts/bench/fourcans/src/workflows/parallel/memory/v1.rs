//! Complete immutable workflow payload/error contract for this first memory version.
use cdk_rsx::Principal;
use cdk_rsx_common::PayloadSize;
use std::vec::Vec;
#[repr(C)]
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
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
}
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Kind {
    Open = 0,
    Reserve = 1,
    Deliver = 2,
    Close = 3,
    Audit = 4,
}

#[repr(C)]
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Branch {
    pub request: Request,
    pub target: Principal,
    pub kind: Kind,
}
#[repr(C)]
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Reply {
    pub block: u64,
    pub caller: Principal,
}

#[repr(u8)]
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Error {
    Rejected = 0,
    Unavailable = 1,
    Transport = 2,
}
#[repr(C, u8)]
#[derive(
    Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, cdk_rsx_takt::Progress,
)]
pub enum Progress {
    Request(Request) = 0,
    Branch(Branch) = 1,
    Reply(Reply) = 2,
}

// Logical admission sizes preserve the source record/variant framing without encoding.
impl PayloadSize for Request {
    fn payload_bytes(&self) -> usize {
        108usize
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
    }
}
impl PayloadSize for Branch {
    fn payload_bytes(&self) -> usize {
        36usize
            .saturating_add(self.request.payload_bytes())
            .saturating_add(30)
            .saturating_add(self.kind.payload_bytes())
    }
}
impl PayloadSize for Reply {
    fn payload_bytes(&self) -> usize {
        28usize.saturating_add(8).saturating_add(30)
    }
}
impl PayloadSize for Kind {
    const FIXED_BYTES: Option<usize> = Some(16);
    fn payload_bytes(&self) -> usize {
        16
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

pub type Memory = cdk_rsx_takt::memory::v1::Workflow<Progress, Error>;
unsafe impl cdk_rsx_takt::memory::PayloadContract for Progress {
    const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
        "fourcans/workflows/parallel/memory/v1/progress",
        &[include_str!("v1.rs")],
    );
}
unsafe impl cdk_rsx_takt::memory::PayloadContract for Error {
    const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
        "fourcans/workflows/parallel/memory/v1/error",
        &[include_str!("v1.rs")],
    );
}
