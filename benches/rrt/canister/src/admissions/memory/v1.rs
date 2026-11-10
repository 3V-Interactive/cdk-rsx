//! Complete admitted receipt, FIFO cursor and result contract.
use cdk_rsx::Principal;
use cdk_rsx_collections::nyxus::{NyxusData, Vec};
#[repr(u8)]
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    cdk_rsx_collections::nyxus::NyxusData,
    cdk_rsx_memory_abi::Tagged,
)]
pub enum Workflow {
    Local = 0,
    Parallel = 1,
    Sequence = 2,
    Scheduled = 3,
    Child = 4,
    Fanout = 5,
    Relay = 6,
}
#[repr(u8)]
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    cdk_rsx_collections::nyxus::NyxusData,
    cdk_rsx_memory_abi::Tagged,
)]
pub enum Problem {
    Busy = 0,
    PayloadTooLarge = 1,
    Missing = 2,
    Pending = 3,
    StaleKey = 4,
    NotBlocked = 5,
    UnsafeRetry = 6,
    InvalidEvent = 7,
    DefinitionChanged = 8,
    PendingCalls = 9,
    PendingAddress = 10,
}
#[repr(C, u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, NyxusData, cdk_rsx_memory_abi::Tagged)]
pub enum Status {
    Pending = 0,
    Started {
        workflow: Workflow,
        execution: u64,
        received_at: u64,
    } = 1,
    Rejected(Problem) = 2,
}
#[repr(C)]
#[derive(Clone, Copy, NyxusData)]
pub struct Entry {
    pub(in crate::admissions) caller: Principal,
    pub(in crate::admissions) left: Principal,
    pub(in crate::admissions) right: Principal,
    pub(in crate::admissions) child: Principal,
    pub(in crate::admissions) run: u64,
    pub(in crate::admissions) job: u64,
    pub(in crate::admissions) units: u64,
    pub(in crate::admissions) received_at: u64,
    pub(in crate::admissions) delay_millis: u64,
    pub(in crate::admissions) workflow: Workflow,
    pub(in crate::admissions) status: Status,
}
#[repr(C)]
#[derive(NyxusData)]
pub struct Data {
    pub(in crate::admissions) owner: Principal,
    pub(in crate::admissions) entries: Vec<Entry>,
    pub(in crate::admissions) next_to_start: usize,
}

#[cdk_rsx_store::memory(owner = crate::admissions)]
pub struct Memory;
