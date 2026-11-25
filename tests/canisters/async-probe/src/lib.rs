//! Scoped Nyxus edits around an ordinary SDK call and suspension.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]
pub mod api;
pub mod counters;
pub mod root;
mod timers;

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
        .and_then(|response| response.wire::<u64>().map_err(|error| format!("reply: {error}")));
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
#[cdk_rsx::update]
fn trap_after_increment() {
    root::with(|app| app.counters().increment());
    cdk_rsx::trap("intentional rollback of Nyxus counter");
}
#[cfg(test)]
mod tests;
