//! Fresh Q-window candidates with fixed G8, existing public Jacobian formulas,
//! checked client inverse hints and one field inversion per bounded cohort.
use super::{BatchError, FreshEcdsaItem, LowSPolicy, pipeline::CheckedEquation};
use crate::{Error, parse_public};

pub struct FreshEcdsaQWindowWorkspace<
    const N: usize,
    const W: usize,
    const O: usize,
    const T: usize,
> {
    tables: k256::FreshQWindowBatchWorkspace<N, W, O, T>,
    equations: [Option<CheckedEquation>; N],
}
pub type FreshEcdsaQ3Workspace<const N: usize> = FreshEcdsaQWindowWorkspace<N, 3, 2, 1>;
pub type FreshEcdsaQ4Workspace<const N: usize> = FreshEcdsaQWindowWorkspace<N, 4, 4, 3>;
pub type FreshEcdsaQ5Workspace<const N: usize> = FreshEcdsaQWindowWorkspace<N, 5, 8, 7>;
pub type FreshEcdsaQ6Workspace<const N: usize> = FreshEcdsaQWindowWorkspace<N, 6, 16, 15>;

impl<const N: usize, const W: usize, const O: usize, const T: usize> Default
    for FreshEcdsaQWindowWorkspace<N, W, O, T>
{
    fn default() -> Self {
        Self {
            tables: Default::default(),
            equations: [const { None }; N],
        }
    }
}
impl<const N: usize, const W: usize, const O: usize, const T: usize>
    FreshEcdsaQWindowWorkspace<N, W, O, T>
{
    /// Exact caller-owned scratch including fresh projective/native Q rows,
    /// prefix products and checked equations. Excludes raw inputs and outputs.
    pub const fn storage_bytes(&self) -> usize {
        core::mem::size_of::<Self>()
    }
}

/// Exact independent verification, rebuilding every supplied key inside this
/// invocation. Q width is a workspace type choice; G remains fixed at eight.
/// Ordinary r||s and canonical nonzero w retain s*w=1 and explicit low-S policy.
///
/// Malformed input returns its first row index without any verdict writes.
/// Empty input succeeds and output suffixes are untouched. False equations do
/// not stop later equations. Allocation reuse never reuses validated keys,
/// table points, signatures or verdicts. Only public verification uses this path.
pub fn verify_fresh_qwindow_batch_prehash_with_hints<
    const N: usize,
    const W: usize,
    const O: usize,
    const T: usize,
>(
    items: &[FreshEcdsaItem<'_>],
    policy: LowSPolicy,
    workspace: &mut FreshEcdsaQWindowWorkspace<N, W, O, T>,
    output: &mut [bool],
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
        assert!(workspace.tables.push_public_key(&key), "checked capacity");
    }
    workspace.tables.finish();
    for (index, output) in output[..items.len()].iter_mut().enumerate() {
        let Some(equation) = &workspace.equations[index] else {
            *output = false;
            continue;
        };
        *output = workspace
            .tables
            .table(index)
            .expect("completed fresh Q factory")
            .lincomb_generator_x_matches_vartime(&equation.u1, &equation.u2, &equation.r);
    }
    Ok(())
}

#[cfg(all(target_arch = "wasm64", not(debug_assertions)))]
const _: () = {
    assert!(core::mem::size_of::<FreshEcdsaQ3Workspace<100>>() == 48456);
    assert!(core::mem::size_of::<FreshEcdsaQ4Workspace<100>>() == 90056);
    assert!(core::mem::size_of::<FreshEcdsaQ5Workspace<100>>() == 173256);
    assert!(core::mem::size_of::<FreshEcdsaQ6Workspace<100>>() == 339656);
};

#[cfg(test)]
mod tests;
