//! X-Wing hybrid KEM, draft-connolly-cfrg-xwing-kem-11 §5.
//!
//! Experimental. Every generation or encapsulation needs independent uniform
//! caller entropy. Authenticate the recipient public key and use an authenticated
//! higher-level protocol to confirm possession of the resulting shared secret.
#![no_std]
#![forbid(unsafe_code)]

use cdk_rsx_crypto_mlkem::{SharedSecret as MlSecret, mlkem768 as ml};
use sha3::{
    Sha3_256, Shake256,
    digest::{ExtendableOutput, FixedOutput, Update},
};
use x25519_dalek::{PublicKey as XPublic, SharedSecret as XSecret, StaticSecret};
use zeroize::Zeroizing;

pub const SEED_BYTES: usize = 32;
pub const ENCAPSULATION_SEED_BYTES: usize = 64;
pub const PUBLIC_KEY_BYTES: usize = ml::PUBLIC_KEY_BYTES + 32;
pub const CIPHERTEXT_BYTES: usize = ml::CIPHERTEXT_BYTES + 32;
pub const SHARED_SECRET_BYTES: usize = 32;
const LABEL: &[u8; 6] = b"\\.//^\\";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Length,
    InvalidPublicKey,
    Decapsulation,
}

/// Checked ML-KEM key and exact, unnormalized X25519 bytes.
pub struct EncapsulationKey {
    ml: ml::EncapsulationKey,
    x: XPublic,
}

/// Opaque local expansion. Only the original 32-byte seed is portable.
pub struct DecapsulationKey {
    ml: ml::DecapsulationKey,
    x: StaticSecret,
    pk_x: XPublic,
}

pub struct KeyPair {
    pub public: EncapsulationKey,
    pub secret: DecapsulationKey,
}

pub struct Ciphertext {
    ml: ml::Ciphertext,
    x: XPublic,
}

pub struct SharedSecret(Zeroizing<[u8; SHARED_SECRET_BYTES]>);

impl SharedSecret {
    pub fn as_bytes(&self) -> &[u8; SHARED_SECRET_BYTES] {
        &self.0
    }
}

/// Expand a fresh secret seed, or reopen a key from its retained seed.
/// The caller controls the lifetime and erasure of the input.
pub fn keygen_from_seed(seed: &[u8; SEED_BYTES]) -> KeyPair {
    let mut expanded = Zeroizing::new([0u8; 96]);
    let mut xof = Shake256::default();
    xof.update(seed);
    xof.finalize_xof_into(&mut expanded[..]);
    let (parts, _) = expanded.as_chunks::<32>();
    let pair = ml::keygen_from_seeds(&parts[0], &parts[1]);
    let x = StaticSecret::from(parts[2]);
    let pk_x = XPublic::from(&x);
    KeyPair {
        public: EncapsulationKey {
            ml: pair.public,
            x: pk_x,
        },
        secret: DecapsulationKey {
            ml: pair.secret,
            x,
            pk_x,
        },
    }
}

// X-Wing specifies raw RFC 7748 multiplication, including zero results.
// Hash the two original public encodings even if the ladder masked a high bit.
fn combine(ml: &MlSecret, x: &XSecret, ct_x: &XPublic, pk_x: &XPublic) -> SharedSecret {
    let mut hash = Sha3_256::default();
    hash.update(ml.as_bytes());
    hash.update(x.as_bytes());
    hash.update(ct_x.as_bytes());
    hash.update(pk_x.as_bytes());
    hash.update(LABEL);
    let mut secret = SharedSecret(Zeroizing::new([0u8; SHARED_SECRET_BYTES]));
    hash.finalize_into((&mut *secret.0).into());
    secret
}

impl EncapsulationKey {
    /// Perform the FIPS 203 ML-KEM modulus check before accepting a peer key.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        let bytes: &[u8; PUBLIC_KEY_BYTES] = bytes.try_into().map_err(|_| Error::Length)?;
        let (ml, x) = bytes.split_at(ml::PUBLIC_KEY_BYTES);
        Ok(Self {
            ml: ml::EncapsulationKey::from_bytes(ml).map_err(|_| Error::InvalidPublicKey)?,
            x: XPublic::from(<[u8; 32]>::try_from(x).unwrap()),
        })
    }

    pub fn to_bytes(&self) -> [u8; PUBLIC_KEY_BYTES] {
        let mut bytes = [0; PUBLIC_KEY_BYTES];
        bytes[..ml::PUBLIC_KEY_BYTES].copy_from_slice(self.ml.as_bytes());
        bytes[ml::PUBLIC_KEY_BYTES..].copy_from_slice(self.x.as_bytes());
        bytes
    }

    /// The caller must provide 64 new uniform random bytes on every call.
    pub fn encapsulate_from_seed(
        &self,
        seed: &[u8; ENCAPSULATION_SEED_BYTES],
    ) -> (Ciphertext, SharedSecret) {
        let (parts, _) = seed.as_chunks::<32>();
        let ephemeral = StaticSecret::from(parts[1]);
        let ct_x = XPublic::from(&ephemeral);
        let ss_x = ephemeral.diffie_hellman(&self.x);
        let (ml, ss_ml) = self.ml.encapsulate_from_seed(&parts[0]);
        let shared = combine(&ss_ml, &ss_x, &ct_x, &self.x);
        (Ciphertext { ml, x: ct_x }, shared)
    }
}

impl Ciphertext {
    /// All fixed-width ciphertexts are representable, including modified ones.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        let bytes: &[u8; CIPHERTEXT_BYTES] = bytes.try_into().map_err(|_| Error::Length)?;
        let (ml, x) = bytes.split_at(ml::CIPHERTEXT_BYTES);
        Ok(Self {
            ml: ml::Ciphertext::from_bytes(ml).map_err(|_| Error::Length)?,
            x: XPublic::from(<[u8; 32]>::try_from(x).unwrap()),
        })
    }

    pub fn to_bytes(&self) -> [u8; CIPHERTEXT_BYTES] {
        let mut bytes = [0; CIPHERTEXT_BYTES];
        bytes[..ml::CIPHERTEXT_BYTES].copy_from_slice(self.ml.as_bytes());
        bytes[ml::CIPHERTEXT_BYTES..].copy_from_slice(self.x.as_bytes());
        bytes
    }
}

/// A reusable ML-KEM matrix with a borrow of the original X25519 key.
pub struct PreparedDecapsulationKey<'a> {
    ml: ml::PreparedDecapsulationKey,
    x: &'a StaticSecret,
    pk_x: &'a XPublic,
}

impl DecapsulationKey {
    /// Pay matrix expansion once for multiple decapsulations under this key.
    pub fn prepare(&self) -> PreparedDecapsulationKey<'_> {
        PreparedDecapsulationKey {
            ml: self.ml.prepare(),
            x: &self.x,
            pk_x: &self.pk_x,
        }
    }

    /// A successful call does not confirm ciphertext authenticity.
    pub fn decapsulate(&self, ct: &Ciphertext) -> Result<SharedSecret, Error> {
        let ml = self
            .ml
            .decapsulate(&ct.ml)
            .map_err(|_| Error::Decapsulation)?;
        Ok(combine(
            &ml,
            &self.x.diffie_hellman(&ct.x),
            &ct.x,
            &self.pk_x,
        ))
    }
}

impl PreparedDecapsulationKey<'_> {
    /// Identical implicit rejection and combiner to the unprepared operation.
    pub fn decapsulate(&self, ct: &Ciphertext) -> Result<SharedSecret, Error> {
        let ml = self
            .ml
            .decapsulate(&ct.ml)
            .map_err(|_| Error::Decapsulation)?;
        Ok(combine(
            &ml,
            &self.x.diffie_hellman(&ct.x),
            &ct.x,
            self.pk_x,
        ))
    }
}
