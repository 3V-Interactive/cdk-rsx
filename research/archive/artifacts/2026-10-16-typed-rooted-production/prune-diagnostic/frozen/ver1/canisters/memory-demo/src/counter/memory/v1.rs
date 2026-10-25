//! Complete counter memory contract. Binary startup fixture versions are separate
//! from this representation version.
use cdk_rsx_store::collections::cell::Cell;
use cdk_rsx_store::{MemoryContract, Persistent, Result, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub(crate) struct Memory {
    pub value: Cell<u64>,
}

pub(crate) fn new(tx: &mut impl StoreWrite) -> Result<Memory> {
    Ok(Memory {
        value: Cell::new(tx, 7u64)?,
    })
}
