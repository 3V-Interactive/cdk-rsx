use candid::{CandidType, Deserialize};
use serde::Serialize;
#[derive(Clone, Copy, Debug, CandidType, Deserialize, Serialize, PartialEq, Eq)]
pub enum Kind {
    Map,
    QueueDeque,
}
#[derive(Clone, Copy, Debug, CandidType, Deserialize, Serialize, PartialEq, Eq)]
pub enum Operation {
    Insert(u64),
    Pop,
    Rotate(u64),
}
#[derive(Clone, Debug, CandidType, Deserialize, Serialize, PartialEq, Eq)]
pub struct State {
    pub len: u64,
    pub counters: Vec<(String, u64)>,
}
#[derive(Clone, Debug, CandidType, Deserialize, Serialize)]
pub struct Sample {
    pub body: u64,
    pub inner: u64,
    pub values: Vec<u64>,
}
#[derive(Clone, Debug, CandidType, Deserialize, Serialize)]
pub struct Probe {
    pub before: State,
    pub after: State,
    pub operation: Operation,
}
pub fn value(key: u64) -> u64 {
    key.wrapping_mul(17).wrapping_add(3)
}
