//! Nyxus engine: persistent-heap allocation and the recursive data-only contract.
//! Global remains transient. This crate owns allocator lifecycle; native
//! containers are provided separately by `cdk-rsx-collections`.
#![feature(allocator_ext)]
#![cfg_attr(not(target_family = "wasm"), feature(btreemap_alloc))]
#![cfg_attr(target_arch = "wasm64", feature(simd_wasm64))]
#![deny(unsafe_op_in_unsafe_fn)]
extern crate self as cdk_rsx_engine_nyxus;
mod allocator;
mod data;
pub use allocator::{
    ALLOCATOR_FORMAT, ALLOCATOR_RECIPE_SOURCE, ArenaError, HEAP_END, HEAP_OFFSET, MARK_OFFSET,
    Nyxus, NyxusAllocator, PAGE_BYTES, allocator_layout_types, contains, initialize, reopen,
};
pub use cdk_rsx_engine_nyxus_derive::NyxusData;
pub use data::NyxusData;
include!(concat!(env!("OUT_DIR"), "/source_policy.rs"));
