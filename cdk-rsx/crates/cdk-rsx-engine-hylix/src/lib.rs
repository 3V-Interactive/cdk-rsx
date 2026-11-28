//! Hylix engine: stable-memory allocation and fixed-record codecs under one Store runtime.
//!
//! The arena owns one exclusive byte provider. Collections own their algorithms
//! and persisted records; Store owns the module tree and activates the scoped
//! context. Neither decoded values nor arena handles reclaim storage on Drop.
#![deny(unsafe_op_in_unsafe_fn)]
#![feature(array_try_from_fn, arbitrary_self_types_pointers)]

mod arena;
mod codec;
mod context;
pub mod plain;
mod working_set;

/// Hylix allocator anchor layout, separate from application record contracts.
pub const HYLIX_FORMAT: [u8; 8] = *b"RSXBUF02";
pub const HYLIX_POLICY: [u8; 32] = cdk_rsx_const_sha256::Sha256::new()
    .update(b"cdk-rsx-hylix-storage-package-policy-v1\0")
    .update(&cdk_rsx_source_policy::source_policy!(
        "../Cargo.toml",
        "lib.rs",
        "arena.rs",
        "working_set.rs",
        "plain.rs",
        "codec.rs",
        "context.rs",
        "context/hot.rs"
    ))
    .update(&cdk_rsx_engine_hylix_derive::__package_policy!())
    .update(&cdk_rsx_platform::__HYLIX_STORAGE_POLICY)
    .finalize();
pub use arena::{Arena, Block, Storage};
pub use cdk_rsx_engine_hylix_derive::{Codec, HylixValue};
pub use cdk_rsx_platform::memory::{MemoryError as Error, MemoryResult as Result};
#[doc(hidden)]
pub use cdk_rsx_source_policy::declaration_policy;
pub use codec::{
    Buffer, Codec, Field, FieldwiseValue, HylixValue, decode, encode, read_value, with_encoded,
    write_value,
};
#[doc(hidden)]
pub use codec::{CodecCarrier, Interpretation};
#[cfg(not(target_family = "wasm"))]
pub use context::reset_context_after_rollback;
pub use context::{
    ContextLoan, check_no_loans, context_id, using, using_read, with_storage, with_storage_read,
};
pub use working_set::{WorkingSetConfig, WorkingSetStats};
