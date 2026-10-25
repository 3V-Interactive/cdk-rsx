//! Shared wire contract for the complete scoped-collection API benchmark.
use candid::{CandidType, Deserialize};
use serde::Serialize;

#[derive(Clone, Debug, Default, CandidType, Deserialize, Serialize)]
pub struct Request {
    pub operation: String,
    pub keys: Vec<u64>,
    pub bytes: Vec<u8>,
    pub ids: Vec<Vec<u8>>,
    pub offset: u64,
    pub limit: u64,
}
impl Request {
    pub fn new(operation: impl Into<String>) -> Self {
        Self {
            operation: operation.into(),
            ..Self::default()
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq, CandidType, Deserialize, Serialize)]
pub struct Output {
    pub values: Vec<Option<u64>>,
    pub bytes: Vec<u8>,
    pub ids: Vec<Vec<u8>>,
    pub visited: u64,
    pub checksum: u64,
    pub next: Option<u64>,
}
pub fn checksum_step(checksum: u64, value: u64) -> u64 {
    checksum.wrapping_mul(1_099_511_628_211) ^ value
}
#[derive(Clone, Debug, CandidType, Deserialize, Serialize)]
pub struct Measurement {
    pub instructions: u64,
    pub loop_instructions: u64,
    pub output: Output,
}
