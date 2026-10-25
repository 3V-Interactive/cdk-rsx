use super::v1;
use crate::child::memory::v2 as child;
use cdk_rsx_collections::{UpgradeCollections, map::Map};
use cdk_rsx_store::module::{ModuleRef, UpgradeContext};
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub(in crate::directory) struct State {
    pub(in crate::directory) children: Map<u64, child::MemoryHandle>,
}

#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::directory) inner: ModuleRef<State>,
}

pub fn new(tx: &mut impl StoreWrite) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: ModuleRef::new_in(tx, Storage::Retained, |tx| Ok(State { children: Map::new(tx)? }))?,
    })
}

pub fn upgrade(cx: &mut UpgradeContext<'_>, old: v1::MemoryHandle) -> Result<MemoryHandle> {
    #[cfg(feature = "bad-child-private")]
    let _ = |h: crate::child::memory::v1::MemoryHandle| h.inner;

    Ok(MemoryHandle {
        inner: cx.upgrade_module(old.inner, |cx, old| {
            #[cfg(feature = "bad-child-version")]
            return Ok(State { children: old.children });
            #[cfg(not(feature = "bad-child-version"))]
            Ok(State { children: cx.rebuild_map_with(old.children, child::upgrade)? })
        })?,
    })
}
