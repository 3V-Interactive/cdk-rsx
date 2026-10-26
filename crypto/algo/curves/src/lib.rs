//! Allocation-free X25519 and strict pure Ed25519, with explicit prepared keys.
//!
//! The optional Ed25519 aggregate batch operation requires prime-order points
//! and allocates transcript and multiscalar scratch. It has a distinct acceptance
//! policy from strict single verification, which permits mixed-order points.
#![no_std]

#[cfg(any(feature = "batch", feature = "wasm-simd128-verify"))]
extern crate alloc;

pub mod ed25519;
pub mod x25519;

/// Backend selection is a build property, not a runtime dispatch or secret.
/// See the crate README for the four supported configuration variants.
pub const PINNED_CURVE_VERSION: &str = "curve25519-dalek 4.1.3 + prepared/batch patches";
