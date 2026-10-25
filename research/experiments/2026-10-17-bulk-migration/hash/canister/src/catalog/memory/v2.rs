use super::v1::{Collision, PureCollision};
use cdk_rsx_collections::{HashMap, HashSet, blob::Blob};
use cdk_rsx_store::{
    MemoryContract, Persistent, Result, Storage, StoreWrite, codec::BoundedBytes, module::ModuleRef,
};
pub type Fixed = u64;
pub type Bytes = BoundedBytes<3072>;
#[derive(Persistent, MemoryContract)]
pub struct State {
    pub(in crate::catalog) fixed: HashMap<u64, Fixed>,
    pub(in crate::catalog) variable: HashMap<u64, Bytes>,
    pub(in crate::catalog) collision: HashMap<Collision, Fixed>,
    pub(in crate::catalog) pure: HashMap<PureCollision, Fixed>,
    pub(in crate::catalog) references: HashMap<u64, Blob>,
    pub(in crate::catalog) set: HashSet<u64>,
    pub(in crate::catalog) shared: Blob,
    pub(in crate::catalog) kind: u8,
    pub(in crate::catalog) population: u64,
}
#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::catalog) inner: ModuleRef<State>,
}
pub fn new(write: &mut impl StoreWrite, stable: bool, kind: u8) -> Result<MemoryHandle> {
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
                    fixed: HashMap::new(write)?,
                    variable: HashMap::new(write)?,
                    collision: HashMap::new(write)?,
                    pure: HashMap::new(write)?,
                    references: HashMap::new(write)?,
                    set: HashSet::new(write)?,
                    shared: Blob::new(write, &[7; 64])?,
                    kind,
                    population: 0,
                })
            },
        )?,
    })
}
