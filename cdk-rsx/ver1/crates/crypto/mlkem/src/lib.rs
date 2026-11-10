//! Allocation-free final-standard ML-KEM-512/768 primitives.
//!
//! This is a KEM, not an authenticated encryption or sender-authentication
//! protocol. Correct-length corrupt ciphertexts use implicit rejection and
//! produce a secret; a higher-level authenticated protocol decides acceptance.
//! The pinned implementation has no compiled-Wasm constant-time qualification.
#![no_std]

use fips203::traits::{Decaps, Encaps, KeyGen, SerDes};
pub use fips203::{CryptoRng, RngCore, RngError};
use zeroize::Zeroizing;

pub const SHARED_SECRET_BYTES: usize = 32;

/// Compile-time selection of the optional SIMD128 arithmetic leaf. Native tests
/// use its exact lane model; actual Wasm SIMD execution requires Wasm qualification.
pub const SIMD128_FEATURE_ENABLED: bool = cfg!(feature = "simd128");

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Length,
    InvalidKey,
    Randomness,
    Decapsulation,
}

/// Secret output erased on drop, with explicit access and no Debug/Clone.
pub struct SharedSecret(Zeroizing<[u8; SHARED_SECRET_BYTES]>);
impl SharedSecret {
    pub fn as_bytes(&self) -> &[u8; SHARED_SECRET_BYTES] {
        &self.0
    }
}

macro_rules! parameter_set {
    ($name:ident, $upstream:ident) => {
        pub mod $name {
            use super::*;
            use fips203::$upstream as kem;

            pub const PUBLIC_KEY_BYTES: usize = kem::EK_LEN;
            pub const SECRET_KEY_BYTES: usize = kem::DK_LEN;
            pub const CIPHERTEXT_BYTES: usize = kem::CT_LEN;

            /// Explicit secret-key export carrier, erased when it is dropped.
            pub type SecretKeyBytes = Zeroizing<[u8; SECRET_KEY_BYTES]>;

            pub struct EncapsulationKey(kem::EncapsKey);
            pub struct DecapsulationKey(kem::DecapsKey);
            /// Expanded key for explicit reuse; includes the public matrix.
            pub struct PreparedEncapsulationKey(kem::PreparedEncapsKey);
            /// Expanded key for explicit reuse; secret fields erase on drop.
            pub struct PreparedDecapsulationKey(kem::PreparedDecapsKey);
            #[derive(Clone)]
            pub struct Ciphertext(kem::CipherText);
            pub struct KeyPair {
                pub public: EncapsulationKey,
                pub secret: DecapsulationKey,
            }

            /// The caller supplies a CSPRNG; there is no ambient entropy source.
            pub fn keygen<R: CryptoRng + RngCore>(rng: &mut R) -> Result<KeyPair, Error> {
                let (public, secret) =
                    kem::KG::try_keygen_with_rng(rng).map_err(|_| Error::Randomness)?;
                Ok(KeyPair {
                    public: EncapsulationKey(public),
                    secret: DecapsulationKey(secret),
                })
            }

            /// FIPS deterministic primitive. Both seeds must be independent,
            /// uniform fresh CSPRNG output in real use. Public fixtures are tests.
            pub fn keygen_from_seeds(d: &[u8; 32], z: &[u8; 32]) -> KeyPair {
                let (public, secret) = kem::KG::keygen_from_seed(*d, *z);
                KeyPair {
                    public: EncapsulationKey(public),
                    secret: DecapsulationKey(secret),
                }
            }

            impl EncapsulationKey {
                /// Expand an already validated key. Include this preparation in
                /// the cost of a complete operation or same-call cohort.
                pub fn prepare(&self) -> PreparedEncapsulationKey {
                    PreparedEncapsulationKey(self.0.prepare())
                }
                /// Borrow the canonical public encoding without a copy or wipe.
                pub fn as_bytes(&self) -> &[u8; PUBLIC_KEY_BYTES] {
                    self.0.as_ref()
                }
                pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
                    let bytes = bytes.try_into().map_err(|_| Error::Length)?;
                    kem::EncapsKey::try_from_bytes(bytes)
                        .map(Self)
                        .map_err(|_| Error::InvalidKey)
                }
                pub fn to_bytes(&self) -> [u8; PUBLIC_KEY_BYTES] {
                    *self.as_bytes()
                }
                pub fn encapsulate<R: CryptoRng + RngCore>(
                    &self,
                    rng: &mut R,
                ) -> Result<(Ciphertext, SharedSecret), Error> {
                    let (secret, ciphertext) = self
                        .0
                        .try_encaps_with_rng(rng)
                        .map_err(|_| Error::Randomness)?;
                    Ok((
                        Ciphertext(ciphertext),
                        SharedSecret(Zeroizing::new(secret.into_bytes())),
                    ))
                }
                /// Each real encapsulation requires a fresh uniform 32-byte
                /// seed. Reusing benchmark entropy is not safe message sealing.
                pub fn encapsulate_from_seed(&self, m: &[u8; 32]) -> (Ciphertext, SharedSecret) {
                    let (secret, ciphertext) = self.0.encaps_from_seed(m);
                    (
                        Ciphertext(ciphertext),
                        SharedSecret(Zeroizing::new(secret.into_bytes())),
                    )
                }
            }

            impl DecapsulationKey {
                /// Expand an already validated key into a context that wipes on drop.
                pub fn prepare(&self) -> PreparedDecapsulationKey {
                    PreparedDecapsulationKey(self.0.prepare())
                }
                pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
                    let bytes = bytes.try_into().map_err(|_| Error::Length)?;
                    kem::DecapsKey::try_from_bytes(bytes)
                        .map(Self)
                        .map_err(|_| Error::InvalidKey)
                }
                /// Explicit sensitive export. The returned copy erases on drop;
                /// this does not promise erasure of all compiler temporaries.
                pub fn to_bytes(&self) -> SecretKeyBytes {
                    Zeroizing::new(*self.0.as_ref())
                }
                pub fn decapsulate(&self, ciphertext: &Ciphertext) -> Result<SharedSecret, Error> {
                    self.0
                        .try_decaps(&ciphertext.0)
                        .map(|s| SharedSecret(Zeroizing::new(s.into_bytes())))
                        .map_err(|_| Error::Decapsulation)
                }
            }

            impl PreparedEncapsulationKey {
                /// Each real encapsulation requires fresh caller-provided CSPRNG output.
                pub fn encapsulate<R: CryptoRng + RngCore>(
                    &self,
                    rng: &mut R,
                ) -> Result<(Ciphertext, SharedSecret), Error> {
                    let (secret, ciphertext) = self
                        .0
                        .try_encaps_with_rng(rng)
                        .map_err(|_| Error::Randomness)?;
                    Ok((
                        Ciphertext(ciphertext),
                        SharedSecret(Zeroizing::new(secret.into_bytes())),
                    ))
                }
                /// Deterministic FIPS primitive; public benchmark entropy is not secure.
                pub fn encapsulate_from_seed(&self, m: &[u8; 32]) -> (Ciphertext, SharedSecret) {
                    let (secret, ciphertext) = self.0.encaps_from_seed(m);
                    (
                        Ciphertext(ciphertext),
                        SharedSecret(Zeroizing::new(secret.into_bytes())),
                    )
                }
            }

            impl PreparedDecapsulationKey {
                /// Preserve implicit rejection: corrupt ciphertexts return a key.
                pub fn decapsulate(&self, ciphertext: &Ciphertext) -> Result<SharedSecret, Error> {
                    self.0
                        .try_decaps(&ciphertext.0)
                        .map(|s| SharedSecret(Zeroizing::new(s.into_bytes())))
                        .map_err(|_| Error::Decapsulation)
                }
            }

            impl Ciphertext {
                /// Borrow the exact ciphertext encoding without a copy or wipe.
                pub fn as_bytes(&self) -> &[u8; CIPHERTEXT_BYTES] {
                    self.0.as_ref()
                }
                pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
                    let bytes = bytes.try_into().map_err(|_| Error::Length)?;
                    kem::CipherText::try_from_bytes(bytes)
                        .map(Self)
                        .map_err(|_| Error::Length)
                }
                pub fn to_bytes(&self) -> [u8; CIPHERTEXT_BYTES] {
                    *self.as_bytes()
                }
            }
        }
    };
}

parameter_set!(mlkem512, ml_kem_512);
parameter_set!(mlkem768, ml_kem_768);
