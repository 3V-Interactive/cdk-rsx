use cdk_rsx_collections::nyxus::{NyxusData, Vec};

#[repr(C)]
#[derive(NyxusData)]
pub struct Data {
    // Length stays zero. Capacity owns the sparse run; only the two initialized
    // sentinel windows are read through the owner's bounded raw-pointer helpers.
    pub(in crate::probe) bytes: Vec<u8>,
    pub(in crate::probe) seed: u8,
    pub(in crate::probe) revision: u64,
}

#[cdk_rsx_store::memory(owner = crate::probe, sources = [include_str!("../mod.rs")])]
pub struct Memory;
