use candid::{CandidType, Deserialize};

#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize)]
pub struct Snapshot {
    pub document_bytes: Vec<u8>,
    pub document_counter: Option<u64>,
    pub child_values: Vec<u64>,
    pub child_ids: Vec<(u64, u64)>,
    pub document_copies: u32,
    pub fallback_copies: u32,
    pub fallback_sum: u64,
    pub fallback_edges: Vec<(u64, u64)>,
    pub scalar: u64,
}
