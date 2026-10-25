//! The root owns its fields and pins the exact nested module schemas.
use crate::branches::memory::v1 as branches;
use crate::inventory::memory::v1 as inventory;
use crate::settings::memory::v1 as settings;
#[cfg(not(feature = "revision-two"))]
use cdk_rsx_store::codec::BoundedString;
use cdk_rsx_store::{MemoryContract, Persistent};
#[cfg(not(feature = "revision-two"))]
use cdk_rsx_store::{Result, Storage, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub(crate) inventory: inventory::MemoryHandle,
    pub(crate) branches: branches::MemoryHandle,
    pub(crate) settings: settings::MemoryHandle,
}

cdk_rsx_store::actor_memory!(Memory);

#[cfg(not(feature = "revision-two"))]
pub(crate) fn new(
    tx: &mut impl StoreWrite,
    shop_name: BoundedString<64>,
    banner: BoundedString<80>,
) -> Result<Memory> {
    Ok(Memory {
        branches: branches::new(tx, Storage::Stable)?,
        inventory: inventory::new(tx, Storage::Retained)?,
        settings: settings::new(tx, Storage::Stable, shop_name, banner)?,
    })
}
