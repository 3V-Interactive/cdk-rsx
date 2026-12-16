use cdk_rsx_engine_nyxus::NyxusData;

#[repr(C)]
#[derive(NyxusData, Clone, Copy, PartialEq, Eq)]
pub struct Data {
    pub(in crate::notices) last_number: u64,
}

#[cdk_rsx_store::memory(owner = crate::notices)]
pub struct Memory;
