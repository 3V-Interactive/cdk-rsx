//! Complete source-bound replay cursor. Requests and replies are transient:
//! history reads have no remote business effect and restart from this cursor.
use cdk_rsx::Principal;
use cdk_rsx_collections::nyxus::NyxusData;

#[repr(C)]
#[derive(NyxusData)]
pub struct Data {
    pub(in crate::reader) source: Principal,
    pub(in crate::reader) chain: u8,
    pub(in crate::reader) initialized: bool,
    pub(in crate::reader) next: u64,
    pub(in crate::reader) has_hash: bool,
    pub(in crate::reader) hash: [u8; 32],
    pub(in crate::reader) generation: u64,
}

#[cdk_rsx_store::memory(owner = crate::reader::memory, sources = [include_str!("../../block.rs")], dependencies = [cdk_rsx::wire::WIRE_POLICY])]
pub struct Memory;
