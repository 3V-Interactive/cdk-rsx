//! Complete immutable archive records and their frozen source/read contracts.
use cdk_rsx::Principal;
use cdk_rsx_collections::nyxus::{Map, NyxusData, Vec};

#[repr(C)]
#[derive(NyxusData)]
pub struct StoredBlock {
    /// Canonical RecordHeader Wire, including original time and frozen policy.
    pub(in crate::archive) header: Vec<u8>,
    pub(in crate::archive) payload: Vec<u8>,
    pub(in crate::archive) opening: [u8; 32],
}
#[repr(C)]
#[derive(NyxusData)]
pub struct ChainState {
    pub(in crate::archive) first: u64,
    pub(in crate::archive) blocks: Vec<StoredBlock>,
}
#[repr(C)]
#[derive(NyxusData)]
pub struct Data {
    pub(in crate::archive) source: Principal,
    pub(in crate::archive) genesis: [u8; 32],
    /// Canonical full RecordContract per admitted chain. Hooks are installed
    /// natively at bind, never supplied by an append/read request.
    pub(in crate::archive) contracts: Map<u8, Vec<u8>>,
    pub(in crate::archive) max_records: u64,
    pub(in crate::archive) max_bytes: u64,
    pub(in crate::archive) max_payload_bytes: u32,
    pub(in crate::archive) total_records: u64,
    pub(in crate::archive) total_bytes: u64,
    pub(in crate::archive) chains: Map<u8, ChainState>,
}
#[cdk_rsx_store::memory(owner = crate::archive::memory,
    sources = [include_str!("../../block.rs"), include_str!("../../settings.rs")],
    dependencies = [cdk_rsx::wire::WIRE_POLICY])]
pub struct Memory;
