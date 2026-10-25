pub mod root;
use cdk_rsx::wire::{self, Limits};
use serde::{Deserialize, Serialize};
const LIMITS: Limits = Limits {
    bytes: 1024,
    allocation: 32768,
    nodes: 256,
    depth: 16,
};
const INIT_ID: u64 = 0x52535811;
const ECHO_ID: u64 = 0x52535812;
#[derive(Serialize, Deserialize)]
pub struct Init {
    pub marker: u64,
}
pub fn decode_init(bytes: Vec<u8>) -> Init {
    wire::decode_request(INIT_ID, &bytes, LIMITS).unwrap_or_else(|e| cdk_rsx::trap(format!("{e}")))
}
fn echo_payload(bytes: Vec<u8>) -> Vec<u8> {
    let value: (u64, String) = wire::decode_request(ECHO_ID, &bytes, LIMITS)
        .unwrap_or_else(|e| cdk_rsx::trap(format!("{e}")));
    wire::encode_response(ECHO_ID, &value, LIMITS).unwrap_or_else(|e| cdk_rsx::trap(format!("{e}")))
}
#[cdk_rsx::update(raw, max_arg_bytes = LIMITS.bytes)]
fn echo(bytes: Vec<u8>) -> Vec<u8> {
    echo_payload(bytes)
}
#[cdk_rsx::query(raw, max_arg_bytes = LIMITS.bytes)]
fn peek(bytes: Vec<u8>) -> Vec<u8> {
    echo_payload(bytes)
}
#[cdk_rsx::update(raw, max_arg_bytes = LIMITS.bytes)]
async fn echo_async(bytes: Vec<u8>) -> Vec<u8> {
    std::future::ready(echo_payload(bytes)).await
}
#[cdk_rsx::query]
fn protocol_version() -> u32 {
    1
}
#[cdk_rsx::update]
fn arm_timer() {
    cdk_rsx_timers::set_timer(std::time::Duration::ZERO, async {});
}
