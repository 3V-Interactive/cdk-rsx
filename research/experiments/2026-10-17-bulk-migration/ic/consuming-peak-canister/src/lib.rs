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
#[cdk_rsx::update]
fn payload_seed(start:u64,count:u64) {root::with(|c|c.payload_seed(start,count));}
#[cdk_rsx::query]
fn payload_verify(start:u64,count:u64) -> Verified {root::read(|c|c.payload_verify(start,count))}
#[cdk_rsx::query]
fn payload_read(key:u64,altered:bool) -> Vec<u64> {
    let before=cdk_rsx::api::instruction_counter();
    let (found,valid)=root::read(|c|c.payload_read(key,altered));
    vec![cdk_rsx::api::instruction_counter()-before,u64::from(found),u64::from(valid)]
}
#[cdk_rsx::query]
fn payload_scan(count:u64) -> Vec<u64> {
    let before=cdk_rsx::api::instruction_counter();
    let (seen,sum)=root::read(|c|c.payload_scan(count));
    vec![cdk_rsx::api::instruction_counter()-before,seen,sum]
}
#[cdk_rsx::update]
fn payload_write(remove:bool,key:u64,altered:bool) -> u64 {
    let before=cdk_rsx::api::instruction_counter();root::with(|c|c.payload_write(remove,key,altered));
    cdk_rsx::api::instruction_counter()-before
}
#[cdk_rsx::update]
fn payload_fill(count:u64) -> u64 {
    let before=cdk_rsx::api::instruction_counter();root::with(|c|c.payload_fill(count));
    cdk_rsx::api::instruction_counter()-before
}
#[cdk_rsx::query]
fn stats() -> Vec<u64> {
    let (s,r,t) = cdk_rsx::storage_statistics().unwrap();
    vec![s.live_resources,s.retired_resources,s.allocated_blocks,s.allocated_bytes,
        r.physical_bytes,r.logical_bytes,t.physical_bytes,t.logical_bytes,
        s.descriptor_pages,s.group_reserved_bytes,s.private_slots,s.private_slot_bytes,s.pool_reserved_bytes]
}

#[cdk_rsx::update]
fn alias_source() {root::with(|c|c.alias_source());}
#[cdk_rsx::query]
fn control()->Vec<u64> {
    #[cfg(target_arch="wasm64")]
    return cdk_rsx::read_store(|store| {
        use cdk_rsx_store::{module::Module,StoreRead};
        let module=cdk_rsx::checked(Module::<root::memory::current::Memory>::open(store));
        cdk_rsx::checked(module.read(store,|read,m| {
            assert_eq!(m.kept_alias.map(|v|v.id()),Some(m.kept.id()));
            #[cfg(feature="revision-two")] let proof=m.proof;
            #[cfg(not(feature="revision-two"))] let proof=[0;4];
            Ok(vec![read.inbound_refs(m.changed.id())?,read.inbound_refs(m.kept.id())?,proof[0],proof[1],proof[2],proof[3]])
        }))
    });
    #[cfg(not(target_arch="wasm64"))] unreachable!();
}

#[cdk_rsx::query]
fn peak()->Vec<u64> {cdk_rsx_store::storage::research::report()}
