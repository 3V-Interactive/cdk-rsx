use cdk_rsx_collections::nyxus::NyxusData;
#[repr(C)]
#[derive(NyxusData)]
pub struct Data {
    pub(in crate::ledger::nested::counts) value: [u64; 5],
}

#[cdk_rsx_store::memory(owner = crate::ledger::nested::counts)]
pub struct Memory;
