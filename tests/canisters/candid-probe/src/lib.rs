//! Wire controls around internal Candid caches and the fixed management protocol.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]
mod codec;
pub mod root;
pub mod sentinels;

#[cdk_rsx::update]
fn put(key: u64, value: u64) {
    root::with(|app| app.sentinels().put(key, value));
}
#[cdk_rsx::query]
fn get(key: u64) -> Option<u64> {
    root::read(|app| app.sentinels().get(key))
}
#[cdk_rsx::update]
fn warm(seed: u64) -> [u64; 7] {
    codec::warm(seed);
    codec::state()
}
#[cdk_rsx::query]
fn cache_state() -> [u64; 7] {
    codec::state()
}
#[cdk_rsx::update]
fn reset_and_trap() {
    put(1, 999);
    candid::lifecycle::reset_caches();
    codec::warm(999);
    cdk_rsx::trap("intentional update trap after Candid reset/refill");
}
#[cdk_rsx::update]
fn cleanup_failure(enabled: bool) {
    codec::FAIL_CLEANUP.set(enabled);
}
#[cdk_rsx::update]
async fn random() -> Result<u64, String> {
    cdk_rsx_management::raw_rand()
        .await
        .map(|bytes| bytes.len() as u64)
        .map_err(|error| format!("{error:?}"))
}
#[cdk_rsx::update]
fn arm_timer() {
    struct WarmOnDrop;
    impl Drop for WarmOnDrop {
        fn drop(&mut self) {
            codec::warm(42);
        }
    }
    let warmer = WarmOnDrop;
    cdk_rsx_timers::set_timer(std::time::Duration::from_secs(3600), async move {
        drop(warmer);
    });
}
#[cdk_rsx::update]
async fn echo() -> u64 {
    put(4, get(4).unwrap_or(0) + 1);
    while get(3) == Some(1) {
        // Keep the original incoming method alive using an ordinary physical call.
        cdk_rsx::call::Call::unbounded_wait(cdk_rsx::api::canister_self(), "gate_step")
            .await
            .unwrap();
    }
    91
}
#[cdk_rsx::update(guard = self_only)]
fn gate_step() {}
fn self_only() -> Result<(), String> {
    if cdk_rsx::api::msg_caller() == cdk_rsx::api::canister_self() {
        Ok(())
    } else {
        Err("private continuation".into())
    }
}
#[cdk_rsx::update]
fn launch(target: cdk_rsx::Principal) {
    put(2, 0);
    cdk_rsx::futures::spawn(async move {
        let reply = cdk_rsx::call::Call::unbounded_wait(target, "echo")
            .await
            .unwrap();
        put(2, reply.wire::<u64>().unwrap());
    });
}
