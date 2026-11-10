//! Experimental raw-input X25519 in groups of four independent ladders.
//!
//! On Wasm32/64 this uses existing SIMD128 exact widening products, mask swaps
//! and fixed carry schedules. Native builds emulate the same lane equations
//! for correctness tests; they are not native SIMD performance measurements.
//! Both modes include clamping and per-output all-zero rejection in each call.
//! The caller must erase private input and shared-output buffers when finished.

pub use curve25519_dalek::montgomery::simd128::{Inversion, Scratch, scratch_len};

/// Computes every independent ordinary X25519 output; validity is per record.
/// `scratch.len()` must be `scratch_len(private.len(), inversion)` and the other
/// slices must match `private.len()`. PerFour needs no heap workspace; Global
/// needs one row per four inputs. Length errors leave all buffers untouched. Successful
/// calls clear owned secret-derived scratch; dropping scratch clears it again.
pub fn agree_independent(
    private: &[[u8; 32]],
    peers: &[[u8; 32]],
    output: &mut [[u8; 32]],
    valid: &mut [bool],
    scratch: &mut [Scratch],
    inversion: Inversion,
) -> Result<(), super::Error> {
    curve25519_dalek::montgomery::simd128::agree_independent(
        private, peers, output, valid, scratch, inversion,
    )
    .map_err(|_| super::Error::Bounds)
}

/// One raw local secret with many peer encodings. No prepared secret or peer
/// context from an earlier call is used. Buffer rules match `agree_independent`.
pub fn agree_one_local(
    private: &[u8; 32],
    peers: &[[u8; 32]],
    output: &mut [[u8; 32]],
    valid: &mut [bool],
    scratch: &mut [Scratch],
    inversion: Inversion,
) -> Result<(), super::Error> {
    curve25519_dalek::montgomery::simd128::agree_one_local(
        private, peers, output, valid, scratch, inversion,
    )
    .map_err(|_| super::Error::Bounds)
}
