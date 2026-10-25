pub mod catalog;
pub mod root;
use candid::CandidType;
use serde::{Deserialize, Serialize};
pub const REVISION: u32 = if cfg!(feature = "revision-two") { 2 } else { 1 };
#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize, Serialize)]
pub struct Info {
    pub revision: u32,
    pub kind: u8,
    pub population: u64,
    pub len: u64,
    pub map_id: Vec<u8>,
    pub shared_id: Vec<u8>,
    pub startup_instructions: u64,
}
#[cdk_rsx::query]
fn info() -> Info {
    root::read(|app| app.info())
}
#[cdk_rsx::update]
fn seed(from: u64, count: u8) -> Vec<u64> {
    let start = cdk_rsx::api::instruction_counter();
    let added = root::with(|app| app.seed(from, count));
    vec![cdk_rsx::api::instruction_counter() - start, added]
}
#[cdk_rsx::update]
fn build(from: u64, count: u64) -> Vec<u64> {
    assert!(count <= 1024);
    let start = cdk_rsx::api::instruction_counter();
    let added = root::with(|app| {
        let mut index = from;
        let end = from + count;
        let mut added = 0;
        while index < end {
            let batch = [64u8, 32, 16, 4, 1]
                .into_iter()
                .find(|n| u64::from(*n) <= end - index)
                .unwrap();
            added += app.seed(index, batch)?;
            index += u64::from(batch);
        }
        Ok(added)
    });
    vec![cdk_rsx::api::instruction_counter() - start, added]
}
#[cdk_rsx::query]
fn verify(from: u64, count: u64) -> u64 {
    root::read(|app| app.verify(from, count))
}
#[cdk_rsx::query]
fn read(key: u64, count: u64) -> Vec<u64> {
    let start = cdk_rsx::api::instruction_counter();
    let answer = root::read(|app| {
        let mut value = Vec::new();
        for _ in 0..count {
            value = app.read(key)?;
        }
        Ok(value)
    });
    let mut out = vec![cdk_rsx::api::instruction_counter() - start];
    out.extend(answer);
    out
}
#[cdk_rsx::update]
fn read_update(key: u64, count: u64) -> Vec<u64> {
    let start = cdk_rsx::api::instruction_counter();
    let answer = root::read(|app| {
        let mut value = Vec::new();
        for _ in 0..count {
            value = app.read(key)?;
        }
        Ok(value)
    });
    let mut out = vec![cdk_rsx::api::instruction_counter() - start];
    out.extend(answer);
    out
}
#[cdk_rsx::query]
fn scan(count: u64) -> Vec<u64> {
    let start = cdk_rsx::api::instruction_counter();
    let answer = root::read(|app| app.scan(count as usize));
    let mut out = vec![cdk_rsx::api::instruction_counter() - start];
    out.extend(answer);
    out
}
#[cdk_rsx::update]
fn write(remove: bool, key: u64, value: u64) -> u64 {
    let start = cdk_rsx::api::instruction_counter();
    root::with(|app| app.write(remove, key, value));
    cdk_rsx::api::instruction_counter() - start
}
#[cdk_rsx::query]
fn stats() -> Vec<u64> {
    let (a, r, s) = cdk_rsx::checked(cdk_rsx::storage_statistics());
    vec![
        a.logical_bytes,
        a.allocated_blocks,
        a.allocated_bytes,
        a.live_resources,
        a.retired_resources,
        r.logical_bytes,
        s.logical_bytes,
        a.private_slots,
        a.private_slot_bytes,
        a.pool_reserved_bytes,
    ]
}
