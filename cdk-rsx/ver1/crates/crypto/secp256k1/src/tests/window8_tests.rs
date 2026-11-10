use super::*;
use k256::elliptic_curve::{
    bigint::U256,
    group::Group,
    ops::{LinearCombination, Reduce},
    point::AffineCoordinates,
};
use k256::{NativeVerificationTable, ProjectivePoint, PublicKey, Scalar};

// Compile the exact private primitive, without exposing a recoder/importer in
// the reusable public API. There is no second mirrored implementation.
#[path = "../../../vendor/k256/src/arithmetic/prepared/window8_recode.rs"]
mod recode;

#[test]
fn recoder_reconstructs_carry_boundaries_and_both_signs() {
    let mut cases = vec![
        (0, 0),
        (1, 0),
        (127, 0),
        (128, 0),
        (255, 0),
        (256, 0),
        (u64::MAX, 0),
        (0, 1),
        (u64::MAX, 1),
        (0, 1 << 63),
        (u64::MAX, u64::MAX),
        (0xaaaaaaaaaaaaaaaa, 0x5555555555555555),
    ];
    for index in 0..64 {
        let bytes = sha256(&[index]);
        cases.push((
            u64::from_be_bytes(bytes[..8].try_into().unwrap()),
            u64::from_be_bytes(bytes[8..16].try_into().unwrap()),
        ));
    }
    for (lo, hi) in cases {
        for negative in [false, true] {
            let mut digits = [42; 129];
            recode::recode(lo, hi, negative, &mut digits);
            let mut bytes = [0; 32];
            bytes[16..24].copy_from_slice(&hi.to_be_bytes());
            bytes[24..].copy_from_slice(&lo.to_be_bytes());
            let value = digest_scalar(&bytes).unwrap();
            let mut reconstructed = Scalar::ZERO;
            let mut power = Scalar::ONE;
            let mut previous = None;
            for (position, &digit) in digits.iter().enumerate() {
                if digit != 0 {
                    assert_ne!(digit & 1, 0);
                    assert!(digit.unsigned_abs() <= 127);
                    if let Some(previous) = previous {
                        assert!(position - previous >= 8);
                    }
                    previous = Some(position);
                    let absolute = Scalar::from(digit.unsigned_abs() as u64);
                    reconstructed += (if digit < 0 { -absolute } else { absolute }) * power;
                }
                power += power;
            }
            assert_eq!(reconstructed, if negative { -value } else { value });
            // This input executes the 255+1 window before a carry reaches bit128.
            if lo == u64::MAX && hi == u64::MAX {
                assert_eq!(digits[0], if negative { 1 } else { -1 });
                assert_eq!(digits[128], if negative { -1 } else { 1 });
                assert!(digits[1..128].iter().all(|&digit| digit == 0));
            }
        }
    }
}

#[test]
fn every_frozen_generator_and_endomorphism_entry_matches_complete_arithmetic() {
    let key = PublicKey::from_sec1_bytes(&public_key(&secret(3)).unwrap()).unwrap();
    let table = NativeVerificationTable::from_public_key(&key);
    let lambda = nonzero_scalar(
        &hex("5363ad4cc05c30e0a5261c028812645a122e22ea20816678df02967c1b23bd72"),
        Error::Scalar,
    )
    .unwrap();
    for odd in (1u64..128).step_by(2) {
        for k in [
            Scalar::from(odd),
            -Scalar::from(odd),
            lambda * Scalar::from(odd),
            -(lambda * Scalar::from(odd)),
        ] {
            let point = ProjectivePoint::GENERATOR * k;
            let r = <Scalar as Reduce<U256>>::reduce_bytes(&point.to_affine().x());
            assert!(table.lincomb_generator_x_matches_jacobian_window8_vartime(
                &k,
                &Scalar::ZERO,
                &r
            ));
        }
    }
}

#[test]
fn coefficient_pairs_cover_zero_negative_full_width_and_infinity_results() {
    let mut scalars = vec![
        Scalar::ZERO,
        Scalar::ONE,
        Scalar::from(2u64),
        Scalar::from(15u64),
        Scalar::from(16u64),
        Scalar::from(17u64),
        -Scalar::ONE,
    ];
    for i in 0..7 {
        scalars.push(<Scalar as Reduce<U256>>::reduce_bytes(&sha256(&[i]).into()));
    }
    for key_index in [1, 2, 17] {
        let key = PublicKey::from_sec1_bytes(&public_key(&secret(key_index)).unwrap()).unwrap();
        let table = NativeVerificationTable::from_public_key(&key);
        let q = ProjectivePoint::from(*key.as_affine());
        for k in &scalars {
            for l in &scalars {
                let reference = ProjectivePoint::lincomb(&ProjectivePoint::GENERATOR, k, &q, l);
                let r = <Scalar as Reduce<U256>>::reduce_bytes(&reference.to_affine().x());
                assert_eq!(
                    table.lincomb_generator_x_matches_jacobian_window8_vartime(k, l, &r),
                    !bool::from(reference.is_identity()),
                    "key={key_index}, k={k:?}, l={l:?}"
                );
                assert!(!table.lincomb_generator_x_matches_jacobian_window8_vartime(
                    k,
                    l,
                    &(r + Scalar::ONE)
                ));
            }
        }
    }
}

#[test]
fn all_saved_oracles_and_exact_validation_policy_match_controls() {
    let mut count = 0;
    for line in include_str!("../../tests/vectors/independent-ecdsa.csv")
        .lines()
        .skip(1)
    {
        let fields: Vec<_> = line.split(',').collect();
        let key = hex(fields[1]);
        let digest = hex(fields[2]);
        let signature = hex(fields[3]);
        let expected = match fields[4] {
            "true" => Ok(true),
            "false" => Ok(false),
            "error:PublicKey" => Err(Error::PublicKey),
            "error:Digest" => Err(Error::Digest),
            "error:Signature" => Err(Error::Signature),
            other => panic!("unknown expectation {other}"),
        };
        let result = NativePreparedEcdsaPublicKey::from_sec1(&key).and_then(|native| {
            let hint = Signature::from_bytes(&signature)
                .map(|signature| signature.inverse_hint().to_bytes())
                .unwrap_or(secret(1));
            native.verify_prehash_with_hint_jacobian_window8(
                &digest,
                &signature,
                &hint,
                LowSPolicy::AllowHighS,
            )
        });
        assert_eq!(result, expected, "saved oracle {}", fields[0]);
        count += 1;
    }
    assert_eq!(count, 306);
    for row in include_str!("../../tests/vectors/ecdsa-rfc6979.csv")
        .lines()
        .skip(1)
    {
        let fields: Vec<_> = row.split(',').collect();
        let native = NativePreparedEcdsaPublicKey::from_sec1(&hex(fields[5])).unwrap();
        let digest = hex(fields[1]);
        let low = hex(fields[2]);
        let low_hint = Signature::from_bytes(&low)
            .unwrap()
            .inverse_hint()
            .to_bytes();
        for (signature, low_s) in [(low, true), (hex(fields[3]), false)] {
            let hint = Signature::from_bytes(&signature)
                .unwrap()
                .inverse_hint()
                .to_bytes();
            for policy in [LowSPolicy::AllowHighS, LowSPolicy::RequireLowS] {
                assert_eq!(
                    native.verify_prehash_with_hint_jacobian_window8(
                        &digest, &signature, &hint, policy
                    ),
                    Ok(low_s || policy == LowSPolicy::AllowHighS),
                );
                if !low_s {
                    assert_eq!(
                        native.verify_prehash_with_hint_jacobian_window8(
                            &digest, &signature, &low_hint, policy
                        ),
                        Err(Error::InverseHint),
                    );
                }
                for invalid in [vec![], vec![0; 32], vec![0xff; 32], hint[..31].to_vec()] {
                    assert_eq!(
                        native.verify_prehash_with_hint_jacobian_window8(
                            &digest, &signature, &invalid, policy
                        ),
                        Err(Error::InverseHint),
                    );
                }
            }
        }
    }
}
