//! A private small native harness can include this file with only hash and
//! bench-api dependencies. Root compilation can run it as an integration test.
#[path = "../src/user_kdf_blake3_simd.rs"]
mod candidate;
#[path = "../src/user_kdf_blake3.rs"]
mod generic_controls;

#[test]
fn paired_cohorts_match_full_outputs_checksums_counts_and_actual_scalar_tails() {
    use cdk_rsx_crypto_bench_api::{Params, Pattern};
    for batch in [1, 3, 4, 5, 7, 8, 31, 32, 99, 100, 101, 128, 500] {
        for seed in [1u64, 0x2468_1234] {
            for distinct in [false, true] {
                let params = Params {
                    message_len: 32,
                    batch,
                    seed,
                    distinct,
                    pattern: Pattern::Valid,
                };
                let mut expected = [None; 2];
                for case in candidate::cases() {
                    let population = usize::from(case.id.contains(".shared-master."));
                    let mut operation = (case.prepare)(&params).unwrap();
                    assert_eq!(operation.operations_per_run(), batch);
                    for iteration in 0..2 {
                        let checksum = operation.run(iteration);
                        operation.check().unwrap();
                        if let Some(expected) = expected[population] {
                            assert_eq!(checksum, expected, "{}, N{batch}", case.id);
                        } else {
                            expected[population] = Some(checksum);
                        }
                    }
                }
                assert!(expected.iter().all(Option::is_some));
            }
        }
    }
}

#[test]
fn invalid_fixture_bounds_reject_before_admission() {
    use cdk_rsx_crypto_bench_api::{Params, Pattern};
    for (message_len, batch) in [(31, 100), (33, 100), (32, 0), (32, 501)] {
        let p = Params {
            message_len,
            batch,
            seed: 1,
            distinct: true,
            pattern: Pattern::Valid,
        };
        for case in candidate::cases() {
            assert!((case.prepare)(&p).is_err());
        }
    }
}

#[test]
fn contextual_parts_match_existing_generic_domain_in_call_pairs() {
    use cdk_rsx_crypto_bench_api::{Params, Pattern};
    for population in ["distinct-secret", "shared-master"] {
        let reference_id = format!("user-key.blake3-derive.{population}.domain-in-call-simd4");
        let candidate_id =
            format!("user-key.blake3-derive.{population}.domain-in-call-direct-parts-simd4");
        let reference = generic_controls::cases()
            .into_iter()
            .find(|case| case.id == reference_id)
            .unwrap();
        let candidate = candidate::cases()
            .into_iter()
            .find(|case| case.id == candidate_id)
            .unwrap();
        for batch in [1, 3, 4, 7, 100, 500] {
            let p = Params {
                message_len: 32,
                batch,
                seed: 1,
                distinct: true,
                pattern: Pattern::Valid,
            };
            let mut reference = (reference.prepare)(&p).unwrap();
            let mut candidate = (candidate.prepare)(&p).unwrap();
            assert_eq!(reference.operations_per_run(), batch);
            assert_eq!(candidate.operations_per_run(), batch);
            for call in 0..2 {
                assert_eq!(reference.run(call), candidate.run(call));
                reference.check().unwrap();
                candidate.check().unwrap();
            }
        }
    }
}
