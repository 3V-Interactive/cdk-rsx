//! Workflow execution's complete V1 persisted contract and initial allocation.
//!
//! This contains memory representation, not admission or execution rules.
//! Once deployed, keep it frozen and add a new version for schema changes.
use cdk_rsx_store::collections::{
    blob::Blob,
    cell::Cell,
    map::Map,
    sequence::{Deque, HistoryRing},
};
use cdk_rsx_store::{MemoryContract, Persistent, Result, StoreWrite};

#[derive(Persistent, Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::workflows) enum Phase {
    Ready,
    Complete,
}

#[derive(Persistent, MemoryContract)]
pub(in crate::workflows) struct Root {
    pub(in crate::workflows) executions: Map<u64, Execution>,
}

#[derive(Persistent)]
pub(in crate::workflows) struct Execution {
    pub(in crate::workflows) input: Blob,
    pub(in crate::workflows) nodes: Map<u32, Cell<Node>>,
    pub(in crate::workflows) ready: Deque<u32>,
    pub(in crate::workflows) history: HistoryRing<Event>,
    pub(in crate::workflows) completed: u32,
}

#[derive(Persistent)]
pub(in crate::workflows) struct Node {
    pub(in crate::workflows) phase: Phase,
    pub(in crate::workflows) attempts: u32,
    pub(in crate::workflows) result: u64,
}

#[derive(Persistent)]
pub(in crate::workflows) struct Event {
    pub(in crate::workflows) node: u32,
    pub(in crate::workflows) result: u64,
}

pub(in crate::workflows) fn new_state(tx: &mut impl StoreWrite) -> Result<Root> {
    Ok(Root {
        executions: Map::new(tx)?,
    })
}

#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::workflows) inner: cdk_rsx_store::module::ModuleRef<Root>,
}
pub fn new(tx: &mut impl StoreWrite, storage: cdk_rsx_store::Storage) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: cdk_rsx_store::module::ModuleRef::new_in(tx, storage, new_state)?,
    })
}
