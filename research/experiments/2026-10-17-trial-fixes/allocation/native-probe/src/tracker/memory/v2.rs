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
    pub priority: u8,
}
#[derive(Persistent, MemoryContract)]
pub struct State {
    pub issues: Map<u64, Cell<Issue>>,
}

use cdk_rsx_collections::UpgradeCollections;
use cdk_rsx_store::{Result, module::UpgradeContext};
pub fn upgrade(cx: &mut UpgradeContext<'_>, old: &super::v1::State) -> Result<State> {
    Ok(State {
        issues: cx.rebuild_map_with(old.issues, |cx, cell| {
            cx.convert_cell(cell, |_, issue| {
                Ok(Issue {
                    title: issue.title.clone(),
                    description: issue.description.clone(),
                    open: issue.open,
                    assignee: issue.assignee,
                    labels: issue.labels.clone(),
                    priority: 2,
                })
            })
        })?,
    })
}
