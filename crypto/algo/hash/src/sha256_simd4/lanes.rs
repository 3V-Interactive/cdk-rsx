//! Four independent SHA-256 states in fixed 32-bit lanes.
//!
//! The 4x4 transpose follows our pinned BLAKE3 lane implementation, under
//! CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception. SHA-256 byte order
//! is reversed within each word at the load/store boundary.

pub(super) trait Word: Copy {
    fn splat(word: u32) -> Self;
    fn add(self, other: Self) -> Self;
    fn xor(self, other: Self) -> Self;
    fn shr<const N: u32>(self) -> Self;
    fn ror<const N: u32>(self) -> Self;
    fn choose(self, yes: Self, no: Self) -> Self;
    fn majority(self, b: Self, c: Self) -> Self;
    #[cfg(test)]
    fn is_zero(self) -> bool;
}

#[cfg(not(all(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    feature = "wasm-simd"
)))]
mod selected {
    use super::Word;

    #[derive(Clone, Copy)]
    pub(crate) struct Four(pub(super) [u32; 4]);

    impl Word for Four {
        #[inline(always)]
        fn splat(word: u32) -> Self {
            Self([word; 4])
        }
        #[inline(always)]
        fn add(self, other: Self) -> Self {
            Self(core::array::from_fn(|i| self.0[i].wrapping_add(other.0[i])))
        }
        #[inline(always)]
        fn xor(self, other: Self) -> Self {
            Self(core::array::from_fn(|i| self.0[i] ^ other.0[i]))
        }
        #[inline(always)]
        fn shr<const N: u32>(self) -> Self {
            Self(self.0.map(|word| word >> N))
        }
        #[inline(always)]
        fn ror<const N: u32>(self) -> Self {
            Self(self.0.map(|word| word.rotate_right(N)))
        }
        #[inline(always)]
        fn choose(self, yes: Self, no: Self) -> Self {
            Self(core::array::from_fn(|i| {
                no.0[i] ^ (self.0[i] & (yes.0[i] ^ no.0[i]))
            }))
        }
        #[inline(always)]
        fn majority(self, b: Self, c: Self) -> Self {
            Self(core::array::from_fn(|i| {
                (self.0[i] & b.0[i]) | ((self.0[i] | b.0[i]) & c.0[i])
            }))
        }
        #[cfg(test)]
        fn is_zero(self) -> bool {
            self.0.iter().all(|&word| word == 0)
        }
    }

    #[inline(always)]
    pub(crate) fn mask(lanes: [bool; 4]) -> Four {
        Four(lanes.map(|active| 0u32.wrapping_sub(active as u32)))
    }

    #[inline(always)]
    pub(crate) fn pack(words: &[[u32; 8]; 4]) -> [Four; 8] {
        core::array::from_fn(|word| Four(core::array::from_fn(|lane| words[lane][word])))
    }

    #[inline(always)]
    pub(crate) fn unpack(words: &[Four; 8], outputs: &mut [[u32; 8]; 4]) {
        for (lane, output) in outputs.iter_mut().enumerate() {
            for (word, vector) in words.iter().enumerate() {
                output[word] = vector.0[lane];
            }
        }
    }

    #[inline(always)]
    pub(crate) fn load(blocks: [&[u8; 64]; 4]) -> [Four; 16] {
        core::array::from_fn(|word| {
            Four(core::array::from_fn(|lane| {
                u32::from_be_bytes(blocks[lane][word * 4..word * 4 + 4].try_into().unwrap())
            }))
        })
    }

    #[inline(always)]
    pub(crate) fn load32(blocks: [&[u8; 32]; 4]) -> [Four; 8] {
        core::array::from_fn(|word| {
            Four(core::array::from_fn(|lane| {
                u32::from_be_bytes(blocks[lane][word * 4..word * 4 + 4].try_into().unwrap())
            }))
        })
    }

    #[inline(always)]
    pub(crate) fn store(words: &[Four; 8], outputs: &mut [[u8; 32]; 4]) {
        for (word, vector) in words.iter().enumerate() {
            for (lane, output) in outputs.iter_mut().enumerate() {
                output[word * 4..word * 4 + 4].copy_from_slice(&vector.0[lane].to_be_bytes());
            }
        }
    }
}

#[cfg(all(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    feature = "wasm-simd"
))]
mod selected {
    use super::Word;
    #[cfg(target_arch = "wasm32")]
    use core::arch::wasm32::*;
    #[cfg(target_arch = "wasm64")]
    use core::arch::wasm64::*;

    #[derive(Clone, Copy)]
    pub(crate) struct Four(v128);

    impl Word for Four {
        #[inline(always)]
        fn splat(word: u32) -> Self {
            Self(u32x4_splat(word))
        }
        #[inline(always)]
        fn add(self, other: Self) -> Self {
            Self(i32x4_add(self.0, other.0))
        }
        #[inline(always)]
        fn xor(self, other: Self) -> Self {
            Self(v128_xor(self.0, other.0))
        }
        #[inline(always)]
        fn shr<const N: u32>(self) -> Self {
            Self(u32x4_shr(self.0, N))
        }
        #[inline(always)]
        fn ror<const N: u32>(self) -> Self {
            Self(v128_or(u32x4_shr(self.0, N), u32x4_shl(self.0, 32 - N)))
        }
        #[inline(always)]
        fn choose(self, yes: Self, no: Self) -> Self {
            Self(v128_bitselect(yes.0, no.0, self.0))
        }
        #[inline(always)]
        fn majority(self, b: Self, c: Self) -> Self {
            // If a == c, majority is a; otherwise it is b.
            Self(v128_bitselect(b.0, self.0, v128_xor(self.0, c.0)))
        }
        #[cfg(test)]
        fn is_zero(self) -> bool {
            !v128_any_true(self.0)
        }
    }

    #[inline(always)]
    fn transpose(rows: [v128; 4]) -> [v128; 4] {
        let ab0 = i32x4_shuffle::<0, 4, 1, 5>(rows[0], rows[1]);
        let ab1 = i32x4_shuffle::<2, 6, 3, 7>(rows[0], rows[1]);
        let cd0 = i32x4_shuffle::<0, 4, 1, 5>(rows[2], rows[3]);
        let cd1 = i32x4_shuffle::<2, 6, 3, 7>(rows[2], rows[3]);
        [
            i64x2_shuffle::<0, 2>(ab0, cd0),
            i64x2_shuffle::<1, 3>(ab0, cd0),
            i64x2_shuffle::<0, 2>(ab1, cd1),
            i64x2_shuffle::<1, 3>(ab1, cd1),
        ]
    }

    #[inline(always)]
    fn swap_bytes(words: v128) -> v128 {
        i8x16_shuffle::<3, 2, 1, 0, 7, 6, 5, 4, 11, 10, 9, 8, 15, 14, 13, 12>(words, words)
    }

    #[inline(always)]
    pub(crate) fn mask(lanes: [bool; 4]) -> Four {
        let values = lanes.map(|active| 0u32.wrapping_sub(active as u32));
        // SAFETY: four u32 values provide exactly sixteen readable bytes.
        Four(unsafe { v128_load(values.as_ptr().cast()) })
    }

    #[inline(always)]
    pub(crate) fn pack(words: &[[u32; 8]; 4]) -> [Four; 8] {
        let mut out = [Four::splat(0); 8];
        for group in 0..2 {
            // SAFETY: each state contains eight u32 values, and unaligned
            // vector loads stay within the selected four-word half.
            let rows = core::array::from_fn(|lane| unsafe {
                v128_load(words[lane].as_ptr().add(group * 4).cast())
            });
            for (word, vector) in transpose(rows).into_iter().enumerate() {
                out[group * 4 + word] = Four(vector);
            }
        }
        out
    }

    #[inline(always)]
    pub(crate) fn unpack(words: &[Four; 8], outputs: &mut [[u32; 8]; 4]) {
        for group in 0..2 {
            let rows = transpose(core::array::from_fn(|word| words[group * 4 + word].0));
            for (lane, row) in rows.into_iter().enumerate() {
                // SAFETY: each output has two disjoint four-word halves.
                unsafe { v128_store(outputs[lane].as_mut_ptr().add(group * 4).cast(), row) };
            }
        }
    }

    #[inline(always)]
    fn load_words<const WORDS: usize>(blocks: [&[u8]; 4]) -> [Four; WORDS] {
        let mut out = [Four::splat(0); WORDS];
        for group in 0..WORDS / 4 {
            // SAFETY: callers provide either four 32-byte arrays (8 words)
            // or four 64-byte arrays (16 words); loads stay within each array.
            let rows = core::array::from_fn(|lane| unsafe {
                swap_bytes(v128_load(blocks[lane].as_ptr().add(group * 16).cast()))
            });
            for (word, vector) in transpose(rows).into_iter().enumerate() {
                out[group * 4 + word] = Four(vector);
            }
        }
        out
    }

    #[inline(always)]
    pub(crate) fn load(blocks: [&[u8; 64]; 4]) -> [Four; 16] {
        load_words(blocks.map(|block| block.as_slice()))
    }

    #[inline(always)]
    pub(crate) fn load32(blocks: [&[u8; 32]; 4]) -> [Four; 8] {
        load_words(blocks.map(|block| block.as_slice()))
    }

    #[inline(always)]
    pub(crate) fn store(words: &[Four; 8], outputs: &mut [[u8; 32]; 4]) {
        for group in 0..2 {
            let rows = transpose(core::array::from_fn(|word| words[group * 4 + word].0));
            for (lane, row) in rows.into_iter().enumerate() {
                // SAFETY: each digest contains two disjoint sixteen-byte
                // halves; v128_store permits unaligned output addresses.
                unsafe {
                    v128_store(
                        outputs[lane].as_mut_ptr().add(group * 16).cast(),
                        swap_bytes(row),
                    )
                };
            }
        }
    }
}

pub(super) use selected::{Four, load, load32, mask, pack, store, unpack};
