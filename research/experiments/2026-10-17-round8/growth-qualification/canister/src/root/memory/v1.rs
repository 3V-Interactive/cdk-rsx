use crate::probe::memory::v1 as probe;
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub(in crate::root) probe: probe::MemoryHandle,
}
cdk_rsx_store::actor_memory!(Memory);

pub fn new(tx: &mut impl StoreWrite, expected_len: Option<u64>) -> Result<Memory> {
    let storage = if cfg!(feature = "stable") {
        Storage::Stable
    } else {
        Storage::Retained
    };
    Ok(Memory {
        probe: probe::new(tx, storage, expected_len)?,
    })
}
