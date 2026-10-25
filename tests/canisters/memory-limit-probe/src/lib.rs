//! Sparse, actual memory32 allocation and KEEP qualification at the address cap.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]
mod probe;
pub mod root;

#[cdk_rsx::query]
fn snapshot() -> probe::Snapshot {
    root::read(|app| app.probe().snapshot())
}

#[cdk_rsx::update]
fn allocate_retained(seed: u8) -> probe::Snapshot {
    root::with(|app| app.probe().allocate_retained(seed));
    snapshot()
}

#[cdk_rsx::update]
fn allocate_padding() -> probe::Snapshot {
    probe::allocate_padding();
    snapshot()
}

#[cdk_rsx::update]
fn capacity_rejections() -> probe::Rejections {
    probe::capacity_rejections()
}

#[cdk_rsx::query]
fn retained_window(offset: u64, length: u32) -> Option<Vec<u8>> {
    root::read(|app| app.probe().retained_window(offset, length))
}

#[cdk_rsx::update]
fn release_and_trap() {
    root::with(|app| app.probe().release_to_runtime(0xe3));
    cdk_rsx::trap("intentional high-address ownership and payload rollback");
}

#[cdk_rsx::update]
fn release_to_runtime(seed: u8) -> probe::Snapshot {
    root::with(|app| app.probe().release_to_runtime(seed));
    snapshot()
}

#[cdk_rsx::update]
fn release_runtime() -> probe::Snapshot {
    probe::release_runtime();
    snapshot()
}

#[cdk_rsx::update]
fn allocate_runtime(seed: u8) -> probe::Snapshot {
    probe::allocate_runtime(seed);
    snapshot()
}

#[cdk_rsx::update]
fn bump() -> u64 {
    root::with(|app| app.probe().bump())
}
