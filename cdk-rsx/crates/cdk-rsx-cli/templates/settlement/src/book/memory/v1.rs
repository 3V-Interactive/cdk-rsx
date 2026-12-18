use cdk_rsx::Principal;
use cdk_rsx_engine_nyxus::NyxusData;

#[repr(C)]
#[derive(Clone, Copy, NyxusData)]
pub struct Data {
    pub(in crate::book) configured: bool,
    pub(in crate::book) is_vault: bool,
    pub(in crate::book) withhold_ack: bool,
    pub(in crate::book) peer: Principal,
    pub(in crate::book) spender: Principal,
    pub(in crate::book) order: u64,
    pub(in crate::book) amount: u64,
    pub(in crate::book) expires: u64,
    pub(in crate::book) withdrawn: u64,
    pub(in crate::book) execution: u64,
    pub(in crate::book) available: u64,
    pub(in crate::book) held: u64,
    pub(in crate::book) settled: u64,
    pub(in crate::book) credited: u64,
}

#[cdk_rsx_store::memory(owner = crate::book)]
pub struct Memory;
