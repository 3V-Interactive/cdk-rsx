//! Bytecode storage and evaluation adapted from leanVM protocol 7.
//! This source precedes upstream's unchanged program validation and tests.
use crate::field::{E, K, Scaled, clmul_low, reduce};
use crate::hash::Digest;
use crate::layout::*;
use crate::multilinear::eq_kernel;
use crate::{VerifierError, require};
use sha3::{Digest as _, Keccak256};

const BLOCK_LOG: usize = 15;
const CAPACITY: usize = 1 << BLOCK_LOG;
const _: () = assert!(CAPACITY <= u16::MAX as usize);

// Plain limbs give the byte adapter a checked, padding-free representation
// without relying on the Rust layout of the upstream field element.
type Weights = [[u64; 2]; CAPACITY];

/// One reusable low-coordinate equality table. Arbitrary initial contents
/// are allowed. The caller owns cleanup after the last opening.
pub struct Opening<'a>(&'a mut Weights);

impl<'a> Opening<'a> {
    pub const BYTES: usize = size_of::<Weights>();
    pub const ALIGN: usize = align_of::<Weights>();

    pub fn from_bytes(bytes: &'a mut [u8]) -> Option<Self> {
        let words = bytemuck::try_cast_slice_mut(bytes).ok()?;
        Some(Self(words.try_into().ok()?))
    }

    fn fill(&mut self, point: &[E]) {
        // Same recurrence and scaling threshold as multilinear::eq_kernel.
        // Before round k only the first 2^k entries are read. The new upper
        // half is overwritten in full before it joins the live prefix.
        self.0[0] = [1, 0];
        for (k, &r) in point.iter().enumerate() {
            let (low, high) = self.0[..2 << k].split_at_mut(1 << k);
            let table = (low.len() >= 256).then(|| Scaled::new(r));
            for (lo, hi) in low.iter_mut().zip(high) {
                let v = E::new(lo[0], lo[1]);
                let h = match &table {
                    Some(scale) => scale.mul(v),
                    None => v * r,
                };
                *hi = [h.c0, h.c1];
                lo[0] ^= h.c0;
                lo[1] ^= h.c1;
            }
        }
    }

    fn sum(&self, positions: &[u16]) -> E {
        // Positions are private block-local offsets in 0..CAPACITY. Group
        // four independent gathers to amortize the loop and address work.
        let at = |i: u16| self.0[usize::from(i) & (CAPACITY - 1)];
        let mut value = E::ZERO;
        let (groups, tail) = positions.as_chunks::<4>();
        for &[a, b, c, d] in groups {
            let (a, b, c, d) = (at(a), at(b), at(c), at(d));
            value.c0 ^= a[0] ^ b[0] ^ c[0] ^ d[0];
            value.c1 ^= a[1] ^ b[1] ^ c[1] ^ d[1];
        }
        for &i in tail {
            let [a, b] = at(i);
            value.c0 ^= a;
            value.c1 ^= b;
        }
        value
    }
}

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
    fn evaluate(&self, sum: impl Fn(&[u16]) -> E) -> E {
        // Summation in the binary field is XOR. Reduction is linear, so
        // reduce both limbs once per block after the carry-less products.
        // As in clmul, reversing both factors gives the reversed high
        // half (with one padding bit). Reverse the sum only once.
        let mut low = E::ZERO;
        let mut reversed = E::ZERO;
        let mut start = 0;
        for &(word, end) in &self.groups {
            let value = sum(&self.positions[start..end as usize]);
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
        self.evaluate_with(point, None)
    }

    pub fn evaluate_with(
        &self,
        point: &[E],
        scratch: Option<&mut Opening<'_>>,
    ) -> Result<E, VerifierError> {
        require(
            point.len() < usize::BITS as usize && self.len == 1 << point.len(),
            VerifierError::MultilinearSize,
        )?;
        let (low, high) = point.split_at(point.len().min(BLOCK_LOG));
        if let Some(table) = scratch {
            table.fill(low);
            return Ok(self
                .blocks
                .iter()
                .zip(eq_kernel(high))
                .map(|(block, weight)| weight * block.evaluate(|indices| table.sum(indices)))
                .sum());
        }
        let weights = eq_kernel(low);
        Ok(self
            .blocks
            .iter()
            .zip(eq_kernel(high))
            .map(|(block, weight)| {
                weight
                    * block.evaluate(|indices| indices.iter().map(|&i| weights[i as usize]).sum())
            })
            .sum())
    }
}
