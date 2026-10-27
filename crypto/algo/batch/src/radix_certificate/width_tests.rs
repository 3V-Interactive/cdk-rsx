use super::tests::{encode_points, with_radix};
use super::*;
use crate::schnorr_hints::tests::{Row, cohort};
use crate::tests::hex;
use k256::ProjectivePoint;
use std::{vec, vec::Vec};

fn window(bits: u8) -> Window {
    Window::new(bits).unwrap()
}

#[test]
fn every_supported_width_extracts_every_bit_and_canonical_partial_top_digit() {
    let mut cases = vec![[0; 32], [255; 32]];
    for bit in 0..256 {
        let mut bytes = [0; 32];
        bytes[31 - bit / 8] = 1 << (bit % 8);
        cases.push(bytes);
    }
    for i in 0..16u32 {
        cases.push(Sha256::digest(i.to_le_bytes()).into());
    }
    for b in 8..=32 {
        let params = Params::new(b, 128).unwrap();
        assert_eq!(params.columns(), 256usize.div_ceil(usize::from(b)));
        for bytes in &cases {
            let mut reconstructed = [0; 32];
            for column in 0..params.columns() {
                let actual = digit(bytes, column, params);
                let mut oracle = 0u32;
                for bit in 0..usize::from(b) {
                    let position = column * usize::from(b) + bit;
                    if position < 256 {
                        let value = (bytes[31 - position / 8] >> (position % 8)) & 1;
                        oracle |= u32::from(value) << bit;
                        reconstructed[31 - position / 8] |=
                            (((actual >> bit) & 1) as u8) << (position % 8);
                    }
                }
                assert_eq!(actual, oracle, "b{b}, column{column}");
                let live = (256 - column * usize::from(b)).min(usize::from(b));
                assert!(u64::from(actual) < 1u64 << live);
            }
            assert_eq!(*bytes, reconstructed);
            for column in params.columns()..params.columns() + 4 {
                assert_eq!(digit(bytes, column, params), 0);
            }
        }
    }
}

#[test]
fn base_bitmap_spare_bits_are_canonical_for_every_supported_width() {
    for b in 8..=32 {
        let params = Params::new(b, 128).unwrap();
        let proof = encode_points(params, &vec![AffinePoint::IDENTITY; params.columns()]);
        let mut columns = vec![Term::ZERO; params.columns()];
        decode_columns(params, &proof, &mut columns).unwrap();
        assert!(
            columns
                .iter()
                .all(|term| bool::from(term.point.is_identity()))
        );
        if params.columns() % 8 != 0 {
            for bit in params.columns() % 8..8 {
                let mut bad = proof.clone();
                *bad.last_mut().unwrap() |= 1 << bit;
                assert_eq!(
                    decode_columns(params, &bad, &mut columns),
                    Err(Error::ProofPoint(params.columns()))
                );
            }
        }
    }
}

#[test]
fn b20_fiat_shamir_seed_and_last_partial_quartet_match_independent_hash_vectors() {
    let transcript = core::array::from_fn(|i| i as u8);
    for (t, seed_hex, last_hex) in [
        (
            128,
            "64968f883a8b4fcebfded71dcf0fab36570d72b89ba39c3b87038e1513d08760",
            "e4812fa31e8cad97a996e126d679d14a",
        ),
        (
            160,
            "6852b6cbb66d6928e8662d90b1398f01141dfb0315c1ec1d0e5366f9a84b9030",
            "d606700750d28c0afbf1a558eb30e8a80ba08c26",
        ),
    ] {
        let params = Params::new(20, t).unwrap();
        assert_eq!(params.columns(), 13);
        assert_eq!(params.proof_bytes(), 834);
        assert_eq!(checkpoints::proof_bytes(params), 1540);
        assert_eq!(params.max_batch(), 493);
        assert_eq!(params.coefficient_bits(), usize::from(t) + 24);
        let proof = encode_points(params, &vec![AffinePoint::IDENTITY; 13]);
        assert_eq!(&proof[832..], &[255, 31]);
        let seed = proof_seed(params, 201, &transcript, &proof);
        assert_eq!(seed.as_slice(), hex(seed_hex));
        let coefficients = challenges(params, &seed);
        assert_eq!(
            coefficients[12].scalar.to_bytes()[32 - usize::from(t) / 8..],
            hex(last_hex)
        );
    }
}

#[test]
fn nonbyte_provers_columns_and_exact_checkpoint_equations_roundtrip() {
    let rows = cohort(4, 32);
    let items: Vec<_> = rows.iter().map(|row| row.hinted(true)).collect();
    for b in [12, 19, 20, 24] {
        for t in [128, 160] {
            let params = Params::new(b, t).unwrap();
            with_radix(rows.len(), params, true, |workspace| {
                let mut proof = vec![0; params.proof_bytes()];
                let mut reference = proof.clone();
                prove(&items, params, &mut proof, workspace, window(6)).unwrap();
                prove_reference_columns(&items, params, &mut reference, workspace, window(7))
                    .unwrap();
                assert_eq!(proof, reference);
                let mut columns = vec![Term::ZERO; params.columns()];
                decode_columns(params, &proof, &mut columns).unwrap();
                for (column, point) in columns.iter().enumerate() {
                    let oracle =
                        workspace
                            .terms
                            .iter()
                            .fold(ProjectivePoint::IDENTITY, |sum, term| {
                                sum + term.point
                                    * Scalar::from(u64::from(digit(
                                        &term.scalar.to_bytes().into(),
                                        column,
                                        params,
                                    )))
                            });
                    assert_eq!(point.point, oracle.to_affine());
                }
                let mut extended = vec![0; checkpoints::proof_bytes(params)];
                extended[..proof.len()].copy_from_slice(&proof);
                checkpoints::extend(params, &proof, &mut extended[proof.len()..]).unwrap();
                for w in [2, 6, 7, 8] {
                    assert_eq!(
                        verify(&items, params, &proof, workspace, window(w)),
                        Ok(true)
                    );
                    assert_eq!(
                        checkpoints::verify(&items, params, &extended, workspace, window(w)),
                        Ok(true)
                    );
                }
                extended[proof.len()] ^= 1;
                assert!(!matches!(
                    checkpoints::verify(&items, params, &extended, workspace, window(7)),
                    Ok(true)
                ));
            });
        }
    }
}
