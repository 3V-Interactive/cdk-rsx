use crate::workload::memory::v1 as workload;
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};
#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub(in crate::root) workload: workload::MemoryHandle,
}
cdk_rsx_store::actor_memory!(Memory);
pub fn new(tx: &mut impl StoreWrite) -> Result<Memory> {
    let storage = if cfg!(feature = "stable") {
        Storage::Stable
    } else {
        Storage::Retained
    };
    Ok(Memory {
        workload: workload::new(tx, storage)?,
    })
}
