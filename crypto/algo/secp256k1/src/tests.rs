use super::*;
use experimental::{ExplicitRSignature, InverseEncodedSignature};
use std::{vec, vec::Vec};
mod window8_tests;

fn hex(text: &str) -> Vec<u8> {
    assert_eq!(text.len() % 2, 0);
    text.as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(core::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

#[test]
fn shared_constant_pool_matches_all_oracle_inputs_and_checked_hint_failures() {
    let constants = NativeEcdsaVerificationConstants::new();
    assert_eq!(
        constants.storage_bytes(),
        core::mem::size_of_val(&constants)
    );
    let order = hex("fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141");
    let zero = [0u8; 32];
    let mut one = [0u8; 32];
    one[31] = 1;
    let short = [1u8; 31];
    let long = [1u8; 33];
    let mut checked_rows = 0;
    for line in include_str!("../tests/vectors/independent-ecdsa.csv")
        .lines()
        .skip(1)
    {
        let fields: Vec<_> = line.split(',').collect();
        let Ok(key) = NativePreparedEcdsaPublicKey::from_sec1(&hex(fields[1])) else {
            continue;
        };
        let digest = hex(fields[2]);
        let signature = hex(fields[3]);
        let good = Signature::from_bytes(&signature)
            .ok()
            .map(|s| s.inverse_hint().to_bytes());
        let mut hints: Vec<&[u8]> = vec![&zero, &one, &order, &short, &long];
        if let Some(good) = &good {
            hints.push(good);
        }
        for policy in [LowSPolicy::AllowHighS, LowSPolicy::RequireLowS] {
            for hint in &hints {
                assert_eq!(
                    key.verify_prehash_with_hint_and_constants(
                        &digest, &signature, hint, policy, &constants
                    ),
                    key.verify_prehash_with_hint(&digest, &signature, hint, policy),
                    "{} {policy:?} hint length {}",
                    fields[0],
                    hint.len(),
                );
            }
        }
        checked_rows += 1;
    }
    assert_eq!(checked_rows, 267);
}

fn secret(index: u64) -> [u8; 32] {
    let mut out = [0; 32];
    out[24..].copy_from_slice(&index.to_be_bytes());
    out
}

#[test]
fn rfc6979_signatures_hash_boundaries_and_both_s_policies() {
    let mut count = 0;
    for row in include_str!("../tests/vectors/ecdsa-rfc6979.csv")
        .lines()
        .skip(1)
    {
        let fields: Vec<_> = row.split(',').collect();
        let (secret, digest, low, high, public) = (
            hex(fields[0]),
            hex(fields[1]),
            hex(fields[2]),
            hex(fields[3]),
            hex(fields[5]),
        );
        assert_eq!(public_key(&secret).unwrap().as_slice(), public);
        assert_eq!(sign_prehash(&secret, &digest).unwrap().as_slice(), low);
        let prepared = PreparedEcdsaPublicKey::from_sec1(&public).unwrap();
        let native = NativePreparedEcdsaPublicKey::from_sec1(&public).unwrap();
        for (sig, is_low) in [(&low, true), (&high, false)] {
            assert_eq!(Signature::from_bytes(sig).unwrap().is_low_s(), is_low);
            let hint = Signature::from_bytes(sig)
                .unwrap()
                .inverse_hint()
                .to_bytes();
            for policy in [LowSPolicy::AllowHighS, LowSPolicy::RequireLowS] {
                let expected = is_low || policy == LowSPolicy::AllowHighS;
                for backend in [
                    Inversion::VariableTime,
                    Inversion::ConstantTime,
                    Inversion::SafeGcd,
                ] {
                    assert_eq!(
                        verify_prehash_with_inversion(&public, &digest, sig, policy, backend),
                        Ok(expected)
                    );
                    assert_eq!(
                        native.verify_prehash_with_inversion(&digest, sig, policy, backend),
                        Ok(expected)
                    );
                }
                assert_eq!(
                    verify_prehash_reference(&public, &digest, sig, policy),
                    Ok(expected)
                );
                assert_eq!(
                    verify_prehash_with_hint(&public, &digest, sig, &hint, policy),
                    Ok(expected)
                );
                assert_eq!(prepared.verify_prehash(&digest, sig, policy), Ok(expected));
                assert_eq!(native.verify_prehash(&digest, sig, policy), Ok(expected));
                assert_eq!(
                    prepared.verify_prehash_with_hint(&digest, sig, &hint, policy),
                    Ok(expected)
                );
                assert_eq!(
                    native.verify_prehash_with_hint(&digest, sig, &hint, policy),
                    Ok(expected)
                );
                assert_eq!(
                    native.verify_prehash_with_hint_jacobian(&digest, sig, &hint, policy),
                    Ok(expected)
                );
            }
        }
        count += 1;
    }
    assert_eq!(count, 8);
}

#[test]
fn independent_python_integer_oracle_corpus_and_error_order() {
    let mut count = 0;
    for line in include_str!("../tests/vectors/independent-ecdsa.csv")
        .lines()
        .skip(1)
    {
        let fields: Vec<_> = line.split(',').collect();
        let key = hex(fields[1]);
        let digest = hex(fields[2]);
        let signature = hex(fields[3]);
        assert_eq!(
            NativePreparedEcdsaPublicKey::from_sec1(&key).is_ok(),
            EcdsaPublicKey::from_sec1(&key).is_ok(),
            "{} native key validation",
            fields[0]
        );
        let expected = match fields[4] {
            "true" => Ok(true),
            "false" => Ok(false),
            "error:PublicKey" => Err(Error::PublicKey),
            "error:Digest" => Err(Error::Digest),
            "error:Signature" => Err(Error::Signature),
            other => panic!("unknown expectation {other}"),
        };
        for backend in [Inversion::VariableTime, Inversion::SafeGcd] {
            assert_eq!(
                verify_prehash_with_inversion(
                    &key,
                    &digest,
                    &signature,
                    LowSPolicy::AllowHighS,
                    backend
                ),
                expected,
                "{} {backend:?}",
                fields[0]
            );
        }
        assert_eq!(
            verify_prehash_reference(&key, &digest, &signature, LowSPolicy::AllowHighS),
            expected,
            "{} reference",
            fields[0]
        );
        if let Ok(prepared) = PreparedEcdsaPublicKey::from_sec1(&key) {
            let native = NativePreparedEcdsaPublicKey::from_sec1(&key).unwrap();
            assert_eq!(
                prepared.verify_prehash(&digest, &signature, LowSPolicy::AllowHighS),
                expected,
                "{} prepared",
                fields[0]
            );
            assert_eq!(
                native.verify_prehash(&digest, &signature, LowSPolicy::AllowHighS),
                expected,
                "{} native table",
                fields[0]
            );
            assert_eq!(
                native.verify_prehash_with_inversion(
                    &digest,
                    &signature,
                    LowSPolicy::AllowHighS,
                    Inversion::SafeGcd
                ),
                expected,
                "{} native safegcd",
                fields[0]
            );
            // A valid hint where a signature parses, and a canonical dummy
            // otherwise, preserves digest/signature error-order coverage too.
            let hint = Signature::from_bytes(&signature)
                .map(|s| s.inverse_hint().to_bytes())
                .unwrap_or(secret(1));
            assert_eq!(
                native.verify_prehash_with_hint_jacobian(
                    &digest,
                    &signature,
                    &hint,
                    LowSPolicy::AllowHighS
                ),
                expected,
                "{} native Jacobian checked hint",
                fields[0]
            );
            if digest.len() == 32 {
                if let Ok(parsed) = Signature::from_bytes(&signature) {
                    let hint = parsed.inverse_hint().to_bytes();
                    assert_eq!(
                        verify_prehash_with_hint(
                            &key,
                            &digest,
                            &signature,
                            &hint,
                            LowSPolicy::AllowHighS
                        ),
                        expected,
                        "{} checked hint",
                        fields[0]
                    );
                    let inverse = InverseEncodedSignature::from_standard(&signature).unwrap();
                    assert_eq!(
                        inverse.verify_prehash(&key, &digest),
                        expected,
                        "{} inverse encoded",
                        fields[0]
                    );
                    let explicit = ExplicitRSignature::from_standard(
                        &key,
                        &digest,
                        &signature,
                        LowSPolicy::AllowHighS,
                    );
                    if expected == Ok(true) {
                        let explicit = explicit.unwrap();
                        assert_eq!(explicit.to_standard().as_slice(), signature);
                        assert_eq!(
                            explicit.verify_prehash(&key, &digest, LowSPolicy::AllowHighS),
                            Ok(true),
                            "{} explicit R",
                            fields[0]
                        );
                        let decoded = ExplicitRSignature::from_bytes(&explicit.to_bytes()).unwrap();
                        assert_eq!(
                            decoded.verify_prehash(&key, &digest, LowSPolicy::AllowHighS),
                            Ok(true)
                        );
                    } else {
                        assert!(
                            explicit.is_err(),
                            "{} invalid explicit-R conversion",
                            fields[0]
                        );
                    }
                }
            }
        }
        count += 1;
    }
    assert_eq!(count, 306);
}

#[test]
fn checked_hints_reject_zero_noncanonical_and_wrong_relations() {
    let key = public_key(&secret(3)).unwrap();
    let digest = sha256(b"checked inverse");
    let signature = sign_prehash(&secret(3), &digest).unwrap();
    let native = NativePreparedEcdsaPublicKey::from_sec1(&key).unwrap();
    let valid = Signature::from_bytes(&signature)
        .unwrap()
        .inverse_hint()
        .to_bytes();
    let other = Signature::from_bytes(&sign_prehash(&secret(3), &sha256(b"different")).unwrap())
        .unwrap()
        .inverse_hint()
        .to_bytes();
    assert_ne!(valid, other);
    assert_eq!(
        native.verify_prehash_with_hint(&digest, &signature, &other, LowSPolicy::RequireLowS),
        Err(Error::InverseHint)
    );
    assert_eq!(
        native.verify_prehash_with_hint_jacobian(
            &digest,
            &signature,
            &other,
            LowSPolicy::RequireLowS
        ),
        Err(Error::InverseHint)
    );
    assert_eq!(
        verify_prehash_with_hint(&key, &digest, &signature, &other, LowSPolicy::RequireLowS),
        Err(Error::InverseHint)
    );
    for invalid in [vec![], vec![0; 32], vec![0xff; 32], valid[..31].to_vec()] {
        assert_eq!(
            native.verify_prehash_with_hint(&digest, &signature, &invalid, LowSPolicy::RequireLowS),
            Err(Error::InverseHint)
        );
        assert_eq!(
            native.verify_prehash_with_hint_jacobian(
                &digest,
                &signature,
                &invalid,
                LowSPolicy::RequireLowS
            ),
            Err(Error::InverseHint)
        );
        assert_eq!(
            verify_prehash_with_hint(&key, &digest, &signature, &invalid, LowSPolicy::RequireLowS),
            Err(Error::InverseHint)
        );
    }
    assert_eq!(
        verify_prehash_with_hint(&key, &digest, &signature, &valid, LowSPolicy::RequireLowS),
        Ok(true)
    );
}

#[test]
fn public_jacobian_matches_complete_arithmetic_with_degenerate_and_full_width_scalars() {
    use k256::elliptic_curve::{
        bigint::U256,
        group::Group,
        ops::{LinearCombination, Reduce},
        point::AffineCoordinates,
    };
    use k256::{ProjectivePoint, PublicKey, Scalar};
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
        let table = k256::NativeVerificationTable::from_public_key(&key);
        let q = ProjectivePoint::from(*key.as_affine());
        for k in &scalars {
            for l in &scalars {
                let reference = ProjectivePoint::lincomb(&ProjectivePoint::GENERATOR, k, &q, l);
                let r = <Scalar as Reduce<U256>>::reduce_bytes(&reference.to_affine().x());
                assert_eq!(
                    table.lincomb_generator_x_matches_jacobian_vartime(k, l, &r),
                    !bool::from(reference.is_identity()),
                    "key={key_index}, k={k:?}, l={l:?}"
                );
                assert!(!table.lincomb_generator_x_matches_jacobian_vartime(
                    k,
                    l,
                    &(r + Scalar::ONE)
                ));
            }
        }
    }
}

#[test]
fn exact_batch_checks_every_row_capacity_and_recovery_after_errors() {
    let keys: Vec<_> = (1..=12).map(|i| public_key(&secret(i)).unwrap()).collect();
    let digests: Vec<_> = (1..=12).map(|i| sha256(&[i])).collect();
    let signatures: Vec<_> = (1..=12)
        .map(|i| sign_prehash(&secret(i as u64), &digests[i - 1]).unwrap())
        .collect();
    let items: Vec<_> = (0..12)
        .map(|i| BatchItem {
            public_key: &keys[i],
            digest: &digests[i],
            signature: &signatures[i],
        })
        .collect();
    let mut workspace = BatchWorkspace::<12>::default();
    let mut out = [false; 13];
    verify_batch_prehash(&items, LowSPolicy::RequireLowS, &mut workspace, &mut out).unwrap();
    assert_eq!(&out[..12], &[true; 12]);
    assert!(!out[12]);
    for changed_index in 0..12 {
        let mut changed = items.clone();
        changed[changed_index].digest = &digests[(changed_index + 1) % 12];
        verify_batch_prehash(&changed, LowSPolicy::RequireLowS, &mut workspace, &mut out).unwrap();
        for (i, result) in out[..12].iter().enumerate() {
            assert_eq!(*result, i != changed_index);
        }
    }
    let before = out;
    let mut malformed = items.clone();
    malformed[5].signature = &[0; 64];
    assert_eq!(
        verify_batch_prehash(
            &malformed,
            LowSPolicy::RequireLowS,
            &mut workspace,
            &mut out
        ),
        Err(BatchError {
            index: 5,
            error: Error::Signature
        })
    );
    assert_eq!(out, before);
    assert_eq!(
        verify_batch_prehash(
            &items,
            LowSPolicy::RequireLowS,
            &mut workspace,
            &mut out[..11]
        ),
        Err(BatchError {
            index: 12,
            error: Error::BatchCapacity
        })
    );
    let mut small = BatchWorkspace::<11>::default();
    assert_eq!(
        verify_batch_prehash(&items, LowSPolicy::RequireLowS, &mut small, &mut out),
        Err(BatchError {
            index: 12,
            error: Error::BatchCapacity
        })
    );
    verify_batch_prehash(&[], LowSPolicy::RequireLowS, &mut workspace, &mut []).unwrap();
    verify_batch_prehash(
        &items[..1],
        LowSPolicy::RequireLowS,
        &mut workspace,
        &mut out,
    )
    .unwrap();
    verify_batch_prehash(&items, LowSPolicy::RequireLowS, &mut workspace, &mut out).unwrap();
    assert_eq!(&out[..12], &[true; 12]);
}

#[test]
fn experimental_encodings_are_validated_and_round_trip_standard_signatures() {
    for index in 1..=16 {
        let secret = secret(index);
        let key = public_key(&secret).unwrap();
        let digest = sha256(&index.to_be_bytes());
        let wrong = sha256(b"wrong digest");
        let standard = sign_prehash(&secret, &digest).unwrap();
        let inverse = InverseEncodedSignature::from_standard(&standard).unwrap();
        assert_eq!(inverse.to_standard(), standard);
        let inverse = InverseEncodedSignature::from_bytes(&inverse.to_bytes()).unwrap();
        assert_eq!(inverse.verify_prehash(&key, &digest), Ok(true));
        assert_eq!(inverse.verify_prehash(&key, &wrong), Ok(false));
        let explicit = ExplicitRSignature::sign_prehash(&secret, &digest).unwrap();
        assert_eq!(explicit.to_standard(), standard);
        let explicit = ExplicitRSignature::from_bytes(&explicit.to_bytes()).unwrap();
        assert_eq!(
            explicit.verify_prehash(&key, &digest, LowSPolicy::RequireLowS),
            Ok(true)
        );
        assert_eq!(
            explicit.verify_prehash(&key, &wrong, LowSPolicy::RequireLowS),
            Ok(false)
        );
        let converted =
            ExplicitRSignature::from_standard(&key, &digest, &standard, LowSPolicy::RequireLowS)
                .unwrap();
        assert_eq!(converted.to_bytes(), explicit.to_bytes());
        assert!(
            ExplicitRSignature::from_standard(&key, &wrong, &standard, LowSPolicy::RequireLowS)
                .is_err()
        );
        let mut negated_r = explicit.to_bytes();
        negated_r[0] ^= 1;
        assert_eq!(
            ExplicitRSignature::from_bytes(&negated_r)
                .unwrap()
                .verify_prehash(&key, &digest, LowSPolicy::RequireLowS),
            Ok(false)
        );
    }
    assert!(InverseEncodedSignature::from_bytes(&[0; 64]).is_err());
    assert!(ExplicitRSignature::from_bytes(&[0; 65]).is_err());
}

#[test]
fn all_pinned_bip340_vectors_direct_prepared_and_exact_signing() {
    let mut count = 0;
    let challenge = PreparedSchnorrChallenge::new();
    for line in include_str!("../tests/vectors/bip340.csv").lines().skip(1) {
        let fields: Vec<_> = line.split(',').collect();
        let key = hex(fields[2]);
        let message = hex(fields[4]);
        let signature = hex(fields[5]);
        let expected = fields[6] == "TRUE";
        let baseline = schnorr_verify(&key, &message, &signature);
        assert_eq!(
            schnorr_verify_with_challenge(&key, &message, &signature, &challenge),
            baseline,
            "midstate vector {}",
            fields[0]
        );
        assert_eq!(
            NativePreparedSchnorrPublicKey::from_bytes(&key).is_ok(),
            SchnorrPublicKey::from_bytes(&key).is_ok(),
            "native key vector {}",
            fields[0]
        );
        assert_eq!(
            schnorr_verify(&key, &message, &signature).unwrap_or(false),
            expected,
            "vector {}",
            fields[0]
        );
        if let Ok(prepared) = PreparedSchnorrPublicKey::from_bytes(&key) {
            let native = NativePreparedSchnorrPublicKey::from_bytes(&key).unwrap();
            assert_eq!(
                native.verify(&message, &signature),
                baseline,
                "native vector {}",
                fields[0]
            );
            assert_eq!(
                native.verify_with_challenge(&message, &signature, &challenge),
                baseline,
                "native midstate vector {}",
                fields[0]
            );
            assert_eq!(
                prepared.verify_with_challenge(&message, &signature, &challenge),
                baseline,
                "canonical midstate vector {}",
                fields[0]
            );
            assert_eq!(
                SchnorrPublicKey::from_bytes(&key)
                    .unwrap()
                    .verify_with_challenge(&message, &signature, &challenge),
                baseline
            );
            assert_eq!(
                prepared.verify(&message, &signature).unwrap_or(false),
                expected,
                "prepared vector {}",
                fields[0]
            );
        }
        if !fields[1].is_empty() {
            let secret = hex(fields[1]);
            let aux: [u8; 32] = hex(fields[3]).try_into().unwrap();
            let context = SchnorrSigningKey::from_bytes(&secret).unwrap();
            assert_eq!(context.public_key().as_slice(), key);
            assert_eq!(context.sign(&message, &aux).unwrap().as_slice(), signature);
            assert_eq!(
                schnorr_sign(&secret, &message, &aux).unwrap().as_slice(),
                signature
            );
        }
        count += 1;
    }
    assert_eq!(count, 19);
    let key = schnorr_public_key(&secret(3)).unwrap();
    // Zero is a canonical BIP340 scalar encoding, not an encoding error.
    assert_eq!(schnorr_verify(&key, b"zero", &[0; 64]), Ok(false));
}

#[test]
fn bip340_native_and_prepared_challenge_reuse_across_sha_boundaries_and_errors() {
    let challenge = PreparedSchnorrChallenge::new();
    let order = hex("fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141");
    let field = hex("fffffffffffffffffffffffffffffffffffffffffffffffffffffffefffffc2f");
    for index in 1..=8 {
        let signing = SchnorrSigningKey::from_bytes(&secret(index)).unwrap();
        let key = signing.public_key();
        let parsed = SchnorrPublicKey::from_bytes(&key).unwrap();
        let canonical = PreparedSchnorrPublicKey::from_bytes(&key).unwrap();
        let native = NativePreparedSchnorrPublicKey::from_bytes(&key).unwrap();
        for length in [0, 1, 31, 32, 55, 56, 63, 64, 65, 127, 128, 129, 256, 4096] {
            let message: Vec<_> = (0..length)
                .map(|i| (i as u8).wrapping_add(index as u8))
                .collect();
            let signature = signing.sign(&message, &[index as u8; 32]).unwrap();
            assert_eq!(
                native.verify_with_challenge(&message, &signature, &challenge),
                Ok(true)
            );
            assert_eq!(
                canonical.verify_with_challenge(&message, &signature, &challenge),
                Ok(true)
            );
            assert_eq!(
                parsed.verify_with_challenge(&message, &signature, &challenge),
                Ok(true)
            );
            let mut bad_s = signature;
            bad_s[32..].copy_from_slice(&order);
            let mut bad_r = signature;
            bad_r[..32].copy_from_slice(&field);
            for bad in [
                bad_s.as_slice(),
                bad_r.as_slice(),
                &signature[..63],
                &[0; 64],
            ] {
                let expected = schnorr_verify(&key, &message, bad);
                assert_eq!(
                    native.verify_with_challenge(&message, bad, &challenge),
                    expected
                );
                assert_eq!(
                    canonical.verify_with_challenge(&message, bad, &challenge),
                    expected
                );
                assert_eq!(
                    schnorr_verify_with_challenge(&key, &message, bad, &challenge),
                    expected
                );
            }
            let mut changed = message.clone();
            changed.push(0x53);
            assert_eq!(
                native.verify_with_challenge(&changed, &signature, &challenge),
                Ok(false)
            );
            // Invalid invocations cannot poison either retained immutable input.
            assert_eq!(
                native.verify_with_challenge(&message, &signature, &challenge),
                Ok(true)
            );
        }
    }
}

#[test]
fn public_inversion_backends_match_on_order_and_bit_boundaries() {
    let mut values: Vec<[u8; 32]> = (1..=32).map(secret).collect();
    for bit in 0..256 {
        let mut scalar = [0; 32];
        scalar[31 - bit / 8] = 1 << (bit % 8);
        values.push(scalar);
    }
    values.push(
        hex("fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364140")
            .try_into()
            .unwrap(),
    );
    for value in values {
        let reference = invert_public_scalar(&value, Inversion::ConstantTime).unwrap();
        assert_eq!(
            invert_public_scalar(&value, Inversion::VariableTime),
            Ok(reference)
        );
        assert_eq!(
            invert_public_scalar(&value, Inversion::SafeGcd),
            Ok(reference)
        );
    }
    for mode in [
        Inversion::VariableTime,
        Inversion::ConstantTime,
        Inversion::SafeGcd,
    ] {
        assert_eq!(invert_public_scalar(&[0; 32], mode), Err(Error::Scalar));
        assert_eq!(invert_public_scalar(&[0xff; 32], mode), Err(Error::Scalar));
    }
}

#[path = "tests/simd4_field_tests.rs"]
mod simd4_field_tests;
#[path = "tests/simd_msm_points_tests.rs"]
mod simd_msm_points_tests;
mod xyzz_tests;
