use super::*;
use crate::{EcdsaPublicKey, Signature, public_key, sha256, sign_prehash};
use std::{boxed::Box, vec::Vec};

const MODES: [FreshEcdsaArithmetic; 3] = [
    FreshEcdsaArithmetic::Native,
    FreshEcdsaArithmetic::Jacobian,
    FreshEcdsaArithmetic::JacobianWindow8,
];

fn secret(index: u64) -> [u8; 32] {
    let mut secret = [0; 32];
    secret[24..].copy_from_slice(&index.to_be_bytes());
    secret
}
fn hex(value: &str) -> Vec<u8> {
    value
        .as_bytes()
        .chunks_exact(2)
        .map(|bytes| u8::from_str_radix(core::str::from_utf8(bytes).unwrap(), 16).unwrap())
        .collect()
}

#[test]
fn hundred_distinct_unknown_keys_both_sec1_encodings_and_reused_scratch() {
    let mut workspace = Box::new(FreshEcdsaWorkspace::<100>::default());
    for generation in 0..2 {
        let secrets: Vec<_> = (1..=100).map(|i| secret(i + generation * 100)).collect();
        let keys: Vec<_> = secrets
            .iter()
            .map(|secret| public_key(secret).unwrap())
            .collect();
        let uncompressed: Vec<_> = keys
            .iter()
            .map(|key| EcdsaPublicKey::from_sec1(key).unwrap().to_uncompressed())
            .collect();
        let mut digests: Vec<_> = (0..100).map(|i| sha256(&[i])).collect();
        let signatures: Vec<_> = secrets
            .iter()
            .zip(&digests)
            .map(|(secret, digest)| sign_prehash(secret, digest).unwrap())
            .collect();
        let hints: Vec<_> = signatures
            .iter()
            .map(|sig| {
                Signature::from_bytes(sig)
                    .unwrap()
                    .inverse_hint()
                    .to_bytes()
            })
            .collect();
        for (index, digest) in digests.iter_mut().enumerate() {
            if index % 3 == 1 {
                digest[0] ^= 1;
            }
        }
        for compressed in [false, true] {
            let items: Vec<_> = (0..100)
                .map(|i| FreshEcdsaItem {
                    public_key: if compressed {
                        &keys[i]
                    } else {
                        &uncompressed[i]
                    },
                    digest: &digests[i],
                    signature: &signatures[i],
                    inverse_hint: &hints[i],
                })
                .collect();
            for mode in MODES {
                let mut output = [true; 101];
                verify_fresh_batch_prehash_with_hints(
                    &items,
                    LowSPolicy::RequireLowS,
                    &mut workspace,
                    &mut output,
                    mode,
                )
                .unwrap();
                for (index, &actual) in output[..100].iter().enumerate() {
                    assert_eq!(actual, index % 3 != 1);
                }
                assert!(output[100]);
            }
        }
    }
}

#[test]
fn saved_306_oracles_and_error_precedence_match_ordinary_hint_verification() {
    let mut workspace = FreshEcdsaWorkspace::<1>::default();
    let mut count = 0;
    for line in include_str!("../../../tests/vectors/independent-ecdsa.csv")
        .lines()
        .skip(1)
    {
        let fields: Vec<_> = line.split(',').collect();
        let key = hex(fields[1]);
        let digest = hex(fields[2]);
        let signature = hex(fields[3]);
        let hint = Signature::from_bytes(&signature)
            .map(|sig| sig.inverse_hint().to_bytes())
            .unwrap_or(secret(1));
        let expected = match fields[4] {
            "true" => Ok(true),
            "false" => Ok(false),
            "error:PublicKey" => Err(Error::PublicKey),
            "error:Digest" => Err(Error::Digest),
            "error:Signature" => Err(Error::Signature),
            other => panic!("{other}"),
        };
        let items = [FreshEcdsaItem {
            public_key: &key,
            digest: &digest,
            signature: &signature,
            inverse_hint: &hint,
        }];
        for mode in MODES {
            let mut output = [true; 2];
            let result = verify_fresh_batch_prehash_with_hints(
                &items,
                LowSPolicy::AllowHighS,
                &mut workspace,
                &mut output,
                mode,
            );
            match expected {
                Ok(valid) => {
                    assert_eq!(result, Ok(()), "{} {mode:?}", fields[0]);
                    assert_eq!(output, [valid, true]);
                }
                Err(error) => {
                    assert_eq!(
                        result,
                        Err(BatchError { index: 0, error }),
                        "{} {mode:?}",
                        fields[0]
                    );
                    assert_eq!(output, [true; 2]);
                }
            }
        }
        count += 1;
    }
    assert_eq!(count, 306);
}

#[test]
fn malformed_cohort_is_atomic_and_next_fresh_cohort_recovers() {
    let key = public_key(&secret(7)).unwrap();
    let digest = sha256(b"fresh malformed");
    let signature = sign_prehash(&secret(7), &digest).unwrap();
    let hint = Signature::from_bytes(&signature)
        .unwrap()
        .inverse_hint()
        .to_bytes();
    let high = Signature::from_bytes(&signature)
        .unwrap()
        .opposite_s()
        .to_bytes();
    let item = FreshEcdsaItem {
        public_key: &key,
        digest: &digest,
        signature: &signature,
        inverse_hint: &hint,
    };
    let mut workspace = Box::new(FreshEcdsaWorkspace::<100>::default());
    for mode in MODES {
        let mut items = [item; 100];
        let mut output = [true; 100];
        for (changed, expected) in [
            (
                FreshEcdsaItem {
                    public_key: &[0],
                    ..item
                },
                Error::PublicKey,
            ),
            (
                FreshEcdsaItem {
                    digest: &digest[..31],
                    ..item
                },
                Error::Digest,
            ),
            (
                FreshEcdsaItem {
                    signature: &signature[..63],
                    ..item
                },
                Error::Signature,
            ),
            (
                FreshEcdsaItem {
                    inverse_hint: &[0; 32],
                    ..item
                },
                Error::InverseHint,
            ),
            (
                FreshEcdsaItem {
                    signature: &high,
                    ..item
                },
                Error::InverseHint,
            ),
        ] {
            items[37] = changed;
            assert_eq!(
                verify_fresh_batch_prehash_with_hints(
                    &items,
                    LowSPolicy::RequireLowS,
                    &mut workspace,
                    &mut output,
                    mode
                ),
                Err(BatchError {
                    index: 37,
                    error: expected
                })
            );
            assert_eq!(output, [true; 100]);
            items[37] = item;
            verify_fresh_batch_prehash_with_hints(
                &items,
                LowSPolicy::RequireLowS,
                &mut workspace,
                &mut output,
                mode,
            )
            .unwrap();
            assert_eq!(output, [true; 100]);
        }
    }
}

#[test]
fn rfc6979_low_s_policy_wrong_hint_and_range_checks_are_preserved() {
    let mut workspace = FreshEcdsaWorkspace::<1>::default();
    for row in include_str!("../../../tests/vectors/ecdsa-rfc6979.csv")
        .lines()
        .skip(1)
    {
        let fields: Vec<_> = row.split(',').collect();
        let key = hex(fields[5]);
        let digest = hex(fields[1]);
        let low = hex(fields[2]);
        let low_hint = Signature::from_bytes(&low)
            .unwrap()
            .inverse_hint()
            .to_bytes();
        for (signature, low_s) in [(low, true), (hex(fields[3]), false)] {
            let hint = Signature::from_bytes(&signature)
                .unwrap()
                .inverse_hint()
                .to_bytes();
            let item = FreshEcdsaItem {
                public_key: &key,
                digest: &digest,
                signature: &signature,
                inverse_hint: &hint,
            };
            for policy in [LowSPolicy::AllowHighS, LowSPolicy::RequireLowS] {
                for mode in MODES {
                    let mut output = [false];
                    verify_fresh_batch_prehash_with_hints(
                        &[item],
                        policy,
                        &mut workspace,
                        &mut output,
                        mode,
                    )
                    .unwrap();
                    assert_eq!(output, [low_s || policy == LowSPolicy::AllowHighS]);
                    if !low_s {
                        let invalid = FreshEcdsaItem {
                            inverse_hint: &low_hint,
                            ..item
                        };
                        assert_eq!(
                            verify_fresh_batch_prehash_with_hints(
                                &[invalid],
                                policy,
                                &mut workspace,
                                &mut output,
                                mode
                            ),
                            Err(BatchError {
                                index: 0,
                                error: Error::InverseHint
                            })
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn capacity_empty_output_suffix_and_table_factory_lifetime_are_bounded() {
    let mut empty = FreshEcdsaWorkspace::<0>::default();
    let mut output = [true];
    verify_fresh_batch_prehash_with_hints(
        &[],
        LowSPolicy::RequireLowS,
        &mut empty,
        &mut output,
        MODES[0],
    )
    .unwrap();
    assert_eq!(output, [true]);
    let key = public_key(&secret(1)).unwrap();
    let digest = sha256(b"capacity");
    let signature = sign_prehash(&secret(1), &digest).unwrap();
    let hint = Signature::from_bytes(&signature)
        .unwrap()
        .inverse_hint()
        .to_bytes();
    let item = FreshEcdsaItem {
        public_key: &key,
        digest: &digest,
        signature: &signature,
        inverse_hint: &hint,
    };
    let mut small = FreshEcdsaWorkspace::<1>::default();
    for (items, output, index) in [
        (&[item, item][..], &mut [true, true][..], 2),
        (&[item][..], &mut [][..], 1),
    ] {
        assert_eq!(
            verify_fresh_batch_prehash_with_hints(
                items,
                LowSPolicy::RequireLowS,
                &mut small,
                output,
                MODES[0]
            ),
            Err(BatchError {
                index,
                error: Error::BatchCapacity
            })
        );
        assert!(output.iter().all(|&valid| valid));
    }
    let key = k256::PublicKey::from_sec1_bytes(&key).unwrap();
    let mut tables = k256::NativeVerificationBatchWorkspace::<1>::default();
    assert!(tables.table(0).is_none());
    assert!(tables.push_public_key(&key));
    assert!(!tables.push_public_key(&key));
    assert!(tables.table(0).is_none());
    tables.finish();
    assert!(tables.table(0).is_some());
    assert!(tables.table(1).is_none());
    assert!(!tables.push_public_key(&key));
    tables.begin();
    assert!(tables.table(0).is_none());
    tables.finish();
    assert!(tables.table(0).is_none());
}
