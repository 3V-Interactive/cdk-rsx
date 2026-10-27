//! Complete immutable archive representation. Capacity is frozen per archive.
use cdk_rsx::Principal;
use cdk_rsx_common::hylix::{Map, HylixValue, Vec, SharedSlice};

#[repr(C)]
#[derive(HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct StoredBlock {
    pub(in crate::archive) payload: SharedSlice<u8>,
    pub(in crate::archive) has_parent: bool,
    pub(in crate::archive) parent: [u8; 32],
}
#[repr(C)]
#[derive(HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct ChainState {
    pub(in crate::archive) first: u64,
    pub(in crate::archive) blocks: Vec<StoredBlock>,
}
#[repr(C)]
#[derive(HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct Data {
    pub(in crate::archive) source: Principal,
    pub(in crate::archive) max_records: u64,
    pub(in crate::archive) max_bytes: u64,
    pub(in crate::archive) max_payload_bytes: u32,
    pub(in crate::archive) total_records: u64,
    pub(in crate::archive) total_bytes: u64,
    pub(in crate::archive) chains: Map<u8, ChainState>,
}
#[cdk_rsx_store::memory(owner = crate::archive::memory, sources = [include_str!("../../block.rs")], hylix, dependencies = [cdk_rsx_common::hylix::CARRIER_POLICY])]
pub struct Memory;
