//! Fresh-key checked-hint composition. All external bytes are checked during
//! this call; any native Q table is constructed locally and immediately used.
use super::pipeline::CheckedEquation;
use super::{LowSPolicy, NativePreparedEcdsaPublicKey};
use crate::{Error, parse_public};
use k256::ProjectivePoint;

impl NativePreparedEcdsaPublicKey {
    /// Decode-once scalar pipeline plus the existing public Jacobian equations
    /// and direct signed width-five recoding. Every use checks s*w and low-S.
    pub fn verify_prehash_with_hint_jacobian_pipeline(
        &self,
        digest: &[u8],
        signature: &[u8],
        hint: &[u8],
        policy: LowSPolicy,
    ) -> Result<bool, Error> {
        let Some(eq) = CheckedEquation::decode(digest, signature, hint, policy)? else {
            return Ok(false);
        };
        Ok(self
            .0
            .lincomb_generator_x_matches_jacobian_pipeline_vartime(&eq.u1, &eq.u2, &eq.r))
    }

    /// As above, using the established width-eight immutable G-only table.
    pub fn verify_prehash_with_hint_jacobian_window8_pipeline(
        &self,
        digest: &[u8],
        signature: &[u8],
        hint: &[u8],
        policy: LowSPolicy,
    ) -> Result<bool, Error> {
        let Some(eq) = CheckedEquation::decode(digest, signature, hint, policy)? else {
            return Ok(false);
        };
        Ok(self
            .0
            .lincomb_generator_x_matches_jacobian_window8_pipeline_vartime(&eq.u1, &eq.u2, &eq.r))
    }
}

/// Fresh raw SEC1 verification with one native scalar decoding pass. No key
/// table or validated signature/hint is retained from a previous call.
pub fn verify_prehash_with_hint_fresh_decode_once(
    public_key: &[u8],
    digest: &[u8],
    signature: &[u8],
    hint: &[u8],
    policy: LowSPolicy,
) -> Result<bool, Error> {
    let key = parse_public(public_key)?;
    let Some(eq) = CheckedEquation::decode(digest, signature, hint, policy)? else {
        return Ok(false);
    };
    Ok(
        ProjectivePoint::lincomb_generator_vartime(&eq.u1, &key.to_projective(), &eq.u2)
            .x_matches_scalar_vartime(&eq.r),
    )
}

macro_rules! fresh_native {
    ($name:ident, $method:ident, $doc:literal) => {
        #[doc = $doc]
        pub fn $name(
            public_key: &[u8],
            digest: &[u8],
            signature: &[u8],
            hint: &[u8],
            policy: LowSPolicy,
        ) -> Result<bool, Error> {
            // Match the ordinary raw-key error order, but perform each external
            // check once. Native-table preparation follows scalar admission.
            let key = parse_public(public_key)?;
            let Some(eq) = CheckedEquation::decode(digest, signature, hint, policy)? else {
                return Ok(false);
            };
            let table = k256::NativeVerificationTable::from_public_key(&key);
            Ok(table.$method(&eq.u1, &eq.u2, &eq.r))
        }
    };
}

fresh_native!(
    verify_prehash_with_hint_fresh_jacobian_pipeline,
    lincomb_generator_x_matches_jacobian_pipeline_vartime,
    "Fresh SEC1 + checked scalar decoding + native Q preparation + public Jacobian width-five verification, all in this call."
);
fresh_native!(
    verify_prehash_with_hint_fresh_jacobian_window8_pipeline,
    lincomb_generator_x_matches_jacobian_window8_pipeline_vartime,
    "Fresh SEC1 + checked scalar decoding + native Q preparation + public Jacobian with shared width-eight G table, all in this call."
);

/// Fresh raw SEC1 candidate using the homogeneous direct-recoding control.
/// All byte validation and native table construction run in this call.
pub fn verify_prehash_with_hint_fresh_native_pipeline(
    public_key: &[u8],
    digest: &[u8],
    signature: &[u8],
    hint: &[u8],
    policy: LowSPolicy,
) -> Result<bool, Error> {
    let key = parse_public(public_key)?;
    let Some(eq) = CheckedEquation::decode(digest, signature, hint, policy)? else {
        return Ok(false);
    };
    let table = k256::NativeVerificationTable::from_public_key(&key);
    Ok(table
        .lincomb_generator_pipeline_vartime(&eq.u1, &eq.u2)
        .x_matches_scalar_vartime(&eq.r))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Signature, verify_prehash_with_hint};
    use k256::{Scalar, elliptic_curve::point::AffineCoordinates};
    use std::{vec, vec::Vec};

    type Verify = fn(&[u8], &[u8], &[u8], &[u8], LowSPolicy) -> Result<bool, Error>;
    const CANDIDATES: &[Verify] = &[
        verify_prehash_with_hint_fresh_decode_once,
        verify_prehash_with_hint_fresh_native_pipeline,
        verify_prehash_with_hint_fresh_jacobian_pipeline,
        verify_prehash_with_hint_fresh_jacobian_window8_pipeline,
    ];

    fn hex(text: &str) -> Vec<u8> {
        text.as_bytes()
            .chunks_exact(2)
            .map(|pair| u8::from_str_radix(core::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect()
    }

    #[test]
    fn fresh_candidates_match_independent_oracle_and_raw_control_for_both_policies() {
        for line in include_str!("../../tests/vectors/independent-ecdsa.csv")
            .lines()
            .skip(1)
        {
            let fields: Vec<_> = line.split(',').collect();
            let key = hex(fields[1]);
            let digest = hex(fields[2]);
            let signature = hex(fields[3]);
            let hint = Signature::from_bytes(&signature)
                .map(|sig| sig.inverse_hint().to_bytes())
                .unwrap_or([1; 32]);
            let independent = match fields[4] {
                "true" => Ok(true),
                "false" => Ok(false),
                "error:PublicKey" => Err(Error::PublicKey),
                "error:Digest" => Err(Error::Digest),
                "error:Signature" => Err(Error::Signature),
                other => panic!("unknown oracle verdict {other}"),
            };
            for policy in [LowSPolicy::AllowHighS, LowSPolicy::RequireLowS] {
                for (hint_index, hint) in [&hint[..], &[0; 32], &[0xff; 32], &[1; 32], &hint[..31]]
                    .into_iter()
                    .enumerate()
                {
                    let expected =
                        verify_prehash_with_hint(&key, &digest, &signature, hint, policy);
                    if policy == LowSPolicy::AllowHighS && hint_index == 0 {
                        assert_eq!(expected, independent, "oracle {}", fields[0]);
                    }
                    for (index, verify) in CANDIDATES.iter().enumerate() {
                        assert_eq!(
                            verify(&key, &digest, &signature, hint, policy),
                            expected,
                            "{} candidate {index} {policy:?}",
                            fields[0]
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn fresh_error_order_and_high_s_relation_checks_are_unchanged() {
        let mut secret = [0; 32];
        secret[31] = 23;
        let public = crate::public_key(&secret).unwrap();
        let uncompressed = super::super::EcdsaPublicKey::from_sec1(&public)
            .unwrap()
            .to_uncompressed();
        let digest = crate::sha256(b"fresh inputs");
        let signature = crate::sign_prehash(&secret, &digest).unwrap();
        let high = Signature::from_bytes(&signature)
            .unwrap()
            .opposite_s()
            .to_bytes();
        let high_hint = Signature::from_bytes(&high)
            .unwrap()
            .inverse_hint()
            .to_bytes();
        let hint = Signature::from_bytes(&signature)
            .unwrap()
            .inverse_hint()
            .to_bytes();
        let order = hex("fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141");
        let mut bad_r = signature;
        bad_r[..32].copy_from_slice(&order);
        let mut bad_s = signature;
        bad_s[32..].fill(0);
        for public in [&public[..], &uncompressed[..], &[0; 33], &[]] {
            for digest in [&digest[..], &digest[..31], &[]] {
                for signature in [&signature[..], &high[..], &bad_r[..], &bad_s[..], &[]] {
                    for hint in [
                        &hint[..],
                        &high_hint[..],
                        &[0; 32],
                        &order[..],
                        &[1; 32],
                        &[],
                    ] {
                        for policy in [LowSPolicy::AllowHighS, LowSPolicy::RequireLowS] {
                            let expected =
                                verify_prehash_with_hint(public, digest, signature, hint, policy);
                            for verify in CANDIDATES {
                                assert_eq!(
                                    verify(public, digest, signature, hint, policy),
                                    expected
                                );
                            }
                        }
                    }
                }
            }
        }
        for verify in CANDIDATES {
            assert_eq!(
                verify(&public, &digest, &high, &[1; 32], LowSPolicy::RequireLowS),
                Err(Error::InverseHint)
            );
            assert_eq!(
                verify(&public, &digest, &high, &high_hint, LowSPolicy::RequireLowS),
                Ok(false)
            );
            assert_eq!(
                verify(&public, &digest, &high, &high_hint, LowSPolicy::AllowHighS),
                Ok(true)
            );
        }
    }

    #[test]
    fn combined_recoders_keep_jacobian_point_equations_and_identity_semantics() {
        let mut secret = [0; 32];
        secret[31] = 17;
        let public =
            k256::PublicKey::from_sec1_bytes(&crate::public_key(&secret).unwrap()).unwrap();
        let table = k256::NativeVerificationTable::from_public_key(&public);
        let pairs = vec![
            (Scalar::ZERO, Scalar::ZERO),
            (Scalar::ONE, Scalar::ZERO),
            (Scalar::ZERO, Scalar::ONE),
            (-Scalar::from(17u64), Scalar::ONE),
            (Scalar::ONE, -Scalar::ONE),
            (-Scalar::ONE, Scalar::from(u64::MAX)),
        ];
        let test = |k: Scalar, l: Scalar| {
            let point = table.lincomb_generator_vartime(&k, &l);
            let r = crate::digest_scalar(&point.to_affine().x()).unwrap();
            for r in [r, Scalar::ONE, -Scalar::ONE] {
                let expected = point.x_matches_scalar_vartime(&r);
                assert_eq!(
                    table.lincomb_generator_x_matches_jacobian_pipeline_vartime(&k, &l, &r),
                    expected
                );
                assert_eq!(
                    table.lincomb_generator_x_matches_jacobian_window8_pipeline_vartime(&k, &l, &r),
                    expected
                );
            }
        };
        for (k, l) in pairs {
            test(k, l);
        }
        let mut k = Scalar::ONE;
        let mut l = -Scalar::ONE;
        for _ in 0..100 {
            k = k * Scalar::from(0x1000003du64) + Scalar::from(0xdeadbeefu64);
            l = l * Scalar::from(0x10001u64) + k;
            test(k, l);
        }
    }
}
