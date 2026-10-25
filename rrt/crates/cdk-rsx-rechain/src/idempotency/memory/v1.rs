//! Complete first-version participant replay index; values are inline data.
use cdk_rsx_collections::nyxus::{Map, NyxusData, Set};
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, NyxusData)]
pub struct ExpiryKey {
    pub(in crate::idempotency) until: u64,
    pub(in crate::idempotency) identity: [u8; 32],
}
#[repr(C)]
#[derive(Clone, Copy, NyxusData)]
pub struct Record {
    pub(in crate::idempotency) block: u64,
    pub(in crate::idempotency) until: u64,
}
#[repr(C)]
#[derive(NyxusData)]
pub struct Data {
    pub(in crate::idempotency) chain: u8,
    pub(in crate::idempotency) max_records: u64,
    pub(in crate::idempotency) records: Map<[u8; 32], Record>,
    pub(in crate::idempotency) expiration: Set<ExpiryKey>,
}
#[cdk_rsx_store::memory(owner = crate::idempotency::memory, sources = [include_str!("../identity.rs")])]
pub struct Memory;
