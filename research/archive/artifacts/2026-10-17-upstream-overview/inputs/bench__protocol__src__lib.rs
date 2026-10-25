//! Neutral logical workload and Candid types shared by both Rust stacks.
use candid::{CandidType, Deserialize};
use serde::Serialize;

pub const MESSAGE_BATCH: usize = 1024;
pub const TRANSACTION_BATCH: usize = 64;
pub const POINT_BATCH: usize = 32;
pub const HIGH: u64 = 1 << 63;

#[derive(CandidType, Deserialize, Serialize, Clone, Copy, Debug)]
pub enum Operation {
    LookupHit,
    LookupMiss,
    InsertNew,
    Replace,
    Delete,
}
impl Operation {
    pub fn name(self) -> &'static str {
        match self {
            Self::LookupHit => "lookup-hit",
            Self::LookupMiss => "lookup-miss",
            Self::InsertNew => "insert-new",
            Self::Replace => "replace",
            Self::Delete => "delete-present",
        }
    }
    pub fn is_read(self) -> bool {
        matches!(self, Self::LookupHit | Self::LookupMiss)
    }
}

#[derive(CandidType, Deserialize, Serialize, Debug)]
pub struct Sample {
    pub instructions: u64,
    pub loop_instructions: u64,
    pub operations: u64,
    pub checked_reads: u64,
}

#[derive(CandidType, Deserialize, Serialize, Debug)]
pub struct State {
    /// Exact logical size, when the collection exposes one. Bloom filters have no cardinality.
    pub entries: Option<u64>,
    /// Named backend counters: unavailable counters are absent, never zero-filled.
    pub counters: Vec<(String, u64)>,
}

pub fn key_of(n: u64) -> u64 {
    n / 2 + if n.is_multiple_of(2) { 0 } else { HIGH }
}
pub fn ordinal(key: u64) -> u64 {
    if key < HIGH {
        key * 2
    } else {
        (key - HIGH) * 2 + 1
    }
}
pub fn shuffled(size: u64) -> Vec<u64> {
    let mut keys: Vec<_> = (0..size).map(key_of).collect();
    let mut i = keys.len();
    let mut random = 0x617368u32;
    while i > 1 {
        random = random.wrapping_mul(1664525).wrapping_add(1013904223);
        let j = random as usize % i;
        i -= 1;
        keys.swap(i, j);
    }
    keys
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trace_covers_unique_full_width_keys_and_roundtrips() {
        let keys = shuffled(100_000);
        assert!(keys.iter().any(|k| *k >= HIGH));
        let mut ids: Vec<_> = keys.iter().map(|k| ordinal(*k)).collect();
        ids.sort_unstable();
        assert_eq!(ids, (0..100_000).collect::<Vec<_>>());
        for i in [0, 1, 99, 10_000, 100_031] {
            assert_eq!(ordinal(key_of(i)), i);
        }
    }
}

pub mod api;
pub mod collections;
pub mod search;
