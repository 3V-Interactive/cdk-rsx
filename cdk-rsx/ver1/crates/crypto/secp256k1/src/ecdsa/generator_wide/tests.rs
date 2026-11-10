use super::*;
use crate::{
    EcdsaPublicKey, FreshEcdsaArithmetic, PackedFreshEcdsaWorkspace, Signature, public_key, sha256,
    sign_prehash, verify_fresh_packed_batch_prehash_with_hints, verify_prehash_with_hint,
};
use k256::elliptic_curve::{bigint::U256, group::Group, ops::Reduce, point::AffineCoordinates};
use k256::{NativeVerificationTable, ProjectivePoint, PublicKey, Scalar};
use std::{boxed::Box, vec, vec::Vec};

#[path = "../../../../vendor/k256/src/arithmetic/prepared/generator_wide_recode.rs"]
mod recode;

const WINDOWS: &[FreshEcdsaGeneratorWindow] = &[
    FreshEcdsaGeneratorWindow::Window8,
    FreshEcdsaGeneratorWindow::Window10,
    FreshEcdsaGeneratorWindow::Window12,
    #[cfg(feature = "generator-window14")]
    FreshEcdsaGeneratorWindow::Window14,
];
fn secret(i: u64) -> [u8; 32] {
    let mut s = [0; 32];
    s[24..].copy_from_slice(&i.to_be_bytes());
    s
}
fn hex(t: &str) -> Vec<u8> {
    t.as_bytes()
        .chunks_exact(2)
        .map(|b| u8::from_str_radix(core::str::from_utf8(b).unwrap(), 16).unwrap())
        .collect()
}

fn check_recode<const W: usize>() {
    let mut cases = vec![
        (0, 0),
        (1, 0),
        ((1u64 << (W - 1)) - 1, 0),
        (1u64 << (W - 1), 0),
        ((1u64 << W) - 1, 0),
        (1u64 << W, 0),
        (u64::MAX, 0),
        (0, 1),
        (u64::MAX, 1),
        (0, 1 << 63),
        (u64::MAX, u64::MAX),
        (0xaaaaaaaaaaaaaaaa, 0x5555555555555555),
    ];
    for i in 0..128u64 {
        let h = sha256(&i.to_be_bytes());
        cases.push((
            u64::from_be_bytes(h[..8].try_into().unwrap()),
            u64::from_be_bytes(h[8..16].try_into().unwrap()),
        ));
    }
    for (lo, hi) in cases {
        for negative in [false, true] {
            let mut out = [222i16; 129];
            recode::recode::<W>(lo, hi, negative, &mut out);
            let mut bytes = [0; 32];
            bytes[16..24].copy_from_slice(&hi.to_be_bytes());
            bytes[24..].copy_from_slice(&lo.to_be_bytes());
            let expected = crate::digest_scalar(&bytes).unwrap();
            let mut actual = Scalar::ZERO;
            let mut power = Scalar::ONE;
            let mut prev = None;
            for (index, &digit) in out.iter().enumerate() {
                if digit != 0 {
                    assert_eq!(digit & 1, 1);
                    assert!(usize::from(digit.unsigned_abs()) < (1 << (W - 1)));
                    if let Some(prev) = prev {
                        assert!(index - prev >= W)
                    }
                    prev = Some(index);
                    let d = Scalar::from(u64::from(digit.unsigned_abs()));
                    actual += (if digit < 0 { -d } else { d }) * power;
                }
                power += power;
            }
            assert_eq!(actual, if negative { -expected } else { expected });
            if lo == u64::MAX && hi == u64::MAX {
                assert_eq!(out[0], if negative { 1 } else { -1 });
                assert_eq!(out[128], if negative { -1 } else { 1 });
                assert!(out[1..128].iter().all(|&d| d == 0));
            }
        }
    }
}
#[test]
fn signed_wide_recoders_reconstruct_every_width_carry_sign_and_glv_edge() {
    check_recode::<8>();
    check_recode::<10>();
    check_recode::<12>();
    check_recode::<14>();
}

#[test]
fn every_compiled_generator_and_beta_entry_matches_complete_arithmetic() {
    let key = PublicKey::from_sec1_bytes(&public_key(&secret(17)).unwrap()).unwrap();
    let table = NativeVerificationTable::from_public_key(&key);
    let q = ProjectivePoint::from(*key.as_affine());
    let lambda = crate::nonzero_scalar(
        &hex("5363ad4cc05c30e0a5261c028812645a122e22ea20816678df02967c1b23bd72"),
        Error::Scalar,
    )
    .unwrap();
    let mut g = ProjectivePoint::GENERATOR;
    let mut beta = ProjectivePoint::GENERATOR * lambda;
    let step = g.double();
    let beta_step = beta.double();
    const MAX_WIDTH: usize = if cfg!(feature = "generator-window14") {
        14
    } else {
        12
    };
    for odd in (1u64..(1u64 << (MAX_WIDTH - 1))).step_by(2) {
        let scalar = Scalar::from(odd);
        for (k, point) in [
            (scalar, g),
            (-scalar, -g),
            (lambda * scalar, beta),
            (-(lambda * scalar), -beta),
        ] {
            // Adding a nonzero Q term checks each stored Y/sign, as well as X.
            let expected = point + q;
            let r = <Scalar as Reduce<U256>>::reduce_bytes(&expected.to_affine().x());
            assert_eq!(
                table.lincomb_generator_x_matches_jacobian_generator_wide_vartime::<MAX_WIDTH>(
                    &k,
                    &Scalar::ONE,
                    &r
                ),
                !bool::from(expected.is_identity()),
                "odd={odd}"
            );
        }
        g += step;
        beta += beta_step;
    }
    assert!(NativeVerificationTable::generator_wide_storage_bytes() >= (1 << (MAX_WIDTH - 1)) * 84);
    #[cfg(feature = "generator-window14")]
    assert_eq!(
        NativeVerificationTable::generator_wide_storage_bytes() % 65536,
        0
    );
}

#[test]
fn saved_306_oracles_preserve_both_encodings_policies_and_hint_errors() {
    let mut workspace = GeneratorWideFreshEcdsaWorkspace::<1>::default();
    let mut count = 0;
    for line in include_str!("../../../tests/vectors/independent-ecdsa.csv")
        .lines()
        .skip(1)
    {
        let f: Vec<_> = line.split(',').collect();
        let raw = hex(f[1]);
        let digest = hex(f[2]);
        let sig = hex(f[3]);
        let hint = Signature::from_bytes(&sig)
            .map(|s| s.inverse_hint().to_bytes())
            .unwrap_or([1; 32]);
        let keys = match EcdsaPublicKey::from_sec1(&raw) {
            Ok(k) => vec![k.to_compressed().to_vec(), k.to_uncompressed().to_vec()],
            Err(_) => vec![raw],
        };
        for key in keys {
            for policy in [LowSPolicy::AllowHighS, LowSPolicy::RequireLowS] {
                for inverse_hint in [&hint[..], &[0; 32], &[0xff; 32], &[1; 32], &hint[..31]] {
                    let expected =
                        verify_prehash_with_hint(&key, &digest, &sig, inverse_hint, policy);
                    for &window in WINDOWS {
                        let item = FreshEcdsaItem {
                            public_key: &key,
                            digest: &digest,
                            signature: &sig,
                            inverse_hint,
                        };
                        let mut out = [true; 2];
                        let actual = verify_fresh_packed_batch_prehash_with_hints_gwindow(
                            &[item],
                            policy,
                            &mut workspace,
                            &mut out,
                            window,
                        )
                        .map(|()| out[0])
                        .map_err(|e| {
                            assert_eq!(e.index, 0);
                            e.error
                        });
                        assert_eq!(actual, expected, "{} {window:?} {policy:?}", f[0]);
                        assert!(out[1]);
                    }
                }
            }
        }
        count += 1;
    }
    assert_eq!(count, 306);
}

#[test]
fn actual_hundred_fresh_keys_match_packed_w8_and_revalidate_every_generation() {
    let mut wide = Box::new(GeneratorWideFreshEcdsaWorkspace::<100>::default());
    let mut base = Box::new(PackedFreshEcdsaWorkspace::<100>::default());
    assert_eq!(wide.storage_bytes(), base.storage_bytes());
    for generation in 0..2u64 {
        let secrets: Vec<_> = (1..=100).map(|i| secret(i + 100 * generation)).collect();
        let keys: Vec<_> = secrets.iter().map(|s| public_key(s).unwrap()).collect();
        let full: Vec<_> = keys
            .iter()
            .map(|k| EcdsaPublicKey::from_sec1(k).unwrap().to_uncompressed())
            .collect();
        let mut digests: Vec<_> = (0..100u64).map(|i| sha256(&i.to_be_bytes())).collect();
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
        for (i, d) in digests.iter_mut().enumerate() {
            if i % 3 == 1 {
                d[0] ^= 1;
            }
        }
        let mut wrong = [0; 32];
        wrong[31] = 1;
        for compressed in [false, true] {
            let mut items: Vec<_> = (0..100)
                .map(|i| FreshEcdsaItem {
                    public_key: if compressed { &keys[i] } else { &full[i] },
                    digest: &digests[i],
                    signature: &signatures[i],
                    inverse_hint: &hints[i],
                })
                .collect();
            for policy in [LowSPolicy::AllowHighS, LowSPolicy::RequireLowS] {
                let mut expected = [true; 101];
                verify_fresh_packed_batch_prehash_with_hints(
                    &items,
                    policy,
                    &mut base,
                    &mut expected,
                    FreshEcdsaArithmetic::JacobianWindow8,
                )
                .unwrap();
                for &window in WINDOWS {
                    let mut out = [true; 101];
                    verify_fresh_packed_batch_prehash_with_hints_gwindow(
                        &items, policy, &mut wide, &mut out, window,
                    )
                    .unwrap();
                    assert_eq!(out, expected, "{window:?} generation={generation}");
                    let saved = items[99].public_key;
                    items[99].public_key = &[];
                    let mut untouched = [false; 101];
                    assert_eq!(
                        verify_fresh_packed_batch_prehash_with_hints_gwindow(
                            &items,
                            policy,
                            &mut wide,
                            &mut untouched,
                            window
                        ),
                        Err(BatchError {
                            index: 99,
                            error: Error::PublicKey
                        })
                    );
                    assert_eq!(untouched, [false; 101]);
                    items[99].public_key = saved;
                    let saved = items[99].inverse_hint;
                    assert_ne!(saved, &wrong);
                    items[99].inverse_hint = &wrong;
                    assert_eq!(
                        verify_fresh_packed_batch_prehash_with_hints_gwindow(
                            &items,
                            policy,
                            &mut wide,
                            &mut untouched,
                            window
                        ),
                        Err(BatchError {
                            index: 99,
                            error: Error::InverseHint
                        })
                    );
                    assert_eq!(untouched, [false; 101]);
                    items[99].inverse_hint = saved;
                    verify_fresh_packed_batch_prehash_with_hints_gwindow(
                        &items, policy, &mut wide, &mut out, window,
                    )
                    .unwrap();
                    assert_eq!(out, expected);
                }
            }
        }
    }
}

#[test]
fn empty_capacity_bounds_and_identity_equations_are_unchanged() {
    let mut workspace = GeneratorWideFreshEcdsaWorkspace::<0>::default();
    let mut out = [true];
    for &window in WINDOWS {
        verify_fresh_packed_batch_prehash_with_hints_gwindow(
            &[],
            LowSPolicy::RequireLowS,
            &mut workspace,
            &mut out,
            window,
        )
        .unwrap();
        assert!(out[0]);
        let empty = FreshEcdsaItem {
            public_key: &[],
            digest: &[],
            signature: &[],
            inverse_hint: &[],
        };
        assert_eq!(
            verify_fresh_packed_batch_prehash_with_hints_gwindow(
                &[empty],
                LowSPolicy::RequireLowS,
                &mut workspace,
                &mut out,
                window
            ),
            Err(BatchError {
                index: 1,
                error: Error::BatchCapacity
            })
        );
    }
    let key = PublicKey::from_sec1_bytes(&public_key(&secret(17)).unwrap()).unwrap();
    let table = NativeVerificationTable::from_public_key(&key);
    for (k, l) in [
        (Scalar::ZERO, Scalar::ZERO),
        (-Scalar::from(17u64), Scalar::ONE),
    ] {
        for r in [Scalar::ZERO, Scalar::ONE, -Scalar::ONE] {
            assert!(
                !table.lincomb_generator_x_matches_jacobian_generator_wide_vartime::<8>(&k, &l, &r)
            );
            assert!(
                !table
                    .lincomb_generator_x_matches_jacobian_generator_wide_vartime::<10>(&k, &l, &r)
            );
            assert!(
                !table
                    .lincomb_generator_x_matches_jacobian_generator_wide_vartime::<12>(&k, &l, &r)
            );
            #[cfg(feature = "generator-window14")]
            assert!(
                !table
                    .lincomb_generator_x_matches_jacobian_generator_wide_vartime::<14>(&k, &l, &r)
            );
        }
    }
}
