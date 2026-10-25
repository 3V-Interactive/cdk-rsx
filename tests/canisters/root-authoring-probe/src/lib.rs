//! Generated admission and publication through an intentional typed root upgrade.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]
pub mod root;
mod runtime;
pub mod scores;

#[cdk_rsx::update]
fn put(key: u64, value: u64) {
    root::with(|app| Ok(app.scores().put(key, value)?))
}
#[cdk_rsx::query]
fn get(key: u64) -> Option<u64> {
    root::read(|app| Ok(app.scores().get(key)?))
}
#[cdk_rsx::query]
fn generation() -> u64 {
    root::read(|app| app.generation())
}

#[cdk_rsx::update]
fn forget_transient(bytes: u32) -> runtime::Snapshot {
    runtime::forget_bytes(bytes)
}

#[cdk_rsx::query]
fn runtime_snapshot() -> runtime::Snapshot {
    runtime::snapshot()
}
