//! Generated admission and publication through an intentional typed root upgrade.
#![feature(arbitrary_self_types_pointers)]
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]
mod root;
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
fn last_score_key() -> Option<u64> {
    root::read(|app| Ok(app.scores().last_score_key()?))
}
#[cdk_rsx::query]
fn generation() -> u64 {
    root::read(|app| app.generation())
}

#[derive(cdk_rsx::wire::upstream::Wire)]
#[wire(crate = "::cdk_rsx::wire::upstream")]
struct EvolvingReply {
    value: u64,
    #[wire(id = 7)]
    label: Option<String>,
}

#[cdk_rsx::query(evolve_reply)]
fn evolving_reply(long: bool) -> EvolvingReply {
    let length = if long { 256 } else { 1 };
    EvolvingReply {
        value: 42,
        label: Some("x".repeat(length)),
    }
}

#[cdk_rsx::update]
fn forget_transient(bytes: u32) -> runtime::Snapshot {
    runtime::forget_bytes(bytes)
}

#[cdk_rsx::query]
fn runtime_snapshot() -> runtime::Snapshot {
    runtime::snapshot()
}
