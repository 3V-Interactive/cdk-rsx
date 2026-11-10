//! Fixed-size SHA256 carriers for ordinary HMAC/HKDF, with the same rounds.
//! All branches and indices depend only on public lengths or fixed positions.
use super::PreparedHmacSha256;
use crate::{INITIAL256, sha256::compress256_words};
use zeroize::Zeroize;

#[inline(always)]
fn word(input: &[u8], index: usize) -> u32 {
    let offset = index * 4;
    u32::from_be_bytes([
        input[offset],
        input[offset + 1],
        input[offset + 2],
        input[offset + 3],
    ])
}

fn encode(words: &[u32; 8]) -> [u8; 32] {
    let mut output = [0; 32];
    for (word, bytes) in words.iter().zip(output.chunks_exact_mut(4)) {
        bytes.copy_from_slice(&word.to_be_bytes());
    }
    output
}

impl PreparedHmacSha256 {
    pub fn new(key: &[u8]) -> Self {
        if let Ok(key) = <&[u8; 32]>::try_from(key) {
            let mut words = core::array::from_fn(|index| word(key, index));
            let prepared = Self::from_key_words(&words);
            words.zeroize();
            prepared
        } else {
            Self::new_general(key)
        }
    }

    // The first eight key words are followed by eight zero words before the
    // standard ipad/opad XOR. Construct those schedules without a byte pad.
    pub(super) fn from_key_words(key: &[u32; 8]) -> Self {
        let mut inner = INITIAL256;
        compress256_words(
            &mut inner,
            [
                key[0] ^ 0x36363636,
                key[1] ^ 0x36363636,
                key[2] ^ 0x36363636,
                key[3] ^ 0x36363636,
                key[4] ^ 0x36363636,
                key[5] ^ 0x36363636,
                key[6] ^ 0x36363636,
                key[7] ^ 0x36363636,
                0x36363636,
                0x36363636,
                0x36363636,
                0x36363636,
                0x36363636,
                0x36363636,
                0x36363636,
                0x36363636,
            ],
        );
        let mut outer = INITIAL256;
        compress256_words(
            &mut outer,
            [
                key[0] ^ 0x5c5c5c5c,
                key[1] ^ 0x5c5c5c5c,
                key[2] ^ 0x5c5c5c5c,
                key[3] ^ 0x5c5c5c5c,
                key[4] ^ 0x5c5c5c5c,
                key[5] ^ 0x5c5c5c5c,
                key[6] ^ 0x5c5c5c5c,
                key[7] ^ 0x5c5c5c5c,
                0x5c5c5c5c,
                0x5c5c5c5c,
                0x5c5c5c5c,
                0x5c5c5c5c,
                0x5c5c5c5c,
                0x5c5c5c5c,
                0x5c5c5c5c,
                0x5c5c5c5c,
            ],
        );
        Self { inner, outer }
    }

    fn finish_inner(&self, inner: &[u32; 8]) -> [u32; 8] {
        let mut outer = self.outer;
        compress256_words(
            &mut outer,
            [
                inner[0], inner[1], inner[2], inner[3], inner[4], inner[5], inner[6], inner[7],
                0x80000000, 0, 0, 0, 0, 0, 0, 768,
            ],
        );
        outer
    }

    // The returned words are the result, not retained state. Callers erase them
    // after encoding a tag or preparing the next HKDF context.
    pub(super) fn tag_words32(&self, input: &[u8; 32]) -> [u32; 8] {
        let mut inner = self.inner;
        compress256_words(
            &mut inner,
            [
                word(input, 0),
                word(input, 1),
                word(input, 2),
                word(input, 3),
                word(input, 4),
                word(input, 5),
                word(input, 6),
                word(input, 7),
                0x80000000,
                0,
                0,
                0,
                0,
                0,
                0,
                768,
            ],
        );
        let output = self.finish_inner(&inner);
        inner.zeroize();
        output
    }

    pub fn tag(&self, input: &[u8]) -> [u8; 32] {
        if let Ok(input) = <&[u8; 32]>::try_from(input) {
            let mut words = self.tag_words32(input);
            let output = encode(&words);
            words.zeroize();
            output
        } else {
            self.tag_general(input)
        }
    }

    // The caller guarantees input.len() <= 54, so input || suffix plus SHA256
    // padding fits in one block after the HMAC ipad block. Packing words
    // directly avoids an initialized streaming tail and its later byte clear.
    pub(super) fn tag_short_suffix(&self, input: &[u8], suffix: u8) -> [u8; 32] {
        debug_assert!(input.len() <= 54);
        let mut schedule = [0u32; 16];
        let mut chunks = input.chunks_exact(4);
        for (index, bytes) in chunks.by_ref().enumerate() {
            schedule[index] = u32::from_be_bytes(bytes.try_into().expect("word"));
        }
        let remainder = chunks.remainder();
        let mut last = (suffix as u32) << (24 - remainder.len() * 8);
        for (index, byte) in remainder.iter().enumerate() {
            last |= (*byte as u32) << (24 - index * 8);
        }
        schedule[input.len() / 4] = last;
        last.zeroize();
        let padding = input.len() + 1;
        schedule[padding / 4] |= 0x80 << (24 - (padding % 4) * 8);
        schedule[15] = ((64 + padding) * 8) as u32;
        let mut inner = self.inner;
        compress256_words(&mut inner, schedule);
        schedule.zeroize();
        let mut words = self.finish_inner(&inner);
        inner.zeroize();
        let output = encode(&words);
        words.zeroize();
        output
    }
}
