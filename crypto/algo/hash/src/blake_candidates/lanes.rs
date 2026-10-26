//! Four independent messages in SIMD lanes, with a native lane model for tests.
//!
//! The transpose and byte-rotation layout follows the pinned BLAKE3 1.8.7
//! `src/wasm32_simd.rs` (CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception).
//! See `provenance/blake-candidates.json`. No input pointer outlives this call.

pub(super) trait Word: Copy {
    fn splat(word: u32) -> Self;
    fn add(self, other: Self) -> Self;
    fn xor(self, other: Self) -> Self;
    fn ror<const N: u32>(self) -> Self;
}

impl Word for u32 {
    #[inline(always)]
    fn splat(word: u32) -> Self {
        word
    }
    #[inline(always)]
    fn add(self, other: Self) -> Self {
        self.wrapping_add(other)
    }
    #[inline(always)]
    fn xor(self, other: Self) -> Self {
        self ^ other
    }
    #[inline(always)]
    fn ror<const N: u32>(self) -> Self {
        self.rotate_right(N)
    }
}

#[cfg(not(all(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    feature = "wasm-simd"
)))]
mod selected {
    use super::Word;

    #[derive(Clone, Copy)]
    pub(crate) struct Four([u32; 4]);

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
        fn ror<const N: u32>(self) -> Self {
            Self(self.0.map(|word| word.rotate_right(N)))
        }
    }

    pub(crate) fn pack(words: &[[u32; 8]; 4]) -> [Four; 8] {
        core::array::from_fn(|w| Four(core::array::from_fn(|i| words[i][w])))
    }

    pub(crate) fn load(blocks: [&[u8; 64]; 4]) -> [Four; 16] {
        core::array::from_fn(|w| {
            Four(core::array::from_fn(|i| {
                u32::from_le_bytes(blocks[i][w * 4..w * 4 + 4].try_into().unwrap())
            }))
        })
    }

    pub(crate) fn load32(blocks: [&[u8; 32]; 4]) -> [Four; 16] {
        core::array::from_fn(|w| {
            if w < 8 {
                Four(core::array::from_fn(|i| {
                    u32::from_le_bytes(blocks[i][w * 4..w * 4 + 4].try_into().unwrap())
                }))
            } else {
                Four::splat(0)
            }
        })
    }

    #[inline(always)]
    pub(crate) fn load32_into(blocks: [&[u8; 32]; 4], output: &mut [Four; 8]) {
        for (w, word) in output.iter_mut().enumerate() {
            *word = Four(core::array::from_fn(|lane| {
                u32::from_le_bytes(blocks[lane][w * 4..w * 4 + 4].try_into().unwrap())
            }));
        }
    }

    pub(crate) fn store(words: &[Four; 8], outputs: &mut [[u8; 32]; 4]) {
        for (w, vector) in words.iter().enumerate() {
            for (i, word) in vector.0.iter().enumerate() {
                outputs[i][w * 4..w * 4 + 4].copy_from_slice(&word.to_le_bytes());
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
        fn ror<const N: u32>(self) -> Self {
            Self(match N {
                16 => i8x16_shuffle::<2, 3, 0, 1, 6, 7, 4, 5, 10, 11, 8, 9, 14, 15, 12, 13>(
                    self.0, self.0,
                ),
                8 => i8x16_shuffle::<1, 2, 3, 0, 5, 6, 7, 4, 9, 10, 11, 8, 13, 14, 15, 12>(
                    self.0, self.0,
                ),
                _ => v128_or(u32x4_shr(self.0, N), u32x4_shl(self.0, 32 - N)),
            })
        }
    }

    #[inline(always)]
    fn transpose(a: [v128; 4]) -> [v128; 4] {
        let ab0 = i32x4_shuffle::<0, 4, 1, 5>(a[0], a[1]);
        let ab1 = i32x4_shuffle::<2, 6, 3, 7>(a[0], a[1]);
        let cd0 = i32x4_shuffle::<0, 4, 1, 5>(a[2], a[3]);
        let cd1 = i32x4_shuffle::<2, 6, 3, 7>(a[2], a[3]);
        [
            i64x2_shuffle::<0, 2>(ab0, cd0),
            i64x2_shuffle::<1, 3>(ab0, cd0),
            i64x2_shuffle::<0, 2>(ab1, cd1),
            i64x2_shuffle::<1, 3>(ab1, cd1),
        ]
    }

    pub(crate) fn pack(words: &[[u32; 8]; 4]) -> [Four; 8] {
        let mut out = [Four::splat(0); 8];
        for group in 0..2 {
            // SAFETY: each key contains eight u32 words. Each load covers
            // exactly four of them; v128_load permits unaligned pointers.
            let rows = core::array::from_fn(|i| unsafe {
                v128_load(words[i].as_ptr().add(4 * group).cast())
            });
            let packed = transpose(rows);
            for i in 0..4 {
                out[group * 4 + i] = Four(packed[i]);
            }
        }
        out
    }

    pub(crate) fn load(blocks: [&[u8; 64]; 4]) -> [Four; 16] {
        let mut out = [Four::splat(0); 16];
        for group in 0..4 {
            // SAFETY: the borrowed arrays each contain 64 bytes and each
            // unaligned load covers only the selected 16-byte quarter.
            let rows = core::array::from_fn(|i| unsafe {
                v128_load(blocks[i].as_ptr().add(16 * group).cast())
            });
            let packed = transpose(rows);
            for i in 0..4 {
                out[group * 4 + i] = Four(packed[i]);
            }
        }
        out
    }

    pub(crate) fn load32(blocks: [&[u8; 32]; 4]) -> [Four; 16] {
        let mut out = [Four::splat(0); 16];
        for group in 0..2 {
            // SAFETY: each 32-byte input has exactly two 16-byte quarters.
            // The remaining message words stay zero without a padded copy.
            let rows = core::array::from_fn(|i| unsafe {
                v128_load(blocks[i].as_ptr().add(16 * group).cast())
            });
            let packed = transpose(rows);
            for i in 0..4 {
                out[group * 4 + i] = Four(packed[i]);
            }
        }
        out
    }

    #[inline(always)]
    pub(crate) fn load32_into(blocks: [&[u8; 32]; 4], output: &mut [Four; 8]) {
        for group in 0..2 {
            // SAFETY: each typed input contains two complete16-byte halves.
            // v128_load permits unaligned pointers and stays within that input.
            let rows = core::array::from_fn(|lane| unsafe {
                v128_load(blocks[lane].as_ptr().add(16 * group).cast())
            });
            for (i, vector) in transpose(rows).into_iter().enumerate() {
                output[group * 4 + i] = Four(vector);
            }
        }
    }

    pub(crate) fn store(words: &[Four; 8], outputs: &mut [[u8; 32]; 4]) {
        for group in 0..2 {
            let packed = transpose(core::array::from_fn(|i| words[group * 4 + i].0));
            for i in 0..4 {
                // SAFETY: each output has two disjoint 16-byte halves and
                // v128_store accepts the possibly unaligned byte pointer.
                unsafe { v128_store(outputs[i].as_mut_ptr().add(group * 16).cast(), packed[i]) };
            }
        }
    }
}

pub(super) use selected::{Four, load, load32, load32_into, pack, store};
