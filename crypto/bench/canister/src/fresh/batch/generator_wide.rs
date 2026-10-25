//! Actual Wire requests: scratch allocation, every fresh preparation, tiling
//! and destruction execute inside the enclosing fresh verifier body timer.
use super::{Outcome, tiled};
use crate::api::FreshEcdsaItem;
use cdk_rsx_crypto_secp256k1::{self as secp, FreshEcdsaGeneratorWindow as Window};

const CAPACITY: usize = 100;

pub(in crate::fresh) fn generator_window(backend: u8) -> Window {
    match backend {
        12 => Window::Window8,
        13 => Window::Window10,
        14 => Window::Window12,
        #[cfg(feature = "generator-window14")]
        15 => Window::Window14,
        _ => unreachable!("G-window backend admission"),
    }
}

// Keep Default's large temporary arrays out of the enclosing fresh entry frame.
// Construction remains within that entry's measured body interval.
#[inline(never)]
fn boxed_workspace() -> Box<secp::GeneratorWideFreshEcdsaWorkspace<CAPACITY>> {
    Box::new(secp::GeneratorWideFreshEcdsaWorkspace::<CAPACITY>::default())
}

pub(super) fn run(items: &[FreshEcdsaItem], backend: u8, output: &mut [bool]) -> Outcome {
    let descriptors = items
        .iter()
        .map(|row| secp::FreshEcdsaItem {
            public_key: &row.public_key,
            digest: &row.digest,
            signature: &row.signature,
            inverse_hint: row.hint.as_ref().map_or(&[][..], |h| h.as_slice()),
        })
        .collect::<Vec<_>>();
    let mut workspace = boxed_workspace();
    let bytes = workspace.storage_bytes() as u64;
    let window = generator_window(backend);
    let (result, normalized, completed) = tiled::<CAPACITY>(&descriptors, output, |items, out| {
        secp::verify_fresh_packed_batch_prehash_with_hints_gwindow(
            items,
            super::super::POLICY,
            &mut workspace,
            out,
            window,
        )
    });
    drop(workspace);
    drop(descriptors);
    Outcome {
        capacity: CAPACITY as u16,
        bytes,
        normalized,
        completed,
        result,
    }
}
