use crate::app::catalog::memory::v1 as catalog;
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};
#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub(in crate::app::root) catalog: catalog::MemoryHandle,
}
cdk_rsx_store::actor_memory!(Memory);
pub fn new(write: &mut impl StoreWrite, storage: Storage) -> Result<Memory> {
    Ok(Memory {
        catalog: catalog::new(write, storage)?,
    })
}
