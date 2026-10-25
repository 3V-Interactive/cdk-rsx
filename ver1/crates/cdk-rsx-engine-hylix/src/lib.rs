//! Hylix engine: stable-memory allocation and fixed-record codecs under one Store runtime.
//!
//! The arena owns one exclusive byte provider. Collections own their algorithms
//! and persisted records; Store owns the module tree and activates the scoped
//! context. Neither decoded values nor arena handles reclaim storage on Drop.
#![deny(unsafe_op_in_unsafe_fn)]
#![feature(array_try_from_fn)]

mod arena;
mod codec;
mod context;
pub mod plain;
mod working_set;

/// Hylix allocator anchor layout, separate from application record contracts.
pub const HYLIX_FORMAT: [u8; 8] = *b"RSXBUF01";
include!(concat!(env!("OUT_DIR"), "/source_policy.rs"));
pub use arena::{Arena, Block, Storage};
pub use cdk_rsx_engine_hylix_derive::{Codec, HylixValue};
pub use cdk_rsx_platform::memory::{MemoryError as Error, MemoryResult as Result};
pub use working_set::{WorkingSetConfig, WorkingSetStats};
// Collections exposes this authoring derive. Its generated code uses the
// collection layer; the allocator itself has no collection dependency.
#[doc(hidden)]
pub use cdk_rsx_engine_hylix_derive::OwnedRecord;
pub use codec::{
    Buffer, Codec, Field, FieldwiseValue, HylixValue, decode, encode, read_value, with_encoded,
    write_value,
};
#[cfg(not(target_family = "wasm"))]
pub use context::reset_context_after_rollback;
pub use context::{
    ContextLoan, check_no_loans, context_id, using, using_read, with_storage, with_storage_read,
};
