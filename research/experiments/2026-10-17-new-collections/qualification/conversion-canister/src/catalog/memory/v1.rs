use cdk_rsx_collections::{HashMap, Map, RadixMap};
use cdk_rsx_store::module::ModuleRef;
use cdk_rsx_store::{Codec, MemoryContract, Persistent, Result, Storage, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub(in crate::catalog) struct Memory {
    pub(in crate::catalog) hash: HashMap<u64, Value>,
    pub(in crate::catalog) ordered: Map<u64, Value>,
    pub(in crate::catalog) radix: RadixMap<Value, 4096>,
}

#[derive(Persistent)]
pub(in crate::catalog) struct Value {
    pub(in crate::catalog) value: u64,
}
// The derived codec exposes an object ABI with variable canonical framing.
const _: () = {
    assert!(Value::FIXED_SIZE.is_none());
    assert!(matches!(Value::OBJECT_SIZE, Some(8)));
    assert!(matches!(Value::REFERENCE_DEPTH, Some(0)));
};

impl Value {
    pub(in crate::catalog) fn new(value: u64) -> Self {
        Self { value }
    }
    pub(in crate::catalog) fn tag(&self) -> u64 {
        0
    }
}

#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::catalog) inner: ModuleRef<Memory>,
}

pub fn new(tx: &mut impl StoreWrite, storage: Storage) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: ModuleRef::new_in(tx, storage, |tx| {
            Ok(Memory {
                hash: HashMap::new(tx)?,
                ordered: Map::new(tx)?,
                radix: RadixMap::new(tx)?,
            })
        })?,
    })
}
