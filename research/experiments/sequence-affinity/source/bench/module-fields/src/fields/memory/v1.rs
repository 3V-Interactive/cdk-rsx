use cdk_rsx_store::codec::BoundedString;
use cdk_rsx_store::collections::{cell::Cell, sequence::Deque};
use cdk_rsx_store::module::ModuleRef;
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub(in crate::fields) struct State {
    pub(in crate::fields) counter: u64,
    pub(in crate::fields) neighbor: u64,
    pub(in crate::fields) label: BoundedString<64>,
    pub(in crate::fields) cell: Cell<u64>,
    pub(in crate::fields) sequence: Deque<u64>,
}

#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::fields) inner: ModuleRef<State>,
}

pub fn new(tx: &mut impl StoreWrite, storage: Storage) -> Result<MemoryHandle> {
    let handle = MemoryHandle {
        inner: ModuleRef::new_in(tx, storage, |tx| {
            let sequence = Deque::new(tx)?;
            sequence.push_back(tx, 13)?;
            let state = State {
                counter: 7,
                neighbor: 97,
                label: BoundedString::new("sentinel label")?,
                cell: Cell::new(tx, 11)?,
                sequence,
            };
            cdk_rsx_store::Codec::visit_references(&state, &mut |id| {
                assert_eq!(tx.storage(id).unwrap(), storage);
            });
            Ok(state)
        })?,
    };
    assert_eq!(handle.inner.storage(tx)?, storage);
    Ok(handle)
}
