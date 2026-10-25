//! Public Candid values. These are message types, separate from memory layouts.
use crate::workflows;
use candid::{CandidType, Deserialize};

#[derive(Clone, Debug, CandidType, Deserialize, PartialEq, Eq)]
pub struct Progress {
    pub total_nodes: u64,
    pub completed: u32,
    pub ready: u64,
    pub history_entries: u64,
    pub input_bytes: u64,
}

impl From<workflows::Progress> for Progress {
    fn from(value: workflows::Progress) -> Self {
        Self {
            total_nodes: value.total_nodes,
            completed: value.completed,
            ready: value.ready,
            history_entries: value.history_entries,
            input_bytes: value.input_bytes,
        }
    }
}

#[derive(Clone, Debug, CandidType, Deserialize, PartialEq, Eq)]
pub struct Completion {
    pub node: u32,
    pub result: u64,
}

impl From<workflows::Completion> for Completion {
    fn from(value: workflows::Completion) -> Self {
        Self {
            node: value.node,
            result: value.result,
        }
    }
}
