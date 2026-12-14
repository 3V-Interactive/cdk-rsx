//! Fresh-install controls only. Never read or clear freed heap or stack memory.
// Native descriptor generation omits the endpoint bodies.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code, unused_imports))]
#![cfg_attr(target_arch = "wasm64", feature(simd_wasm64))]

mod controls;
mod lab;
pub mod root;
mod sweep;

use std::hint::black_box;

const MIB: usize = 1 << 20;
const PAGE: usize = 4096;
const INITIAL: u32 = 0x811c_9dc5;

#[cdk_rsx::dto]
pub struct Report {
    pub address: u64,
    pub borrowed: u32,
    pub written: u32,
    pub cleared: u32,
    pub passes: u8,
    pub digest: u32,
    pub cleanup_instructions: u64,
}

impl Report {
    fn new(bytes: &[u8]) -> Self {
        Self {
            address: bytes.as_ptr().addr() as u64,
            borrowed: bytes.len() as u32,
            written: 0,
            cleared: 0,
            passes: 0,
            digest: INITIAL,
            cleanup_instructions: 0,
        }
    }

    fn write(&mut self, bytes: &mut [u8], seed: u8) {
        bytes.fill(seed);
        self.digest = digest(self.digest, bytes);
        self.written += bytes.len() as u32;
    }
}

// Order-sensitive checksum for the lab. Read the actual written words, including
// the odd suffix. The host computes an independent reference for every update.
#[inline(never)]
fn digest(mut state: u32, bytes: &[u8]) -> u32 {
    let (words, tail) = black_box(bytes).as_chunks::<4>();
    for word in words {
        state = (state ^ u32::from_le_bytes(*word)).wrapping_mul(0x0100_0193);
    }
    for &byte in tail {
        state = (state ^ u32::from(byte)).wrapping_mul(0x0100_0193);
    }
    state
}

fn counter() -> u64 {
    #[cfg(target_family = "wasm")]
    {
        cdk_rsx::api::performance_counter(0)
    }
    #[cfg(not(target_family = "wasm"))]
    {
        0
    }
}

#[inline(never)]
fn clear(bytes: &mut [u8]) {
    bytes.fill(0);
}
