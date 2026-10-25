use candid::{CandidType, Deserialize};
use serde::Serialize;

pub const SIZE: u64 = 100_000;
pub const HIGH: u64 = 1 << 63;
pub const FILL_BATCH: usize = 1024;

#[derive(CandidType, Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation { Empty, FieldOnly, Len, Get, Insert }

#[derive(CandidType, Deserialize, Serialize, Debug, Clone)]
pub struct Request {
    pub operation: Operation,
    pub keys: Vec<u64>,
    /// Read the same keys in the same message/scope before the timed operation.
    pub warm_read: bool,
}

#[derive(CandidType, Deserialize, Serialize, Debug, Default)]
pub struct Phase {
    pub name: String,
    pub calls: u64,
    pub inclusive: u64,
    pub exclusive: u64,
}

#[derive(CandidType, Deserialize, Serialize, Debug, Default)]
pub struct Sample {
    pub body: u64,
    pub operation: u64,
    pub warm_read: u64,
    pub operations: u64,
    pub checksum: u64,
    pub hits: u64,
    pub phases: Vec<Phase>,
    pub operation_phases: Vec<Phase>,
    pub profile_total: u64,
    pub profile_spans: u64,
    pub profile_max_depth: u32,
    pub profile_overflow: bool,
    pub profile_unfinished_depth: u32,
    pub profile_buffer_address: u64,
    pub profile_buffer_bytes: u64,
    pub trace: Option<Trace>,
}

#[derive(CandidType, Deserialize, Serialize, Debug, Default)]
pub struct MemoryEvent {
    pub kind: u64, pub phase: u64, pub offset: u64, pub len: u64,
    pub native_address: u64, pub other_address: u64,
    pub start_instructions: u64, pub instructions: u64,
}
#[derive(CandidType, Deserialize, Serialize, Debug, Default)]
pub struct Trace {
    pub events: Vec<MemoryEvent>, pub dropped: u64,
    pub buffer_address: u64, pub buffer_bytes: u64,
}

#[derive(CandidType, Deserialize, Serialize, Debug)]
pub struct State {
    pub entries: u64,
    pub placement: String,
    pub counters: Vec<(String, u64)>,
}

pub fn checksum(digest: u64, value: u64) -> u64 {
    digest.wrapping_mul(1_099_511_628_211) ^ value
}

pub fn ordinal(key: u64) -> u64 {
    if key < HIGH { key * 2 } else { (key - HIGH) * 2 + 1 }
}

/// Exact original benchmark's deterministic shuffle, followed by even spacing.
pub fn population() -> Vec<u64> {
    let mut keys: Vec<_> = (0..SIZE)
        .map(|n| n / 2 + if n.is_multiple_of(2) { 0 } else { HIGH })
        .collect();
    let mut i = keys.len();
    let mut random = 0x617368u32;
    while i > 1 {
        random = random.wrapping_mul(1664525).wrapping_add(1013904223);
        let j = random as usize % i;
        i -= 1;
        keys.swap(i, j);
    }
    keys.into_iter().map(|k| if k < HIGH { 2*k } else { HIGH + 2*(k-HIGH) }).collect()
}
