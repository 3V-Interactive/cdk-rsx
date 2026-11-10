//! Submitted data/errors are immutable, fully owned and versioned here.
use cdk_rsx::Principal;
use cdk_rsx_collections::nyxus::{NyxusData, SharedSlice, SharedString};
use cdk_rsx_common::PayloadSize;
use cdk_rsx_store::{ChildSlot, Detached, ModuleRef, Scope};
#[repr(transparent)]
#[derive(Clone, Debug, PartialEq, Eq, NyxusData)]
pub struct Error(SharedString);
impl Error {
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}
impl From<&str> for Error {
    fn from(value: &str) -> Self {
        Self(value.into())
    }
}
impl PayloadSize for Error {
    fn payload_bytes(&self) -> usize {
        4usize.saturating_add(self.0.len())
    }
}
#[repr(C)]
#[derive(Clone, Debug, PartialEq, Eq, NyxusData)]
pub struct Request {
    pub caller: Principal,
    pub canister: Principal,
    pub destination: Principal,
    pub direct: bool,
    pub sender: u128,
    pub target: u128,
    pub nonce: u128,
    pub body: SharedSlice<u8>,
    pub timestamp: u64,
    pub sequence: u64,
    pub failure: Error,
}
#[repr(C, u8)]
#[derive(
    Clone, Debug, PartialEq, Eq, NyxusData, cdk_rsx_memory_abi::Tagged, cdk_rsx_takt::Progress,
)]
pub enum Progress {
    Request(Request) = 0,
}
// Preserve the original logical admission framing without encoding: a 12-byte
// record header and eleven 8-byte field frames, three 30-byte principals,
// bool, three u128 IDs, length-prefixed bytes/text and two u64 values.
impl PayloadSize for Request {
    fn payload_bytes(&self) -> usize {
        100usize
            .saturating_add(90)
            .saturating_add(1)
            .saturating_add(48)
            .saturating_add(self.body.as_slice().payload_bytes())
            .saturating_add(16)
            .saturating_add(self.failure.payload_bytes())
    }
}
impl PayloadSize for Progress {
    fn payload_bytes(&self) -> usize {
        let Self::Request(request) = self;
        16usize.saturating_add(request.payload_bytes())
    }
}
unsafe impl cdk_rsx_takt::memory::PayloadContract for Progress {
    const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
        "chat/send/memory/v1/progress",
        &[include_str!("v1.rs")],
    );
}
unsafe impl cdk_rsx_takt::memory::PayloadContract for Error {
    const CONTRACT: [u8; 32] =
        cdk_rsx_memory_abi::semantic_source("chat/send/memory/v1/error", &[include_str!("v1.rs")]);
}
pub type WorkflowMemory = cdk_rsx_takt::memory::v1::Workflow<Progress, Error>;
#[repr(C)]
#[derive(Clone, Copy, NyxusData)]
pub struct State {
    pub(in crate::workflows::send) owner: Principal,
    pub(in crate::workflows::send) canister: Principal,
    pub(in crate::workflows::send) admitted: u64,
    pub(in crate::workflows::send) rejected: u64,
}
cdk_rsx_store::module_children! {pub struct Children{pub(in crate::workflows::send) engine:ChildSlot<WorkflowMemory>,}}
#[cdk_rsx_store::memory(owner = crate::workflows::send, data = State, children = Children)]
pub struct Memory;
pub fn settings(concurrent: u32) -> cdk_rsx_takt::Settings {
    cdk_rsx_takt::Settings {
        max_pending: 20_000,
        max_concurrent: concurrent,
        max_results: 4096,
        ..Default::default()
    }
}
pub fn new<'s>(
    scope: &Scope<'s>,
    owner: Principal,
    canister: Principal,
) -> cdk_rsx_store::Result<Detached<'s, Memory>> {
    let detached = scope.create(
        &KEY,
        State {
            owner,
            canister,
            admitted: 0,
            rejected: 0,
        },
    )?;
    let children = detached.reference().children(scope, &KEY)?;
    children
        .engine
        .attach(scope, WorkflowMemory::create(scope)?)?;
    drop(children);
    Ok(detached)
}
pub fn bind(reference: ModuleRef<Memory>) -> cdk_rsx_store::binding::Memory<Memory> {
    cdk_rsx_store::binding::Memory::bind(reference, &KEY)
}
