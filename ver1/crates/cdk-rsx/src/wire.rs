//! IC Wire for controlled peer messages and deterministic internal payloads.
//! Owned results may leave the allocation scope, including across await.

use cdk_rsx_page_profile::scope_block;
pub use cdk_rsx_wire::{
    DEFAULT_LIMITS, Error, Int, Limits, Nat, WIRE_POLICY, assert_limits, bytes,
};
#[cfg(not(target_family = "wasm"))]
pub use cdk_rsx_wire::{Registry, Schema, WireBytesType, WireType, bytes_schema, serde_json};
use serde::{Deserialize, Serialize};

pub fn encode<T: Serialize + ?Sized>(value: &T, limits: Limits) -> Result<Vec<u8>, Error> {
    scope_block!(cdk_rsx_page_profile::labels::WIRE_ENCODE, {
        crate::codec_allocations(|| cdk_rsx_wire::encode(value, limits))
    })
}
/// Lend completed encoded bytes for a synchronous reply without allocating small output.
pub fn with_encoded<T: Serialize, R>(
    value: T,
    limits: Limits,
    consume: impl FnOnce(&[u8]) -> R,
) -> Result<R, Error> {
    scope_block!(cdk_rsx_page_profile::labels::WIRE_ENCODE, {
        crate::codec_allocations(|| cdk_rsx_wire::with_encoded(value, limits, consume))
    })
}
pub fn decode<'de, T: Deserialize<'de>>(bytes: &'de [u8], limits: Limits) -> Result<T, Error> {
    scope_block!(cdk_rsx_page_profile::labels::WIRE_DECODE, {
        crate::codec_allocations(|| cdk_rsx_wire::decode(bytes, limits))
    })
}
pub fn encoded_len<T: Serialize + ?Sized>(value: &T, limits: Limits) -> Result<usize, Error> {
    scope_block!(cdk_rsx_page_profile::labels::WIRE_ENCODE, {
        crate::codec_allocations(|| cdk_rsx_wire::encoded_len(value, limits))
    })
}
pub fn encoded_frame_len<T: Serialize + ?Sized>(value: &T, limits: Limits) -> Result<usize, Error> {
    scope_block!(cdk_rsx_page_profile::labels::WIRE_ENCODE, {
        crate::codec_allocations(|| cdk_rsx_wire::encoded_frame_len(value, limits))
    })
}
pub fn encode_request<T: Serialize + ?Sized>(
    id: u64,
    value: &T,
    limits: Limits,
) -> Result<Vec<u8>, Error> {
    scope_block!(cdk_rsx_page_profile::labels::WIRE_ENCODE, {
        crate::codec_allocations(|| cdk_rsx_wire::encode_request(id, value, limits))
    })
}
pub fn encode_response<T: Serialize + ?Sized>(
    id: u64,
    value: &T,
    limits: Limits,
) -> Result<Vec<u8>, Error> {
    scope_block!(cdk_rsx_page_profile::labels::WIRE_ENCODE, {
        crate::codec_allocations(|| cdk_rsx_wire::encode_response(id, value, limits))
    })
}
pub fn decode_request<'de, T: Deserialize<'de>>(
    id: u64,
    bytes: &'de [u8],
    limits: Limits,
) -> Result<T, Error> {
    scope_block!(cdk_rsx_page_profile::labels::WIRE_DECODE, {
        crate::codec_allocations(|| cdk_rsx_wire::decode_request(id, bytes, limits))
    })
}
pub fn decode_response<'de, T: Deserialize<'de>>(
    id: u64,
    bytes: &'de [u8],
    limits: Limits,
) -> Result<T, Error> {
    scope_block!(cdk_rsx_page_profile::labels::WIRE_DECODE, {
        crate::codec_allocations(|| cdk_rsx_wire::decode_response(id, bytes, limits))
    })
}
