//! Complete V1 actor-root composition and initial allocation.
//!
//! Pin the exact child contract here. Changing the child's current alias must not
//! silently change this frozen representation.
use crate::world::memory::v1 as World;
use cdk_rsx_store::{MemoryContract, Persistent, Result, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub(crate) world: World::MemoryHandle,
}

cdk_rsx_store::actor_memory!(Memory);

pub(crate) fn new(tx: &mut impl StoreWrite) -> Result<Memory> {
    Ok(Memory {
        world: World::new(tx, cdk_rsx_store::Storage::Retained)?,
    })
}
