pub mod root;
pub mod sequences;

#[cdk_rsx::update]
fn prepare(from: u64, count: u64) {
    assert!(count <= 256);
    root::with(|app| app.prepare(from, count));
}
#[cdk_rsx::query]
fn read_query(kind: u8, index: u64, count: u64) -> Vec<u64> {
    let start = cdk_rsx::api::performance_counter(0);
    let checksum = root::read(|app| app.read_case(kind, index, count));
    vec![cdk_rsx::api::performance_counter(0) - start, checksum]
}
#[cdk_rsx::update]
fn read_update(kind: u8, index: u64, count: u64) -> Vec<u64> {
    let start = cdk_rsx::api::performance_counter(0);
    let checksum = root::read(|app| app.read_case(kind, index, count));
    vec![cdk_rsx::api::performance_counter(0) - start, checksum]
}
#[cdk_rsx::update]
fn write_sample(kind: u8, value: u64, count: u64) -> Vec<u64> {
    let start = cdk_rsx::api::performance_counter(0);
    let checksum = root::with(|app| app.write_case(kind, value, count));
    vec![cdk_rsx::api::performance_counter(0) - start, checksum]
}
#[cdk_rsx::query]
fn snapshot() -> Vec<u64> {
    root::read(|app| app.snapshot())
}
#[cdk_rsx::query]
fn stats() -> Vec<u64> {
    let (all, retained, stable) = cdk_rsx::checked(cdk_rsx::storage_statistics());
    vec![
        all.logical_bytes,
        all.allocated_blocks,
        all.allocated_bytes,
        all.live_resources,
        all.retired_resources,
        retained.logical_bytes,
        stable.logical_bytes,
        all.private_slots,
        all.private_slot_bytes,
        all.pool_reserved_bytes,
    ]
}
