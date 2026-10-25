use super::v1;
use cdk_rsx_collections::{HashMap, Map, RadixMap, UpgradeCollections};
use cdk_rsx_store::module::{ModuleRef, UpgradeContext};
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
    pub(in crate::catalog) tagged: u64,
}
// The derived codec exposes an object ABI with variable canonical framing.
const _: () = {
    assert!(Value::FIXED_SIZE.is_none());
    assert!(matches!(Value::OBJECT_SIZE, Some(16)));
    assert!(matches!(Value::REFERENCE_DEPTH, Some(0)));
};

impl Value {
    pub(in crate::catalog) fn new(value: u64) -> Self {
        Self {
            value,
            tagged: value + 1000,
        }
    }
    pub(in crate::catalog) fn tag(&self) -> u64 {
        self.tagged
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

pub fn upgrade(cx: &mut UpgradeContext<'_>, previous: v1::MemoryHandle) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: cx.upgrade_module(previous.inner, upgrade_state)?,
    })
}

fn upgrade_state(cx: &mut UpgradeContext<'_>, previous: &v1::Memory) -> Result<Memory> {
    Ok(Memory {
        hash: cx.rebuild_hash_map(previous.hash, |old| Ok(Value::new(old.value)))?,
        ordered: cx.rebuild_map(previous.ordered, |old| Ok(Value::new(old.value)))?,
        radix: cx.rebuild_radix_map(previous.radix, |old| Ok(Value::new(old.value)))?,
    })
}
