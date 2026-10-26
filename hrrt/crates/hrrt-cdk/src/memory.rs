use serde::{Serialize, de::DeserializeOwned};

/// Require owned decoded arguments, which may safely outlive the input buffer.
/// ```compile_fail
/// let _ = cdk_rsx::assert_arguments::<(&'static str,)>;
/// ```
#[doc(hidden)]
pub fn assert_arguments<T: DeserializeOwned>() {}

pub fn decode_arguments<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, crate::wire::Error> {
    decode_arguments_with_limits(bytes, crate::wire::DEFAULT_LIMITS)
}
pub fn decode_arguments_with_limits<T: DeserializeOwned>(
    bytes: &[u8],
    limits: crate::wire::Limits,
) -> Result<T, crate::wire::Error> {
    crate::wire::decode(bytes, limits)
}
pub fn encode_reply<T: Serialize>(value: T) -> Result<Vec<u8>, crate::wire::Error> {
    encode_reply_with_limits(value, crate::wire::DEFAULT_LIMITS)
}
pub fn encode_reply_with_limits<T: Serialize>(
    value: T,
    limits: crate::wire::Limits,
) -> Result<Vec<u8>, crate::wire::Error> {
    crate::wire::encode(&value, limits)
}

#[cfg(target_family = "wasm")]
pub use crate::wasm::{
    argument, argument_bytes, argument_bytes_with_limit, argument_with_limits, reply, reply_with_limits,
};

/// Select the optional small ordinary-heap codec pool for new allocations.
/// Owned values may escape; their storage is freed normally, never scope-reset.
#[inline]
pub fn codec_allocations<T>(f: impl FnOnce() -> T) -> T {
    #[cfg(all(target_family = "wasm", feature = "codec-locality"))]
    {
        crate::codec_heap::with_codec_allocations(f)
    }
    #[cfg(not(all(target_family = "wasm", feature = "codec-locality")))]
    f()
}

/// Move long-lived published bytes out of the optional codec locality pool.
/// A pool-origin buffer is copied to System; an existing System buffer moves
/// unchanged. This is ordinary ownership transfer, never a scope reset.
pub fn general_heap_bytes(bytes: Vec<u8>) -> Vec<u8> {
    #[cfg(all(target_family = "wasm", feature = "codec-locality"))]
    {
        crate::codec_heap::general_bytes(bytes)
    }
    #[cfg(not(all(target_family = "wasm", feature = "codec-locality")))]
    bytes
}
