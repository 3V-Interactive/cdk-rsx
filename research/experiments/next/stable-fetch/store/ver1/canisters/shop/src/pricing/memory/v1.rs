use cdk_rsx_store::codec::BoundedString;
use cdk_rsx_store::collections::cell::Cell;
use cdk_rsx_store::{MemoryContract, Persistent, Result, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub(in crate::pricing) struct Memory {
    pub(in crate::pricing) policy: Cell<Policy>,
}

#[derive(Persistent)]
pub(in crate::pricing) struct Policy {
    pub(in crate::pricing) currency: BoundedString<8>,
}

pub(in crate::pricing) fn new_state(tx: &mut (impl StoreWrite + ?Sized)) -> Result<Memory> {
    Ok(Memory {
        policy: Cell::new(
            tx,
            Policy {
                currency: BoundedString::new("COIN")?,
            },
        )?,
    })
}

#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::pricing) inner: cdk_rsx_store::module::ModuleRef<Memory>,
}
pub fn new(
    tx: &mut (impl StoreWrite + ?Sized),
    storage: cdk_rsx_store::Storage,
) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: cdk_rsx_store::module::ModuleRef::new_in(tx, storage, new_state)?,
    })
}
