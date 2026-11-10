//! Portable AES-128 encryption with a cached, explicitly wiped key schedule.
//!
//! Enable `fixslice32` to select the pinned RustCrypto u32 implementation on
//! every target. This low-level block primitive supplies neither a mode of
//! operation nor authentication. Callers retain ownership of their buffers.

#![no_std]
#![cfg_attr(all(target_arch = "wasm64", feature = "simd128"), feature(simd_wasm64))]
#![forbid(unsafe_code)]

/// Exact implementation profile selected by the `fixslice32` feature.
pub const PROFILE_ID: &str = "rustcrypto-aes128-fixslice32-v1";

/// Number of independent AES blocks in one u32 fixsliced encryption.
pub const PARALLEL_BLOCKS: usize = 2;

// Keep the qualified profile separate from upstream's size-oriented variant
// and unexposed round primitives, while retaining the upstream file unchanged.
#[cfg(all(feature = "fixslice32", aes_compact))]
compile_error!("the fixslice32 profile does not enable the aes_compact configuration");
#[cfg(feature = "hazmat")]
compile_error!("this crate does not expose the upstream hazmat configuration");

#[cfg(feature = "fixslice32")]
type Block = cipher::generic_array::GenericArray<u8, cipher::consts::U16>;

#[cfg(feature = "fixslice32")]
#[path = "../vendor/soft/fixslice32.rs"]
#[allow(dead_code)]
mod upstream;

#[cfg(feature = "fixslice32")]
mod fixslice32;

#[cfg(feature = "fixslice32")]
pub use fixslice32::Aes128;

/// Byte-oriented SIMD128 AES-128 candidate; requires Wasm SIMD128 codegen.
#[cfg(feature = "simd128")]
mod simd128;

#[cfg(all(
    feature = "simd128",
    any(target_arch = "wasm32", target_arch = "wasm64"),
    not(target_feature = "simd128")
))]
compile_error!("the simd128 AES profile requires Wasm +simd128 code generation");

#[cfg(feature = "simd128")]
pub use simd128::{
    Aes128 as Aes128Simd, ZeroKeyAes128 as ZeroKeyAes128Simd,
    PARALLEL_BLOCKS as SIMD_PARALLEL_BLOCKS, PROFILE_ID as SIMD_PROFILE_ID,
};
