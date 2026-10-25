use candid::utils::{ArgumentDecoder, ArgumentEncoder};

#[doc(hidden)]
pub use cdk_rsx_store as memory_store;

/// Check the owned Candid argument tuple even in native builds.
///
/// ```compile_fail
/// let _ = cdk_rsx::assert_arguments::<(&'static str,)>;
/// ```
#[doc(hidden)]
pub fn assert_arguments<T: for<'a> ArgumentDecoder<'a>>() {}

/// Application ingress envelope limit, including the Candid type table.
pub const MAX_ARGUMENT_BYTES: usize = 128 * 1024;
/// Maximum encoded Candid reply. Applications must also bound result sizes
/// before building them: Candid constructs its value buffer before this check.
pub const MAX_REPLY_BYTES: usize = 128 * 1024;

/// Decode ordinary Candid arguments with bounded work and type-table size.
/// This is separate from the IC adapter so its rejection behavior is tested
/// with the same decoder used by deployed canisters.
pub fn decode_arguments<'a, T: ArgumentDecoder<'a>>(bytes: &'a [u8]) -> candid::Result<T> {
    if bytes.len() > MAX_ARGUMENT_BYTES {
        return Err(candid::Error::msg(
            "argument exceeds 128 KiB envelope limit",
        ));
    }
    let mut config = candid::DecoderConfig::new();
    config
        .set_decoding_quota(1_000_000)
        .set_skipping_quota(10_000)
        .set_max_type_len(128)
        .set_full_error_message(false);
    candid::utils::decode_args_with_config(bytes, &config)
}

/// Encode the ordinary Candid reply tuple and enforce its transport envelope.
pub fn encode_reply<T: ArgumentEncoder>(values: T) -> candid::Result<Vec<u8>> {
    let bytes = candid::encode_args(values)?;
    if bytes.len() > MAX_REPLY_BYTES {
        return Err(candid::Error::msg("reply exceeds 128 KiB envelope limit"));
    }
    Ok(bytes)
}

#[cfg(target_arch = "wasm64")]
pub use crate::wasm::{
    CanisterMemory, HostedStore, argument, assert_storage_update, assert_upgrade_ready,
    bounded_arg_data, checked, initialize, read_store, reopen, reply, storage_statistics,
    with_store,
};
#[cfg(target_arch = "wasm64")]
pub use cdk_rsx_platform::RuntimeAllocator;

/// Install the transient allocator required by the checked retained profile.
/// Invoke once in the canister crate, never in its reusable business modules.
#[macro_export]
macro_rules! install_allocator {
    () => {
        #[cfg(target_arch = "wasm64")]
        #[global_allocator]
        static ICRUSTMEM_TRANSIENT_ALLOCATOR: $crate::RuntimeAllocator = $crate::RuntimeAllocator;
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_candid_roundtrip_accepts_a_full_workflow_payload() {
        let values = (19u64, "workflow".to_owned(), vec![0x81u8; 64 * 1024]);
        let encoded = encode_reply(values.clone()).unwrap();
        assert_eq!(
            decode_arguments::<(u64, String, Vec<u8>)>(&encoded).unwrap(),
            values
        );
    }

    #[test]
    fn malformed_and_oversized_arguments_are_rejected() {
        assert!(decode_arguments::<(u64,)>(b"not Candid").is_err());
        assert!(decode_arguments::<()>(&vec![0; MAX_ARGUMENT_BYTES + 1]).is_err());
        let bytes = candid::encode_args((vec![0u8; MAX_ARGUMENT_BYTES],)).unwrap();
        assert!(decode_arguments::<(Vec<u8>,)>(&bytes).is_err());
    }

    #[test]
    fn excess_skipped_arguments_cannot_consume_unbounded_work() {
        let bytes = candid::encode_args((42u64, vec![0u8; 20_000])).unwrap();
        assert!(decode_arguments::<(u64,)>(&bytes).is_err());
    }

    #[test]
    fn oversized_replies_are_rejected() {
        assert!(encode_reply((vec![0u8; MAX_REPLY_BYTES],)).is_err());
    }
}
