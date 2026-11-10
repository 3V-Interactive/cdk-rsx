#[repr(C)]
#[derive(cdk_rsx_store::NyxusData)]
pub struct Data {
    pub(in crate::orders) owner: cdk_rsx::Principal,
    pub(in crate::orders) revision: u64,
    pub(in crate::orders) units: u64,
    pub(in crate::orders) total: u64,
    pub(in crate::orders) digest: u64,
}
#[cdk_rsx_store::memory(owner = crate::orders, sources = [include_str!("../mod.rs")])]
pub struct Memory;
