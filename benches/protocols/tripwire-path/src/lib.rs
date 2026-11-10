//! Minimal input preparation and selected accesses, without a scanning algorithm.
#![feature(allocator_ext)]
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]

#[cfg(all(feature = "wire", feature = "tripwire"))]
compile_error!("Select one codec feature");

pub mod model;
mod root;
#[cfg(feature = "tripwire")]
pub mod tripwire;
#[cfg(feature = "wire")]
pub mod wire;
