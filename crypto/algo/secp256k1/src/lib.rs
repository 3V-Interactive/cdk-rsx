//! Strict secp256k1 primitives with separate public-input verification paths.
//!
//! Signing and key derivation use constant-time RustCrypto arithmetic. Methods
//! named `verify`, inversion diagnostics and the `experimental` module process
//! public values only and use variable-time arithmetic. Callers supply entropy;
//! this crate performs no IC calls and has no mutable global cache.
#![no_std]
#![forbid(unsafe_code)]

mod ecdsa;
pub mod experimental;
mod schnorr;

pub use ecdsa::{
    BatchError, BatchItem, BatchWorkspace, EcdsaPublicKey, EcdsaSigningKey, FreshEcdsaArithmetic,
    FreshEcdsaGeneratorWindow, FreshEcdsaItem, FreshEcdsaWorkspace,
    GeneratorWideFreshEcdsaWorkspace, InverseHint, Inversion, LowSPolicy,
    NativeEcdsaVerificationConstants, NativePreparedEcdsaPublicKey, PackedFreshEcdsaWorkspace,
    PreparedEcdsaPublicKey, Signature, invert_public_scalar, public_key, sign_prehash,
    verify_batch_prehash, verify_fresh_batch_prehash_with_hints,
    verify_fresh_packed_batch_prehash_with_hints,
    verify_fresh_packed_batch_prehash_with_hints_gwindow, verify_prehash, verify_prehash_reference,
    verify_prehash_with_hint, verify_prehash_with_hint_fresh_decode_once,
    verify_prehash_with_hint_fresh_jacobian_pipeline,
    verify_prehash_with_hint_fresh_jacobian_window8_pipeline,
    verify_prehash_with_hint_fresh_native_pipeline, verify_prehash_with_inversion,
};
pub use ecdsa::{
    FreshEcdsaQ3Workspace, FreshEcdsaQ4Workspace, FreshEcdsaQ5Workspace, FreshEcdsaQ6Workspace,
    FreshEcdsaQWindowWorkspace, verify_fresh_qwindow_batch_prehash_with_hints,
};
pub use schnorr::{
    NativePreparedSchnorrPublicKey, PreparedSchnorrChallenge, PreparedSchnorrPublicKey,
    SchnorrPublicKey, SchnorrSigningKey, schnorr_public_key, schnorr_sign, schnorr_verify,
    schnorr_verify_with_challenge,
};

use k256::elliptic_curve::{PrimeField, bigint::U256, ops::Reduce};
use k256::{PublicKey, Scalar};

/// Malformed encodings are errors; a well-formed incorrect signature is false.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    SecretKey,
    PublicKey,
    Digest,
    Signature,
    Scalar,
    InverseHint,
    BatchCapacity,
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::SecretKey => "invalid secret key",
            Self::PublicKey => "invalid public key",
            Self::Digest => "digest must contain 32 bytes",
            Self::Signature => "invalid signature encoding",
            Self::Scalar => "invalid nonzero scalar",
            Self::InverseHint => "invalid inverse hint",
            Self::BatchCapacity => "batch exceeds workspace or output capacity",
        })
    }
}

impl core::error::Error for Error {}

pub(crate) fn parse_public(bytes: &[u8]) -> Result<PublicKey, Error> {
    if !matches!(
        (bytes.len(), bytes.first()),
        (33, Some(2 | 3)) | (65, Some(4))
    ) {
        return Err(Error::PublicKey);
    }
    PublicKey::from_sec1_bytes(bytes).map_err(|_| Error::PublicKey)
}

pub(crate) fn parse_scalar(bytes: &[u8], error: Error) -> Result<Scalar, Error> {
    let bytes: &[u8; 32] = bytes.try_into().map_err(|_| error)?;
    Option::<Scalar>::from(Scalar::from_repr((*bytes).into())).ok_or(error)
}

pub(crate) fn nonzero_scalar(bytes: &[u8], error: Error) -> Result<Scalar, Error> {
    let scalar = parse_scalar(bytes, error)?;
    if bool::from(scalar.is_zero()) {
        return Err(error);
    }
    Ok(scalar)
}

pub(crate) fn digest_scalar(digest: &[u8]) -> Result<Scalar, Error> {
    let digest: &[u8; 32] = digest.try_into().map_err(|_| Error::Digest)?;
    Ok(<Scalar as Reduce<U256>>::reduce_bytes(digest.into()))
}

/// SHA-256 for callers that want message hashing in addition to prehash APIs.
pub fn sha256(message: &[u8]) -> [u8; 32] {
    use k256::sha2::{Digest, Sha256};
    Sha256::digest(message).into()
}

#[cfg(test)]
extern crate std;

#[cfg(test)]
mod tests;

pub use ecdsa::{
    FreshEcdsaSimdSchedule, Simd4FreshEcdsaWorkspace, verify_fresh_simd4_batch_prehash_with_hints,
};
