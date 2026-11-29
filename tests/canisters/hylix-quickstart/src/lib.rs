//! One Hylix counter under a typed Store root.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]
mod counter;
mod root;

#[cdk_rsx::query]
fn get() -> u64 {
    root::read(|app| app.counter().get())
}

#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn set(value: u64) {
    root::with(|app| app.counter().set(value));
}
