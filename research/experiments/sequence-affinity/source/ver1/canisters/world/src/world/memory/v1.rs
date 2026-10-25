//! World's complete V1 persisted contract and initial allocation.
//!
//! Once deployed, keep this contract frozen and add a new version for schema changes.
use cdk_rsx_store::codec::BoundedString;
use cdk_rsx_store::collections::{
    cell::Cell,
    map::Map,
    spatial::{RTree, Rect},
};
use cdk_rsx_store::{MemoryContract, Persistent, Result, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub(in crate::world) struct Root {
    pub(in crate::world) entities: Map<u64, Cell<Entity>>,
    pub(in crate::world) spatial: RTree,
}

#[derive(Persistent)]
pub(in crate::world) struct Entity {
    pub(in crate::world) name: BoundedString<64>,
    pub(in crate::world) area: Rect,
    pub(in crate::world) energy: u32,
}

pub(in crate::world) fn new_state(tx: &mut impl StoreWrite) -> Result<Root> {
    Ok(Root {
        entities: Map::new(tx)?,
        spatial: RTree::create(tx)?,
    })
}

#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::world) inner: cdk_rsx_store::module::ModuleRef<Root>,
}
pub fn new(tx: &mut impl StoreWrite, storage: cdk_rsx_store::Storage) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: cdk_rsx_store::module::ModuleRef::new_in(tx, storage, new_state)?,
    })
}
