use cdk_rsx_store::{MemoryContract, Persistent, Result, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub(in crate::root) sequences: crate::sequences::memory::v1::MemoryHandle,
}
cdk_rsx_store::actor_memory!(Memory);

pub fn new(tx: &mut impl StoreWrite, stable: bool, capacity: u64) -> Result<Memory> {
    Ok(Memory {
        sequences: crate::sequences::new(tx, stable, capacity)?,
    })
}
