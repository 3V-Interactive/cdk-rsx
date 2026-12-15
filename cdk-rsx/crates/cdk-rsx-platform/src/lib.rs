//! IC memory32/memory64 adapters over one shared 64 KiB page authority.
//! Runtime allocations remain pinned across messages and await. Wholly free
//! runtime runs return to the same pool used by retained Store extents. KEEP
//! startup validates saved authority before reclaiming quiescent runtime pages.
//! Store and runtime payloads never share ownership; stable memory is separate.

#![cfg_attr(target_arch = "wasm64", feature(simd_wasm64))]
#![deny(unsafe_op_in_unsafe_fn)]

#[cfg(all(
    target_family = "wasm",
    not(any(target_arch = "wasm32", target_arch = "wasm64"))
))]
compile_error!("cdk-rsx requires wasm32-unknown-unknown or wasm64-unknown-unknown");
#[cfg(all(target_arch = "wasm32", feature = "page-profile"))]
compile_error!("SDK page-profile instrumentation requires wasm64-unknown-unknown");

pub mod memory;
#[cfg(all(feature = "page-profile", target_family = "wasm"))]
mod page_reservation;
pub mod profile;
pub mod scratch;
pub use memory::{
    Memory, MemoryError, MemoryResult, RetainedBounds, RetainedRegion, RetainedRegionMut, VecMemory,
};
pub use profile::{ANCHOR_SIZE, ARENA_LIMIT, CONTROL_BASE, STATIC_LIMIT, WASM_PAGE};

/// Platform sources that interpret Nyxus allocator payloads.
#[cfg(feature = "source-policy")]
#[doc(hidden)]
pub const __NYXUS_ALLOCATOR_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!(
    "../Cargo.toml",
    "lib.rs",
    "profile.rs",
    "page_reservation.rs",
    "transient.rs",
    "wasm.rs",
    "runtime_heap.rs",
    "allocation.rs",
    "stable_capacity.rs",
    "memory.rs",
    "memory/error.rs",
    "memory/region.rs",
    "memory/page_pool.rs"
);

/// Platform sources that interpret Hylix stable storage.
#[cfg(feature = "source-policy")]
#[doc(hidden)]
pub const __HYLIX_STORAGE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!(
    "../Cargo.toml",
    "wasm.rs",
    "stable_capacity.rs",
    "memory.rs",
    "memory/error.rs",
    "profile.rs"
);

pub mod allocation;
pub use allocation::{WritePriority, with_allocation_priority};
#[cfg(any(target_family = "wasm", test))]
mod runtime_heap;
#[cfg(any(target_family = "wasm", test))]
mod stable_capacity;
#[doc(hidden)]
pub mod transient;
#[cfg(target_family = "wasm")]
mod wasm;
#[cfg(target_family = "wasm")]
pub use wasm::{
    PagePoolStats, RetainedMemory, RuntimeAllocator, StableMemory, runtime_owns, shared_page_stats,
};
