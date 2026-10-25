use candid::{CandidType, Deserialize};
use serde::Serialize;
#[derive(Clone, Copy, Debug, CandidType, Deserialize, Serialize, PartialEq, Eq)]
pub enum Action {
    Build,
    Read,
    Append,
    Replace,
    Remove,
    Scan,
    Seal,
}
impl Action {
    pub fn is_read(self) -> bool {
        matches!(self, Self::Read | Self::Scan)
    }
}
#[derive(Clone, Debug, Default, CandidType, Deserialize, Serialize)]
pub struct Output {
    pub values: Vec<Option<u64>>,
    pub bytes: Vec<u8>,
    pub ids: Vec<Vec<u8>>,
    pub visited: u64,
}
#[derive(Clone, Debug, CandidType, Deserialize, Serialize)]
pub struct Request {
    pub action: Action,
    pub keys: Vec<u64>,
    pub bytes: Vec<u8>,
    pub ids: Vec<Vec<u8>>,
}
impl Request {
    pub fn new(action: Action, keys: Vec<u64>) -> Self {
        Self {
            action,
            keys,
            bytes: vec![],
            ids: vec![],
        }
    }
}
#[derive(Clone, Debug, CandidType, Deserialize, Serialize)]
pub struct Measurement {
    pub instructions: u64,
    pub loop_instructions: u64,
    pub output: Output,
}
