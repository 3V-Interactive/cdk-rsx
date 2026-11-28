use cdk_rsx_collections::nyxus::{NyxusData, Vec};

#[repr(C)]
#[derive(Clone, Copy, NyxusData)]
pub struct Entry {
    pub(in crate::projection) index: u64,
    pub(in crate::projection) kind: u8,
    pub(in crate::projection) value: u64,
}

#[repr(C)]
#[derive(NyxusData, Default)]
pub struct Data {
    pub(in crate::projection) rows: Vec<Entry>,
}

#[cdk_rsx_store::memory(owner = crate::projection, sources = [include_str!("../mod.rs")])]
pub struct Memory;
