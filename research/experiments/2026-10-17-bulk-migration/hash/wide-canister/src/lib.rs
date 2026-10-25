//! Actual Wasm stack boundary for the largest legal fixed Rust array input.
pub mod catalog;
pub mod root;
#[cdk_rsx::update]
fn fill_set() -> Vec<u64> {
    let before = cdk_rsx::api::instruction_counter();
    let added = root::with(|app| app.fill_set());
    vec![cdk_rsx::api::instruction_counter() - before, added]
}
#[cdk_rsx::query]
fn verify_set() -> u64 {
    root::read(|app| app.verify_set())
}
#[cdk_rsx::update]
fn fill() -> Vec<u64> {
    let before = cdk_rsx::api::instruction_counter();
    let added = root::with(|app| app.fill());
    vec![cdk_rsx::api::instruction_counter() - before, added]
}
#[cdk_rsx::query]
fn verify() -> Vec<u64> {
    root::read(|app| app.verify())
}
#[cdk_rsx::query]
fn len() -> u64 {
    root::read(|app| app.len())
}
#[cdk_rsx::update]
fn fill_then_trap() {
    root::with(|app| app.fill());
    cdk_rsx::api::trap("intentional wide batch trap");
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
