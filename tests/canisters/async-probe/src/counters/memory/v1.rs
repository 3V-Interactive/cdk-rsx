//! The complete saved counters contract, independent of endpoint DTOs.
use cdk_rsx_collections::nyxus::NyxusData;
#[repr(C)]
#[derive(NyxusData)]
pub struct Data {
    pub(in crate::counters) started: u64,
    pub(in crate::counters) completed: u64,
    pub(in crate::counters) rejected: u64,
    pub(in crate::counters) value: u64,
    pub(in crate::counters) grantee: cdk_rsx::Principal,
    pub(in crate::counters) grant_epoch: u64,
    pub(in crate::counters) guarded_value: u64,
}
#[cdk_rsx_store::memory(owner = crate::counters)]
pub struct Memory;
