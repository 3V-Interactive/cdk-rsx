//! Experimental standard SHA-256 over four independent messages.
//!
//! Every SIMD lane is a complete, ordinary SHA-256 computation. The lane
//! grouping never changes a message, its padding, or its digest. Equal-length
//! inputs use four fixed 32-bit Wasm SIMD lanes. Ragged streaming updates use
//! the same packed states and finish unmatched complete blocks with the scalar
//! kernel. All routing depends only on public lengths.
//!
//! The unrolled rolling schedule is adapted from our Motoko-derived scalar
//! kernel (Apache-2.0 WITH LLVM-exception; see MOTOKO-NOTICE/MOTOKO-LICENSE).
//! The independent-message layout follows Gueron/Krasnov, "Simultaneous
//! hashing of multiple messages", IACR ePrint 2012/371. No Intel source is copied.

use crate::{Error, INITIAL256};
use lanes::{Four, Word};
use zeroize::Zeroize;

#[path = "sha256_simd4/lanes.rs"]
mod lanes;

#[inline(always)]
fn initial() -> [Four; 8] {
    INITIAL256.map(Four::splat)
}

// These guards own explicit backing arrays. Wiping them does not promise to
// erase the compiler's SSA values, moves, registers or untracked stack spills.
// In particular, intrinsic load/transpose return values and round locals stay
// within that limit. Caller-owned inputs and outputs remain with the caller.
#[inline(always)]
fn wipe_packed<const N: usize>(words: &mut [Four; N]) {
    for word in words {
        // SAFETY: every pointer comes from a unique live mutable reference.
        unsafe { core::ptr::write_volatile(word, Four::splat(0)) };
    }
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
}

struct Packed([Four; 8]);
impl Drop for Packed {
    fn drop(&mut self) {
        wipe_packed(&mut self.0);
        #[cfg(test)]
        tests::record_wipe(
            tests::WipeKind::Packed,
            self.0.iter().all(|word| word.is_zero()),
        );
    }
}

struct Tails([[u8; 64]; 4]);
impl Drop for Tails {
    fn drop(&mut self) {
        self.0.zeroize();
        #[cfg(test)]
        tests::record_wipe(
            tests::WipeKind::Tails,
            self.0.iter().flatten().all(|&byte| byte == 0),
        );
    }
}

struct ScalarStates([[u32; 8]; 4]);
impl Drop for ScalarStates {
    fn drop(&mut self) {
        self.0.zeroize();
        #[cfg(test)]
        tests::record_wipe(
            tests::WipeKind::Scalar,
            self.0.iter().flatten().all(|&word| word == 0),
        );
    }
}

trait Schedule {
    fn word<const ROUND: usize>(&mut self) -> Four;
}

struct Parallel([Four; 16]);
impl Drop for Parallel {
    fn drop(&mut self) {
        wipe_packed(&mut self.0);
        #[cfg(test)]
        tests::record_wipe(
            tests::WipeKind::Parallel,
            self.0.iter().all(|word| word.is_zero()),
        );
    }
}

impl Schedule for Parallel {
    #[inline(always)]
    fn word<const ROUND: usize>(&mut self) -> Four {
        let w = &mut self.0;
        if ROUND >= 16 {
            let x = w[(ROUND + 14) & 15];
            let s1 = x.ror::<17>().xor(x.ror::<19>()).xor(x.shr::<10>());
            let x = w[(ROUND + 1) & 15];
            let s0 = x.ror::<7>().xor(x.ror::<18>()).xor(x.shr::<3>());
            w[ROUND & 15] = s1.add(w[(ROUND + 9) & 15]).add(s0).add(w[ROUND & 15]);
        }
        w[ROUND & 15]
    }
}

// A block-aligned cohort has one common padding block. Its schedule is scalar
// because Wasm provides a scalar rotate but expands vector rotates to two
// shifts and an OR. Each expanded scalar word is broadcast only when needed.
struct Shared([u32; 16]);
impl Drop for Shared {
    fn drop(&mut self) {
        self.0.zeroize();
        #[cfg(test)]
        tests::record_wipe(
            tests::WipeKind::Shared,
            self.0.iter().all(|&word| word == 0),
        );
    }
}

impl Schedule for Shared {
    #[inline(always)]
    fn word<const ROUND: usize>(&mut self) -> Four {
        let w = &mut self.0;
        if ROUND >= 16 {
            let x = w[(ROUND + 14) & 15];
            let s1 = x.rotate_right(17) ^ x.rotate_right(19) ^ (x >> 10);
            let x = w[(ROUND + 1) & 15];
            let s0 = x.rotate_right(7) ^ x.rotate_right(18) ^ (x >> 3);
            w[ROUND & 15] = s1
                .wrapping_add(w[(ROUND + 9) & 15])
                .wrapping_add(s0)
                .wrapping_add(w[ROUND & 15]);
        }
        Four::splat(w[ROUND & 15])
    }
}

#[inline(always)]
fn compress_schedule<S: Schedule>(state: &mut [Four; 8], schedule: &mut S) {
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
    macro_rules! round {
        ($i:expr, $a:ident, $b:ident, $c:ident, $d:ident,
            $e:ident, $f:ident, $g:ident, $h:ident, $k:expr) => {{
            let word = schedule.word::<$i>();
            let s1 = $e.ror::<6>().xor($e.ror::<11>()).xor($e.ror::<25>());
            let t1 = $h
                .add(s1)
                .add($e.choose($f, $g))
                .add(Four::splat($k))
                .add(word);
            let s0 = $a.ror::<2>().xor($a.ror::<13>()).xor($a.ror::<22>());
            $d = $d.add(t1);
            $h = t1.add(s0).add($a.majority($b, $c));
        }};
    }

    round!(0, a, b, c, d, e, f, g, h, 0x428a2f98);
    round!(1, h, a, b, c, d, e, f, g, 0x71374491);
    round!(2, g, h, a, b, c, d, e, f, 0xb5c0fbcf);
    round!(3, f, g, h, a, b, c, d, e, 0xe9b5dba5);
    round!(4, e, f, g, h, a, b, c, d, 0x3956c25b);
    round!(5, d, e, f, g, h, a, b, c, 0x59f111f1);
    round!(6, c, d, e, f, g, h, a, b, 0x923f82a4);
    round!(7, b, c, d, e, f, g, h, a, 0xab1c5ed5);
    round!(8, a, b, c, d, e, f, g, h, 0xd807aa98);
    round!(9, h, a, b, c, d, e, f, g, 0x12835b01);
    round!(10, g, h, a, b, c, d, e, f, 0x243185be);
    round!(11, f, g, h, a, b, c, d, e, 0x550c7dc3);
    round!(12, e, f, g, h, a, b, c, d, 0x72be5d74);
    round!(13, d, e, f, g, h, a, b, c, 0x80deb1fe);
    round!(14, c, d, e, f, g, h, a, b, 0x9bdc06a7);
    round!(15, b, c, d, e, f, g, h, a, 0xc19bf174);
    round!(16, a, b, c, d, e, f, g, h, 0xe49b69c1);
    round!(17, h, a, b, c, d, e, f, g, 0xefbe4786);
    round!(18, g, h, a, b, c, d, e, f, 0x0fc19dc6);
    round!(19, f, g, h, a, b, c, d, e, 0x240ca1cc);
    round!(20, e, f, g, h, a, b, c, d, 0x2de92c6f);
    round!(21, d, e, f, g, h, a, b, c, 0x4a7484aa);
    round!(22, c, d, e, f, g, h, a, b, 0x5cb0a9dc);
    round!(23, b, c, d, e, f, g, h, a, 0x76f988da);
    round!(24, a, b, c, d, e, f, g, h, 0x983e5152);
    round!(25, h, a, b, c, d, e, f, g, 0xa831c66d);
    round!(26, g, h, a, b, c, d, e, f, 0xb00327c8);
    round!(27, f, g, h, a, b, c, d, e, 0xbf597fc7);
    round!(28, e, f, g, h, a, b, c, d, 0xc6e00bf3);
    round!(29, d, e, f, g, h, a, b, c, 0xd5a79147);
    round!(30, c, d, e, f, g, h, a, b, 0x06ca6351);
    round!(31, b, c, d, e, f, g, h, a, 0x14292967);
    round!(32, a, b, c, d, e, f, g, h, 0x27b70a85);
    round!(33, h, a, b, c, d, e, f, g, 0x2e1b2138);
    round!(34, g, h, a, b, c, d, e, f, 0x4d2c6dfc);
    round!(35, f, g, h, a, b, c, d, e, 0x53380d13);
    round!(36, e, f, g, h, a, b, c, d, 0x650a7354);
    round!(37, d, e, f, g, h, a, b, c, 0x766a0abb);
    round!(38, c, d, e, f, g, h, a, b, 0x81c2c92e);
    round!(39, b, c, d, e, f, g, h, a, 0x92722c85);
    round!(40, a, b, c, d, e, f, g, h, 0xa2bfe8a1);
    round!(41, h, a, b, c, d, e, f, g, 0xa81a664b);
    round!(42, g, h, a, b, c, d, e, f, 0xc24b8b70);
    round!(43, f, g, h, a, b, c, d, e, 0xc76c51a3);
    round!(44, e, f, g, h, a, b, c, d, 0xd192e819);
    round!(45, d, e, f, g, h, a, b, c, 0xd6990624);
    round!(46, c, d, e, f, g, h, a, b, 0xf40e3585);
    round!(47, b, c, d, e, f, g, h, a, 0x106aa070);
    round!(48, a, b, c, d, e, f, g, h, 0x19a4c116);
    round!(49, h, a, b, c, d, e, f, g, 0x1e376c08);
    round!(50, g, h, a, b, c, d, e, f, 0x2748774c);
    round!(51, f, g, h, a, b, c, d, e, 0x34b0bcb5);
    round!(52, e, f, g, h, a, b, c, d, 0x391c0cb3);
    round!(53, d, e, f, g, h, a, b, c, 0x4ed8aa4a);
    round!(54, c, d, e, f, g, h, a, b, 0x5b9cca4f);
    round!(55, b, c, d, e, f, g, h, a, 0x682e6ff3);
    round!(56, a, b, c, d, e, f, g, h, 0x748f82ee);
    round!(57, h, a, b, c, d, e, f, g, 0x78a5636f);
    round!(58, g, h, a, b, c, d, e, f, 0x84c87814);
    round!(59, f, g, h, a, b, c, d, e, 0x8cc70208);
    round!(60, e, f, g, h, a, b, c, d, 0x90befffa);
    round!(61, d, e, f, g, h, a, b, c, 0xa4506ceb);
    round!(62, c, d, e, f, g, h, a, b, 0xbef9a3f7);
    round!(63, b, c, d, e, f, g, h, a, 0xc67178f2);

    state[0] = state[0].add(a);
    state[1] = state[1].add(b);
    state[2] = state[2].add(c);
    state[3] = state[3].add(d);
    state[4] = state[4].add(e);
    state[5] = state[5].add(f);
    state[6] = state[6].add(g);
    state[7] = state[7].add(h);
}

#[inline(always)]
fn compress(state: &mut [Four; 8], blocks: [&[u8; 64]; 4]) {
    let mut words = Parallel(lanes::load(blocks));
    compress_schedule(state, &mut words);
}

#[inline(always)]
fn common_padding(state: &mut [Four; 8], byte_length: usize, marker: bool) {
    let bit_length = byte_length as u64 * 8;
    let mut words = Shared([0u32; 16]);
    words.0[0] = if marker { 0x8000_0000 } else { 0 };
    words.0[14] = (bit_length >> 32) as u32;
    words.0[15] = bit_length as u32;
    compress_schedule(state, &mut words);
}

#[inline(always)]
fn check_length(length: u64, additional: usize) -> Result<u64, Error> {
    let additional = u64::try_from(additional).map_err(|_| Error::InputTooLong)?;
    let next = length.checked_add(additional).ok_or(Error::InputTooLong)?;
    if next > u64::MAX / 8 {
        return Err(Error::InputTooLong);
    }
    Ok(next)
}

/// Hash exactly four borrowed messages into four caller-owned digests.
///
/// Length rejection precedes every output write. This API has no allocation,
/// hidden cache, IC dependency or randomness. Input contents never select a
/// backend or a branch. On native targets `Four` is a scalar lane model.
/// Explicit owned padding, packed states and schedules erase on scope exit;
/// compiler temporaries and caller-owned buffers are outside that guarantee.
pub fn sha2564(inputs: [&[u8]; 4], outputs: &mut [[u8; 32]; 4]) -> Result<(), Error> {
    for input in inputs {
        check_length(0, input.len())?;
    }
    let length = inputs[0].len();
    if inputs.iter().all(|input| input.len() == length) {
        if length == 0 {
            outputs.fill(crate::sha256(&[]));
        } else if length == 32 {
            hash32(inputs.map(|input| input.try_into().unwrap()), outputs);
        } else if length % 64 == 0 {
            hash_aligned(inputs, outputs);
        } else {
            hash_equal(inputs, outputs);
        }
    } else {
        let mut context = Sha256x4::new();
        context.update(inputs)?;
        context.finish(outputs);
    }
    Ok(())
}

#[inline(never)]
fn hash32(inputs: [&[u8; 32]; 4], outputs: &mut [[u8; 32]; 4]) {
    let mut state = Packed(initial());
    let mut words = Parallel([Four::splat(0); 16]);
    words.0[..8].copy_from_slice(&lanes::load32(inputs));
    words.0[8] = Four::splat(0x8000_0000);
    words.0[15] = Four::splat(256);
    compress_schedule(&mut state.0, &mut words);
    lanes::store(&state.0, outputs);
}

#[inline(never)]
fn hash_aligned(inputs: [&[u8]; 4], outputs: &mut [[u8; 32]; 4]) {
    let mut state = Packed(initial());
    let length = inputs[0].len();
    let mut offset = 0;
    while offset < length {
        compress(
            &mut state.0,
            inputs.map(|input| input[offset..offset + 64].try_into().unwrap()),
        );
        offset += 64;
    }
    common_padding(&mut state.0, length, true);
    lanes::store(&state.0, outputs);
}

#[inline(never)]
fn hash_equal(inputs: [&[u8]; 4], outputs: &mut [[u8; 32]; 4]) {
    let mut state = Packed(initial());
    let length = inputs[0].len();
    let full = length / 64 * 64;
    let mut offset = 0;
    while offset < full {
        compress(
            &mut state.0,
            inputs.map(|input| input[offset..offset + 64].try_into().unwrap()),
        );
        offset += 64;
    }
    let remaining = length - full;
    let mut tails = Tails([[0u8; 64]; 4]);
    for (tail, input) in tails.0.iter_mut().zip(inputs) {
        tail[..remaining].copy_from_slice(&input[full..]);
        tail[remaining] = 0x80;
        if remaining < 56 {
            tail[56..].copy_from_slice(&(length as u64 * 8).to_be_bytes());
        }
    }
    compress(&mut state.0, tails.0.each_ref());
    if remaining >= 56 {
        common_padding(&mut state.0, length, false);
    }
    lanes::store(&state.0, outputs);
}

/// Errors in a raw, equal-block-count compression request.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompressionError {
    UnequalLengths,
    IncompleteBlock,
}

/// Compress four independent equal-length streams without padding.
///
/// Inputs must contain the same integral number of 64-byte blocks. Zero blocks
/// are allowed. Rejection leaves all states unchanged. States pack once before
/// the block loop and unpack once after it; no intermediate byte buffer is used.
pub fn compress256_4_blocks(
    states: &mut [[u32; 8]; 4],
    inputs: [&[u8]; 4],
) -> Result<(), CompressionError> {
    let length = inputs[0].len();
    if inputs.iter().any(|input| input.len() != length) {
        return Err(CompressionError::UnequalLengths);
    }
    if length % 64 != 0 {
        return Err(CompressionError::IncompleteBlock);
    }
    let mut words = Packed(lanes::pack(states));
    let mut offset = 0;
    while offset < length {
        compress(
            &mut words.0,
            inputs.map(|input| input[offset..offset + 64].try_into().unwrap()),
        );
        offset += 64;
    }
    lanes::unpack(&words.0, states);
    Ok(())
}

#[inline(always)]
fn compress_masked(state: &mut [Four; 8], blocks: [&[u8; 64]; 4], active: [bool; 4]) {
    let previous = Packed(*state);
    compress(state, blocks);
    let mask = lanes::mask(active);
    for (word, old) in state.iter_mut().zip(previous.0.iter()) {
        *word = mask.choose(*word, *old);
    }
}

/// Four independent ordinary streaming SHA-256 contexts, with borrowed output.
///
/// Different update lengths and partitions are allowed. Complete equal groups
/// run together; unmatched blocks use the established scalar compression kernel.
/// The context owns 416 bytes on Wasm (before alignment), independent of input
/// size, and never allocates. Owned states and tails are erased on drop.
#[derive(Clone)]
pub struct Sha256x4 {
    words: [Four; 8],
    tails: [[u8; 64]; 4],
    lengths: [u64; 4],
}

impl Default for Sha256x4 {
    fn default() -> Self {
        Self::new()
    }
}

impl Sha256x4 {
    pub fn new() -> Self {
        Self {
            words: initial(),
            tails: [[0; 64]; 4],
            lengths: [0; 4],
        }
    }

    /// Admit all lengths before changing any lane. An error changes no state.
    pub fn update(&mut self, mut inputs: [&[u8]; 4]) -> Result<(), Error> {
        let mut next = [0u64; 4];
        for lane in 0..4 {
            next[lane] = check_length(self.lengths[lane], inputs[lane].len())?;
        }
        let mut pending = [false; 4];
        for lane in 0..4 {
            let used = self.lengths[lane] as usize & 63;
            if used != 0 {
                let take = inputs[lane].len().min(64 - used);
                self.tails[lane][used..used + take].copy_from_slice(&inputs[lane][..take]);
                inputs[lane] = &inputs[lane][take..];
                pending[lane] = used + take == 64;
            }
        }
        if pending.iter().all(|&active| active) {
            compress(&mut self.words, self.tails.each_ref());
        } else if pending.iter().any(|&active| active) {
            compress_masked(&mut self.words, self.tails.each_ref(), pending);
        }
        let common_blocks = inputs.iter().map(|input| input.len() / 64).min().unwrap();
        for block in 0..common_blocks {
            let offset = block * 64;
            compress(
                &mut self.words,
                inputs.map(|input| input[offset..offset + 64].try_into().unwrap()),
            );
        }
        for input in &mut inputs {
            *input = &input[common_blocks * 64..];
        }
        if inputs.iter().any(|input| input.len() >= 64) {
            let mut scalar = ScalarStates([[0u32; 8]; 4]);
            lanes::unpack(&self.words, &mut scalar.0);
            for lane in 0..4 {
                let mut blocks = inputs[lane].chunks_exact(64);
                for block in &mut blocks {
                    crate::compress256(&mut scalar.0[lane], block.try_into().unwrap());
                }
                inputs[lane] = blocks.remainder();
            }
            self.words = lanes::pack(&scalar.0);
        }
        for lane in 0..4 {
            // A lane with an unfinished old tail has consumed its entire
            // input above; retain that old prefix instead of overwriting it.
            if !inputs[lane].is_empty() {
                self.tails[lane][..inputs[lane].len()].copy_from_slice(inputs[lane]);
            }
        }
        self.lengths = next;
        Ok(())
    }

    pub fn digest(&self, outputs: &mut [[u8; 32]; 4]) {
        let mut snapshot = self.clone();
        snapshot.finish(outputs);
    }

    pub fn finalize(mut self, outputs: &mut [[u8; 32]; 4]) {
        self.finish(outputs);
    }

    // Borrow internal owners so their original backing is dropped and erased.
    fn finish(&mut self, outputs: &mut [[u8; 32]; 4]) {
        let mut second = [false; 4];
        for lane in 0..4 {
            let used = self.lengths[lane] as usize & 63;
            self.tails[lane][used] = 0x80;
            self.tails[lane][used + 1..].fill(0);
            second[lane] = used >= 56;
            if !second[lane] {
                self.tails[lane][56..].copy_from_slice(&(self.lengths[lane] * 8).to_be_bytes());
            }
        }
        compress(&mut self.words, self.tails.each_ref());
        if second.iter().any(|&active| active) {
            for lane in 0..4 {
                self.tails[lane].fill(0);
                self.tails[lane][56..].copy_from_slice(&(self.lengths[lane] * 8).to_be_bytes());
            }
            if second.iter().all(|&active| active) {
                compress(&mut self.words, self.tails.each_ref());
            } else {
                compress_masked(&mut self.words, self.tails.each_ref(), second);
            }
        }
        lanes::store(&self.words, outputs);
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }
}

impl Drop for Sha256x4 {
    fn drop(&mut self) {
        wipe_packed(&mut self.words);
        self.tails.zeroize();
        self.lengths.zeroize();
        #[cfg(test)]
        tests::record_wipe(
            tests::WipeKind::Stream,
            self.words.iter().all(|word| word.is_zero())
                && self.tails.iter().flatten().all(|&byte| byte == 0)
                && self.lengths.iter().all(|&length| length == 0),
        );
    }
}

#[cfg(test)]
#[path = "sha256_simd4/tests.rs"]
mod tests;
