//! Explicit BLAKE candidates for matched IC measurements. Current defaults are
//! unchanged. Full blocks are borrowed; only final partial blocks are padded.
//! Four-way APIs hash four independent messages, never their concatenation.
//!
//! ARX schedules follow RFC 7693 and the pinned BLAKE3 1.8.7 source. The SIMD
//! transpose/rotation layout is adapted from that source under its retained
//! licenses. Exact sources and local changes: `provenance/blake-candidates.json`.

mod lanes;
pub mod user_derive4;
use blake3::hazmat::HasherExt;
use lanes::{Four, Word};
use zeroize::Zeroize;

const IV: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];
const B2_SCHEDULE: [[usize; 16]; 10] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
    [14, 10, 4, 8, 9, 15, 13, 6, 1, 12, 0, 2, 11, 7, 5, 3],
    [11, 8, 12, 0, 5, 2, 15, 13, 10, 14, 3, 6, 7, 1, 9, 4],
    [7, 9, 3, 1, 13, 12, 11, 14, 2, 6, 5, 10, 4, 0, 15, 8],
    [9, 0, 5, 7, 2, 4, 10, 15, 14, 1, 11, 12, 6, 8, 3, 13],
    [2, 12, 6, 10, 0, 11, 8, 3, 4, 13, 7, 5, 15, 14, 1, 9],
    [12, 5, 1, 15, 14, 13, 4, 10, 0, 7, 6, 3, 9, 2, 8, 11],
    [13, 11, 7, 14, 12, 1, 3, 9, 5, 0, 15, 4, 8, 6, 2, 10],
    [6, 15, 14, 9, 11, 3, 0, 8, 12, 2, 13, 7, 1, 4, 10, 5],
    [10, 2, 8, 4, 7, 6, 1, 5, 15, 11, 9, 14, 3, 12, 13, 0],
];
const B3_SCHEDULE: [[usize; 16]; 7] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
    [2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8],
    [3, 4, 10, 12, 13, 2, 7, 14, 6, 5, 9, 0, 11, 15, 8, 1],
    [10, 7, 12, 9, 14, 3, 13, 15, 4, 0, 11, 2, 5, 8, 1, 6],
    [12, 13, 9, 11, 15, 10, 14, 8, 7, 2, 5, 3, 0, 1, 6, 4],
    [9, 14, 11, 5, 8, 12, 15, 1, 13, 3, 0, 10, 2, 6, 4, 7],
    [11, 15, 5, 0, 1, 9, 8, 6, 14, 10, 2, 12, 3, 4, 7, 13],
];
const CHUNK_START: u32 = 1;
const CHUNK_END: u32 = 2;
const PARENT: u32 = 4;
const ROOT: u32 = 8;
const KEYED_HASH: u32 = 16;
const DERIVE_KEY_MATERIAL: u32 = 64;

#[inline(always)]
fn g<W: Word>(v: &mut [W; 16], a: usize, b: usize, c: usize, d: usize, x: W, y: W) {
    v[a] = v[a].add(v[b]).add(x);
    v[d] = v[d].xor(v[a]).ror::<16>();
    v[c] = v[c].add(v[d]);
    v[b] = v[b].xor(v[c]).ror::<12>();
    v[a] = v[a].add(v[b]).add(y);
    v[d] = v[d].xor(v[a]).ror::<8>();
    v[c] = v[c].add(v[d]);
    v[b] = v[b].xor(v[c]).ror::<7>();
}

#[inline(always)]
fn round<W: Word>(v: &mut [W; 16], m: &[W; 16], s: &[usize; 16]) {
    g(v, 0, 4, 8, 12, m[s[0]], m[s[1]]);
    g(v, 1, 5, 9, 13, m[s[2]], m[s[3]]);
    g(v, 2, 6, 10, 14, m[s[4]], m[s[5]]);
    g(v, 3, 7, 11, 15, m[s[6]], m[s[7]]);
    g(v, 0, 5, 10, 15, m[s[8]], m[s[9]]);
    g(v, 1, 6, 11, 12, m[s[10]], m[s[11]]);
    g(v, 2, 7, 8, 13, m[s[12]], m[s[13]]);
    g(v, 3, 4, 9, 14, m[s[14]], m[s[15]]);
}

#[inline(always)]
fn initial(key_len: usize) -> [u32; 8] {
    let mut cv = IV;
    cv[0] ^= 0x0101_0020 ^ ((key_len as u32) << 8);
    cv
}

#[inline(always)]
fn words(block: &[u8; 64]) -> [u32; 16] {
    core::array::from_fn(|i| u32::from_le_bytes(block[i * 4..i * 4 + 4].try_into().unwrap()))
}

#[inline(always)]
fn bytes(cv: &[u32; 8]) -> [u8; 32] {
    let mut out = [0; 32];
    for (word, dest) in cv.iter().zip(out.chunks_exact_mut(4)) {
        dest.copy_from_slice(&word.to_le_bytes());
    }
    out
}

#[inline(always)]
fn compress2<W: Word>(cv: &mut [W; 8], m: &[W; 16], count: u64, last: bool) {
    let mut v = core::array::from_fn(|i| if i < 8 { cv[i] } else { W::splat(IV[i - 8]) });
    v[12] = v[12].xor(W::splat(count as u32));
    v[13] = v[13].xor(W::splat((count >> 32) as u32));
    v[14] = v[14].xor(W::splat(if last { u32::MAX } else { 0 }));
    // Fixed calls expose every schedule index to constant propagation.
    round(&mut v, m, &B2_SCHEDULE[0]);
    round(&mut v, m, &B2_SCHEDULE[1]);
    round(&mut v, m, &B2_SCHEDULE[2]);
    round(&mut v, m, &B2_SCHEDULE[3]);
    round(&mut v, m, &B2_SCHEDULE[4]);
    round(&mut v, m, &B2_SCHEDULE[5]);
    round(&mut v, m, &B2_SCHEDULE[6]);
    round(&mut v, m, &B2_SCHEDULE[7]);
    round(&mut v, m, &B2_SCHEDULE[8]);
    round(&mut v, m, &B2_SCHEDULE[9]);
    for i in 0..8 {
        cv[i] = cv[i].xor(v[i]).xor(v[i + 8]);
    }
}

fn finish2(mut cv: [u32; 8], mut input: &[u8], mut count: u64) -> [u8; 32] {
    // Leave a complete last block uncompressed until its final flag is known.
    while input.len() > 64 {
        count += 64;
        compress2(
            &mut cv,
            &words(input[..64].try_into().unwrap()),
            count,
            false,
        );
        input = &input[64..];
    }
    count += input.len() as u64;
    if input.len() == 64 {
        compress2(&mut cv, &words(input.try_into().unwrap()), count, true);
    } else if input.len() == 32 {
        let m = core::array::from_fn(|i| {
            if i < 8 {
                u32::from_le_bytes(input[i * 4..i * 4 + 4].try_into().unwrap())
            } else {
                0
            }
        });
        compress2(&mut cv, &m, count, true);
    } else {
        let mut block = [0; 64];
        block[..input.len()].copy_from_slice(input);
        compress2(&mut cv, &words(&block), count, true);
    }
    let output = bytes(&cv);
    cv.zeroize();
    output
}

/// RFC 7693 BLAKE2s-256 with direct borrowed complete blocks and a scalar kernel.
pub fn blake2s_direct(input: &[u8]) -> [u8; 32] {
    finish2(initial(0), input, 0)
}

/// Complete keyed BLAKE2s; key preparation stays inside this call.
pub fn blake2s_direct_keyed(key: &[u8], input: &[u8]) -> Result<[u8; 32], crate::Error> {
    if key.len() > 32 {
        return Err(crate::Error::InvalidKey);
    }
    if key.is_empty() {
        return Ok(blake2s_direct(input));
    }
    let mut cv = initial(key.len());
    let mut block = [0; 64];
    block[..key.len()].copy_from_slice(key);
    compress2(&mut cv, &words(&block), 64, input.is_empty());
    block.zeroize();
    let output = if input.is_empty() {
        bytes(&cv)
    } else {
        finish2(cv, input, 64)
    };
    cv.zeroize();
    Ok(output)
}

/// Prepared BLAKE2s chaining state after the padded key block. Empty messages
/// retain their separately finalized tag because a final key block differs.
/// Owned state is wiped on drop; callers still own all input/output copies.
#[derive(Clone)]
pub struct Blake2sDirectKey {
    cv: [u32; 8],
    empty_tag: [u8; 32],
    keyed: bool,
}

impl Blake2sDirectKey {
    pub fn new(key: &[u8]) -> Result<Self, crate::Error> {
        if key.len() > 32 {
            return Err(crate::Error::InvalidKey);
        }
        let mut cv = initial(key.len());
        let empty_tag = blake2s_direct_keyed(key, &[])?;
        if !key.is_empty() {
            let mut block = [0; 64];
            block[..key.len()].copy_from_slice(key);
            compress2(&mut cv, &words(&block), 64, false);
            block.zeroize();
        }
        Ok(Self {
            cv,
            empty_tag,
            keyed: !key.is_empty(),
        })
    }

    pub fn tag(&self, input: &[u8]) -> [u8; 32] {
        if input.is_empty() {
            return self.empty_tag;
        }
        finish2(self.cv, input, if self.keyed { 64 } else { 0 })
    }
}

impl Drop for Blake2sDirectKey {
    fn drop(&mut self) {
        self.cv.zeroize();
        self.empty_tag.zeroize();
    }
}

/// Hash four independent messages. Equal lengths use packed Wasm SIMD when
/// enabled; other targets use an equivalent four-lane scalar model. Unequal
/// lengths fall back to four direct hashes. No concatenated input is built.
pub fn blake2s_hash4(inputs: [&[u8]; 4], outputs: &mut [[u8; 32]; 4]) {
    if !equal_lengths(inputs) {
        for i in 0..4 {
            outputs[i] = blake2s_direct(inputs[i]);
        }
        return;
    }
    let mut cv = initial(0).map(Four::splat);
    finish2_four(&mut cv, inputs, 0, outputs);
}

/// Four keyed messages, including each key setup. Keys may differ but all must
/// have the same length for packing; zero-length keys select ordinary hashing.
pub fn blake2s_keyed_hash4(
    keys: [&[u8]; 4],
    inputs: [&[u8]; 4],
    outputs: &mut [[u8; 32]; 4],
) -> Result<(), crate::Error> {
    // Validate every key before modifying any output.
    if keys.iter().any(|key| key.len() > 32) {
        return Err(crate::Error::InvalidKey);
    }
    if !equal_lengths(inputs) || !equal_lengths(keys) {
        for i in 0..4 {
            outputs[i] = blake2s_direct_keyed(keys[i], inputs[i])?;
        }
        return Ok(());
    }
    if keys[0].is_empty() {
        blake2s_hash4(inputs, outputs);
        return Ok(());
    }
    let mut cv = initial(keys[0].len()).map(Four::splat);
    let mut blocks = [[0; 64]; 4];
    for i in 0..4 {
        blocks[i][..keys[i].len()].copy_from_slice(keys[i]);
    }
    let m = lanes::load(core::array::from_fn(|i| &blocks[i]));
    compress2(&mut cv, &m, 64, inputs[0].is_empty());
    blocks.zeroize();
    if inputs[0].is_empty() {
        lanes::store(&cv, outputs);
    } else {
        finish2_four(&mut cv, inputs, 64, outputs);
    }
    Ok(())
}

/// Four independent messages with retained prepared keys. The keyed/unkeyed
/// mixture uses scalar direct contexts because its byte counters differ.
pub fn blake2s_prepared_hash4(
    keys: [&Blake2sDirectKey; 4],
    inputs: [&[u8]; 4],
    outputs: &mut [[u8; 32]; 4],
) {
    if !equal_lengths(inputs) || keys.iter().any(|key| key.keyed != keys[0].keyed) {
        for i in 0..4 {
            outputs[i] = keys[i].tag(inputs[i]);
        }
        return;
    }
    if inputs[0].is_empty() {
        for i in 0..4 {
            outputs[i] = keys[i].empty_tag;
        }
        return;
    }
    let mut cv = lanes::pack(&core::array::from_fn(|i| keys[i].cv));
    finish2_four(&mut cv, inputs, if keys[0].keyed { 64 } else { 0 }, outputs);
}

fn finish2_four(cv: &mut [Four; 8], inputs: [&[u8]; 4], offset: u64, outputs: &mut [[u8; 32]; 4]) {
    let size = inputs[0].len();
    let mut position = 0;
    while size - position > 64 {
        let m = load_at(inputs, position);
        compress2(cv, &m, offset + position as u64 + 64, false);
        position += 64;
    }
    let tail_len = size - position;
    let count = offset + size as u64;
    if tail_len == 64 {
        compress2(cv, &load_at(inputs, position), count, true);
    } else if tail_len == 32 {
        compress2(cv, &load32_at(inputs, position), count, true);
    } else {
        let blocks = padded_at(inputs, position);
        compress2(
            cv,
            &lanes::load(core::array::from_fn(|i| &blocks[i])),
            count,
            true,
        );
    }
    lanes::store(cv, outputs);
}

#[inline]
fn equal_lengths(inputs: [&[u8]; 4]) -> bool {
    inputs[1..]
        .iter()
        .all(|input| input.len() == inputs[0].len())
}

#[inline]
fn load_at(inputs: [&[u8]; 4], position: usize) -> [Four; 16] {
    lanes::load(core::array::from_fn(|i| {
        inputs[i][position..position + 64].try_into().unwrap()
    }))
}

#[inline]
fn load32_at(inputs: [&[u8]; 4], position: usize) -> [Four; 16] {
    lanes::load32(core::array::from_fn(|i| {
        inputs[i][position..position + 32].try_into().unwrap()
    }))
}

fn padded_at(inputs: [&[u8]; 4], position: usize) -> [[u8; 64]; 4] {
    let mut blocks = [[0; 64]; 4];
    for i in 0..4 {
        blocks[i][..inputs[i].len() - position].copy_from_slice(&inputs[i][position..]);
    }
    blocks
}

#[inline(always)]
fn compress3(cv: &mut [Four; 8], m: &[Four; 16], count: u64, block_len: usize, flags: u32) {
    let mut v = [
        cv[0],
        cv[1],
        cv[2],
        cv[3],
        cv[4],
        cv[5],
        cv[6],
        cv[7],
        Four::splat(IV[0]),
        Four::splat(IV[1]),
        Four::splat(IV[2]),
        Four::splat(IV[3]),
        Four::splat(count as u32),
        Four::splat((count >> 32) as u32),
        Four::splat(block_len as u32),
        Four::splat(flags),
    ];
    round(&mut v, m, &B3_SCHEDULE[0]);
    round(&mut v, m, &B3_SCHEDULE[1]);
    round(&mut v, m, &B3_SCHEDULE[2]);
    round(&mut v, m, &B3_SCHEDULE[3]);
    round(&mut v, m, &B3_SCHEDULE[4]);
    round(&mut v, m, &B3_SCHEDULE[5]);
    round(&mut v, m, &B3_SCHEDULE[6]);
    for i in 0..8 {
        cv[i] = v[i].xor(v[i + 8]);
    }
}

fn chunk3_four(
    mut cv: [Four; 8],
    inputs: [&[u8]; 4],
    count: u64,
    flags: u32,
    root: bool,
) -> [Four; 8] {
    let size = inputs[0].len();
    let mut position = 0;
    let mut block_flags = flags | CHUNK_START;
    while size - position > 64 {
        compress3(&mut cv, &load_at(inputs, position), count, 64, block_flags);
        block_flags = flags;
        position += 64;
    }
    block_flags |= CHUNK_END | if root { ROOT } else { 0 };
    let tail_len = size - position;
    if tail_len == 64 {
        compress3(&mut cv, &load_at(inputs, position), count, 64, block_flags);
    } else if tail_len == 32 {
        compress3(
            &mut cv,
            &load32_at(inputs, position),
            count,
            32,
            block_flags,
        );
    } else {
        let blocks = padded_at(inputs, position);
        compress3(
            &mut cv,
            &lanes::load(core::array::from_fn(|i| &blocks[i])),
            count,
            tail_len,
            block_flags,
        );
    }
    cv
}

// The packed path covers up to two chunks, including partial and whole-block
// messages. Larger messages keep the upstream tree and backend selection.
fn hash3_four<const FLAGS: u32>(
    keys: [[u32; 8]; 4],
    inputs: [&[u8]; 4],
    outputs: &mut [[u8; 32]; 4],
) {
    // All three instantiations are selected at compile time. Keyed hashing
    // packs independent keys here, retaining its original matrix-call shape.
    // Only derive4 uses DERIVE_KEY_MATERIAL and passes [context_words; 4].
    let key_vectors = if FLAGS == 0 {
        IV.map(Four::splat)
    } else if FLAGS == DERIVE_KEY_MATERIAL {
        keys[0].map(Four::splat)
    } else {
        lanes::pack(&keys)
    };
    let size = inputs[0].len();
    let cv = if size <= 1024 {
        chunk3_four(key_vectors, inputs, 0, FLAGS, true)
    } else {
        let left = chunk3_four(
            key_vectors,
            core::array::from_fn(|i| &inputs[i][..1024]),
            0,
            FLAGS,
            false,
        );
        let right = chunk3_four(
            key_vectors,
            core::array::from_fn(|i| &inputs[i][1024..]),
            1,
            FLAGS,
            false,
        );
        let mut cv = key_vectors;
        let m = core::array::from_fn(|i| if i < 8 { left[i] } else { right[i - 8] });
        compress3(&mut cv, &m, 0, 64, FLAGS | PARENT | ROOT);
        cv
    };
    lanes::store(&cv, outputs);
}

/// Four ordinary BLAKE3 hashes with one independent message per SIMD lane.
/// Unequal or >2048-byte messages use four upstream complete-message calls.
pub fn blake3_hash4(inputs: [&[u8]; 4], outputs: &mut [[u8; 32]; 4]) {
    if !equal_lengths(inputs) || inputs[0].len() > 2048 {
        for i in 0..4 {
            outputs[i] = *blake3::hash(inputs[i]).as_bytes();
        }
        return;
    }
    hash3_four::<0>([IV; 4], inputs, outputs);
}

/// Four standard keyed BLAKE3 hashes; the four fixed 32-byte keys may differ.
pub fn blake3_keyed_hash4(keys: [&[u8; 32]; 4], inputs: [&[u8]; 4], outputs: &mut [[u8; 32]; 4]) {
    if !equal_lengths(inputs) || inputs[0].len() > 2048 {
        for i in 0..4 {
            outputs[i] = *blake3::keyed_hash(keys[i], inputs[i]).as_bytes();
        }
        return;
    }
    let key_words = keys.map(|key| {
        core::array::from_fn(|i| u32::from_le_bytes(key[i * 4..i * 4 + 4].try_into().unwrap()))
    });
    hash3_four::<KEYED_HASH>(key_words, inputs, outputs);
}

/// Standard BLAKE3 derive-key with retained context hashing. This stores only
/// the standard context key, not a cached result for any key material.
#[derive(Clone)]
pub struct Blake3DeriveKey {
    context_key: [u8; 32],
}

impl Blake3DeriveKey {
    // Only crate-owned, independently checked public context constants use
    // this constructor. Arbitrary key bytes are not a valid derive context.
    pub(crate) const fn from_context_key(context_key: [u8; 32]) -> Self {
        Self { context_key }
    }

    pub fn new(context: &str) -> Self {
        Self {
            context_key: blake3::hazmat::hash_derive_key_context(context),
        }
    }

    pub fn derive(&self, input: &[u8]) -> [u8; 32] {
        let mut hasher = blake3::Hasher::new_from_context_key(&self.context_key);
        hasher.update(input);
        *hasher.finalize().as_bytes()
    }

    /// Exact standard derive-key for one complete 64-byte material block.
    /// The sole block is both chunk start/end and the root, at counter zero.
    pub fn derive64(&self, input: &[u8; 64]) -> [u8; 32] {
        let mut cv = core::array::from_fn(|i| {
            u32::from_le_bytes(self.context_key[i * 4..i * 4 + 4].try_into().unwrap())
        });
        blake3::platform::Platform::detect().compress_in_place(
            &mut cv,
            input,
            64,
            0,
            (DERIVE_KEY_MATERIAL | CHUNK_START | CHUNK_END | ROOT) as u8,
        );
        let output = bytes(&cv);
        cv.zeroize();
        output
    }

    /// Four standard derive-key operations for borrowed secret32 || user_id32
    /// materials under this context. Construct with `new(application_domain)`
    /// using the application's public purpose-specific domain. Retaining this
    /// object reuses only that public domain hash, never user secret state.
    /// All input pairs are independent, and all four complete outputs are
    /// written. Uses the same direct typed-load kernel as the fixed example.
    #[inline(never)]
    pub fn derive_parts4(
        &self,
        secrets: [&[u8; 32]; 4],
        user_ids: [&[u8; 32]; 4],
        outputs: &mut [[u8; 32]; 4],
    ) {
        let words = core::array::from_fn(|i| {
            u32::from_le_bytes(self.context_key[i * 4..i * 4 + 4].try_into().unwrap())
        });
        user_derive4::derive_parts4_with_words(words, secrets, user_ids, outputs);
    }

    pub fn derive4(&self, inputs: [&[u8]; 4], outputs: &mut [[u8; 32]; 4]) {
        if !equal_lengths(inputs) || inputs[0].len() > 2048 {
            for i in 0..4 {
                outputs[i] = self.derive(inputs[i]);
            }
            return;
        }
        let words = core::array::from_fn(|i| {
            u32::from_le_bytes(self.context_key[i * 4..i * 4 + 4].try_into().unwrap())
        });
        hash3_four::<DERIVE_KEY_MATERIAL>([words; 4], inputs, outputs);
    }
}

impl Drop for Blake3DeriveKey {
    fn drop(&mut self) {
        self.context_key.zeroize();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blake2::digest::{KeyInit, Mac};
    use blake2::{Blake2s256, Blake2sMac256, Digest};
    use std::{vec, vec::Vec};

    fn reference2(key: &[u8], input: &[u8]) -> [u8; 32] {
        if key.is_empty() {
            return Blake2s256::digest(input).into();
        }
        let mut state = <Blake2sMac256 as KeyInit>::new_from_slice(key).unwrap();
        Mac::update(&mut state, input);
        state.finalize().into_bytes().into()
    }

    fn decode(hex: &str) -> Vec<u8> {
        if hex == "-" {
            return vec![];
        }
        hex.as_bytes()
            .chunks_exact(2)
            .map(|pair| {
                let nibble = |c: u8| {
                    if c.is_ascii_digit() {
                        c - b'0'
                    } else {
                        c - b'a' + 10
                    }
                };
                nibble(pair[0]) * 16 + nibble(pair[1])
            })
            .collect()
    }

    #[test]
    fn official_blake2s_vectors_direct_and_packed() {
        for line in include_str!("../tests/vectors/blake2s-official.txt").lines() {
            let fields: Vec<_> = line.split_whitespace().collect();
            let key = decode(fields[0]);
            let input = decode(fields[1]);
            let expected = decode(fields[2]);
            assert_eq!(
                blake2s_direct_keyed(&key, &input).unwrap().as_slice(),
                expected
            );
            let prepared = Blake2sDirectKey::new(&key).unwrap();
            assert_eq!(prepared.tag(&input).as_slice(), expected);
            let mut out = [[0; 32]; 4];
            blake2s_keyed_hash4([&key; 4], [&input; 4], &mut out).unwrap();
            assert!(out.iter().all(|actual| actual.as_slice() == expected));
            blake2s_prepared_hash4([&prepared; 4], [&input; 4], &mut out);
            assert!(out.iter().all(|actual| actual.as_slice() == expected));
        }
    }

    #[test]
    fn official_blake3_vectors_all_packed_modes() {
        let key = *b"whats the Elvish word for friend";
        let context = "BLAKE3 2019-12-27 16:29:52 test vectors context";
        let prepared = Blake3DeriveKey::new(context);
        for line in include_str!("../tests/vectors/blake3-official.txt").lines() {
            let fields: Vec<_> = line.split_whitespace().collect();
            let n: usize = fields[0].parse().unwrap();
            let input: Vec<_> = (0..n).map(|i| (i % 251) as u8).collect();
            assert_eq!(
                blake3::hash_portable(&input).as_bytes().as_slice(),
                &decode(fields[1])[..32]
            );
            assert_eq!(
                blake3::keyed_hash_portable(&key, &input)
                    .as_bytes()
                    .as_slice(),
                &decode(fields[2])[..32]
            );
            assert_eq!(
                blake3::derive_key_portable(context, &input).as_slice(),
                &decode(fields[3])[..32]
            );
            let mut out = [[0; 32]; 4];
            blake3_hash4([&input; 4], &mut out);
            assert!(
                out.iter()
                    .all(|actual| actual.as_slice() == &decode(fields[1])[..32])
            );
            blake3_keyed_hash4([&key; 4], [&input; 4], &mut out);
            assert!(
                out.iter()
                    .all(|actual| actual.as_slice() == &decode(fields[2])[..32])
            );
            prepared.derive4([&input; 4], &mut out);
            assert!(
                out.iter()
                    .all(|actual| actual.as_slice() == &decode(fields[3])[..32])
            );
            assert_eq!(prepared.derive(&input).as_slice(), &decode(fields[3])[..32]);
        }
    }

    #[test]
    fn differential_all_lengths_keys_and_stream_partitions() {
        let context = "newstack BLAKE candidate differential 2026-10-25";
        let derived = Blake3DeriveKey::new(context);
        let sizes: Vec<_> = (0..=260)
            .chain([511, 512, 513, 1023, 1024, 1025, 2047, 2048, 2049, 8192])
            .collect();
        for n in sizes {
            let inputs: [Vec<u8>; 4] = core::array::from_fn(|lane| {
                (0..n)
                    .map(|i| ((i * 137 + lane * 37) % 251) as u8)
                    .collect()
            });
            let refs = core::array::from_fn(|i| inputs[i].as_slice());
            let mut out = [[0; 32]; 4];
            blake2s_hash4(refs, &mut out);
            for i in 0..4 {
                assert_eq!(out[i], reference2(&[], refs[i]));
                assert_eq!(out[i], blake2s_direct(refs[i]));
            }
            for key_len in [0, 1, 16, 31, 32] {
                let keys: [Vec<u8>; 4] = core::array::from_fn(|lane| {
                    (0..key_len).map(|i| (i * 17 + lane * 19) as u8).collect()
                });
                let key_refs = core::array::from_fn(|i| keys[i].as_slice());
                let prepared: [_; 4] = keys
                    .each_ref()
                    .map(|key| Blake2sDirectKey::new(key).unwrap());
                blake2s_keyed_hash4(key_refs, refs, &mut out).unwrap();
                for i in 0..4 {
                    let expected = reference2(key_refs[i], refs[i]);
                    assert_eq!(out[i], expected, "len{n} key{key_len} lane{i}");
                    assert_eq!(
                        blake2s_direct_keyed(key_refs[i], refs[i]).unwrap(),
                        expected
                    );
                    assert_eq!(prepared[i].tag(refs[i]), expected);
                }
                blake2s_prepared_hash4(prepared.each_ref(), refs, &mut out);
                for i in 0..4 {
                    assert_eq!(out[i], reference2(key_refs[i], refs[i]));
                }
            }
            blake3_hash4(refs, &mut out);
            for i in 0..4 {
                assert_eq!(out[i], *blake3::hash(refs[i]).as_bytes());
            }
            let keys: [[u8; 32]; 4] =
                core::array::from_fn(|lane| core::array::from_fn(|i| (i + lane * 61) as u8));
            blake3_keyed_hash4(keys.each_ref(), refs, &mut out);
            for i in 0..4 {
                let expected = *blake3::keyed_hash(&keys[i], refs[i]).as_bytes();
                assert_eq!(out[i], expected);
                for step in [1, 63, 64, 65, 511, 1023] {
                    let mut stream = blake3::Hasher::new_keyed_portable(&keys[i]);
                    for part in refs[i].chunks(step) {
                        stream.update(part);
                    }
                    assert_eq!(*stream.finalize().as_bytes(), expected);
                }
            }
            derived.derive4(refs, &mut out);
            for i in 0..4 {
                assert_eq!(out[i], blake3::derive_key(context, refs[i]));
            }
        }
    }

    #[test]
    fn unequal_lengths_and_invalid_keys_do_not_cross_lanes() {
        let inputs: [&[u8]; 4] = [b"", b"a", &[7; 65], &[9; 2049]];
        let keys: [&[u8]; 4] = [&[], &[1], &[2; 16], &[3; 32]];
        let mut out = [[0; 32]; 4];
        blake2s_keyed_hash4(keys, inputs, &mut out).unwrap();
        for i in 0..4 {
            assert_eq!(out[i], reference2(keys[i], inputs[i]));
        }
        let prepared: [_; 4] = keys.map(|key| Blake2sDirectKey::new(key).unwrap());
        blake2s_prepared_hash4(prepared.each_ref(), inputs, &mut out);
        for i in 0..4 {
            assert_eq!(out[i], reference2(keys[i], inputs[i]));
        }
        blake3_hash4(inputs, &mut out);
        for i in 0..4 {
            assert_eq!(out[i], *blake3::hash(inputs[i]).as_bytes());
        }
        let snapshot = out;
        assert_eq!(
            blake2s_keyed_hash4([&[], &[1], &[2; 33], &[3; 32]], inputs, &mut out),
            Err(crate::Error::InvalidKey)
        );
        assert_eq!(out, snapshot);
        assert!(matches!(
            Blake2sDirectKey::new(&[0; 33]),
            Err(crate::Error::InvalidKey)
        ));
        assert_eq!(
            blake2s_direct_keyed(&[0; 33], b"abc"),
            Err(crate::Error::InvalidKey)
        );
    }
}
