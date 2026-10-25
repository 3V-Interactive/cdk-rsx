//! Fresh packed-Q preparation with a selectable public G-only fixed window.
use super::{
    BatchError, FreshEcdsaItem, LowSPolicy, NativePreparedEcdsaPublicKey, pipeline::CheckedEquation,
};
use crate::{Error, parse_public};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FreshEcdsaGeneratorWindow {
    Window8,
    Window10,
    Window12,
    #[cfg(feature = "generator-window14")]
    Window14,
}

impl FreshEcdsaGeneratorWindow {
    pub const fn width(self) -> usize {
        match self {
            Self::Window8 => 8,
            Self::Window10 => 10,
            Self::Window12 => 12,
            #[cfg(feature = "generator-window14")]
            Self::Window14 => 14,
        }
    }
}

#[inline]
fn verify_equation(
    table: &k256::NativeVerificationTable,
    eq: &CheckedEquation,
    window: FreshEcdsaGeneratorWindow,
) -> bool {
    match window {
        FreshEcdsaGeneratorWindow::Window8 => table
            .lincomb_generator_x_matches_jacobian_generator_wide_vartime::<8>(
                &eq.u1, &eq.u2, &eq.r,
            ),
        FreshEcdsaGeneratorWindow::Window10 => table
            .lincomb_generator_x_matches_jacobian_generator_wide_vartime::<10>(
                &eq.u1, &eq.u2, &eq.r,
            ),
        FreshEcdsaGeneratorWindow::Window12 => table
            .lincomb_generator_x_matches_jacobian_generator_wide_vartime::<12>(
                &eq.u1, &eq.u2, &eq.r,
            ),
        #[cfg(feature = "generator-window14")]
        FreshEcdsaGeneratorWindow::Window14 => table
            .lincomb_generator_x_matches_jacobian_generator_wide_vartime::<14>(
                &eq.u1, &eq.u2, &eq.r,
            ),
    }
}

impl NativePreparedEcdsaPublicKey {
    /// Checked ordinary equation using the selected public G window. A fresh
    /// caller may construct this key locally for an exact per-row fallback.
    pub fn verify_prehash_with_hint_generator_window(
        &self,
        digest: &[u8],
        signature: &[u8],
        hint: &[u8],
        policy: LowSPolicy,
        window: FreshEcdsaGeneratorWindow,
    ) -> Result<bool, Error> {
        let Some(eq) = CheckedEquation::decode(digest, signature, hint, policy)? else {
            return Ok(false);
        };
        Ok(verify_equation(&self.0, &eq, window))
    }
}

/// Same fresh packed Q factory and checked equations as the existing packed
/// workspace. A retained allocation never retains validated keys across calls.
pub struct GeneratorWideFreshEcdsaWorkspace<const N: usize> {
    tables: k256::PackedNativeVerificationBatchWorkspace<N>,
    equations: [Option<CheckedEquation>; N],
}

impl<const N: usize> Default for GeneratorWideFreshEcdsaWorkspace<N> {
    fn default() -> Self {
        Self {
            tables: Default::default(),
            equations: [const { None }; N],
        }
    }
}

impl<const N: usize> GeneratorWideFreshEcdsaWorkspace<N> {
    pub const fn storage_bytes(&self) -> usize {
        core::mem::size_of::<Self>()
    }
}

/// Fresh exact ordinary ECDSA equations with client inverse hints. All SEC1
/// decoding, scalar/range/inverse/low-S checks and every Q table construction
/// occur in this call. Q remains width five and shares one field inversion.
/// Only the immutable public generator table/recoding width changes.
///
/// Malformed input returns its index before writing verdicts. Empty input
/// succeeds, output suffixes are preserved, and false equations skip no rows.
pub fn verify_fresh_packed_batch_prehash_with_hints_gwindow<const N: usize>(
    items: &[FreshEcdsaItem<'_>],
    policy: LowSPolicy,
    workspace: &mut GeneratorWideFreshEcdsaWorkspace<N>,
    output: &mut [bool],
    window: FreshEcdsaGeneratorWindow,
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
            "prechecked capacity"
        );
    }
    workspace.tables.finish();
    for (index, output) in output[..items.len()].iter_mut().enumerate() {
        let Some(eq) = &workspace.equations[index] else {
            *output = false;
            continue;
        };
        let table = workspace
            .tables
            .table(index)
            .expect("completed current-call Q table");
        *output = verify_equation(table, eq, window);
    }
    Ok(())
}

#[cfg(test)]
mod tests;
