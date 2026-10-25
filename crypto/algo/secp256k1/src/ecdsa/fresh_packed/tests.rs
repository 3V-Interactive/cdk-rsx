use super::*;
use crate::{
    EcdsaPublicKey, FreshEcdsaWorkspace, Signature, public_key, sha256, sign_prehash,
    verify_fresh_batch_prehash_with_hints, verify_prehash_with_hint,
};
use std::{boxed::Box, vec::Vec};

const MODES: [FreshEcdsaArithmetic; 3] = [
    FreshEcdsaArithmetic::Native,
    FreshEcdsaArithmetic::Jacobian,
    FreshEcdsaArithmetic::JacobianWindow8,
];

fn secret(index: u64) -> [u8; 32] {
    let mut value = [0; 32];
    value[24..].copy_from_slice(&index.to_be_bytes());
    value
}

fn hex(text: &str) -> Vec<u8> {
    text.as_bytes()
        .chunks_exact(2)
        .map(|b| u8::from_str_radix(core::str::from_utf8(b).unwrap(), 16).unwrap())
        .collect()
}

#[test]
fn packed_hundred_distinct_incoming_keys_match_both_encodings_and_fresh_generations() {
    let mut packed = Box::new(PackedFreshEcdsaWorkspace::<100>::default());
    let mut baseline = Box::new(FreshEcdsaWorkspace::<100>::default());
    assert!(packed.storage_bytes() < baseline.storage_bytes());
    for generation in 0..2 {
        let secrets: Vec<_> = (1..=100).map(|i| secret(i + 100 * generation)).collect();
        let keys: Vec<_> = secrets.iter().map(|s| public_key(s).unwrap()).collect();
        let full: Vec<_> = keys
            .iter()
            .map(|k| EcdsaPublicKey::from_sec1(k).unwrap().to_uncompressed())
            .collect();
        let mut digests: Vec<_> = (0..100).map(|i| sha256(&[i])).collect();
        let mut signatures: Vec<_> = secrets
            .iter()
            .zip(&digests)
            .map(|(s, d)| sign_prehash(s, d).unwrap())
            .collect();
        signatures[8] = Signature::from_bytes(&signatures[8])
            .unwrap()
            .opposite_s()
            .to_bytes();
        let hints: Vec<_> = signatures
            .iter()
            .map(|s| Signature::from_bytes(s).unwrap().inverse_hint().to_bytes())
            .collect();
        for (i, digest) in digests.iter_mut().enumerate() {
            if i % 3 == 1 {
                digest[0] ^= 1;
            }
        }
        for compressed in [false, true] {
            let items: Vec<_> = (0..100)
                .map(|i| FreshEcdsaItem {
                    public_key: if compressed { &keys[i] } else { &full[i] },
                    digest: &digests[i],
                    signature: &signatures[i],
                    inverse_hint: &hints[i],
                })
                .collect();
            for policy in [LowSPolicy::AllowHighS, LowSPolicy::RequireLowS] {
                for mode in MODES {
                    let mut actual = [true; 101];
                    let mut expected = [true; 101];
                    verify_fresh_packed_batch_prehash_with_hints(
                        &items,
                        policy,
                        &mut packed,
                        &mut actual,
                        mode,
                    )
                    .unwrap();
                    verify_fresh_batch_prehash_with_hints(
                        &items,
                        policy,
                        &mut baseline,
                        &mut expected,
                        mode,
                    )
                    .unwrap();
                    assert_eq!(
                        actual, expected,
                        "{mode:?} {policy:?} generation={generation}"
                    );
                    for (i, &answer) in actual[..100].iter().enumerate() {
                        assert_eq!(
                            answer,
                            i % 3 != 1 && (i != 8 || policy == LowSPolicy::AllowHighS)
                        );
                    }
                    assert!(actual[100]);
                }
            }
        }
    }
}

#[test]
fn packed_saved_oracles_and_hint_validation_match_independent_ordinary_verifier() {
    let mut workspace = PackedFreshEcdsaWorkspace::<1>::default();
    let mut count = 0;
    for line in include_str!("../../../tests/vectors/independent-ecdsa.csv")
        .lines()
        .skip(1)
    {
        let f: Vec<_> = line.split(',').collect();
        let key = hex(f[1]);
        let digest = hex(f[2]);
        let signature = hex(f[3]);
        let good = Signature::from_bytes(&signature)
            .map(|s| s.inverse_hint().to_bytes())
            .unwrap_or(secret(1));
        for hint in [&good[..], &[0; 32], &[255; 32], &good[..31]] {
            for policy in [LowSPolicy::AllowHighS, LowSPolicy::RequireLowS] {
                let item = FreshEcdsaItem {
                    public_key: &key,
                    digest: &digest,
                    signature: &signature,
                    inverse_hint: hint,
                };
                let expected = verify_prehash_with_hint(&key, &digest, &signature, hint, policy);
                for mode in MODES {
                    let mut output = [true; 2];
                    let result = verify_fresh_packed_batch_prehash_with_hints(
                        &[item],
                        policy,
                        &mut workspace,
                        &mut output,
                        mode,
                    );
                    match expected {
                        Ok(answer) => {
                            assert_eq!(result, Ok(()));
                            assert_eq!(output, [answer, true]);
                        }
                        Err(error) => {
                            assert_eq!(
                                result,
                                Err(BatchError { index: 0, error }),
                                "{} {mode:?}",
                                f[0]
                            );
                            assert_eq!(output, [true; 2]);
                        }
                    }
                }
            }
        }
        count += 1;
    }
    assert_eq!(count, 306);
}

#[test]
fn packed_partial_admission_failure_is_atomic_and_begin_discards_previous_phase() {
    let key = public_key(&secret(17)).unwrap();
    let digest = sha256(b"packed fresh admission");
    let signature = sign_prehash(&secret(17), &digest).unwrap();
    let hint = Signature::from_bytes(&signature)
        .unwrap()
        .inverse_hint()
        .to_bytes();
    let valid = FreshEcdsaItem {
        public_key: &key,
        digest: &digest,
        signature: &signature,
        inverse_hint: &hint,
    };
    let mut workspace = Box::new(PackedFreshEcdsaWorkspace::<100>::default());
    for mode in MODES {
        for (bad, error) in [
            (
                FreshEcdsaItem {
                    public_key: &[255],
                    ..valid
                },
                Error::PublicKey,
            ),
            (
                FreshEcdsaItem {
                    digest: &digest[..31],
                    ..valid
                },
                Error::Digest,
            ),
            (
                FreshEcdsaItem {
                    signature: &signature[..63],
                    ..valid
                },
                Error::Signature,
            ),
            (
                FreshEcdsaItem {
                    inverse_hint: &[0; 32],
                    ..valid
                },
                Error::InverseHint,
            ),
        ] {
            let mut input = [valid; 100];
            input[37] = bad;
            let mut output = [true; 101];
            assert_eq!(
                verify_fresh_packed_batch_prehash_with_hints(
                    &input,
                    LowSPolicy::RequireLowS,
                    &mut workspace,
                    &mut output,
                    mode
                ),
                Err(BatchError { index: 37, error })
            );
            assert_eq!(output, [true; 101]);
            input[37] = valid;
            output.fill(false);
            verify_fresh_packed_batch_prehash_with_hints(
                &input,
                LowSPolicy::RequireLowS,
                &mut workspace,
                &mut output,
                mode,
            )
            .unwrap();
            assert!(output[..100].iter().all(|v| *v));
            assert!(!output[100]);
        }
    }
    let mut output = [true; 101];
    assert_eq!(
        verify_fresh_packed_batch_prehash_with_hints(
            &[valid; 101],
            LowSPolicy::RequireLowS,
            &mut workspace,
            &mut output,
            MODES[0]
        ),
        Err(BatchError {
            index: 101,
            error: Error::BatchCapacity
        })
    );
    assert_eq!(output, [true; 101]);
    assert_eq!(
        verify_fresh_packed_batch_prehash_with_hints(
            &[valid],
            LowSPolicy::RequireLowS,
            &mut workspace,
            &mut [],
            MODES[0]
        ),
        Err(BatchError {
            index: 1,
            error: Error::BatchCapacity
        })
    );
    verify_fresh_packed_batch_prehash_with_hints(
        &[],
        LowSPolicy::RequireLowS,
        &mut workspace,
        &mut output,
        MODES[0],
    )
    .unwrap();
    assert_eq!(output, [true; 101]);
}

#[test]
fn packed_vendor_table_visibility_capacity_and_zero_terms_match_control() {
    let key = k256::PublicKey::from_sec1_bytes(&public_key(&secret(3)).unwrap()).unwrap();
    let reference = k256::NativeVerificationTable::from_public_key(&key);
    let mut factory = k256::PackedNativeVerificationBatchWorkspace::<2>::default();
    assert!(factory.table(0).is_none());
    assert!(factory.push_public_key(&key));
    assert!(factory.table(0).is_none());
    assert!(factory.push_public_key(&key));
    assert!(!factory.push_public_key(&key));
    factory.finish();
    for k in [k256::Scalar::ZERO, k256::Scalar::ONE, -k256::Scalar::ONE] {
        for l in [k256::Scalar::ZERO, k256::Scalar::ONE, -k256::Scalar::ONE] {
            for index in 0..2 {
                assert_eq!(
                    factory
                        .table(index)
                        .unwrap()
                        .lincomb_generator_vartime(&k, &l),
                    reference.lincomb_generator_vartime(&k, &l)
                );
            }
        }
    }
    assert!(!factory.push_public_key(&key));
    assert!(factory.table(usize::MAX).is_none());
    factory.finish();
    factory.begin();
    assert!(factory.table(0).is_none());
    factory.finish();
    assert!(factory.table(0).is_none());
    let mut zero = k256::PackedNativeVerificationBatchWorkspace::<0>::default();
    assert!(!zero.push_public_key(&key));
    zero.finish();
    assert!(zero.table(0).is_none());
}
