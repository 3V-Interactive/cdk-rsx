use cdk_rsx_store::{MemoryContract, Persistent, Result, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub(in crate::root) state: crate::state::memory::v1::MemoryHandle,
}
cdk_rsx_store::actor_memory!(Memory);

pub fn new(tx: &mut impl StoreWrite, stable: bool) -> Result<Memory> {
    Ok(Memory {
        state: crate::state::new(tx, stable)?,
    })
}
