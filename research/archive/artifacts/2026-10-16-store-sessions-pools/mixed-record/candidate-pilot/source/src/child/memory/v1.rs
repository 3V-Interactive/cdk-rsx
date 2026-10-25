use cdk_rsx_store::module::ModuleRef;
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub(in crate::child) struct State {
    pub(in crate::child) marker: u64,
}

#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::child) inner: ModuleRef<State>,
}

pub fn new(tx: &mut impl StoreWrite, storage: Storage, marker: u64) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: ModuleRef::new_in(tx, storage, |_| Ok(State { marker }))?,
    })
}
