use cdk_rsx::wire::{DEFAULT_LIMITS, Limits};

pub const MAX_BATCH: u8 = 4;
pub const MAX_RECORDS: usize = 16;
pub const PEER_LIMITS: Limits = Limits {
    bytes: 16_384,
    ..DEFAULT_LIMITS
};

#[cdk_rsx::dto]
pub enum PrefixFault {
    Error,
    Trap,
    WriteExtra,
}

#[cdk_rsx::dto]
pub struct Snapshot {
    pub next_block: u64,
    pub last_hash: Option<[u8; 32]>,
    pub rows: Vec<u64>,
    pub active_permits: u32,
}

#[cdk_rsx::dto]
pub struct Progress {
    pub first_block: u64,
    pub supplied: u32,
    pub accepted: u32,
    pub next_block: u64,
    pub source_calls: u8,
    pub archive_calls: u8,
}
