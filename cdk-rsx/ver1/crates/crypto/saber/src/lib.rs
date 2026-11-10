//! Round-3 LightSABER/SABER CCA KEM candidates, not FIPS ML-KEM.
//! Caller supplies randomness; the exact SHA3/SHAKE protocol and byte formats
//! follow the pinned official public-domain reference. No IC imports or caches.
#![no_std]
#![cfg_attr(target_arch = "wasm64", feature(simd_wasm64))]
pub mod polynomial;
mod protocol;
pub use polynomial::Backend;
pub use rand_core::{CryptoRng, RngCore};
use zeroize::Zeroizing;

pub const SHARED_SECRET_BYTES: usize = 32;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Length,
    Randomness,
}
pub struct SharedSecret(Zeroizing<[u8; 32]>);
impl SharedSecret {
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

macro_rules! parameter_set {
    ($name:ident,$params:ident,$pk:literal,$sk:literal,$ct:literal) => {
        pub mod $name {
            use super::*;
            pub const PUBLIC_KEY_BYTES: usize = $pk;
            pub const SECRET_KEY_BYTES: usize = $sk;
            pub const CIPHERTEXT_BYTES: usize = $ct;
            pub type SecretKeyBytes = Zeroizing<[u8; SECRET_KEY_BYTES]>;
            pub struct EncapsulationKey([u8; PUBLIC_KEY_BYTES]);
            pub struct DecapsulationKey(SecretKeyBytes);
            #[derive(Clone)]
            pub struct Ciphertext([u8; CIPHERTEXT_BYTES]);
            pub struct KeyPair {
                pub public: EncapsulationKey,
                pub secret: DecapsulationKey,
            }
            /// Three independent uniform 32-byte seeds; not a production RNG.
            /// The matrix seed is SHAKE128-expanded exactly as in the reference.
            pub fn keygen_from_seeds(
                matrix: &[u8; 32],
                noise: &[u8; 32],
                z: &[u8; 32],
                backend: Backend,
            ) -> KeyPair {
                let mut pk = [0; PUBLIC_KEY_BYTES];
                let mut sk = Zeroizing::new([0; SECRET_KEY_BYTES]);
                protocol::keygen(
                    protocol::$params,
                    backend,
                    matrix,
                    noise,
                    z,
                    &mut pk,
                    &mut sk[..],
                );
                KeyPair {
                    public: EncapsulationKey(pk),
                    secret: DecapsulationKey(sk),
                }
            }
            pub fn keygen<R: CryptoRng + RngCore>(
                rng: &mut R,
                backend: Backend,
            ) -> Result<KeyPair, Error> {
                let mut entropy = Zeroizing::new([0; 96]);
                // Preserve official RNG request boundaries, including DRBG updates.
                for chunk in entropy.chunks_exact_mut(32) {
                    rng.try_fill_bytes(chunk).map_err(|_| Error::Randomness)?;
                }
                Ok(keygen_from_seeds(
                    entropy[..32].try_into().expect("seed"),
                    entropy[32..64].try_into().expect("seed"),
                    entropy[64..].try_into().expect("seed"),
                    backend,
                ))
            }
            impl EncapsulationKey {
                pub fn as_bytes(&self) -> &[u8; PUBLIC_KEY_BYTES] {
                    &self.0
                }
                /// Every fixed-width public encoding is accepted, as upstream.
                pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
                    Ok(Self(bytes.try_into().map_err(|_| Error::Length)?))
                }
                /// Fresh uniform 32-byte RNG output, hashed before message use.
                pub fn encapsulate_from_seed(
                    &self,
                    entropy: &[u8; 32],
                    backend: Backend,
                ) -> (Ciphertext, SharedSecret) {
                    let mut ct = [0; CIPHERTEXT_BYTES];
                    let mut ss = Zeroizing::new([0; 32]);
                    protocol::encapsulate(
                        protocol::$params,
                        backend,
                        &self.0,
                        entropy,
                        &mut ct,
                        &mut ss,
                    );
                    (Ciphertext(ct), SharedSecret(ss))
                }
                pub fn encapsulate<R: CryptoRng + RngCore>(
                    &self,
                    rng: &mut R,
                    backend: Backend,
                ) -> Result<(Ciphertext, SharedSecret), Error> {
                    let mut entropy = Zeroizing::new([0; 32]);
                    rng.try_fill_bytes(&mut entropy[..])
                        .map_err(|_| Error::Randomness)?;
                    Ok(self.encapsulate_from_seed(&entropy, backend))
                }
            }
            impl DecapsulationKey {
                /// Length checked import of the exact official secret encoding.
                /// This does not certify that an arbitrary imported key was generated.
                pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
                    Ok(Self(Zeroizing::new(
                        bytes.try_into().map_err(|_| Error::Length)?,
                    )))
                }
                pub fn as_bytes(&self) -> &[u8; SECRET_KEY_BYTES] {
                    &self.0
                }
                pub fn to_bytes(&self) -> SecretKeyBytes {
                    Zeroizing::new(*self.0)
                }
                /// Correct-length malformed ciphertexts implicitly reject: a
                /// pseudorandom key is returned without a validity indication.
                pub fn decapsulate(
                    &self,
                    ciphertext: &Ciphertext,
                    backend: Backend,
                ) -> SharedSecret {
                    let mut ss = Zeroizing::new([0; 32]);
                    protocol::decapsulate(
                        protocol::$params,
                        backend,
                        &self.0[..],
                        &ciphertext.0,
                        &mut ss,
                    );
                    SharedSecret(ss)
                }
            }
            impl Ciphertext {
                pub fn as_bytes(&self) -> &[u8; CIPHERTEXT_BYTES] {
                    &self.0
                }
                pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
                    Ok(Self(bytes.try_into().map_err(|_| Error::Length)?))
                }
            }
        }
    };
}
parameter_set!(lightsaber, LIGHT, 672, 1568, 736);
parameter_set!(saber, SABER, 992, 2304, 1088);
#[cfg(test)]
extern crate std;
#[cfg(test)]
mod tests;
