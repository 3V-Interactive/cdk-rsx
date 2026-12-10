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

const MAX_TEXT_BYTES: usize = 120;
const TEXT_REQUEST_LIMITS: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    // Widest u64 key, string length, UTF-8 bytes, and sparse tuple marker.
    bytes: 10 + 1 + MAX_TEXT_BYTES + 1,
    ..cdk_rsx::wire::DEFAULT_LIMITS
};

#[cdk_rsx::update(request_limits = TEXT_REQUEST_LIMITS)]
fn put_text(key: u64, text: String) -> Result<(), ()> {
    let bytes = text.len();
    if bytes > MAX_TEXT_BYTES {
        return Err(());
    }
    put(key, bytes as u64);
    Ok(())
}

#[cdk_rsx::update(request_limits = cdk_rsx::wire::Limits {
    allocation: TEXT_REQUEST_LIMITS.bytes,
    ..TEXT_REQUEST_LIMITS
})]
fn put_text_allocation_limit(key: u64, text: String) -> Result<(), ()> {
    put_text(key, text)
}

#[cdk_rsx::update(request_limits = cdk_rsx::wire::Limits { nodes: 1, ..TEXT_REQUEST_LIMITS })]
fn put_text_nodes_limit(key: u64, text: String) -> Result<(), ()> {
    put_text(key, text)
}

#[cdk_rsx::update(request_limits = cdk_rsx::wire::Limits { depth: 1, ..TEXT_REQUEST_LIMITS })]
fn put_text_depth_limit(key: u64, text: String) -> Result<(), ()> {
    put_text(key, text)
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
