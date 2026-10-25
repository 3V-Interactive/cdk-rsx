//! Complete persisted benchmark controls, including retry evidence and counters.
use cdk_rsx_collections::nyxus::{NyxusData, Vec};
#[repr(C)]
#[derive(Default, NyxusData)]
pub struct Faults {
    pub(in crate::config) remaining: u8,
    pub(in crate::config) has_rejected: bool,
    pub(in crate::config) rejected: Vec<u8>,
    pub(in crate::config) mismatch: bool,
}
#[repr(C)]
#[derive(Default, NyxusData)]
pub struct Data {
    pub(in crate::config) endpoint_telemetry: bool,
    pub(in crate::config) faults: Faults,
    pub(in crate::config) counters: (u64, u64),
}

#[cdk_rsx_store::memory(owner = crate::config)]
pub struct Memory;
