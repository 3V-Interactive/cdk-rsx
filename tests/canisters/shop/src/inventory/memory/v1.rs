//! Complete persisted inventory contract; parents see only Memory.
use cdk_rsx_collections::nyxus::{Map, NyxusData};
#[repr(C)]
#[derive(Clone, Copy, NyxusData)]
pub(in crate::inventory) struct Item {
    pub price: u64,
    pub stock: u32,
}
#[repr(C)]
#[derive(NyxusData)]
pub struct Data {
    pub(in crate::inventory) items: Map<u64, Item>,
}

#[cdk_rsx_store::memory(owner = crate::inventory)]
pub struct Memory;
