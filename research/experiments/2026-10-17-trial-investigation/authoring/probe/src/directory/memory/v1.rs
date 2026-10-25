use crate::child::memory::v1 as child;
use cdk_rsx_collections::map::Map;
use cdk_rsx_store::module::ModuleRef;
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub(in crate::directory) struct State {
    pub(in crate::directory) children: Map<u64, child::MemoryHandle>,
}

#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::directory) inner: ModuleRef<State>,
}

pub fn new(tx: &mut impl StoreWrite) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: ModuleRef::new_in(tx, Storage::Retained, |tx| Ok(State { children: Map::new(tx)? }))?,
    })
}
