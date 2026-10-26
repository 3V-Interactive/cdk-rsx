use super::*;
use crate::{
    EcdsaPublicKey, Signature, public_key, sha256, sign_prehash, verify_prehash_with_hint,
};
use k256::elliptic_curve::{bigint::U256, group::Group, ops::Reduce, point::AffineCoordinates};
use k256::{ProjectivePoint, PublicKey, PublicSimd4Equation, PublicSimd4Workspace, Scalar};
use std::{boxed::Box, vec, vec::Vec};
const SCHEDULES: [FreshEcdsaSimdSchedule; 2] = [
    FreshEcdsaSimdSchedule::FixedQuartets,
    FreshEcdsaSimdSchedule::DenseMixedAdds,
];
fn hex(s: &str) -> Vec<u8> {
    s.as_bytes()
        .chunks_exact(2)
        .map(|s| u8::from_str_radix(core::str::from_utf8(s).unwrap(), 16).unwrap())
        .collect()
}
fn secret(i: u64) -> [u8; 32] {
    let mut s = [0; 32];
    s[24..].copy_from_slice(&i.to_be_bytes());
    s
}
#[test]
fn simd4_saved306_oracles_both_encodings_policies_and_rejection_order() {
    let mut ws = Simd4FreshEcdsaWorkspace::<1>::default();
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
                for hint in [&hint[..], &[0; 32], &[255; 32], &[1; 32], &hint[..31]] {
                    let expected = verify_prehash_with_hint(&key, &digest, &sig, hint, policy);
                    for schedule in SCHEDULES {
                        let mut output = [true; 2];
                        let item = FreshEcdsaItem {
                            public_key: &key,
                            digest: &digest,
                            signature: &sig,
                            inverse_hint: hint,
                        };
                        let result = verify_fresh_simd4_batch_prehash_with_hints(
                            &[item],
                            policy,
                            &mut ws,
                            &mut output,
                            schedule,
                        );
                        assert_eq!(
                            result.map(|_| output[0]).map_err(|e| e.error),
                            expected,
                            "{} {:?}",
                            f[0],
                            schedule
                        );
                        assert!(output[1]);
                        if expected.is_err() {
                            assert!(output[0]);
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
fn simd4_equation_kernels_match_complete_arithmetic_zero_negative_and_random_lanes() {
    let keys: Vec<_> = (1..=100)
        .map(|i| PublicKey::from_sec1_bytes(&public_key(&secret(i + 17)).unwrap()).unwrap())
        .collect();
    let tables: Vec<_> = keys
        .iter()
        .map(k256::NativeVerificationTable::from_public_key)
        .collect();
    let refs: Vec<_> = tables.iter().collect();
    let mut state = PublicSimd4Workspace::<100>::default();
    let mut k = Scalar::ONE;
    let mut l = -Scalar::ONE;
    for round in 0..8 {
        let mut equations = Vec::new();
        let mut expected = Vec::new();
        for i in 0..100 {
            k = k * Scalar::from(0x1000003du64) + Scalar::from(0xdeadbeefu64);
            l = l * Scalar::from(0x10001u64) + k;
            let (a, b) = match (i + round) % 13 {
                0 => (Scalar::ZERO, Scalar::ZERO),
                1 => (Scalar::ONE, Scalar::ZERO),
                2 => (-Scalar::ONE, Scalar::ZERO),
                3 => (Scalar::ZERO, Scalar::ONE),
                4 => (Scalar::ZERO, -Scalar::ONE),
                5 => (-Scalar::from((i + 18) as u64), Scalar::ONE),
                _ => (k, l),
            };
            let point =
                ProjectivePoint::GENERATOR * a + ProjectivePoint::from(*keys[i].as_affine()) * b;
            let mut r = <Scalar as Reduce<U256>>::reduce_bytes(&point.to_affine().x());
            let mut valid = !bool::from(point.is_identity());
            if i % 7 == 0 {
                r += Scalar::ONE;
                valid = false;
            }
            equations.push(Some(PublicSimd4Equation { k: a, l: b, r }));
            expected.push(valid);
        }
        for schedule in SCHEDULES {
            let mut actual = [false; 100];
            assert!(state.verify_with_g12(&refs, &equations, &mut actual, schedule));
            assert_eq!(actual.as_slice(), expected);
        }
    }
}
struct Row {
    key: Vec<u8>,
    digest: [u8; 32],
    signature: [u8; 64],
    hint: [u8; 32],
}
fn rows(n: usize, full: bool) -> Vec<Row> {
    (0..n)
        .map(|i| {
            let key = public_key(&secret(i as u64 + 1001)).unwrap();
            let key = if full {
                EcdsaPublicKey::from_sec1(&key)
                    .unwrap()
                    .to_uncompressed()
                    .to_vec()
            } else {
                key.to_vec()
            };
            let digest = sha256(&(i as u64).to_be_bytes());
            let signature = sign_prehash(&secret(i as u64 + 1001), &digest).unwrap();
            let hint = Signature::from_bytes(&signature)
                .unwrap()
                .inverse_hint()
                .to_bytes();
            Row {
                key,
                digest,
                signature,
                hint,
            }
        })
        .collect()
}
fn item(r: &Row) -> FreshEcdsaItem<'_> {
    FreshEcdsaItem {
        public_key: &r.key,
        digest: &r.digest,
        signature: &r.signature,
        inverse_hint: &r.hint,
    }
}
#[test]
fn simd4_fresh100_all_outputs_both_encodings_valid_invalid_mixed_reuse_and_atomic_errors() {
    let mut ws = Box::new(Simd4FreshEcdsaWorkspace::<100>::default());
    for full in [false, true] {
        let mut rows = rows(100, full);
        for pattern in 0..3 {
            for (i, row) in rows.iter_mut().enumerate() {
                row.digest = sha256(&(i as u64).to_be_bytes());
                if pattern == 1 || pattern == 2 && i % 2 == 1 {
                    row.digest[0] ^= 1;
                }
            }
            let items: Vec<_> = rows.iter().map(item).collect();
            for schedule in SCHEDULES {
                let mut out = [false; 101];
                out[100] = true;
                verify_fresh_simd4_batch_prehash_with_hints(
                    &items,
                    LowSPolicy::RequireLowS,
                    &mut ws,
                    &mut out,
                    schedule,
                )
                .unwrap();
                for i in 0..100 {
                    assert_eq!(out[i], pattern == 0 || pattern == 2 && i % 2 == 0);
                }
                assert!(out[100]);
            }
        }
        for schedule in SCHEDULES {
            let mut output = [true; 100];
            rows[37].hint = [0; 32];
            let items: Vec<_> = rows.iter().map(item).collect();
            let error = verify_fresh_simd4_batch_prehash_with_hints(
                &items,
                LowSPolicy::RequireLowS,
                &mut ws,
                &mut output,
                schedule,
            )
            .unwrap_err();
            assert_eq!(error.index, 37);
            assert_eq!(error.error, Error::InverseHint);
            assert!(output.iter().all(|v| *v));
        }
    }
    assert!(
        verify_fresh_simd4_batch_prehash_with_hints(
            &[],
            LowSPolicy::RequireLowS,
            &mut ws,
            &mut [],
            SCHEDULES[0]
        )
        .is_ok()
    );
}

#[test]
fn simd4_rare_r_plus_order_coordinate_and_strict_second_candidate_bound() {
    // Independently constructed x=n+2, y=sqrt(x³+7). For z=0,r=s=2,
    // k=0,l=1 and the valid equation requires the r+n candidate.
    let full = hex(
        "04fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd036414336b1aa62eb77c1973025cbcbea9740eed8eacdab8772268b395064453269d1d3",
    );
    let key = EcdsaPublicKey::from_sec1(&full).unwrap();
    let digest = [0; 32];
    let mut signature = [0; 64];
    signature[31] = 2;
    signature[63] = 2;
    let hint = Signature::from_bytes(&signature)
        .unwrap()
        .inverse_hint()
        .to_bytes();
    let mut workspace = Simd4FreshEcdsaWorkspace::<4>::default();
    for public in [key.to_compressed().to_vec(), key.to_uncompressed().to_vec()] {
        let item = FreshEcdsaItem {
            public_key: &public,
            digest: &digest,
            signature: &signature,
            inverse_hint: &hint,
        };
        assert_eq!(
            verify_prehash_with_hint(&public, &digest, &signature, &hint, LowSPolicy::RequireLowS),
            Ok(true)
        );
        for schedule in SCHEDULES {
            let mut out = [false; 4];
            verify_fresh_simd4_batch_prehash_with_hints(
                &[item; 4],
                LowSPolicy::RequireLowS,
                &mut workspace,
                &mut out,
                schedule,
            )
            .unwrap();
            assert_eq!(out, [true; 4]);
        }
    }
    // A nonzero digest and s=1 exercise both generator and Q terms while
    // forcing the same rare result R. All construction is fixture work.
    let digest2 = sha256(b"SIMD rare x plus n, nonzero generator term");
    let z = crate::digest_scalar(&digest2).unwrap();
    assert_ne!(z, Scalar::ZERO);
    let r_point = PublicKey::from_sec1_bytes(&full).unwrap();
    let q = (ProjectivePoint::from(*r_point.as_affine()) - ProjectivePoint::GENERATOR * z)
        * Scalar::from(2u64).invert().unwrap();
    let q = PublicKey::from_affine(q.to_affine()).unwrap();
    use k256::elliptic_curve::sec1::ToEncodedPoint;
    let mut signature2 = [0; 64];
    signature2[31] = 2;
    signature2[63] = 1;
    let mut hint2 = [0; 32];
    hint2[31] = 1;
    for compressed in [false, true] {
        let public = q.to_encoded_point(compressed);
        let item2 = FreshEcdsaItem {
            public_key: public.as_bytes(),
            digest: &digest2,
            signature: &signature2,
            inverse_hint: &hint2,
        };
        assert_eq!(
            verify_prehash_with_hint(
                item2.public_key,
                &digest2,
                &signature2,
                &hint2,
                LowSPolicy::RequireLowS
            ),
            Ok(true)
        );
        for schedule in SCHEDULES {
            let mut out = [false; 4];
            verify_fresh_simd4_batch_prehash_with_hints(
                &[item2; 4],
                LowSPolicy::RequireLowS,
                &mut workspace,
                &mut out,
                schedule,
            )
            .unwrap();
            assert_eq!(out, [true; 4]);
        }
    }
    // Deliberately wrong r=G.x+(p-n) would match if an ineligible r+n were
    // reduced modulo p before comparison. Mix it with an eligible rare lane.
    let g_public = ProjectivePoint::GENERATOR
        .to_affine()
        .to_encoded_point(true);
    let delta = crate::parse_scalar(
        &hex("000000000000000000000000000000014551231950b75fc4402da1722fc9baee"),
        Error::Scalar,
    )
    .unwrap();
    let bad_r = crate::digest_scalar(&ProjectivePoint::GENERATOR.to_affine().x()).unwrap() + delta;
    let mut bad_signature = [0; 64];
    bad_signature[..32].copy_from_slice(&bad_r.to_bytes());
    bad_signature[32..].copy_from_slice(&bad_r.to_bytes());
    let bad_hint = Signature::from_bytes(&bad_signature)
        .unwrap()
        .inverse_hint()
        .to_bytes();
    let bad = FreshEcdsaItem {
        public_key: g_public.as_bytes(),
        digest: &digest,
        signature: &bad_signature,
        inverse_hint: &bad_hint,
    };
    let good = FreshEcdsaItem {
        public_key: &full,
        digest: &digest,
        signature: &signature,
        inverse_hint: &hint,
    };
    assert_eq!(
        verify_prehash_with_hint(
            bad.public_key,
            bad.digest,
            bad.signature,
            bad.inverse_hint,
            LowSPolicy::AllowHighS
        ),
        Ok(false)
    );
    for schedule in SCHEDULES {
        let mut out = [true; 4];
        verify_fresh_simd4_batch_prehash_with_hints(
            &[good, bad, good, bad],
            LowSPolicy::AllowHighS,
            &mut workspace,
            &mut out,
            schedule,
        )
        .unwrap();
        assert_eq!(out, [true, false, true, false]);
    }
    let native_key = PublicKey::from_sec1_bytes(&full).unwrap();
    let table = k256::NativeVerificationTable::from_public_key(&native_key);
    let p_minus_n = crate::parse_scalar(
        &hex("000000000000000000000000000000014551231950b75fc4402da1722fc9baee"),
        Error::Scalar,
    )
    .unwrap();
    let rs = [
        Scalar::from(2u64),
        p_minus_n - Scalar::ONE,
        p_minus_n,
        -Scalar::ONE,
    ];
    let equations = rs.map(|r| {
        Some(PublicSimd4Equation {
            k: Scalar::ZERO,
            l: Scalar::ONE,
            r,
        })
    });
    let mut simd = PublicSimd4Workspace::<4>::default();
    for schedule in SCHEDULES {
        let mut out = [true; 4];
        assert!(simd.verify_with_g12(&[&table; 4], &equations, &mut out, schedule));
        assert_eq!(out, [true, false, false, false]);
    }
}

#[test]
fn simd4_capacities1_8_32_100_128_500_tile100_and_all_atomic_capacity_errors() {
    let original = rows(500, true);
    let mut workspace = Box::new(Simd4FreshEcdsaWorkspace::<100>::default());
    for len in [1, 8, 32, 100, 128, 500] {
        for schedule in SCHEDULES {
            let mut out = vec![false; len];
            for (tile, chunk) in original[..len].chunks(100).enumerate() {
                let items: Vec<_> = chunk.iter().map(item).collect();
                let offset = tile * 100;
                verify_fresh_simd4_batch_prehash_with_hints(
                    &items,
                    LowSPolicy::RequireLowS,
                    &mut workspace,
                    &mut out[offset..offset + chunk.len()],
                    schedule,
                )
                .unwrap();
            }
            assert!(out.iter().all(|v| *v));
        }
    }
    let items: Vec<_> = original[..101].iter().map(item).collect();
    let mut out = [true; 101];
    for schedule in SCHEDULES {
        assert_eq!(
            verify_fresh_simd4_batch_prehash_with_hints(
                &items,
                LowSPolicy::RequireLowS,
                &mut workspace,
                &mut out,
                schedule
            ),
            Err(BatchError {
                index: 101,
                error: Error::BatchCapacity
            })
        );
        assert!(out.iter().all(|v| *v));
        assert_eq!(
            verify_fresh_simd4_batch_prehash_with_hints(
                &items[..100],
                LowSPolicy::RequireLowS,
                &mut workspace,
                &mut out[..99],
                schedule
            ),
            Err(BatchError {
                index: 100,
                error: Error::BatchCapacity
            })
        );
        assert!(out.iter().all(|v| *v));
    }
}
