//! The fresh batch-Q algorithm with phase-overlapping caller-owned row storage.
use super::{
    BatchError, FreshEcdsaArithmetic, FreshEcdsaItem, LowSPolicy, pipeline::CheckedEquation,
};
use crate::{Error, parse_public};

/// Bounded fresh-key workspace that reuses each projective-preparation row's
/// storage for its finished native table. Every call still validates and builds
/// every input anew. The pool contains only public verification data.
pub struct PackedFreshEcdsaWorkspace<const N: usize> {
    tables: k256::PackedNativeVerificationBatchWorkspace<N>,
    equations: [Option<CheckedEquation>; N],
}

impl<const N: usize> Default for PackedFreshEcdsaWorkspace<N> {
    fn default() -> Self {
        Self {
            tables: Default::default(),
            equations: [const { None }; N],
        }
    }
}

impl<const N: usize> PackedFreshEcdsaWorkspace<N> {
    /// Exact target-dependent scratch bytes, excluding raw records and outputs.
    pub const fn storage_bytes(&self) -> usize {
        core::mem::size_of::<Self>()
    }
}

/// Exact independent hinted verification with the same fresh batch-Q algorithm,
/// validation order and output contract as `verify_fresh_batch_prehash_with_hints`.
/// Only temporary row storage differs. All parsing, construction and cleanup
/// belong inside the caller's measured fresh operation.
///
/// Malformed input returns its row index before writing any verdict. False or
/// high-S-rejected equations do not skip later rows. Empty input succeeds and
/// output suffixes remain unchanged. No signing or secret arithmetic uses this
/// public-input variable-time path.
pub fn verify_fresh_packed_batch_prehash_with_hints<const N: usize>(
    items: &[FreshEcdsaItem<'_>],
    policy: LowSPolicy,
    workspace: &mut PackedFreshEcdsaWorkspace<N>,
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
            .expect("completed fresh packed factory");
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
