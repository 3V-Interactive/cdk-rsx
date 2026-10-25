//! Public-input pipeline experiments. Every invocation validates the original
//! signature and hint bytes; this module retains no signature/result cache.
use super::{LowSPolicy, NativePreparedEcdsaPublicKey};
use crate::{Error, digest_scalar, nonzero_scalar};
use k256::{Scalar, elliptic_curve::scalar::IsHigh};

pub(super) struct CheckedEquation {
    pub(super) r: Scalar,
    pub(super) u1: Scalar,
    pub(super) u2: Scalar,
}

impl CheckedEquation {
    pub(super) fn decode(
        digest: &[u8],
        signature: &[u8],
        hint: &[u8],
        policy: LowSPolicy,
    ) -> Result<Option<Self>, Error> {
        // Preserve the baseline order: digest, compact signature, hint, inverse
        // relation, then low-S policy. Scalar conversion is not an inverse.
        let z = digest_scalar(digest)?;
        let signature: &[u8; 64] = signature.try_into().map_err(|_| Error::Signature)?;
        let r = nonzero_scalar(&signature[..32], Error::Signature)?;
        let s = nonzero_scalar(&signature[32..], Error::Signature)?;
        let w = nonzero_scalar(hint, Error::InverseHint)?;
        if s * w != Scalar::ONE {
            return Err(Error::InverseHint);
        }
        if policy == LowSPolicy::RequireLowS && bool::from(s.is_high()) {
            return Ok(None);
        }
        Ok(Some(Self {
            r,
            u1: z * w,
            u2: r * w,
        }))
    }
}

impl NativePreparedEcdsaPublicKey {
    /// Experiment A: decode r/s/w once and test low-S directly. The ordinary
    /// native table, point formulas and final comparison are unchanged. All
    /// encoding/range checks and s*w=1 run on every call, including repetitions.
    pub fn verify_prehash_with_hint_decode_once(
        &self,
        digest: &[u8],
        signature: &[u8],
        hint: &[u8],
        policy: LowSPolicy,
    ) -> Result<bool, Error> {
        let Some(equation) = CheckedEquation::decode(digest, signature, hint, policy)? else {
            return Ok(false);
        };
        Ok(self
            .0
            .lincomb_generator_vartime(&equation.u1, &equation.u2)
            .x_matches_scalar_vartime(&equation.r))
    }

    /// Experiment B: A plus direct-destination signed wNAF scratch. This is
    /// public-only variable-time verification, with the same point formulas,
    /// generator/key tables and complete per-invocation checks as A.
    pub fn verify_prehash_with_hint_pipeline(
        &self,
        digest: &[u8],
        signature: &[u8],
        hint: &[u8],
        policy: LowSPolicy,
    ) -> Result<bool, Error> {
        let Some(equation) = CheckedEquation::decode(digest, signature, hint, policy)? else {
            return Ok(false);
        };
        Ok(self
            .0
            .lincomb_generator_pipeline_vartime(&equation.u1, &equation.u2)
            .x_matches_scalar_vartime(&equation.r))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Signature, sha256, sign_prehash};
    use std::{vec, vec::Vec};

    fn hex(text: &str) -> Vec<u8> {
        text.as_bytes()
            .chunks_exact(2)
            .map(|pair| u8::from_str_radix(core::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect()
    }

    fn assert_parity(
        key: &NativePreparedEcdsaPublicKey,
        digest: &[u8],
        signature: &[u8],
        hint: &[u8],
        policy: LowSPolicy,
    ) {
        let expected = key.verify_prehash_with_hint(digest, signature, hint, policy);
        assert_eq!(
            key.verify_prehash_with_hint_decode_once(digest, signature, hint, policy),
            expected,
            "decode-once parity"
        );
        assert_eq!(
            key.verify_prehash_with_hint_pipeline(digest, signature, hint, policy),
            expected,
            "direct-recoding parity"
        );
    }

    #[test]
    fn independent_equations_both_s_policies_and_wrong_hints_match_baseline() {
        for line in include_str!("../../tests/vectors/independent-ecdsa.csv")
            .lines()
            .skip(1)
        {
            let fields: Vec<_> = line.split(',').collect();
            let Ok(key) = NativePreparedEcdsaPublicKey::from_sec1(&hex(fields[1])) else {
                continue;
            };
            let digest = hex(fields[2]);
            let signature = hex(fields[3]);
            let valid_hint = Signature::from_bytes(&signature)
                .map(|signature| signature.inverse_hint().to_bytes())
                .unwrap_or([1; 32]);
            for policy in [LowSPolicy::AllowHighS, LowSPolicy::RequireLowS] {
                for hint in [&valid_hint[..], &[0; 32], &[0xff; 32], &valid_hint[..31]] {
                    assert_parity(&key, &digest, &signature, hint, policy);
                }
            }
        }
    }

    #[test]
    fn error_order_and_scalar_boundaries_are_unchanged() {
        let mut secret = [0; 32];
        secret[31] = 9;
        let digest = sha256(b"pipeline validation");
        let signature = sign_prehash(&secret, &digest).unwrap();
        let parsed = Signature::from_bytes(&signature).unwrap();
        let high = parsed.opposite_s().to_bytes();
        let key =
            NativePreparedEcdsaPublicKey::from_sec1(&crate::public_key(&secret).unwrap()).unwrap();
        let order = hex("fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141");
        let half = hex("7fffffffffffffffffffffffffffffff5d576e7357a4501ddfe92f46681b20a0");
        let high_boundary = hex("7fffffffffffffffffffffffffffffff5d576e7357a4501ddfe92f46681b20a1");
        let mut signatures = vec![
            vec![],
            signature[..63].to_vec(),
            signature.to_vec(),
            high.to_vec(),
        ];
        for scalar in [&[0; 32][..], &order, &[0xff; 32], &half, &high_boundary] {
            let mut bad_r = signature;
            bad_r[..32].copy_from_slice(scalar);
            signatures.push(bad_r.to_vec());
            let mut bad_s = signature;
            bad_s[32..].copy_from_slice(scalar);
            signatures.push(bad_s.to_vec());
        }
        for signature in signatures {
            let correct_hint = Signature::from_bytes(&signature)
                .map(|signature| signature.inverse_hint().to_bytes())
                .unwrap_or([1; 32]);
            for digest in [&digest[..], &digest[..31], &[]] {
                for hint in [&correct_hint[..], &[0; 32], &order, &[1; 32], &[]] {
                    for policy in [LowSPolicy::AllowHighS, LowSPolicy::RequireLowS] {
                        assert_parity(&key, digest, &signature, hint, policy);
                    }
                }
            }
        }
        // Hint relation failure precedes the high-S policy, as in the control.
        assert_eq!(
            key.verify_prehash_with_hint_decode_once(
                &digest,
                &high,
                &[1; 32],
                LowSPolicy::RequireLowS
            ),
            Err(Error::InverseHint)
        );
        let hint = Signature::from_bytes(&high)
            .unwrap()
            .inverse_hint()
            .to_bytes();
        assert_eq!(
            key.verify_prehash_with_hint_pipeline(&digest, &high, &hint, LowSPolicy::RequireLowS),
            Ok(false)
        );
    }

    #[test]
    fn recoding_preserves_point_results_including_identity_and_zero_terms() {
        let mut secret = [0; 32];
        secret[31] = 17;
        let public =
            k256::PublicKey::from_sec1_bytes(&crate::public_key(&secret).unwrap()).unwrap();
        let table = k256::NativeVerificationTable::from_public_key(&public);
        for k in [
            Scalar::ZERO,
            Scalar::ONE,
            -Scalar::ONE,
            Scalar::from(u64::MAX),
        ] {
            for l in [
                Scalar::ZERO,
                Scalar::ONE,
                -Scalar::ONE,
                Scalar::from(1u64 << 63),
            ] {
                assert_eq!(
                    table.lincomb_generator_pipeline_vartime(&k, &l),
                    table.lincomb_generator_vartime(&k, &l)
                );
            }
        }
        let mut k = Scalar::ONE;
        let mut l = -Scalar::ONE;
        for _ in 0..100 {
            k = k * Scalar::from(0x1000003du64) + Scalar::from(0xdeadbeefu64);
            l = l * Scalar::from(0x10001u64) + k;
            assert_eq!(
                table.lincomb_generator_pipeline_vartime(&k, &l),
                table.lincomb_generator_vartime(&k, &l)
            );
        }
    }
}
