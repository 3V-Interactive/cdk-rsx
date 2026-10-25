use cdk_rsx_collections::{Map, Set};
use cdk_rsx_store::{
    MemoryContract, Persistent, Result, Storage, StoreWrite, codec::BoundedBytes, module::ModuleRef,
};

#[derive(Persistent, MemoryContract)]
pub(in crate::catalog) struct Memory {
    pub(in crate::catalog) scalar: Map<u64, u64>,
    pub(in crate::catalog) payload: Map<u64, BoundedBytes<4096>>,
    pub(in crate::catalog) left: Set<u64>,
    pub(in crate::catalog) right: Set<u64>,
    pub(in crate::catalog) scalar_result: Option<Map<u64, u64>>,
    pub(in crate::catalog) payload_result: Option<Map<u64, BoundedBytes<4096>>>,
    pub(in crate::catalog) set_copy: Option<Set<u64>>,
    pub(in crate::catalog) set_union: Option<Set<u64>>,
    pub(in crate::catalog) set_intersection: Option<Set<u64>>,
    pub(in crate::catalog) set_difference: Option<Set<u64>>,
}

#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::catalog) inner: ModuleRef<Memory>,
}

pub fn new(write: &mut impl StoreWrite, placement: Storage) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: ModuleRef::new_in(write, placement, |write| {
            Ok(Memory {
                scalar: Map::new(write)?,
                payload: Map::new(write)?,
                left: Set::new(write)?,
                right: Set::new(write)?,
                scalar_result: None,
                payload_result: None,
                set_copy: None,
                set_union: None,
                set_intersection: None,
                set_difference: None,
            })
        })?,
    })
}
