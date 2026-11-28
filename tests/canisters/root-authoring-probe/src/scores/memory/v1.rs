use cdk_rsx_collections::nyxus::Map;
use cdk_rsx_engine_nyxus::NyxusData;
use cdk_rsx_memory_abi::Tagged;

#[repr(C, u8)]
#[derive(NyxusData, Tagged)]
pub(in crate::scores) enum LastScoreKey {
    Unset = 0,
    Recorded(u64) = 1,
}

#[derive(NyxusData)]
pub struct Data {
    pub(in crate::scores) values: Map<u64, u64>,
    pub(in crate::scores) last_score_key: LastScoreKey,
}
#[cdk_rsx_store::memory(owner = crate::scores)]
pub struct Memory;
