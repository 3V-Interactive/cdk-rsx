//! Fresh independent ECDSA equations using real four-lane SIMD field arithmetic.
use super::{BatchError, FreshEcdsaItem, LowSPolicy, pipeline::CheckedEquation};
use crate::{Error, parse_public};
pub use k256::PublicSimd4Schedule as FreshEcdsaSimdSchedule;

/// Caller-owned bounded public scratch. Every call rebuilds all key tables,
/// checks every inverse hint and resets all SIMD digits/accumulators.
pub struct Simd4FreshEcdsaWorkspace<const N: usize> {
    tables: k256::PackedNativeVerificationBatchWorkspace<N>,
    equations: [Option<k256::PublicSimd4Equation>; N],
    simd: k256::PublicSimd4Workspace<N>,
}
impl<const N: usize> Default for Simd4FreshEcdsaWorkspace<N> {
    fn default() -> Self {
        Self {
            tables: Default::default(),
            equations: [None; N],
            simd: Default::default(),
        }
    }
}
impl<const N: usize> Simd4FreshEcdsaWorkspace<N> {
    /// Exact target-dependent scratch bytes. Raw inputs/descriptors/outputs and
    /// transient SIMD field/point frames are outside this owned object.
    pub const fn storage_bytes(&self) -> usize {
        core::mem::size_of::<Self>()
    }
}
/// Verify independent ordinary ECDSA equations after fresh strict SEC1 parsing,
/// canonical/nonzero r/s/w admission, s*w=1 and explicit low-S policy. No prior
/// validated key, signature or result is reused. Q tables share one field
/// inversion within this call; static public G12 constants are immutable.
///
/// All malformed-input errors are atomic and indexed before verdict writes.
/// False/high-S-rejected rows skip no later row. Empty input succeeds and output
/// suffixes are untouched. The caller must include workspace construction and
/// drop in the interval when measuring a complete fresh call.
pub fn verify_fresh_simd4_batch_prehash_with_hints<const N: usize>(
    items: &[FreshEcdsaItem<'_>],
    policy: LowSPolicy,
    workspace: &mut Simd4FreshEcdsaWorkspace<N>,
    output: &mut [bool],
    schedule: FreshEcdsaSimdSchedule,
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
                .map_err(|error| BatchError { index, error })?
                .map(|eq| k256::PublicSimd4Equation {
                    k: eq.u1,
                    l: eq.u2,
                    r: eq.r,
                });
        assert!(
            workspace.tables.push_public_key(&key),
            "prechecked workspace capacity"
        );
    }
    workspace.tables.finish();
    if items.is_empty() {
        return Ok(());
    }
    let first = workspace
        .tables
        .table(0)
        .expect("finished current-call native table");
    let mut tables = [first; N];
    for (index, slot) in tables[..items.len()].iter_mut().enumerate() {
        *slot = workspace
            .tables
            .table(index)
            .expect("finished current-call native table");
    }
    assert!(
        workspace.simd.verify_with_g12(
            &tables[..items.len()],
            &workspace.equations[..items.len()],
            output,
            schedule
        ),
        "prechecked equation/output capacity"
    );
    Ok(())
}
#[cfg(test)]
mod tests;
