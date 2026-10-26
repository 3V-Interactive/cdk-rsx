use super::*;
use crate::schnorr_hints::tests::{Row, cohort, official};
use crate::tests::{jacobian_glv_pippenger, with_workspace};
use k256::elliptic_curve::{bigint::U256, ops::Reduce};
use k256::sha2::{Digest, Sha256};
use k256::{ProjectivePoint, Scalar};
use std::{vec, vec::Vec};

fn config(bits: u8, glv: bool) -> Config {
    Config {
        window: Window::new(bits).unwrap(),
        glv,
    }
}
fn with_simd<T>(terms: usize, config: Config, run: impl FnOnce(&mut BatchWorkspace<'_>) -> T) -> T {
    let mut term = vec![Term::ZERO; terms];
    let mut encodings = vec![[0; msm::ENCODING_BYTES]; config.encodings(terms)];
    let mut affine = vec![PublicSimdAffine::IDENTITY; config.encodings(terms)];
    let mut buckets = vec![PublicSimdPoint::IDENTITY; config.buckets()];
    run(&mut BatchWorkspace {
        terms: &mut term,
        msm: Workspace {
            encodings: &mut encodings,
            affine: &mut affine,
            buckets: &mut buckets,
        },
    })
}

#[test]
fn simd_msm_matches_naive_full_width_terms_windows_and_capacity_edges() {
    for count in [0usize, 1, 2, 3, 4, 5, 17, 67, 201, 1001] {
        let terms: Vec<_> = (0..count)
            .map(|i| {
                let hash = Sha256::digest((i as u64).to_le_bytes());
                let mut scalar = <Scalar as Reduce<U256>>::reduce_bytes(&hash);
                if i % 11 == 0 {
                    scalar = Scalar::ZERO;
                }
                if i % 13 == 0 {
                    scalar = -Scalar::ONE;
                }
                let mut point = ProjectivePoint::GENERATOR * Scalar::from((i % 29 + 1) as u64);
                if i % 7 == 0 {
                    point = -point;
                }
                if i % 19 == 0 {
                    point = ProjectivePoint::IDENTITY;
                }
                Term {
                    point: point.to_affine(),
                    scalar,
                }
            })
            .collect();
        let expected = terms.iter().fold(ProjectivePoint::IDENTITY, |sum, term| {
            sum + term.point * term.scalar
        });
        for bits in 2..=8 {
            if count > 67 && bits != 7 {
                continue;
            }
            for glv in [false, true] {
                let config = config(bits, glv);
                with_simd(count, config, |workspace| {
                    let (actual, stats) =
                        weighted_msm_with_stats_vartime(&terms, &mut workspace.msm, config)
                            .unwrap();
                    assert_eq!(
                        actual.to_projective(),
                        expected,
                        "terms{count}, bits{bits}, glv{glv}"
                    );
                    assert_eq!(stats.prepared_affines, config.encodings(count));
                    if count == 201 {
                        assert!(
                            stats.vector_mixed_calls > 0
                                && stats.mixed_lanes > stats.vector_mixed_calls
                        );
                    }
                });
            }
        }
    }
    let config = config(7, true);
    with_simd(1, config, |workspace| {
        assert!(matches!(
            weighted_msm_vartime(&vec![Term::ZERO; 1002], &mut workspace.msm, config),
            Err(msm::Error::Capacity)
        ));
        assert!(matches!(
            weighted_msm_vartime(&[Term::ZERO; 2], &mut workspace.msm, config),
            Err(msm::Error::Capacity)
        ));
    });
}

#[test]
fn simd_bip340_official_vectors_and_exact_full_field_weights_match_qualified_kernel() {
    for (i, row) in official().iter().enumerate() {
        for config in [config(6, false), config(7, true), config(8, true)] {
            with_simd(3, config, |workspace| {
                assert_eq!(
                    matches!(
                        verify_bip340_batch(&[row.item()], workspace, config),
                        Ok(true)
                    ),
                    row.expected,
                    "raw vector{i}"
                );
                for nonce in [false, true] {
                    assert_eq!(
                        matches!(
                            verify_hinted_batch(&[row.hinted(nonce)], workspace, config),
                            Ok(true)
                        ),
                        row.expected,
                        "hinted vector{i}"
                    );
                }
            });
        }
    }
    let rows = cohort(100, 32);
    let raw: Vec<_> = rows.iter().map(Row::item).collect();
    let hinted: Vec<_> = rows.iter().map(|r| r.hinted(true)).collect();
    let expected = with_workspace(rows.len(), |workspace| {
        assert_eq!(
            crate::verify_bip340_batch(&raw, workspace, jacobian_glv_pippenger(7)),
            Ok(true)
        );
        workspace.terms.to_vec()
    });
    with_simd(201, config(7, true), |workspace| {
        assert_eq!(
            verify_hinted_batch(&hinted, workspace, config(7, true)),
            Ok(true)
        );
        for (actual, expected) in workspace.terms.iter().zip(&expected) {
            assert_eq!(actual.point, expected.point);
            assert_eq!(actual.scalar, expected.scalar);
        }
        let (_, stats) =
            weighted_msm_with_stats_vartime(workspace.terms, &mut workspace.msm, config(7, true))
                .unwrap();
        std::println!("simd_n100_schedule={stats:?}");
        assert!(stats.vector_mixed_calls > 0);
    });
}

#[test]
fn simd_fresh_distinct_cohorts_and_bad_hints_preserve_every_verdict_through500() {
    for count in [1, 8, 32, 100, 128, 500] {
        for len in [32, 256] {
            let mut rows = cohort(count, len);
            for pattern in 0..3 {
                for (i, row) in rows.iter_mut().enumerate() {
                    if (pattern == 2 || pattern == 1 && (i % 3 == 0 || i == count - 1))
                        && row.expected
                    {
                        row.message[0] ^= 1;
                        row.expected = false;
                    }
                }
                let expected = rows.iter().all(|r| r.expected);
                let raw: Vec<_> = rows.iter().map(Row::item).collect();
                with_simd(2 * count + 1, config(7, true), |workspace| {
                    assert_eq!(
                        verify_bip340_batch(&raw, workspace, config(7, true)),
                        Ok(expected)
                    );
                    for nonce in [false, true] {
                        let hinted: Vec<_> = rows.iter().map(|r| r.hinted(nonce)).collect();
                        assert_eq!(
                            verify_hinted_batch(&hinted, workspace, config(7, true)),
                            Ok(expected)
                        );
                        for (hint, row) in hinted.iter().zip(&rows) {
                            assert_eq!(schnorr_hints::verify_single(*hint), Ok(row.expected));
                        }
                    }
                });
            }
        }
    }
    let rows = cohort(100, 32);
    let mut hinted: Vec<_> = rows.iter().map(|r| r.hinted(true)).collect();
    hinted[37].public_y = &[];
    with_simd(201, config(7, true), |workspace| {
        assert_eq!(
            verify_hinted_batch(&hinted, workspace, config(7, true)),
            Err(schnorr_hints::Error::PublicY(37))
        )
    });
}

#[test]
fn simd_many_distinct_hundred_person_cohorts_and_message_boundaries_match() {
    for seed in 0..12u32 {
        let rows: Vec<_> = (1..=100u32)
            .map(|i| {
                let mut secret = [0; 32];
                secret[28..].copy_from_slice(&(seed * 100 + i).to_be_bytes());
                let message = vec![seed as u8; if seed < 10 { 32 } else { 256 }];
                let public = cdk_rsx_crypto_secp256k1::schnorr_public_key(&secret)
                    .unwrap()
                    .to_vec();
                let signature =
                    cdk_rsx_crypto_secp256k1::schnorr_sign(&secret, &message, &[seed as u8; 32])
                        .unwrap()
                        .to_vec();
                Row {
                    py: schnorr_hints::derive_even_y(&public).unwrap(),
                    ry: schnorr_hints::derive_even_y(&signature[..32]).unwrap(),
                    public,
                    message,
                    signature,
                    expected: true,
                }
            })
            .collect();
        let hinted: Vec<_> = rows.iter().map(|r| r.hinted(true)).collect();
        with_simd(201, config(7, true), |workspace| {
            assert_eq!(
                verify_hinted_batch(&hinted, workspace, config(7, true)),
                Ok(true),
                "cohort{seed}"
            )
        });
    }
    for len in [0, 1, 31, 33, 63, 64, 65, 255, 257, 512, 2048, 8192] {
        let rows = cohort(8, len);
        let hinted: Vec<_> = rows.iter().map(|r| r.hinted(true)).collect();
        with_simd(17, config(7, true), |workspace| {
            assert_eq!(
                verify_hinted_batch(&hinted, workspace, config(7, true)),
                Ok(true)
            )
        });
    }
}
