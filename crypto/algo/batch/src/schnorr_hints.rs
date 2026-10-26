//! Checked public-coordinate hints for standard BIP340 verification.
//! The signature remains x(R)||s. Hints prove the unique even lift of the
//! original public x and optional signature x(R); they never replace input
//! validation, change the signed message or enter the coefficient transcript.

use crate::{Algorithm, BatchReport, CryptoRng, Item, RngCore, Workspace};
use k256::elliptic_curve::{
    PrimeField, bigint::U256, group::Group, point::AffineCoordinates, sec1::ToEncodedPoint,
};
use k256::sha2::Digest;
use k256::{AffinePoint, ProjectivePoint, PublicKey, Scalar};

#[cfg(feature = "wasm-msm-simd")]
mod independent;
#[cfg(feature = "wasm-msm-simd")]
pub use independent::{IndependentSimdWorkspace, verify_independent};
#[cfg(feature = "wasm-msm-simd")]
pub use independent::{IndependentChunkWorkspace, verify_independent_chunk16};

#[derive(Clone, Copy)]
pub struct HintedItem<'a> {
    pub item: Item<'a>,
    /// Canonical even y(P), checked against the standard x-only public key.
    pub public_y: &'a [u8],
    /// Optional canonical even y(R), checked against the standard signature x.
    pub nonce_y: Option<&'a [u8]>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Input(crate::Error),
    PublicY(usize),
    NonceY(usize),
}

/// Equivalent checked-lift controls. DirectField avoids SEC1 carrier encoding;
/// Sec1 uses the dependency's ordinary checked uncompressed point decoder.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HintValidation {
    DirectField,
    Sec1,
}

fn checked_lift(x: &[u8; 32], y: &[u8], validation: HintValidation) -> Option<AffinePoint> {
    let y: &[u8; 32] = y.try_into().ok()?;
    match validation {
        HintValidation::DirectField => k256::public_schnorr_lift_even_with_y(x, y),
        HintValidation::Sec1 => {
            if y[31] & 1 != 0 {
                return None;
            }
            let mut encoded = [0; 65];
            encoded[0] = 4;
            encoded[1..33].copy_from_slice(x);
            encoded[33..].copy_from_slice(y);
            PublicKey::from_sec1_bytes(&encoded)
                .ok()
                .map(|p| *p.as_affine())
        }
    }
}

/// Derive a public coordinate hint for a canonical 32-byte x-only point. This
/// helper performs the ordinary square root and belongs to client/fixture
/// preparation, never a claim that hint production is free.
pub fn derive_even_y(x: &[u8]) -> Option<[u8; 32]> {
    let point = crate::lift_x(x.try_into().ok()?)?;
    let encoded = point.to_encoded_point(false);
    let y: &[u8] = encoded.y()?;
    y.try_into().ok()
}

pub(super) fn points(
    item: HintedItem<'_>,
    i: usize,
    validation: HintValidation,
    lift_nonce: bool,
) -> Result<(AffinePoint, Option<AffinePoint>), Error> {
    let public: &[u8; 32] = item.item.public_key.try_into().unwrap();
    let r: &[u8; 32] = item.item.signature[..32].try_into().unwrap();
    // The checked lift already rejects noncanonical field coordinates. Only a
    // failed lift needs the extra range comparison to retain the distinction
    // between malformed original x bytes and an invalid coordinate hint.
    let p = checked_lift(public, item.public_y, validation).ok_or_else(|| {
        if U256::from_be_slice(public) >= crate::FIELD_P {
            Error::Input(crate::Error::PublicKey(i))
        } else {
            Error::PublicY(i)
        }
    })?;
    let r_point = match item.nonce_y {
        Some(y) => Some(checked_lift(r, y, validation).ok_or_else(|| {
            if U256::from_be_slice(r) >= crate::FIELD_P {
                Error::Input(crate::Error::Signature(i))
            } else {
                Error::NonceY(i)
            }
        })?),
        None if lift_nonce => {
            Some(crate::lift_x(r).ok_or(Error::Input(crate::Error::Signature(i)))?)
        }
        None => {
            if U256::from_be_slice(r) >= crate::FIELD_P {
                return Err(Error::Input(crate::Error::Signature(i)));
            }
            None
        }
    };
    Ok((p, r_point))
}

fn prepare(
    items: &[HintedItem<'_>],
    workspace: &mut Workspace<'_>,
    algorithm: Algorithm,
    validation: HintValidation,
) -> Result<[u8; 32], Error> {
    crate::validate_items(items.len(), items.iter().map(|item| item.item)).map_err(Error::Input)?;
    let count = 2 * items.len() + 1;
    if workspace.terms.len() < count || !workspace.msm.supports(count, algorithm) {
        return Err(Error::Input(crate::Error::Workspace));
    }
    // Valid hints are uniquely fixed by their original canonical x; only the
    // complete standard input transcript determines the established weights.
    let transcript = crate::hash_transcript_items(items.len(), items.iter().map(|item| item.item));
    let challenge = crate::challenge_prefix();
    for (i, item) in items.iter().enumerate() {
        let (p, r) = points(*item, i, validation, true)?;
        crate::store_prepared_item(item.item, i, p, r.unwrap(), workspace.terms, &challenge)
            .map_err(Error::Input)?;
    }
    Ok(transcript)
}

/// Verify a complete standard BIP340 batch with freshly checked P and optional
/// R hints. P-only and P+R records may be mixed. There is no saved point cache.
pub fn verify_batch(
    items: &[HintedItem<'_>],
    workspace: &mut Workspace<'_>,
    algorithm: Algorithm,
) -> Result<bool, Error> {
    verify_batch_with_validation(items, workspace, algorithm, HintValidation::DirectField)
}

pub fn verify_batch_with_validation(
    items: &[HintedItem<'_>],
    workspace: &mut Workspace<'_>,
    algorithm: Algorithm,
    validation: HintValidation,
) -> Result<bool, Error> {
    let transcript = prepare(items, workspace, algorithm, validation)?;
    crate::aggregate(workspace, items.len(), &transcript, algorithm).map_err(Error::Input)
}

/// Same complete transcript and randomized coefficient augmentation as the
/// ordinary batch API. Every hint is checked before caller entropy is drawn.
pub fn verify_batch_randomized<R: CryptoRng + RngCore>(
    items: &[HintedItem<'_>],
    workspace: &mut Workspace<'_>,
    algorithm: Algorithm,
    rng: &mut R,
) -> Result<bool, Error> {
    let transcript = prepare(items, workspace, algorithm, HintValidation::DirectField)?;
    let mut entropy = [0; 32];
    rng.try_fill_bytes(&mut entropy)
        .map_err(|_| Error::Input(crate::Error::Randomness))?;
    let seed = crate::tagged(b"newstack/BIP340/batch-coefficients/randomized/v1")
        .chain_update(transcript)
        .chain_update(entropy)
        .finalize();
    crate::aggregate(workspace, items.len(), &seed.into(), algorithm).map_err(Error::Input)
}

/// Fresh exact single verification with no aggregate transcript or weights.
/// P-only uses the standard final parity/x equation. P+R compares against the
/// checked even nonce point and avoids the final affine conversion.
pub fn verify_single(item: HintedItem<'_>) -> Result<bool, Error> {
    verify_single_with_validation(item, HintValidation::DirectField)
}

pub fn verify_single_with_validation(
    item: HintedItem<'_>,
    validation: HintValidation,
) -> Result<bool, Error> {
    verify_single_at(item, 0, validation, None)
}

fn verify_single_at(
    item: HintedItem<'_>,
    i: usize,
    validation: HintValidation,
    challenge: Option<&k256::sha2::Sha256>,
) -> Result<bool, Error> {
    crate::validate_items(1, [item.item]).map_err(Error::Input)?;
    let (p, r_point) = points(item, i, validation, false)?;
    let r: &[u8; 32] = item.item.signature[..32].try_into().unwrap();
    let s_bytes: [u8; 32] = item.item.signature[32..].try_into().unwrap();
    let s = Option::<Scalar>::from(Scalar::from_repr(s_bytes.into()))
        .ok_or(Error::Input(crate::Error::Signature(i)))?;
    let public = item.item.public_key.try_into().unwrap();
    let e = match challenge {
        Some(prefix) => crate::challenge_with_prefix(prefix, public, r, item.item.message),
        None => crate::challenge_fresh(public, r, item.item.message),
    };
    if let Some(r_point) = r_point {
        return Ok(ProjectivePoint::verify_schnorr_equation_fresh_vartime::<10>(
            &s, &p, &e, &r_point,
        ));
    }
    let point = ProjectivePoint::lincomb_generator_vartime(&s, &p.into(), &-e);
    if bool::from(point.is_identity()) {
        return Ok(false);
    }
    let affine = point.to_affine();
    let x: [u8; 32] = affine.x().into();
    Ok(!bool::from(affine.y_is_odd()) && x == *r)
}

/// On an aggregate failure or malformed input/hint, recheck every row using the
/// exact individual equation and freshly validate its supplied hints again.
/// Acceptance is probabilistic; failed-batch verdicts are complete and exact.
pub fn verify_batch_with_fallback(
    items: &[HintedItem<'_>],
    workspace: &mut Workspace<'_>,
    algorithm: Algorithm,
    verdicts: &mut [bool],
) -> Result<BatchReport, Error> {
    if verdicts.len() < items.len() {
        return Err(Error::Input(crate::Error::Workspace));
    }
    match verify_batch(items, workspace, algorithm) {
        Ok(true) => {
            verdicts[..items.len()].fill(true);
            Ok(BatchReport {
                aggregate_accepted: true,
                aggregate_attempts: 1,
                individual_checks: 0,
                invalid: 0,
            })
        }
        Ok(false)
        | Err(
            Error::PublicY(_)
            | Error::NonceY(_)
            | Error::Input(crate::Error::PublicKey(_) | crate::Error::Signature(_)),
        ) => {
            let mut invalid = 0;
            let challenge = crate::challenge_prefix();
            for (i, item) in items.iter().enumerate() {
                verdicts[i] =
                    match verify_single_at(*item, i, HintValidation::DirectField, Some(&challenge))
                    {
                        Ok(valid) => valid,
                        Err(
                            Error::PublicY(_)
                            | Error::NonceY(_)
                            | Error::Input(crate::Error::PublicKey(_) | crate::Error::Signature(_)),
                        ) => false,
                        Err(error) => return Err(error),
                    };
                invalid += usize::from(!verdicts[i]);
            }
            Ok(BatchReport {
                aggregate_accepted: false,
                aggregate_attempts: 1,
                individual_checks: items.len(),
                invalid,
            })
        }
        Err(error) => Err(error),
    }
}

#[cfg(test)]
pub(crate) mod tests;
