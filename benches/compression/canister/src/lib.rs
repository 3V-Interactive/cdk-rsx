//! Transient staged compression measurements through the ordinary SDK runtime.
#![cfg_attr(
    all(
        feature = "match-probe",
        target_arch = "wasm64",
        target_feature = "simd128"
    ),
    feature(simd_wasm64)
)]
pub mod api;
mod driver;
pub mod root;

#[cfg(feature = "match-probe")]
#[rustfmt::skip]
#[path = "../../../../cdk-rsx/ver1/crates/compression/vendor/lz4_flex/src/block/simd_match.rs"]
mod simd_match_probe;

const SMALL: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 32768,
    allocation: 1048576,
    nodes: 8192,
    depth: 16,
};
// ByteBuf visits once. Probe batches admit at most500 records/4000 fields;
// 32768 nodes covers four native encoding nodes per visited value. The
// conservative decoder allowance covers byte buffers and256-byte DTO visits.
const LARGE: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 2 * 1024 * 1024,
    allocation: 2 * 1024 * 1024 + 8 * (2 * 1024 * 1024 + 32768 * 256),
    nodes: 32768,
    depth: 16,
};

/// Direction pairs compress/decompress: 0/1 LZ4, 2/3 gzip level1, 4/5 gzip level6.
/// single_output is a separately labelled diagnostic checking only the last output.
#[cdk_rsx::update(request_limits=LARGE,response_limits=SMALL)]
fn setup(
    raw: cdk_rsx::wire::bytes::ByteBuf,
    batch: u16,
    direction: u8,
    input_offset: u8,
    output_offset: u8,
    single_output: bool,
) -> api::Setup {
    root::with(|app| {
        app.bench().setup(
            raw.into_vec(),
            batch,
            direction,
            input_offset,
            output_offset,
            single_output,
        )
    })
}

#[cdk_rsx::update(request_limits=LARGE,response_limits=SMALL)]
fn reference(fixture_id: u64, encoded: cdk_rsx::wire::bytes::ByteBuf) -> bool {
    root::with(|app| app.bench().reference(fixture_id, encoded.into_vec()))
}

#[cdk_rsx::update(request_limits=SMALL,response_limits=SMALL)]
fn run(fixture_id: u64, control: bool) -> api::Report {
    let entered = driver::instructions();
    root::with(|app| app.bench().run(fixture_id, control, entered))
}

#[cdk_rsx::query(request_limits=SMALL,response_limits=LARGE)]
fn sample(fixture_id: u64) -> cdk_rsx::wire::bytes::ByteBuf {
    root::read(|app| app.bench().sample(fixture_id))
}

#[cdk_rsx::query(request_limits=SMALL,response_limits=SMALL)]
fn footprint() -> api::Footprint {
    root::read(|app| app.bench().footprint())
}

#[cdk_rsx::update(request_limits=SMALL,response_limits=SMALL)]
fn clear() {
    root::with(|app| app.bench().clear());
}

#[cdk_rsx::update(request_limits=SMALL,response_limits=SMALL)]
fn noop() {}

/// Actual Wasm interoperability, including malformed checked-decode inputs.
#[cdk_rsx::update(request_limits=LARGE,response_limits=LARGE)]
fn probe(cases: Vec<api::Probe>) -> Vec<api::ProbeResult> {
    driver::probe(cases)
}

#[cfg(feature = "match-probe")]
#[cdk_rsx::update(request_limits=SMALL,response_limits=SMALL)]
fn match_probe() -> u32 {
    let mut checked = 0;
    for left in 0..16 {
        for right in 0..16 {
            for mismatch in 0..=65 {
                let mut a = [0u8; 128];
                let mut b = [0u8; 128];
                for index in 0..66 {
                    a[left + index] = (index * 17 + 3) as u8;
                    b[right + index] = a[left + index];
                }
                b[right + mismatch] ^= 1;
                let a = std::hint::black_box(&a[left..left + 66]);
                let b = std::hint::black_box(&b[right..right + 66]);
                assert_eq!(simd_match_probe::count_same_bytes(a, b), mismatch);
                checked += 1;
            }
        }
    }
    checked
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wire_limits_admit_largest_staging_and_probe_cohort() {
        let request = (
            cdk_rsx::wire::bytes::ByteBuf::from(vec![255; 2_000_000]),
            500u16,
            1u8,
            15u8,
            15u8,
            true,
        );
        let bytes = cdk_rsx::wire::encode(&request, LARGE).unwrap();
        let (raw, ..): (cdk_rsx::wire::bytes::ByteBuf, u16, u8, u8, u8, bool) =
            cdk_rsx::wire::decode(&bytes, LARGE).unwrap();
        assert_eq!(raw.len(), 2_000_000);
        let cases = (0..500)
            .map(|_| api::Probe {
                raw: vec![255; 1024].into(),
                encoded: vec![255; 1100].into(),
                input_offset: 15,
                output_offset: 15,
                capacity: 1024,
                compress: true,
            })
            .collect::<Vec<_>>();
        let bytes = cdk_rsx::wire::encode(&(cases,), LARGE).unwrap();
        let (decoded,): (Vec<api::Probe>,) = cdk_rsx::wire::decode(&bytes, LARGE).unwrap();
        assert_eq!(decoded.len(), 500);
    }
}
