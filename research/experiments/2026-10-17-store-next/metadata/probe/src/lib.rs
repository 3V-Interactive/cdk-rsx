//! Matched kernel microbenchmark, deliberately using raw Store capabilities.
//! Raw resources are attached to the typed actor root; this is not an app template.
pub mod kernel;
pub mod root;
use candid::{CandidType, Deserialize};
use cdk_rsx::{query, update};
use cdk_rsx_store::Codec;

#[derive(CandidType, Deserialize, Debug, Clone)]
pub struct Sample { pub instructions: u64, pub parts: Vec<u64>, pub value: u64 }
#[derive(CandidType, Deserialize, Debug, Clone)]
pub struct Setup { pub sample: Sample, pub ids: Vec<Vec<u8>> }

#[update]
fn metadata_setup(boundary: bool) -> Setup {
    let start = cdk_rsx::api::instruction_counter();
    let ids = cdk_rsx::with_store(|s| cdk_rsx::checked(kernel::metadata_setup(s, boundary)));
    let elapsed = cdk_rsx::api::instruction_counter() - start;
    Setup { sample: Sample { instructions: elapsed, parts: vec![], value: ids.len() as u64 }, ids }
}
#[update]
fn metadata_scope(ids: Vec<Vec<u8>>, create: bool) -> Sample {
    let ids = ids.iter().map(|b| cdk_rsx_store::ResourceId::decode(b).unwrap()).collect::<Vec<_>>();
    let start = cdk_rsx::api::instruction_counter();
    let (parts, value) = cdk_rsx::with_store(|s| cdk_rsx::checked(kernel::metadata_scope(s, &ids, create)));
    Sample { instructions: cdk_rsx::api::instruction_counter() - start, parts, value }
}
#[update]
fn map_new(tag: u32, wide_value: bool, stable: bool) -> Vec<u8> {
    cdk_rsx::with_store(|s| cdk_rsx::checked(kernel::map_new(s, tag, wide_value, stable)))
}
#[update]
fn map_fill(id: Vec<u8>, tag: u32, wide_value: bool, start: u64, count: u64) -> Sample {
    let start_ticks = cdk_rsx::api::instruction_counter();
    let value = cdk_rsx::with_store(|s| cdk_rsx::checked(kernel::map_fill(s, &id, tag, wide_value, start, count)));
    Sample { instructions: cdk_rsx::api::instruction_counter() - start_ticks, parts: vec![], value }
}
#[update]
fn map_operation(id: Vec<u8>, tag: u32, wide_value: bool, operation: u32, rank: u64) -> Sample {
    let start = cdk_rsx::api::instruction_counter();
    let value = cdk_rsx::with_store(|s| cdk_rsx::checked(kernel::map_operation(s, &id, tag, wide_value, operation, rank)));
    Sample { instructions: cdk_rsx::api::instruction_counter() - start, parts: vec![], value }
}
#[query]
fn map_query(id: Vec<u8>, tag: u32, wide_value: bool, operation: u32, rank: u64) -> Sample {
    let start = cdk_rsx::api::instruction_counter();
    let value = cdk_rsx::read_store(|s| cdk_rsx::checked(kernel::map_query(s, &id, tag, wide_value, operation, rank)));
    Sample { instructions: cdk_rsx::api::instruction_counter() - start, parts: vec![], value }
}
#[query]
fn memory_snapshot() -> Vec<(String, u64)> {
    let (s, r, t) = cdk_rsx::checked(cdk_rsx::storage_statistics());
    vec![("allocated_bytes".into(), s.allocated_bytes), ("allocated_blocks".into(), s.allocated_blocks),
         ("descriptor_pages".into(), s.descriptor_pages), ("live_resources".into(), s.live_resources),
         ("retained_physical_bytes".into(), r.physical_bytes), ("retained_logical_bytes".into(), r.logical_bytes),
         ("stable_physical_bytes".into(), t.physical_bytes), ("stable_logical_bytes".into(), t.logical_bytes)]
}
