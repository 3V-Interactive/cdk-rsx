use cdk_rsx_collections::{cell::Cell, map::Map};
use cdk_rsx_store::codec::{BoundedString, BoundedVec};
use cdk_rsx_store::{MemoryContract, Persistent};
use ic_principal::Principal;

// Exact trial Issue fields; surrounding application modules are omitted.
#[derive(Persistent)]
pub struct Issue {
    pub title: BoundedString<160>,
    pub description: BoundedString<8192>,
    pub open: bool,
    pub assignee: Option<Principal>,
    pub labels: BoundedVec<BoundedString<32>, 16>,
}
#[derive(Persistent, MemoryContract)]
pub struct State {
    pub issues: Map<u64, Cell<Issue>>,
}
