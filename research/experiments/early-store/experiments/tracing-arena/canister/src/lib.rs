//! Actual-IC proof fixture, not a production tracing backend.
pub mod lab;
pub mod root;
use cdk_rsx::{query, update};
#[update(guard = cdk_rsx::guards::controller)]
fn setup(scenario: u8) {
    root::with(|app| app.lab().setup(scenario));
}
#[update(guard = cdk_rsx::guards::controller)]
fn start() {
    root::with(|app| app.lab().start());
}
#[update(guard = cdk_rsx::guards::controller)]
fn collect(budget: u32) -> u64 {
    root::with(|app| app.lab().collect(budget))
}
#[update(guard = cdk_rsx::guards::controller)]
fn link_target() {
    root::with(|app| app.lab().link_target());
}
#[update(guard = cdk_rsx::guards::controller)]
fn clear() {
    root::with(|app| app.lab().clear());
}
#[update(guard = cdk_rsx::guards::controller)]
fn replace() {
    root::with(|app| app.lab().replace());
}
#[update(guard = cdk_rsx::guards::controller)]
fn late_trap() {
    root::with(|app| app.lab().late_mutations());
    cdk_rsx::trap("intentional tracing payload/collector rollback");
}
#[update(guard = cdk_rsx::guards::controller)]
fn noop() {
    root::with(|_| Ok(()));
}
#[query]
fn inspect() -> Vec<u64> {
    root::read(|app| app.lab().inspect())
}
#[query]
fn digest() -> u64 {
    root::read(|app| app.lab().digest())
}
#[query]
fn target_value() -> u64 {
    root::read(|app| app.lab().target_value())
}
#[query]
fn binary_revision() -> u32 {
    if cfg!(feature = "replacement-binary") {
        2
    } else {
        1
    }
}
#[query]
fn instruction_probe() -> u64 { cdk_rsx::api::performance_counter(0) }
