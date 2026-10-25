//! Shared wire DTOs. Statistics cover the complete Store, including inactive maps.
use candid::CandidType;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, CandidType, Deserialize, Serialize)]
pub struct InitArgs {
    pub expected_len: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize, Serialize)]
pub struct Sample {
    pub instructions: u64,
    pub count: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize, Serialize)]
pub struct ReadSample {
    pub instructions: u64,
    pub value: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize, Serialize)]
pub struct ReadManySample {
    pub instructions: u64,
    pub values: Vec<Option<u64>>,
}

#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize, Serialize)]
pub struct WriteSample {
    pub instructions: u64,
    pub inserted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize, Serialize)]
pub struct State {
    pub len: u64,
    pub actual_stable: bool,
    pub expected_len: u64,
    pub stats: Stats,
}

#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize, Serialize)]
pub struct Stats {
    pub physical_bytes: u64,
    pub logical_bytes: u64,
    pub live_resources: u64,
    pub retired_resources: u64,
    pub allocated_blocks: u64,
    pub allocated_bytes: u64,
    pub descriptor_pages: u64,
    pub arena_count: u64,
    pub allocation_groups: u64,
    pub group_reserved_bytes: u64,
    pub private_slots: u64,
    pub private_slot_bytes: u64,
    pub pool_reserved_bytes: u64,
    pub retained_physical_bytes: u64,
    pub retained_logical_bytes: u64,
    pub stable_physical_bytes: u64,
    pub stable_logical_bytes: u64,
}
