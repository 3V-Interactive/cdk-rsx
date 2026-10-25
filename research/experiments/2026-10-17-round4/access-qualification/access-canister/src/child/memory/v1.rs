use cdk_rsx_collections::Cell;
use cdk_rsx_store::module::ModuleRef;
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub(in crate::child) struct Memory {
    pub(in crate::child) a: u64,
    pub(in crate::child) b: u64,
    pub(in crate::child) c: u64,
    pub(in crate::child) value: Cell<u64>,
}

#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::child) inner: ModuleRef<Memory>,
}

pub fn new(tx: &mut impl StoreWrite, storage: Storage) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: ModuleRef::new_in(tx, storage, |tx| {
            Ok(Memory {
                a: 101,
                b: 102,
                c: 103,
                value: Cell::new(tx, 104)?,
            })
        })?,
    })
}
