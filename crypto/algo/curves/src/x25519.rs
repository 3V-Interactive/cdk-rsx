//! RFC 7748 X25519. Public bytes retain their original encoding.

use rand_core::{CryptoRng, RngCore};
use subtle::ConstantTimeEq;
use zeroize::{Zeroize, Zeroizing};

/// Opt-in constant-time four-ladder SIMD128 with caller-owned buffers.
#[cfg(feature = "x25519-simd128")]
pub mod simd128;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    NonContributory,
    Bounds,
}

/// An exact 32-byte input coordinate. Every encoding is accepted by RFC 7748;
/// agreement, rather than parsing, rejects non-contributory inputs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PublicKey([u8; 32]);

impl PublicKey {
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

/// Caller-provisioned secret bytes. The scalar is clamped during multiplication.
/// Secret state is neither Copy, Clone, Debug nor implicitly serializable.
pub struct SecretKey(x25519_dalek::StaticSecret);

impl SecretKey {
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes.into())
    }

    pub fn generate(rng: &mut (impl RngCore + CryptoRng)) -> Self {
        let mut seed = Zeroizing::new([0u8; 32]);
        rng.fill_bytes(seed.as_mut());
        Self::from_bytes(*seed)
    }

    pub fn public_key(&self) -> PublicKey {
        PublicKey(x25519_dalek::PublicKey::from(&self.0).to_bytes())
    }

    /// Rejects all-zero DH output without rejecting RFC-permitted encodings.
    pub fn agree(&self, public: &PublicKey) -> Result<SharedSecret, Error> {
        let shared = self
            .0
            .diffie_hellman(&x25519_dalek::PublicKey::from(public.0));
        if bool::from(shared.as_bytes().ct_eq(&[0u8; 32])) {
            return Err(Error::NonContributory);
        }
        Ok(SharedSecret(shared.to_bytes()))
    }

    /// Experimental constant-time ladders with one final field inversion for
    /// the batch. Outputs remain independent; false validity means zero DH.
    /// All slice lengths must match. Scratch is cleared before returning.
    #[cfg(feature = "experimental-batch-inversion")]
    pub fn agree_batch_experimental(
        &self,
        public: &[[u8; 32]],
        output: &mut [[u8; 32]],
        valid: &mut [bool],
        scratch: &mut [BatchScratch],
    ) -> Result<(), Error> {
        if public.len() != output.len()
            || public.len() != valid.len()
            || public.len() != scratch.len()
        {
            return Err(Error::Bounds);
        }
        let secret = Zeroizing::new(self.0.to_bytes());
        curve25519_dalek::montgomery::MontgomeryPoint::mul_clamped_batch(
            *secret, public, output, scratch,
        );
        for (bytes, valid) in output.iter().zip(valid.iter_mut()) {
            *valid = !bool::from(bytes.ct_eq(&[0u8; 32]));
        }
        Ok(())
    }
}

/// Opaque, fully initialized caller-owned workspace. Contains secret-derived
/// intermediate coordinates during the call; never persist or share it live.
#[cfg(feature = "experimental-batch-inversion")]
pub use curve25519_dalek::montgomery::MontgomeryBatchScratch as BatchScratch;

/// Experimental independent public derivations sharing their final map
/// inversion. The existing constant-time fixed-base multiplication is retained.
/// Length failures leave outputs and scratch untouched; successful calls clear
/// secret-derived scratch before returning.
#[cfg(feature = "experimental-batch-inversion")]
pub fn public_keys_batch_experimental<'a>(
    secrets: impl ExactSizeIterator<Item = &'a SecretKey>,
    output: &mut [[u8; 32]],
    scratch: &mut [BatchScratch],
) -> Result<(), Error> {
    if secrets.len() != output.len() || output.len() != scratch.len() {
        return Err(Error::Bounds);
    }
    curve25519_dalek::montgomery::MontgomeryPoint::mul_base_clamped_batch(
        secrets.map(|secret| secret.0.to_bytes()),
        scratch,
        |i, bytes| output[i] = bytes,
    );
    Ok(())
}

/// Independent public derivations directly from borrowed raw private bytes.
/// Uses the same constant-time fixed-base multiplication and shared final map
/// inversion as `public_keys_batch_experimental`, without constructing an
/// intermediate array of owned secret-key objects. Each scalar is clamped by
/// the fixed-base backend. Bounds failures leave caller buffers untouched;
/// successful calls clear secret-derived scratch. Callers erase raw inputs.
#[cfg(feature = "experimental-batch-inversion")]
pub fn public_keys_from_bytes_batch_experimental(
    private: &[[u8; 32]],
    output: &mut [[u8; 32]],
    scratch: &mut [BatchScratch],
) -> Result<(), Error> {
    if private.len() != output.len() || output.len() != scratch.len() {
        return Err(Error::Bounds);
    }
    curve25519_dalek::montgomery::MontgomeryPoint::mul_base_clamped_batch(
        private.iter().copied(),
        scratch,
        |i, bytes| output[i] = bytes,
    );
    Ok(())
}

/// Experimental independent local-secret/peer pairs with caller-owned scratch.
/// Every all-zero result is checked separately. The synchronous consumer runs
/// once per record, in reverse index order, and owns its checked shared secret.
/// A length failure leaves scratch untouched and does not invoke the consumer.
#[cfg(feature = "experimental-batch-inversion")]
pub fn agree_batch_independent_experimental<'a>(
    inputs: impl ExactSizeIterator<Item = (&'a SecretKey, PublicKey)>,
    scratch: &mut [BatchScratch],
    mut consume: impl FnMut(usize, Result<SharedSecret, Error>),
) -> Result<(), Error> {
    if inputs.len() != scratch.len() {
        return Err(Error::Bounds);
    }
    curve25519_dalek::montgomery::MontgomeryPoint::mul_clamped_batch_independent(
        inputs.map(|(secret, public)| (secret.0.to_bytes(), public.0)),
        scratch,
        |i, mut bytes| {
            let shared = if bool::from(bytes.ct_eq(&[0u8; 32])) {
                Err(Error::NonContributory)
            } else {
                Ok(SharedSecret(bytes))
            };
            bytes.zeroize();
            consume(i, shared);
        },
    );
    Ok(())
}

pub struct SharedSecret([u8; 32]);

impl SharedSecret {
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

impl Drop for SharedSecret {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex_literal::hex;

    #[test]
    fn rfc7748_agreement_and_noncontributory_inputs() {
        let alice = SecretKey::from_bytes(hex!(
            "77076d0a7318a57d3c16c17251b26645df4c2f87ebc0992ab177fba51db92c2a"
        ));
        let bob = SecretKey::from_bytes(hex!(
            "5dab087e624a8a4b79e17f8b83800ee66f3bb1292618b6fd1c2f8b27ff88e0eb"
        ));
        assert_eq!(
            alice.public_key().0,
            hex!("8520f0098930a754748b7ddcb43ef75a0dbf3a0d26381af4eba4a98eaa9b4e6a")
        );
        assert_eq!(
            bob.public_key().0,
            hex!("de9edb7d7b7dc1b4d35b61c2ece435373f8343c85b78674dadfc7e146f882b4f")
        );
        let shared = hex!("4a5d9d5ba4ce2de1728e3bf480350f25e07e21c947d19e3376f09b3c1e161742");
        assert_eq!(alice.agree(&bob.public_key()).unwrap().as_bytes(), &shared);
        assert_eq!(bob.agree(&alice.public_key()).unwrap().as_bytes(), &shared);
        for coordinate in [0, 1] {
            let mut bytes = [0; 32];
            bytes[0] = coordinate;
            assert!(matches!(
                alice.agree(&PublicKey(bytes)),
                Err(Error::NonContributory)
            ));
        }
        let mut alias = bob.public_key().0;
        alias[31] ^= 0x80;
        assert_eq!(alice.agree(&PublicKey(alias)).unwrap().as_bytes(), &shared);
    }

    #[test]
    fn rfc7748_iteration_vectors() {
        let mut k = [0; 32];
        k[0] = 9;
        let mut u = k;
        for round in 0..1000 {
            let old = k;
            k = *SecretKey::from_bytes(k)
                .agree(&PublicKey(u))
                .unwrap()
                .as_bytes();
            u = old;
            if round == 0 {
                assert_eq!(
                    k,
                    hex!("422c8e7a6227d7bca1350b3e2bb7279f7897b87bb6854b783c60e80311ae3079")
                );
            }
        }
        assert_eq!(
            k,
            hex!("684cf59ba83309552800ef566f2f4d3c1c3887c49360e3875f2eb94d99532c51")
        );
    }

    #[cfg(feature = "experimental-batch-inversion")]
    #[test]
    fn experimental_batch_preserves_each_result_including_zero_denominators() {
        let secret = SecretKey::from_bytes([17; 32]);
        let mut peers = [[0; 32]; 19];
        for (i, peer) in peers.iter_mut().enumerate() {
            *peer = SecretKey::from_bytes([i as u8; 32]).public_key().0;
        }
        peers[0] = [0; 32];
        peers[7] = [0; 32];
        peers[7][0] = 1;
        peers[9][31] ^= 0x80;
        let mut out = [[0xa5; 32]; 19];
        let mut valid = [false; 19];
        let mut scratch: [BatchScratch; 19] = core::array::from_fn(|_| BatchScratch::default());
        secret
            .agree_batch_experimental(&peers, &mut out, &mut valid, &mut scratch)
            .unwrap();
        for i in 0..peers.len() {
            match secret.agree(&PublicKey(peers[i])) {
                Ok(s) => {
                    assert!(valid[i]);
                    assert_eq!(&out[i], s.as_bytes());
                }
                Err(Error::NonContributory) => {
                    assert!(!valid[i]);
                    assert_eq!(out[i], [0; 32]);
                }
                Err(e) => panic!("unexpected {e:?}"),
            }
        }
        secret
            .agree_batch_experimental(&[], &mut [], &mut [], &mut [])
            .unwrap();
    }

    #[cfg(feature = "experimental-batch-inversion")]
    #[test]
    fn independent_batches_match_hundred_fresh_scalar_operations() {
        const N: usize = 100;
        let secrets: [SecretKey; N] =
            core::array::from_fn(|i| SecretKey::from_bytes([i as u8; 32]));
        let mut public = [[0xa5; 32]; N];
        let mut scratch: [BatchScratch; N] = core::array::from_fn(|_| BatchScratch::default());
        public_keys_batch_experimental(secrets.iter(), &mut public, &mut scratch).unwrap();
        for i in 0..N {
            assert_eq!(&public[i], secrets[i].public_key().as_bytes());
        }
        let raw: [[u8; 32]; N] = core::array::from_fn(|i| [i as u8; 32]);
        let mut direct = [[0xa5; 32]; N];
        public_keys_from_bytes_batch_experimental(&raw, &mut direct, &mut scratch).unwrap();
        assert_eq!(direct, public);
        assert_eq!(
            public_keys_from_bytes_batch_experimental(&raw[..N - 1], &mut direct, &mut scratch),
            Err(Error::Bounds)
        );
        assert_eq!(direct, public);
        public_keys_from_bytes_batch_experimental(&[], &mut [], &mut []).unwrap();
        // Include low-order, noncanonical, high-bit and twist encodings. RFC
        // 7748 permits their bytes; each individual zero result must reject.
        public[0] = [0; 32];
        public[1] = [0; 32];
        public[1][0] = 1;
        public[2] = [0xff; 32];
        public[2][0] = 0xed; // p, equivalent to zero.
        public[2][31] = 0x7f;
        public[3] = public[4];
        public[3][31] ^= 0x80;
        public[7] = [2; 32];
        let mut calls = [false; N];
        agree_batch_independent_experimental(
            secrets
                .iter()
                .zip(public)
                .map(|(secret, peer)| (secret, PublicKey::from_bytes(peer))),
            &mut scratch,
            |i, result| {
                assert!(!calls[i]);
                calls[i] = true;
                match (result, secrets[i].agree(&PublicKey::from_bytes(public[i]))) {
                    (Ok(batch), Ok(single)) => assert_eq!(batch.as_bytes(), single.as_bytes()),
                    (Err(batch), Err(single)) => assert_eq!(batch, single),
                    _ => panic!("different result at {i}"),
                }
            },
        )
        .unwrap();
        assert!(calls.into_iter().all(|called| called));
        let saved = public;
        assert_eq!(
            public_keys_batch_experimental(secrets[..N - 1].iter(), &mut public, &mut scratch),
            Err(Error::Bounds)
        );
        assert_eq!(public, saved);
        assert_eq!(
            agree_batch_independent_experimental(
                secrets[..N - 1]
                    .iter()
                    .map(|secret| (secret, PublicKey::from_bytes([0; 32]))),
                &mut scratch,
                |_, _| panic!("bounds consumer")
            ),
            Err(Error::Bounds)
        );
        public_keys_batch_experimental(core::iter::empty(), &mut [], &mut []).unwrap();
        agree_batch_independent_experimental(core::iter::empty(), &mut [], |_, _| {
            panic!("empty consumer")
        })
        .unwrap();
    }
}
