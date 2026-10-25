use cdk_rsx_store::{MemoryContract, Persistent, Result, StoreWrite};
#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub(in crate::root) catalog: crate::catalog::memory::v1::MemoryHandle,
}
cdk_rsx_store::actor_memory!(Memory);
pub fn new(write: &mut impl StoreWrite, stable: bool, kind: u8) -> Result<Memory> {
    Ok(Memory {
        catalog: crate::catalog::memory::v1::new(write, stable, kind)?,
    })
}
