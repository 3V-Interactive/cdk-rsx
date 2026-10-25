//! The benchmark service owns both its measured source and any produced map.
use cdk_rsx_collections::map::Map;
use cdk_rsx_store::module::ModuleRef;
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub(in crate::map_service) entries: Map<u64, u64>,
    pub(in crate::map_service) scratch: Option<Map<u64, u64>>,
}

#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::map_service) inner: ModuleRef<Memory>,
}

pub fn new(tx: &mut impl StoreWrite, storage: Storage) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: ModuleRef::new_in(tx, storage, |tx| {
            Ok(Memory {
                entries: Map::new(tx)?,
                scratch: None,
            })
        })?,
    })
}
