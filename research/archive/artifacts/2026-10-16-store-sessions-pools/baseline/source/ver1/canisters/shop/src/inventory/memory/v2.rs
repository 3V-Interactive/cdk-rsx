//! The child version owns its schema and how to convert the previous version.
//! Stock cells change representation; description blobs retain their identities.
use super::v1;
use cdk_rsx_store::codec::BoundedString;
use cdk_rsx_store::collections::{blob::Blob, cell::Cell, map::Map};
use cdk_rsx_store::module::UpgradeContext;
use cdk_rsx_store::{MemoryContract, Persistent, Result, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub(in crate::inventory) struct InventoryRoot {
    pub(in crate::inventory) listings: Map<u64, Listing>,
}

#[derive(Persistent)]
pub(in crate::inventory) struct Listing {
    pub(in crate::inventory) name: BoundedString<64>,
    pub(in crate::inventory) control: Cell<Stock>,
    pub(in crate::inventory) description: Blob,
    pub(in crate::inventory) featured: bool,
}

#[derive(Persistent)]
pub(in crate::inventory) struct Stock {
    pub(in crate::inventory) price: u64,
    pub(in crate::inventory) available: u32,
    pub(in crate::inventory) reserved: u32,
}

pub(in crate::inventory) fn new_state(tx: &mut impl StoreWrite) -> Result<InventoryRoot> {
    Ok(InventoryRoot {
        listings: Map::new(tx)?,
    })
}

/// The library rebuilds this map, persists progress and retires its predecessor.
/// Each stock conversion is tracked with its map entry, including rollback and cleanup.
fn upgrade_state(
    cx: &mut UpgradeContext<'_>,
    previous: &v1::InventoryRoot,
) -> Result<InventoryRoot> {
    Ok(InventoryRoot {
        listings: cx.rebuild_map_with(previous.listings, |cx, listing| {
            Ok(Listing {
                name: listing.name,
                control: cx.convert_cell(listing.control, |_, stock| {
                    Ok(Stock {
                        price: stock.price,
                        available: stock.available,
                        reserved: 0,
                    })
                })?,
                description: listing.description,
                featured: false,
            })
        })?,
    })
}

#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::inventory) inner: cdk_rsx_store::module::ModuleRef<InventoryRoot>,
}
pub fn new(tx: &mut impl StoreWrite, storage: cdk_rsx_store::Storage) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: cdk_rsx_store::module::ModuleRef::new_in(tx, storage, new_state)?,
    })
}
pub fn upgrade(cx: &mut UpgradeContext<'_>, previous: v1::MemoryHandle) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: cx.upgrade_module(previous.inner, upgrade_state)?,
    })
}
