use candid::{CandidType, Deserialize};
use serde::Serialize;

#[derive(Clone, Copy, Debug, CandidType, Deserialize, Serialize)]
pub enum Work {
    ScalarRead,
    ScalarWrite,
    DuplicateHandleWrite,
}

#[derive(Debug, CandidType, Deserialize, Serialize)]
pub struct Measurement {
    pub instructions: u64,
    pub loop_instructions: u64,
    pub checksum: u64,
}

#[derive(Debug, CandidType, Deserialize, Serialize)]
pub struct State {
    pub counter: u64,
    pub neighbor: u64,
    pub payload: Vec<u8>,
    pub primary_markers: Vec<u64>,
    pub first_marker: u64,
    pub second_marker: u64,
    pub placement_stable: bool,
    pub allocated_bytes: u64,
    pub allocated_blocks: u64,
    pub live_resources: u64,
}
