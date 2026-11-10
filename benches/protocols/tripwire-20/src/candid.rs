//! Normal cached SDK Candid encoding with bounded, owned request decoding.
use crate::model::{self, Blob, BlobReq, Hash, Profile, Rows, Transfer, Triple};
use ::candid::{CandidType, DecoderConfig};
use serde::de::DeserializeOwned;

const REQUEST_BYTES: usize = 2 * 1024 * 1024;

fn decoder_config() -> DecoderConfig {
    let mut config = DecoderConfig::new();
    config
        .set_decoding_quota(64 * 1024 * 1024)
        .set_skipping_quota(1024 * 1024)
        .set_max_header_len(64 * 1024)
        .set_max_type_len(4096)
        // The frozen SDK defaults full errors on wasm64. This benchmark uses
        // ordinary compact diagnostics rather than formatting the full request.
        .set_full_error_message(false);
    config
}

fn decode_owned<T: DeserializeOwned + CandidType>(raw: Vec<u8>) -> ::candid::Result<T> {
    if raw.len() > REQUEST_BYTES {
        return Err(::candid::Error::msg("request exceeds 2 MiB"));
    }
    let value = ::candid::decode_one_with_config(&raw, &decoder_config())?;
    // Match the ordinary typed SDK lifetime: business code receives only the
    // owned value, never a retained raw request allocation or borrowed decoder.
    drop(raw);
    Ok(value)
}

fn argument<T: DeserializeOwned + CandidType>(raw: Vec<u8>) -> T {
    decode_owned(raw).unwrap_or_else(|error| cdk_rsx::trap(format!("Candid request: {error}")))
}

fn reply<T: CandidType>(value: T) -> Vec<u8> {
    // Use the selected SDK's normal encode_one cache, without hand-built Candid
    // headers, a disabled-cache control or a protocol-specific reply shortcut.
    ::candid::encode_one(value)
        .unwrap_or_else(|error| cdk_rsx::trap(format!("Candid reply: {error}")))
}

fn execute<T, R>(raw: Vec<u8>, business: impl FnOnce(T) -> R) -> Vec<u8>
where
    T: DeserializeOwned + CandidType,
    R: CandidType,
{
    let input = argument(raw);
    // The consuming business call drops its request before normal reply
    // encoding, matching a typed SDK handler. A returned echo retains only the
    // data explicitly moved into the logical result.
    let result = business(input);
    reply(result)
}

#[cdk_rsx::update(raw, max_arg_bytes = REQUEST_BYTES)]
pub fn case01(raw: Vec<u8>) -> Vec<u8> {
    execute(raw, |value: u64| model::increment(value))
}

#[cdk_rsx::update(raw, max_arg_bytes = REQUEST_BYTES)]
pub fn case02(raw: Vec<u8>) -> Vec<u8> {
    execute(raw, |value: Transfer| {
        model::transfer(value.from, value.to, value.amount, value.nonce)
    })
}

#[cdk_rsx::update(raw, max_arg_bytes = REQUEST_BYTES)]
pub fn case03(raw: Vec<u8>) -> Vec<u8> {
    execute(raw, |value: Hash| {
        model::hash_digest(value.nonce, value.digest)
    })
}

#[cdk_rsx::update(raw, max_arg_bytes = REQUEST_BYTES)]
pub fn case04(raw: Vec<u8>) -> Vec<u8> {
    execute(raw, |value: String| value)
}

#[cdk_rsx::update(raw, max_arg_bytes = REQUEST_BYTES)]
pub fn case05(raw: Vec<u8>) -> Vec<u8> {
    execute(raw, |value: String| {
        model::stats(
            value.len(),
            model::fnv_update(model::fnv_start(0), value.as_bytes()),
            0,
        )
    })
}

#[cdk_rsx::update(raw, max_arg_bytes = REQUEST_BYTES)]
pub fn case06(raw: Vec<u8>) -> Vec<u8> {
    execute(raw, |value: BlobReq| {
        model::scan_bytes(value.nonce, &value.data)
    })
}

#[cdk_rsx::update(raw, max_arg_bytes = REQUEST_BYTES)]
pub fn case07(raw: Vec<u8>) -> Vec<u8> {
    execute(raw, |value: BlobReq| {
        model::scan_bytes(value.nonce, &value.data)
    })
}

#[cdk_rsx::update(raw, max_arg_bytes = REQUEST_BYTES)]
pub fn case08(raw: Vec<u8>) -> Vec<u8> {
    execute(raw, |value: BlobReq| {
        model::admit_user(value.user_id, value.nonce)
    })
}

#[cdk_rsx::update(raw, max_arg_bytes = REQUEST_BYTES)]
pub fn case09(raw: Vec<u8>) -> Vec<u8> {
    execute(raw, |value: BlobReq| {
        let bytes = &value.data[..256];
        model::stats(
            bytes.len(),
            model::fnv_update(model::fnv_start(value.nonce), bytes),
            0,
        )
    })
}

#[cdk_rsx::update(raw, max_arg_bytes = REQUEST_BYTES)]
pub fn case10(raw: Vec<u8>) -> Vec<u8> {
    execute(raw, |value: Triple| {
        let bytes = &value.middle[131071..135167];
        model::stats(
            bytes.len(),
            model::fnv_update(model::fnv_start(value.nonce), bytes),
            0,
        )
    })
}

#[cdk_rsx::update(raw, max_arg_bytes = REQUEST_BYTES)]
pub fn case11(raw: Vec<u8>) -> Vec<u8> {
    execute(raw, |value: Profile| {
        model::profile_out(value.user_id, value.flags, &value.name, &value.bio)
    })
}

#[cdk_rsx::update(raw, max_arg_bytes = REQUEST_BYTES)]
pub fn case12(raw: Vec<u8>) -> Vec<u8> {
    execute(raw, |value: Profile| {
        model::admit_profile(value.user_id, value.flags)
    })
}

#[cdk_rsx::update(raw, max_arg_bytes = REQUEST_BYTES)]
pub fn case13(raw: Vec<u8>) -> Vec<u8> {
    execute(raw, |value: Rows| {
        model::scan_rows(value.nonce, value.count, &value.rows)
    })
}

#[cdk_rsx::update(raw, max_arg_bytes = REQUEST_BYTES)]
pub fn case14(raw: Vec<u8>) -> Vec<u8> {
    execute(raw, |value: Rows| {
        model::admit_rows(value.nonce, value.count)
    })
}

#[cdk_rsx::update(raw, max_arg_bytes = REQUEST_BYTES)]
pub fn case15(raw: Vec<u8>) -> Vec<u8> {
    execute(raw, |value: u64| Blob {
        data: model::pattern_bytes(32, value as u8),
    })
}

#[cdk_rsx::update(raw, max_arg_bytes = REQUEST_BYTES)]
pub fn case16(raw: Vec<u8>) -> Vec<u8> {
    execute(raw, |value: u64| model::pattern_text(4096, value as u8))
}

#[cdk_rsx::update(raw, max_arg_bytes = REQUEST_BYTES)]
pub fn case17(raw: Vec<u8>) -> Vec<u8> {
    execute(raw, |value: u64| Blob {
        data: model::pattern_bytes(65536, value as u8),
    })
}

#[cdk_rsx::update(raw, max_arg_bytes = REQUEST_BYTES)]
pub fn case18(raw: Vec<u8>) -> Vec<u8> {
    execute(raw, |value: u64| Blob {
        data: model::pattern_bytes(1048576, value as u8),
    })
}

#[cdk_rsx::update(raw, max_arg_bytes = REQUEST_BYTES)]
pub fn case19(raw: Vec<u8>) -> Vec<u8> {
    execute(raw, |value: BlobReq| Blob { data: value.data })
}

#[cdk_rsx::update(raw, max_arg_bytes = REQUEST_BYTES)]
pub fn case20(raw: Vec<u8>) -> Vec<u8> {
    execute(raw, |value: BlobReq| Blob { data: value.data })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Ack, ProfileOut, Stats};

    fn invoke<T: CandidType, R: CandidType + DeserializeOwned>(
        input: T,
        endpoint: fn(Vec<u8>) -> Vec<u8>,
    ) -> R {
        let request = ::candid::encode_one(input).unwrap();
        ::candid::decode_one(&endpoint(request)).unwrap()
    }

    #[test]
    fn bounded_owned_decode_and_cached_normal_reply_preserve_logical_values() {
        assert_eq!(
            invoke::<_, u64>(u64::MAX, |raw| execute(raw, |value: u64| {
                model::increment(value)
            })),
            0
        );
        let transfer = model::input_transfer(8);
        let expected = model::transfer(transfer.from, transfer.to, transfer.amount, transfer.nonce);
        assert_eq!(
            invoke::<_, Ack>(transfer, |raw| execute(raw, |value: Transfer| {
                model::transfer(value.from, value.to, value.amount, value.nonce)
            })),
            expected
        );
        let request = BlobReq {
            user_id: 42,
            nonce: u64::MAX,
            data: model::pattern_bytes(257, 17),
        };
        let expected = model::scan_bytes(request.nonce, &request.data);
        assert_eq!(
            invoke::<_, Stats>(request, |raw| execute(raw, |value: BlobReq| {
                model::scan_bytes(value.nonce, &value.data)
            })),
            expected
        );
        let profile = Profile {
            user_id: 42,
            flags: 1,
            name: "é".into(),
            bio: "🦀".into(),
            avatar: vec![0x95; 32],
        };
        let expected =
            model::profile_out(profile.user_id, profile.flags, &profile.name, &profile.bio);
        assert_eq!(
            invoke::<_, ProfileOut>(profile, |raw| execute(raw, |value: Profile| {
                model::profile_out(value.user_id, value.flags, &value.name, &value.bio)
            })),
            expected
        );
        assert_eq!(
            invoke::<_, Blob>(255_u64, |raw| execute(raw, |value: u64| Blob {
                data: model::pattern_bytes(32, value as u8),
            }))
            .data,
            model::pattern_bytes(32, 255)
        );
        assert!(decode_owned::<u64>(b"invalid".to_vec()).is_err());
    }
}
