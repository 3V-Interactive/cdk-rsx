use serde::{Deserialize, Serialize};

pub const LIMITS: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 2 * 1024 * 1024,
    allocation: 64 * 1024 * 1024,
    nodes: 9 * 1024 * 1024,
    depth: 64,
};
pub const LENGTHS: [usize; 8] = [0, 32, 128, 512, 4096, 32768, 262144, 1048576];

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "wire", derive(cdk_rsx::WireType))]
pub struct Input {
    pub user_id: u64,
    pub nonce: u64,
    #[serde(with = "serde_bytes")]
    pub body: Vec<u8>,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "wire", derive(cdk_rsx::WireType))]
pub struct Report {
    pub accepted: bool,
    pub nonce: u64,
    pub len: u64,
    pub first: u8,
    pub middle: u8,
    pub last: u8,
}

/// Minimal consumer: length and three selected bytes, without scanning the body.
#[inline(never)]
pub fn sample(nonce: u64, body: &[u8]) -> Report {
    Report {
        accepted: true,
        nonce,
        len: body.len() as u64,
        first: body.first().copied().unwrap_or(0),
        middle: body.get(body.len() / 2).copied().unwrap_or(0),
        last: body.last().copied().unwrap_or(0),
    }
}

pub fn rejected(nonce: u64) -> Report {
    Report {
        accepted: false,
        nonce,
        len: 0,
        first: 0,
        middle: 0,
        last: 0,
    }
}

pub fn pattern(length: usize, seed: u8) -> Vec<u8> {
    (0..length)
        .map(|index| (index * 17 + (index >> 8) * 29 + 3 + usize::from(seed)) as u8)
        .collect()
}
