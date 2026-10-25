use cdk_rsx_store::module::ModuleRef;
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};
#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub(in crate::app::note) value: u64,
}
#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::app::note) inner: ModuleRef<Memory>,
}
pub fn new(write: &mut impl StoreWrite, storage: Storage, value: u64) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: ModuleRef::new_in(write, storage, |_| Ok(Memory { value }))?,
    })
}
