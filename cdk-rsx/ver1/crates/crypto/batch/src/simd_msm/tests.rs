use super::*;
use crate::schnorr_hints::tests::{Row, cohort, official};
use crate::tests::{jacobian_glv_pippenger, with_workspace};
use k256::elliptic_curve::{bigint::U256, ops::Reduce};
use k256::sha2::{Digest, Sha256};
use k256::{ProjectivePoint, Scalar};
use std::{vec, vec::Vec};

fn qualified_n100() -> Vec<Row> {
    include_str!("fixtures/qualified-n100.txt")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let fields: Vec<_> = line.split_ascii_whitespace().collect();
            let decode = crate::tests::hex;
            Row {
                public: decode(fields[0]),
                message: decode(fields[1]),
                signature: decode(fields[2]),
                py: decode(fields[3]).try_into().unwrap(),
                ry: decode(fields[4]).try_into().unwrap(),
                expected: true,
            }
        })
        .collect()
}

#[test]
fn qualified_saved_n100_full_incoming_schedule_and_scalar_oracle() {
    let mut rows = qualified_n100();
    assert_eq!(rows.len(), 100);
    for pattern in 0..3 {
        for (i, row) in rows.iter_mut().enumerate() {
            if row.expected && (pattern == 2 || pattern == 1 && i % 2 == 0) {
                row.message[0] ^= 1;
                row.expected = false;
            }
        }
        let raw: Vec<_> = rows.iter().map(Row::item).collect();
        let hinted: Vec<_> = rows.iter().map(|r| r.hinted(true)).collect();
        let expected_terms = with_workspace(100, |workspace| {
            assert_eq!(
                crate::verify_bip340_batch(&raw, workspace, jacobian_glv_pippenger(8)),
                Ok(pattern == 0)
            );
            workspace.terms.to_vec()
        });
        let expected = expected_terms
            .iter()
            .fold(ProjectivePoint::IDENTITY, |sum, term| {
                sum + term.point * term.scalar
            });
        for config in [config(7, true), config(8, true), config(6, false)] {
            with_simd(201, config, |workspace| {
                assert_eq!(
                    verify_hinted_batch(&hinted, workspace, config),
                    Ok(pattern == 0)
                );
                for (a, b) in workspace.terms.iter().zip(&expected_terms) {
                    assert_eq!(a.point, b.point);
                    assert_eq!(a.scalar, b.scalar);
                }
                let started = std::time::Instant::now();
                let (point, stats) =
                    weighted_msm_with_stats_vartime(&expected_terms, &mut workspace.msm, config)
                        .unwrap();
                let elapsed = started.elapsed();
                assert_eq!(point.to_projective(), expected);
                let (immediate, immediate_stats) =
                    weighted_msm_scheduled_vartime::<false, false, false>(
                        &expected_terms,
                        &mut workspace.msm,
                        config,
                    )
                    .unwrap();
                assert_eq!(immediate.to_projective(), expected);
                assert_eq!(
                    stats.first_assignments + stats.mixed_lanes,
                    immediate_stats.first_assignments + immediate_stats.mixed_lanes
                );
                assert!(stats.vector_mixed_calls <= immediate_stats.vector_mixed_calls);
                std::println!(
                    "qualified_n100 pattern={pattern} width={} glv={} native_us={} schedule={stats:?} immediate={immediate_stats:?}",
                    config.window.bits(),
                    config.glv,
                    elapsed.as_micros()
                );
            });
        }
    }
}

#[test]
fn deferred_queue_preserves_repeated_equal_opposite_points_and_partial_tails() {
    for count in [0, 1, 3, 4, 5, 15, 16, 17, 31, 33, 65, 201] {
        for form in 0..3 {
            let terms: Vec<_> = (0..count)
                .map(|i| Term {
                    point: match i % 5 {
                        0 => AffinePoint::IDENTITY,
                        1 => AffinePoint::GENERATOR,
                        2 => (-ProjectivePoint::GENERATOR).to_affine(),
                        _ => (ProjectivePoint::GENERATOR * Scalar::from((i % 7 + 2) as u64))
                            .to_affine(),
                    },
                    scalar: match form {
                        0 => Scalar::ONE,
                        1 => -Scalar::ONE,
                        _ => Scalar::from(1u64 << 48),
                    },
                })
                .collect();
            let expected = terms.iter().fold(ProjectivePoint::IDENTITY, |sum, term| {
                sum + term.point * term.scalar
            });
            for width in [2, 3, 7, 8] {
                for glv in [false, true] {
                    let config = config(width, glv);
                    with_simd(count, config, |workspace| {
                        for (deferred, sharded) in
                            [(false, false), (true, false), (false, true), (true, true)]
                        {
                            let actual = match (deferred, sharded) {
                                (true, true) => weighted_msm_scheduled_vartime::<true, true, true>(
                                    &terms,
                                    &mut workspace.msm,
                                    config,
                                ),
                                (true, false) => {
                                    weighted_msm_scheduled_vartime::<true, false, true>(
                                        &terms,
                                        &mut workspace.msm,
                                        config,
                                    )
                                }
                                (false, true) => {
                                    weighted_msm_scheduled_vartime::<false, true, false>(
                                        &terms,
                                        &mut workspace.msm,
                                        config,
                                    )
                                }
                                (false, false) => {
                                    weighted_msm_scheduled_vartime::<false, false, false>(
                                        &terms,
                                        &mut workspace.msm,
                                        config,
                                    )
                                }
                            }
                            .unwrap()
                            .0;
                            assert_eq!(
                                actual.to_projective(),
                                expected,
                                "count{count}/form{form}/w{width}/glv{glv}/defer{deferred}/shard{sharded}"
                            );
                        }
                    });
                }
            }
        }
    }
}

fn config(bits: u8, glv: bool) -> Config {
    Config {
        window: Window::new(bits).unwrap(),
        glv,
    }
}

#[test]
fn borrowed_affine_inputs_match_group_oracle_for_signs_tails_and_z1_fallback() {
    let g = ProjectivePoint::GENERATOR;
    let oracle = [
        ProjectivePoint::IDENTITY,
        g,
        g.double(),
        -g,
        -g.double(),
        g * Scalar::from(3u64),
        g * Scalar::from(4u64),
    ];
    let affine = oracle.map(|p| PublicSimdAffine::from_affine(&p.to_affine()));
    let base = [g, g.double(), ProjectivePoint::IDENTITY, -g];
    let initial = base.map(|p| {
        PublicSimdPoint::from_affine(&PublicSimdAffine::from_affine(&p.to_affine()), false)
    });
    for projective in [false, true] {
        let before = PublicSimdPoint4::from_points(&initial);
        let before = if projective { before.double() } else { before };
        for mask in 0u8..16 {
            let chosen = [1usize, 4, 3, 0];
            let indices = core::array::from_fn(|lane| {
                if mask & (1 << lane) != 0 {
                    chosen[lane]
                } else {
                    usize::MAX
                }
            });
            for negative in 0u8..16 {
                let actual = before
                    .add_affine_masked_indexed(&affine, &indices, mask, negative)
                    .to_points();
                for lane in 0..4 {
                    let mut expected = if projective {
                        base[lane].double()
                    } else {
                        base[lane]
                    };
                    if mask & (1 << lane) != 0 {
                        let input = oracle[chosen[lane]];
                        expected += if negative & (1 << lane) == 0 {
                            input
                        } else {
                            -input
                        };
                    }
                    assert_eq!(
                        actual[lane].to_projective(),
                        expected,
                        "mask{mask}/negative{negative}/projective{projective}/lane{lane}"
                    );
                }
            }
        }
        for chosen in [[1usize, 4, 3, 0], [2, 6, 0, 4], [1, 1, 1, 1]] {
            for count in 0..=4 {
                let mut indices = chosen;
                indices[count..].fill(usize::MAX);
                for negative in 0u8..16 {
                    for checked_z1 in [false, true] {
                        let actual = if checked_z1 {
                            before.add_affine_z1_indexed(&affine, &indices, count, negative)
                        } else {
                            before.add_affine_indexed(&affine, &indices, count, negative)
                        }
                        .to_points();
                        for lane in 0..4 {
                            let mut expected = base[lane];
                            if projective {
                                expected = expected.double();
                            }
                            if lane < count {
                                let input = oracle[chosen[lane]];
                                expected += if negative & (1 << lane) == 0 {
                                    input
                                } else {
                                    -input
                                };
                            }
                            assert_eq!(
                                actual[lane].to_projective(),
                                expected,
                                "projective{projective}/count{count}/negative{negative}/z1{checked_z1}/lane{lane}"
                            );
                        }
                    }
                }
            }
        }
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
            if count > 67 && bits != 7 && bits != 8 {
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
    for count in [1, 8, 32, 100, 128, 256, 500] {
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
                for config in [config(7, true), config(8, true)] {
                    with_simd(2 * count + 1, config, |workspace| {
                        assert_eq!(verify_bip340_batch(&raw, workspace, config), Ok(expected));
                        if len == 32 && pattern == 0 && count >= 100 {
                            let (_, stats) = weighted_msm_with_stats_vartime(
                                workspace.terms,
                                &mut workspace.msm,
                                config,
                            )
                            .unwrap();
                            // W7 crosses the public density bound at N128;
                            // W8 crosses at N256, including both GLV terms
                            // for the extra generator coefficient.
                            let enabled = count == 100 || count == 128 && config.window.bits() == 8;
                            assert_eq!(stats.affine_z1_calls != 0, enabled);
                            std::println!(
                                "density_policy n={count} width={} encodings={} buckets={} affinity={enabled} affine_calls={}",
                                config.window.bits(),
                                config.encodings(2 * count + 1),
                                config.buckets(),
                                stats.affine_z1_calls,
                            );
                        }
                        for nonce in [false, true] {
                            let hinted: Vec<_> = rows.iter().map(|r| r.hinted(nonce)).collect();
                            assert_eq!(
                                verify_hinted_batch(&hinted, workspace, config),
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
        for config in [config(7, true), config(8, true)] {
            with_simd(201, config, |workspace| {
                assert_eq!(
                    verify_hinted_batch(&hinted, workspace, config),
                    Ok(true),
                    "cohort{seed}"
                )
            });
        }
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
