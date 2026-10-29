use cdk_rsx_collections::nyxus::{Map, NyxusData, Vec};
#[repr(C)]
#[derive(NyxusData)]
pub struct Data {
    pub(in crate::heap) values: Map<u64, Vec<u8>>,
}
#[cdk_rsx_store::memory(owner = crate::heap)]
pub struct Memory;
