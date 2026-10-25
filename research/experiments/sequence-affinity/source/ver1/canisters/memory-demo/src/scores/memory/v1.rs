//! Complete scores memory contract. Binary startup fixture versions are separate
//! from this representation version.
use cdk_rsx_store::collections::map::Map;
use cdk_rsx_store::{MemoryContract, Persistent, Result, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub(crate) struct Memory {
    pub values: Map<u64, u64>,
}

pub(crate) fn new(tx: &mut impl StoreWrite) -> Result<Memory> {
    Ok(Memory {
        values: Map::new(tx)?,
    })
}
