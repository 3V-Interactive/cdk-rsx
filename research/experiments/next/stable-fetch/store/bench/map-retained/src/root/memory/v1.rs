use cdk_rsx_store::collections::map::Map;
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub entries: Map<u64, u64>,
}
cdk_rsx_store::actor_memory!(Memory);

pub fn new(tx: &mut impl StoreWrite) -> Result<Memory> {
    Ok(Memory {
        entries: cdk_rsx_store::storage::with_storage(tx, Storage::Retained, Map::new)?,
    })
}
