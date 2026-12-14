//! FIPS 205, Algorithms 21 and 22. No OS RNG or internal signing interface.
use super::{MAX_CONTEXT_BYTES, N, PUBLIC_KEY_BYTES, PublicKey, SIGNATURE_BYTES, Signature};
use core::num::NonZeroU32;
use fips205::{
    CryptoRng, RngCore, RngError, slh_dsa_shake_128s as backend,
    traits::{KeyGen, SerDes, Signer},
};
use zeroize::Zeroizing;

pub const SEED_BYTES: usize = 3 * N;
pub const RANDOMNESS_BYTES: usize = N;
pub const EXPANDED_SECRET_KEY_BYTES: usize = backend::SK_LEN;
const _: () = {
    assert!(backend::PK_LEN == PUBLIC_KEY_BYTES);
    assert!(backend::SIG_LEN == SIGNATURE_BYTES);
    assert!(EXPANDED_SECRET_KEY_BYTES == SEED_BYTES + N);
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidLength,
    KeyMismatch,
    ContextTooLong,
    SigningFailed,
}

/// The backend zeroizes the signing key on drop.
pub struct SigningKey(backend::PrivateKey);

pub struct KeyPair {
    pub public: PublicKey,
    pub secret: SigningKey,
}

/// Generate a key from independent uniform SK.seed || SK.prf || PK.seed.
/// Protect the 48-byte input as a signing key. The caller owns its erasure.
#[must_use]
pub fn keygen_from_seed(seed: &[u8; SEED_BYTES]) -> KeyPair {
    let chunks = seed.as_chunks::<N>().0;
    let (public, secret) = backend::KG::keygen_from_seed(&chunks[0], &chunks[1], &chunks[2]);
    KeyPair {
        public: PublicKey(public.into_bytes()),
        secret: SigningKey(secret),
    }
}

impl SigningKey {
    /// Regenerate the root and compare the entire public key. Authenticate
    /// the secret separately. SK.prf cannot be checked against the public key.
    pub fn from_seed(seed: &[u8], expected: &PublicKey) -> Result<Self, Error> {
        let pair = keygen_from_seed(seed.try_into().map_err(|_| Error::InvalidLength)?);
        if &pair.public != expected {
            return Err(Error::KeyMismatch);
        }
        Ok(pair.secret)
    }

    /// Check SK.seed || SK.prf || PK.seed || PK.root against the expected
    /// public key and recompute the root from the supplied seed material.
    pub fn from_expanded_bytes(bytes: &[u8], expected: &PublicKey) -> Result<Self, Error> {
        if bytes.len() != EXPANDED_SECRET_KEY_BYTES {
            return Err(Error::InvalidLength);
        }
        if &bytes[2 * N..] != expected.as_bytes() {
            return Err(Error::KeyMismatch);
        }
        Self::from_seed(&bytes[..SEED_BYTES], expected)
    }

    /// Export the complete secret key in FIPS 205 order. Protect all copies.
    pub fn to_expanded_bytes(&self) -> Zeroizing<[u8; EXPANDED_SECRET_KEY_BYTES]> {
        Zeroizing::new(self.0.clone().into_bytes())
    }

    /// Pure hedged signing. Provide fresh, independent uniform randomness
    /// for each call and wipe the caller's copy after use.
    pub fn sign(
        &self,
        message: &[u8],
        context: &[u8],
        rnd: &[u8; RANDOMNESS_BYTES],
    ) -> Result<Signature, Error> {
        self.sign_inner(message, context, Some(rnd))
    }

    /// Deterministic signing uses PK.seed as opt_rand, even for an empty message.
    pub fn sign_deterministic(&self, message: &[u8], context: &[u8]) -> Result<Signature, Error> {
        self.sign_inner(message, context, None)
    }

    fn sign_inner(
        &self,
        message: &[u8],
        context: &[u8],
        rnd: Option<&[u8; RANDOMNESS_BYTES]>,
    ) -> Result<Signature, Error> {
        if context.len() > MAX_CONTEXT_BYTES {
            return Err(Error::ContextTooLong);
        }
        let mut entropy = SigningEntropy(rnd);
        let sig = self
            .0
            .try_sign_with_rng(&mut entropy, message, context, rnd.is_some())
            .map_err(|_| Error::SigningFailed)?;
        if entropy.0.is_some() {
            return Err(Error::SigningFailed);
        }
        Ok(sig)
    }
}

// fips205 0.5.0 makes exactly one fallible 16-byte request for hedged signing
// and none for deterministic signing. Borrow the caller's bytes for that draw.
// This private adapter cannot generate more bytes or reuse a previous draw.
struct SigningEntropy<'a>(Option<&'a [u8; RANDOMNESS_BYTES]>);

impl CryptoRng for SigningEntropy<'_> {}

impl RngCore for SigningEntropy<'_> {
    fn try_fill_bytes(&mut self, out: &mut [u8]) -> Result<(), RngError> {
        let Some(bytes) = self.0.take().filter(|bytes| bytes.len() == out.len()) else {
            return Err(NonZeroU32::new(RngError::CUSTOM_START).unwrap().into());
        };
        out.copy_from_slice(bytes);
        Ok(())
    }

    fn fill_bytes(&mut self, out: &mut [u8]) {
        self.try_fill_bytes(out)
            .expect("unexpected fips205 entropy request");
    }

    fn next_u32(&mut self) -> u32 {
        unreachable!("fips205 uses try_fill_bytes")
    }

    fn next_u64(&mut self) -> u64 {
        unreachable!("fips205 uses try_fill_bytes")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entropy_is_exact_and_single_use() {
        let mut entropy = SigningEntropy(Some(&[0x5a; N]));
        let mut out = [0; N];
        entropy.try_fill_bytes(&mut out).unwrap();
        assert_eq!(out, [0x5a; N]);
        assert!(entropy.try_fill_bytes(&mut out).is_err());
        assert!(SigningEntropy(None).try_fill_bytes(&mut out).is_err());
        assert!(
            SigningEntropy(Some(&[0; N]))
                .try_fill_bytes(&mut out[1..])
                .is_err()
        );
    }
}
