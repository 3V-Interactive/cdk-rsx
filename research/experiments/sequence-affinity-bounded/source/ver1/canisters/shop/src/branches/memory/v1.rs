//! Complete branch directory contract, pinned to Inventory V1.
use crate::inventory::memory::v1 as inventory;
use cdk_rsx_store::collections::map::Map;
use cdk_rsx_store::module::ModuleRef;
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub(in crate::branches) struct Memory {
    pub(in crate::branches) inventories: Map<u64, inventory::MemoryHandle>,
}
#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::branches) inner: ModuleRef<Memory>,
}
pub fn new(tx: &mut (impl StoreWrite + ?Sized), storage: Storage) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: ModuleRef::new_in(tx, storage, |tx| {
            Ok(Memory {
                inventories: Map::new(tx)?,
            })
        })?,
    })
}
