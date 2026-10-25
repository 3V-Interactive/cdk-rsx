use super::v1;
use cdk_rsx_store::{MemoryContract, Persistent, Result, StoreWrite, module::UpgradeContext};
#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub(in crate::root) catalog: crate::catalog::memory::v2::MemoryHandle,
}
cdk_rsx_store::actor_memory!(Memory,from v1::Memory=>upgrade);
pub fn new(write: &mut impl StoreWrite, stable: bool, kind: u8) -> Result<Memory> {
    Ok(Memory {
        catalog: crate::catalog::memory::v2::new(write, stable, kind)?,
    })
}
fn upgrade(cx: &mut UpgradeContext<'_>, old: &v1::Memory) -> Result<Memory> {
    Ok(Memory {
        catalog: crate::catalog::upgrade(cx, old.catalog)?,
    })
}
