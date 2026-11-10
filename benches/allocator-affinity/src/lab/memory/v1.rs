use cdk_rsx_collections::nyxus::{Map, NyxusData, Vec};
#[repr(C)]
#[derive(NyxusData)]
pub struct Data {
    pub(in crate::lab) hot: Map<u64, Vec<u64>>,
    pub(in crate::lab) cold: Map<u64, Vec<u64>>,
    pub(in crate::lab) revision: u64,
}
#[cdk_rsx_store::memory(owner = crate::lab, sources = [include_str!("../mod.rs")])]
pub struct Memory;
