//! IC wasm64 memory adapters. No executor, callback dispatcher, or async runtime.
//!
//! The retained profile requires the `tools/wasm-retain` final-artifact transform.
//! It reserves [0, 2 MiB) for stack/statics, [2 MiB, 16 MiB) for runtime-lived
//! transient allocations, and [16 MiB, 6 GiB) for the controlled durable arena.
//! The transient allocator is reusable and is reset only during binary startup,
//! never at message boundaries. The host must establish a safe upgrade boundary.
//! `HybridMemory<RetainedMemory, StableMemory>` pairs the arenas under one store
//! and one resource namespace. This crate provides physical access; the store
//! owns placement, paired anchors, write scopes and reclamation.

#![cfg_attr(target_arch = "wasm64", feature(simd_wasm64))]
#![deny(unsafe_op_in_unsafe_fn)]

pub const STATIC_LIMIT: usize = 2 * 1024 * 1024;
pub const ARENA_BASE: usize = 16 * 1024 * 1024;
pub const ARENA_LIMIT: usize = 6 * 1024 * 1024 * 1024;
pub const ANCHOR_SIZE: usize = 64;
pub const WASM_PAGE: usize = 65536;

#[cfg(any(target_arch = "wasm64", test))]
mod stable_capacity;
#[cfg(any(target_arch = "wasm64", test))]
mod transient;
#[cfg(target_arch = "wasm64")]
mod wasm;
#[cfg(target_arch = "wasm64")]
pub use wasm::{RetainedMemory, RuntimeAllocator, StableMemory};
