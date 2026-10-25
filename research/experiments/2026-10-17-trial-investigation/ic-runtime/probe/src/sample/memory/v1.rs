use cdk_rsx_store::{Persistent, MemoryContract, Result, StoreWrite, Storage, module::ModuleRef};
use cdk_rsx_collections::{map::Map, blob::Blob};
#[derive(Persistent, MemoryContract)]
pub(in crate::sample) struct State {
    pub(in crate::sample) scalar: u64,
    pub(in crate::sample) entries: Map<u64,u64>,
    pub(in crate::sample) active: Option<Blob>,
    pub(in crate::sample) alias: Option<Blob>,
}
#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle { pub(in crate::sample) inner: ModuleRef<State> }
pub fn new(tx: &mut impl StoreWrite, storage: Storage) -> Result<MemoryHandle> {
    Ok(MemoryHandle { inner: ModuleRef::new_in(tx, storage, |tx| Ok(State { scalar: 0, entries: Map::new(tx)?, active: None, alias: None }))? })
}
