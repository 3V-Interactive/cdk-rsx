//! Ordinary ECDSA and exact inversion amortization, using public verifier data.
use crate::{Error, digest_scalar, nonzero_scalar, parse_public};
use k256::ecdsa::{Signature as InnerSignature, hazmat::SignPrimitive};
use k256::elliptic_curve::{
    group::Group,
    ops::{Invert, LinearCombination, MulByGenerator},
    point::AffineCoordinates,
    sec1::ToEncodedPoint,
    zeroize::Zeroizing,
};
use k256::sha2::Sha256;
use k256::{ProjectivePoint, PublicKey, Scalar, SecretKey};

mod fresh;
mod fresh_tables;
mod generator_wide;
mod pipeline;
pub use fresh_tables::{
    FreshEcdsaArithmetic, FreshEcdsaItem, FreshEcdsaWorkspace,
    verify_fresh_batch_prehash_with_hints,
};
pub use generator_wide::{
    FreshEcdsaGeneratorWindow, GeneratorWideFreshEcdsaWorkspace,
    verify_fresh_packed_batch_prehash_with_hints_gwindow,
};
mod fresh_packed;
pub use fresh_packed::{PackedFreshEcdsaWorkspace, verify_fresh_packed_batch_prehash_with_hints};
mod fresh_qwindow;
pub use fresh_qwindow::{
    FreshEcdsaQ3Workspace, FreshEcdsaQ4Workspace, FreshEcdsaQ5Workspace, FreshEcdsaQ6Workspace,
    FreshEcdsaQWindowWorkspace, verify_fresh_qwindow_batch_prehash_with_hints,
};

pub use fresh::{
    verify_prehash_with_hint_fresh_decode_once, verify_prehash_with_hint_fresh_jacobian_pipeline,
    verify_prehash_with_hint_fresh_jacobian_window8_pipeline,
    verify_prehash_with_hint_fresh_native_pipeline,
};

/// Signature malleability policy. Verification never silently normalizes S.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LowSPolicy {
    AllowHighS,
    RequireLowS,
}

/// Scalar inversion backend for public verification and diagnostics only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Inversion {
    /// Established k256 0.13.4 Stein binary-GCD path.
    VariableTime,
    /// Existing fixed exponent/addition chain, useful as a separate control.
    ConstantTime,
    /// Established crypto-bigint 0.6.1 Bernstein-Yang implementation.
    SafeGcd,
}

pub(crate) fn inverse(value: &Scalar, mode: Inversion) -> Scalar {
    // All callers validate nonzero scalars; the modulus is prime.
    match mode {
        Inversion::VariableTime => value.invert_vartime().unwrap(),
        Inversion::ConstantTime => value.invert().unwrap(),
        Inversion::SafeGcd => {
            use crypto_bigint_safegcd::{Odd, U256, modular::SafeGcdInverter};
            const ORDER: Odd<U256> = Odd::from_be_hex(
                "fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141",
            );
            // 256 + 64 bits fit in six 62-bit signed limbs on either target.
            const INVERTER: SafeGcdInverter<{ U256::LIMBS }, 6> =
                SafeGcdInverter::new(&ORDER, &U256::ONE);
            let input = U256::from_be_slice(&value.to_bytes());
            let output = INVERTER
                .inv_vartime(&input)
                .expect("nonzero scalar modulo prime order");
            nonzero_scalar(&output.to_be_bytes(), Error::Scalar).expect("canonical inverse")
        }
    }
}

/// Invert a canonical nonzero *public* scalar. Never pass a secret scalar.
pub fn invert_public_scalar(value: &[u8], mode: Inversion) -> Result<[u8; 32], Error> {
    Ok(inverse(&nonzero_scalar(value, Error::Scalar)?, mode)
        .to_bytes()
        .into())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Signature(pub(crate) InnerSignature);

impl Signature {
    /// Parse exactly 64 compact r || s bytes, with 1 <= r,s < n.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        InnerSignature::from_slice(bytes)
            .map(Self)
            .map_err(|_| Error::Signature)
    }
    pub fn to_bytes(&self) -> [u8; 64] {
        self.0.to_bytes().into()
    }
    pub fn is_low_s(&self) -> bool {
        self.0.normalize_s().is_none()
    }
    pub fn normalized(&self) -> Self {
        Self(self.0.normalize_s().unwrap_or(self.0))
    }
    /// The other mathematical ECDSA S sign, useful when applying an explicit
    /// malleability policy. This never changes the signed message.
    pub fn opposite_s(&self) -> Self {
        let (r, s) = self.scalars();
        Self(
            InnerSignature::from_scalars(r.to_bytes(), (-s).to_bytes())
                .expect("nonzero scalar signs"),
        )
    }
    pub(crate) fn allowed(&self, policy: LowSPolicy) -> bool {
        policy == LowSPolicy::AllowHighS || self.is_low_s()
    }
    pub(crate) fn scalars(&self) -> (Scalar, Scalar) {
        let (r, s) = self.0.split_scalars();
        (*r, *s)
    }
    /// This inverse contains only public signature data.
    pub fn inverse_hint(&self) -> InverseHint {
        let (_, s) = self.scalars();
        InverseHint(inverse(&s, Inversion::VariableTime))
    }
}

/// Canonical public inverse candidate. Import does not authenticate its relation
/// to a signature; every hinted verification checks s*w == 1 before use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InverseHint(pub(crate) Scalar);

impl InverseHint {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        nonzero_scalar(bytes, Error::InverseHint).map(Self)
    }
    pub fn to_bytes(&self) -> [u8; 32] {
        self.0.to_bytes().into()
    }
    pub(crate) fn matches(&self, signature: &Signature) -> bool {
        let (_, s) = signature.scalars();
        s * self.0 == Scalar::ONE
    }
}

/// Validated public point; representation is deliberately private.
#[derive(Clone, Copy, Debug)]
pub struct EcdsaPublicKey(pub(crate) PublicKey);

impl EcdsaPublicKey {
    pub fn from_sec1(bytes: &[u8]) -> Result<Self, Error> {
        parse_public(bytes).map(Self)
    }
    pub fn to_compressed(&self) -> [u8; 33] {
        self.0
            .to_encoded_point(true)
            .as_bytes()
            .try_into()
            .expect("compressed public key")
    }
    pub fn to_uncompressed(&self) -> [u8; 65] {
        self.0
            .to_encoded_point(false)
            .as_bytes()
            .try_into()
            .expect("uncompressed public key")
    }
    pub fn verify_prehash(
        &self,
        digest: &[u8],
        signature: &[u8],
        policy: LowSPolicy,
    ) -> Result<bool, Error> {
        self.verify_prehash_with_inversion(digest, signature, policy, Inversion::VariableTime)
    }
    pub fn verify_prehash_with_inversion(
        &self,
        digest: &[u8],
        signature: &[u8],
        policy: LowSPolicy,
        mode: Inversion,
    ) -> Result<bool, Error> {
        let z = digest_scalar(digest)?;
        let signature = Signature::from_bytes(signature)?;
        if !signature.allowed(policy) {
            return Ok(false);
        }
        let (_, s) = signature.scalars();
        Ok(self.verify_scalars(z, &signature, inverse(&s, mode)))
    }
    pub fn verify_prehash_with_hint(
        &self,
        digest: &[u8],
        signature: &[u8],
        hint: &[u8],
        policy: LowSPolicy,
    ) -> Result<bool, Error> {
        let z = digest_scalar(digest)?;
        let signature = Signature::from_bytes(signature)?;
        let hint = InverseHint::from_bytes(hint)?;
        if !hint.matches(&signature) {
            return Err(Error::InverseHint);
        }
        if !signature.allowed(policy) {
            return Ok(false);
        }
        Ok(self.verify_scalars(z, &signature, hint.0))
    }
    pub(crate) fn verify_scalars(&self, z: Scalar, signature: &Signature, w: Scalar) -> bool {
        let (r, _) = signature.scalars();
        ProjectivePoint::lincomb_generator_vartime(&(z * w), &self.0.to_projective(), &(r * w))
            .x_matches_scalar_vartime(&r)
    }
}

/// Eight canonical odd multiples made only from a validated public point.
/// No API imports arbitrary table bytes or serializes Rust layouts.
pub struct PreparedEcdsaPublicKey([u8; 512]);

impl PreparedEcdsaPublicKey {
    pub fn from_sec1(bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self::from_public_key(&EcdsaPublicKey::from_sec1(bytes)?))
    }
    pub fn from_public_key(key: &EcdsaPublicKey) -> Self {
        let mut table = [0; 512];
        ProjectivePoint::prepare_verification_key(key.0.as_affine(), &mut table);
        Self(table)
    }
    pub const fn table_bytes(&self) -> usize {
        512
    }
    pub fn verify_prehash(
        &self,
        digest: &[u8],
        signature: &[u8],
        policy: LowSPolicy,
    ) -> Result<bool, Error> {
        let z = digest_scalar(digest)?;
        let signature = Signature::from_bytes(signature)?;
        if !signature.allowed(policy) {
            return Ok(false);
        }
        let (_, s) = signature.scalars();
        Ok(self.verify_scalars(z, &signature, inverse(&s, Inversion::VariableTime)))
    }
    pub fn verify_prehash_with_hint(
        &self,
        digest: &[u8],
        signature: &[u8],
        hint: &[u8],
        policy: LowSPolicy,
    ) -> Result<bool, Error> {
        let z = digest_scalar(digest)?;
        let signature = Signature::from_bytes(signature)?;
        let hint = InverseHint::from_bytes(hint)?;
        if !hint.matches(&signature) {
            return Err(Error::InverseHint);
        }
        if !signature.allowed(policy) {
            return Ok(false);
        }
        Ok(self.verify_scalars(z, &signature, hint.0))
    }
    fn verify_scalars(&self, z: Scalar, signature: &Signature, w: Scalar) -> bool {
        let (r, _) = signature.scalars();
        ProjectivePoint::lincomb_generator_prepared_vartime(&(z * w), &self.0, &(r * w))
            .x_matches_scalar_vartime(&r)
    }
}

/// Typed native-affine prepared-table candidate. The sixteen private affine
/// entries include endomorphism images and are borrowed without per-call table
/// decoding. Retained bytes are target-dependent and larger than the canonical
/// 512-byte control; this is not a serialized or persisted representation.
pub struct NativePreparedEcdsaPublicKey(k256::NativeVerificationTable);

/// Experimental caller-owned placement of immutable verifier constants. One
/// instance is shared by a whole cohort of independently prepared public keys.
/// It contains no signature-specific work and is not a serialization contract.
pub struct NativeEcdsaVerificationConstants(k256::NativeVerificationConstants);

impl NativeEcdsaVerificationConstants {
    pub const fn new() -> Self {
        Self(k256::NativeVerificationConstants::new())
    }
    pub const fn storage_bytes(&self) -> usize {
        self.0.storage_bytes()
    }
}

impl Default for NativeEcdsaVerificationConstants {
    fn default() -> Self {
        Self::new()
    }
}

impl NativePreparedEcdsaPublicKey {
    pub fn from_sec1(bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self::from_public_key(&EcdsaPublicKey::from_sec1(bytes)?))
    }
    pub fn from_public_key(key: &EcdsaPublicKey) -> Self {
        Self(k256::NativeVerificationTable::from_public_key(&key.0))
    }
    pub const fn table_bytes(&self) -> usize {
        self.0.storage_bytes()
    }
    pub fn verify_prehash(
        &self,
        digest: &[u8],
        signature: &[u8],
        policy: LowSPolicy,
    ) -> Result<bool, Error> {
        self.verify_prehash_with_inversion(digest, signature, policy, Inversion::VariableTime)
    }
    /// Select only the public scalar inverse while borrowing the same native
    /// affine table. The default remains Stein until matched IC qualification.
    pub fn verify_prehash_with_inversion(
        &self,
        digest: &[u8],
        signature: &[u8],
        policy: LowSPolicy,
        mode: Inversion,
    ) -> Result<bool, Error> {
        let z = digest_scalar(digest)?;
        let signature = Signature::from_bytes(signature)?;
        if !signature.allowed(policy) {
            return Ok(false);
        }
        let (_, s) = signature.scalars();
        Ok(self.verify_scalars(z, &signature, inverse(&s, mode)))
    }
    pub fn verify_prehash_with_hint(
        &self,
        digest: &[u8],
        signature: &[u8],
        hint: &[u8],
        policy: LowSPolicy,
    ) -> Result<bool, Error> {
        let z = digest_scalar(digest)?;
        let signature = Signature::from_bytes(signature)?;
        let hint = InverseHint::from_bytes(hint)?;
        if !hint.matches(&signature) {
            return Err(Error::InverseHint);
        }
        if !signature.allowed(policy) {
            return Ok(false);
        }
        Ok(self.verify_scalars(z, &signature, hint.0))
    }
    fn verify_scalars(&self, z: Scalar, signature: &Signature, w: Scalar) -> bool {
        let (r, _) = signature.scalars();
        self.0
            .lincomb_generator_vartime(&(z * w), &(r * w))
            .x_matches_scalar_vartime(&r)
    }

    /// Experimental public-verifier arithmetic candidate. The compact r||s,
    /// canonical nonzero inverse hint, hint equation and low-S policy are
    /// identical to `verify_prehash_with_hint`. Only point accumulation changes.
    /// No secret-key operation uses the variable-time Jacobian formulas.
    pub fn verify_prehash_with_hint_jacobian(
        &self,
        digest: &[u8],
        signature: &[u8],
        hint: &[u8],
        policy: LowSPolicy,
    ) -> Result<bool, Error> {
        let z = digest_scalar(digest)?;
        let signature = Signature::from_bytes(signature)?;
        let hint = InverseHint::from_bytes(hint)?;
        if !hint.matches(&signature) {
            return Err(Error::InverseHint);
        }
        if !signature.allowed(policy) {
            return Ok(false);
        }
        let (r, _) = signature.scalars();
        Ok(self
            .0
            .lincomb_generator_x_matches_jacobian_vartime(&(z * hint.0), &(r * hint.0), &r))
    }
}

impl NativePreparedEcdsaPublicKey {
    /// Separate public Jacobian candidate using a wider immutable G-only
    /// window. Validation and retained per-key table bytes match the control.
    /// The larger shared table can change first-touch page costs per IC call.
    pub fn verify_prehash_with_hint_jacobian_window8(
        &self,
        digest: &[u8],
        signature: &[u8],
        hint: &[u8],
        policy: LowSPolicy,
    ) -> Result<bool, Error> {
        let z = digest_scalar(digest)?;
        let signature = Signature::from_bytes(signature)?;
        let hint = InverseHint::from_bytes(hint)?;
        if !hint.matches(&signature) {
            return Err(Error::InverseHint);
        }
        if !signature.allowed(policy) {
            return Ok(false);
        }
        let (r, _) = signature.scalars();
        Ok(self.0.lincomb_generator_x_matches_jacobian_window8_vartime(
            &(z * hint.0),
            &(r * hint.0),
            &r,
        ))
    }
}

impl NativePreparedEcdsaPublicKey {
    /// The ordinary checked-hint verification with a shared immutable constant
    /// pool. Input lengths, scalar ranges, inverse relation and low-S policy are
    /// checked for every request in the same order as the control.
    pub fn verify_prehash_with_hint_and_constants(
        &self,
        digest: &[u8],
        signature: &[u8],
        hint: &[u8],
        policy: LowSPolicy,
        constants: &NativeEcdsaVerificationConstants,
    ) -> Result<bool, Error> {
        let z = digest_scalar(digest)?;
        let signature = Signature::from_bytes(signature)?;
        let hint = InverseHint::from_bytes(hint)?;
        if !hint.matches(&signature) {
            return Err(Error::InverseHint);
        }
        if !signature.allowed(policy) {
            return Ok(false);
        }
        let (r, _) = signature.scalars();
        Ok(self
            .0
            .lincomb_generator_with_constants_vartime(&(z * hint.0), &(r * hint.0), &constants.0)
            .x_matches_scalar_vartime(&r))
    }
}

/// Secret ownership is inherited from RustCrypto SecretKey, including Drop
/// zeroization. There is no Debug, Clone or secret export on this wrapper.
pub struct EcdsaSigningKey(SecretKey);

impl EcdsaSigningKey {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() != 32 {
            return Err(Error::SecretKey);
        }
        SecretKey::from_slice(bytes)
            .map(Self)
            .map_err(|_| Error::SecretKey)
    }
    pub fn public_key(&self) -> EcdsaPublicKey {
        let scalar = Zeroizing::new(self.0.to_nonzero_scalar());
        let point = ProjectivePoint::mul_by_generator(&scalar).to_affine();
        EcdsaPublicKey(PublicKey::from_affine(point).expect("nonzero generator multiple"))
    }
    pub fn sign_prehash(&self, digest: &[u8]) -> Result<[u8; 64], Error> {
        Ok(self.sign_recoverable(digest)?.0.to_bytes())
    }
    pub(crate) fn sign_recoverable(
        &self,
        digest: &[u8],
    ) -> Result<(Signature, k256::ecdsa::RecoveryId), Error> {
        // RFC6979 bits2octets reduces digest32 modulo n before HMAC seeding.
        let reduced = digest_scalar(digest)?.to_bytes();
        let secret = Zeroizing::new(self.0.to_nonzero_scalar());
        let (signature, recovery) = secret
            .as_ref()
            .try_sign_prehashed_rfc6979::<Sha256>(&reduced, &[])
            .map_err(|_| Error::Signature)?;
        Ok((
            Signature(signature),
            recovery.expect("k256 ECDSA recovery id"),
        ))
    }
}

pub fn public_key(secret: &[u8]) -> Result<[u8; 33], Error> {
    Ok(EcdsaSigningKey::from_bytes(secret)?
        .public_key()
        .to_compressed())
}
pub fn sign_prehash(secret: &[u8], digest: &[u8]) -> Result<[u8; 64], Error> {
    EcdsaSigningKey::from_bytes(secret)?.sign_prehash(digest)
}
pub fn verify_prehash(
    key: &[u8],
    digest: &[u8],
    signature: &[u8],
    policy: LowSPolicy,
) -> Result<bool, Error> {
    EcdsaPublicKey::from_sec1(key)?.verify_prehash(digest, signature, policy)
}
pub fn verify_prehash_with_inversion(
    key: &[u8],
    digest: &[u8],
    signature: &[u8],
    policy: LowSPolicy,
    mode: Inversion,
) -> Result<bool, Error> {
    EcdsaPublicKey::from_sec1(key)?.verify_prehash_with_inversion(digest, signature, policy, mode)
}
pub fn verify_prehash_with_hint(
    key: &[u8],
    digest: &[u8],
    signature: &[u8],
    hint: &[u8],
    policy: LowSPolicy,
) -> Result<bool, Error> {
    EcdsaPublicKey::from_sec1(key)?.verify_prehash_with_hint(digest, signature, hint, policy)
}

/// Unchanged constant-time GLV multiplication and affine-X comparison control.
/// This deliberately excludes the optimized public-only wNAF/final comparison.
pub fn verify_prehash_reference(
    key: &[u8],
    digest: &[u8],
    signature: &[u8],
    policy: LowSPolicy,
) -> Result<bool, Error> {
    let key = EcdsaPublicKey::from_sec1(key)?;
    let z = digest_scalar(digest)?;
    let signature = Signature::from_bytes(signature)?;
    if !signature.allowed(policy) {
        return Ok(false);
    }
    let (r, s) = signature.scalars();
    let w = inverse(&s, Inversion::ConstantTime);
    let point = ProjectivePoint::lincomb(
        &ProjectivePoint::GENERATOR,
        &(z * w),
        &key.0.to_projective(),
        &(r * w),
    );
    if bool::from(point.is_identity()) {
        return Ok(false);
    }
    Ok(digest_scalar(&point.to_affine().x()).expect("field coordinate width") == r)
}

/// Borrowed batch row. Each row parses and validates its own SEC1 public key.
#[derive(Clone, Copy)]
pub struct BatchItem<'a> {
    pub public_key: &'a [u8],
    pub digest: &'a [u8],
    pub signature: &'a [u8],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BatchError {
    pub index: usize,
    pub error: Error,
}

#[derive(Clone, Copy)]
struct BatchRow {
    key: EcdsaPublicKey,
    digest: Scalar,
    signature: Signature,
}

/// Bounded reusable public scratch. Every consumed slot is rewritten during
/// admission. No allocation, eviction or cross-batch key lookup occurs.
pub struct BatchWorkspace<const N: usize> {
    products: [Scalar; N],
    rows: [Option<BatchRow>; N],
}

impl<const N: usize> Default for BatchWorkspace<N> {
    fn default() -> Self {
        Self {
            products: [Scalar::ZERO; N],
            rows: [None; N],
        }
    }
}

impl<const N: usize> BatchWorkspace<N> {
    /// Target-dependent scalar/validated-row scratch, excluding input/output.
    pub const fn storage_bytes(&self) -> usize {
        core::mem::size_of::<Self>()
    }
}

/// Exact independent ECDSA verification sharing one scalar inversion.
///
/// Every row is evaluated, including after a false equation. A malformed row
/// returns its index before any verdict is written. Empty input succeeds. Caller
/// output beyond the batch length is untouched; reused scratch is overwritten.
pub fn verify_batch_prehash<const N: usize>(
    items: &[BatchItem<'_>],
    policy: LowSPolicy,
    workspace: &mut BatchWorkspace<N>,
    output: &mut [bool],
) -> Result<(), BatchError> {
    if items.len() > N || output.len() < items.len() {
        return Err(BatchError {
            index: items.len(),
            error: Error::BatchCapacity,
        });
    }
    if items.is_empty() {
        return Ok(());
    }
    let mut product = Scalar::ONE;
    for (index, item) in items.iter().enumerate() {
        let key = EcdsaPublicKey::from_sec1(item.public_key)
            .map_err(|error| BatchError { index, error })?;
        let digest = digest_scalar(item.digest).map_err(|error| BatchError { index, error })?;
        let signature =
            Signature::from_bytes(item.signature).map_err(|error| BatchError { index, error })?;
        let (_, s) = signature.scalars();
        product *= s;
        workspace.products[index] = product;
        workspace.rows[index] = Some(BatchRow {
            key,
            digest,
            signature,
        });
    }
    let mut inverse_product = inverse(&product, Inversion::VariableTime);
    for index in (0..items.len()).rev() {
        let row = workspace.rows[index].as_ref().expect("validated row");
        let (_, s) = row.signature.scalars();
        let w = if index == 0 {
            inverse_product
        } else {
            let w = inverse_product * workspace.products[index - 1];
            inverse_product *= s;
            w
        };
        // Compute the equation even for disallowed high-S rows.
        let valid = row.key.verify_scalars(row.digest, &row.signature, w);
        output[index] = valid && row.signature.allowed(policy);
    }
    Ok(())
}

mod simd4;
pub use simd4::{
    FreshEcdsaSimdSchedule, Simd4FreshEcdsaWorkspace, verify_fresh_simd4_batch_prehash_with_hints,
};
