use super::v1;
use crate::catalog::memory::v2 as catalog;
use cdk_rsx_store::module::UpgradeContext;
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub(in crate::root) catalog: catalog::MemoryHandle,
}
cdk_rsx_store::actor_memory!(Memory, from v1::Memory => upgrade);

pub fn new(tx: &mut impl StoreWrite) -> Result<Memory> {
    let storage = if cfg!(feature = "stable") {
        Storage::Stable
    } else {
        Storage::Retained
    };
    Ok(Memory {
        catalog: catalog::new(tx, storage)?,
    })
}

fn upgrade(cx: &mut UpgradeContext<'_>, previous: &v1::Memory) -> Result<Memory> {
    Ok(Memory {
        catalog: catalog::upgrade(cx, previous.catalog)?,
    })
}
