//! Pure Ed25519. Strict singles accept mixed-order points; aggregate batches
//! explicitly require prime-subgroup A and R in addition to strict encodings.

use curve25519_dalek::{
    edwards::{CompressedEdwardsY, EdwardsPoint, PreparedVartimeEdwardsTable},
    scalar::Scalar,
};
use ed25519_dalek::{Signer, VerifyingKey, hazmat::ExpandedSecretKey};
use rand_core::{CryptoRng, RngCore};
use sha2::{Digest, Sha512};
use zeroize::Zeroizing;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidPublicKey,
    InvalidSignature,
    NonPrimeOrder,
    Bounds,
}

fn canonical_y(bytes: &[u8; 32]) -> bool {
    let mut modulus = [0xff; 32];
    modulus[0] = 0xed;
    modulus[31] = 0x7f;
    for i in (0..32).rev() {
        let byte = if i == 31 { bytes[i] & 0x7f } else { bytes[i] };
        if byte != modulus[i] {
            return byte < modulus[i];
        }
    }
    false
}

/// Validated canonical, non-small-order key. This does not prove ownership or
/// prime-subgroup membership. Immutable after construction.
pub struct PublicKey(VerifyingKey);

impl PublicKey {
    pub fn from_bytes(bytes: &[u8; 32]) -> Result<Self, Error> {
        if !canonical_y(bytes) {
            return Err(Error::InvalidPublicKey);
        }
        let key = VerifyingKey::from_bytes(bytes).map_err(|_| Error::InvalidPublicKey)?;
        if key.is_weak() {
            return Err(Error::InvalidPublicKey);
        }
        Ok(Self(key))
    }
    pub fn as_bytes(&self) -> &[u8; 32] {
        self.0.as_bytes()
    }
    pub fn verify(&self, message: &[u8], signature: &[u8; 64]) -> Result<bool, Error> {
        let sig = CheckedSignature::new(signature)?;
        let k = challenge(&sig.r_bytes, self.as_bytes(), message);
        let expected =
            EdwardsPoint::vartime_double_scalar_mul_basepoint(&k, &(-self.0.to_edwards()), &sig.s);
        Ok(expected == sig.r_point)
    }
    pub fn prepare(self) -> PreparedPublicKey {
        let table = PreparedVartimeEdwardsTable::from_point(&(-self.0.to_edwards()));
        PreparedPublicKey { key: self, table }
    }
}

struct CheckedSignature {
    r_bytes: [u8; 32],
    r_point: EdwardsPoint,
    s: Scalar,
}

impl CheckedSignature {
    fn new(bytes: &[u8; 64]) -> Result<Self, Error> {
        let r_bytes: [u8; 32] = bytes[..32].try_into().unwrap();
        if !canonical_y(&r_bytes) {
            return Err(Error::InvalidSignature);
        }
        let r_point = CompressedEdwardsY(r_bytes)
            .decompress()
            .ok_or(Error::InvalidSignature)?;
        if r_point.is_small_order() {
            return Err(Error::InvalidSignature);
        }
        let s = Option::<Scalar>::from(Scalar::from_canonical_bytes(
            bytes[32..].try_into().unwrap(),
        ))
        .ok_or(Error::InvalidSignature)?;
        Ok(Self {
            r_bytes,
            r_point,
            s,
        })
    }
}

fn challenge(r: &[u8; 32], key: &[u8; 32], message: &[u8]) -> Scalar {
    let mut h = Sha512::new();
    h.update(r);
    h.update(key);
    h.update(message);
    Scalar::from_bytes_mod_order_wide(&h.finalize().into())
}

/// Holds the native prepared table directly, avoiding portable-codec restoration.
/// Variable-time arithmetic is confined to public verification data.
pub struct PreparedPublicKey {
    key: PublicKey,
    table: PreparedVartimeEdwardsTable,
}

impl PreparedPublicKey {
    pub fn from_bytes(bytes: &[u8; 32]) -> Result<Self, Error> {
        Ok(PublicKey::from_bytes(bytes)?.prepare())
    }
    pub fn as_bytes(&self) -> &[u8; 32] {
        self.key.as_bytes()
    }
    pub fn verify(&self, message: &[u8], signature: &[u8; 64]) -> Result<bool, Error> {
        let sig = CheckedSignature::new(signature)?;
        let k = challenge(&sig.r_bytes, self.as_bytes(), message);
        Ok(self.table.vartime_double_scalar_mul_basepoint(&k, &sig.s) == sig.r_point)
    }
}

pub struct SigningKey(ed25519_dalek::SigningKey);

impl SigningKey {
    pub fn from_seed(seed: &[u8; 32]) -> Self {
        Self(ed25519_dalek::SigningKey::from_bytes(seed))
    }
    pub fn generate(rng: &mut (impl RngCore + CryptoRng)) -> Self {
        let mut seed = Zeroizing::new([0u8; 32]);
        rng.fill_bytes(seed.as_mut());
        Self::from_seed(&seed)
    }
    pub fn public_key(&self) -> [u8; 32] {
        self.0.verifying_key().to_bytes()
    }
    pub fn sign(&self, message: &[u8]) -> [u8; 64] {
        self.0.sign(message).to_bytes()
    }
}

/// Seed expansion and public derivation happen once. The private association
/// cannot be changed or constructed from independent scalar/public inputs.
pub struct PreparedSigningKey {
    expanded: ExpandedSecretKey,
    public: [u8; 32],
}

impl PreparedSigningKey {
    pub fn from_seed(seed: &[u8; 32]) -> Self {
        let digest = Zeroizing::new(<[u8; 64]>::from(Sha512::digest(seed)));
        let expanded = ExpandedSecretKey::from_bytes(&digest);
        let public = VerifyingKey::from(&expanded).to_bytes();
        Self { expanded, public }
    }
    pub fn public_key(&self) -> &[u8; 32] {
        &self.public
    }
    pub fn sign(&self, message: &[u8]) -> [u8; 64] {
        self.expanded
            .sign_prepared::<Sha512>(message, &self.public)
            .to_bytes()
    }
}

/// Stateless signing, including expansion and public derivation on each call.
pub fn sign(seed: &[u8; 32], message: &[u8]) -> [u8; 64] {
    SigningKey::from_seed(seed).sign(message)
}
pub fn verify(key: &[u8; 32], message: &[u8], signature: &[u8; 64]) -> Result<bool, Error> {
    PublicKey::from_bytes(key)?.verify(message, signature)
}

/// A batch prepared under the explicit prime-order policy. Keys and signatures
/// are checked once; each verify hashes every supplied message again. Upstream
/// batch verification allocates its transcript and multiscalar scratch.
#[cfg(feature = "batch")]
pub struct PrimeOrderBatch {
    signatures: alloc::vec::Vec<ed25519_dalek::Signature>,
    keys: alloc::vec::Vec<VerifyingKey>,
}

#[cfg(feature = "batch")]
impl PrimeOrderBatch {
    pub fn new(keys: &[[u8; 32]], signatures: &[[u8; 64]]) -> Result<Self, Error> {
        if keys.len() != signatures.len() {
            return Err(Error::Bounds);
        }
        let mut checked_keys = alloc::vec::Vec::with_capacity(keys.len());
        let mut checked_signatures = alloc::vec::Vec::with_capacity(keys.len());
        for (key, signature) in keys.iter().zip(signatures) {
            let key = PublicKey::from_bytes(key)?;
            let sig = CheckedSignature::new(signature)?;
            if !key.0.to_edwards().is_torsion_free() || !sig.r_point.is_torsion_free() {
                return Err(Error::NonPrimeOrder);
            }
            checked_keys.push(key.0);
            checked_signatures.push(ed25519_dalek::Signature::from_bytes(signature));
        }
        Ok(Self {
            keys: checked_keys,
            signatures: checked_signatures,
        })
    }
    pub fn len(&self) -> usize {
        self.keys.len()
    }
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }
    pub fn verify(&self, messages: &[&[u8]]) -> Result<bool, Error> {
        if messages.len() != self.keys.len() {
            return Err(Error::Bounds);
        }
        if messages.is_empty() {
            return Ok(true);
        }
        Ok(ed25519_dalek::verify_batch(messages, &self.signatures, &self.keys).is_ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex_literal::hex;

    #[test]
    fn rfc8032_empty_message_and_prepared_parity() {
        let seed = hex!("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60");
        let public = hex!("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a");
        let signature = hex!(
            "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b"
        );
        assert_eq!(SigningKey::from_seed(&seed).public_key(), public);
        assert_eq!(sign(&seed, b""), signature);
        let prepared = PreparedSigningKey::from_seed(&seed);
        assert_eq!(prepared.public_key(), &public);
        assert_eq!(prepared.sign(b""), signature);
        assert_eq!(verify(&public, b"", &signature), Ok(true));
        assert_eq!(
            PreparedPublicKey::from_bytes(&public)
                .unwrap()
                .verify(b"", &signature),
            Ok(true)
        );
        assert_eq!(verify(&public, b"wrong", &signature), Ok(false));
        let mut bad = signature;
        bad[63] = 0xff;
        assert_eq!(verify(&public, b"", &bad), Err(Error::InvalidSignature));
    }

    #[test]
    fn strict_boundaries_and_padding_parity() {
        let seed = [42; 32];
        let signer = SigningKey::from_seed(&seed);
        let prepared = PreparedSigningKey::from_seed(&seed);
        let public = signer.public_key();
        let key = PreparedPublicKey::from_bytes(&public).unwrap();
        for len in [
            0, 1, 31, 32, 47, 48, 63, 64, 79, 80, 95, 96, 111, 112, 127, 128, 129, 1024,
        ] {
            let msg = [0x41; 1024];
            let msg = &msg[..len];
            let sig = signer.sign(msg);
            assert_eq!(prepared.sign(msg), sig);
            assert_eq!(key.verify(msg, &sig), Ok(true));
            assert!(
                ed25519_dalek::VerifyingKey::from_bytes(&public)
                    .unwrap()
                    .verify_strict(msg, &ed25519_dalek::Signature::from_bytes(&sig))
                    .is_ok()
            );
        }
        for mut encoded in [[0; 32], [0xff; 32]] {
            assert!(PublicKey::from_bytes(&encoded).is_err());
            encoded[31] ^= 0x80;
            assert!(PublicKey::from_bytes(&encoded).is_err());
        }
    }

    #[cfg(feature = "batch")]
    #[test]
    fn prime_order_batch_matches_singles_and_rejects_malformed() {
        let a = SigningKey::from_seed(&[1; 32]);
        let b = SigningKey::from_seed(&[2; 32]);
        let keys = [a.public_key(), b.public_key()];
        let sigs = [a.sign(b"one"), b.sign(b"two")];
        let batch = PrimeOrderBatch::new(&keys, &sigs).unwrap();
        assert_eq!(batch.verify(&[b"one", b"two"]), Ok(true));
        assert_eq!(batch.verify(&[b"one", b"bad"]), Ok(false));
        assert_eq!(batch.verify(&[b"one"]), Err(Error::Bounds));
        let mut bad = sigs;
        bad[1][63] = 0xff;
        assert!(matches!(
            PrimeOrderBatch::new(&keys, &bad),
            Err(Error::InvalidSignature)
        ));
    }
}
