//! Shared pinned XXH64 for specialized collection contracts.
const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("hash.rs");

use crate::{FixedKey, NODE_BYTES, Workspace};

const P1: u64 = 0x9e37_79b1_85eb_ca87;
const P2: u64 = 0xc2b2_ae3d_27d4_eb4f;
const P3: u64 = 0x1656_67b1_9e37_79f9;
const P4: u64 = 0x85eb_ca77_c2b2_ae63;
const P5: u64 = 0x27d4_eb2f_1656_67c5;

#[inline]
fn round(acc: u64, lane: u64) -> u64 {
    acc.wrapping_add(lane.wrapping_mul(P2))
        .rotate_left(31)
        .wrapping_mul(P1)
}

#[inline]
fn avalanche(mut hash: u64) -> u64 {
    hash ^= hash >> 33;
    hash = hash.wrapping_mul(P2);
    hash ^= hash >> 29;
    hash = hash.wrapping_mul(P3);
    hash ^ (hash >> 32)
}

pub(crate) const XXH64_POLICY: [u8; 32] = crate::contract(
    "MinimaXxh64/v1",
    &[],
    &[SOURCE_POLICY, crate::MINIMA_POLICY],
);

/// Hash the exact canonical fixed encoding using the caller's workspace.
#[inline]
pub(crate) fn hash_key<K: FixedKey>(key: &K, seed: u64, workspace: &mut Workspace) -> u64 {
    const {
        assert!(K::WIDTH <= NODE_BYTES, "key exceeds shared workspace");
    }
    let encoded = &mut workspace.bytes_mut()[..K::WIDTH];
    key.encode(encoded);
    hash_encoded_key::<K>(encoded, seed)
}

/// Hash an already encoded key of exactly K::WIDTH bytes. Common fixed widths
/// take the exact short-input XXH64 path without a dynamic stripe/tail walk.
#[inline]
pub(crate) fn hash_encoded_key<K: FixedKey>(encoded: &[u8], seed: u64) -> u64 {
    match K::WIDTH {
        0 => avalanche(seed.wrapping_add(P5)),
        2 => xxh64_u16(u16::from_le_bytes(encoded.try_into().unwrap()), seed),
        4 => {
            let word = u32::from_le_bytes(encoded.try_into().unwrap());
            avalanche(
                (seed.wrapping_add(P5).wrapping_add(4) ^ u64::from(word).wrapping_mul(P1))
                    .rotate_left(23)
                    .wrapping_mul(P2)
                    .wrapping_add(P3),
            )
        }
        8 => Xxh64Word::new(u64::from_le_bytes(encoded.try_into().unwrap())).hash(seed),
        16 => Xxh64Pair::new(u64::from_le_bytes(encoded[..8].try_into().unwrap()), seed)
            .hash(u64::from_le_bytes(encoded[8..].try_into().unwrap())),
        _ => xxh64(encoded, seed),
    }
}

/// Exact XXH64 of two little-endian bytes, used by cuckoo's alternate bucket.
#[inline]
pub(crate) fn xxh64_u16(value: u16, seed: u64) -> u64 {
    let mut hash = seed.wrapping_add(P5).wrapping_add(2);
    for byte in value.to_le_bytes() {
        hash ^= u64::from(byte).wrapping_mul(P5);
        hash = hash.rotate_left(11).wrapping_mul(P1);
    }
    avalanche(hash)
}

/// Prepare the seed-independent lane round for exact eight-byte XXH64. This
/// lets Count-Min reuse it across its four independently seeded row hashes.
pub(crate) struct Xxh64Word(u64);
impl Xxh64Word {
    #[inline]
    pub(crate) fn new(value: u64) -> Self {
        Self(round(0, value))
    }

    #[inline]
    pub(crate) fn hash(&self, seed: u64) -> u64 {
        avalanche(
            (seed.wrapping_add(P5).wrapping_add(8) ^ self.0)
                .rotate_left(27)
                .wrapping_mul(P1)
                .wrapping_add(P4),
        )
    }
}

/// Exact XXH64 of two LE u64 lanes, with the invariant first lane prepared
/// once. The length is still sixteen bytes; this is not a prefix hash or a
/// different hash distribution. Only the transient intermediate is retained.
pub(crate) struct Xxh64Pair(u64);
impl Xxh64Pair {
    #[inline]
    pub(crate) fn new(first: u64, seed: u64) -> Self {
        Self(
            (seed.wrapping_add(P5).wrapping_add(16) ^ round(0, first))
                .rotate_left(27)
                .wrapping_mul(P1)
                .wrapping_add(P4),
        )
    }

    #[inline]
    pub(crate) fn hash(&self, second: u64) -> u64 {
        self.hash_prepared_second(&Xxh64Word::new(second))
    }

    /// Reuse a seed-independent second lane across multiple first-lane pairs.
    /// The complete message remains exactly sixteen encoded bytes.
    #[inline]
    pub(crate) fn hash_prepared_second(&self, second: &Xxh64Word) -> u64 {
        avalanche(
            (self.0 ^ second.0)
                .rotate_left(27)
                .wrapping_mul(P1)
                .wrapping_add(P4),
        )
    }
}

/// XXH64 implemented from the algorithm specification:
/// <https://github.com/Cyan4973/xxHash/blob/v0.8.3/doc/xxhash_spec.md>.
/// Every arithmetic operation is explicitly modulo 2^64; input lanes are LE.
pub(crate) fn xxh64(input: &[u8], seed: u64) -> u64 {
    fn lane(input: &[u8], at: usize) -> u64 {
        u64::from_le_bytes(input[at..at + 8].try_into().unwrap())
    }
    let mut at = 0;
    let mut hash = if input.len() >= 32 {
        let mut lanes = [
            seed.wrapping_add(P1).wrapping_add(P2),
            seed.wrapping_add(P2),
            seed,
            seed.wrapping_sub(P1),
        ];
        while at + 32 <= input.len() {
            for (index, acc) in lanes.iter_mut().enumerate() {
                *acc = round(*acc, lane(input, at + index * 8));
            }
            at += 32;
        }
        let mut acc = lanes[0]
            .rotate_left(1)
            .wrapping_add(lanes[1].rotate_left(7))
            .wrapping_add(lanes[2].rotate_left(12))
            .wrapping_add(lanes[3].rotate_left(18));
        for value in lanes {
            acc = (acc ^ round(0, value)).wrapping_mul(P1).wrapping_add(P4);
        }
        acc
    } else {
        seed.wrapping_add(P5)
    };
    hash = hash.wrapping_add(input.len() as u64);
    while at + 8 <= input.len() {
        hash ^= round(0, lane(input, at));
        hash = hash.rotate_left(27).wrapping_mul(P1).wrapping_add(P4);
        at += 8;
    }
    if at + 4 <= input.len() {
        let word = u32::from_le_bytes(input[at..at + 4].try_into().unwrap());
        hash ^= u64::from(word).wrapping_mul(P1);
        hash = hash.rotate_left(23).wrapping_mul(P2).wrapping_add(P3);
        at += 4;
    }
    for byte in &input[at..] {
        hash ^= u64::from(*byte).wrapping_mul(P5);
        hash = hash.rotate_left(11).wrapping_mul(P1);
    }
    avalanche(hash)
}

#[cfg(test)]
#[path = "hash_tests.rs"]
mod tests;
