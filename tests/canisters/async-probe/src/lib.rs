//! Scoped Nyxus edits around an ordinary SDK call and suspension.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]
pub mod api;
pub mod counters;
pub mod root;

#[cdk_rsx::update]
fn echo(value: u64) -> u64 {
    value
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
