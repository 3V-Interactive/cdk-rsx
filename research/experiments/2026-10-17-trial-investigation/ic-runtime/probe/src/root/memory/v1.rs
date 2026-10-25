use cdk_rsx_store::{Persistent, MemoryContract, Result, StoreWrite, Storage};
use crate::sample::memory::v1 as sample;
#[derive(Persistent, MemoryContract)]
pub struct Memory { pub(in crate::root) retained: sample::MemoryHandle, pub(in crate::root) stable: sample::MemoryHandle }
cdk_rsx_store::actor_memory!(Memory);
pub fn new(tx: &mut impl StoreWrite) -> Result<Memory> {
    Ok(Memory { retained: sample::new(tx, Storage::Retained)?, stable: sample::new(tx, Storage::Stable)? })
}
