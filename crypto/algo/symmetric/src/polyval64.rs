//! Prepared-key form of RustCrypto POLYVAL 0.6.2's constant-time soft64 backend.
//!
//! The multiplication and reduction are adapted from `src/backend/soft64.rs`,
//! source commit 4e7d04f7c8e44f634ada8c673c8cb1672a64d374. That implementation
//! derives from BearSSL `ghash_ctmul64.c`, copyright (c) 2016 Thomas Pornin.
//! MIT OR Apache-2.0; licenses and source hashes are retained in provenance/.
//! Local changes prepare the key's reversed/masked words once, borrow that key
//! during hashing, and use two u64 words for the GHASH conversion.
//!
//! No secret-indexed table, secret branch, u128 product or allocation is used.

use zeroize::Zeroize;

/// Prepared POLYVAL key using the established software 64-bit arithmetic.
/// This is key-equivalent material, erased on drop.
pub struct PolyvalPrepared64 {
    words: [[u64; 4]; 6],
}

impl PolyvalPrepared64 {
    pub fn new(key: &[u8; 16]) -> Self {
        Self::from_words(
            u64::from_le_bytes(key[..8].try_into().expect("fixed key")),
            u64::from_le_bytes(key[8..].try_into().expect("fixed key")),
        )
    }

    fn from_words(low: u64, high: u64) -> Self {
        let reversed_low = low.reverse_bits();
        let reversed_high = high.reverse_bits();
        Self {
            words: [
                split(low),
                split(high),
                split(low ^ high),
                split(reversed_low),
                split(reversed_high),
                split(reversed_low ^ reversed_high),
            ],
        }
    }

    /// Complete blocks only; no AEAD padding or length block is added.
    pub fn hash_blocks(&self, blocks: &[[u8; 16]]) -> [u8; 16] {
        let mut hash = Hash64::<false>::new(self);
        for block in blocks {
            hash.update(block);
        }
        hash.finish()
    }

    #[inline]
    fn multiply(&self, low: u64, high: u64) -> [u64; 2] {
        let z0 = bmul(low, &self.words[0]);
        let z1 = bmul(high, &self.words[1]);
        let z2 = bmul(low ^ high, &self.words[2]) ^ z0 ^ z1;
        let z0h = bmul(low.reverse_bits(), &self.words[3]);
        let z1h = bmul(high.reverse_bits(), &self.words[4]);
        let z2h = bmul((low ^ high).reverse_bits(), &self.words[5]) ^ z0h ^ z1h;

        let v0 = z0;
        let v1 = (z0h.reverse_bits() >> 1) ^ z2 ^ (v0 << 63) ^ (v0 << 62) ^ (v0 << 57);
        let v2 = z1
            ^ (z2h.reverse_bits() >> 1)
            ^ v0
            ^ (v0 >> 1)
            ^ (v0 >> 2)
            ^ (v0 >> 7)
            ^ (v1 << 63)
            ^ (v1 << 62)
            ^ (v1 << 57);
        let v3 = (z1h.reverse_bits() >> 1) ^ v1 ^ (v1 >> 1) ^ (v1 >> 2) ^ (v1 >> 7);
        [v2, v3]
    }
}

impl Drop for PolyvalPrepared64 {
    fn drop(&mut self) {
        self.words.zeroize();
    }
}

/// GHASH using RFC 8452 Appendix A's POLYVAL conversion and a prepared key.
pub struct GHashPrepared64(pub(crate) PolyvalPrepared64);

impl GHashPrepared64 {
    pub fn new(key: &[u8; 16]) -> Self {
        // ByteReverse then mulX_POLYVAL, expressed without a u128 shift helper.
        let low = u64::from_be_bytes(key[8..].try_into().expect("fixed key"));
        let high = u64::from_be_bytes(key[..8].try_into().expect("fixed key"));
        let carry = high >> 63;
        Self(PolyvalPrepared64::from_words(
            (low << 1) ^ carry,
            ((high << 1) | (low >> 63)) ^ (carry << 63) ^ (carry << 62) ^ (carry << 57),
        ))
    }

    /// Complete blocks only; no AEAD padding or length block is added.
    pub fn hash_blocks(&self, blocks: &[[u8; 16]]) -> [u8; 16] {
        let mut hash = Hash64::<true>::new(&self.0);
        for block in blocks {
            hash.update(block);
        }
        hash.finish()
    }
}

pub(crate) struct Hash64<'a, const GHASH: bool> {
    key: &'a PolyvalPrepared64,
    state: [u64; 2],
}

impl<'a, const GHASH: bool> Hash64<'a, GHASH> {
    pub(crate) fn new(key: &'a PolyvalPrepared64) -> Self {
        Self { key, state: [0; 2] }
    }

    #[inline]
    pub(crate) fn update(&mut self, block: &[u8; 16]) {
        let [low, high] = if GHASH {
            [
                u64::from_be_bytes(block[8..].try_into().expect("fixed block")),
                u64::from_be_bytes(block[..8].try_into().expect("fixed block")),
            ]
        } else {
            [
                u64::from_le_bytes(block[..8].try_into().expect("fixed block")),
                u64::from_le_bytes(block[8..].try_into().expect("fixed block")),
            ]
        };
        self.state = self.key.multiply(self.state[0] ^ low, self.state[1] ^ high);
    }

    pub(crate) fn update_padded(&mut self, data: &[u8]) {
        let mut blocks = data.chunks_exact(16);
        for block in &mut blocks {
            self.update(block.try_into().expect("whole block"));
        }
        let tail = blocks.remainder();
        if !tail.is_empty() {
            let mut block = [0; 16];
            block[..tail.len()].copy_from_slice(tail);
            self.update(&block);
            block.zeroize();
        }
    }

    pub(crate) fn finish(self) -> [u8; 16] {
        let mut output = [0; 16];
        if GHASH {
            output[..8].copy_from_slice(&self.state[1].to_be_bytes());
            output[8..].copy_from_slice(&self.state[0].to_be_bytes());
        } else {
            output[..8].copy_from_slice(&self.state[0].to_le_bytes());
            output[8..].copy_from_slice(&self.state[1].to_le_bytes());
        }
        output
    }
}

impl<const GHASH: bool> Drop for Hash64<'_, GHASH> {
    fn drop(&mut self) {
        self.state.zeroize();
    }
}

#[inline(always)]
fn split(word: u64) -> [u64; 4] {
    [
        word & 0x1111_1111_1111_1111,
        word & 0x2222_2222_2222_2222,
        word & 0x4444_4444_4444_4444,
        word & 0x8888_8888_8888_8888,
    ]
}

#[inline(always)]
fn bmul(word: u64, key: &[u64; 4]) -> u64 {
    let [x0, x1, x2, x3] = split(word);
    let [y0, y1, y2, y3] = *key;
    let z0 = x0.wrapping_mul(y0) ^ x1.wrapping_mul(y3) ^ x2.wrapping_mul(y2) ^ x3.wrapping_mul(y1);
    let z1 = x0.wrapping_mul(y1) ^ x1.wrapping_mul(y0) ^ x2.wrapping_mul(y3) ^ x3.wrapping_mul(y2);
    let z2 = x0.wrapping_mul(y2) ^ x1.wrapping_mul(y1) ^ x2.wrapping_mul(y0) ^ x3.wrapping_mul(y3);
    let z3 = x0.wrapping_mul(y3) ^ x1.wrapping_mul(y2) ^ x2.wrapping_mul(y1) ^ x3.wrapping_mul(y0);
    (z0 & 0x1111_1111_1111_1111)
        | (z1 & 0x2222_2222_2222_2222)
        | (z2 & 0x4444_4444_4444_4444)
        | (z3 & 0x8888_8888_8888_8888)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prepared_arithmetic_matches_both_upstream_hashes() {
        for seed in 0u64..100 {
            let key =
                ((seed as u128).wrapping_mul(0x809ea7592f9374f19298e12371e128d1)).to_le_bytes();
            let blocks: std::vec::Vec<_> = (0..129u128)
                .map(|n| {
                    (n.wrapping_mul(0xf1e298923867f1294d174be13fc98727) ^ seed as u128)
                        .to_le_bytes()
                })
                .collect();
            for len in [0, 1, 2, 7, 8, 31, 32, 127, 128, 129] {
                assert_eq!(
                    PolyvalPrepared64::new(&key).hash_blocks(&blocks[..len]),
                    crate::polyval(&key, &blocks[..len])
                );
                assert_eq!(
                    GHashPrepared64::new(&key).hash_blocks(&blocks[..len]),
                    crate::ghash(&key, &blocks[..len])
                );
            }
        }
    }
}
