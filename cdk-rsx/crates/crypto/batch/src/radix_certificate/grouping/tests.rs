use super::*;
use crate::radix_certificate::{prove, verify};
use crate::schnorr_hints::{derive_even_y, tests::Row};
use k256::{AffinePoint, ProjectivePoint};
use simd_msm::PublicSimdAffine;
use std::{vec, vec::Vec};

fn window(bits: u8) -> Window {
    Window::new(bits).unwrap()
}

fn with_scratch<T>(
    count: usize,
    params: Params,
    run: impl FnOnce(&mut RadixWorkspace<'_>) -> T,
) -> T {
    let count = 2 * count + 1;
    let checks_count = count + params.columns();
    let slots = checks_count.max(4 * count);
    let mut terms = vec![Term::ZERO; count];
    let mut checks = vec![Term::ZERO; checks_count];
    let mut encodings = vec![[0; msm::ENCODING_BYTES]; slots];
    let mut affine = vec![PublicSimdAffine::IDENTITY; slots];
    let mut buckets = vec![PublicSimdPoint::IDENTITY; 512];
    run(&mut RadixWorkspace {
        terms: &mut terms,
        checks: &mut checks,
        msm: simd_msm::Workspace {
            encodings: &mut encodings,
            affine: &mut affine,
            buckets: &mut buckets,
        },
    })
}

fn rows_for_keys(keys: &[usize]) -> Vec<Row> {
    keys.iter()
        .enumerate()
        .map(|(i, key)| {
            let mut secret = [0; 32];
            secret[28..].copy_from_slice(&((*key + 1) as u32).to_be_bytes());
            let public = cdk_rsx_crypto_secp256k1::schnorr_public_key(&secret)
                .unwrap()
                .to_vec();
            let message: Vec<_> = (0..32)
                .map(|j| (i as u8).wrapping_add((j as u8).wrapping_mul(17)))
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
fn grouping_preserves_proof_bytes_for_ten_shared_91_unique_ten_groups_and_distinct() {
    for keys in [
        vec![0; 10],
        (0..100).map(|i| if i < 10 { 0 } else { i - 9 }).collect(),
        (0..100).map(|i| i / 10).collect(),
        (0..100).collect(),
    ] {
        let rows = rows_for_keys(&keys);
        let items: Vec<_> = rows.iter().map(|row| row.hinted(true)).collect();
        let params = Params::new(16, 128).unwrap();
        with_scratch(rows.len(), params, |workspace| {
            let mut ordinary = vec![0; params.proof_bytes()];
            let mut grouped = ordinary.clone();
            prove(&items, params, &mut ordinary, workspace, window(6)).unwrap();
            prove_grouped(&items, params, &mut grouped, workspace, window(6)).unwrap();
            assert_eq!(ordinary, grouped);
            for w in [5, 6, 7, 8] {
                assert_eq!(
                    verify_grouped(&items, params, &grouped, workspace, window(w)),
                    Ok(true)
                );
                assert_eq!(
                    verify(&items, params, &grouped, workspace, window(w)),
                    Ok(true)
                );
            }
        });
    }
}

#[test]
fn grouping_partial_top_columns_and_noncontiguous_order_match_original_columns() {
    let keys: Vec<_> = (0..20).map(|i| i % 2).collect();
    let rows = rows_for_keys(&keys);
    let mut items: Vec<_> = rows.iter().map(|row| row.hinted(true)).collect();
    for b in [8, 16, 19, 20, 24, 32] {
        for t in [128, 160] {
            let params = Params::new(b, t).unwrap();
            with_scratch(rows.len(), params, |workspace| {
                let mut ordinary = vec![0; params.proof_bytes()];
                let mut grouped = ordinary.clone();
                prove(&items, params, &mut ordinary, workspace, window(7)).unwrap();
                for w in [2, 6, 8] {
                    prove_grouped(&items, params, &mut grouped, workspace, window(w)).unwrap();
                    assert_eq!(ordinary, grouped, "b{b} t{t} W{w}");
                    assert_eq!(
                        verify_grouped(&items, params, &grouped, workspace, window(w)),
                        Ok(true)
                    );
                }
                items.swap(0, 3);
                assert_eq!(
                    verify_grouped(&items, params, &ordinary, workspace, window(7)),
                    Ok(false)
                );
                prove(&items, params, &mut ordinary, workspace, window(7)).unwrap();
                prove_grouped(&items, params, &mut grouped, workspace, window(6)).unwrap();
                assert_eq!(ordinary, grouped);
                assert_eq!(
                    verify_grouped(&items, params, &grouped, workspace, window(7)),
                    Ok(true)
                );
                items.swap(0, 3);
            });
        }
    }
}

#[test]
fn grouping_keeps_both_checks_and_revalidates_each_duplicate_hint() {
    let mut rows = rows_for_keys(&[0; 10]);
    let params = Params::new(16, 128).unwrap();
    let mut honest = vec![0; params.proof_bytes()];
    with_scratch(rows.len(), params, |workspace| {
        let items: Vec<_> = rows.iter().map(|row| row.hinted(true)).collect();
        prove_grouped(&items, params, &mut honest, workspace, window(6)).unwrap();
    });
    rows[4].message[0] ^= 1;
    with_scratch(rows.len(), params, |workspace| {
        let items: Vec<_> = rows.iter().map(|row| row.hinted(true)).collect();
        assert_eq!(
            verify_grouped(&items, params, &honest, workspace, window(7)),
            Ok(false)
        );
        let mut correct_invalid = vec![0; params.proof_bytes()];
        prove_grouped(&items, params, &mut correct_invalid, workspace, window(6)).unwrap();
        assert_eq!(
            verify_grouped(&items, params, &correct_invalid, workspace, window(7)),
            Ok(false)
        );
        let mut claimed_identity = vec![0; params.proof_bytes()];
        claimed_identity[64 * params.columns()..].fill(255);
        assert_eq!(
            verify_grouped(&items, params, &claimed_identity, workspace, window(7)),
            Ok(false)
        );
    });
    rows[4].message[0] ^= 1;
    rows[4].py[31] ^= 2;
    with_scratch(rows.len(), params, |workspace| {
        let items: Vec<_> = rows.iter().map(|row| row.hinted(true)).collect();
        let expected = Err(Error::Input(schnorr_hints::Error::PublicY(4)));
        assert_eq!(
            verify_grouped(&items, params, &honest, workspace, window(7)),
            expected
        );
        let mut proof = honest.clone();
        assert_eq!(
            prove_grouped(&items, params, &mut proof, workspace, window(6)),
            Err(Error::Input(schnorr_hints::Error::PublicY(4)))
        );
    });
}

#[test]
fn grouping_hash_collisions_compare_full_canonical_keys() {
    let rows = rows_for_keys(&(0..16).collect::<Vec<_>>());
    let (a, b) = (0..rows.len())
        .find_map(|a| {
            (a + 1..rows.len())
                .find(|b| key_hash(&rows[a].public) & 7 == key_hash(&rows[*b].public) & 7)
                .map(|b| (a, b))
        })
        .unwrap();
    let items = [
        rows[a].hinted(true),
        rows[b].hinted(true),
        rows[a].hinted(true),
    ];
    let mut groups = Groups::new(items.len());
    let mut scratch = [[0; msm::ENCODING_BYTES]; 1];
    groups.build(&items, &mut scratch).unwrap();
    assert_eq!(&groups.representative[..3], &[0, 1, 0]);
    assert_eq!(groups.unique, 2);
    assert_eq!(groups.largest, 2);
}

#[test]
fn grouping_prover_policy_retains_original_work_for_light_repeats() {
    let params = Params::new(16, 128).unwrap();
    let mut groups = Groups::new(100);
    groups.largest = 10;
    groups.unique = 91;
    assert!(!groups.worthwhile_for_prover(params, window(6)));
    groups.unique = 10;
    assert!(groups.worthwhile_for_prover(params, window(6)));
    groups.unique = 100;
    groups.largest = 1;
    for w in 2..=8 {
        assert!(!groups.worthwhile_for_prover(params, window(w)));
    }
}

fn small_msm(terms: &[Term]) -> ProjectivePoint {
    terms.iter().fold(ProjectivePoint::IDENTITY, |sum, term| {
        sum + term.point * term.scalar
    })
}

#[test]
fn grouping_fold_preserves_opposites_identity_zero_aggregate_and_term_roles() {
    let mut groups = Groups::new(2);
    groups.unique = 1;
    groups.largest = 2;
    let g = AffinePoint::GENERATOR;
    let mut terms = [
        Term {
            point: -g,
            scalar: Scalar::ONE,
        },
        Term {
            point: g,
            scalar: Scalar::from(5u64),
        },
        Term {
            point: g,
            scalar: Scalar::ONE,
        },
        Term {
            point: g,
            scalar: Scalar::from(7u64),
        },
        Term {
            point: -g,
            scalar: Scalar::from(12u64),
        },
        Term {
            point: AffinePoint::IDENTITY,
            scalar: Scalar::from(9u64),
        },
        Term::ZERO,
    ];
    let expected = small_msm(&terms);
    let (used, bits) = groups.fold(&mut terms, 8, 4).unwrap();
    assert_eq!(used, 4);
    assert_eq!(bits, 4);
    assert_eq!(small_msm(&terms[..used]), expected);
    assert_eq!(expected, ProjectivePoint::IDENTITY);
    // R/G equality with P is deliberately not used to merge those roles.
    assert_eq!(terms[1].scalar, Scalar::from(12u64));
    let mut zero = [Term::ZERO; 5];
    assert_eq!(groups.fold(&mut zero, 204, 195), Ok((0, 195)));
}

#[test]
fn grouping_integer_sums_use_the_full_bound_without_modular_wrap() {
    let mut bytes = [0; 32];
    for bit in 0..195 {
        bytes[31 - bit / 8] |= 1 << (bit % 8);
    }
    let maximum = Option::<Scalar>::from(Scalar::from_repr(bytes.into())).unwrap();
    let mut sum = Scalar::ZERO;
    let mut width = 0;
    for _ in 0..496 {
        (sum, width) = add_integer(&sum, &maximum, 204).unwrap();
    }
    assert_eq!(width, 204);
    assert_eq!(sum, maximum * Scalar::from(496u64));
    assert_eq!(
        add_integer(&sum, &Scalar::ZERO, 203),
        Err(Error::Arithmetic)
    );
    assert_eq!(
        add_integer(&-Scalar::ONE, &Scalar::ONE, 256),
        Err(Error::Arithmetic)
    );
    assert_eq!(
        add_integer(&-Scalar::ONE, &-Scalar::ONE, 256),
        Err(Error::Arithmetic)
    );
    assert_eq!(
        add_integer(&Scalar::ZERO, &Scalar::ZERO, 0),
        Ok((Scalar::ZERO, 0))
    );
}

#[test]
fn grouping_packed_maximal_digits_never_carry_between_columns() {
    let mut bytes = [255; 32];
    bytes[15] = 253;
    let original = Option::<Scalar>::from(Scalar::from_repr(bytes.into())).unwrap();
    for b in 8..=32 {
        let params = Params::new(b, 160).unwrap();
        let q = params.max_batch();
        let width = usize::from(b) + ceiling_log2(q);
        for first in (0..params.columns()).step_by(4) {
            let packed = packed_digits(&original, params, first, width);
            let mut sum = Scalar::ZERO;
            for _ in 0..q {
                sum = add_integer(&sum, &packed, 4 * width).unwrap().0;
            }
            let sum = sum.to_bytes();
            for lane in 0..4 {
                let mut actual = 0u64;
                for bit in 0..width {
                    let position = lane * width + bit;
                    actual |= u64::from((sum[31 - position / 8] >> (position % 8)) & 1) << bit;
                }
                assert_eq!(
                    actual,
                    q as u64 * u64::from(digit(&bytes, first + lane, params))
                );
            }
        }
    }
}
