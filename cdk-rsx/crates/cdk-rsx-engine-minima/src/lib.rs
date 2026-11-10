//! Fixed-width stable collections with explicit shared workspace.
//!
//! Descriptors and the block authority are retained Nyxus data. Node bytes live
//! in exclusive, absolutely aligned 64 KiB stable blocks. No native Rust value
//! or pointer is dumped into stable memory.
#![feature(allocator_ext, array_try_from_fn)]
#![deny(unsafe_op_in_unsafe_fn)]

mod fixed;
mod storage;
mod workspace;
pub use cdk_rsx_platform::memory::{MemoryError as Error, MemoryResult as Result};
pub use fixed::{Fixed, FixedBytes, FixedKey, FixedText, contract, width_contract};
pub use storage::{
    Arena, Block, BlockRef, Collection, CollectionAllocation, CollectionBlockRef, CollectionId,
    HylixMemory, Root, Storage,
};
pub use workspace::{NodeBuffer, Workspace};

pub const NODE_BYTES: usize = 4096;
pub const BLOCK_BYTES: u64 = 65_536;
pub const NODES_PER_BLOCK: u64 = BLOCK_BYTES / NODE_BYTES as u64;
pub const MINIMA_POLICY: [u8; 32] =
    cdk_rsx_source_policy::source_policy!("lib.rs", "fixed.rs", "storage.rs", "workspace.rs");
