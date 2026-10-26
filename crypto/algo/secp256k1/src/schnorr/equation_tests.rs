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
    // Independent complete scalar multiplication/addition, without the new
    // native table, joint recoder or incomplete Jacobian formulas.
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
    for bit in [63usize, 64, 127, 128, 129, 191, 255] {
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
        check_equation::<12>(&s, &AffinePoint::GENERATOR, &e);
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
        assert_eq!(verify::<12>(&public, &message, &signature), Ok(true));
        let mut changed = message.clone();
        changed.push(1);
        assert_eq!(verify::<8>(&public, &changed, &signature), Ok(false));
        assert_eq!(verify::<12>(&public, &changed, &signature), Ok(false));
        // No successful result/table survives a call with a changed scalar.
        let mut bad = signature;
        bad[63] ^= 1;
        let expected = schnorr_verify(&public, &message, &bad);
        assert_eq!(verify::<8>(&public, &message, &bad), expected);
        assert_eq!(verify::<12>(&public, &message, &bad), expected);
        assert_eq!(verify::<8>(&public, &message, &signature), Ok(true));
    }
}
