//! Ordered Map search workloads, separate from exact-key point operations.
//!
//! Both implementations time cursor creation, the first advance, subsequent
//! advances, result construction and a digest of the returned payloads. The
//! digest consumes keys/values inside the measured work even when a runtime can
//! return an existing tuple by reference. Reply encoding and correctness checks
//! are outside the reported intervals.
use candid::{CandidType, Deserialize};
use serde::Serialize;

pub const MAX_ITEMS: u64 = 256;

/// Ordered wrapping digest, with initial state zero. Entries fold key then value;
/// Keys fold each key; Find folds the matching key/value or remains zero.
#[inline]
pub fn checksum_step(checksum: u64, value: u64) -> u64 {
    checksum.wrapping_mul(1_099_511_628_211) ^ value
}

#[derive(Clone, Copy, Debug, CandidType, Deserialize, Serialize, PartialEq, Eq)]
pub enum Operation {
    /// Inclusive lower-bound seek followed by bounded key/value traversal.
    Entries,
    /// The same traversal requesting keys only.
    Keys,
    /// Ascending predicate search from the beginning, including a full miss.
    Find,
}

#[derive(Clone, Debug, CandidType, Deserialize, Serialize)]
pub struct Request {
    pub operation: Operation,
    /// Inclusive lower bound for Entries and Keys; ignored by Find.
    pub lower: u64,
    /// Maximum returned items for Entries and Keys; ignored by Find.
    pub limit: u64,
    /// Find matches `key == target`; None is an always-false predicate.
    pub target: Option<u64>,
}

#[derive(Clone, Debug, Default, CandidType, Deserialize, Serialize, PartialEq, Eq)]
pub struct Output {
    /// Successfully yielded entries/keys, including the matching Find entry.
    pub examined: u64,
    pub checksum: u64,
    pub entries: Vec<(u64, u64)>,
    pub keys: Vec<u64>,
    pub found: Option<(u64, u64)>,
}

#[derive(Clone, Debug, CandidType, Deserialize, Serialize)]
pub struct Sample {
    /// Method body, including scoped root acquisition and finalization.
    pub instructions: u64,
    /// Service call inside the acquired read capability.
    pub loop_instructions: u64,
    pub output: Output,
}
