//! Fixed byte permutations for the SIMD AES linear layer.
//! Scalar u128 emulation is a correctness backend, not an IC cost control.

use core::ops::{BitAnd, BitXor, Shl, Shr};
use zeroize::DefaultIsZeroes;
#[cfg(target_arch = "wasm32")]
use core::arch::wasm32 as simd;
#[cfg(target_arch = "wasm64")]
use core::arch::wasm64 as simd;

#[derive(Clone, Copy)]
pub(super) struct V(
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))] simd::v128,
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))] u128,
);

impl Default for V {
    #[inline(always)]
    fn default() -> Self {
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        { Self(simd::u64x2(0, 0)) }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        { Self(0) }
    }
}
// V is Copy and its Default is the all-zero vector. zeroize's blanket
// implementation overwrites it with a volatile whole-value zero write.
impl DefaultIsZeroes for V {}

impl V {
    #[inline(always)]
    pub(super) fn load(bytes: &[u8; 16]) -> Self {
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        { Self(simd::u64x2(
            u64::from_le_bytes(bytes[..8].try_into().unwrap()),
            u64::from_le_bytes(bytes[8..].try_into().unwrap()),
        )) }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        { Self(u128::from_le_bytes(*bytes)) }
    }

    #[inline(always)]
    pub(super) fn store(self, out: &mut [u8; 16]) {
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        {
            out[..8].copy_from_slice(&simd::u64x2_extract_lane::<0>(self.0).to_le_bytes());
            out[8..].copy_from_slice(&simd::u64x2_extract_lane::<1>(self.0).to_le_bytes());
        }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        { *out = self.0.to_le_bytes(); }
    }

    #[inline(always)]
    pub(super) fn splat(byte: u8) -> Self {
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        { Self(simd::u8x16_splat(byte)) }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        { Self(u128::from_le_bytes([byte; 16])) }
    }

    /// Register-only byte lookup. All 16 table bytes are independent of secrets.
    #[cfg(feature = "simd128-vpaes")]
    #[inline(always)]
    pub(super) fn swizzle(self, indices: Self) -> Self {
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        { Self(simd::i8x16_swizzle(self.0, indices.0)) }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        {
            // Native correctness emulation keeps a fixed public table scan;
            // no address or loop bound depends on a secret index.
            let table = self.0.to_le_bytes();
            let selected = indices.0.to_le_bytes();
            let output = core::array::from_fn(|lane| {
                let mut byte = 0u8;
                for index in 0..16 {
                    let difference = u16::from(selected[lane] ^ index as u8);
                    let mask = (difference.wrapping_sub(1) >> 8) as u8;
                    byte ^= table[index] & mask;
                }
                byte
            });
            Self(u128::from_le_bytes(output))
        }
    }

    #[cfg(feature = "simd128-vpaes")]
    #[inline(always)]
    pub(super) fn xtime(self) -> Self {
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        {
            let high = simd::i8x16_lt(self.0, simd::i8x16_splat(0));
            Self(simd::v128_xor(
                simd::i8x16_add(self.0, self.0),
                simd::v128_and(high, simd::u8x16_splat(0x1b)),
            ))
        }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        {
            let bytes = self.0.to_le_bytes();
            Self(u128::from_le_bytes(bytes.map(|x| (x << 1) ^ (0u8.wrapping_sub(x >> 7) & 0x1b))))
        }
    }

    #[cfg(feature = "simd128-vpaes")]
    #[inline(always)]
    pub(super) fn shift_rows_1(self) -> Self {
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        { Self(simd::i8x16_shuffle::<0, 5, 10, 15, 4, 9, 14, 3, 8, 13, 2, 7, 12, 1, 6, 11>(self.0, self.0)) }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        {
            let b = self.0.to_le_bytes();
            Self(u128::from_le_bytes([b[0], b[5], b[10], b[15], b[4], b[9], b[14], b[3], b[8], b[13], b[2], b[7], b[12], b[1], b[6], b[11]]))
        }
    }

    #[cfg(feature = "simd128-vpaes")]
    #[inline(always)]
    pub(super) fn shift_rows_3(self) -> Self {
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        { Self(simd::i8x16_shuffle::<0, 13, 10, 7, 4, 1, 14, 11, 8, 5, 2, 15, 12, 9, 6, 3>(self.0, self.0)) }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        {
            let b = self.0.to_le_bytes();
            Self(u128::from_le_bytes([b[0], b[13], b[10], b[7], b[4], b[1], b[14], b[11], b[8], b[5], b[2], b[15], b[12], b[9], b[6], b[3]]))
        }
    }

    #[inline(always)]
    pub(super) fn rotate_1_0(self) -> Self {
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        { Self(simd::i8x16_shuffle::<1, 2, 3, 0, 5, 6, 7, 4, 9, 10, 11, 8, 13, 14, 15, 12>(self.0, self.0)) }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        {
            let b = self.0.to_le_bytes();
            Self(u128::from_le_bytes([b[1], b[2], b[3], b[0], b[5], b[6], b[7], b[4], b[9], b[10], b[11], b[8], b[13], b[14], b[15], b[12]]))
        }
    }

    #[inline(always)]
    pub(super) fn rotate_2_0(self) -> Self {
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        { Self(simd::i8x16_shuffle::<2, 3, 0, 1, 6, 7, 4, 5, 10, 11, 8, 9, 14, 15, 12, 13>(self.0, self.0)) }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        {
            let b = self.0.to_le_bytes();
            Self(u128::from_le_bytes([b[2], b[3], b[0], b[1], b[6], b[7], b[4], b[5], b[10], b[11], b[8], b[9], b[14], b[15], b[12], b[13]]))
        }
    }

    #[inline(always)]
    pub(super) fn rotate_1_1(self) -> Self {
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        { Self(simd::i8x16_shuffle::<5, 6, 7, 4, 9, 10, 11, 8, 13, 14, 15, 12, 1, 2, 3, 0>(self.0, self.0)) }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        {
            let b = self.0.to_le_bytes();
            Self(u128::from_le_bytes([b[5], b[6], b[7], b[4], b[9], b[10], b[11], b[8], b[13], b[14], b[15], b[12], b[1], b[2], b[3], b[0]]))
        }
    }

    #[inline(always)]
    pub(super) fn rotate_2_1(self) -> Self {
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        { Self(simd::i8x16_shuffle::<10, 11, 8, 9, 14, 15, 12, 13, 2, 3, 0, 1, 6, 7, 4, 5>(self.0, self.0)) }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        {
            let b = self.0.to_le_bytes();
            Self(u128::from_le_bytes([b[10], b[11], b[8], b[9], b[14], b[15], b[12], b[13], b[2], b[3], b[0], b[1], b[6], b[7], b[4], b[5]]))
        }
    }

    #[inline(always)]
    pub(super) fn rotate_1_2(self) -> Self {
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        { Self(simd::i8x16_shuffle::<9, 10, 11, 8, 13, 14, 15, 12, 1, 2, 3, 0, 5, 6, 7, 4>(self.0, self.0)) }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        {
            let b = self.0.to_le_bytes();
            Self(u128::from_le_bytes([b[9], b[10], b[11], b[8], b[13], b[14], b[15], b[12], b[1], b[2], b[3], b[0], b[5], b[6], b[7], b[4]]))
        }
    }

    #[inline(always)]
    pub(super) fn rotate_2_2(self) -> Self {
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        { Self(simd::i8x16_shuffle::<2, 3, 0, 1, 6, 7, 4, 5, 10, 11, 8, 9, 14, 15, 12, 13>(self.0, self.0)) }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        {
            let b = self.0.to_le_bytes();
            Self(u128::from_le_bytes([b[2], b[3], b[0], b[1], b[6], b[7], b[4], b[5], b[10], b[11], b[8], b[9], b[14], b[15], b[12], b[13]]))
        }
    }

    #[inline(always)]
    pub(super) fn rotate_1_3(self) -> Self {
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        { Self(simd::i8x16_shuffle::<13, 14, 15, 12, 1, 2, 3, 0, 5, 6, 7, 4, 9, 10, 11, 8>(self.0, self.0)) }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        {
            let b = self.0.to_le_bytes();
            Self(u128::from_le_bytes([b[13], b[14], b[15], b[12], b[1], b[2], b[3], b[0], b[5], b[6], b[7], b[4], b[9], b[10], b[11], b[8]]))
        }
    }

    #[inline(always)]
    pub(super) fn rotate_2_3(self) -> Self {
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        { Self(simd::i8x16_shuffle::<10, 11, 8, 9, 14, 15, 12, 13, 2, 3, 0, 1, 6, 7, 4, 5>(self.0, self.0)) }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        {
            let b = self.0.to_le_bytes();
            Self(u128::from_le_bytes([b[10], b[11], b[8], b[9], b[14], b[15], b[12], b[13], b[2], b[3], b[0], b[1], b[6], b[7], b[4], b[5]]))
        }
    }

    #[inline(always)]
    pub(super) fn final_rows(self) -> Self {
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        { Self(simd::i8x16_shuffle::<0, 9, 2, 11, 4, 13, 6, 15, 8, 1, 10, 3, 12, 5, 14, 7>(self.0, self.0)) }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        {
            let b = self.0.to_le_bytes();
            Self(u128::from_le_bytes([b[0], b[9], b[2], b[11], b[4], b[13], b[6], b[15], b[8], b[1], b[10], b[3], b[12], b[5], b[14], b[7]]))
        }
    }
}

impl BitXor for V {
    type Output = Self;
    #[inline(always)]
    fn bitxor(self, rhs: Self) -> Self {
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        { Self(simd::v128_xor(self.0, rhs.0)) }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        { Self(self.0 ^ rhs.0) }
    }
}
impl BitAnd for V {
    type Output = Self;
    #[inline(always)]
    fn bitand(self, rhs: Self) -> Self {
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        { Self(simd::v128_and(self.0, rhs.0)) }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        { Self(self.0 & rhs.0) }
    }
}
impl Shr<u32> for V {
    type Output = Self;
    #[inline(always)]
    fn shr(self, count: u32) -> Self {
        // All call sites mask off cross-byte carries immediately afterwards.
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        { Self(simd::u16x8_shr(self.0, count)) }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        { Self(self.0 >> count) }
    }
}
impl Shl<u32> for V {
    type Output = Self;
    #[inline(always)]
    fn shl(self, count: u32) -> Self {
        // Swapmove masks ensure no live bit can cross a byte boundary.
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        { Self(simd::u16x8_shl(self.0, count)) }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        { Self(self.0 << count) }
    }
}
