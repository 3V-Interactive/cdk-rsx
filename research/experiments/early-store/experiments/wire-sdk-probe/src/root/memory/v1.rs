use cdk_rsx_store::{MemoryContract, Persistent, Result, StoreWrite};
#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub(in crate::root) marker: u64,
}
cdk_rsx_store::actor_memory!(Memory);
pub fn new(_: &mut impl StoreWrite, marker: u64) -> Result<Memory> {
    Ok(Memory { marker })
}
