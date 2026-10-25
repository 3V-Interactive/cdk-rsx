//! Complete V1 representation; freeze this contract once published.
use cdk_rsx_store::collections::map::Map;
use cdk_rsx_store::{MemoryContract, Persistent, Result, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub(in crate::root) players: Map<u64, u32>,
}

cdk_rsx_store::actor_memory!(Memory);

/// Construct an empty root during installation, under its module's authority.
pub fn new(tx: &mut impl StoreWrite) -> Result<Memory> {
    Ok(Memory {
        players: Map::new(tx)?,
    })
}
