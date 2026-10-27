use super::*;
use crate::schnorr_hints::tests::{Row, cohort, official};
use crate::tests::{hex, jacobian_glv_pippenger, with_workspace};
use k256::ProjectivePoint;
use simd_msm::PublicSimdAffine;
use std::{vec, vec::Vec};

fn window(bits: u8) -> Window {
    Window::new(bits).unwrap()
}

pub(super) fn with_radix<T>(
    count: usize,
    params: Params,
    four: bool,
    f: impl FnOnce(&mut RadixWorkspace<'_>) -> T,
) -> T {
    let count = 2 * count + 1;
    let check_count = count + params.columns();
    let slots = if four {
        (4 * count).max(check_count)
    } else {
        check_count
    };
    let mut terms = vec![Term::ZERO; count];
    let mut checks = vec![Term::ZERO; check_count];
    let mut encodings = vec![[0; msm::ENCODING_BYTES]; slots];
    let mut affine = vec![PublicSimdAffine::IDENTITY; slots];
    let mut buckets = vec![PublicSimdPoint::IDENTITY; if four { 512 } else { 128 }];
    f(&mut RadixWorkspace {
        terms: &mut terms,
        checks: &mut checks,
        msm: simd_msm::Workspace {
            encodings: &mut encodings,
            affine: &mut affine,
            buckets: &mut buckets,
        },
    })
}

pub(super) fn encode_points(params: Params, points: &[AffinePoint]) -> Vec<u8> {
    assert_eq!(points.len(), params.columns());
    let mut proof = vec![0; params.proof_bytes()];
    for (i, point) in points.iter().enumerate() {
        encode_affine(i, point, params, &mut proof);
    }
    proof
}

fn split_checks(
    items: &[schnorr_hints::HintedItem<'_>],
    params: Params,
    proof: &[u8],
) -> (bool, bool) {
    with_radix(items.len(), params, false, |workspace| {
        let transcript = prepare(items, params, workspace, window(6)).unwrap();
        let count = 2 * items.len() + 1;
        decode_columns(params, proof, &mut workspace.checks[count..]).unwrap();
        let reconstruction = reconstruction_is_identity(params, &workspace.checks[count..]);
        let relation = relation_is_identity(
            params,
            &workspace.terms[..count],
            &transcript,
            proof,
            workspace.checks,
            &mut workspace.msm,
            window(6),
        )
        .unwrap();
        (reconstruction, relation)
    })
}

#[test]
fn scalar_horner_matches_padded_simd_for_real_columns_identity_and_cancellation() {
    fn padded_simd(params: Params, columns: &[Term]) -> bool {
        let point = |index: usize| {
            PublicSimdPoint::from_affine(
                &PublicSimdAffine::from_affine(&columns[index].point),
                false,
            )
        };
        let mut result = point(params.columns() - 1);
        for column in (0..params.columns() - 1).rev() {
            for _ in 0..params.digit_bits() {
                result = result.double();
            }
            result = result.add(&point(column));
        }
        result.is_identity()
    }
    fn check(params: Params, columns: &[Term], expected: bool) {
        assert_eq!(padded_simd(params, columns), expected);
        assert_eq!(reconstruction_is_identity(params, columns), expected);
    }
    let rows = cohort(3, 32);
    let items: Vec<_> = rows.iter().map(|row| row.hinted(true)).collect();
    for b in [8, 16, 19, 20, 24, 32] {
        let params = Params::new(b, 128).unwrap();
        with_radix(rows.len(), params, true, |workspace| {
            let mut proof = vec![0; params.proof_bytes()];
            prove(&items, params, &mut proof, workspace, window(6)).unwrap();
            let mut columns = vec![Term::ZERO; params.columns()];
            decode_columns(params, &proof, &mut columns).unwrap();
            check(params, &columns, true);
            columns[0].point =
                (ProjectivePoint::from(columns[0].point) + ProjectivePoint::GENERATOR).to_affine();
            check(params, &columns, false);
        });
        let mut columns = vec![Term::ZERO; params.columns()];
        check(params, &columns, true);
        let mut beta_q = ProjectivePoint::GENERATOR;
        for _ in 0..b {
            beta_q = beta_q.double();
        }
        columns[0].point = (-beta_q).to_affine();
        columns[1].point = AffinePoint::GENERATOR;
        check(params, &columns, true);
        columns[0].point = (-beta_q + ProjectivePoint::GENERATOR).to_affine();
        check(params, &columns, false);
        // Equal points exercise the mixed-add doubling case in the scalar
        // chain. Negated cancellation also exercises odd finite Y coordinates.
        columns[0].point = beta_q.to_affine();
        check(params, &columns, false);
        columns[1].point = -AffinePoint::GENERATOR;
        check(params, &columns, true);
        columns.fill(Term::ZERO);
        columns[params.columns() - 1].point = AffinePoint::GENERATOR;
        check(params, &columns, false);
        let mut top_q = ProjectivePoint::GENERATOR;
        for _ in 0..(usize::from(b) * (params.columns() - 1)) {
            top_q = top_q.double();
        }
        columns[0].point = (-top_q).to_affine();
        check(params, &columns, true);
    }
}

#[test]
fn all_parameters_match_original_weighted_equation_and_both_provers_across_windows() {
    let rows = cohort(4, 32);
    let raw: Vec<_> = rows.iter().map(Row::item).collect();
    let hinted: Vec<_> = rows
        .iter()
        .enumerate()
        .map(|(i, row)| row.hinted(i % 2 == 0))
        .collect();
    let expected = with_workspace(rows.len(), |workspace| {
        assert_eq!(
            crate::verify_bip340_batch(&raw, workspace, jacobian_glv_pippenger(7)),
            Ok(true)
        );
        workspace.terms.to_vec()
    });
    for b in [8, 16, 32] {
        for t in [128, 160] {
            let params = Params::new(b, t).unwrap();
            with_radix(rows.len(), params, true, |workspace| {
                let mut proof = vec![0; params.proof_bytes()];
                assert_eq!(
                    prove(&hinted, params, &mut proof, workspace, window(5)),
                    Ok(())
                );
                for (a, b) in workspace.terms.iter().zip(&expected) {
                    assert_eq!(a.point, b.point);
                    assert_eq!(a.scalar, b.scalar);
                }
                // Small independent scalar multiplications check every column,
                // including the generator, separately from either SIMD prover.
                let mut decoded = vec![Term::ZERO; params.columns()];
                decode_columns(params, &proof, &mut decoded).unwrap();
                for (column, term) in decoded.iter().enumerate() {
                    let oracle = expected
                        .iter()
                        .fold(ProjectivePoint::IDENTITY, |sum, term| {
                            let d = digit(&term.scalar.to_bytes().into(), column, params);
                            sum + term.point * Scalar::from(u64::from(d))
                        });
                    assert_eq!(term.point, oracle.to_affine());
                }
                let mut other = vec![0; proof.len()];
                assert_eq!(
                    prove_reference_columns(&hinted, params, &mut other, workspace, window(7)),
                    Ok(())
                );
                assert_eq!(proof, other, "b{b}t{t}: four independent SIMD lanes");
                for w in [5, 6, 7] {
                    assert_eq!(
                        verify(&hinted, params, &proof, workspace, window(w)),
                        Ok(true)
                    );
                }
                assert_eq!(
                    prove(&hinted, params, &mut other, workspace, window(6)),
                    Ok(())
                );
                assert_eq!(proof, other, "MSM window is not a transcript parameter");
            });
        }
    }
}

#[test]
fn official_bip340_vectors_preserve_success_and_failure() {
    let params = Params::new(32, 128).unwrap();
    for (i, row) in official().iter().enumerate() {
        with_radix(1, params, true, |workspace| {
            let mut proof = vec![0; params.proof_bytes()];
            match prove(
                &[row.hinted(true)],
                params,
                &mut proof,
                workspace,
                window(5),
            ) {
                Ok(()) => assert_eq!(
                    verify(&[row.hinted(true)], params, &proof, workspace, window(6)),
                    Ok(row.expected),
                    "vector{i}"
                ),
                Err(Error::Input(_)) => assert!(!row.expected, "valid vector{i} failed parsing"),
                other => panic!("unexpected vector{i} result {other:?}"),
            }
        });
    }
}

#[test]
fn both_checks_are_essential_and_neither_trusts_the_query() {
    let params = Params::new(16, 128).unwrap();
    let mut rows = cohort(3, 32);
    let mut honest = vec![0; params.proof_bytes()];
    with_radix(rows.len(), params, true, |workspace| {
        let items: Vec<_> = rows.iter().map(|r| r.hinted(true)).collect();
        prove(&items, params, &mut honest, workspace, window(6)).unwrap();
    });
    let items: Vec<_> = rows.iter().map(|r| r.hinted(true)).collect();
    assert_eq!(split_checks(&items, params, &honest), (true, true));
    let mut decoded = vec![Term::ZERO; params.columns()];
    decode_columns(params, &honest, &mut decoded).unwrap();
    let mut points: Vec<_> = decoded.iter().map(|term| term.point).collect();
    let mut beta_q = ProjectivePoint::GENERATOR;
    for _ in 0..params.digit_bits() {
        beta_q = beta_q.double();
    }
    points[0] = (ProjectivePoint::from(points[0]) + beta_q).to_affine();
    points[1] = (ProjectivePoint::from(points[1]) - ProjectivePoint::GENERATOR).to_affine();
    let forged = encode_points(params, &points);
    // Delta0=beta*Q, Delta1=-Q preserves Horner exactly. The relation must fail.
    assert_eq!(split_checks(&items, params, &forged), (true, false));
    with_radix(rows.len(), params, true, |workspace| {
        assert_eq!(
            verify(&items, params, &forged, workspace, window(7)),
            Ok(false)
        );
    });
    drop(items);
    rows[1].message[0] ^= 1;
    let items: Vec<_> = rows.iter().map(|r| r.hinted(true)).collect();
    let mut correct_invalid = vec![0; params.proof_bytes()];
    with_radix(rows.len(), params, true, |workspace| {
        prove(&items, params, &mut correct_invalid, workspace, window(6)).unwrap();
        assert_eq!(
            verify(&items, params, &correct_invalid, workspace, window(5)),
            Ok(false)
        );
        assert_eq!(
            verify(&items, params, &honest, workspace, window(5)),
            Ok(false)
        );
    });
    // Correct columns for a nonzero real MSM satisfy the random relation.
    assert_eq!(
        split_checks(&items, params, &correct_invalid),
        (false, true)
    );
    let identity_claim = encode_points(params, &vec![AffinePoint::IDENTITY; params.columns()]);
    assert_eq!(split_checks(&items, params, &identity_claim), (true, false));
    with_radix(rows.len(), params, false, |workspace| {
        assert_eq!(
            verify(&items, params, &identity_claim, workspace, window(6)),
            Ok(false)
        );
    });
}

#[test]
fn proof_points_accept_both_parities_and_only_one_identity_encoding() {
    let params = Params::new(32, 160).unwrap();
    let mut points = vec![AffinePoint::IDENTITY; params.columns()];
    points[0] = AffinePoint::GENERATOR;
    points[1] = -AffinePoint::GENERATOR;
    let canonical = encode_points(params, &points);
    assert_eq!(canonical[63] & 1, 0);
    assert_eq!(canonical[127] & 1, 1);
    let mut decoded = vec![Term::ZERO; params.columns()];
    decode_columns(params, &canonical, &mut decoded).unwrap();
    for (expected, actual) in points.iter().zip(&decoded) {
        assert_eq!(*expected, actual.point);
    }
    let mut bad = canonical.clone();
    bad[128] = 1;
    assert_eq!(
        decode_columns(params, &bad, &mut decoded),
        Err(Error::ProofPoint(2))
    );
    let mut bad = canonical.clone();
    bad[512] &= !(1 << 2);
    assert_eq!(
        decode_columns(params, &bad, &mut decoded),
        Err(Error::ProofPoint(2))
    );
    let mut bad = canonical.clone();
    bad[512] |= 1;
    assert_eq!(
        decode_columns(params, &bad, &mut decoded),
        Err(Error::ProofPoint(0))
    );
    let p = hex("fffffffffffffffffffffffffffffffffffffffffffffffffffffffefffffc2f");
    for offset in [0, 32] {
        let mut bad = canonical.clone();
        bad[offset..offset + 32].copy_from_slice(&p);
        assert_eq!(
            decode_columns(params, &bad, &mut decoded),
            Err(Error::ProofPoint(0))
        );
    }
    let mut bad = canonical.clone();
    bad[63] ^= 2;
    assert_eq!(
        decode_columns(params, &bad, &mut decoded),
        Err(Error::ProofPoint(0))
    );
    assert_eq!(
        decode_columns(params, &canonical[..canonical.len() - 64], &mut decoded),
        Err(Error::ProofLength)
    );
    let mut long = canonical;
    long.push(0);
    assert_eq!(
        decode_columns(params, &long, &mut decoded),
        Err(Error::ProofLength)
    );
}

#[test]
fn fiat_shamir_framing_matches_independent_python_hash_vectors_and_binds_every_byte() {
    // Generated with Python hashlib SHA256, separately spelling the tagged
    // hashing and struct.pack('<HII') framing, not with this implementation.
    let transcript = core::array::from_fn(|i| i as u8);
    for (t, expected_seed, first, last) in [
        (
            128,
            "5e78833eaabd6bfc0be4bda16d80a4e39ad8923fc9a62bf36d924e75b0cad3d5",
            "062a785b0fd01a016cc4ff081b12d3cd",
            "dbd273867ada967dc45e7eea8273a748",
        ),
        (
            160,
            "28d1eb459ddafac0c5f93d2e13fccad7c3d6ba56e593b08e935ee2c71f4aa24e",
            "51a8131bef98b14c18ebfeaddeee5aed6bac8f9b",
            "6f23e2ff118f8445f6f273f347461b30843e58e4",
        ),
    ] {
        let params = Params::new(16, t).unwrap();
        let proof = encode_points(params, &vec![AffinePoint::IDENTITY; params.columns()]);
        let seed = proof_seed(params, 201, &transcript, &proof);
        assert_eq!(seed.as_slice(), hex(expected_seed));
        let coefficients = challenges(params, &seed);
        let width = t as usize / 8;
        assert_eq!(coefficients[0].scalar.to_bytes()[32 - width..], hex(first));
        assert_eq!(coefficients[15].scalar.to_bytes()[32 - width..], hex(last));
        for i in 0..params.columns() {
            for j in 0..i {
                assert_ne!(coefficients[i].scalar, coefficients[j].scalar);
            }
        }
        for byte in 0..proof.len() {
            let mut changed = proof.clone();
            changed[byte] ^= 1;
            assert_ne!(seed, proof_seed(params, 201, &transcript, &changed));
        }
        let mut changed = transcript;
        changed[31] ^= 1;
        assert_ne!(seed, proof_seed(params, 201, &changed, &proof));
        assert_ne!(seed, proof_seed(params, 199, &transcript, &proof));
        assert_ne!(
            seed,
            proof_seed(
                Params::new(16, if t == 128 { 160 } else { 128 }).unwrap(),
                201,
                &transcript,
                &proof
            )
        );
    }
}

#[test]
fn exact_integer_accumulation_hits_every_supported_top_bound_without_field_wrap() {
    for b in 8..=32 {
        for t in [128, 160] {
            let params = Params::new(b, t).unwrap();
            let mut bytes = [0u8; 32];
            bytes[32 - t as usize / 8..].fill(255);
            let maximum = Option::<Scalar>::from(Scalar::from_repr(bytes.into())).unwrap();
            let mut challenge = Challenge::ZERO;
            challenge.scalar = maximum;
            challenge.limbs[..t as usize / 32].fill(u32::MAX);
            let coefficients = [challenge; MAX_COLUMNS];
            // This canonical scalar has every digit maximal except one reduced
            // by two. Unlike n-1, its digit sum approaches the strict c bound.
            let mut almost_all_digits = [255; 32];
            almost_all_digits[15] = 253;
            let almost_all_digits =
                Option::<Scalar>::from(Scalar::from_repr(almost_all_digits.into())).unwrap();
            for original in [
                Scalar::ZERO,
                Scalar::ONE,
                -Scalar::ONE,
                -Scalar::from(3u64),
                almost_all_digits,
            ] {
                let scalar = bounded_coefficient(&original, params, &coefficients).unwrap();
                let expected = (0..params.columns()).fold(Scalar::ZERO, |sum, column| {
                    sum + maximum
                        * Scalar::from(u64::from(digit(
                            &original.to_bytes().into(),
                            column,
                            params,
                        )))
                });
                assert_eq!(scalar, expected);
                if original == almost_all_digits {
                    let bit = params.coefficient_bits() - 1;
                    assert_ne!(
                        scalar.to_bytes()[31 - bit / 8] & (1 << (bit % 8)),
                        0,
                        "b{b}t{t}: maximum must exercise the highest claimed bit"
                    );
                }
            }
            let actual_maximum =
                bounded_coefficient(&almost_all_digits, params, &coefficients).unwrap();
            let top_bits = 256 - usize::from(b) * (params.columns() - 1);
            let digit_sum =
                (params.columns() - 1) as u64 * ((1u64 << b) - 1) + ((1u64 << top_bits) - 1);
            // Also check the mathematical all-maximal-digit bound, though the
            // corresponding 256-bit all-ones original scalar is not canonical.
            let mathematical_maximum = maximum * Scalar::from(digit_sum);
            with_radix(1, params, false, |workspace| {
                for coefficient in [actual_maximum, mathematical_maximum] {
                    for w in [5, 6, 7, 8] {
                        let single = [Term {
                            point: AffinePoint::GENERATOR,
                            scalar: coefficient,
                        }];
                        let actual = simd_msm::weighted_msm_bounded_vartime(
                            &single,
                            &mut workspace.msm,
                            window(w),
                            params.coefficient_bits(),
                        )
                        .unwrap();
                        assert_eq!(
                            actual.to_affine(),
                            (ProjectivePoint::GENERATOR * coefficient).to_affine(),
                            "b{b}t{t} W{w}: final centered carry must survive"
                        );
                        let opposed = [
                            single[0],
                            Term {
                                point: -AffinePoint::GENERATOR,
                                scalar: coefficient - Scalar::ONE,
                            },
                        ];
                        let actual = simd_msm::weighted_msm_bounded_vartime(
                            &opposed,
                            &mut workspace.msm,
                            window(w),
                            params.coefficient_bits(),
                        )
                        .unwrap();
                        assert_eq!(
                            actual.to_affine(),
                            AffinePoint::GENERATOR,
                            "b{b}t{t} W{w}: negative bases retain short positive scalars"
                        );
                    }
                }
            });
        }
    }
}

#[test]
fn final_statements_and_columns_are_bound_and_honest_columns_work_at_both_challenge_widths() {
    let rows = cohort(4, 7);
    let mut items: Vec<_> = rows.iter().map(|r| r.hinted(true)).collect();
    let params = Params::new(32, 128).unwrap();
    with_radix(rows.len(), params, true, |workspace| {
        let mut proof = vec![0; params.proof_bytes()];
        prove(&items, params, &mut proof, workspace, window(6)).unwrap();
        let stronger = Params::new(32, 160).unwrap();
        let transcript =
            crate::hash_transcript_items(items.len(), items.iter().map(|item| item.item));
        assert_ne!(
            proof_seed(params, 9, &transcript, &proof),
            proof_seed(stronger, 9, &transcript, &proof)
        );
        // The witness is the true digit-column sum and is independent of t.
        // The verifier's own t binds its challenges; an honest witness satisfies
        // the exact relation for every challenge, including a different t.
        assert_eq!(
            verify(&items, stronger, &proof, workspace, window(6)),
            Ok(true)
        );
        assert_eq!(
            verify(
                &items,
                Params::new(16, 128).unwrap(),
                &proof,
                workspace,
                window(6)
            ),
            Err(Error::ProofLength)
        );
        items.swap(0, 1);
        assert_eq!(
            verify(&items, params, &proof, workspace, window(6)),
            Ok(false)
        );
        items.swap(0, 1);
        assert_eq!(
            verify(&items[..3], params, &proof, workspace, window(6)),
            Ok(false)
        );
        let mut changed = proof.clone();
        changed.copy_within(0..64, 64);
        assert_eq!(
            verify(&items, params, &changed, workspace, window(6)),
            Ok(false)
        );
        let mut changed = proof.clone();
        for byte in 0..64 {
            changed.swap(byte, 64 + byte);
        }
        assert_eq!(
            verify(&items, params, &changed, workspace, window(6)),
            Ok(false)
        );
    });
}

#[test]
fn bounds_and_caller_scratch_fail_before_effectful_work() {
    for (b, t) in [(0, 128), (4, 128), (64, 128), (16, 127), (16, 256)] {
        assert_eq!(Params::new(b, t), Err(Error::Parameters));
    }
    let rows = cohort(1, 32);
    let item = rows[0].hinted(true);
    for (b, length, maximum) in [(8, 2052, 484), (16, 1026, 492), (32, 513, 496)] {
        let params = Params::new(b, 128).unwrap();
        assert_eq!(params.proof_bytes(), length);
        assert_eq!(params.max_batch(), maximum);
        with_radix(1, params, false, |workspace| {
            let mut proof = vec![0; params.proof_bytes()];
            assert_eq!(
                prove(&[], params, &mut proof, workspace, window(5)),
                Err(Error::BatchSize)
            );
            assert_eq!(
                prove(
                    &vec![item; maximum + 1],
                    params,
                    &mut proof,
                    workspace,
                    window(5)
                ),
                Err(Error::BatchSize)
            );
            assert_eq!(
                verify(
                    &[item],
                    params,
                    &proof[..proof.len() - 1],
                    workspace,
                    window(5)
                ),
                Err(Error::ProofLength)
            );
            assert_eq!(
                prove(&[item], params, &mut proof, workspace, window(8)),
                Err(Error::Workspace)
            );
            prove_reference_columns(&[item], params, &mut proof, workspace, window(5)).unwrap();
            assert_eq!(
                verify(&[item], params, &proof, workspace, window(5)),
                Ok(true)
            );
            let mut short = RadixWorkspace {
                terms: &mut workspace.terms[..2],
                checks: workspace.checks,
                msm: simd_msm::Workspace {
                    encodings: workspace.msm.encodings,
                    affine: workspace.msm.affine,
                    buckets: workspace.msm.buckets,
                },
            };
            assert_eq!(
                prove(&[item], params, &mut proof, &mut short, window(5)),
                Err(Error::Workspace)
            );
        });
    }
}

#[test]
fn qualified_distinct_n100_roundtrip_includes_all_201_original_terms() {
    let rows: Vec<_> = include_str!("../simd_msm/fixtures/qualified-n100.txt")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let fields: Vec<_> = line.split_ascii_whitespace().collect();
            Row {
                public: hex(fields[0]),
                message: hex(fields[1]),
                signature: hex(fields[2]),
                py: hex(fields[3]).try_into().unwrap(),
                ry: hex(fields[4]).try_into().unwrap(),
                expected: true,
            }
        })
        .collect();
    assert_eq!(rows.len(), 100);
    let items: Vec<_> = rows.iter().map(|r| r.hinted(true)).collect();
    let params = Params::new(16, 128).unwrap();
    with_radix(rows.len(), params, true, |workspace| {
        let mut first = vec![0; params.proof_bytes()];
        let mut second = first.clone();
        prove(&items, params, &mut first, workspace, window(6)).unwrap();
        prove_reference_columns(&items, params, &mut second, workspace, window(6)).unwrap();
        assert_eq!(first, second);
        for w in [5, 6, 7] {
            assert_eq!(
                verify(&items, params, &first, workspace, window(w)),
                Ok(true)
            );
        }
        assert_eq!(workspace.terms.len(), 201);
        assert_eq!(workspace.terms[200].point, AffinePoint::GENERATOR);
    });
}

#[test]
fn checkpoint_certificate_matches_exact_horner_and_rejects_untrusted_changes() {
    let rows = cohort(8, 32);
    let items: Vec<_> = rows.iter().map(|r| r.hinted(true)).collect();
    for b in [8, 16, 32] {
        for t in [128, 160] {
            let params = Params::new(b, t).unwrap();
            let mut proof = vec![0; checkpoints::proof_bytes(params)];
            with_radix(items.len(), params, true, |workspace| {
                let (prefix, suffix) = proof.split_at_mut(params.proof_bytes());
                prove(&items, params, prefix, workspace, window(6)).unwrap();
                checkpoints::extend(params, prefix, suffix).unwrap();
            });
            for w in [5, 6, 7, 8] {
                with_radix(items.len(), params, false, |workspace| {
                    assert_eq!(
                        checkpoints::verify(&items, params, &proof, workspace, window(w)),
                        Ok(true)
                    )
                });
            }
            let mut tampered = proof.clone();
            tampered[params.proof_bytes() + 7] ^= 1;
            with_radix(items.len(), params, false, |workspace| {
                assert_ne!(
                    checkpoints::verify(&items, params, &tampered, workspace, window(7)),
                    Ok(true)
                )
            });
            let mut reordered = items.clone();
            reordered.swap(0, 1);
            with_radix(items.len(), params, false, |workspace| {
                assert_ne!(
                    checkpoints::verify(&reordered, params, &proof, workspace, window(7)),
                    Ok(true)
                )
            });
            // Canonical but false checkpoints must fail an exact recurrence,
            // independently of whether their column prefix is a valid proof.
            let count = params.columns() - 2;
            for p in
                proof[params.proof_bytes()..params.proof_bytes() + 64 * count].chunks_exact_mut(64)
            {
                let g = AffinePoint::GENERATOR.to_encoded_point(false);
                p[..32].copy_from_slice(g.x().unwrap());
                p[32..].copy_from_slice(g.y().unwrap());
            }
            proof[params.proof_bytes() + 64 * count..].fill(0);
            with_radix(items.len(), params, false, |workspace| {
                assert_eq!(
                    checkpoints::verify(&items, params, &proof, workspace, window(7)),
                    Ok(false)
                )
            });
        }
    }
}
