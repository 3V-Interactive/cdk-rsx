//! Complete persisted reducer-owned business data. No executable callbacks.
use cdk_rsx::Principal;
use cdk_rsx_collections::nyxus::NyxusData;
#[repr(C)]
#[derive(NyxusData)]
pub struct Data {
    pub(in crate::ledger) owner: Principal,
    pub(in crate::ledger) counts: [u64; 5],
    pub(in crate::ledger) total: u64,
    pub(in crate::ledger) has_last_caller: bool,
    pub(in crate::ledger) last_caller: Principal,
}

#[cdk_rsx_store::memory(owner = crate::ledger)]
pub struct Memory;
