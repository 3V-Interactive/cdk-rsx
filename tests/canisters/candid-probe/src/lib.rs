//! Wire controls around internal Candid caches and the fixed management protocol.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]
mod codec;
pub mod root;
pub mod sentinels;

use cdk_rsx_management::{HttpRequest, TransformArgs, transform_context_from_query};

const HTTP_RESPONSE_BYTES: usize = 1_024;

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
async fn transformed_http() -> Result<String, String> {
    let context =
        transform_context_from_query("normalize_http_response".into(), b"normalized:".to_vec());
    let response = HttpRequest::new("https://example.invalid/transform")
        .with_max_response_bytes(HTTP_RESPONSE_BYTES as u64)
        .with_transform(context)
        .send()
        .await
        .map_err(|error| error.to_string())?;
    String::from_utf8(response.body).map_err(|error| error.to_string())
}

#[cdk_rsx::query(raw, max_arg_bytes = 2 * HTTP_RESPONSE_BYTES, guard = management_only)]
fn normalize_http_response(bytes: Vec<u8>) -> Vec<u8> {
    let mut config = candid::DecoderConfig::new();
    config.set_decoding_quota(20_000).set_skipping_quota(256);
    let TransformArgs {
        mut response,
        mut context,
    } = candid::decode_one_with_config(&bytes, &config).expect("HTTP transform input");
    context.extend_from_slice(&response.body);
    response.body = context;
    response.headers.clear();
    let encoded = candid::encode_one(response).expect("HTTP transform output");
    assert!(
        encoded.len() <= HTTP_RESPONSE_BYTES,
        "HTTP transform output exceeds limit"
    );
    encoded
}

fn management_only() -> Result<(), String> {
    if cdk_rsx::api::msg_caller() == candid::Principal::management_canister() {
        Ok(())
    } else {
        Err("transform expects a management canister call".into())
    }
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
