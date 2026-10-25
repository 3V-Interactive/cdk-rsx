use crate::child::memory::v1 as child;
use cdk_rsx_store::codec::BoundedBytes;
use cdk_rsx_store::module::ModuleRef;
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};

#[derive(Persistent)]
pub(in crate::records) struct ChildPair {
    pub(in crate::records) first: child::MemoryHandle,
    pub(in crate::records) second: child::MemoryHandle,
}

#[derive(Persistent, MemoryContract)]
pub(in crate::records) struct State {
    pub(in crate::records) counter: u64,
    pub(in crate::records) neighbor: u64,
    pub(in crate::records) payload: BoundedBytes<8192>,
    pub(in crate::records) primary: ChildPair,
    pub(in crate::records) first: child::MemoryHandle,
    pub(in crate::records) second: child::MemoryHandle,
}

#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::records) inner: ModuleRef<State>,
}

pub fn new(tx: &mut impl StoreWrite, storage: Storage) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: ModuleRef::new_in(tx, storage, |tx| {
            let first = child::new(tx, storage, 11)?;
            let second = child::new(tx, storage, 23)?;
            let payload: Vec<u8> = (0..8192).map(|i| ((i * 17 + 3) % 251) as u8).collect();
            Ok(State {
                counter: 7,
                neighbor: 97,
                payload: BoundedBytes::new(payload)?,
                primary: ChildPair {
                    first,
                    second: first,
                },
                first,
                second,
            })
        })?,
    })
}
