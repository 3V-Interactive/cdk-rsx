//! Complete first-version participant replay index; values are inline data.
use cdk_rsx_common::hylix::{Map, HylixValue, Set};
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct ExpiryKey {
    pub(in crate::idempotency) until: u64,
    pub(in crate::idempotency) identity: [u8; 32],
}
#[repr(C)]
#[derive(Clone, Copy, HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct Record {
    pub(in crate::idempotency) block: u64,
    pub(in crate::idempotency) until: u64,
}
#[repr(C)]
#[derive(HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct Data {
    pub(in crate::idempotency) chain: u8,
    pub(in crate::idempotency) max_records: u64,
    pub(in crate::idempotency) records: Map<[u8; 32], Record>,
    pub(in crate::idempotency) expiration: Set<ExpiryKey>,
}
#[cdk_rsx_store::memory(owner = crate::idempotency::memory, sources = [include_str!("../identity.rs")], hylix, dependencies = [cdk_rsx_common::hylix::CARRIER_POLICY])]
pub struct Memory;
