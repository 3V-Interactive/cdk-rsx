use cdk_rsx_collections::nyxus::{Map, NyxusData};
#[repr(C)]
#[derive(NyxusData)]
pub struct Data {
    pub(in crate::sentinels) values: Map<u64, u64>,
}
#[cdk_rsx_store::memory(owner = crate::sentinels)]
pub struct Memory;
