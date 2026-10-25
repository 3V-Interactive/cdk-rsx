use cdk_rsx_store::{MemoryContract, Persistent, Result, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub struct Memory {}

cdk_rsx_store::actor_memory!(Memory);

pub fn new(_: &mut impl StoreWrite) -> Result<Memory> {
    Ok(Memory {})
}
