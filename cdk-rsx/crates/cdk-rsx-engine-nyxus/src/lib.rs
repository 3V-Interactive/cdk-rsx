//! Nyxus engine: persistent-heap allocation and the recursive data-only contract.
//! Global remains transient. This crate owns allocator lifecycle; native
//! containers are provided separately by `cdk-rsx-collections`.
#![feature(allocator_ext, arbitrary_self_types_pointers)]
#![cfg_attr(not(target_family = "wasm"), feature(btreemap_alloc))]
#![cfg_attr(target_arch = "wasm64", feature(simd_wasm64))]
#![deny(unsafe_op_in_unsafe_fn)]
extern crate self as cdk_rsx_engine_nyxus;
mod allocator;
mod data;
pub use allocator::{
    ALLOCATOR_FORMAT, ALLOCATOR_RECIPE_SOURCE, ArenaError, HEAP_END, HEAP_OFFSET, MARK_OFFSET,
    Nyxus, PAGE_BYTES, allocator_layout_types, contains, initialize, reopen,
};
pub use cdk_rsx_engine_nyxus_derive::NyxusData;
#[doc(hidden)]
pub use cdk_rsx_source_policy::declaration_policy;
#[doc(hidden)]
pub use data::Interpretation;
pub use data::NyxusData;
pub const ALLOCATOR_POLICY: [u8; 32] = cdk_rsx_const_sha256::Sha256::new()
    .update(b"cdk-rsx-nyxus-allocator-package-policy-v1\0")
    .update(&cdk_rsx_source_policy::source_policy!(
        "../Cargo.toml",
        "lib.rs",
        "allocator.rs",
        "data.rs"
    ))
    .update(&cdk_rsx_engine_nyxus_derive::__package_policy!())
    .update(&cdk_rsx_platform::__NYXUS_ALLOCATOR_POLICY)
    .finalize();
