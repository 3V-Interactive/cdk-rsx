//! Complete branch directory contract, pinned to Inventory V2.
use crate::inventory::memory::v2 as inventory;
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

use super::v1;
use cdk_rsx_store::module::UpgradeContext;
pub fn upgrade(cx: &mut UpgradeContext<'_>, previous: v1::MemoryHandle) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: cx.upgrade_module(previous.inner, upgrade_state)?,
    })
}
fn upgrade_state(cx: &mut UpgradeContext<'_>, previous: &v1::Memory) -> Result<Memory> {
    Ok(Memory {
        inventories: cx.rebuild_map_with(previous.inventories, inventory::upgrade)?,
    })
}
