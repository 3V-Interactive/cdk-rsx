use cdk_rsx_collections::Map;
use cdk_rsx_store::{module::ModuleRef, MemoryContract, Persistent, Result, Storage, StoreWrite};
pub(in crate::catalog) type Scalar = u64;
pub(in crate::catalog) type Payload = [u8; 2048];
#[derive(Persistent, MemoryContract)]
pub(in crate::catalog) struct Memory {
    pub(in crate::catalog) items: Map<u64, Scalar>,
    pub(in crate::catalog) changed: Map<u64, Payload>,
    pub(in crate::catalog) kept: Map<u64, [u8; 2048]>,
}
#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle { pub(in crate::catalog) inner: ModuleRef<Memory> }
pub fn new(tx: &mut impl StoreWrite, storage: Storage) -> Result<MemoryHandle> {
    Ok(MemoryHandle { inner: ModuleRef::new_in(tx, storage, |tx| Ok(Memory {
        items: Map::new(tx)?, changed: Map::new(tx)?, kept: Map::new(tx)?,
    }))? })
}
pub(in crate::catalog) fn payload(key: u64) -> Payload { crate::catalog::bytes(key) }
pub(in crate::catalog) fn check_payload(key: u64, v: &Payload) -> bool { *v == payload(key) }
