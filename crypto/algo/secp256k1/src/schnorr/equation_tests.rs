// SPDX-License-Identifier: Apache-2.0
use super::*;
use k256::AffinePoint;
use k256::elliptic_curve::{
    PrimeField,
    group::{Group, prime::PrimeCurveAffine},
};
use std::vec::Vec;

fn hex(value: &str) -> Vec<u8> {
    value
        .as_bytes()
        .chunks_exact(2)
        .map(|v| u8::from_str_radix(core::str::from_utf8(v).unwrap(), 16).unwrap())
        .collect()
}

fn verify<const W: usize>(public: &[u8], message: &[u8], signature: &[u8]) -> Result<bool, Error> {
    let key = SchnorrPublicKey::from_bytes(public)?;
    let (s, e, r) = inputs(&key.to_bytes(), message, signature, None)?;
    // A canonical nonsquare nonce X is a well-formed incorrect signature.
    let Ok(nonce) = SchnorrPublicKey::from_bytes(&r) else {
        return Ok(false);
    };
    Ok(ProjectivePoint::verify_schnorr_equation_fresh_vartime::<W>(
        &s,
        key.0.as_affine(),
        &e,
        nonce.0.as_affine(),
    ))
}

#[test]
fn fresh_schnorr_jacobian_equation_all19_official_vectors_and_exact_signing() {
    let mut count = 0;
    for line in include_str!("../../tests/vectors/bip340.csv")
        .lines()
        .skip(1)
    {
        let fields: Vec<_> = line.split(',').collect();
        let public = hex(fields[2]);
        let message = hex(fields[4]);
        let signature = hex(fields[5]);
        let expected = schnorr_verify(&public, &message, &signature);
        assert_eq!(
            verify::<8>(&public, &message, &signature),
            expected,
            "G8 vector {}",
            fields[0]
        );
        assert_eq!(
            verify::<10>(&public, &message, &signature),
            expected,
            "G10 vector {}",
            fields[0]
        );
        assert_eq!(
            verify::<12>(&public, &message, &signature),
            expected,
            "G12 vector {}",
            fields[0]
        );
        assert_eq!(expected.unwrap_or(false), fields[6] == "TRUE");
        if !fields[1].is_empty() {
            let auxiliary: [u8; 32] = hex(fields[3]).try_into().unwrap();
            assert_eq!(
                schnorr_sign(&hex(fields[1]), &message, &auxiliary)
                    .unwrap()
                    .as_slice(),
                signature
            );
        }
        count += 1;
    }
    assert_eq!(count, 19);
}

fn check_equation<const W: usize>(s: &Scalar, public: &AffinePoint, e: &Scalar) {
    // Independent complete scalar multiplication/addition, without the shared
    // denominator table, joint recoder or incomplete Jacobian formulas.
    let expected = ProjectivePoint::GENERATOR * *s - ProjectivePoint::from(*public) * *e;
    let nonce = expected.to_affine();
    let finite = !bool::from(expected.is_identity()) && !bool::from(public.is_identity());
    assert_eq!(
        ProjectivePoint::verify_schnorr_equation_fresh_vartime::<W>(s, public, e, &nonce),
        finite
    );
    assert!(
        !ProjectivePoint::verify_schnorr_equation_fresh_vartime::<W>(
            s,
            public,
            e,
            &AffinePoint::IDENTITY
        )
    );
    if finite {
        // Opposite Y shares X and must reject; this is a full point relation.
        assert!(
            !ProjectivePoint::verify_schnorr_equation_fresh_vartime::<W>(s, public, e, &-nonce)
        );
        assert!(
            !ProjectivePoint::verify_schnorr_equation_fresh_vartime::<W>(
                s,
                public,
                e,
                &expected.double().to_affine()
            )
        );
    }
}

#[test]
fn fresh_schnorr_jacobian_equations_zero_identity_full_width_and_split_carries() {
    let mut scalars = std::vec![
        Scalar::ZERO,
        Scalar::ONE,
        -Scalar::ONE,
        Scalar::from(u64::MAX)
    ];
    scalars.extend((3u64..16).step_by(2).map(Scalar::from));
    for bit in [8usize, 9, 10, 63, 64, 127, 128, 129, 191, 255] {
        let mut bytes = [0u8; 32];
        bytes[31 - bit / 8] = 1 << (bit % 8);
        let value = Option::<Scalar>::from(Scalar::from_repr(bytes.into())).unwrap();
        scalars.extend([value - Scalar::ONE, value, value + Scalar::ONE]);
    }
    let keys = [
        AffinePoint::IDENTITY,
        AffinePoint::GENERATOR,
        -AffinePoint::GENERATOR,
        (ProjectivePoint::GENERATOR * Scalar::from(17u64)).to_affine(),
    ];
    for public in keys {
        for (i, s) in scalars.iter().enumerate() {
            for e in [scalars[(3 * i + 1) % scalars.len()], *s, -*s, Scalar::ZERO] {
                check_equation::<8>(s, &public, &e);
                check_equation::<10>(s, &public, &e);
                check_equation::<12>(s, &public, &e);
            }
        }
    }
    // Explicit legal s=0 / e=0 equations and the zero-result rejection.
    for (s, e) in [
        (Scalar::ZERO, -Scalar::ONE),
        (Scalar::ONE, Scalar::ZERO),
        (Scalar::ZERO, Scalar::ZERO),
        (Scalar::ONE, Scalar::ONE),
    ] {
        check_equation::<8>(&s, &AffinePoint::GENERATOR, &e);
        check_equation::<10>(&s, &AffinePoint::GENERATOR, &e);
        check_equation::<12>(&s, &AffinePoint::GENERATOR, &e);
    }
}

#[test]
fn fresh_global_z_matches_rare_nonce_x_above_scalar_order() {
    let mut encoded = [0u8; 33];
    encoded[0] = 2;
    encoded[1..].copy_from_slice(&hex(
        "FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141",
    ));
    let point = (0..256)
        .find_map(|_| {
            if let Ok(point) = PublicKey::from_sec1_bytes(&encoded) {
                return Some(*point.as_affine());
            }
            for byte in encoded[1..].iter_mut().rev() {
                let (next, carry) = byte.overflowing_add(1);
                *byte = next;
                if !carry {
                    break;
                }
            }
            None
        })
        .expect("a nearby canonical field X has an even curve lift");
    for accepted in [
        ProjectivePoint::verify_schnorr_equation_fresh_vartime::<8>(
            &Scalar::ZERO,
            &point,
            &-Scalar::ONE,
            &point,
        ),
        ProjectivePoint::verify_schnorr_equation_fresh_vartime::<10>(
            &Scalar::ZERO,
            &point,
            &-Scalar::ONE,
            &point,
        ),
        ProjectivePoint::verify_schnorr_equation_fresh_vartime::<12>(
            &Scalar::ZERO,
            &point,
            &-Scalar::ONE,
            &point,
        ),
    ] {
        assert!(accepted, "R.x is a field element, never reduced modulo n");
    }
}

#[test]
fn fresh_global_z_covers_all_odd_signs_endomorphism_and_scalar_bits() {
    let public = (ProjectivePoint::GENERATOR * Scalar::from(73u64)).to_affine();
    let bytes: [u8; 32] = hex("5363AD4CC05C30E0A5261C028812645A122E22EA20816678DF02967C1B23BD72")
        .try_into()
        .unwrap();
    let lambda = Option::<Scalar>::from(Scalar::from_repr(bytes.into())).unwrap();
    assert_eq!(
        ProjectivePoint::from(public) * lambda,
        ProjectivePoint::from(public).endomorphism()
    );
    for odd in (1u64..16).step_by(2) {
        let scalar = Scalar::from(odd);
        for coefficient in [scalar, -scalar, scalar * lambda, -scalar * lambda] {
            check_equation::<8>(&Scalar::ZERO, &public, &-coefficient);
            check_equation::<10>(&Scalar::ZERO, &public, &-coefficient);
            check_equation::<12>(&Scalar::ZERO, &public, &-coefficient);
        }
    }
    for bit in 0..256usize {
        let mut bytes = [0u8; 32];
        bytes[31 - bit / 8] = 1 << (bit % 8);
        let scalar = Option::<Scalar>::from(Scalar::from_repr(bytes.into())).unwrap();
        check_equation::<8>(&scalar, &public, &-scalar);
        check_equation::<10>(&scalar, &public, &-scalar);
        check_equation::<12>(&scalar, &public, &-scalar);
    }
}

#[test]
fn fresh_schnorr_equations_hundred_unrelated_signers_variable_messages_and_recovery() {
    let lengths = [0usize, 1, 31, 32, 33, 63, 64, 65, 127, 128, 129, 256];
    for i in 0..100u64 {
        let mut secret = [0u8; 32];
        secret[24..].copy_from_slice(&(i + 1).to_be_bytes());
        let public = schnorr_public_key(&secret).unwrap();
        let message: Vec<_> = (0..lengths[i as usize % lengths.len()])
            .map(|j| (j as u8).wrapping_add(i as u8))
            .collect();
        let signature = schnorr_sign(&secret, &message, &[i as u8; 32]).unwrap();
        assert_eq!(verify::<8>(&public, &message, &signature), Ok(true));
        assert_eq!(verify::<10>(&public, &message, &signature), Ok(true));
        assert_eq!(verify::<12>(&public, &message, &signature), Ok(true));
        let mut changed = message.clone();
        changed.push(1);
        assert_eq!(verify::<8>(&public, &changed, &signature), Ok(false));
        assert_eq!(verify::<10>(&public, &changed, &signature), Ok(false));
        assert_eq!(verify::<12>(&public, &changed, &signature), Ok(false));
        // No successful result/table survives a call with a changed scalar.
        let mut bad = signature;
        bad[63] ^= 1;
        let expected = schnorr_verify(&public, &message, &bad);
        assert_eq!(verify::<8>(&public, &message, &bad), expected);
        assert_eq!(verify::<10>(&public, &message, &bad), expected);
        assert_eq!(verify::<12>(&public, &message, &bad), expected);
        assert_eq!(verify::<8>(&public, &message, &signature), Ok(true));
    }
}

fn check_public_split(scalar: &Scalar) {
    let actual = k256::public_verification_split_scalar(scalar);
    for ((bytes, negative), (magnitude, reference_negative)) in actual
        .into_iter()
        .zip(k256::public_msm_split_scalar(scalar))
    {
        assert_eq!(negative, reference_negative);
        assert_eq!(magnitude.to_bytes()[..16], [0; 16]);
        assert_eq!(bytes, magnitude.to_bytes()[16..]);
    }
    let signed = actual.map(|(bytes, negative)| {
        let mut full = [0u8; 32];
        full[16..].copy_from_slice(&bytes);
        let magnitude = Option::<Scalar>::from(Scalar::from_repr(full.into())).unwrap();
        if negative { -magnitude } else { magnitude }
    });
    let lambda: [u8; 32] = hex("5363AD4CC05C30E0A5261C028812645A122E22EA20816678DF02967C1B23BD72")
        .try_into()
        .unwrap();
    let lambda = Option::<Scalar>::from(Scalar::from_repr(lambda.into())).unwrap();
    assert_eq!(signed[0] + lambda * signed[1], *scalar);
}

#[test]
fn public_verification_split_exact_signed_reference_and_full_width_boundaries() {
    use k256::elliptic_curve::{bigint::U256, ops::Reduce};
    for scalar in [Scalar::ZERO, Scalar::ONE, -Scalar::ONE] {
        check_public_split(&scalar);
    }
    for bit in 0..256 {
        let mut bytes = [0u8; 32];
        bytes[31 - bit / 8] = 1 << (bit % 8);
        let power = Option::<Scalar>::from(Scalar::from_repr(bytes.into())).unwrap();
        for scalar in [
            power,
            power - Scalar::ONE,
            power + Scalar::ONE,
            -Scalar::ONE - power,
        ] {
            check_public_split(&scalar);
        }
    }
    let mut state = 0xb41a_2b17_765e_c087u64;
    for _ in 0..4096 {
        let mut bytes = [0u8; 32];
        for chunk in bytes.chunks_exact_mut(8) {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            chunk.copy_from_slice(&state.to_be_bytes());
        }
        let scalar = <Scalar as Reduce<U256>>::reduce_bytes(&bytes.into());
        check_public_split(&scalar);
    }
}

#[test]
fn public_verification_split_matches_independent_python_integer_vectors() {
    let mut count = 0;
    // Reuse the existing frozen independent-integer corpus, without another
    // runtime implementation or a duplicated vector artifact.
    for line in include_str!("../../../batch/tests/vectors/public-scalar.csv")
        .lines()
        .skip(1)
    {
        let fields: Vec<_> = line.split(',').collect();
        let bytes: [u8; 32] = hex(fields[0]).try_into().unwrap();
        let scalar = Option::<Scalar>::from(Scalar::from_repr(bytes.into())).unwrap();
        for (i, (magnitude, negative)) in k256::public_verification_split_scalar(&scalar)
            .into_iter()
            .enumerate()
        {
            assert_eq!(negative, fields[3 + 2 * i] == "1");
            assert_eq!(magnitude.as_slice(), hex(fields[4 + 2 * i]));
        }
        count += 1;
    }
    assert_eq!(count, 329);
}
