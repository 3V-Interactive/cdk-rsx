use crate::app::note::memory::v1 as note;
use cdk_rsx_collections::{BloomFilter, HashMap, HashSet, RadixMap};
use cdk_rsx_store::module::ModuleRef;
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite};
#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub(in crate::app::catalog) notes: HashMap<u64, note::MemoryHandle>,
    pub(in crate::app::catalog) paths: RadixMap<note::MemoryHandle, 128>,
    pub(in crate::app::catalog) pinned: HashSet<u64>,
    pub(in crate::app::catalog) seen: BloomFilter<u64>,
}
#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::app::catalog) inner: ModuleRef<Memory>,
}
pub fn new(write: &mut impl StoreWrite, storage: Storage) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: ModuleRef::new_in(write, storage, |write| {
            Ok(Memory {
                notes: HashMap::new(write)?,
                paths: RadixMap::new(write)?,
                pinned: HashSet::new(write)?,
                seen: BloomFilter::new(write, 1024)?,
            })
        })?,
    })
}
