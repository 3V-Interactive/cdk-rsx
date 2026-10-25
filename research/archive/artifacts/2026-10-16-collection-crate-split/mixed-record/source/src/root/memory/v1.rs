use crate::records::memory::v1 as records;
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub(in crate::root) records: records::MemoryHandle,
}
cdk_rsx_store::actor_memory!(Memory);

pub fn new(tx: &mut impl StoreWrite) -> Result<Memory> {
    let storage = if cfg!(feature = "stable") {
        Storage::Stable
    } else {
        Storage::Retained
    };
    Ok(Memory {
        records: records::new(tx, storage)?,
    })
}
