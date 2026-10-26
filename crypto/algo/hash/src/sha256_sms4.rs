//! SHA-256 with four consecutive message blocks scheduled in SIMD.
//!
//! Compression steps retain their original order and ordinary SHA-256 digest.
//! This explicit single-message API leaves the default `Sha256` unchanged.
//! Small streaming updates cannot enter the four-block scheduler.

use crate::{Error, INITIAL256, compress256, sha256::compress256_words};
use zeroize::Zeroize;

#[path = "sha256_sms4/lanes.rs"]
mod lanes;
#[path = "sha256_sms4/sms4.rs"]
mod sms4;
pub use sms4::compress256_sms4;

/// Complete SHA-256 with four-block simultaneous message scheduling.
pub fn sha256_sms4(input: &[u8]) -> [u8; 32] {
    hash::<true>(input)
}

#[inline(always)]
fn hash<const SMS4: bool>(input: &[u8]) -> [u8; 32] {
    assert!(
        input.len() as u128 <= u64::MAX as u128 / 8,
        "SHA-256 input too long"
    );
    // Keep the already qualified constant/fixed-size kernels in both controls.
    if matches!(input.len(), 0 | 32 | 33 | 64) {
        return crate::sha256(input);
    }
    hash_general::<SMS4>(input)
}

#[inline(never)]
fn hash_general<const SMS4: bool>(input: &[u8]) -> [u8; 32] {
    let mut state = INITIAL256;
    let full = input.len() & !63;
    compress_blocks::<SMS4>(&mut state, &input[..full]);
    finish_words(&mut state, &input[full..], input.len() as u64);
    let output = encode(&state);
    state.zeroize();
    output
}

#[inline(always)]
fn compress_blocks<const SMS4: bool>(state: &mut [u32; 8], mut input: &[u8]) {
    debug_assert_eq!(input.len() % 64, 0);
    if SMS4 {
        while input.len() >= 256 {
            compress256_sms4(state, input[..256].try_into().expect("four blocks"));
            input = &input[256..];
        }
    }
    for block in input.chunks_exact(64) {
        compress256(state, block.try_into().expect("full block"));
    }
}

#[inline(always)]
fn encode(state: &[u32; 8]) -> [u8; 32] {
    let mut output = [0; 32];
    for (word, bytes) in state.iter().zip(output.chunks_exact_mut(4)) {
        bytes.copy_from_slice(&word.to_be_bytes());
    }
    output
}

// The last block is represented directly as big-endian words. Complete message
// blocks stay borrowed; there is no 128-byte initialized/copy/decode tail.
#[inline(always)]
fn finish_words(state: &mut [u32; 8], tail: &[u8], length: u64) {
    debug_assert!(tail.len() < 64);
    let mut words = [0u32; 16];
    let mut chunks = tail.chunks_exact(4);
    for (index, bytes) in chunks.by_ref().enumerate() {
        words[index] = u32::from_be_bytes(bytes.try_into().expect("word"));
    }
    let remainder = chunks.remainder();
    let mut last = 0x80u32 << (24 - remainder.len() * 8);
    for (index, byte) in remainder.iter().enumerate() {
        last |= (*byte as u32) << (24 - index * 8);
    }
    words[tail.len() / 4] = last;
    last.zeroize();
    if tail.len() >= 56 {
        compress256_words(state, words);
        words.fill(0);
    }
    let bits = length * 8;
    words[14] = (bits >> 32) as u32;
    words[15] = bits as u32;
    compress256_words(state, words);
    words.zeroize();
}

/// Streaming candidate with the same checked-length and snapshot behavior as Sha256.
/// Only complete groups supplied in one update use the four-block scheduler;
/// partial blocks use the existing scalar compressor.
#[derive(Clone)]
pub struct Sha256Sms4 {
    words: [u32; 8],
    tail: [u8; 64],
    length: u64,
}

impl Default for Sha256Sms4 {
    fn default() -> Self {
        Self::new()
    }
}

impl Sha256Sms4 {
    pub fn new() -> Self {
        Self {
            words: INITIAL256,
            tail: [0; 64],
            length: 0,
        }
    }

    pub fn update(&mut self, mut input: &[u8]) -> Result<(), Error> {
        let next = self
            .length
            .checked_add(input.len() as u64)
            .ok_or(Error::InputTooLong)?;
        if next > u64::MAX / 8 {
            return Err(Error::InputTooLong);
        }
        let used = self.length as usize % 64;
        self.length = next;
        if used != 0 {
            let take = input.len().min(64 - used);
            self.tail[used..used + take].copy_from_slice(&input[..take]);
            input = &input[take..];
            if used + take != 64 {
                return Ok(());
            }
            compress256(&mut self.words, &self.tail);
        }
        let full = input.len() & !63;
        compress_blocks::<true>(&mut self.words, &input[..full]);
        self.tail[..input.len() - full].copy_from_slice(&input[full..]);
        Ok(())
    }

    pub fn finalize(mut self) -> [u8; 32] {
        let used = self.length as usize % 64;
        finish_words(&mut self.words, &self.tail[..used], self.length);
        encode(&self.words)
    }

    pub fn digest(&self) -> [u8; 32] {
        self.clone().finalize()
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }
}

impl Drop for Sha256Sms4 {
    fn drop(&mut self) {
        self.words.zeroize();
        self.tail.zeroize();
        self.length.zeroize();
    }
}

#[cfg(test)]
#[path = "sha256_sms4/tests.rs"]
mod tests;
