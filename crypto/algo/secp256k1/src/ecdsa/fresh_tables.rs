//! Fresh in-call public-key preparation, exact hinted equations and fixed scratch.
use super::{BatchError, LowSPolicy, pipeline::CheckedEquation};
use crate::{Error, parse_public};

/// One incoming ordinary compact ECDSA record. Public keys are strict SEC1
/// compressed33 or uncompressed65; the signature and inverse hint stay r||s and w.
#[derive(Clone, Copy)]
pub struct FreshEcdsaItem<'a> {
    pub public_key: &'a [u8],
    pub digest: &'a [u8],
    pub signature: &'a [u8],
    pub inverse_hint: &'a [u8],
}

/// Distinct same-format public-verification arithmetic candidates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FreshEcdsaArithmetic {
    Native,
    Jacobian,
    JacobianWindow8,
}

/// Caller-owned bounded scratch. Reusing its allocation never reuses a key's
/// validation/preparation: every invocation starts a fresh table factory run.
pub struct FreshEcdsaWorkspace<const N: usize> {
    tables: k256::NativeVerificationBatchWorkspace<N>,
    equations: [Option<CheckedEquation>; N],
}

impl<const N: usize> Default for FreshEcdsaWorkspace<N> {
    fn default() -> Self {
        Self {
            tables: Default::default(),
            equations: [const { None }; N],
        }
    }
}

impl<const N: usize> FreshEcdsaWorkspace<N> {
    /// Exact target-dependent scratch bytes excluding the caller's raw records
    /// and verdict buffer. Includes projectives, prefixes and newly built tables.
    pub const fn storage_bytes(&self) -> usize {
        core::mem::size_of::<Self>()
    }
}

/// Verify independent ordinary ECDSA equations with client-supplied inverse hints
/// and unknown keys supplied in this call. Every key is parsed and every hint is
/// checked on every invocation; no prior-call key/proof/result cache is consulted.
///
/// After validation, all Q tables share one coordinate-field inversion. Q itself
/// was already affine, so 7*N nontrivial Zs yield all 8*N odd points. This does
/// not combine signature equations or weaken acceptance probabilistically.
/// Malformed input returns its row index before writing any verdict. A false
/// equation does not skip other equations. Empty input succeeds; output suffix
/// is unchanged. All secret signing/scalar arithmetic is unchanged.
pub fn verify_fresh_batch_prehash_with_hints<const N: usize>(
    items: &[FreshEcdsaItem<'_>],
    policy: LowSPolicy,
    workspace: &mut FreshEcdsaWorkspace<N>,
    output: &mut [bool],
    arithmetic: FreshEcdsaArithmetic,
) -> Result<(), BatchError> {
    workspace.tables.begin();
    if items.len() > N || output.len() < items.len() {
        return Err(BatchError {
            index: items.len(),
            error: Error::BatchCapacity,
        });
    }
    for (index, item) in items.iter().enumerate() {
        let key = parse_public(item.public_key).map_err(|error| BatchError { index, error })?;
        workspace.equations[index] =
            CheckedEquation::decode(item.digest, item.signature, item.inverse_hint, policy)
                .map_err(|error| BatchError { index, error })?;
        assert!(
            workspace.tables.push_public_key(&key),
            "prechecked workspace capacity"
        );
    }
    workspace.tables.finish();
    for (index, output) in output[..items.len()].iter_mut().enumerate() {
        let Some(equation) = &workspace.equations[index] else {
            *output = false;
            continue;
        };
        let table = workspace
            .tables
            .table(index)
            .expect("completed fresh factory");
        *output = match arithmetic {
            FreshEcdsaArithmetic::Native => table
                .lincomb_generator_vartime(&equation.u1, &equation.u2)
                .x_matches_scalar_vartime(&equation.r),
            FreshEcdsaArithmetic::Jacobian => table.lincomb_generator_x_matches_jacobian_vartime(
                &equation.u1,
                &equation.u2,
                &equation.r,
            ),
            FreshEcdsaArithmetic::JacobianWindow8 => table
                .lincomb_generator_x_matches_jacobian_window8_vartime(
                    &equation.u1,
                    &equation.u2,
                    &equation.r,
                ),
        };
    }
    Ok(())
}

#[cfg(test)]
mod tests;
