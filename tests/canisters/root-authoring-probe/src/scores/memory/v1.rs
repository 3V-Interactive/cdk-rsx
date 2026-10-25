use cdk_rsx_collections::nyxus::{Map, NyxusData};
#[derive(NyxusData)]
pub struct Data {
    pub(in crate::scores) values: Map<u64, u64>,
}
#[cdk_rsx_store::memory(owner = crate::scores)]
pub struct Memory;
