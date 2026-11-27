use serde::{Serialize, de::DeserializeOwned};

/// Require owned decoded arguments, which may safely outlive the input buffer.
/// ```compile_fail
/// let _ = cdk_rsx::assert_arguments::<(&'static str,)>;
/// ```
#[doc(hidden)]
pub fn assert_arguments<T: DeserializeOwned>() {}

/// Require an evolution argument whose decoded value owns its payload.
#[doc(hidden)]
pub fn assert_evolving_argument<
    T: for<'de> crate::wire::upstream::evolution::inline::Inline<'de>,
>() {
}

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

// The callback cannot return a loan into this scratch. Owned decoded arguments
// may leave it and cross await; raw owned argument APIs keep their normal path.
#[cfg(any(target_family = "wasm", test))]
pub(crate) fn with_request_bytes<R>(
    len: usize,
    copy_small: impl FnOnce(&mut [u8]),
    copy_large: impl FnOnce() -> Vec<u8>,
    consume: impl FnOnce(&[u8]) -> R,
) -> R {
    if len <= 128 {
        let mut bytes = [0; 128];
        let bytes = &mut bytes[..len];
        copy_small(bytes);
        consume(bytes)
    } else {
        consume(&copy_large())
    }
}

#[cfg(target_family = "wasm")]
pub use crate::wasm::{
    __argument_evolving, __reply_evolving, argument, argument_bytes, argument_bytes_with_limit,
    argument_with_limits, reply, reply_with_limits,
};

#[cfg(test)]
mod tests {
    use super::*;
    use core::cell::Cell;

    #[test]
    fn request_scratch_selects_exact_boundary_and_owned_results_escape() {
        for len in [0, 1, 127, 128, 129, 4096] {
            let copied_small = Cell::new(false);
            let copied_large = Cell::new(false);
            let result = with_request_bytes(
                len,
                |bytes| {
                    copied_small.set(true);
                    assert!(bytes.iter().all(|byte| *byte == 0));
                    bytes.fill(17);
                },
                || {
                    copied_large.set(true);
                    vec![17; len]
                },
                |bytes| bytes.to_vec(),
            );
            assert_eq!(result, vec![17; len]);
            assert_eq!(copied_small.get(), len <= 128);
            assert_eq!(copied_large.get(), len > 128);
        }
    }

    #[test]
    fn request_decode_remains_owned_and_checks_complete_input() {
        for value in ["small".to_owned(), "large".repeat(128)] {
            let encoded = crate::wire::encode(&value, crate::wire::DEFAULT_LIMITS).unwrap();
            let decoded: String = with_request_bytes(
                encoded.len(),
                |out| out.copy_from_slice(&encoded),
                || encoded.clone(),
                decode_arguments,
            )
            .unwrap();
            drop(encoded);
            assert_eq!(decoded, value);
        }
        let result = with_request_bytes(
            3,
            |out| out.copy_from_slice(&[1, 0, 0]),
            || unreachable!(),
            decode_arguments::<u8>,
        );
        assert_eq!(result, Err(crate::wire::Error::Trailing));
    }
}
