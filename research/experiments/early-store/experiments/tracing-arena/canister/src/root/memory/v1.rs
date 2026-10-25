use cdk_rsx_store::{MemoryContract, Persistent, Result, StoreWrite};
#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub(in crate::root) lab: crate::lab::memory::v1::MemoryHandle,
}
cdk_rsx_store::actor_memory!(Memory);
pub fn new(w: &mut impl StoreWrite) -> Result<Memory> {
    Ok(Memory {
        lab: crate::lab::memory::v1::new(w)?,
    })
}
