//! A controller-owned counter with a public IC Wire query.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code, unused_imports))]

mod counter;
mod root;

#[cdk_rsx::query]
fn count() -> u32 {
    root::read(|app| app.counter().count())
}

#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn increment(by: u32) -> bool {
    root::with(|app| app.counter().increment(by))
}
