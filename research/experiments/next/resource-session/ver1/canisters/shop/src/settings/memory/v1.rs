//! Settings own their schema; the actor root holds a typed handle to this record.
//!
//! Once deployed, keep this contract frozen and add a new version for schema changes.
use cdk_rsx_store::Persistent;
use cdk_rsx_store::codec::BoundedString;

#[derive(Persistent, cdk_rsx_store::MemoryContract)]
pub(in crate::settings) struct SettingsRoot {
    pub(in crate::settings) name: BoundedString<64>,
    pub(in crate::settings) banner: BoundedString<80>,
}

#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::settings) inner: cdk_rsx_store::module::ModuleRef<SettingsRoot>,
}
pub fn new(
    tx: &mut impl cdk_rsx_store::StoreWrite,
    storage: cdk_rsx_store::Storage,
    name: BoundedString<64>,
    banner: BoundedString<80>,
) -> cdk_rsx_store::Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: cdk_rsx_store::module::ModuleRef::new_in(tx, storage, |_| {
            Ok(SettingsRoot { name, banner })
        })?,
    })
}
