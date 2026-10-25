//! Root V2 composes child version upgrades; the library manages their progress.
use super::v1;
use crate::branches::memory::v2 as branches;
use crate::inventory::memory::v2 as inventory;
use crate::pricing::memory::v1 as pricing;
use crate::settings::memory::v1 as settings;
use cdk_rsx_store::codec::BoundedString;
use cdk_rsx_store::module::UpgradeContext;
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub(crate) inventory: inventory::MemoryHandle,
    pub(crate) branches: branches::MemoryHandle,
    pub(crate) settings: settings::MemoryHandle,
    pub(crate) pricing: pricing::MemoryHandle,
}

cdk_rsx_store::actor_memory!(Memory, from v1::Memory => upgrade);

pub(crate) fn new(
    tx: &mut impl StoreWrite,
    shop_name: BoundedString<64>,
    banner: BoundedString<80>,
) -> Result<Memory> {
    Ok(Memory {
        branches: branches::new(tx, Storage::Stable)?,
        inventory: inventory::new(tx, Storage::Retained)?,
        settings: settings::new(tx, Storage::Stable, shop_name, banner)?,
        pricing: pricing::new(tx, Storage::Stable)?,
    })
}

pub(crate) fn upgrade(cx: &mut UpgradeContext<'_>, previous: &v1::Memory) -> Result<Memory> {
    Ok(Memory {
        branches: branches::upgrade(cx, previous.branches)?,
        inventory: inventory::upgrade(cx, previous.inventory)?,
        settings: previous.settings,
        pricing: cx.create_in(Storage::Stable, |tx| pricing::new(tx, Storage::Stable))?,
    })
}
