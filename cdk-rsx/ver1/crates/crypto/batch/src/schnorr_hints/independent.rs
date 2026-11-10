//! Exact independent Schnorr equations; four public records share SIMD work.
use super::{Error, HintValidation, HintedItem, points, verify_single};
use k256::elliptic_curve::PrimeField;
use k256::{ProjectivePoint, PublicSchnorrSimdEquation, PublicSchnorrSimdWorkspace, Scalar};

mod chunk16;
pub use chunk16::{IndependentChunkWorkspace, verify_independent_chunk16};

/// Small caller-owned fresh scratch for four independent equations at a time.
/// There is no whole-batch table factory or retained public-key/result cache.
pub struct IndependentSimdWorkspace {
    kernel: PublicSchnorrSimdWorkspace,
    equations: [PublicSchnorrSimdEquation; 4],
}

impl Default for IndependentSimdWorkspace {
    fn default() -> Self {
        Self {
            kernel: Default::default(),
            equations: [PublicSchnorrSimdEquation::EMPTY; 4],
        }
    }
}

impl IndependentSimdWorkspace {
    /// Exact owned scratch bytes, excluding borrowed inputs/output and transient
    /// SIMD frames. Fresh endpoint timing must include construction and drop.
    pub const fn storage_bytes(&self) -> usize {
        core::mem::size_of::<Self>()
    }
}

// Keep the same shape -> P/R hint -> s -> challenge admission order as
// verify_single_at. Errors retain that independent API's row-local index zero.
fn equation(item: HintedItem<'_>) -> Result<PublicSchnorrSimdEquation, Error> {
    crate::validate_items(1, [item.item]).map_err(Error::Input)?;
    let (public, nonce) = points(item, 0, HintValidation::DirectField, false)?;
    let r = item.item.signature[..32].try_into().unwrap();
    let bytes: [u8; 32] = item.item.signature[32..].try_into().unwrap();
    let s = Option::<Scalar>::from(Scalar::from_repr(bytes.into()))
        .ok_or(Error::Input(crate::Error::Signature(0)))?;
    let challenge = crate::challenge_fresh(
        item.item.public_key.try_into().unwrap(),
        r,
        item.item.message,
    );
    Ok(PublicSchnorrSimdEquation {
        public,
        s,
        challenge,
        nonce: nonce.expect("caller requires a checked R hint"),
    })
}

/// Verify every input independently with the same exact standard acceptance and
/// per-row errors as verify_single. Checked P+R records fill groups of four;
/// remaining1..3 records use the existing scalar G8 helper. P-only records keep
/// the existing scalar verifier. All supplied hints are freshly checked even
/// when another row is malformed or false. No aggregate equation is attempted.
///
/// Capacity/batch-size errors leave outputs untouched; per-row admission errors
/// are stored alongside every other result, with row-local index zero. Output
/// suffixes remain untouched. Construction/drop of scratch belongs inside a
/// complete fresh-call measurement, and N1 callers can use verify_single directly.
pub fn verify_independent(
    items: &[HintedItem<'_>],
    workspace: &mut IndependentSimdWorkspace,
    output: &mut [Result<bool, Error>],
) -> Result<(), Error> {
    if items.is_empty() || items.len() > crate::MAX_BATCH {
        return Err(Error::Input(crate::Error::BatchSize));
    }
    if output.len() < items.len() {
        return Err(Error::Input(crate::Error::Workspace));
    }
    let mut indices = [0; 4];
    let mut count = 0;
    for (index, item) in items.iter().enumerate() {
        if item.nonce_y.is_none() {
            output[index] = verify_single(*item);
            continue;
        }
        match equation(*item) {
            Err(error) => output[index] = Err(error),
            Ok(equation) => {
                indices[count] = index;
                workspace.equations[count] = equation;
                count += 1;
                if count == 4 {
                    let results = workspace.kernel.verify_fresh_g12(&workspace.equations);
                    for lane in 0..4 {
                        output[indices[lane]] = Ok(results[lane]);
                    }
                    count = 0;
                }
            }
        }
    }
    for lane in 0..count {
        let equation = &workspace.equations[lane];
        output[indices[lane]] = Ok(ProjectivePoint::verify_schnorr_equation_fresh_vartime::<8>(
            &equation.s,
            &equation.public,
            &equation.challenge,
            &equation.nonce,
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
