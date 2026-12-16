use cdk_rsx_engine_nyxus::NyxusData;
#[repr(C)]
#[derive(NyxusData)]
pub struct Data {
    pub(in crate::notices::totals) count: u64,
    pub(in crate::notices::totals) compact: bool,
}
#[cdk_rsx_store::memory(owner = crate::notices::totals)]
pub struct Memory;
