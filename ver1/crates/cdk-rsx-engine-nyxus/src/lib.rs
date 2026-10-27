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
pub const ALLOCATOR_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!(
    "../Cargo.toml",
    "lib.rs",
    "allocator.rs",
    "data.rs",
    "../../cdk-rsx-engine-nyxus-derive/Cargo.toml",
    "../../cdk-rsx-engine-nyxus-derive/src/lib.rs",
    "../../cdk-rsx-platform/Cargo.toml",
    "../../cdk-rsx-platform/src/lib.rs",
    "../../cdk-rsx-platform/src/profile.rs",
    "../../cdk-rsx-platform/src/page_reservation.rs",
    "../../cdk-rsx-platform/src/transient.rs",
    "../../cdk-rsx-platform/src/wasm.rs",
    "../../cdk-rsx-platform/src/runtime_heap.rs",
    "../../cdk-rsx-platform/src/allocation.rs",
    "../../cdk-rsx-platform/src/stable_capacity.rs",
    "../../cdk-rsx-platform/src/memory.rs",
    "../../cdk-rsx-platform/src/memory/error.rs",
    "../../cdk-rsx-platform/src/memory/region.rs",
    "../../cdk-rsx-platform/src/memory/page_pool.rs"
);
