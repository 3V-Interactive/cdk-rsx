//! Persistent allocation, typed object storage, ownership and modular upgrades.
extern crate self as cdk_rsx_store;

pub mod binding;
pub mod codec;
pub mod error;
pub mod identity;
pub mod memory;
pub mod module;
pub mod object;
pub mod storage;
pub mod profile;
pub mod profile_memory;

#[cfg(feature = "derive")]
pub use cdk_rsx_store_derive::{Bindings, MemoryContract, Persistent, upgrade_plan};
pub use codec::{Codec, FixedCodec, MemoryContract, Record, Schema};
pub use error::{Error, Result};
pub use identity::{ResourceId, StoreId};
pub use memory::{HybridMemory, Memory, Storage, VecMemory};
pub use storage::{BlockId, OwnerId, ResourceMeta, Store, StoreRead, StoreWrite};

#[cfg(test)]
#[path = "../tests/support/mod.rs"]
mod test_host;
