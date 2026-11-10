use super::*;
use crate::tests::{TestRng, hex, jacobian_glv_pippenger, jacobian_pippenger, with_workspace};
use k256::elliptic_curve::bigint::Encoding;
use std::{vec, vec::Vec};

pub(crate) struct Row {
    pub(crate) public: Vec<u8>,
    pub(crate) message: Vec<u8>,
    pub(crate) signature: Vec<u8>,
    pub(crate) py: [u8; 32],
    pub(crate) ry: [u8; 32],
    pub(crate) expected: bool,
}

impl Row {
    pub(crate) fn item(&self) -> Item<'_> {
        Item {
            public_key: &self.public,
            message: &self.message,
            signature: &self.signature,
        }
    }
    pub(crate) fn hinted(&self, nonce: bool) -> HintedItem<'_> {
        HintedItem {
            item: self.item(),
            public_y: &self.py,
            nonce_y: nonce.then_some(self.ry.as_slice()),
        }
    }
}

pub(crate) fn official() -> Vec<Row> {
    include_str!("../../tests/vectors/bip340.csv")
        .lines()
        .skip(1)
        .filter(|s| !s.is_empty())
        .map(|line| {
            let fields: Vec<_> = line.split(',').collect();
            let public = hex(fields[2]);
            let signature = hex(fields[5]);
            Row {
                py: derive_even_y(&public).unwrap_or([0; 32]),
                ry: derive_even_y(signature.get(..32).unwrap_or(&[])).unwrap_or([0; 32]),
                public,
                signature,
                message: hex(fields[4]),
                expected: fields[6] == "TRUE",
            }
        })
        .collect()
}

pub(crate) fn cohort(count: usize, message_len: usize) -> Vec<Row> {
    (0..count)
        .map(|i| {
            let mut secret = [0; 32];
            secret[28..].copy_from_slice(&((i + 1) as u32).to_be_bytes());
            let public = cdk_rsx_crypto_secp256k1::schnorr_public_key(&secret)
                .unwrap()
                .to_vec();
            let message: Vec<_> = (0..message_len)
                .map(|j| (j as u8).wrapping_mul(17).wrapping_add(i as u8))
                .collect();
            let signature = cdk_rsx_crypto_secp256k1::schnorr_sign(&secret, &message, &[37; 32])
                .unwrap()
                .to_vec();
            Row {
                py: derive_even_y(&public).unwrap(),
                ry: derive_even_y(&signature[..32]).unwrap(),
                public,
                message,
                signature,
                expected: true,
            }
        })
        .collect()
}

#[test]
fn official_vectors_match_standard_individual_and_both_checked_lifts() {
    let rows = official();
    assert_eq!(rows.len(), 19);
    for (i, row) in rows.iter().enumerate() {
        assert_eq!(
            matches!(
                cdk_rsx_crypto_secp256k1::schnorr_verify(&row.public, &row.message, &row.signature),
                Ok(true)
            ),
            row.expected
        );
        for nonce in [false, true] {
            let item = row.hinted(nonce);
            for validation in [HintValidation::DirectField, HintValidation::Sec1] {
                assert_eq!(
                    matches!(verify_single_with_validation(item, validation), Ok(true)),
                    row.expected,
                    "single vector{i}, nonce={nonce}, {validation:?}"
                );
                with_workspace(1, |workspace| {
                    for algorithm in [
                        jacobian_pippenger(6),
                        jacobian_glv_pippenger(7),
                        jacobian_glv_pippenger(8),
                    ] {
                        assert_eq!(
                            matches!(
                                verify_batch_with_validation(
                                    &[item],
                                    workspace,
                                    algorithm,
                                    validation
                                ),
                                Ok(true)
                            ),
                            row.expected,
                            "batch vector{i}, nonce={nonce}, {validation:?}"
                        );
                    }
                });
            }
        }
    }
}

#[test]
fn hints_preserve_exact_prepared_points_scalars_and_complete_transcript() {
    let rows = cohort(8, 256);
    let items: Vec<_> = rows.iter().map(Row::item).collect();
    let hinted: Vec<_> = rows
        .iter()
        .enumerate()
        .map(|(i, row)| row.hinted(i % 2 == 0))
        .collect();
    with_workspace(rows.len(), |workspace| {
        let algorithm = jacobian_glv_pippenger(7);
        let original = crate::prepare(&items, workspace, algorithm).unwrap();
        let terms = workspace.terms.to_vec();
        let hint_seed =
            prepare(&hinted, workspace, algorithm, HintValidation::DirectField).unwrap();
        assert_eq!(original, hint_seed);
        assert_eq!(original, crate::transcript_hash(&items).unwrap());
        for (a, b) in terms.iter().zip(workspace.terms.iter()) {
            assert_eq!(a.point, b.point);
            assert_eq!(a.scalar, b.scalar);
        }
        assert_eq!(
            crate::aggregate(workspace, rows.len(), &original, algorithm),
            Ok(true)
        );
        let original_weighted = workspace.terms.to_vec();
        assert_eq!(verify_batch(&hinted, workspace, algorithm), Ok(true));
        for (a, b) in original_weighted.iter().zip(workspace.terms.iter()) {
            assert_eq!(a.point, b.point);
            assert_eq!(a.scalar, b.scalar);
        }
    });
}

#[test]
fn fresh_distinct_cohorts_valid_invalid_mixed_and_complete_fallback_through500() {
    for count in [1, 8, 32, 100, 128, 500] {
        for message_len in [32, 256] {
            let mut rows = cohort(count, message_len);
            for pattern in 0..3 {
                if pattern != 0 {
                    for (i, row) in rows.iter_mut().enumerate() {
                        if (pattern == 2 || i % 3 == 0 || i == count - 1) && row.expected {
                            row.message[0] ^= 1;
                            row.expected = false;
                        }
                    }
                }
                let items: Vec<_> = rows.iter().map(Row::item).collect();
                let all_valid = rows.iter().all(|row| row.expected);
                with_workspace(count, |workspace| {
                    let algorithm = jacobian_glv_pippenger(7);
                    assert_eq!(
                        crate::verify_bip340_batch(&items, workspace, algorithm),
                        Ok(all_valid)
                    );
                    for mode in 0..3 {
                        let hinted: Vec<_> = rows
                            .iter()
                            .enumerate()
                            .map(|(i, row)| row.hinted(mode == 1 || mode == 2 && i % 2 == 0))
                            .collect();
                        for algorithm in [
                            jacobian_pippenger(6),
                            jacobian_glv_pippenger(7),
                            jacobian_glv_pippenger(8),
                        ] {
                            assert_eq!(verify_batch(&hinted, workspace, algorithm), Ok(all_valid));
                        }
                        assert_eq!(
                            verify_batch_randomized(
                                &hinted,
                                workspace,
                                algorithm,
                                &mut TestRng::new()
                            ),
                            Ok(all_valid)
                        );
                        let mut verdicts = vec![!all_valid; count];
                        let report = verify_batch_with_fallback(
                            &hinted,
                            workspace,
                            algorithm,
                            &mut verdicts,
                        )
                        .unwrap();
                        assert_eq!(report.aggregate_attempts, 1);
                        assert_eq!(report.aggregate_accepted, all_valid);
                        assert_eq!(report.individual_checks, if all_valid { 0 } else { count });
                        assert_eq!(
                            report.invalid,
                            rows.iter().filter(|row| !row.expected).count()
                        );
                        for (i, (hint, row)) in hinted.iter().zip(&rows).enumerate() {
                            assert_eq!(
                                verify_single(*hint),
                                Ok(row.expected),
                                "N{count}, len{message_len}, mode{mode}, row{i}"
                            );
                            assert_eq!(verdicts[i], row.expected);
                        }
                    }
                });
            }
        }
    }
}

#[test]
fn arbitrary_message_lengths_match_reference_without_changing_signatures() {
    for len in [
        0, 1, 7, 31, 32, 33, 63, 64, 65, 255, 256, 257, 512, 2048, 8192,
    ] {
        let rows = cohort(8, len);
        let original: Vec<_> = rows.iter().map(|r| r.signature.clone()).collect();
        for nonce in [false, true] {
            let hinted: Vec<_> = rows.iter().map(|r| r.hinted(nonce)).collect();
            with_workspace(rows.len(), |workspace| {
                assert_eq!(
                    verify_batch(&hinted, workspace, jacobian_glv_pippenger(7)),
                    Ok(true)
                );
            });
            for row in &rows {
                assert_eq!(
                    cdk_rsx_crypto_secp256k1::schnorr_verify(
                        &row.public,
                        &row.message,
                        &row.signature
                    ),
                    Ok(true)
                );
                assert_eq!(verify_single(row.hinted(nonce)), Ok(true));
            }
        }
        for (a, b) in rows.iter().zip(original) {
            assert_eq!(a.signature, b);
        }
    }
}

#[test]
fn malformed_hints_canonical_fields_odd_roots_zero_s_and_rng_errors_fail_closed() {
    let rows = cohort(8, 32);
    let row = &rows[0];
    let odd = crate::FIELD_P
        .wrapping_sub(&U256::from_be_slice(&row.py))
        .to_be_bytes();
    assert_ne!(odd[31] & 1, 0);
    let mut odd_sec1 = [4; 65];
    odd_sec1[1..33].copy_from_slice(&row.public);
    odd_sec1[33..].copy_from_slice(&odd);
    assert!(
        PublicKey::from_sec1_bytes(&odd_sec1).is_ok(),
        "odd root remains a valid curve point, but not BIP340's lift"
    );
    let p = crate::FIELD_P.to_be_bytes();
    let zero = [0; 32];
    for bad in [&[][..], &row.py[..31], &odd, &p, &zero] {
        for validation in [HintValidation::DirectField, HintValidation::Sec1] {
            assert_eq!(
                verify_single_with_validation(
                    HintedItem {
                        public_y: bad,
                        ..row.hinted(true)
                    },
                    validation
                ),
                Err(Error::PublicY(0))
            );
            with_workspace(1, |workspace| {
                assert_eq!(
                    verify_batch_with_validation(
                        &[HintedItem {
                            public_y: bad,
                            ..row.hinted(true)
                        }],
                        workspace,
                        jacobian_glv_pippenger(7),
                        validation
                    ),
                    Err(Error::PublicY(0))
                )
            });
        }
    }
    let odd_r = crate::FIELD_P
        .wrapping_sub(&U256::from_be_slice(&row.ry))
        .to_be_bytes();
    for bad in [&[][..], &row.ry[..31], &odd_r, &p, &zero] {
        assert_eq!(
            verify_single(HintedItem {
                nonce_y: Some(bad),
                ..row.hinted(true)
            }),
            Err(Error::NonceY(0))
        );
    }
    let mut zero_s = row.signature.clone();
    zero_s[32..].fill(0);
    for nonce in [false, true] {
        assert_eq!(
            verify_single(HintedItem {
                item: Item {
                    signature: &zero_s,
                    ..row.item()
                },
                ..row.hinted(nonce)
            }),
            Ok(false)
        );
    }
    let mut bad_s = row.signature.clone();
    bad_s[32..].copy_from_slice(&hex(
        "fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141",
    ));
    assert_eq!(
        verify_single(HintedItem {
            item: Item {
                signature: &bad_s,
                ..row.item()
            },
            ..row.hinted(true)
        }),
        Err(Error::Input(crate::Error::Signature(0)))
    );
    with_workspace(rows.len(), |workspace| {
        let mut hinted: Vec<_> = rows.iter().map(|r| r.hinted(true)).collect();
        hinted[1].public_y = &zero;
        hinted[6].nonce_y = Some(&zero);
        let mut rng = TestRng::new();
        assert_eq!(
            verify_batch_randomized(&hinted, workspace, jacobian_glv_pippenger(7), &mut rng),
            Err(Error::PublicY(1))
        );
        assert_eq!(rng.calls, 0);
        let mut verdicts = [true; 8];
        let report = verify_batch_with_fallback(
            &hinted,
            workspace,
            jacobian_glv_pippenger(7),
            &mut verdicts,
        )
        .unwrap();
        assert_eq!(report.individual_checks, 8);
        assert_eq!(report.invalid, 2);
        assert_eq!(verdicts, [true, false, true, true, true, true, false, true]);
        assert_eq!(
            verify_batch(&[row.hinted(true)], workspace, jacobian_glv_pippenger(7)),
            Ok(true),
            "scratch recovers after bad hints"
        );
    });
}

#[test]
fn failed_checked_lifts_preserve_original_x_errors_and_all100_fallback() {
    let rows = cohort(100, 32);
    let row = &rows[37];
    let field_p = crate::FIELD_P.to_be_bytes();
    let zero = [0; 32];
    let odd_public = crate::FIELD_P
        .wrapping_sub(&U256::from_be_slice(&row.py))
        .to_be_bytes();
    for validation in [HintValidation::DirectField, HintValidation::Sec1] {
        for bad_y in [&[][..], &zero, &odd_public, &field_p] {
            assert_eq!(
                points(
                    HintedItem {
                        item: Item {
                            public_key: &field_p,
                            ..row.item()
                        },
                        public_y: bad_y,
                        ..row.hinted(true)
                    },
                    37,
                    validation,
                    true,
                ),
                Err(Error::Input(crate::Error::PublicKey(37)))
            );
        }
        let mut signature = row.signature.clone();
        signature[..32].copy_from_slice(&field_p);
        for nonce_y in [None, Some(&[][..]), Some(&zero[..]), Some(&field_p[..])] {
            let malformed = HintedItem {
                item: Item {
                    signature: &signature,
                    ..row.item()
                },
                nonce_y,
                ..row.hinted(true)
            };
            for lift_nonce in [false, true] {
                assert_eq!(
                    points(malformed, 37, validation, lift_nonce),
                    Err(Error::Input(crate::Error::Signature(37)))
                );
            }
            assert_eq!(
                points(
                    HintedItem {
                        public_y: &zero,
                        ..malformed
                    },
                    37,
                    validation,
                    true,
                ),
                Err(Error::PublicY(37)),
                "public hint is checked before the original nonce x"
            );
        }
    }
    for nonce in [false, true] {
        for malformed_public in [false, true] {
            let mut signature = row.signature.clone();
            signature[..32].copy_from_slice(&field_p);
            let mut items: Vec<_> = rows.iter().map(|r| r.hinted(nonce)).collect();
            items[37].item = if malformed_public {
                Item {
                    public_key: &field_p,
                    ..row.item()
                }
            } else {
                Item {
                    signature: &signature,
                    ..row.item()
                }
            };
            with_workspace(rows.len(), |workspace| {
                let mut verdicts = [false; 100];
                let report = verify_batch_with_fallback(
                    &items,
                    workspace,
                    jacobian_glv_pippenger(8),
                    &mut verdicts,
                )
                .unwrap();
                assert!(!report.aggregate_accepted);
                assert_eq!(report.individual_checks, 100);
                assert_eq!(report.invalid, 1);
                for (i, valid) in verdicts.into_iter().enumerate() {
                    assert_eq!(valid, i != 37);
                }
            });
        }
    }
}
