//! Complete source archive-transfer contract. No transport handles or timers.
use cdk_rsx::Principal;
use cdk_rsx_common::hylix::{Map, HylixValue, SharedSlice, Vec};

#[repr(C)]
#[derive(HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct Destination {
    pub(in crate::archive::coordinator) principal: Principal,
    pub(in crate::archive::coordinator) max_records: u64,
    pub(in crate::archive::coordinator) max_bytes: u64,
    pub(in crate::archive::coordinator) max_payload_bytes: u32,
    pub(in crate::archive::coordinator) records: u64,
    pub(in crate::archive::coordinator) bytes: u64,
    pub(in crate::archive::coordinator) full: bool,
}
#[repr(C)]
#[derive(Clone, Copy, HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct Range {
    pub(in crate::archive::coordinator) destination: u32,
    pub(in crate::archive::coordinator) chain: u8,
    pub(in crate::archive::coordinator) start: u64,
    pub(in crate::archive::coordinator) length: u64,
}
#[repr(C)]
#[derive(HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct Pending {
    pub(in crate::archive::coordinator) destination: u32,
    pub(in crate::archive::coordinator) chain: u8,
    pub(in crate::archive::coordinator) start: u64,
    pub(in crate::archive::coordinator) count: u32,
    pub(in crate::archive::coordinator) first_index: u64,
    pub(in crate::archive::coordinator) chain_records: u64,
    pub(in crate::archive::coordinator) request: SharedSlice<u8>,
}
#[repr(C)]
#[derive(HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct Data {
    pub(in crate::archive::coordinator) source: Principal,
    pub(in crate::archive::coordinator) max_archives: u32,
    pub(in crate::archive::coordinator) max_batch_records: u32,
    pub(in crate::archive::coordinator) destinations: Vec<Destination>,
    pub(in crate::archive::coordinator) ranges: Vec<Range>,
    pub(in crate::archive::coordinator) targets: Map<u8, u64>,
    pub(in crate::archive::coordinator) pending: Option<Pending>,
}
#[cdk_rsx_store::memory(owner = crate::archive::coordinator::memory, sources = [include_str!("../../mod.rs")], hylix, dependencies = [cdk_rsx_common::hylix::CARRIER_POLICY])]
pub struct Memory;
