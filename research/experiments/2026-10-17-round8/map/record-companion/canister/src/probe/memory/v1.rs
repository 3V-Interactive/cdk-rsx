use cdk_rsx_collections::{map::Map, nodes::NodeStore};
use cdk_rsx_store::module::ModuleRef;
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};

#[derive(Persistent)]
pub struct Record8 {
    pub(in crate::probe) value: u64,
}

#[derive(Persistent)]
pub struct Record16 {
    pub(in crate::probe) value: u64,
    pub(in crate::probe) extra: u64,
}

const _: () = {
    use cdk_rsx_store::Codec;
    assert!(matches!(Record8::OBJECT_SIZE, Some(8)));
    assert!(matches!(Record16::OBJECT_SIZE, Some(16)));
    assert!(Record8::FIXED_SIZE.is_none());
    assert!(Record16::FIXED_SIZE.is_none());
};

#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub(in crate::probe) map8: Map<u64, Record8>,
    pub(in crate::probe) map16: Map<u64, Record16>,
    pub(in crate::probe) nodes8: NodeStore<Record8>,
    pub(in crate::probe) nodes16: NodeStore<Record16>,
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
                map8: Map::new(tx)?,
                map16: Map::new(tx)?,
                nodes8: NodeStore::new(tx)?,
                nodes16: NodeStore::new(tx)?,
            })
        })?,
    })
}
