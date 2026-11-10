//! Four schedules for consecutive message blocks. Native lanes are an oracle.
//! No lane contains a second message or an independent chaining state.

#[cfg(all(target_arch = "wasm32", feature = "wasm-simd"))]
use core::arch::wasm32 as simd;
#[cfg(all(target_arch = "wasm64", feature = "wasm-simd"))]
use core::arch::wasm64 as simd;

#[cfg(all(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    feature = "wasm-simd"
))]
#[derive(Clone, Copy)]
pub(super) struct U4(simd::v128);

#[cfg(not(all(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    feature = "wasm-simd"
)))]
#[derive(Clone, Copy)]
pub(super) struct U4([u32; 4]);

impl U4 {
    #[inline(always)]
    pub(super) fn add(self, rhs: Self) -> Self {
        #[cfg(all(
            any(target_arch = "wasm32", target_arch = "wasm64"),
            feature = "wasm-simd"
        ))]
        {
            Self(simd::i32x4_add(self.0, rhs.0))
        }
        #[cfg(not(all(
            any(target_arch = "wasm32", target_arch = "wasm64"),
            feature = "wasm-simd"
        )))]
        {
            Self(core::array::from_fn(|i| self.0[i].wrapping_add(rhs.0[i])))
        }
    }

    #[inline(always)]
    pub(super) fn add_constant(self, k: u32) -> Self {
        #[cfg(all(
            any(target_arch = "wasm32", target_arch = "wasm64"),
            feature = "wasm-simd"
        ))]
        {
            Self(simd::i32x4_add(self.0, simd::u32x4_splat(k)))
        }
        #[cfg(not(all(
            any(target_arch = "wasm32", target_arch = "wasm64"),
            feature = "wasm-simd"
        )))]
        {
            Self(self.0.map(|x| x.wrapping_add(k)))
        }
    }

    #[inline(always)]
    pub(super) fn sigma0(self) -> Self {
        #[cfg(all(
            any(target_arch = "wasm32", target_arch = "wasm64"),
            feature = "wasm-simd"
        ))]
        {
            use simd::{i32x4_shl as shl, u32x4_shr as shr, v128_xor as xor};
            let x = self.0;
            // The two halves of each rotate are disjoint, so XOR also joins them.
            Self(xor(
                xor(xor(shr(x, 7), shl(x, 25)), xor(shr(x, 18), shl(x, 14))),
                shr(x, 3),
            ))
        }
        #[cfg(not(all(
            any(target_arch = "wasm32", target_arch = "wasm64"),
            feature = "wasm-simd"
        )))]
        {
            Self(
                self.0
                    .map(|x| x.rotate_right(7) ^ x.rotate_right(18) ^ (x >> 3)),
            )
        }
    }

    #[inline(always)]
    pub(super) fn sigma1(self) -> Self {
        #[cfg(all(
            any(target_arch = "wasm32", target_arch = "wasm64"),
            feature = "wasm-simd"
        ))]
        {
            use simd::{i32x4_shl as shl, u32x4_shr as shr, v128_xor as xor};
            let x = self.0;
            Self(xor(
                xor(xor(shr(x, 17), shl(x, 15)), xor(shr(x, 19), shl(x, 13))),
                shr(x, 10),
            ))
        }
        #[cfg(not(all(
            any(target_arch = "wasm32", target_arch = "wasm64"),
            feature = "wasm-simd"
        )))]
        {
            Self(
                self.0
                    .map(|x| x.rotate_right(17) ^ x.rotate_right(19) ^ (x >> 10)),
            )
        }
    }

    #[inline(always)]
    pub(super) fn lane<const LANE: usize>(self) -> u32 {
        #[cfg(all(
            any(target_arch = "wasm32", target_arch = "wasm64"),
            feature = "wasm-simd"
        ))]
        {
            simd::u32x4_extract_lane::<LANE>(self.0)
        }
        #[cfg(not(all(
            any(target_arch = "wasm32", target_arch = "wasm64"),
            feature = "wasm-simd"
        )))]
        {
            self.0[LANE]
        }
    }
}

// Load four contiguous words from each block. The last four shuffles combine
// transposition and big-endian decoding, so there are no scalar byte swaps.
#[inline(always)]
pub(super) fn load<const OFFSET: usize>(input: &[u8; 256]) -> (U4, U4, U4, U4) {
    debug_assert!(OFFSET <= 48);
    #[cfg(all(
        any(target_arch = "wasm32", target_arch = "wasm64"),
        feature = "wasm-simd"
    ))]
    {
        use simd::{i8x16_shuffle as shuffle, v128_load};
        // Every caller uses OFFSET in {0,16,32,48}; four 16-byte ranges lie
        // wholly inside the borrowed four-block carrier. Unaligned loads are valid.
        let (a, b, c, d) = unsafe {
            let p = input.as_ptr();
            (
                v128_load(p.add(OFFSET).cast()),
                v128_load(p.add(OFFSET + 64).cast()),
                v128_load(p.add(OFFSET + 128).cast()),
                v128_load(p.add(OFFSET + 192).cast()),
            )
        };
        let ab0 = shuffle::<0, 1, 2, 3, 16, 17, 18, 19, 4, 5, 6, 7, 20, 21, 22, 23>(a, b);
        let ab1 = shuffle::<8, 9, 10, 11, 24, 25, 26, 27, 12, 13, 14, 15, 28, 29, 30, 31>(a, b);
        let cd0 = shuffle::<0, 1, 2, 3, 16, 17, 18, 19, 4, 5, 6, 7, 20, 21, 22, 23>(c, d);
        let cd1 = shuffle::<8, 9, 10, 11, 24, 25, 26, 27, 12, 13, 14, 15, 28, 29, 30, 31>(c, d);
        (
            U4(shuffle::<
                3,
                2,
                1,
                0,
                7,
                6,
                5,
                4,
                19,
                18,
                17,
                16,
                23,
                22,
                21,
                20,
            >(ab0, cd0)),
            U4(shuffle::<
                11,
                10,
                9,
                8,
                15,
                14,
                13,
                12,
                27,
                26,
                25,
                24,
                31,
                30,
                29,
                28,
            >(ab0, cd0)),
            U4(shuffle::<
                3,
                2,
                1,
                0,
                7,
                6,
                5,
                4,
                19,
                18,
                17,
                16,
                23,
                22,
                21,
                20,
            >(ab1, cd1)),
            U4(shuffle::<
                11,
                10,
                9,
                8,
                15,
                14,
                13,
                12,
                27,
                26,
                25,
                24,
                31,
                30,
                29,
                28,
            >(ab1, cd1)),
        )
    }
    #[cfg(not(all(
        any(target_arch = "wasm32", target_arch = "wasm64"),
        feature = "wasm-simd"
    )))]
    {
        let word = |offset| {
            U4(core::array::from_fn(|lane| {
                let i = lane * 64 + OFFSET + offset;
                u32::from_be_bytes(input[i..i + 4].try_into().expect("word"))
            }))
        };
        (word(0), word(4), word(8), word(12))
    }
}
