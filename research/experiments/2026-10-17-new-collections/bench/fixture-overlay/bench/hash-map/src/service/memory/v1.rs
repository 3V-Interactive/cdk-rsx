//! One module-owned collection, attached through its opaque handle.
use cdk_rsx_collections::HashMap;
use cdk_rsx_store::module::ModuleRef;
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub(in crate::service) struct Memory {
    pub(in crate::service) data: HashMap<u64, u64>,
    pub(in crate::service) scratch: Option<HashMap<u64, u64>>,
}

#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::service) inner: ModuleRef<Memory>,
}

pub fn new(tx: &mut impl StoreWrite, storage: Storage, _size: u64) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: ModuleRef::new_in(tx, storage, |tx| {
            let data = HashMap::new(tx)?;
            assert_eq!(tx.storage(data.id())?, storage);
            Ok(Memory {
                data,
                scratch: None,
            })
        })?,
    })
}
