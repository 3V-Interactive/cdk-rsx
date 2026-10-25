//! Complete persisted settings contract; parents see only Memory.
use cdk_rsx_collections::nyxus::NyxusData;
#[repr(C)]
#[derive(NyxusData)]
pub struct Data {
    pub(in crate::settings) tax: u32,
}

#[cdk_rsx_store::memory(owner = crate::settings)]
pub struct Memory;
