use cdk_rsx_collections::{HashMap, HashSet};
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite, module::ModuleRef};
#[derive(Persistent, MemoryContract)]
pub struct State {
    pub(in crate::catalog) data: HashMap<[u8; 512], [u8; 4096]>,
    pub(in crate::catalog) keys: HashSet<[u8; 512]>,
}
#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::catalog) inner: ModuleRef<State>,
}
pub fn new(write: &mut impl StoreWrite, stable: bool) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: ModuleRef::new_in(
            write,
            if stable {
                Storage::Stable
            } else {
                Storage::Retained
            },
            |write| {
                Ok(State {
                    data: HashMap::new(write)?,
                    keys: HashSet::new(write)?,
                })
            },
        )?,
    })
}
