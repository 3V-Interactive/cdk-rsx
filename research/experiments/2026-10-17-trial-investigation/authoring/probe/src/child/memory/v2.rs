use super::v1;
use cdk_rsx_store::module::{ModuleRef, UpgradeContext};
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub(in crate::child) struct State {
    pub(in crate::child) count: u64,
    pub(in crate::child) enabled: bool,
}

#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::child) inner: ModuleRef<State>,
}

pub fn new(tx: &mut impl StoreWrite) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: ModuleRef::new_in(tx, Storage::Stable, |_| {
            Ok(State { count: 0, enabled: false })
        })?,
    })
}

pub fn upgrade(cx: &mut UpgradeContext<'_>, old: v1::MemoryHandle) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: cx.upgrade_module(old.inner, |_, old| {
            Ok(State { count: old.count, enabled: false })
        })?,
    })
}
