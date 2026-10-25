//! Complete persisted benchmark controls, including retry evidence and counters.
use cdk_rsx_common::hylix::{HylixValue, Vec};
#[repr(C)]
#[derive(Default, HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct Faults {
    pub(in crate::config) remaining: u8,
    pub(in crate::config) has_rejected: bool,
    pub(in crate::config) rejected: Vec<u8>,
    pub(in crate::config) mismatch: bool,
}
#[repr(C)]
#[derive(Default, HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct Data {
    pub(in crate::config) endpoint_telemetry: bool,
    pub(in crate::config) faults: Faults,
    pub(in crate::config) counters: (u64, u64),
}

#[cdk_rsx_store::memory(owner = crate::config, hylix, dependencies = [cdk_rsx_common::hylix::CARRIER_POLICY])]
pub struct Memory;
