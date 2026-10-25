//! Inventory's complete V1 persisted contract.
//!
//! Once deployed, keep this contract frozen and add a new version for schema changes.
use cdk_rsx_store::codec::BoundedString;
use cdk_rsx_store::collections::{blob::Blob, cell::Cell, map::Map};
use cdk_rsx_store::{MemoryContract, Persistent};
#[cfg(not(feature = "revision-two"))]
use cdk_rsx_store::{Result, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub(in crate::inventory) struct InventoryRoot {
    pub(in crate::inventory) listings: Map<u64, Listing>,
}

#[derive(Persistent)]
pub(in crate::inventory) struct Listing {
    pub(in crate::inventory) name: BoundedString<64>,
    pub(in crate::inventory) control: Cell<Stock>,
    pub(in crate::inventory) description: Blob,
}

#[derive(Persistent)]
pub(in crate::inventory) struct Stock {
    pub(in crate::inventory) price: u64,
    pub(in crate::inventory) available: u32,
}

#[cfg(not(feature = "revision-two"))]
pub(in crate::inventory) fn new_state(tx: &mut impl StoreWrite) -> Result<InventoryRoot> {
    Ok(InventoryRoot {
        listings: Map::new(tx)?,
    })
}

#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::inventory) inner: cdk_rsx_store::module::ModuleRef<InventoryRoot>,
}
#[cfg(not(feature = "revision-two"))]
pub fn new(tx: &mut impl StoreWrite, storage: cdk_rsx_store::Storage) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: cdk_rsx_store::module::ModuleRef::new_in(tx, storage, new_state)?,
    })
}
