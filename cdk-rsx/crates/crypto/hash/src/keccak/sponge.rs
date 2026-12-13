//! Byte-aligned sponge. The private callers supply one or two equal-length
//! streams. Positions, indexing and rotation counts depend only on public data.
use super::permutation::{Word, permute, permute_paired, permute_prefix};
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
            if W::SIMD && self.pos == 0 && outputs[0].len() - i >= RATE {
                self.write_block(
                    outputs
                        .each_mut()
                        .map(|s| (&mut s[i..i + RATE]).try_into().unwrap()),
                );
                self.pos = RATE;
                i += RATE;
                continue;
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

    // Use one fixed-offset store sequence per rate across all input lengths.
    #[inline(never)]
    fn write_block(&self, outputs: [&mut [u8; RATE]; L]) {
        Self::write_words(&self.state[..RATE / 8], outputs);
    }

    // The fixed input has a whole number of words. Each call starts
    // at word zero and covers at most one rate block.
    #[inline(always)]
    fn absorb_words(&mut self, inputs: [&[u8]; L]) {
        let chunks = inputs.map(|s| s.as_chunks::<8>().0);
        for (i, word) in self.state[..chunks[0].len()].iter_mut().enumerate() {
            *word = *word ^ W::pack(chunks.map(|s| u64::from_le_bytes(s[i])));
        }
    }

    // Pack the final partial word and suffix together. Even when N is a
    // multiple of eight there is a separate slot for the suffix.
    #[inline(always)]
    fn pack_padded<const N: usize>(words: &mut [W], inputs: [&[u8; N]; L], suffix: u8) {
        for i in 0..N / 8 {
            words[i] = W::pack(
                inputs.map(|s| u64::from_le_bytes(s[8 * i..8 * i + 8].try_into().unwrap())),
            );
        }
        words[N / 8] = W::pack(inputs.map(|s| {
            let mut tail = [0; 8];
            tail[..N % 8].copy_from_slice(&s[N / 8 * 8..]);
            tail[N % 8] = suffix;
            u64::from_le_bytes(tail)
        }));
    }

    #[inline(always)]
    fn write_words<const M: usize>(words: &[W], mut outputs: [&mut [u8; M]; L]) {
        for (i, word) in words.iter().enumerate() {
            for (out, x) in outputs.iter_mut().zip(word.unpack()) {
                out[8 * i..8 * i + 8].copy_from_slice(&x.to_le_bytes());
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
        // SLH-DSA and leanSPHINCS only need the first two or four words.
        // Leave the remaining rate and capacity implicit until permutation.
        let short = W::SIMD || (L == 1 && cfg!(target_family = "wasm"));
        if short && RATE == 136 && N <= 80 && (M == 16 || M == 32) {
            let mut prefix = [W::default(); 11];
            Self::pack_padded(&mut prefix, inputs, suffix);
            permute_prefix(&mut prefix);
            Self::write_words(&prefix[..M / 8], outputs.each_mut());
            prefix.zeroize();
            return;
        }
        // ML-DSA matrix expansion consumes five complete SHAKE128 blocks.
        // Keep the paired words live between blocks and store each lane
        // directly into the caller's output. No sixth permutation is due.
        if W::SIMD && RATE == 168 && N == 34 && M == 5 * RATE {
            let mut state = [W::default(); 25];
            Self::pack_padded(&mut state, inputs, suffix);
            state[RATE / 8 - 1] = W::pack([1 << 63; L]);
            let mut blocks = outputs
                .each_mut()
                .map(|s| s.as_chunks_mut::<RATE>().0.iter_mut());
            for _ in 0..M / RATE {
                permute_paired(&mut state);
                Self::write_words(
                    &state[..RATE / 8],
                    blocks.each_mut().map(|s| s.next().unwrap()),
                );
            }
            state.zeroize();
            return;
        }
        let mut sponge = Self::default();
        if N < RATE {
            Self::pack_padded(&mut sponge.state, inputs, suffix);
            let last = &mut sponge.state[RATE / 8 - 1];
            *last = *last ^ W::pack([1 << 63; L]);
            permute(&mut sponge.state);
        } else {
            if W::SIMD && N.is_multiple_of(8) {
                for block in 0..N / RATE {
                    sponge.absorb_words(inputs.map(|s| &s.as_chunks::<RATE>().0[block][..]));
                    permute(&mut sponge.state);
                }
                sponge.absorb_words(inputs.map(|s| s.as_chunks::<RATE>().1));
                sponge.pos = N % RATE;
            } else {
                sponge.absorb(inputs.map(|s| s.as_slice()));
            }
            sponge.finalize(suffix);
        }
        if M <= RATE && M.is_multiple_of(8) {
            Self::write_words(&sponge.state[..M / 8], outputs.each_mut());
        } else {
            sponge.squeeze(outputs.each_mut().map(|s| s.as_mut_slice()));
        }
    }
}
