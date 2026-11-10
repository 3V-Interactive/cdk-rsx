use cdk_rsx_collections::hylix::{Map, Set, Vec};
#[derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue)]
pub struct Data {
    pub(in crate::tables::baseline) map: Map<u64, u64>,
    pub(in crate::tables::baseline) values: Vec<u64>,
    pub(in crate::tables::baseline) set: Set<u64>,
}
#[cdk_rsx_store::memory(owner = crate::tables::baseline, hylix)]
pub struct Memory;
