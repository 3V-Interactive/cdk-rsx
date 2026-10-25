use cdk_rsx_store::collections::{map::Map, sequence::Deque};
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite, module::ModuleRef};
#[derive(Persistent, MemoryContract)]
pub(in crate::workload) struct State {
    pub(in crate::workload) map: Map<u64, u64>,
    pub(in crate::workload) sequence: Deque<u64>,
}
#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::workload) inner: ModuleRef<State>,
}
pub fn new(tx: &mut impl StoreWrite, storage: Storage) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: ModuleRef::new_in(tx, storage, |tx| {
            Ok(State {
                map: Map::new(tx)?,
                sequence: Deque::new(tx)?,
            })
        })?,
    })
}
