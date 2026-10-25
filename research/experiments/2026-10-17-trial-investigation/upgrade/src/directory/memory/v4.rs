use crate::document::memory::v4 as document;
use cdk_rsx_collections::map::Map;
use cdk_rsx_store::{MemoryContract, Persistent};

#[derive(Persistent, MemoryContract)]
pub struct State {
    pub catalog: Map<u64, document::MemoryHandle>,
    pub folder: Map<u64, document::MemoryHandle>,
}

use cdk_rsx_collections::UpgradeCollections;
use cdk_rsx_store::{Result, module::UpgradeContext};
pub fn upgrade(cx: &mut UpgradeContext<'_>, old: &super::v3::State) -> Result<State> {
    Ok(State {
        catalog: cx.rebuild_map_with(old.catalog, document::upgrade)?,
        folder: cx.rebuild_map_with(old.folder, document::upgrade)?,
    })
}
