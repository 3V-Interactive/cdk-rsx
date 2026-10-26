#[path = "../src/mlkem.rs"]
mod mlkem;
#[path = "../src/mlkem_simd.rs"]
mod mlkem_simd;
use cdk_rsx_crypto_bench_api::{Params, Pattern};
#[test]
fn simd128_feature_gate_and_complete_100_record_outputs() {
    let mut count = 0;
    for case in mlkem_simd::cases() {
        for distinct in [true, false] {
            let patterns = if case.id.contains("decapsulate") {
                &[Pattern::Valid, Pattern::Invalid, Pattern::Mixed][..]
            } else {
                &[Pattern::Valid][..]
            };
            for pattern in patterns {
                let p = Params {
                    message_len: 32,
                    batch: 100,
                    seed: 0x53494d44,
                    pattern: *pattern,
                    distinct,
                };
                if !cdk_rsx_crypto_mlkem::SIMD128_FEATURE_ENABLED {
                    assert!((case.prepare)(&p).is_err());
                    continue;
                }
                let mut op = (case.prepare)(&p).unwrap();
                assert_eq!(op.operations_per_run(), 100);
                assert!(op.check().is_err());
                for visit in [0, 1] {
                    std::hint::black_box(op.run(visit));
                    op.check().unwrap();
                }
                count += 1;
            }
        }
    }
    if cdk_rsx_crypto_mlkem::SIMD128_FEATURE_ENABLED {
        assert_eq!(count, 36);
    }
}
