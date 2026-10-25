#![cfg_attr(target_arch = "wasm64", feature(simd_wasm64))]
mod typed;
#[cfg(target_arch = "wasm64")]
mod wasm;
