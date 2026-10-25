use super::v1;
use cdk_rsx_collections::{Map, UpgradeCollections};
use cdk_rsx_store::{module::{ModuleRef, UpgradeContext}, MemoryContract, Persistent, Result, Storage, StoreWrite};
pub(in crate::catalog) type Scalar = u128;
pub(in crate::catalog) type Payload = (u64, [u8; 2048]);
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
pub fn upgrade(cx: &mut UpgradeContext<'_>, old: v1::MemoryHandle) -> Result<MemoryHandle> {
    Ok(MemoryHandle { inner: cx.upgrade_module(old.inner, |cx, old| Ok(Memory {
        items: cx.rebuild_map(old.items, |v| Ok(u128::from(v)))?,
        changed: cx.rebuild_map(old.changed, |v| {
            let key = u64::from_le_bytes(v[..8].try_into().unwrap());
            let mut bytes = v;
            for byte in &mut bytes { *byte ^= 0xa5; }
            Ok((key * 17 + 3, bytes))
        })?,
        // Same typed collection identity: adoption, no reinsertion.
        kept: old.kept,
    }))? })
}
pub(in crate::catalog) fn payload(key: u64) -> Payload {
    let mut b = crate::catalog::bytes(key);
    for byte in &mut b { *byte ^= 0xa5; }
    (key * 17 + 3, b)
}
pub(in crate::catalog) fn check_payload(key: u64, v: &Payload) -> bool { *v == payload(key) }
