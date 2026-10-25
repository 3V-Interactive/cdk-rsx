//! Nonstandard research encodings. Neither type is a standard ECDSA signature.
//!
//! These APIs do not perform randomized batch acceptance. Ordinary ECDSA and
//! BIP340 retain their own separate encodings and verification rules.
use crate::ecdsa::inverse;
use crate::{
    EcdsaPublicKey, EcdsaSigningKey, Error, Inversion, LowSPolicy, Signature, digest_scalar,
    nonzero_scalar, parse_public,
};
use k256::elliptic_curve::{
    bigint::{Encoding, U256},
    sec1::ToEncodedPoint,
};
use k256::{ProjectivePoint, PublicKey, Scalar};

/// Experimental r || w, with w = s^-1 mod n. The map from ordinary nonzero
/// ECDSA S is bijective, but cheap low-S enforcement is unavailable. Verification
/// therefore accepts both mathematical S signs. This is not compact r || s.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InverseEncodedSignature {
    r: Scalar,
    w: Scalar,
}

impl InverseEncodedSignature {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        let bytes: &[u8; 64] = bytes.try_into().map_err(|_| Error::Signature)?;
        Ok(Self {
            r: nonzero_scalar(&bytes[..32], Error::Signature)?,
            w: nonzero_scalar(&bytes[32..], Error::Signature)?,
        })
    }
    pub fn from_standard(bytes: &[u8]) -> Result<Self, Error> {
        let signature = Signature::from_bytes(bytes)?;
        let (r, s) = signature.scalars();
        Ok(Self {
            r,
            w: inverse(&s, Inversion::VariableTime),
        })
    }
    pub fn to_bytes(&self) -> [u8; 64] {
        let mut bytes = [0; 64];
        bytes[..32].copy_from_slice(&self.r.to_bytes());
        bytes[32..].copy_from_slice(&self.w.to_bytes());
        bytes
    }
    /// Conversion costs a public scalar inversion; normal low-S policy can then
    /// be applied to the returned standard signature.
    pub fn to_standard(&self) -> [u8; 64] {
        let mut bytes = [0; 64];
        bytes[..32].copy_from_slice(&self.r.to_bytes());
        bytes[32..].copy_from_slice(&inverse(&self.w, Inversion::VariableTime).to_bytes());
        bytes
    }
    pub fn verify_prehash(&self, key: &[u8], digest: &[u8]) -> Result<bool, Error> {
        let key = EcdsaPublicKey::from_sec1(key)?;
        let z = digest_scalar(digest)?;
        Ok(ProjectivePoint::lincomb_generator_vartime(
            &(z * self.w),
            &key.0.to_projective(),
            &(self.r * self.w),
        )
        .x_matches_scalar_vartime(&self.r))
    }
}

/// Experimental compressed R33 || s32. R is fully validated, r=x(R) mod n is
/// nonzero, and verification checks s*R = z*G + r*Q. No inverse of S is needed.
/// This 65-byte format is distinct from both compact and recoverable ECDSA.
#[derive(Clone, Copy, Debug)]
pub struct ExplicitRSignature {
    point: PublicKey,
    r: Scalar,
    s: Scalar,
}

impl ExplicitRSignature {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        let bytes: &[u8; 65] = bytes.try_into().map_err(|_| Error::Signature)?;
        let point = parse_public(&bytes[..33]).map_err(|_| Error::Signature)?;
        let r = digest_scalar(&bytes[1..33])?;
        if bool::from(r.is_zero()) {
            return Err(Error::Signature);
        }
        let s = nonzero_scalar(&bytes[33..], Error::Signature)?;
        Ok(Self { point, r, s })
    }
    pub fn sign_prehash(secret: &[u8], digest: &[u8]) -> Result<Self, Error> {
        let (signature, recovery) =
            EcdsaSigningKey::from_bytes(secret)?.sign_recoverable(digest)?;
        let (r, s) = signature.scalars();
        let mut x = U256::from_be_slice(&r.to_bytes());
        if recovery.is_x_reduced() {
            const ORDER: U256 = U256::from_be_hex(
                "fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141",
            );
            x = x.wrapping_add(&ORDER);
        }
        let mut bytes = [0; 65];
        bytes[0] = if recovery.is_y_odd() { 3 } else { 2 };
        bytes[1..33].copy_from_slice(&x.to_be_bytes());
        bytes[33..].copy_from_slice(&s.to_bytes());
        Self::from_bytes(&bytes)
    }
    /// Recover the exact verification R for an already valid ordinary signature.
    pub fn from_standard(
        key: &[u8],
        digest: &[u8],
        signature: &[u8],
        policy: LowSPolicy,
    ) -> Result<Self, Error> {
        let key = EcdsaPublicKey::from_sec1(key)?;
        let z = digest_scalar(digest)?;
        let signature = Signature::from_bytes(signature)?;
        if !signature.allowed(policy) {
            return Err(Error::Signature);
        }
        let (r, s) = signature.scalars();
        let w = inverse(&s, Inversion::VariableTime);
        let point =
            ProjectivePoint::lincomb_generator_vartime(&(z * w), &key.0.to_projective(), &(r * w));
        if !point.x_matches_scalar_vartime(&r) {
            return Err(Error::Signature);
        }
        Ok(Self {
            point: PublicKey::from_affine(point.to_affine()).map_err(|_| Error::Signature)?,
            r,
            s,
        })
    }
    pub fn to_bytes(&self) -> [u8; 65] {
        let mut bytes = [0; 65];
        bytes[..33].copy_from_slice(self.point.to_encoded_point(true).as_bytes());
        bytes[33..].copy_from_slice(&self.s.to_bytes());
        bytes
    }
    pub fn to_standard(&self) -> [u8; 64] {
        let mut bytes = [0; 64];
        bytes[..32].copy_from_slice(&self.r.to_bytes());
        bytes[32..].copy_from_slice(&self.s.to_bytes());
        bytes
    }
    pub fn verify_prehash(
        &self,
        key: &[u8],
        digest: &[u8],
        policy: LowSPolicy,
    ) -> Result<bool, Error> {
        let key = EcdsaPublicKey::from_sec1(key)?;
        let z = digest_scalar(digest)?;
        let signature = Signature::from_bytes(&self.to_standard())?;
        if !signature.allowed(policy) {
            return Ok(false);
        }
        let lhs = self.point.to_projective() * self.s;
        let rhs = ProjectivePoint::lincomb_generator_vartime(&z, &key.0.to_projective(), &self.r);
        Ok(lhs == rhs)
    }
}
