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

            pub struct EncapsulationKey(kem::EncapsKey);
            pub struct DecapsulationKey(kem::DecapsKey);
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
                pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
                    let bytes = bytes.try_into().map_err(|_| Error::Length)?;
                    kem::EncapsKey::try_from_bytes(bytes)
                        .map(Self)
                        .map_err(|_| Error::InvalidKey)
                }
                pub fn to_bytes(&self) -> [u8; PUBLIC_KEY_BYTES] {
                    self.0.clone().into_bytes()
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
                pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
                    let bytes = bytes.try_into().map_err(|_| Error::Length)?;
                    kem::DecapsKey::try_from_bytes(bytes)
                        .map(Self)
                        .map_err(|_| Error::InvalidKey)
                }
                /// Explicit sensitive export. The returned copy erases on drop;
                /// this does not promise erasure of all compiler temporaries.
                pub fn to_bytes(&self) -> Zeroizing<[u8; SECRET_KEY_BYTES]> {
                    Zeroizing::new(self.0.clone().into_bytes())
                }
                pub fn decapsulate(&self, ciphertext: &Ciphertext) -> Result<SharedSecret, Error> {
                    self.0
                        .try_decaps(&ciphertext.0)
                        .map(|s| SharedSecret(Zeroizing::new(s.into_bytes())))
                        .map_err(|_| Error::Decapsulation)
                }
            }

            impl Ciphertext {
                pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
                    let bytes = bytes.try_into().map_err(|_| Error::Length)?;
                    kem::CipherText::try_from_bytes(bytes)
                        .map(Self)
                        .map_err(|_| Error::Length)
                }
                pub fn to_bytes(&self) -> [u8; CIPHERTEXT_BYTES] {
                    self.0.clone().into_bytes()
                }
            }
        }
    };
}

parameter_set!(mlkem512, ml_kem_512);
parameter_set!(mlkem768, ml_kem_768);
