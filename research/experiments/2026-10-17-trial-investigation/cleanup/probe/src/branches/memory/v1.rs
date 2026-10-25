use cdk_rsx_collections::blob::Blob;
use cdk_rsx_store::module::ModuleRef;
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub struct State {
    pub(in crate::branches) child: Option<crate::payload::memory::v1::MemoryHandle>,
    pub(in crate::branches) blob: Option<Blob>,
    pub(in crate::branches) revision: u64,
}

#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::branches) inner: ModuleRef<State>,
}

pub fn new(tx: &mut impl StoreWrite, storage: Storage) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: ModuleRef::new_in(tx, storage, |_| {
            Ok(State {
                child: None,
                blob: None,
                revision: 0,
            })
        })?,
    })
}
