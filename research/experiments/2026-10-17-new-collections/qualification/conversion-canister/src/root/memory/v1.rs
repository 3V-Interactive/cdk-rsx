use crate::catalog::memory::v1 as catalog;
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub(in crate::root) catalog: catalog::MemoryHandle,
}
cdk_rsx_store::actor_memory!(Memory);

pub fn new(tx: &mut impl StoreWrite) -> Result<Memory> {
    let storage = if cfg!(feature = "stable") {
        Storage::Stable
    } else {
        Storage::Retained
    };
    Ok(Memory {
        catalog: catalog::new(tx, storage)?,
    })
}
