//! Byte-aligned sponge. The private callers supply one or two equal-length
//! streams. Positions, indexing and rotation counts depend only on public data.
use super::permutation::{Word, permute};
use zeroize::Zeroize;

#[derive(Clone)]
pub(super) struct Sponge<W: Word<L>, const L: usize, const RATE: usize> {
    state: [W; 25],
    pos: usize,
}

impl<W: Word<L>, const L: usize, const RATE: usize> Default for Sponge<W, L, RATE> {
    fn default() -> Self {
        Self {
            state: [W::default(); 25],
            pos: 0,
        }
    }
}

impl<W: Word<L>, const L: usize, const RATE: usize> Drop for Sponge<W, L, RATE> {
    fn drop(&mut self) {
        self.state.zeroize();
        self.pos.zeroize();
    }
}

impl<W: Word<L>, const L: usize, const RATE: usize> Sponge<W, L, RATE> {
    // No staging block. XOR little-endian whole words directly into the rate
    // and handle at most seven leading/trailing bytes at a split update.
    pub(super) fn absorb(&mut self, inputs: [&[u8]; L]) {
        let mut i = 0;
        while i < inputs[0].len() {
            let slot = &mut self.state[self.pos / 8];
            if self.pos.is_multiple_of(8) && inputs[0].len() - i >= 8 {
                *slot = *slot
                    ^ W::pack(inputs.map(|s| u64::from_le_bytes(s[i..i + 8].try_into().unwrap())));
                i += 8;
                self.pos += 8;
            } else {
                let shift = 8 * (self.pos % 8);
                *slot = *slot ^ W::pack(inputs.map(|s| (s[i] as u64) << shift));
                i += 1;
                self.pos += 1;
            }
            if self.pos == RATE {
                permute(&mut self.state);
                self.pos = 0;
            }
        }
    }

    pub(super) fn finalize(&mut self, suffix: u8) {
        // Each suffix includes the first padding bit. Both XORs apply even
        // when there is just one byte left in the rate.
        let slot = &mut self.state[self.pos / 8];
        *slot = *slot ^ W::pack([(suffix as u64) << (8 * (self.pos % 8)); L]);
        let last = &mut self.state[RATE / 8 - 1];
        *last = *last ^ W::pack([1 << 63; L]);
        permute(&mut self.state);
        self.pos = 0;
    }

    pub(super) fn squeeze(&mut self, mut outputs: [&mut [u8]; L]) {
        let mut i = 0;
        while i < outputs[0].len() {
            // An exact-rate read leaves pos == RATE. Defer that permutation
            // until the caller requests at least one more byte.
            if self.pos == RATE {
                permute(&mut self.state);
                self.pos = 0;
            }
            let words = self.state[self.pos / 8].unpack();
            if self.pos.is_multiple_of(8) && outputs[0].len() - i >= 8 {
                for (out, word) in outputs.iter_mut().zip(words) {
                    out[i..i + 8].copy_from_slice(&word.to_le_bytes());
                }
                self.pos += 8;
                i += 8;
            } else {
                for (out, word) in outputs.iter_mut().zip(words) {
                    out[i] = (word >> (8 * (self.pos % 8))) as u8;
                }
                self.pos += 1;
                i += 1;
            }
        }
    }

    // One-block inputs have known lane indices, padding and no previous state.
    // Keep the generic path available for any larger fixed array too.
    #[inline]
    pub(super) fn fixed<const N: usize, const M: usize>(
        inputs: [&[u8; N]; L],
        outputs: &mut [[u8; M]; L],
        suffix: u8,
    ) {
        let mut sponge = Self::default();
        if N < RATE {
            for i in 0..N / 8 {
                sponge.state[i] = W::pack(
                    inputs.map(|s| u64::from_le_bytes(s[8 * i..8 * i + 8].try_into().unwrap())),
                );
            }
            for i in N / 8 * 8..N {
                let word = W::pack(inputs.map(|s| (s[i] as u64) << (8 * (i % 8))));
                sponge.state[N / 8] = sponge.state[N / 8] ^ word;
            }
            sponge.pos = N;
        } else {
            sponge.absorb(inputs.map(|s| s.as_slice()));
        }
        sponge.finalize(suffix);
        if M <= RATE && M.is_multiple_of(8) {
            for i in 0..M / 8 {
                for (out, word) in outputs.iter_mut().zip(sponge.state[i].unpack()) {
                    out[8 * i..8 * i + 8].copy_from_slice(&word.to_le_bytes());
                }
            }
        } else {
            sponge.squeeze(outputs.each_mut().map(|s| s.as_mut_slice()));
        }
    }
}
