//! Bytecode storage and evaluation adapted from leanVM protocol 7.
//! This source precedes upstream's unchanged program validation and tests.
use crate::field::{E, K, clmul_low, reduce};
use crate::hash::Digest;
use crate::layout::*;
use crate::multilinear::eq_kernel;
use crate::{VerifierError, require};
use sha3::{Digest as _, Keccak256};

const BLOCK_LOG: usize = 15;
const CAPACITY: usize = 1 << BLOCK_LOG;
const _: () = assert!(CAPACITY <= u16::MAX as usize);

/// Positions for each distinct nonzero word occupy a contiguous range.
/// Its end is exclusive. A block never has more than CAPACITY positions.
#[derive(Clone, Debug)]
struct Block {
    groups: Box<[(K, u16)]>,
    positions: Box<[u16]>,
}

/// A reusable index for one block. The input is the authenticated, fixed
/// guest. The table is at most half full, with u16::MAX reserved for empty.
struct Scratch {
    slots: Vec<u16>,
    indices: Vec<u16>,
}

impl Scratch {
    fn new() -> Self {
        Self {
            slots: vec![u16::MAX; 2 * CAPACITY],
            indices: vec![0; CAPACITY],
        }
    }

    fn group(&mut self, words: &[u64]) -> Block {
        let mut groups = Vec::new();
        self.slots.fill(u16::MAX);
        for (&word, index) in words.iter().zip(&mut self.indices) {
            if word == 0 {
                *index = u16::MAX;
                continue;
            }
            let mut slot = (word.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> (63 - BLOCK_LOG)) as usize;
            loop {
                let i = self.slots[slot];
                if i == u16::MAX {
                    *index = groups.len() as u16;
                    self.slots[slot] = *index;
                    groups.push((K(word), 1u16));
                    break;
                }
                let (key, count) = &mut groups[i as usize];
                if key.0 == word {
                    *index = i;
                    *count += 1;
                    break;
                }
                slot = (slot + 1) & (2 * CAPACITY - 1);
            }
        }
        // Counts -> starting offsets -> exclusive ends during the scatter.
        let mut total = 0;
        for (_, cursor) in &mut groups {
            let count = *cursor;
            *cursor = total;
            total += count;
        }
        let mut positions = vec![0u16; total as usize];
        for (position, &index) in self.indices[..words.len()].iter().enumerate() {
            if index != u16::MAX {
                let cursor = &mut groups[index as usize].1;
                positions[*cursor as usize] = position as u16;
                *cursor += 1;
            }
        }
        Block {
            groups: groups.into_boxed_slice(),
            positions: positions.into_boxed_slice(),
        }
    }
}

impl Block {
    fn evaluate(&self, weights: &[E]) -> E {
        // Summation in the binary field is XOR. Reduction is linear, so
        // reduce both limbs once per block after the carry-less products.
        // As in clmul, reversing both factors gives the reversed high
        // half (with one padding bit). Reverse the sum only once.
        let mut low = E::ZERO;
        let mut reversed = E::ZERO;
        let mut start = 0;
        for &(word, end) in &self.groups {
            let value: E = self.positions[start..end as usize]
                .iter()
                .map(|&i| weights[i as usize])
                .sum();
            low.c0 ^= clmul_low(value.c0, word.0);
            low.c1 ^= clmul_low(value.c1, word.0);
            let back = word.0.reverse_bits();
            reversed.c0 ^= clmul_low(value.c0.reverse_bits(), back);
            reversed.c1 ^= clmul_low(value.c1.reverse_bits(), back);
            start = end as usize;
        }
        let finish = |lo: u64, back: u64| {
            let hi = back.reverse_bits() >> 1;
            reduce(u128::from(lo) | (u128::from(hi) << 64))
        };
        E::new(finish(low.c0, reversed.c0), finish(low.c1, reversed.c1))
    }
}

/// Checked stacked bytecode, without the temporary preimage or source words.
#[derive(Clone, Debug)]
pub struct Bytecode {
    len: usize,
    pub(crate) fiat_shamir_iv: Digest,
    blocks: Vec<Block>,
}

impl Bytecode {
    pub fn new(words: &[u64]) -> Result<Self, VerifierError> {
        require(
            is_valid_encoding_of_a_leanisa_program(words),
            VerifierError::BytecodeShape,
        )?;
        let mut hash = Keccak256::new();
        hash.update(TAG);
        #[cfg(target_endian = "little")]
        hash.update(bytemuck::cast_slice::<u64, u8>(words));
        #[cfg(target_endian = "big")]
        for word in words {
            hash.update(word.to_le_bytes());
        }
        let fiat_shamir_iv = Digest(hash.finalize().into());
        let mut scratch = Scratch::new();
        let blocks = words
            .chunks(CAPACITY)
            .map(|block| scratch.group(block))
            .collect();
        Ok(Self {
            len: words.len(),
            fiat_shamir_iv,
            blocks,
        })
    }

    pub fn fiat_shamir_iv(&self) -> [u8; 32] {
        self.fiat_shamir_iv.0
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn evaluate(&self, point: &[E]) -> Result<E, VerifierError> {
        require(
            point.len() < usize::BITS as usize && self.len == 1 << point.len(),
            VerifierError::MultilinearSize,
        )?;
        let (low, high) = point.split_at(point.len().min(BLOCK_LOG));
        let weights = eq_kernel(low);
        Ok(self
            .blocks
            .iter()
            .zip(eq_kernel(high))
            .map(|(block, weight)| weight * block.evaluate(&weights))
            .sum())
    }
}
