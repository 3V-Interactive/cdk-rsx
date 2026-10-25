use cdk_rsx_collections::stable::Map;

#[derive(cdk_rsx_stable::Codec, cdk_rsx_stable::StableValue)]
pub struct Data {
    pub(in crate::ledger) accounts: Map<u64, u64>,
    pub(in crate::ledger) inventory: Map<u64, u64>,
    pub(in crate::ledger) events: Map<u64, u64>,
}

#[cdk_rsx_store::memory(owner = crate::ledger, stable)]
pub struct Memory;
