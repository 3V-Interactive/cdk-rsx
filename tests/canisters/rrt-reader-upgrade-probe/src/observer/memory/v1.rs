//! Complete fixture observer state; unchanged between the two reader images.
use cdk_rsx_collections::nyxus::{NyxusData, Vec};

#[repr(C)]
#[derive(NyxusData, Default)]
pub struct Data {
    pub(in crate::observer) deliveries: u64,
    pub(in crate::observer) body: Vec<u8>,
    pub(in crate::observer) operation: Vec<u8>,
    pub(in crate::observer) packet: Vec<u8>,
    pub(in crate::observer) promoted: u64,
    pub(in crate::observer) trap_restore: bool,
}
#[cdk_rsx_store::memory(owner = crate::observer)]
pub struct Memory;
