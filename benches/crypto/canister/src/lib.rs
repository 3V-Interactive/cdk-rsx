//! Bounded Wire endpoints over the ordinary, prepared SDK runtime.
pub mod api;
mod driver;
mod fresh;
mod fresh_schnorr;
pub mod interop;
pub mod live_symmetric;
mod radix;
pub mod root;

const REQUEST: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 4096,
    allocation: 65536,
    nodes: 1024,
    depth: 12,
};
const RESPONSE: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 262144,
    allocation: 4194304,
    nodes: 131072,
    depth: 16,
};
const LIVE_REQUEST: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 512,
    allocation: 8192,
    nodes: 512,
    depth: 12,
};
const LIVE_RESPONSE: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 4096,
    allocation: 65536,
    nodes: 4096,
    depth: 12,
};
const BULK_REQUEST: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    // Ingress covers both the 500 public-key rows and the 500 hinted records.
    bytes: 131072,
    allocation: 131072 + 8 * (500 * 1414 + 146),
    nodes: 4 * (500 * 134 + 4),
    depth: 16,
};
const BULK_RESPONSE: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 65536,
    allocation: 1048576,
    nodes: 65536,
    depth: 16,
};
const FRESH_REQUEST: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    // One ingress decode covers 500 full hinted SEC1-65 records.
    bytes: 131072,
    allocation: 131072 + 8 * (500 * 2498 + 116),
    nodes: 4 * (500 * 199 + 4),
    depth: 16,
};
const SCHNORR_REQUEST: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    // One ingress decode covers 500 rows with both point hints.
    bytes: 131072,
    allocation: 131072 + 8 * (500 * 1732 + 116),
    nodes: 4 * (500 * 200 + 4),
    depth: 16,
};
// Full fresh P/R-hinted rows plus the largest b8 certificate. Bounds cover
// 105 incoming query rows or 100 update rows, with no cross-call preparation.
const RADIX_REQUEST: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 32768,
    allocation: 4194304,
    nodes: 4 * (105 * 200 + 8),
    depth: 16,
};
const RADIX_RESPONSE: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 32768,
    allocation: 4194304,
    nodes: 4 * (105 * 202 + 64),
    depth: 16,
};
const RADIX_QUERY_RESPONSE: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    // Reply preparation plus sizing and writing the maximum accepted cohort.
    nodes: 1 + 8 * (105 * 202 + 64),
    ..RADIX_RESPONSE
};

#[cdk_rsx::query(request_limits=REQUEST,response_limits=RESPONSE)]
fn cases() -> Vec<api::CaseInfo> {
    cdk_rsx_crypto_bench_cases::cases()
        .iter()
        .map(|case| api::CaseInfo {
            id: case.id.to_owned(),
            description: case.description.to_owned(),
        })
        .collect()
}

#[cdk_rsx::update(request_limits=REQUEST,response_limits=RESPONSE)]
fn setup(
    case_id: String,
    message_len: u32,
    batch: u16,
    seed: u64,
    pattern: u8,
    distinct: bool,
) -> api::Setup {
    root::with(|app| {
        app.bench()
            .setup(&case_id, message_len, batch, seed, pattern, distinct)
    })
}

/// mode 0: no same-message warmup; 1: full same-message warmup; 2: loop control.
#[cdk_rsx::update(request_limits=REQUEST,response_limits=RESPONSE)]
fn run(fixture_id: u64, mode: u8) -> api::Report {
    let entered = driver::instructions();
    root::with(|app| app.bench().run(fixture_id, mode, entered))
}

#[cdk_rsx::update(request_limits=REQUEST,response_limits=RESPONSE)]
fn clear() {
    root::with(|app| app.bench().clear());
}

#[cdk_rsx::update(request_limits=REQUEST,response_limits=RESPONSE)]
fn noop() {}

#[cdk_rsx::query(request_limits=REQUEST,response_limits=RESPONSE)]
fn footprint() -> api::Footprint {
    root::read(|app| app.bench().footprint())
}

#[cdk_rsx::update(request_limits=LIVE_REQUEST,response_limits=LIVE_RESPONSE)]
fn live_prepare_ecdsa(public_key: Vec<u8>) -> api::LivePrepared {
    root::with(|app| app.bench().live_prepare_ecdsa(&public_key))
}

#[cdk_rsx::update(request_limits=LIVE_REQUEST,response_limits=LIVE_RESPONSE)]
fn live_verify_ecdsa(
    key_id: u64,
    digest: [u8; 32],
    signature: Vec<u8>,
    hint: Option<[u8; 32]>,
) -> api::LiveVerified {
    root::with(|app| {
        app.bench()
            .live_verify_ecdsa(key_id, &digest, &signature, hint.as_ref())
    })
}

#[cdk_rsx::update(request_limits=BULK_REQUEST,response_limits=BULK_RESPONSE)]
fn live_prepare_ecdsa_keys(public_keys: Vec<Vec<u8>>) -> api::LivePrepared {
    root::with(|app| app.bench().live_prepare_ecdsa_keys(&public_keys))
}

#[cdk_rsx::update(request_limits=BULK_REQUEST,response_limits=BULK_RESPONSE)]
fn live_verify_ecdsa_bulk(
    generation: u64,
    items: Vec<api::LiveItem>,
    control: bool,
) -> api::LiveBulkVerified {
    root::with(|app| {
        app.bench()
            .live_verify_ecdsa_bulk(generation, &items, control)
    })
}

#[cdk_rsx::update(request_limits=FRESH_REQUEST,response_limits=BULK_RESPONSE)]
fn fresh_verify_ecdsa(
    items: Vec<api::FreshEcdsaItem>,
    backend: u8,
    control: bool,
) -> api::FreshEcdsaReport {
    // Pure call-local work: no root service, cached key, generation or setup.
    fresh::verify(&items, backend, control)
}

#[cdk_rsx::update(request_limits=SCHNORR_REQUEST,response_limits=BULK_RESPONSE)]
fn fresh_verify_schnorr(
    items: Vec<api::FreshSchnorrItem>,
    backend: u8,
    control: bool,
) -> api::FreshSchnorrReport {
    fresh_schnorr::verify(&items, backend, control)
}

#[cdk_rsx::query(request_limits=RADIX_REQUEST,response_limits=RADIX_QUERY_RESPONSE)]
fn fresh_schnorr_radix_query(
    items: Vec<api::FreshSchnorrItem>,
    digit_bits: u8,
    challenge_bits: u16,
    window_bits: u8,
    filter_only: bool,
    prover_mode: u8,
) -> api::RadixQueryReport {
    radix::query(
        &items,
        digit_bits,
        challenge_bits,
        window_bits,
        filter_only,
        prover_mode,
    )
}

#[cdk_rsx::update(request_limits=RADIX_REQUEST,response_limits=RADIX_RESPONSE)]
fn fresh_schnorr_radix_verify(
    items: Vec<api::FreshSchnorrItem>,
    proof: cdk_rsx::wire::bytes::ByteBuf,
    digit_bits: u8,
    challenge_bits: u16,
    window_bits: u8,
) -> api::RadixVerifyReport {
    radix::verify(&items, &proof, digit_bits, challenge_bits, window_bits)
}

#[cdk_rsx::query(request_limits=RADIX_REQUEST,response_limits=RADIX_QUERY_RESPONSE)]
fn fresh_schnorr_radix_fast_query(
    items: Vec<api::FreshSchnorrItem>,
    digit_bits: u8,
    challenge_bits: u16,
    window_bits: u8,
    filter_only: bool,
    prover_mode: u8,
) -> api::RadixQueryReport {
    radix::fast_query(
        &items,
        digit_bits,
        challenge_bits,
        window_bits,
        filter_only,
        prover_mode,
    )
}
#[cdk_rsx::update(request_limits=RADIX_REQUEST,response_limits=RADIX_RESPONSE)]
fn fresh_schnorr_radix_fast_verify(
    items: Vec<api::FreshSchnorrItem>,
    proof: cdk_rsx::wire::bytes::ByteBuf,
    digit_bits: u8,
    challenge_bits: u16,
    window_bits: u8,
) -> api::RadixVerifyReport {
    radix::fast_verify(&items, &proof, digit_bits, challenge_bits, window_bits)
}

#[cfg(feature = "wasm-schnorr-msm-simd")]
const PACKED_REQUEST: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 32768,
    allocation: 262144,
    nodes: 512,
    depth: 8,
};
#[cfg(feature = "wasm-schnorr-msm-simd")]
const PACKED_RESPONSE: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 32768,
    allocation: 262144,
    nodes: 4096,
    depth: 16,
};

#[cfg(feature = "wasm-schnorr-msm-simd")]
const PACKED_QUERY_RESPONSE: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    // Allow both visits to 105 packed rows, the largest checkpoint proof,
    // error and rejected-index vectors, and fixed reply fields.
    allocation: PACKED_RESPONSE.bytes + 16 * (105 * 192 + 3976 + 2 * 105 * 16 + 1024),
    ..PACKED_RESPONSE
};

#[cfg(feature = "wasm-schnorr-msm-simd")]
#[cdk_rsx::query(request_limits=PACKED_REQUEST,response_limits=PACKED_QUERY_RESPONSE)]
fn fresh_schnorr_radix_packed_query(
    records: cdk_rsx::wire::bytes::ByteBuf,
    digit_bits: u8,
    challenge_bits: u16,
    window_bits: u8,
    filter_only: bool,
    prover_mode: u8,
) -> api::PackedRadixQueryReport {
    radix::packed::query(
        &records,
        digit_bits,
        challenge_bits,
        window_bits,
        filter_only,
        prover_mode,
    )
}

#[cfg(feature = "wasm-schnorr-msm-simd")]
#[cdk_rsx::update(request_limits=PACKED_REQUEST,response_limits=PACKED_RESPONSE)]
fn fresh_schnorr_radix_packed_verify(
    records: cdk_rsx::wire::bytes::ByteBuf,
    proof: cdk_rsx::wire::bytes::ByteBuf,
    digit_bits: u8,
    challenge_bits: u16,
    window_bits: u8,
) -> api::RadixVerifyReport {
    radix::packed::verify(&records, &proof, digit_bits, challenge_bits, window_bits)
}

/// Public synthetic laboratory seeds only. Never expose this benchmark as an
/// application signing service. No input or derived key is retained.
#[cdk_rsx::update(request_limits=interop::LIMITS,response_limits=interop::RESPONSE_LIMITS)]
fn interop_signatures(algorithm: u8, rows: Vec<interop::SignRow>) -> interop::SignReport {
    interop::signatures(algorithm, rows)
}

#[cdk_rsx::update(request_limits=interop::LIMITS,response_limits=interop::RESPONSE_LIMITS)]
fn interop_x25519(rows: Vec<interop::DhRow>) -> interop::DhReport {
    interop::agreements(rows)
}

#[cfg(test)]
mod wire_limits_tests {
    use super::*;
    use cdk_rsx::wire::{Error, LimitKind, Limits};

    // The standalone producer shares its budget across sizing and writing.
    const KEY_PRODUCER: Limits = Limits {
        allocation: BULK_REQUEST.bytes + 16 * (500 * 1056 + 144),
        nodes: 8 * (500 * 66 + 4),
        ..BULK_REQUEST
    };
    const BULK_PRODUCER: Limits = Limits {
        allocation: BULK_REQUEST.bytes + 16 * (500 * 1414 + 162),
        nodes: 8 * (500 * 134 + 6),
        ..BULK_REQUEST
    };

    #[test]
    fn bulk_wire_admits_all_500_maximum_width_records_and_key_inputs() {
        let keys = vec![vec![255u8; 65]; 500];
        let encoded = cdk_rsx::wire::encode(&(keys,), KEY_PRODUCER).unwrap();
        let (decoded,): (Vec<Vec<u8>>,) = cdk_rsx::wire::decode(&encoded, BULK_REQUEST).unwrap();
        assert_eq!(decoded.len(), 500);
        let items = (0..500)
            .map(|_| api::LiveItem {
                key_index: u16::MAX,
                digest: [255; 32],
                signature: vec![255; 64],
                hint: Some([255; 32]),
            })
            .collect::<Vec<_>>();
        let request = (u64::MAX, items, true);
        let one_node_short = Limits {
            nodes: BULK_PRODUCER.nodes - 1,
            ..BULK_PRODUCER
        };
        assert_eq!(
            cdk_rsx::wire::encode(&request, one_node_short),
            Err(Error::Limit(LimitKind::Nodes))
        );
        let one_allocation_byte_short = Limits {
            allocation: BULK_PRODUCER.allocation - 1,
            ..BULK_PRODUCER
        };
        assert_eq!(
            cdk_rsx::wire::encode(&request, one_allocation_byte_short),
            Err(Error::Limit(LimitKind::Allocation))
        );
        let encoded = cdk_rsx::wire::encode(&request, BULK_PRODUCER).unwrap();
        assert!(encoded.len() <= 131072);
        let (_, decoded, control): (u64, Vec<api::LiveItem>, bool) =
            cdk_rsx::wire::decode(&encoded, BULK_REQUEST).unwrap();
        assert!(control);
        assert_eq!(decoded.len(), 500);
        let reply = api::LiveBulkVerified {
            ok: true,
            error: String::new(),
            control: false,
            logical_operations: 500,
            verified: vec![true; 500],
            item_errors: vec![2; 500],
            body_instructions: u64::MAX,
        };
        let encoded = cdk_rsx::wire::encode(&reply, BULK_RESPONSE).unwrap();
        let decoded: api::LiveBulkVerified =
            cdk_rsx::wire::decode(&encoded, BULK_RESPONSE).unwrap();
        assert_eq!(decoded.verified.len(), 500);
    }
}

#[cdk_rsx::update(request_limits=live_symmetric::api::RECORD_REQUEST,response_limits=live_symmetric::api::OPEN_RECORD_RESPONSE)]
fn fresh_open_symmetric(
    request: live_symmetric::api::RecordRequest,
) -> live_symmetric::api::RecordReport {
    live_symmetric::open_records(request)
}

#[cdk_rsx::update(request_limits=live_symmetric::api::PACKED_REQUEST,response_limits=live_symmetric::api::OPEN_RESPONSE)]
fn fresh_open_symmetric_packed(
    request: live_symmetric::api::PackedRequest,
) -> live_symmetric::api::PackedReport {
    live_symmetric::open_packed(request)
}
