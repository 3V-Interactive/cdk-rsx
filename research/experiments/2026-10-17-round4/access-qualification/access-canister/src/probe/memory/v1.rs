use crate::child::memory::v1 as child;
use cdk_rsx_collections::Cell;
use cdk_rsx_store::module::ModuleRef;
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub(in crate::probe) struct Memory {
    pub(in crate::probe) a: u64,
    pub(in crate::probe) b: u64,
    pub(in crate::probe) c: u64,
    pub(in crate::probe) value: Cell<u64>,
    pub(in crate::probe) child: child::MemoryHandle,
}

#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::probe) inner: ModuleRef<Memory>,
}

pub fn new(tx: &mut impl StoreWrite, storage: Storage) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: ModuleRef::new_in(tx, storage, |tx| {
            Ok(Memory {
                a: 11,
                b: 22,
                c: 33,
                value: Cell::new(tx, 44)?,
                child: child::new(tx, storage)?,
            })
        })?,
    })
}
