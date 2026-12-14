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

/// Storage shared by the low-coordinate equality table and the aggregate
/// verifier's Merkle frontier and Keccak transpose in separate phases.
/// Arbitrary initial contents are allowed. The caller owns final cleanup.
pub struct Opening<'a>(&'a mut Weights);

impl<'a> Opening<'a> {
    pub const BYTES: usize = size_of::<Weights>();
    pub const ALIGN: usize = align_of::<Weights>();

    pub fn from_bytes(bytes: &'a mut [u8]) -> Option<Self> {
        let words = bytemuck::try_cast_slice_mut(bytes).ok()?;
        Some(Self(words.try_into().ok()?))
    }

    pub(crate) fn reborrow(&mut self) -> Opening<'_> {
        Opening(self.0)
    }

    pub(crate) fn weights(&mut self) -> &mut [[u64; 2]] {
        self.0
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
struct Group {
    word: K,
    end: u16,
    /// Nonzero when word = x^shift times the next word in this run.
    shift: u8,
}

#[derive(Clone, Debug)]
struct Block {
    groups: Box<[Group]>,
    positions: Box<[u16]>,
    default: K,
}

const NONE: u16 = u16::MAX;
const MAX_SHIFT: u8 = 16;
const _: () = assert!(MAX_SHIFT <= 60);

/// Count and link distinct words, then reuse each count as a scatter cursor.
struct Entry {
    word: K,
    count: u16,
    next: u16,
    shift: u8,
    head: bool,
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
            slots: vec![NONE; 2 * CAPACITY],
            indices: vec![0; CAPACITY],
        }
    }

    fn slot(slots: &[u16], entries: &[Entry], word: u64) -> usize {
        let mut slot = (word.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> (63 - BLOCK_LOG)) as usize;
        loop {
            let i = slots[slot];
            if i == NONE || entries[i as usize].word.0 == word {
                return slot;
            }
            slot = (slot + 1) & (2 * CAPACITY - 1);
        }
    }

    fn group(&mut self, words: &[u64]) -> Block {
        let mut entries = Vec::new();
        self.slots.fill(NONE);
        let mut dense = true;
        for (&word, index) in words.iter().zip(&mut self.indices) {
            if word == 0 {
                dense = false;
                *index = NONE;
                continue;
            }
            let slot = Self::slot(&self.slots, &entries, word);
            if self.slots[slot] == NONE {
                self.slots[slot] = entries.len() as u16;
                entries.push(Entry {
                    word: K(word),
                    count: 0,
                    next: NONE,
                    shift: 0,
                    head: true,
                });
            }
            *index = self.slots[slot];
            entries[*index as usize].count += 1;
        }

        // All low-coordinate weights sum to one. In a block with no zero
        // words we can omit the most frequent group and recover its weight
        // by adding all the other group weights to one.
        let mut omitted = NONE;
        let mut default = K::ZERO;
        if dense && let Some((i, entry)) = entries.iter().enumerate().max_by_key(|(_, e)| e.count) {
            omitted = i as u16;
            default = entry.word;
        }

        // Link each word to its nearest predecessor under multiplication by
        // x, if close enough. In K, 1/x = x^63 + x^3 + x^2 + 1, so only
        // an odd word needs correction after a right shift. Each word has
        // at most one incoming link (the nearest successor). Cycles would
        // require at least ord(x) = 2^64 - 1 shifts, far beyond this block.
        for i in 0..entries.len() {
            if i as u16 == omitted {
                continue;
            }
            let mut word = entries[i].word.0;
            for shift in 1..=MAX_SHIFT {
                word = (word >> 1) ^ (0u64.wrapping_sub(word & 1) & 0x8000_0000_0000_000d);
                let next = self.slots[Self::slot(&self.slots, &entries, word)];
                if next != NONE && next != omitted {
                    entries[i].next = next;
                    entries[i].shift = shift;
                    entries[next as usize].head = false;
                    break;
                }
            }
        }

        let mut total = 0;
        let mut groups = Vec::with_capacity(entries.len() - usize::from(omitted != NONE));
        for i in 0..entries.len() {
            if i as u16 == omitted || !entries[i].head {
                continue;
            }
            let mut index = i as u16;
            while index != NONE {
                let entry = &mut entries[index as usize];
                let start = total;
                total += entry.count;
                entry.count = start;
                groups.push(Group {
                    word: entry.word,
                    end: total,
                    shift: entry.shift,
                });
                index = entry.next;
            }
        }
        assert_eq!(groups.len() + usize::from(omitted != NONE), entries.len());
        let mut positions = vec![0u16; total as usize];
        for (position, &index) in self.indices[..words.len()].iter().enumerate() {
            if index != NONE && index != omitted {
                let cursor = &mut entries[index as usize].count;
                positions[*cursor as usize] = position as u16;
                *cursor += 1;
            }
        }
        Block {
            groups: groups.into_boxed_slice(),
            positions: positions.into_boxed_slice(),
            default,
        }
    }
}

/// Multiply by x^shift in K. The spill has at most MAX_SHIFT bits, so
/// multiplying it by the modulus tail x^4 + x^3 + x + 1 needs only one fold.
fn times_power(value: u64, shift: u8) -> u64 {
    let spill = value >> (64 - shift);
    (value << shift) ^ spill ^ (spill << 1) ^ (spill << 3) ^ (spill << 4)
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
        let mut remaining = E::ONE;
        let mut run = E::ZERO;
        for &Group { word, end, shift } in &self.groups {
            let value = sum(&self.positions[start..end as usize]);
            remaining += value;
            start = end as usize;
            // Horner's rule on a run: (w*x^k)*a + w*b = w*(x^k*a + b).
            run += value;
            if shift != 0 {
                run = E::new(times_power(run.c0, shift), times_power(run.c1, shift));
                continue;
            }
            low.c0 ^= clmul_low(run.c0, word.0);
            low.c1 ^= clmul_low(run.c1, word.0);
            let back = word.0.reverse_bits();
            reversed.c0 ^= clmul_low(run.c0.reverse_bits(), back);
            reversed.c1 ^= clmul_low(run.c1.reverse_bits(), back);
            run = E::ZERO;
        }
        let finish = |lo: u64, back: u64| {
            let hi = back.reverse_bits() >> 1;
            reduce(u128::from(lo) | (u128::from(hi) << 64))
        };
        let mut result = E::new(finish(low.c0, reversed.c0), finish(low.c1, reversed.c1));
        if self.default != K::ZERO {
            result += remaining * self.default;
        }
        result
    }
}

/// Checked stacked bytecode, without the temporary preimage or source words.
#[derive(Clone, Debug)]
pub struct Bytecode {
    len: usize,
    pub(crate) fiat_shamir_iv: Digest,
    blocks: Vec<Block>,
    // Protocol constants only. All row counts, placements and constraints
    // are still derived and checked on each request.
    pub(crate) tables: Vec<Table>,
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
            tables: tables(),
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
