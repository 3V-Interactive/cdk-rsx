//! Ordinary typed SDK endpoints using the SDK's Wire codec.
use crate::model::{
    self, Ack, Blob, BlobReq, Hash, Profile, ProfileOut, Rows, Stats, Transfer, Triple,
};
use cdk_rsx::wire::LARGE_PAYLOAD_LIMITS;

#[cdk_rsx::update(request_limits = LARGE_PAYLOAD_LIMITS, response_limits = LARGE_PAYLOAD_LIMITS)]
pub fn case01(value: u64) -> u64 {
    model::increment(value)
}

#[cdk_rsx::update(request_limits = LARGE_PAYLOAD_LIMITS, response_limits = LARGE_PAYLOAD_LIMITS)]
pub fn case02(value: Transfer) -> Ack {
    model::transfer(value.from, value.to, value.amount, value.nonce)
}

#[cdk_rsx::update(request_limits = LARGE_PAYLOAD_LIMITS, response_limits = LARGE_PAYLOAD_LIMITS)]
pub fn case03(value: Hash) -> [u8; 32] {
    model::hash_digest(value.nonce, value.digest)
}

#[cdk_rsx::update(request_limits = LARGE_PAYLOAD_LIMITS, response_limits = LARGE_PAYLOAD_LIMITS)]
pub fn case04(value: String) -> String {
    value
}

#[cdk_rsx::update(request_limits = LARGE_PAYLOAD_LIMITS, response_limits = LARGE_PAYLOAD_LIMITS)]
pub fn case05(value: String) -> Stats {
    model::stats(
        value.len(),
        model::fnv_update(model::fnv_start(0), value.as_bytes()),
        0,
    )
}

#[cdk_rsx::update(request_limits = LARGE_PAYLOAD_LIMITS, response_limits = LARGE_PAYLOAD_LIMITS)]
pub fn case06(value: BlobReq) -> Stats {
    model::scan_bytes(value.nonce, &value.data)
}

#[cdk_rsx::update(request_limits = LARGE_PAYLOAD_LIMITS, response_limits = LARGE_PAYLOAD_LIMITS)]
pub fn case07(value: BlobReq) -> Stats {
    model::scan_bytes(value.nonce, &value.data)
}

#[cdk_rsx::update(request_limits = LARGE_PAYLOAD_LIMITS, response_limits = LARGE_PAYLOAD_LIMITS)]
pub fn case08(value: BlobReq) -> Ack {
    model::admit_user(value.user_id, value.nonce)
}

#[cdk_rsx::update(request_limits = LARGE_PAYLOAD_LIMITS, response_limits = LARGE_PAYLOAD_LIMITS)]
pub fn case09(value: BlobReq) -> Stats {
    let bytes = &value.data[..256];
    model::stats(
        bytes.len(),
        model::fnv_update(model::fnv_start(value.nonce), bytes),
        0,
    )
}

#[cdk_rsx::update(request_limits = LARGE_PAYLOAD_LIMITS, response_limits = LARGE_PAYLOAD_LIMITS)]
pub fn case10(value: Triple) -> Stats {
    let bytes = &value.middle[131071..135167];
    model::stats(
        bytes.len(),
        model::fnv_update(model::fnv_start(value.nonce), bytes),
        0,
    )
}

#[cdk_rsx::update(request_limits = LARGE_PAYLOAD_LIMITS, response_limits = LARGE_PAYLOAD_LIMITS)]
pub fn case11(value: Profile) -> ProfileOut {
    model::profile_out(value.user_id, value.flags, &value.name, &value.bio)
}

#[cdk_rsx::update(request_limits = LARGE_PAYLOAD_LIMITS, response_limits = LARGE_PAYLOAD_LIMITS)]
pub fn case12(value: Profile) -> Ack {
    model::admit_profile(value.user_id, value.flags)
}

#[cdk_rsx::update(request_limits = LARGE_PAYLOAD_LIMITS, response_limits = LARGE_PAYLOAD_LIMITS)]
pub fn case13(value: Rows) -> Stats {
    model::scan_rows(value.nonce, value.count, &value.rows)
}

#[cdk_rsx::update(request_limits = LARGE_PAYLOAD_LIMITS, response_limits = LARGE_PAYLOAD_LIMITS)]
pub fn case14(value: Rows) -> Ack {
    model::admit_rows(value.nonce, value.count)
}

#[cdk_rsx::update(request_limits = LARGE_PAYLOAD_LIMITS, response_limits = LARGE_PAYLOAD_LIMITS)]
pub fn case15(value: u64) -> Blob {
    Blob {
        data: model::pattern_bytes(32, value as u8),
    }
}

#[cdk_rsx::update(request_limits = LARGE_PAYLOAD_LIMITS, response_limits = LARGE_PAYLOAD_LIMITS)]
pub fn case16(value: u64) -> String {
    model::pattern_text(4096, value as u8)
}

#[cdk_rsx::update(request_limits = LARGE_PAYLOAD_LIMITS, response_limits = LARGE_PAYLOAD_LIMITS)]
pub fn case17(value: u64) -> Blob {
    Blob {
        data: model::pattern_bytes(65536, value as u8),
    }
}

#[cdk_rsx::update(request_limits = LARGE_PAYLOAD_LIMITS, response_limits = LARGE_PAYLOAD_LIMITS)]
pub fn case18(value: u64) -> Blob {
    Blob {
        data: model::pattern_bytes(1048576, value as u8),
    }
}

#[cdk_rsx::update(request_limits = LARGE_PAYLOAD_LIMITS, response_limits = LARGE_PAYLOAD_LIMITS)]
pub fn case19(value: BlobReq) -> Blob {
    Blob { data: value.data }
}

#[cdk_rsx::update(request_limits = LARGE_PAYLOAD_LIMITS, response_limits = LARGE_PAYLOAD_LIMITS)]
pub fn case20(value: BlobReq) -> Blob {
    Blob { data: value.data }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_typed_bulk_request_uses_the_byte_adapter_and_roundtrips() {
        let input = BlobReq {
            user_id: 42,
            nonce: u64::MAX,
            data: model::pattern_bytes(257, 19),
        };
        let limits = cdk_rsx::wire::Limits {
            bytes: 1024,
            allocation: 65536,
            nodes: 64,
            depth: 16,
        };
        let encoded = cdk_rsx::wire::encode(&(input.clone(),), limits).unwrap();
        let (decoded,): (BlobReq,) = cdk_rsx::wire::decode(&encoded, limits).unwrap();
        assert_eq!(decoded, input);
        assert_eq!(
            model::scan_bytes(decoded.nonce, &decoded.data),
            model::scan_bytes(input.nonce, &input.data)
        );
    }
}
