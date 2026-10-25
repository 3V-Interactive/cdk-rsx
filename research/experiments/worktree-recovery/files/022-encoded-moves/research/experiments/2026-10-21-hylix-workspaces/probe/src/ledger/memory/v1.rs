use cdk_rsx_collections::hylix::Map;

#[derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue)]
pub struct Data {
    pub(in crate::ledger) accounts: Map<u64, u64>,
    pub(in crate::ledger) inventory: Map<u64, u64>,
    pub(in crate::ledger) events: Map<u64, u64>,
}

#[cdk_rsx_store::memory(owner = crate::ledger, hylix)]
pub struct Memory;
