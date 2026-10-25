//! Actual wasm64 IC migration qualification; no core SDK changes.
pub mod catalog;
pub mod root;
use candid::CandidType;
use serde::{Deserialize, Serialize};
pub const REVISION: u32 = if cfg!(feature = "revision-two") { 2 } else { 1 };
#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize, Serialize)]
pub struct Info { pub revision: u32, pub startup_instructions: u64, pub scalar_len: u64, pub changed_len: u64, pub kept_len: u64, pub changed_id: Vec<u8>, pub kept_id: Vec<u8> }
#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize, Serialize)]
pub struct Verified { pub entries: u64, pub payload_bytes: u64, pub value_sum: u64, pub byte_sum: u64 }
#[cdk_rsx::update]
fn seed(kind: u8, start: u64, count: u64) { root::with(|c| c.seed(kind, start, count)); }
#[cdk_rsx::query]
fn info() -> Info { root::read(|c| c.info()) }
#[cdk_rsx::update]
fn observe() -> Info { root::read(|c| c.info()) }
#[cdk_rsx::query]
fn verify(kind: u8, start: u64, count: u64) -> Verified { root::read(|c| c.verify(kind, start, count)) }
#[cdk_rsx::query]
fn scalar_read(key: u64) -> Vec<u64> {
    let before = cdk_rsx::api::instruction_counter();
    let value = root::read(|c| c.scalar(key));
    vec![cdk_rsx::api::instruction_counter() - before, u64::from(value.is_some()), value.unwrap_or(0)]
}
#[cdk_rsx::query]
fn scalar_scan(start: u64, count: u64) -> Vec<u64> {
    let before = cdk_rsx::api::instruction_counter();
    let (seen, sum) = root::read(|c| c.scalar_scan(start, count));
    vec![cdk_rsx::api::instruction_counter() - before, seen, sum]
}
#[cdk_rsx::update]
fn scalar_write(remove: bool, key: u64, value: u64) -> u64 {
    let before = cdk_rsx::api::instruction_counter();
    root::with(|c| c.scalar_write(remove, key, value));
    cdk_rsx::api::instruction_counter() - before
}
#[cdk_rsx::query]
fn stats() -> Vec<u64> {
    let (s,r,t) = cdk_rsx::storage_statistics().unwrap();
    vec![s.live_resources,s.retired_resources,s.allocated_blocks,s.allocated_bytes,
        r.physical_bytes,r.logical_bytes,t.physical_bytes,t.logical_bytes,
        s.descriptor_pages,s.group_reserved_bytes,s.private_slots,s.private_slot_bytes,s.pool_reserved_bytes]
}
