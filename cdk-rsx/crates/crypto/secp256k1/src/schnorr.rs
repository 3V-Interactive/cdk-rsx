//! BIP340 uses an even-Y x-only public key and arbitrary message bytes.
use crate::{Error, parse_scalar};
use k256::elliptic_curve::{bigint::U256, group::Group, ops::Reduce, point::AffineCoordinates};
use k256::sha2::{Digest, Sha256};
use k256::{ProjectivePoint, PublicKey, Scalar};

// SHA256("BIP0340/challenge"). This fixed public domain is part of BIP340.
const CHALLENGE_TAG: [u8; 32] = [
    0x7b, 0xb5, 0x2d, 0x7a, 0x9f, 0xef, 0x58, 0x32, 0x3e, 0xb1, 0xbf, 0x7a, 0x40, 0x7d, 0xb3, 0x82,
    0xd2, 0xf3, 0xf2, 0xd8, 0x1b, 0xb1, 0x22, 0x4f, 0x49, 0xfe, 0x51, 0x8f, 0x6d, 0x48, 0xd3, 0x7c,
];

fn challenge_prefix() -> Sha256 {
    Sha256::new()
        .chain_update(CHALLENGE_TAG)
        .chain_update(CHALLENGE_TAG)
}

/// Immutable SHA256 state after the fixed 64-byte BIP340 tagged prefix. This
/// saves one compression per challenge. It carries the correct prefix length
/// along with the chaining value and exposes no arbitrary hash-state importer.
/// Construction is public-data-only; callers can share one context across keys.
#[derive(Clone)]
pub struct PreparedSchnorrChallenge(Sha256);

impl Default for PreparedSchnorrChallenge {
    fn default() -> Self {
        Self::new()
    }
}

impl PreparedSchnorrChallenge {
    pub fn new() -> Self {
        Self(challenge_prefix())
    }
    pub const fn context_bytes(&self) -> usize {
        core::mem::size_of::<Self>()
    }
}

/// Reusable constant-time BIP340 signing context. Secret zeroization and key
/// normalization are owned by the pinned RustCrypto SigningKey.
pub struct SchnorrSigningKey(k256::schnorr::SigningKey);

impl SchnorrSigningKey {
    pub fn from_bytes(secret: &[u8]) -> Result<Self, Error> {
        if secret.len() != 32 {
            return Err(Error::SecretKey);
        }
        k256::schnorr::SigningKey::from_bytes(secret)
            .map(Self)
            .map_err(|_| Error::SecretKey)
    }
    pub fn public_key(&self) -> [u8; 32] {
        self.0.verifying_key().to_bytes().into()
    }
    pub fn sign(&self, message: &[u8], auxiliary: &[u8; 32]) -> Result<[u8; 64], Error> {
        self.0
            .sign_raw(message, auxiliary)
            .map(|sig| sig.to_bytes())
            .map_err(|_| Error::Signature)
    }
}

#[derive(Clone, Debug)]
pub struct SchnorrPublicKey(k256::schnorr::VerifyingKey);

impl SchnorrPublicKey {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() != 32 {
            return Err(Error::PublicKey);
        }
        k256::schnorr::VerifyingKey::from_bytes(bytes)
            .map(Self)
            .map_err(|_| Error::PublicKey)
    }
    pub fn to_bytes(&self) -> [u8; 32] {
        self.0.to_bytes().into()
    }
    pub fn verify(&self, message: &[u8], signature: &[u8]) -> Result<bool, Error> {
        self.verify_inner(message, signature, None)
    }
    pub fn verify_with_challenge(
        &self,
        message: &[u8],
        signature: &[u8],
        challenge: &PreparedSchnorrChallenge,
    ) -> Result<bool, Error> {
        self.verify_inner(message, signature, Some(challenge))
    }
    fn verify_inner(
        &self,
        message: &[u8],
        signature: &[u8],
        challenge: Option<&PreparedSchnorrChallenge>,
    ) -> Result<bool, Error> {
        let (s, e, r) = inputs(&self.to_bytes(), message, signature, challenge)?;
        let point = ProjectivePoint::lincomb_generator_vartime(
            &s,
            &ProjectivePoint::from(*self.0.as_affine()),
            &-e,
        );
        Ok(matches_r(point, &r))
    }
}

/// Prepared even-Y key. Factory-only construction prevents odd-Y substitution
/// and arbitrary coordinate/table imports.
pub struct PreparedSchnorrPublicKey {
    public_x: [u8; 32],
    table: [u8; 512],
}

impl PreparedSchnorrPublicKey {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        let key = SchnorrPublicKey::from_bytes(bytes)?;
        let mut table = [0; 512];
        ProjectivePoint::prepare_verification_key(key.0.as_affine(), &mut table);
        Ok(Self {
            public_x: key.to_bytes(),
            table,
        })
    }
    pub const fn table_bytes(&self) -> usize {
        512
    }
    pub fn verify(&self, message: &[u8], signature: &[u8]) -> Result<bool, Error> {
        self.verify_inner(message, signature, None)
    }
    pub fn verify_with_challenge(
        &self,
        message: &[u8],
        signature: &[u8],
        challenge: &PreparedSchnorrChallenge,
    ) -> Result<bool, Error> {
        self.verify_inner(message, signature, Some(challenge))
    }
    fn verify_inner(
        &self,
        message: &[u8],
        signature: &[u8],
        challenge: Option<&PreparedSchnorrChallenge>,
    ) -> Result<bool, Error> {
        let (s, e, r) = inputs(&self.public_x, message, signature, challenge)?;
        let point = ProjectivePoint::lincomb_generator_prepared_vartime(&s, &self.table, &-e);
        Ok(matches_r(point, &r))
    }
}

/// Opaque native-affine BIP340 table. Only a validated even-Y x-only public key
/// can create it. Its target-dependent representation is not a storage format.
pub struct NativePreparedSchnorrPublicKey {
    public_x: [u8; 32],
    table: k256::NativeVerificationTable,
}

impl NativePreparedSchnorrPublicKey {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        let key = SchnorrPublicKey::from_bytes(bytes)?;
        let public =
            PublicKey::from_affine(*key.0.as_affine()).expect("validated nonidentity even-Y key");
        Ok(Self {
            public_x: key.to_bytes(),
            table: k256::NativeVerificationTable::from_public_key(&public),
        })
    }
    pub const fn table_bytes(&self) -> usize {
        self.table.storage_bytes()
    }
    pub fn verify(&self, message: &[u8], signature: &[u8]) -> Result<bool, Error> {
        self.verify_inner(message, signature, None)
    }
    pub fn verify_with_challenge(
        &self,
        message: &[u8],
        signature: &[u8],
        challenge: &PreparedSchnorrChallenge,
    ) -> Result<bool, Error> {
        self.verify_inner(message, signature, Some(challenge))
    }
    fn verify_inner(
        &self,
        message: &[u8],
        signature: &[u8],
        challenge: Option<&PreparedSchnorrChallenge>,
    ) -> Result<bool, Error> {
        let (s, e, r) = inputs(&self.public_x, message, signature, challenge)?;
        Ok(matches_r(self.table.lincomb_generator_vartime(&s, &-e), &r))
    }
}

fn inputs(
    public_x: &[u8; 32],
    message: &[u8],
    signature: &[u8],
    prefix: Option<&PreparedSchnorrChallenge>,
) -> Result<(Scalar, Scalar, [u8; 32]), Error> {
    let signature: &[u8; 64] = signature.try_into().map_err(|_| Error::Signature)?;
    let r: [u8; 32] = signature[..32].try_into().expect("signature prefix");
    const P: U256 =
        U256::from_be_hex("fffffffffffffffffffffffffffffffffffffffffffffffffffffffefffffc2f");
    if U256::from_be_slice(&r) >= P {
        return Err(Error::Signature);
    }
    // Zero S and zero r are legal encodings; the equation decides validity.
    let s = parse_scalar(&signature[32..], Error::Signature)?;
    let state = match prefix {
        Some(prefix) => prefix.0.clone(),
        None => challenge_prefix(),
    };
    let challenge = state
        .chain_update(r)
        .chain_update(public_x)
        .chain_update(message)
        .finalize();
    let e = <Scalar as Reduce<U256>>::reduce_bytes(&challenge);
    Ok((s, e, r))
}

fn matches_r(point: ProjectivePoint, r: &[u8; 32]) -> bool {
    if bool::from(point.is_identity()) {
        return false;
    }
    let point = point.to_affine();
    !bool::from(point.y_is_odd()) && point.x().as_slice() == r
}

pub fn schnorr_public_key(secret: &[u8]) -> Result<[u8; 32], Error> {
    Ok(SchnorrSigningKey::from_bytes(secret)?.public_key())
}
pub fn schnorr_sign(
    secret: &[u8],
    message: &[u8],
    auxiliary: &[u8; 32],
) -> Result<[u8; 64], Error> {
    SchnorrSigningKey::from_bytes(secret)?.sign(message, auxiliary)
}
pub fn schnorr_verify(public_key: &[u8], message: &[u8], signature: &[u8]) -> Result<bool, Error> {
    SchnorrPublicKey::from_bytes(public_key)?.verify(message, signature)
}

pub fn schnorr_verify_with_challenge(
    public_key: &[u8],
    message: &[u8],
    signature: &[u8],
    challenge: &PreparedSchnorrChallenge,
) -> Result<bool, Error> {
    SchnorrPublicKey::from_bytes(public_key)?.verify_with_challenge(message, signature, challenge)
}

#[cfg(test)]
#[path = "schnorr/equation_tests.rs"]
mod equation_tests;
