use cdk_rsx_collections::nyxus::NyxusData;
#[repr(C)]
#[derive(NyxusData)]
pub struct Data {
    pub(in crate::ledger::nested::totals) value: u64,
}

#[cdk_rsx_store::memory(owner = crate::ledger::nested::totals)]
pub struct Memory;
