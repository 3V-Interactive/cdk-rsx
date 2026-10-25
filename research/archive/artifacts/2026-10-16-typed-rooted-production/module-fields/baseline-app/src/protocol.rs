use candid::{CandidType, Deserialize};
use serde::Serialize;

#[derive(Clone, Copy, Debug, CandidType, Deserialize, Serialize)]
pub enum Work {
    ScalarRead,
    ScalarWrite,
    CellRead,
    DequeRead,
    DequePush,
}
impl Work {
    pub fn is_read(self) -> bool {
        matches!(self, Self::ScalarRead | Self::CellRead | Self::DequeRead)
    }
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
    pub label: String,
    pub cell: u64,
    pub sequence: Vec<u64>,
    pub placement_stable: bool,
    pub allocated_bytes: u64,
    pub allocated_blocks: u64,
    pub live_resources: u64,
}
