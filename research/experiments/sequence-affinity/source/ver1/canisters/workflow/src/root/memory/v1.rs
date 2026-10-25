//! Complete V1 actor-root composition and initial allocation.
//!
//! Pin the exact child contract here. Changing the child's current alias must not
//! silently change this frozen representation.
use crate::workflows::memory::v1 as Workflow;
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub(crate) workflows: Workflow::MemoryHandle,
}

cdk_rsx_store::actor_memory!(Memory);

pub(crate) fn new(tx: &mut impl StoreWrite) -> Result<Memory> {
    Ok(Memory {
        workflows: Workflow::new(tx, Storage::Stable)?,
    })
}
