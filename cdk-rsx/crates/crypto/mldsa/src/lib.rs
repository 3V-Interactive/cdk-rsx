//! Pure ML-DSA-44 (FIPS 204). All entropy comes from the caller.
//! No HashML-DSA, precomputed message representatives or ambient randomness.
#![no_std]
#![deny(unsafe_code)]
#![cfg_attr(
    all(
        feature = "simd128-ntt",
        target_arch = "wasm64",
        target_feature = "simd128"
    ),
    feature(simd_wasm64)
)]

use fips204::{
    ml_dsa_44 as backend,
    traits::{KeyGen, SerDes, Signer, Verifier},
};
use zeroize::Zeroizing;

mod verify;
pub use verify::workspace::{WORKSPACE_ALIGN, WORKSPACE_BYTES, Workspace, with_workspace};
pub use verify::{PreparedPublicKey, VerificationScratch};

pub const SEED_BYTES: usize = 32;
pub const RANDOMNESS_BYTES: usize = 32;
pub const PUBLIC_KEY_BYTES: usize = backend::PK_LEN;
pub const EXPANDED_SECRET_KEY_BYTES: usize = backend::SK_LEN;
pub const SIGNATURE_BYTES: usize = backend::SIG_LEN;
pub const MAX_CONTEXT_BYTES: usize = 255;

pub type Signature = [u8; SIGNATURE_BYTES];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidLength,
    KeyMismatch,
    ContextTooLong,
    SigningFailed,
}

/// Canonical pkEncode bytes. Every 10-bit t1 coefficient is representable.
#[derive(Clone, PartialEq, Eq)]
pub struct PublicKey([u8; PUBLIC_KEY_BYTES]);

/// The backend wipes its expanded secret polynomials and signing seed on drop.
pub struct SigningKey(backend::PrivateKey);

pub struct KeyPair {
    pub public: PublicKey,
    pub secret: SigningKey,
}

/// Generate a key from a uniformly random, secret ξ. Wipe the caller's seed
/// after use or keep it in protected storage for later checked import.
#[must_use]
pub fn keygen_from_seed(seed: &[u8; SEED_BYTES]) -> KeyPair {
    let (public, secret) = backend::KG::keygen_from_seed(seed);
    KeyPair {
        public: PublicKey(public.into_bytes()),
        secret: SigningKey(secret),
    }
}

impl SigningKey {
    /// Import the compact secret key. Regenerate all derived values and check
    /// the expected public key instead of trusting an expanded secret encoding.
    pub fn from_seed(seed: &[u8], expected: &PublicKey) -> Result<Self, Error> {
        let pair = keygen_from_seed(seed.try_into().map_err(|_| Error::InvalidLength)?);
        if &pair.public != expected {
            return Err(Error::KeyMismatch);
        }
        Ok(pair.secret)
    }

    /// Export skEncode for interoperability. Treat the entire buffer as secret.
    pub fn to_expanded_bytes(&self) -> Zeroizing<[u8; EXPANDED_SECRET_KEY_BYTES]> {
        Zeroizing::new(self.0.clone().into_bytes())
    }

    /// Pure ML-DSA.Sign. Supply fresh, independent uniform bytes for hedged
    /// signing. FIPS 204 defines an all-zero rnd as the deterministic variant.
    pub fn sign(
        &self,
        message: &[u8],
        context: &[u8],
        rnd: &[u8; RANDOMNESS_BYTES],
    ) -> Result<Signature, Error> {
        if context.len() > MAX_CONTEXT_BYTES {
            return Err(Error::ContextTooLong);
        }
        self.0
            .try_sign_with_seed(rnd, message, context)
            .map_err(|_| Error::SigningFailed)
    }

    /// Optional deterministic variant of pure ML-DSA.Sign.
    pub fn sign_deterministic(&self, message: &[u8], context: &[u8]) -> Result<Signature, Error> {
        self.sign(message, context, &[0; RANDOMNESS_BYTES])
    }
}

impl PublicKey {
    /// FIPS 204 pkDecode accepts all bit strings of exactly this length.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(bytes.try_into().map_err(|_| Error::InvalidLength)?))
    }

    pub fn as_bytes(&self) -> &[u8; PUBLIC_KEY_BYTES] {
        &self.0
    }

    /// Full upstream ML-DSA.Verify, including signature decoding on every call.
    #[must_use]
    pub fn verify(&self, message: &[u8], context: &[u8], signature: &[u8]) -> bool {
        let Ok(signature) = signature.try_into() else {
            return false;
        };
        context.len() <= MAX_CONTEXT_BYTES
            && backend::PublicKey::try_from_bytes(self.0)
                .is_ok_and(|key| key.verify(message, signature, context))
    }
}

#[cfg(test)]
mod tests;
