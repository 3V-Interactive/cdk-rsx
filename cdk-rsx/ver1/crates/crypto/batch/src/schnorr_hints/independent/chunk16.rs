//! Bounded dense chunks of exact independent Schnorr equations.
use super::{Error, HintedItem, PublicSchnorrSimdEquation, equation, verify_single};
use k256::{ProjectivePoint, PublicSchnorrChunkWorkspace};

/// Caller-owned scratch for up to sixteen admitted independent records at a
/// time. This has no whole-batch key factory and no prior-call preparation.
pub struct IndependentChunkWorkspace {
    kernel: PublicSchnorrChunkWorkspace,
    equations: [PublicSchnorrSimdEquation; 16],
}

impl Default for IndependentChunkWorkspace {
    fn default() -> Self {
        Self {
            kernel: Default::default(),
            equations: [PublicSchnorrSimdEquation::EMPTY; 16],
        }
    }
}

impl IndependentChunkWorkspace {
    /// Exact owned target-dependent scratch, excluding borrowed input/output
    /// buffers and transient SIMD frames. Count construction/drop in fresh calls.
    pub const fn storage_bytes(&self) -> usize {
        core::mem::size_of::<Self>()
    }
}

/// Verify every record independently with the same admission, errors and full
/// exact acceptance as verify_single. At most sixteen checked P+R rows share a
/// fresh factory and dense SIMD scheduling. P-only rows and the final1..3
/// admitted rows use the scalar verifier; every malformed row gets its exact
/// row-local error and never stops later checks. No aggregate is attempted.
///
/// Batch-size/output-capacity errors are atomic; output suffixes are untouched.
/// Hosts should keep N1 on verify_single and construct this larger scratch in a
/// separate frame only when selecting the bounded chunk path for a bulk call.
pub fn verify_independent_chunk16(
    items: &[HintedItem<'_>],
    workspace: &mut IndependentChunkWorkspace,
    output: &mut [Result<bool, Error>],
) -> Result<(), Error> {
    if items.is_empty() || items.len() > crate::MAX_BATCH {
        return Err(Error::Input(crate::Error::BatchSize));
    }
    if output.len() < items.len() {
        return Err(Error::Input(crate::Error::Workspace));
    }
    let mut indices = [0; 16];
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
                if count == 16 {
                    let mut results = [false; 16];
                    assert!(
                        workspace
                            .kernel
                            .verify_fresh_g12(&workspace.equations, &mut results),
                        "sixteen admitted equations and output slots"
                    );
                    for lane in 0..16 {
                        output[indices[lane]] = Ok(results[lane]);
                    }
                    count = 0;
                }
            }
        }
    }
    let bulk = count & !3;
    if bulk != 0 {
        let mut results = [false; 16];
        assert!(
            workspace
                .kernel
                .verify_fresh_g12(&workspace.equations[..bulk], &mut results),
            "bounded admitted equation/output prefix"
        );
        for lane in 0..bulk {
            output[indices[lane]] = Ok(results[lane]);
        }
    }
    for lane in bulk..count {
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
mod repeated_key_tests;
#[cfg(test)]
mod tests;
