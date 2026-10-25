use cdk_rsx_collections::blob::Blob;
use cdk_rsx_store::module::ModuleRef;
use cdk_rsx_store::{MemoryContract, Persistent, Result, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub struct State {
    pub(in crate::payload) blob: Blob,
}

#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::payload) inner: ModuleRef<State>,
}

pub fn new(tx: &mut impl StoreWrite, bytes: &[u8]) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: ModuleRef::new(tx, |tx| {
            Ok(State {
                blob: Blob::new(tx, bytes)?,
            })
        })?,
    })
}
