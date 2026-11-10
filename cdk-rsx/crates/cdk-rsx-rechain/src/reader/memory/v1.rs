//! Complete source/genesis/interpretation-bound replay cursor. Read requests
//! are transient and never authorize skipping unavailable private records.
use cdk_rsx::Principal;
use cdk_rsx_collections::nyxus::{NyxusData, String, Vec};
#[repr(C)]
#[derive(NyxusData)]
pub struct Redirect {
    pub(in crate::reader) principal: Principal,
    pub(in crate::reader) method: String,
    pub(in crate::reader) start: u64,
    pub(in crate::reader) length: u64,
    pub(in crate::reader) depth: u8,
}
#[repr(C)]
#[derive(NyxusData)]
pub struct Data {
    pub(in crate::reader) source: Principal,
    pub(in crate::reader) genesis: [u8; 32],
    pub(in crate::reader) contract: Vec<u8>,
    pub(in crate::reader) chain: u8,
    pub(in crate::reader) initialized: bool,
    pub(in crate::reader) next: u64,
    pub(in crate::reader) has_hash: bool,
    pub(in crate::reader) hash: [u8; 32],
    pub(in crate::reader) generation: u64,
    pub(in crate::reader) redirects: Vec<Redirect>,
}
#[cdk_rsx_store::memory(owner = crate::reader::memory,
    sources = [include_str!("../../block.rs"), include_str!("../../settings.rs")],
    dependencies = [cdk_rsx::wire::WIRE_POLICY])]
pub struct Memory;
