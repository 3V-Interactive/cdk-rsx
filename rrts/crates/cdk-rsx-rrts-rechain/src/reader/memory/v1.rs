//! Complete source-bound replay cursor. Requests and replies are transient:
//! history reads have no remote business effect and restart from this cursor.
use cdk_rsx::Principal;
use cdk_rsx_common::hylix::{HylixValue, String, Vec};

#[repr(C)]
#[derive(HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct Redirect {
    pub(in crate::reader) principal: Principal,
    pub(in crate::reader) method: String,
    pub(in crate::reader) start: u64,
    pub(in crate::reader) length: u64,
    pub(in crate::reader) depth: u8,
}

#[repr(C)]
#[derive(HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct Data {
    pub(in crate::reader) source: Principal,
    pub(in crate::reader) chain: u8,
    pub(in crate::reader) initialized: bool,
    pub(in crate::reader) next: u64,
    pub(in crate::reader) has_hash: bool,
    pub(in crate::reader) hash: [u8; 32],
    pub(in crate::reader) generation: u64,
    pub(in crate::reader) redirects: Vec<Redirect>,
}

#[cdk_rsx_store::memory(owner = crate::reader::memory, sources = [include_str!("../../block.rs")], hylix, dependencies = [cdk_rsx_common::hylix::CARRIER_POLICY])]
pub struct Memory;
