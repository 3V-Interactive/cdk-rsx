//! Scoped Nyxus edits around an ordinary SDK call and suspension.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]
pub mod api;
pub mod counters;
pub mod root;
mod timers;

use cdk_rsx::{Principal, call::Call};

#[cdk_rsx::update]
fn echo(value: u64) -> u64 {
    value
}

async fn yield_once() {
    let mut first_poll = true;
    std::future::poll_fn(|cx| {
        if first_poll {
            first_poll = false;
            cx.waker().wake_by_ref();
            std::task::Poll::Pending
        } else {
            std::task::Poll::Ready(())
        }
    })
    .await;
}

#[cdk_rsx::query]
async fn yielding_query(value: u64) -> u64 {
    yield_once().await;
    value
}

// This test endpoint shares the roundtrip Wire shapes. The typed client
// generator currently admits ordinary query and update exports only.
#[cdk_rsx::query(composite, raw, max_arg_bytes = 64)]
async fn yielding_composite_query(bytes: Vec<u8>) -> Vec<u8> {
    use cdk_rsx::wire::{DEFAULT_LIMITS, decode, encode};
    let (target, value): (cdk_rsx::Principal, u64) =
        decode(&bytes, DEFAULT_LIMITS).expect("composite query arguments");
    yield_once().await;
    let reply = cdk_rsx::call::Call::unbounded_wait(target, "yielding_query")
        .with_arg(value)
        .await;
    yield_once().await;
    let result = reply
        .map_err(|error| format!("call: {error}"))
        .and_then(|response| {
            response
                .wire::<u64>()
                .map_err(|error| format!("reply: {error}"))
        });
    encode(&result, DEFAULT_LIMITS).expect("composite query result")
}

#[cdk_rsx::update]
async fn roundtrip(target: cdk_rsx::Principal, value: u64) -> Result<u64, String> {
    root::with(|app| app.counters().begin(value));
    // The entire root frame has ended. No view or retained borrow crosses await.
    let answer = match cdk_rsx::call::Call::bounded_wait(target, "echo")
        .with_arg(value)
        .await
    {
        Ok(response) => response
            .wire::<u64>()
            .map_err(|error| format!("reply: {error}")),
        Err(error) => Err(format!("call: {error}")),
    };
    // This continuation opens a fresh frame after callback entry.
    root::with(|app| app.counters().complete(answer.is_err()));
    answer
}
#[cdk_rsx::query]
fn stats() -> api::Stats {
    root::read(|app| app.counters().stats())
}

#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn grant_exclusive(user: Principal) -> u64 {
    root::with(|app| app.counters().grant_exclusive(user))
}

#[cdk_rsx::query]
fn my_epoch() -> Option<u64> {
    root::read(|app| app.counters().epoch(cdk_rsx::api::msg_caller()))
}

#[cdk_rsx::query]
fn guarded_value() -> u64 {
    root::read(|app| app.counters().guarded_value())
}

const REPLY_LIMIT: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 16,
    ..cdk_rsx::wire::DEFAULT_LIMITS
};

#[cdk_rsx::update(response_limits = REPLY_LIMIT)]
async fn guarded_roundtrip(peer: Principal, overlap: bool, extra_byte: bool) -> String {
    let user = cdk_rsx::api::msg_caller();
    let Some(epoch) = root::with(|app| app.counters().begin_guarded(user)) else {
        return "denied".into();
    };
    let value = Call::bounded_wait(peer, "peer_effect")
        .with_args(&(user, overlap))
        .await
        .expect("peer effect")
        .wire::<u64>()
        .expect("peer counter");
    // The earlier frame has committed. Recheck both the saved user and the
    // exact grant before touching the protected value in this callback.
    if !root::with(|app| app.counters().finish_guarded(user, epoch, value)) {
        return "stale".into();
    }
    // One byte for the string length, one for the empty extension block.
    "x".repeat(14 + usize::from(extra_byte))
}

// Local test peer. Force a second principal's call to finish while the first
// is suspended, without assuming any particular PocketIC round schedule.
#[cdk_rsx::update]
async fn peer_effect(user: Principal, overlap: bool) -> u64 {
    let value = root::with(|app| app.counters().increment());
    if overlap {
        let source = cdk_rsx::api::msg_caller();
        let peer = cdk_rsx::api::canister_self();
        let epoch = rotate(source, peer).await;
        let reply = Call::bounded_wait(source, "guarded_roundtrip")
            .with_args(&(peer, false, false))
            .await
            .expect("overlap")
            .wire::<String>()
            .expect("overlap reply");
        assert_eq!(reply, "x".repeat(14));
        assert_eq!(rotate(source, user).await, epoch + 1);
    }
    value
}

async fn rotate(source: Principal, user: Principal) -> u64 {
    Call::bounded_wait(source, "grant_exclusive")
        .with_arg(user)
        .await
        .expect("change exclusive grant")
        .wire::<u64>()
        .expect("new grant epoch")
}

#[cdk_rsx::update]
fn trap_after_increment() {
    root::with(|app| app.counters().increment());
    cdk_rsx::trap("intentional rollback of Nyxus counter");
}
#[cfg(test)]
mod tests;
