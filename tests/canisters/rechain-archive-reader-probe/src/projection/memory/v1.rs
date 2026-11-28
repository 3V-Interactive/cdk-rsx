use cdk_rsx_collections::nyxus::{NyxusData, Vec};

#[repr(C)]
#[derive(NyxusData, Default)]
pub struct Data {
    pub(in crate::projection) rows: Vec<u64>,
}

#[cdk_rsx_store::memory(owner = crate::projection, sources = [include_str!("../mod.rs")])]
pub struct Memory;
