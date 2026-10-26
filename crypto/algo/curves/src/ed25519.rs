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

/// One immutable incoming strict-verification record. No prepared key cache.
#[cfg(feature = "wasm-simd128-verify")]
#[derive(Clone, Copy)]
pub struct VerificationItem<'a> {
    pub key: &'a [u8; 32],
    pub message: &'a [u8],
    pub signature: &'a [u8; 64],
}

/// Four-lane public-input SIMD128 strict verification. Each record retains the
/// exact individual canonical/non-small-order/uncofactored equation policy,
/// including mixed-order acceptance. Parsing and A-table construction happen
/// on every call. An invalid record never bypasses any neighboring record.
/// This allocation-free function uses scalar-vector emulation on native hosts;
/// only a compiled Wasm SIMD128 artifact qualifies its actual IC cost.
#[cfg(feature = "wasm-simd128-verify")]
pub fn verify_strict_simd128(
    items: &[VerificationItem<'_>],
    verdicts: &mut [Result<bool, Error>],
) -> Result<(), Error> {
    use curve25519_dalek::traits::Identity;
    if items.len() != verdicts.len() {
        return Err(Error::Bounds);
    }
    for (group, answers) in items.chunks(4).zip(verdicts.chunks_mut(4)) {
        let parsed: [Result<(PublicKey, CheckedSignature), Error>; 4] =
            core::array::from_fn(|lane| {
                if let Some(item) = group.get(lane) {
                    Ok((
                        PublicKey::from_bytes(item.key)?,
                        CheckedSignature::new(item.signature)?,
                    ))
                } else {
                    Err(Error::Bounds)
                }
            });
        let mut a = [Scalar::ZERO; 4];
        let mut b = [Scalar::ZERO; 4];
        let mut points = [EdwardsPoint::identity(); 4];
        for (lane, item) in group.iter().enumerate() {
            if let Ok((key, sig)) = &parsed[lane] {
                a[lane] = challenge(&sig.r_bytes, key.as_bytes(), item.message);
                b[lane] = sig.s;
                points[lane] = -key.0.to_edwards();
            }
        }
        let computed = if parsed.iter().any(Result::is_ok) {
            EdwardsPoint::vartime_double_scalar_mul_basepoint_simd128(&a, &points, &b)
        } else {
            [EdwardsPoint::identity(); 4]
        };
        for (lane, answer) in answers.iter_mut().enumerate() {
            *answer = match &parsed[lane] {
                Ok((_, sig)) => Ok(computed[lane] == sig.r_point),
                Err(error) => Err(*error),
            };
        }
    }
    Ok(())
}

/// Dense public scheduling control for 0..=500 independent strict equations.
/// Every record retains its own verdict and exact strict policy. All temporary
/// point tables and queues are constructed and dropped within this call. The
/// scheduler packs nonzero A and B jobs across the entire input set; phases
/// preserve each record's doubling/A/B ordering without combining equations.
#[cfg(feature = "wasm-simd128-verify")]
pub fn verify_strict_simd128_dense(
    items: &[VerificationItem<'_>],
    verdicts: &mut [Result<bool, Error>],
) -> Result<(), Error> {
    use curve25519_dalek::{edwards::Simd128Equation, traits::Identity};
    if items.len() != verdicts.len() || items.len() > 500 {
        return Err(Error::Bounds);
    }
    let mut equations = alloc::vec::Vec::with_capacity(items.len());
    let mut expected = alloc::vec::Vec::with_capacity(items.len());
    for (item, verdict) in items.iter().zip(verdicts.iter_mut()) {
        let parsed = (|| {
            Ok((
                PublicKey::from_bytes(item.key)?,
                CheckedSignature::new(item.signature)?,
            ))
        })();
        match parsed {
            Ok((key, sig)) => {
                equations.push(Simd128Equation {
                    a: challenge(&sig.r_bytes, key.as_bytes(), item.message),
                    point: -key.0.to_edwards(),
                    b: sig.s,
                });
                expected.push(sig.r_point);
                *verdict = Ok(false);
            }
            Err(error) => {
                equations.push(Simd128Equation {
                    a: Scalar::ZERO,
                    point: EdwardsPoint::identity(),
                    b: Scalar::ZERO,
                });
                expected.push(EdwardsPoint::identity());
                *verdict = Err(error);
            }
        }
    }
    if verdicts.iter().any(Result::is_ok) {
        let computed = EdwardsPoint::vartime_double_scalar_mul_basepoint_simd128_dense(&equations)
            .ok_or(Error::Bounds)?;
        for ((actual, expected), verdict) in computed.iter().zip(&expected).zip(verdicts) {
            if verdict.is_ok() {
                *verdict = Ok(actual == expected);
            }
        }
    }
    Ok(())
}

/// A batch prepared under the explicit prime-order policy. Keys and signatures
/// are checked once with exact subgroup tests and retained as decoded points;
/// each verify hashes every supplied message again and allocates MSM scratch.
#[cfg(feature = "batch")]
pub struct PrimeOrderBatch {
    records: alloc::vec::Vec<PrimeOrderRecord>,
}

#[cfg(feature = "batch")]
struct PrimeOrderRecord {
    key: VerifyingKey,
    signature: ed25519_dalek::Signature,
    r_point: EdwardsPoint,
    s: Scalar,
}

#[cfg(feature = "batch")]
impl PrimeOrderBatch {
    pub fn new(keys: &[[u8; 32]], signatures: &[[u8; 64]]) -> Result<Self, Error> {
        if keys.len() != signatures.len() {
            return Err(Error::Bounds);
        }
        let mut records = alloc::vec::Vec::with_capacity(keys.len());
        for (key, signature) in keys.iter().zip(signatures) {
            let key = PublicKey::from_bytes(key)?;
            let sig = CheckedSignature::new(signature)?;
            if !key.0.to_edwards().is_torsion_free_vartime()
                || !sig.r_point.is_torsion_free_vartime()
            {
                return Err(Error::NonPrimeOrder);
            }
            records.push(PrimeOrderRecord {
                key: key.0,
                signature: ed25519_dalek::Signature::from_bytes(signature),
                r_point: sig.r_point,
                s: sig.s,
            });
        }
        Ok(Self { records })
    }
    pub fn len(&self) -> usize {
        self.records.len()
    }
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }
    pub fn verify(&self, messages: &[&[u8]]) -> Result<bool, Error> {
        self.verify_with_msm(messages, None)
    }
    /// Experimental serial affine MSM; window 4..=8. Includes complete
    /// transcript/coefficient derivation and all fresh MSM preparation.
    pub fn verify_affine(&self, messages: &[&[u8]], window: usize) -> Result<bool, Error> {
        if !(4..=8).contains(&window) {
            return Err(Error::Bounds);
        }
        self.verify_with_msm(messages, Some(window))
    }
    fn verify_with_msm(&self, messages: &[&[u8]], window: Option<usize>) -> Result<bool, Error> {
        if messages.len() != self.records.len() {
            return Err(Error::Bounds);
        }
        if messages.is_empty() {
            return Ok(true);
        }
        use core::iter::once;
        use curve25519_dalek::{
            constants,
            traits::{IsIdentity, VartimeMultiscalarMul},
        };
        let hrams: alloc::vec::Vec<[u8; 64]> = self
            .records
            .iter()
            .zip(messages)
            .map(|(record, message)| {
                let mut hash = Sha512::new();
                hash.update(record.signature.r_bytes());
                hash.update(record.key.as_bytes());
                hash.update(message);
                hash.finalize().into()
            })
            .collect();
        // Shared upstream helper retains its full ordered transcript and
        // coefficient distribution; no record is coalesced or sampled away.
        let zs =
            ed25519_dalek::batch_coefficients(&hrams, self.records.iter().map(|r| &r.signature))
                .map_err(|_| Error::Bounds)?;
        let base: Scalar = self.records.iter().zip(&zs).map(|(sig, z)| sig.s * z).sum();
        let zhrams = hrams
            .iter()
            .zip(&zs)
            .map(|(h, z)| Scalar::from_bytes_mod_order_wide(h) * z);
        let scalars = once(-base).chain(zs.iter().copied()).chain(zhrams);
        let points = once(constants::ED25519_BASEPOINT_POINT)
            .chain(self.records.iter().map(|sig| sig.r_point))
            .chain(self.records.iter().map(|r| r.key.to_edwards()));
        let point = if let Some(window) = window {
            EdwardsPoint::vartime_multiscalar_mul_affine(scalars, points, window)
        } else {
            EdwardsPoint::vartime_multiscalar_mul(scalars, points)
        };
        Ok(point.is_identity())
    }
}

/// Aggregate success has the normal transcript-derived batch soundness. Any
/// aggregate failure or malformed item triggers exact checks for every record.
#[cfg(feature = "batch")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BatchReport {
    pub aggregate_accepted: bool,
    pub individual_checks: usize,
}

/// Fresh prime-order verification with complete per-record failure fallback.
/// Every record is parsed on every call. This never adopts strict singles'
/// mixed-order acceptance policy. A malformed/non-prime record receives false,
/// while all other records still receive their own exact equation check.
#[cfg(feature = "batch")]
pub fn verify_prime_order_batch_with_fallback(
    keys: &[[u8; 32]],
    messages: &[&[u8]],
    signatures: &[[u8; 64]],
    verdicts: &mut [bool],
) -> Result<BatchReport, Error> {
    if keys.len() != messages.len()
        || keys.len() != signatures.len()
        || keys.len() != verdicts.len()
    {
        return Err(Error::Bounds);
    }
    if let Ok(batch) = PrimeOrderBatch::new(keys, signatures) {
        if batch.verify(messages)? {
            verdicts.fill(true);
            return Ok(BatchReport {
                aggregate_accepted: true,
                individual_checks: 0,
            });
        }
        for ((record, message), verdict) in batch.records.iter().zip(messages).zip(verdicts) {
            let k = challenge(record.signature.r_bytes(), record.key.as_bytes(), message);
            *verdict = EdwardsPoint::vartime_double_scalar_mul_basepoint(
                &k,
                &(-record.key.to_edwards()),
                &record.s,
            ) == record.r_point;
        }
    } else {
        for (((key, signature), message), verdict) in
            keys.iter().zip(signatures).zip(messages).zip(verdicts)
        {
            *verdict = (|| {
                let key = PublicKey::from_bytes(key)?;
                let sig = CheckedSignature::new(signature)?;
                if !key.0.to_edwards().is_torsion_free_vartime()
                    || !sig.r_point.is_torsion_free_vartime()
                {
                    return Err(Error::NonPrimeOrder);
                }
                let k = challenge(&sig.r_bytes, key.as_bytes(), message);
                Ok(EdwardsPoint::vartime_double_scalar_mul_basepoint(
                    &k,
                    &(-key.0.to_edwards()),
                    &sig.s,
                ) == sig.r_point)
            })()
            .unwrap_or(false);
        }
    }
    Ok(BatchReport {
        aggregate_accepted: false,
        individual_checks: keys.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex_literal::hex;

    #[cfg(feature = "wasm-simd128-verify")]
    #[test]
    fn simd128_equations_match_independent_serial_equations_in_all_torsion_classes() {
        use curve25519_dalek::constants;
        use curve25519_dalek::traits::Identity;
        let zero = [Scalar::ZERO; 4];
        let points = [constants::ED25519_BASEPOINT_POINT; 4];
        assert_eq!(
            EdwardsPoint::vartime_double_scalar_mul_basepoint_simd128(&zero, &points, &zero),
            [EdwardsPoint::identity(); 4]
        );
        let equations = alloc::vec![curve25519_dalek::edwards::Simd128Equation{a:Scalar::ZERO,point:points[0],b:Scalar::ZERO};4];
        assert_eq!(
            EdwardsPoint::vartime_double_scalar_mul_basepoint_simd128_dense(&equations).unwrap(),
            alloc::vec![EdwardsPoint::identity();4]
        );
        for group in 0..32u64 {
            let a = core::array::from_fn(|lane| {
                Scalar::from_bytes_mod_order_wide(
                    &Sha512::digest([group.to_le_bytes(), (lane as u64).to_le_bytes()].concat())
                        .into(),
                )
            });
            let b = core::array::from_fn(|lane| {
                if lane == 0 {
                    Scalar::ZERO
                } else if lane == 1 {
                    -Scalar::ONE
                } else {
                    Scalar::from_bytes_mod_order_wide(
                        &Sha512::digest(
                            [group.to_le_bytes(), (lane as u64 + 4).to_le_bytes()].concat(),
                        )
                        .into(),
                    )
                }
            });
            let points = core::array::from_fn(|lane| {
                EdwardsPoint::mul_base(&Scalar::from(1 + group * 4 + lane as u64))
                    + constants::EIGHT_TORSION[(group as usize + lane) % 8]
            });
            let expected = core::array::from_fn(|lane| {
                EdwardsPoint::vartime_double_scalar_mul_basepoint(&a[lane], &points[lane], &b[lane])
            });
            let actual = EdwardsPoint::vartime_double_scalar_mul_basepoint_simd128(&a, &points, &b);
            assert_eq!(actual, expected, "group {group}");
            let equations: alloc::vec::Vec<_> = (0..4)
                .map(|lane| curve25519_dalek::edwards::Simd128Equation {
                    a: a[lane],
                    point: points[lane],
                    b: b[lane],
                })
                .collect();
            assert_eq!(
                EdwardsPoint::vartime_double_scalar_mul_basepoint_simd128_dense(&equations)
                    .unwrap()
                    .as_slice(),
                &expected,
                "dense group {group}"
            );
        }
    }

    #[cfg(feature = "wasm-simd128-verify")]
    #[test]
    fn simd128_dense_sparse_jobs_preserve_cross_group_record_order() {
        use alloc::vec::Vec;
        use curve25519_dalek::{constants, edwards::Simd128Equation};
        for count in [1usize, 3, 4, 5, 17, 100, 101, 500] {
            let mut equations: Vec<_> = (0..count)
                .map(|id| {
                    let digest = Sha512::digest((id as u64).to_le_bytes());
                    let a = match id % 7 {
                        0 => Scalar::ZERO,
                        1 => Scalar::ONE,
                        2 => -Scalar::ONE,
                        3 => Scalar::from(1u128 << 127),
                        _ => Scalar::from_bytes_mod_order_wide(&digest.clone().into()),
                    };
                    let b = match id % 3 {
                        0 => Scalar::ZERO,
                        1 => Scalar::from((id + 1) as u64),
                        _ => Scalar::from_bytes_mod_order_wide(&digest.into()),
                    };
                    Simd128Equation {
                        a,
                        point: EdwardsPoint::mul_base(&Scalar::from((id + 1) as u64))
                            + constants::EIGHT_TORSION[(3 * id) % 8],
                        b,
                    }
                })
                .collect();
            let mut expected: Vec<_> = equations
                .iter()
                .map(|equation| {
                    EdwardsPoint::vartime_double_scalar_mul_basepoint(
                        &equation.a,
                        &equation.point,
                        &equation.b,
                    )
                })
                .collect();
            for _ in 0..3 {
                let actual =
                    EdwardsPoint::vartime_double_scalar_mul_basepoint_simd128_dense(&equations)
                        .unwrap();
                assert_eq!(actual, expected, "count {count}");
                equations.rotate_left(1 % count);
                expected.rotate_left(1 % count);
            }
        }
    }

    #[cfg(feature = "wasm-simd128-verify")]
    #[test]
    fn simd128_fresh_cohorts_preserve_every_verdict_and_parse_error() {
        use alloc::vec::Vec;
        for count in [0usize, 1, 3, 4, 5, 8, 32, 100, 128, 500] {
            let keys: Vec<_> = (0..count)
                .map(|i| {
                    SigningKey::from_seed(
                        &Sha512::digest((i as u64).to_le_bytes())[..32]
                            .try_into()
                            .unwrap(),
                    )
                })
                .collect();
            let public: Vec<_> = keys.iter().map(SigningKey::public_key).collect();
            let messages: Vec<Vec<u8>> = (0..count)
                .map(|i| (0..256).map(|b| (b as u8).wrapping_add(i as u8)).collect())
                .collect();
            let signatures: Vec<_> = keys
                .iter()
                .zip(&messages)
                .map(|(key, msg)| key.sign(msg))
                .collect();
            for pattern in 0..3 {
                let mut messages = messages.clone();
                for (i, msg) in messages.iter_mut().enumerate() {
                    if pattern == 1 || (pattern == 2 && i % 2 == 1) {
                        msg[0] ^= 0x80;
                    }
                }
                let items: Vec<_> = (0..count)
                    .map(|i| VerificationItem {
                        key: &public[i],
                        message: &messages[i],
                        signature: &signatures[i],
                    })
                    .collect();
                let expected: Vec<_> = items
                    .iter()
                    .map(|item| verify(item.key, item.message, item.signature))
                    .collect();
                let mut actual = alloc::vec![Err(Error::Bounds);count];
                verify_strict_simd128(&items, &mut actual).unwrap();
                assert_eq!(actual, expected, "count {count}, pattern {pattern}");
                actual.fill(Err(Error::Bounds));
                verify_strict_simd128_dense(&items, &mut actual).unwrap();
                assert_eq!(actual, expected, "dense count {count}, pattern {pattern}");
            }
            if count == 100 {
                let mut public = public;
                let mut signatures = signatures;
                let saved = signatures.clone();
                for index in 0..100 {
                    signatures[index][32..].fill(0xff);
                    let items: Vec<_> = (0..100)
                        .map(|i| VerificationItem {
                            key: &public[i],
                            message: &messages[i],
                            signature: &signatures[i],
                        })
                        .collect();
                    let mut actual = alloc::vec![Err(Error::Bounds);100];
                    verify_strict_simd128(&items, &mut actual).unwrap();
                    for i in 0..100 {
                        assert_eq!(
                            actual[i],
                            if i == index {
                                Err(Error::InvalidSignature)
                            } else {
                                Ok(true)
                            },
                            "malformed record {index}, verdict {i}"
                        );
                    }
                    if index % 4 == 0 || index == 99 {
                        actual.fill(Err(Error::Bounds));
                        verify_strict_simd128_dense(&items, &mut actual).unwrap();
                        for i in 0..100 {
                            assert_eq!(
                                actual[i],
                                if i == index {
                                    Err(Error::InvalidSignature)
                                } else {
                                    Ok(true)
                                },
                                "dense malformed record {index}, verdict {i}"
                            );
                        }
                    }
                    signatures[index] = saved[index];
                }
                public[0] = [0; 32];
                public[99] = [0xff; 32];
                signatures[55][32..].fill(0xff);
                let items: Vec<_> = (0..100)
                    .map(|i| VerificationItem {
                        key: &public[i],
                        message: &messages[i],
                        signature: &signatures[i],
                    })
                    .collect();
                let expected: Vec<_> = items
                    .iter()
                    .map(|item| verify(item.key, item.message, item.signature))
                    .collect();
                let mut actual = alloc::vec![Err(Error::Bounds);100];
                verify_strict_simd128(&items, &mut actual).unwrap();
                assert_eq!(actual, expected);
                actual.fill(Err(Error::Bounds));
                verify_strict_simd128_dense(&items, &mut actual).unwrap();
                assert_eq!(actual, expected);
            }
        }
        let mut unchanged = [Ok(true)];
        assert_eq!(
            verify_strict_simd128(&[], &mut unchanged),
            Err(Error::Bounds)
        );
        assert_eq!(unchanged, [Ok(true)]);
        assert_eq!(
            verify_strict_simd128_dense(&[], &mut unchanged),
            Err(Error::Bounds)
        );
        assert_eq!(unchanged, [Ok(true)]);
        let key = SigningKey::from_seed(&[23; 32]);
        let public = key.public_key();
        let signature = key.sign(b"bound");
        let item = VerificationItem {
            key: &public,
            message: b"bound",
            signature: &signature,
        };
        let items = alloc::vec![item;501];
        let mut untouched = alloc::vec![Ok(true);501];
        assert_eq!(
            verify_strict_simd128_dense(&items, &mut untouched),
            Err(Error::Bounds)
        );
        assert!(untouched.iter().all(|v| *v == Ok(true)));
    }

    #[test]
    fn exact_halving_membership_matches_order_multiplication() {
        use curve25519_dalek::{
            constants,
            traits::{Identity, IsIdentity},
        };
        for torsion in constants::EIGHT_TORSION {
            assert_eq!(torsion.is_torsion_free_vartime(), torsion.is_identity());
        }
        for i in 1..=128u64 {
            let s = Scalar::from_bytes_mod_order_wide(&Sha512::digest(i.to_le_bytes()).into());
            let point = EdwardsPoint::mul_base(&s);
            for (j, torsion) in constants::EIGHT_TORSION.iter().enumerate() {
                let mixed = point + torsion;
                assert_eq!(
                    mixed.is_torsion_free_vartime(),
                    j == 0,
                    "point {i}, torsion {j}"
                );
                assert_eq!(mixed.is_torsion_free_vartime(), mixed.is_torsion_free());
                assert_eq!((-mixed).is_torsion_free_vartime(), j == 0);
                // Exercise projective coordinates after repeated additions.
                let shifted = mixed + constants::ED25519_BASEPOINT_POINT;
                assert_eq!(shifted.is_torsion_free_vartime(), j == 0);
            }
        }
        assert!(EdwardsPoint::identity().is_torsion_free_vartime());
    }

    #[cfg(feature = "batch")]
    #[test]
    fn affine_msm_matches_naive_and_upstream_at_actual_sizes() {
        use curve25519_dalek::{constants, traits::VartimeMultiscalarMul};
        for count in [0usize, 1, 8, 32, 201, 1001] {
            let points: alloc::vec::Vec<_> = (0..count)
                .map(|i| {
                    let p = EdwardsPoint::mul_base(&Scalar::from(1 + i as u64))
                        + constants::EIGHT_TORSION[i % 8];
                    p.compress().decompress().unwrap()
                })
                .collect();
            let scalars: alloc::vec::Vec<_> = (0..count)
                .map(|i| match i % 11 {
                    0 => Scalar::ZERO,
                    1 => -Scalar::ONE,
                    2 => Scalar::from((1u128 << 127) + 3),
                    _ => Scalar::from_bytes_mod_order_wide(
                        &Sha512::digest((i as u64).to_le_bytes()).into(),
                    ),
                })
                .collect();
            let expected: EdwardsPoint = scalars.iter().zip(&points).map(|(s, p)| s * p).sum();
            assert_eq!(
                EdwardsPoint::vartime_multiscalar_mul(&scalars, &points),
                expected
            );
            for window in 4..=8 {
                assert_eq!(
                    EdwardsPoint::vartime_multiscalar_mul_affine(&scalars, &points, window),
                    expected,
                    "count {count}, window {window}"
                );
            }
            if count == 8 {
                let projective: alloc::vec::Vec<_> = points
                    .iter()
                    .map(|p| p + constants::ED25519_BASEPOINT_POINT)
                    .collect();
                let expected = EdwardsPoint::vartime_multiscalar_mul(&scalars, &projective);
                for window in 4..=8 {
                    assert_eq!(
                        EdwardsPoint::vartime_multiscalar_mul_affine(&scalars, &projective, window),
                        expected
                    );
                }
            }
        }
    }

    #[cfg(feature = "batch")]
    #[test]
    fn fresh_batch_full_transcript_and_complete_fallback() {
        use alloc::vec::Vec;
        use curve25519_dalek::constants;
        for count in [1usize, 8, 32, 100, 128, 500] {
            let keys: Vec<_> = (0..count)
                .map(|i| {
                    SigningKey::from_seed(
                        &Sha512::digest((i as u64).to_le_bytes())[..32]
                            .try_into()
                            .unwrap(),
                    )
                })
                .collect();
            let public: Vec<_> = keys.iter().map(SigningKey::public_key).collect();
            let mut messages: Vec<Vec<u8>> = (0..count)
                .map(|i| (i as u64).to_le_bytes().to_vec())
                .collect();
            let mut signatures: Vec<_> = keys
                .iter()
                .zip(&messages)
                .map(|(key, msg)| key.sign(msg))
                .collect();
            let mut expected = alloc::vec![true; count];
            let check = |public: &[[u8; 32]],
                         signatures: &[[u8; 64]],
                         messages: &[Vec<u8>],
                         expected: &[bool]| {
                let messages: Vec<_> = messages.iter().map(Vec::as_slice).collect();
                if let Ok(batch) = PrimeOrderBatch::new(public, signatures) {
                    assert_eq!(batch.verify(&messages), Ok(expected.iter().all(|v| *v)));
                    for window in 5..=7 {
                        assert_eq!(
                            batch.verify_affine(&messages, window),
                            Ok(expected.iter().all(|v| *v))
                        );
                    }
                    let reference_keys: Vec<_> = public
                        .iter()
                        .map(|key| VerifyingKey::from_bytes(key).unwrap())
                        .collect();
                    let reference_signatures: Vec<_> = signatures
                        .iter()
                        .map(ed25519_dalek::Signature::from_bytes)
                        .collect();
                    assert_eq!(
                        batch.verify(&messages),
                        Ok(ed25519_dalek::verify_batch(
                            &messages,
                            &reference_signatures,
                            &reference_keys
                        )
                        .is_ok())
                    );
                }
                let mut verdicts: Vec<_> = expected.iter().map(|value| !value).collect();
                let report = verify_prime_order_batch_with_fallback(
                    public,
                    &messages,
                    signatures,
                    &mut verdicts,
                )
                .unwrap();
                assert_eq!(verdicts, expected);
                assert_eq!(report.aggregate_accepted, expected.iter().all(|v| *v));
                assert_eq!(
                    report.individual_checks,
                    if report.aggregate_accepted { 0 } else { count }
                );
            };
            check(&public, &signatures, &messages, &expected);
            // Every position must affect the aggregate, including the last.
            if count == 100 {
                for i in 0..count {
                    messages[i][0] ^= 0x80;
                    let refs: Vec<_> = messages.iter().map(Vec::as_slice).collect();
                    assert_eq!(
                        PrimeOrderBatch::new(&public, &signatures)
                            .unwrap()
                            .verify(&refs),
                        Ok(false),
                        "record {i}"
                    );
                    messages[i][0] ^= 0x80;
                }
            }
            // Opposite S errors cancel with unit coefficients. The complete
            // transcript must bind both changed S encodings independently.
            let saved = signatures.clone();
            let first = CheckedSignature::new(&signatures[0]).unwrap().s + Scalar::ONE;
            signatures[0][32..].copy_from_slice(first.as_bytes());
            expected[0] = false;
            if count > 1 {
                let last = CheckedSignature::new(&signatures[count - 1]).unwrap().s - Scalar::ONE;
                signatures[count - 1][32..].copy_from_slice(last.as_bytes());
                expected[count - 1] = false;
            }
            check(&public, &signatures, &messages, &expected);

            // Malformed first/last items do not erase valid neighboring rows.
            signatures = saved;
            expected.fill(true);
            signatures[0][32..].fill(0xff);
            expected[0] = false;
            check(&public, &signatures, &messages, &expected);
            if count > 1 {
                let mut public = public.clone();
                public[count - 1] = [0xff; 32];
                expected[count - 1] = false;
                if count > 2 {
                    let point = CompressedEdwardsY(public[count / 2]).decompress().unwrap()
                        + constants::EIGHT_TORSION[1];
                    public[count / 2] = point.compress().to_bytes();
                    expected[count / 2] = false;
                }
                check(&public, &signatures, &messages, &expected);
            }
        }
        assert_eq!(
            verify_prime_order_batch_with_fallback(&[], &[], &[], &mut []),
            Ok(BatchReport {
                aggregate_accepted: true,
                individual_checks: 0
            })
        );
        let mut unchanged = [true];
        assert_eq!(
            verify_prime_order_batch_with_fallback(&[], &[], &[], &mut unchanged),
            Err(Error::Bounds)
        );
        assert_eq!(unchanged, [true]);
    }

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
