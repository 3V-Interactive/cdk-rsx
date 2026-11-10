//! Deterministic regression tests for untrusted witnesses. The reference uses
//! ordinary k256 projective arithmetic, bit-by-bit digits and its own XY/bitmap
//! encoder, rather than either optimized certificate producer. These finite
//! examples test implementation contracts; they do not prove protocol security.

use super::tests::with_radix;
use super::*;
use crate::schnorr_hints::tests::{Row, cohort, official};
use crate::tests::hex;
use k256::ProjectivePoint;
use simd_msm::PublicSimdAffine;
use std::{vec, vec::Vec};

fn window() -> Window {
    Window::new(6).unwrap()
}

// Full-size/partial-top columns, both challenge widths, and both sides of the
// lazy-carry boundary. Encoding-only tests below cover every b in 8..=32.
const PROFILES: [(u8, u16); 4] = [(8, 128), (20, 160), (29, 128), (32, 160)];

fn hinted(rows: &[Row]) -> Vec<schnorr_hints::HintedItem<'_>> {
    rows.iter().map(|row| row.hinted(true)).collect()
}

fn copy_row(row: &Row) -> Row {
    Row {
        public: row.public.clone(),
        message: row.message.clone(),
        signature: row.signature.clone(),
        py: row.py,
        ry: row.ry,
        expected: row.expected,
    }
}

fn encode(points: &[AffinePoint]) -> Vec<u8> {
    let mut bytes = vec![0; 64 * points.len() + points.len().div_ceil(8)];
    for (i, point) in points.iter().enumerate() {
        if bool::from(point.is_identity()) {
            bytes[64 * points.len() + i / 8] |= 1 << (i % 8);
        } else {
            let sec1 = point.to_encoded_point(false);
            bytes[64 * i..64 * i + 64].copy_from_slice(&sec1.as_bytes()[1..]);
        }
    }
    bytes
}

fn shifted(mut point: ProjectivePoint, bits: u8) -> ProjectivePoint {
    for _ in 0..bits {
        point = point.double();
    }
    point
}

fn reference_digit(scalar: &Scalar, params: Params, column: usize) -> u64 {
    let bytes = scalar.to_bytes();
    let mut digit = 0;
    for bit in 0..usize::from(params.digit_bits()) {
        let position = column * usize::from(params.digit_bits()) + bit;
        if position < 256 {
            digit |= u64::from((bytes[31 - position / 8] >> (position % 8)) & 1) << bit;
        }
    }
    digit
}

struct Reference {
    transcript: [u8; 32],
    terms: Vec<Term>,
    columns: Vec<AffinePoint>,
}

fn reference(
    items: &[schnorr_hints::HintedItem<'_>],
    params: Params,
    workspace: &mut RadixWorkspace<'_>,
) -> Reference {
    let transcript = prepare(items, params, workspace, window()).unwrap();
    let terms = workspace.terms[..2 * items.len() + 1].to_vec();
    let columns = (0..params.columns())
        .map(|column| {
            terms
                .iter()
                .fold(ProjectivePoint::IDENTITY, |sum, term| {
                    sum + term.point * Scalar::from(reference_digit(&term.scalar, params, column))
                })
                .to_affine()
        })
        .collect();
    Reference {
        transcript,
        terms,
        columns,
    }
}

fn reconstruction(params: Params, columns: &[AffinePoint]) -> ProjectivePoint {
    columns
        .iter()
        .rev()
        .fold(ProjectivePoint::IDENTITY, |sum, point| {
            shifted(sum, params.digit_bits()) + point
        })
}

fn relation(params: Params, reference: &Reference, prefix: &[u8]) -> ProjectivePoint {
    let coefficients = challenges(
        params,
        &proof_seed(params, reference.terms.len(), &reference.transcript, prefix),
    );
    let left = reference
        .terms
        .iter()
        .fold(ProjectivePoint::IDENTITY, |sum, term| {
            let scalar = (0..params.columns()).fold(Scalar::ZERO, |sum, j| {
                sum + coefficients[j].scalar
                    * Scalar::from(reference_digit(&term.scalar, params, j))
            });
            sum + term.point * scalar
        });
    reference
        .columns
        .iter()
        .zip(coefficients)
        .fold(left, |sum, (point, coefficient)| {
            sum - *point * coefficient.scalar
        })
}

fn saved_points(params: Params, columns: &[AffinePoint]) -> Vec<AffinePoint> {
    let last = params.columns() - 1;
    let mut next = ProjectivePoint::from(columns[last]);
    let mut saved = vec![AffinePoint::IDENTITY; last - 1];
    for j in (1..last).rev() {
        next = shifted(next, params.digit_bits()) + columns[j];
        saved[j - 1] = next.to_affine();
    }
    saved
}

fn packet(params: Params, columns: &[AffinePoint]) -> Vec<u8> {
    let mut bytes = encode(columns);
    bytes.extend_from_slice(&encode(&saved_points(params, columns)));
    assert_eq!(bytes.len(), checkpoints::proof_bytes(params));
    bytes
}

fn bad_recurrences(params: Params, columns: &[AffinePoint], saved: &[AffinePoint]) -> Vec<usize> {
    let last = params.columns() - 1;
    (0..last)
        .filter(|&j| {
            let next = if j + 1 == last {
                columns[last]
            } else {
                saved[j]
            };
            let expected = if j == 0 {
                AffinePoint::IDENTITY
            } else {
                saved[j - 1]
            };
            shifted(ProjectivePoint::from(next), params.digit_bits()) + columns[j] - expected
                != ProjectivePoint::IDENTITY
        })
        .collect()
}

fn verify_all(
    items: &[schnorr_hints::HintedItem<'_>],
    params: Params,
    complete: &[u8],
    workspace: &mut RadixWorkspace<'_>,
    expected: Result<bool, Error>,
) {
    let prefix = &complete[..params.proof_bytes()];
    assert_eq!(verify(items, params, prefix, workspace, window()), expected);
    assert_eq!(
        verify_grouped(items, params, prefix, workspace, window()),
        expected
    );
    assert_eq!(
        checkpoints::verify(items, params, complete, workspace, window()),
        expected
    );
}

fn changed_finite(point: AffinePoint) -> AffinePoint {
    let changed = ProjectivePoint::from(point) + ProjectivePoint::GENERATOR;
    if changed == ProjectivePoint::IDENTITY {
        (changed + ProjectivePoint::GENERATOR).to_affine()
    } else {
        changed.to_affine()
    }
}

// An identity flag with nonzero coordinates, unflagged zero coordinates, and
// out-of-field X/Y are distinct malformed carriers. Put each at every external
// slot, including bitmap-byte boundaries and partial final bitmaps.
fn malformed_slot_cases(canonical: &[u8], count: usize, slot: usize) -> [Vec<u8>; 4] {
    let mut nonzero_identity = canonical.to_vec();
    nonzero_identity[64 * slot] = 1;
    let mut unflagged_zero = canonical.to_vec();
    unflagged_zero[64 * count + slot / 8] &= !(1 << (slot % 8));
    let generator = AffinePoint::GENERATOR.to_encoded_point(false);
    let p = hex("fffffffffffffffffffffffffffffffffffffffffffffffffffffffefffffc2f");
    let invalid_coordinate = |offset| {
        let mut bad = unflagged_zero.clone();
        bad[64 * slot..64 * slot + 64].copy_from_slice(&generator.as_bytes()[1..]);
        bad[64 * slot + offset..64 * slot + offset + 32].copy_from_slice(&p);
        bad
    };
    let invalid_x = invalid_coordinate(0);
    let invalid_y = invalid_coordinate(32);
    [nonzero_identity, unflagged_zero, invalid_x, invalid_y]
}

#[test]
fn every_column_slot_rejects_noncanonical_identity_and_coordinates_at_every_width() {
    let rows = cohort(1, 32);
    let items = hinted(&rows);
    for b in 8..=32 {
        let params = Params::new(b, if b % 2 == 0 { 128 } else { 160 }).unwrap();
        let canonical = encode(&vec![AffinePoint::IDENTITY; params.columns()]);
        with_radix(1, params, false, |workspace| {
            for slot in 0..params.columns() {
                for bad in malformed_slot_cases(&canonical, params.columns(), slot) {
                    assert_eq!(
                        verify(&items, params, &bad, workspace, window()),
                        Err(Error::ProofPoint(slot)),
                        "b{b}, column {slot}"
                    );
                }
            }
        });
    }
}

#[test]
fn every_checkpoint_slot_rejects_noncanonical_identity_and_coordinates_at_every_width() {
    let rows = cohort(1, 32);
    let items = hinted(&rows);
    for b in 8..=32 {
        let params = Params::new(b, if b % 2 == 0 { 160 } else { 128 }).unwrap();
        let prefix = encode(&vec![AffinePoint::IDENTITY; params.columns()]);
        let count = params.columns() - 2;
        let suffix = encode(&vec![AffinePoint::IDENTITY; count]);
        with_radix(1, params, false, |workspace| {
            for slot in 0..count {
                for bad in malformed_slot_cases(&suffix, count, slot) {
                    let mut complete = prefix.clone();
                    complete.extend_from_slice(&bad);
                    assert_eq!(
                        checkpoints::verify(&items, params, &complete, workspace, window()),
                        Err(Error::ProofPoint(MAX_COLUMNS + slot)),
                        "b{b}, checkpoint {slot}"
                    );
                }
            }
        });
    }
}

#[test]
fn every_finite_column_substitution_changes_reconstruction_and_rejects() {
    let rows = cohort(4, 32);
    let items = [
        rows[0].hinted(true),
        rows[1].hinted(true),
        rows[0].hinted(true),
        rows[2].hinted(true),
        rows[3].hinted(true),
    ];
    for (b, t) in PROFILES {
        let params = Params::new(b, t).unwrap();
        with_radix(items.len(), params, false, |workspace| {
            let reference = reference(&items, params, workspace);
            assert_eq!(
                reconstruction(params, &reference.columns),
                ProjectivePoint::IDENTITY
            );
            verify_all(
                &items,
                params,
                &packet(params, &reference.columns),
                workspace,
                Ok(true),
            );
            for slot in 0..params.columns() {
                let mut changed = reference.columns.clone();
                changed[slot] = changed_finite(changed[slot]);
                assert_ne!(changed[slot], reference.columns[slot]);
                assert_ne!(reconstruction(params, &changed), ProjectivePoint::IDENTITY);
                verify_all(
                    &items,
                    params,
                    &packet(params, &changed),
                    workspace,
                    Ok(false),
                );
            }
        });
    }
}

#[test]
fn every_saved_checkpoint_is_checked_by_exact_adjacent_recurrences() {
    let rows = cohort(3, 32);
    let items = hinted(&rows);
    for (b, t) in PROFILES {
        let params = Params::new(b, t).unwrap();
        with_radix(items.len(), params, false, |workspace| {
            let reference = reference(&items, params, workspace);
            let prefix = encode(&reference.columns);
            let saved = saved_points(params, &reference.columns);
            assert!(bad_recurrences(params, &reference.columns, &saved).is_empty());
            assert_eq!(
                relation(params, &reference, &prefix),
                ProjectivePoint::IDENTITY
            );
            let seed = proof_seed(
                params,
                reference.terms.len(),
                &reference.transcript,
                &prefix,
            );
            let mut covered = vec![false; params.columns() - 1];
            for slot in 0..saved.len() {
                let mut changed = saved.clone();
                changed[slot] = changed_finite(changed[slot]);
                let failures = bad_recurrences(params, &reference.columns, &changed);
                assert_eq!(failures, [slot, slot + 1]);
                for j in failures {
                    covered[j] = true;
                }
                let mut forged = prefix.clone();
                forged.extend_from_slice(&encode(&changed));
                // The suffix is deliberately outside the original FS seed.
                // Its unchanged, correct columns still satisfy the relation;
                // the exact recurrence checks must reject these new points.
                assert_eq!(
                    proof_seed(
                        params,
                        reference.terms.len(),
                        &reference.transcript,
                        &forged[..prefix.len()]
                    ),
                    seed
                );
                assert_eq!(
                    checkpoints::verify(&items, params, &forged, workspace, window()),
                    Ok(false),
                    "b{b}t{t}, checkpoint {slot}"
                );
            }
            assert!(covered.into_iter().all(|checked| checked));
        });
    }
}

#[test]
fn horner_preserving_column_forgeries_still_fail_relation_with_exact_checkpoints() {
    let rows = cohort(2, 32);
    let items = [
        rows[0].hinted(true),
        rows[1].hinted(true),
        rows[0].hinted(true),
    ];
    for (b, t) in PROFILES {
        let params = Params::new(b, t).unwrap();
        with_radix(items.len(), params, false, |workspace| {
            let reference = reference(&items, params, workspace);
            let beta_g = shifted(ProjectivePoint::GENERATOR, b);
            let mut pairs = if matches!(b, 20 | 29) {
                (0..params.columns() - 1).collect::<Vec<_>>()
            } else {
                vec![0, params.columns() / 2, params.columns() - 2]
            };
            pairs.sort_unstable();
            pairs.dedup();
            for j in pairs {
                let mut changed = reference.columns.clone();
                changed[j] = (ProjectivePoint::from(changed[j]) + beta_g).to_affine();
                changed[j + 1] = (ProjectivePoint::from(changed[j + 1])
                    - ProjectivePoint::GENERATOR)
                    .to_affine();
                assert_eq!(reconstruction(params, &changed), ProjectivePoint::IDENTITY);
                let forged = packet(params, &changed);
                let coefficients = challenges(
                    params,
                    &proof_seed(
                        params,
                        reference.terms.len(),
                        &reference.transcript,
                        &forged[..params.proof_bytes()],
                    ),
                );
                // For true original columns, the entire relation residual is
                // -r_j*beta*G + r_(j+1)*G, computed outside the SIMD MSM.
                assert_ne!(
                    -beta_g * coefficients[j].scalar
                        + ProjectivePoint::GENERATOR * coefficients[j + 1].scalar,
                    ProjectivePoint::IDENTITY
                );
                assert!(
                    bad_recurrences(params, &changed, &saved_points(params, &changed)).is_empty()
                );
                verify_all(&items, params, &forged, workspace, Ok(false));
            }
        });
    }
}

#[test]
fn true_columns_for_false_statements_and_canonical_s_extremes_cannot_replace_reconstruction() {
    let rows = official();
    let donor = cohort(1, 32);
    assert!(rows[0].expected);
    for (b, t) in [(28, 160), (29, 128)] {
        let params = Params::new(b, t).unwrap();
        for case in 0..5 {
            let mut row = copy_row(&rows[0]);
            match case {
                0 => row.message[0] ^= 1,
                1 => {
                    row.public.clone_from(&donor[0].public);
                    row.py = donor[0].py;
                }
                2 => {
                    row.signature[..32].copy_from_slice(&donor[0].signature[..32]);
                    row.ry = donor[0].ry;
                }
                3 => row.signature[32..].fill(0),
                4 => row.signature[32..].copy_from_slice(&(-Scalar::ONE).to_bytes()),
                _ => unreachable!(),
            }
            assert_eq!(
                cdk_rsx_crypto_secp256k1::schnorr_verify(&row.public, &row.message, &row.signature),
                Ok(false)
            );
            let items = [row.hinted(true)];
            with_radix(1, params, true, |workspace| {
                let reference = reference(&items, params, workspace);
                let expected = packet(params, &reference.columns);
                assert_ne!(
                    reconstruction(params, &reference.columns),
                    ProjectivePoint::IDENTITY
                );
                assert_eq!(
                    relation(params, &reference, &expected[..params.proof_bytes()]),
                    ProjectivePoint::IDENTITY
                );
                // Producers construct witnesses; successful production is not
                // authorization to admit the batch. Even s=0 is canonical.
                let mut produced = vec![0; checkpoints::proof_bytes(params)];
                checkpoints::prove_grouped(&items, params, &mut produced, workspace, window())
                    .unwrap();
                assert_eq!(produced, expected, "b{b}t{t}, case {case}");
                verify_all(&items, params, &produced, workspace, Ok(false));
                if case >= 3 {
                    assert_eq!(
                        reference.terms[2].scalar,
                        if case == 3 {
                            Scalar::ZERO
                        } else {
                            -Scalar::ONE
                        }
                    );
                }
            });
        }
    }
}

fn qualified_rows() -> Vec<Row> {
    include_str!("../simd_msm/fixtures/qualified-n100.txt")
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
        .collect()
}

#[test]
fn n101_original_statement_order_fields_and_simd_boundary_rows_are_bound() {
    let mut rows = qualified_rows();
    assert_eq!(rows.len(), 100);
    let extra = cohort(1, 32).pop().unwrap();
    assert!(rows.iter().all(|row| row.public != extra.public));
    rows.push(extra);
    let params = Params::new(16, 128).unwrap();
    with_radix(rows.len(), params, true, |workspace| {
        let mut complete = vec![0; checkpoints::proof_bytes(params)];
        checkpoints::prove_grouped(&hinted(&rows), params, &mut complete, workspace, window())
            .unwrap();
        verify_all(&hinted(&rows), params, &complete, workspace, Ok(true));
        for (case, index) in [(0, 3), (1, 4), (2, 99), (3, 100)] {
            let original = copy_row(&rows[index]);
            match case {
                0 => rows[index].message[31] ^= 1,
                1 => {
                    let donor = copy_row(&rows[0]);
                    rows[index].public = donor.public;
                    rows[index].py = donor.py;
                }
                2 => {
                    let bytes: [u8; 32] = rows[index].signature[32..].try_into().unwrap();
                    let s = Option::<Scalar>::from(Scalar::from_repr(bytes.into())).unwrap();
                    rows[index].signature[32..].copy_from_slice(&(s + Scalar::ONE).to_bytes());
                }
                3 => {
                    let donor = copy_row(&rows[0]);
                    rows[index].signature[..32].copy_from_slice(&donor.signature[..32]);
                    rows[index].ry = donor.ry;
                }
                _ => unreachable!(),
            }
            assert_eq!(
                cdk_rsx_crypto_secp256k1::schnorr_verify(
                    &rows[index].public,
                    &rows[index].message,
                    &rows[index].signature
                ),
                Ok(false)
            );
            verify_all(&hinted(&rows), params, &complete, workspace, Ok(false));
            rows[index] = original;
        }
        let mut reordered = hinted(&rows);
        reordered.swap(3, 4);
        verify_all(&reordered, params, &complete, workspace, Ok(false));
        for count in [99, 100] {
            verify_all(
                &hinted(&rows[..count]),
                params,
                &complete,
                workspace,
                Ok(false),
            );
        }
        // These checks hit a complete SIMD quartet and the final scalar tail.
        for index in [3, 4, 99, 100] {
            let mut items = hinted(&rows);
            let bad_y = [0; 32];
            items[index].public_y = &bad_y;
            verify_all(
                &items,
                params,
                &complete,
                workspace,
                Err(Error::Input(schnorr_hints::Error::PublicY(index))),
            );
            items[index] = rows[index].hinted(true);
            items[index].nonce_y = Some(&bad_y);
            verify_all(
                &items,
                params,
                &complete,
                workspace,
                Err(Error::Input(schnorr_hints::Error::NonceY(index))),
            );
        }
        verify_all(&hinted(&rows), params, &complete, workspace, Ok(true));
    });
}

#[test]
fn opposite_secret_keys_normalize_to_one_even_key_and_every_duplicate_hint_is_checked() {
    let secrets = [Scalar::ONE, -Scalar::ONE];
    let rows: Vec<_> = secrets
        .iter()
        .enumerate()
        .map(|(i, secret)| {
            let secret: [u8; 32] = secret.to_bytes().into();
            let public = cdk_rsx_crypto_secp256k1::schnorr_public_key(&secret)
                .unwrap()
                .to_vec();
            let message = vec![i as u8; 32];
            let signature = cdk_rsx_crypto_secp256k1::schnorr_sign(&secret, &message, &[37; 32])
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
    assert_eq!(rows[0].public, rows[1].public);
    assert_ne!(rows[0].signature, rows[1].signature);
    let even =
        PublicKey::from_sec1_bytes(&[&[4][..], &rows[0].public, &rows[0].py].concat()).unwrap();
    let odd_y: [u8; 32] = (-*even.as_affine())
        .to_encoded_point(false)
        .y()
        .unwrap()
        .as_slice()
        .try_into()
        .unwrap();
    assert_eq!(odd_y[31] & 1, 1);
    let odd_nonce_y: Vec<[u8; 32]> = rows
        .iter()
        .map(|row| {
            let nonce =
                PublicKey::from_sec1_bytes(&[&[4][..], &row.signature[..32], &row.ry].concat())
                    .unwrap();
            (-*nonce.as_affine())
                .to_encoded_point(false)
                .y()
                .unwrap()
                .as_slice()
                .try_into()
                .unwrap()
        })
        .collect();
    let mut items: Vec<_> = (0..17).map(|i| rows[i % 2].hinted(i % 3 != 0)).collect();
    let params = Params::new(29, 160).unwrap();
    with_radix(items.len(), params, true, |workspace| {
        let mut complete = vec![0; checkpoints::proof_bytes(params)];
        checkpoints::prove_grouped(&items, params, &mut complete, workspace, window()).unwrap();
        verify_all(&items, params, &complete, workspace, Ok(true));
        for index in 0..items.len() {
            let original = items[index];
            items[index].public_y = &odd_y;
            verify_all(
                &items,
                params,
                &complete,
                workspace,
                Err(Error::Input(schnorr_hints::Error::PublicY(index))),
            );
            items[index] = original;
            items[index].nonce_y = Some(&odd_nonce_y[index % 2]);
            verify_all(
                &items,
                params,
                &complete,
                workspace,
                Err(Error::Input(schnorr_hints::Error::NonceY(index))),
            );
            items[index] = original;
        }
        verify_all(&items, params, &complete, workspace, Ok(true));
    });
}

#[test]
fn nonce_and_public_x_between_scalar_order_and_field_modulus_are_admitted_as_points() {
    let order: [u8; 32] = hex("fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141")
        .try_into()
        .unwrap();
    let mut points = Vec::new();
    for offset in 0..64 {
        // n ends in 0x41, so this bounded scan needs no carry and remains <p.
        let mut x = order;
        x[31] += offset;
        let mut compressed = [0; 33];
        compressed[0] = 2;
        compressed[1..].copy_from_slice(&x);
        if let Ok(point) = PublicKey::from_sec1_bytes(&compressed) {
            let uncompressed = point.to_encoded_point(false);
            let y: [u8; 32] = uncompressed.y().unwrap().as_slice().try_into().unwrap();
            points.push((x, y));
            if points.len() == 2 {
                break;
            }
        }
    }
    assert_eq!(
        points.len(),
        2,
        "fixed n+k scan must find two liftable X values"
    );
    let mut row = Row {
        public: points[0].0.to_vec(),
        message: vec![91; 32],
        signature: vec![0; 64],
        py: points[0].1,
        ry: points[1].1,
        expected: false,
    };
    row.signature[..32].copy_from_slice(&points[1].0);
    assert!(row.public.as_slice() >= order.as_slice());
    assert!(row.signature[..32] >= order[..]);
    assert_eq!(
        cdk_rsx_crypto_secp256k1::schnorr_verify(&row.public, &row.message, &row.signature),
        Ok(false)
    );
    let params = Params::new(32, 160).unwrap();
    with_radix(1, params, false, |workspace| {
        let reference = reference(&[row.hinted(true)], params, workspace);
        let complete = packet(params, &reference.columns);
        verify_all(&[row.hinted(true)], params, &complete, workspace, Ok(false));
        let p = hex("fffffffffffffffffffffffffffffffffffffffffffffffffffffffefffffc2f");
        for case in 0..4 {
            let mut bad = copy_row(&row);
            let error = match case {
                0 => {
                    bad.public.clone_from(&p);
                    schnorr_hints::Error::Input(crate::Error::PublicKey(0))
                }
                1 => {
                    bad.signature[..32].copy_from_slice(&p);
                    schnorr_hints::Error::Input(crate::Error::Signature(0))
                }
                2 => {
                    bad.py.copy_from_slice(&p);
                    schnorr_hints::Error::PublicY(0)
                }
                3 => {
                    bad.ry.copy_from_slice(&p);
                    schnorr_hints::Error::NonceY(0)
                }
                _ => unreachable!(),
            };
            verify_all(
                &[bad.hinted(true)],
                params,
                &complete,
                workspace,
                Err(Error::Input(error)),
            );
        }
    });
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Short {
    Terms,
    Checks,
    Encodings,
    Affine,
    Buckets,
}

fn exact_scratch<T>(
    count: usize,
    params: Params,
    four: bool,
    short: Option<Short>,
    run: impl FnOnce(&mut RadixWorkspace<'_>) -> T,
) -> T {
    let count = 2 * count + 1;
    let checks_count = count + params.columns();
    let slots = if four {
        (4 * count).max(checks_count)
    } else {
        checks_count
    };
    let buckets_count = (if four { 4 } else { 1 }) * (1 << (window().bits() - 1));
    let length = |n, component| n - usize::from(short == Some(component));
    let mut terms = vec![Term::ZERO; length(count, Short::Terms)];
    let mut checks = vec![Term::ZERO; length(checks_count, Short::Checks)];
    let mut encodings = vec![[0; msm::ENCODING_BYTES]; length(slots, Short::Encodings)];
    let mut affine = vec![PublicSimdAffine::IDENTITY; length(slots, Short::Affine)];
    let mut buckets = vec![PublicSimdPoint::IDENTITY; length(buckets_count, Short::Buckets)];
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

#[test]
fn exact_minimum_scratch_works_and_every_one_short_component_returns_workspace() {
    let rows = cohort(5, 32);
    let items = hinted(&rows);
    let params = Params::new(32, 160).unwrap();
    let mut complete = vec![0; checkpoints::proof_bytes(params)];
    exact_scratch(items.len(), params, true, None, |workspace| {
        checkpoints::prove_grouped(&items, params, &mut complete, workspace, window()).unwrap();
        let mut prefix = vec![0; params.proof_bytes()];
        prove(&items, params, &mut prefix, workspace, window()).unwrap();
        assert_eq!(prefix, complete[..prefix.len()]);
        prove_grouped(&items, params, &mut prefix, workspace, window()).unwrap();
        assert_eq!(prefix, complete[..prefix.len()]);
    });
    exact_scratch(items.len(), params, false, None, |workspace| {
        verify_all(&items, params, &complete, workspace, Ok(true));
        let mut prefix = vec![0; params.proof_bytes()];
        prove_reference_columns(&items, params, &mut prefix, workspace, window()).unwrap();
        assert_eq!(prefix, complete[..prefix.len()]);
    });
    for short in [
        Short::Terms,
        Short::Checks,
        Short::Encodings,
        Short::Affine,
        Short::Buckets,
    ] {
        exact_scratch(items.len(), params, false, Some(short), |workspace| {
            verify_all(&items, params, &complete, workspace, Err(Error::Workspace));
            let mut prefix = vec![0; params.proof_bytes()];
            assert_eq!(
                prove_reference_columns(&items, params, &mut prefix, workspace, window()),
                Err(Error::Workspace),
                "{short:?}"
            );
        });
        exact_scratch(items.len(), params, true, Some(short), |workspace| {
            let mut prefix = vec![0; params.proof_bytes()];
            assert_eq!(
                prove(&items, params, &mut prefix, workspace, window()),
                Err(Error::Workspace),
                "{short:?}"
            );
            assert_eq!(
                prove_grouped(&items, params, &mut prefix, workspace, window()),
                Err(Error::Workspace),
                "{short:?}"
            );
            let mut output = complete.clone();
            assert_eq!(
                checkpoints::prove_grouped(&items, params, &mut output, workspace, window()),
                Err(Error::Workspace),
                "{short:?}"
            );
        });
    }
    let mut empty = RadixWorkspace {
        terms: &mut [],
        checks: &mut [],
        msm: simd_msm::Workspace {
            encodings: &mut [],
            affine: &mut [],
            buckets: &mut [],
        },
    };
    verify_all(&items, params, &complete, &mut empty, Err(Error::Workspace));
    let mut prefix = vec![0; params.proof_bytes()];
    assert_eq!(
        prove(&items, params, &mut prefix, &mut empty, window()),
        Err(Error::Workspace)
    );
    assert_eq!(
        prove_grouped(&items, params, &mut prefix, &mut empty, window()),
        Err(Error::Workspace)
    );
    assert_eq!(
        prove_reference_columns(&items, params, &mut prefix, &mut empty, window()),
        Err(Error::Workspace)
    );
    let mut output = complete.clone();
    assert_eq!(
        checkpoints::prove_grouped(&items, params, &mut output, &mut empty, window()),
        Err(Error::Workspace)
    );
}

#[test]
fn reused_scratch_revalidates_after_false_equations_and_late_decode_errors() {
    let rows = cohort(4, 32);
    let items = [
        rows[0].hinted(true),
        rows[1].hinted(true),
        rows[0].hinted(true),
        rows[2].hinted(true),
        rows[3].hinted(true),
    ];
    let params = Params::new(20, 160).unwrap();
    with_radix(items.len(), params, false, |workspace| {
        let reference = reference(&items, params, workspace);
        let good = packet(params, &reference.columns);
        let mut wrong = reference.columns.clone();
        wrong[0] = (ProjectivePoint::from(wrong[0])
            + shifted(ProjectivePoint::GENERATOR, params.digit_bits()))
        .to_affine();
        wrong[1] = (ProjectivePoint::from(wrong[1]) - ProjectivePoint::GENERATOR).to_affine();
        verify_all(
            &items,
            params,
            &packet(params, &wrong),
            workspace,
            Ok(false),
        );
        verify_all(&items, params, &good, workspace, Ok(true));
        let last = params.columns() - 1;
        let mut bad_prefix = good.clone();
        bad_prefix[64 * last..64 * last + 64].fill(0);
        bad_prefix[64 * params.columns() + last / 8] &= !(1 << (last % 8));
        verify_all(
            &items,
            params,
            &bad_prefix,
            workspace,
            Err(Error::ProofPoint(last)),
        );
        verify_all(&items, params, &good, workspace, Ok(true));
        let count = params.columns() - 2;
        let mut bad_suffix = good.clone();
        let suffix = &mut bad_suffix[params.proof_bytes()..];
        suffix[64 * (count - 1)..64 * count].fill(0);
        suffix[64 * count + (count - 1) / 8] &= !(1 << ((count - 1) % 8));
        assert_eq!(
            checkpoints::verify(&items, params, &bad_suffix, workspace, window()),
            Err(Error::ProofPoint(MAX_COLUMNS + count - 1))
        );
        verify_all(&items, params, &good, workspace, Ok(true));
        let mut changed_saved = saved_points(params, &reference.columns);
        changed_saved[count - 1] = changed_finite(changed_saved[count - 1]);
        let mut wrong_suffix = good[..params.proof_bytes()].to_vec();
        wrong_suffix.extend_from_slice(&encode(&changed_saved));
        assert_eq!(
            checkpoints::verify(&items, params, &wrong_suffix, workspace, window()),
            Ok(false)
        );
        verify_all(&items, params, &good, workspace, Ok(true));
        assert_eq!(
            checkpoints::verify(&items, params, &good[..good.len() - 1], workspace, window()),
            Err(Error::ProofLength)
        );
        verify_all(&items, params, &good, workspace, Ok(true));
    });
}
