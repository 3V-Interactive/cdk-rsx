//! Batch preparation is call-local and fully included in the caller's timer.
use crate::api::FreshEcdsaItem;
use cdk_rsx_crypto_secp256k1::{
    self as secp, BatchError, FreshEcdsaArithmetic, FreshEcdsaWorkspace, PackedFreshEcdsaWorkspace,
};
mod generator_wide;
pub(super) use generator_wide::generator_window;
pub(super) mod qwindow;
pub(super) mod simd4;

pub(super) struct Outcome {
    pub capacity: u16,
    pub bytes: u64,
    pub normalized: u16,
    pub completed: u16,
    pub result: Result<(), BatchError>,
}

pub(super) fn run(items: &[FreshEcdsaItem], backend: u8, output: &mut [bool]) -> Outcome {
    if backend >= 20 {
        return simd4::run(items, backend, output);
    }
    if backend >= 16 {
        return qwindow::run(items, backend, output);
    }
    if (12..=15).contains(&backend) {
        return generator_wide::run(items, backend, output);
    }
    // Exact primary/companion capacities through100. Larger diagnostics reuse
    // the100-row allocation across tiles and report its real capacity.
    match items.len() {
        0..=1 => run_in::<1>(items, backend, output),
        2..=8 => run_in::<8>(items, backend, output),
        9..=32 => run_in::<32>(items, backend, output),
        33..=100 => run_in::<100>(items, backend, output),
        // Do not materialize a >100-row Default on the 1MiB Wasm stack.
        // One fresh caller workspace handles every tile; primary100 is one
        // tile/inversion,500 is five fully validated100-row tiles/inversions.
        _ => run_in::<100>(items, backend, output),
    }
}

// Default can materialize large temporary arrays. Keep each typed constructor
// in its own frame rather than reserving several workspaces in the caller.
// These calls still execute inside the fresh verifier's body timer.
#[inline(never)]
fn boxed_packed_workspace<const N: usize>() -> Box<PackedFreshEcdsaWorkspace<N>> {
    Box::new(PackedFreshEcdsaWorkspace::<N>::default())
}

#[inline(never)]
fn boxed_workspace<const N: usize>() -> Box<FreshEcdsaWorkspace<N>> {
    Box::new(FreshEcdsaWorkspace::<N>::default())
}

#[inline(never)]
fn run_in<const N: usize>(items: &[FreshEcdsaItem], backend: u8, output: &mut [bool]) -> Outcome {
    let descriptors = items
        .iter()
        .map(|row| secp::FreshEcdsaItem {
            public_key: row.public_key.as_slice(),
            digest: row.digest.as_slice(),
            signature: row.signature.as_slice(),
            inverse_hint: row.hint.as_ref().map_or(&[][..], |value| value.as_slice()),
        })
        .collect::<Vec<_>>();
    let arithmetic = match (backend - 6) % 3 {
        0 => FreshEcdsaArithmetic::Native,
        1 => FreshEcdsaArithmetic::Jacobian,
        _ => FreshEcdsaArithmetic::JacobianWindow8,
    };
    let (bytes, (result, normalized, completed)) = if backend >= 9 {
        let mut workspace = boxed_packed_workspace::<N>();
        let bytes = workspace.storage_bytes() as u64;
        let result = tiled::<N>(&descriptors, output, |items, output| {
            secp::verify_fresh_packed_batch_prehash_with_hints(
                items,
                super::POLICY,
                &mut workspace,
                output,
                arithmetic,
            )
        });
        drop(workspace);
        (bytes, result)
    } else {
        let mut workspace = boxed_workspace::<N>();
        let bytes = workspace.storage_bytes() as u64;
        let result = tiled::<N>(&descriptors, output, |items, output| {
            secp::verify_fresh_batch_prehash_with_hints(
                items,
                super::POLICY,
                &mut workspace,
                output,
                arithmetic,
            )
        });
        drop(workspace);
        (bytes, result)
    };
    drop(descriptors);
    Outcome {
        capacity: N as u16,
        bytes,
        normalized,
        completed,
        result,
    }
}

fn tiled<'a, const N: usize>(
    items: &[secp::FreshEcdsaItem<'a>],
    output: &mut [bool],
    mut invoke: impl FnMut(&[secp::FreshEcdsaItem<'a>], &mut [bool]) -> Result<(), BatchError>,
) -> (Result<(), BatchError>, u16, u16) {
    let mut normalized = 0;
    let mut completed = 0;
    for (tile, (items, output)) in items.chunks(N).zip(output.chunks_mut(N)).enumerate() {
        if let Err(mut error) = invoke(items, output) {
            error.index += tile * N;
            return (Err(error), normalized, completed);
        }
        normalized += items.len() as u16;
        completed += 1;
    }
    (Ok(()), normalized, completed)
}
