//! Complete persisted scores contract. Other owners receive only Memory.
use cdk_rsx_collections::nyxus::{Map, NyxusData};
#[repr(C)]
#[derive(NyxusData)]
pub struct Data {
    pub(in crate::scores) scores: Map<u64, u32>,
}
#[cdk_rsx_store::memory(owner = crate::scores)]
pub struct Memory;
