//! Actual wasm64 qualification of mixed Store ownership and Hylix records.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]
pub mod api;
pub mod counter;
pub mod leaf;
mod qualification;
pub mod records;
pub mod root;

#[cdk_rsx::update]
fn add(delta: u64) {
    root::with(|app| app.counter().add(delta));
}
#[cdk_rsx::query]
fn stats() -> api::Stats {
    root::read(|app| app.counter().stats())
}
#[cdk_rsx::update]
fn trap_after_change() {
    qualification::trap_update();
}

#[cdk_rsx::update]
fn records_seed(start: u64, count: u64) {
    root::with(|app| app.records().seed(start, count));
}
#[cdk_rsx::update]
fn records_pop(count: u64) -> Vec<Vec<u8>> {
    root::with(|app| app.records().pop(count))
}
#[cdk_rsx::update]
fn records_replace(key: u64, bytes: Vec<u8>) {
    root::with(|app| app.records().replace(key, bytes));
}
#[cdk_rsx::update]
fn records_move(key: u64) -> bool {
    root::with(|app| app.records().move_to_queue(key))
}
#[cdk_rsx::update]
fn records_remove(key: u64) -> bool {
    root::with(|app| app.records().remove(key))
}
#[cdk_rsx::update]
fn records_clear() {
    root::with(|app| app.records().clear());
}
#[cdk_rsx::query]
fn records_get(key: u64) -> Option<Vec<u8>> {
    root::read(|app| app.records().get(key))
}
#[cdk_rsx::query]
fn records_snapshot() -> api::RecordsSnapshot {
    root::read(|app| app.records().snapshot())
}
#[cdk_rsx::query]
fn records_summary() -> api::RecordsSummary {
    root::read(|app| app.records().summary())
}
#[cdk_rsx::query]
fn bulk_instructions() -> u64 {
    qualification::bulk_instructions()
}
#[cdk_rsx::update]
fn records_forget_cell_guard() {
    root::with(|app| app.records().forget_cell_guard());
}
#[cdk_rsx::update]
fn records_set_watch(value: u64) {
    root::with(|app| app.records().set_watch(value));
}
#[cdk_rsx::update]
fn records_forget_map_guard(key: u64) {
    root::with(|app| app.records().forget_map_guard(key));
}
#[cdk_rsx::update]
fn records_touch(key: u64) -> bool {
    root::with(|app| app.records().touch(key))
}
#[cdk_rsx::update]
fn records_forget_owner() {
    root::with(|app| app.records().forget_owner());
}
#[cdk_rsx::update]
fn records_compact() {
    root::with(|app| app.records().compact());
}

#[cdk_rsx::update]
fn records_projected_edits(count: u64) -> u64 {
    root::with(|app| app.records().projected_edits(count))
}
#[cdk_rsx::update]
fn records_forget_module_guard() {
    root::with(|app| app.records().forget_module_guard());
}
#[cdk_rsx::update]
fn records_retire_buffered() -> [u64; 2] {
    qualification::retire_buffered_record()
}

#[cfg(not(feature = "bulk-upgrade"))]
#[cdk_rsx::update]
fn records_publish(ceiling: u64, fail_flush: bool) -> Result<u64, u64> {
    qualification::publish(ceiling, fail_flush)
}
