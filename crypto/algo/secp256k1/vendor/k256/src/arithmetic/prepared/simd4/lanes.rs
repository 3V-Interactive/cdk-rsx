// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Existing Wasm SIMD128 operations and a checked native four-lane model.
#[cfg(all(target_family = "wasm", target_feature = "simd128"))]
#[cfg(target_arch = "wasm32")]
use core::arch::wasm32::*;
#[cfg(all(target_arch = "wasm64", target_feature = "simd128"))]
use core::arch::wasm64::*;
use core::ops::{Add, AddAssign, BitAnd, BitOr, BitXor, Mul, Shr, ShrAssign, Sub};

#[derive(Clone, Copy)]
pub(super) struct Word(
    #[cfg(all(target_family = "wasm", target_feature = "simd128"))] v128,
    #[cfg(not(all(target_family = "wasm", target_feature = "simd128")))] [u32; 4],
);
#[derive(Clone, Copy)]
pub(super) struct Wide(
    #[cfg(all(target_family = "wasm", target_feature = "simd128"))] v128,
    #[cfg(all(target_family = "wasm", target_feature = "simd128"))] v128,
    #[cfg(not(all(target_family = "wasm", target_feature = "simd128")))] [u64; 4],
);
impl Word {
    #[inline(always)]
    pub(super) fn from(a: [u32; 4]) -> Self {
        #[cfg(all(target_family = "wasm", target_feature = "simd128"))]
        {
            Self(u32x4(a[0], a[1], a[2], a[3]))
        }
        #[cfg(not(all(target_family = "wasm", target_feature = "simd128")))]
        {
            Self(a)
        }
    }
    #[inline(always)]
    pub(super) fn splat(a: u32) -> Self {
        #[cfg(all(target_family = "wasm", target_feature = "simd128"))]
        {
            Self(u32x4_splat(a))
        }
        #[cfg(not(all(target_family = "wasm", target_feature = "simd128")))]
        {
            Self([a; 4])
        }
    }
    pub(super) fn array(self) -> [u32; 4] {
        #[cfg(all(target_family = "wasm", target_feature = "simd128"))]
        {
            [
                u32x4_extract_lane::<0>(self.0),
                u32x4_extract_lane::<1>(self.0),
                u32x4_extract_lane::<2>(self.0),
                u32x4_extract_lane::<3>(self.0),
            ]
        }
        #[cfg(not(all(target_family = "wasm", target_feature = "simd128")))]
        {
            self.0
        }
    }
    #[inline(always)]
    pub(super) fn eq(self, b: Self) -> Self {
        #[cfg(all(target_family = "wasm", target_feature = "simd128"))]
        {
            Self(i32x4_eq(self.0, b.0))
        }
        #[cfg(not(all(target_family = "wasm", target_feature = "simd128")))]
        {
            Self(core::array::from_fn(|i| {
                if self.0[i] == b.0[i] { u32::MAX } else { 0 }
            }))
        }
    }
    #[inline(always)]
    pub(super) fn gt(self, b: Self) -> Self {
        #[cfg(all(target_family = "wasm", target_feature = "simd128"))]
        {
            Self(u32x4_gt(self.0, b.0))
        }
        #[cfg(not(all(target_family = "wasm", target_feature = "simd128")))]
        {
            Self(core::array::from_fn(|i| {
                if self.0[i] > b.0[i] { u32::MAX } else { 0 }
            }))
        }
    }
    #[inline(always)]
    pub(super) fn bits(self) -> u8 {
        #[cfg(all(target_family = "wasm", target_feature = "simd128"))]
        {
            i32x4_bitmask(self.0) as u8
        }
        #[cfg(not(all(target_family = "wasm", target_feature = "simd128")))]
        {
            (0..4).fold(0, |m, i| m | (((self.0[i] >> 31) as u8) << i))
        }
    }
    #[inline(always)]
    pub(super) fn mask(bits: u8) -> Self {
        Self::from(core::array::from_fn(|i| {
            0u32.wrapping_sub(u32::from(bits & (1 << i) != 0))
        }))
    }
    #[inline(always)]
    pub(super) fn select(a: Self, b: Self, mask: Self) -> Self {
        #[cfg(all(target_family = "wasm", target_feature = "simd128"))]
        {
            Self(v128_bitselect(b.0, a.0, mask.0))
        }
        #[cfg(not(all(target_family = "wasm", target_feature = "simd128")))]
        {
            Self(core::array::from_fn(|i| {
                (a.0[i] & !mask.0[i]) | (b.0[i] & mask.0[i])
            }))
        }
    }
    #[inline(always)]
    pub(super) fn mul_small(self, n: u32) -> Self {
        #[cfg(all(target_family = "wasm", target_feature = "simd128"))]
        {
            Self(i32x4_mul(self.0, u32x4_splat(n)))
        }
        #[cfg(not(all(target_family = "wasm", target_feature = "simd128")))]
        {
            Self(
                self.0
                    .map(|a| a.checked_mul(n).expect("radix26 magnitude bound")),
            )
        }
    }
    #[inline(always)]
    pub(super) fn shl(self, n: u32) -> Self {
        #[cfg(all(target_family = "wasm", target_feature = "simd128"))]
        {
            Self(i32x4_shl(self.0, n))
        }
        #[cfg(not(all(target_family = "wasm", target_feature = "simd128")))]
        {
            Self(self.0.map(|a| a << n))
        }
    }
    #[inline(always)]
    pub(super) fn widen(self) -> Wide {
        #[cfg(all(target_family = "wasm", target_feature = "simd128"))]
        {
            Wide(
                u64x2_extend_low_u32x4(self.0),
                u64x2_extend_high_u32x4(self.0),
            )
        }
        #[cfg(not(all(target_family = "wasm", target_feature = "simd128")))]
        {
            Wide(self.0.map(u64::from))
        }
    }
}
macro_rules! word_op {
    ($trait:ident, $method:ident, $intr:ident, $native:expr) => {
        impl $trait for Word {
            type Output = Self;
            #[inline(always)]
            fn $method(self, b: Self) -> Self {
                #[cfg(all(target_family = "wasm", target_feature = "simd128"))]
                {
                    Self($intr(self.0, b.0))
                }
                #[cfg(not(all(target_family = "wasm", target_feature = "simd128")))]
                {
                    Self(core::array::from_fn(|i| ($native)(self.0[i], b.0[i])))
                }
            }
        }
    };
}
word_op!(Add, add, i32x4_add, |a: u32, b: u32| a
    .checked_add(b)
    .expect("radix26 addition bound"));
word_op!(Sub, sub, i32x4_sub, |a: u32, b: u32| a
    .checked_sub(b)
    .expect("radix26 subtraction bound"));
word_op!(BitAnd, bitand, v128_and, |a: u32, b: u32| a & b);
word_op!(BitOr, bitor, v128_or, |a: u32, b: u32| a | b);
word_op!(BitXor, bitxor, v128_xor, |a: u32, b: u32| a ^ b);
impl Shr<u32> for Word {
    type Output = Self;
    #[inline(always)]
    fn shr(self, n: u32) -> Self {
        #[cfg(all(target_family = "wasm", target_feature = "simd128"))]
        {
            Self(u32x4_shr(self.0, n))
        }
        #[cfg(not(all(target_family = "wasm", target_feature = "simd128")))]
        {
            Self(self.0.map(|a| a >> n))
        }
    }
}
impl Mul for Word {
    type Output = Wide;
    #[inline(always)]
    fn mul(self, b: Self) -> Wide {
        #[cfg(all(target_family = "wasm", target_feature = "simd128"))]
        {
            Wide(
                u64x2_extmul_low_u32x4(self.0, b.0),
                u64x2_extmul_high_u32x4(self.0, b.0),
            )
        }
        #[cfg(not(all(target_family = "wasm", target_feature = "simd128")))]
        {
            Wide(core::array::from_fn(|i| {
                u64::from(self.0[i]) * u64::from(b.0[i])
            }))
        }
    }
}
impl Wide {
    #[inline(always)]
    pub(super) fn narrow(self) -> Word {
        #[cfg(all(target_family = "wasm", target_feature = "simd128"))]
        {
            Word(i32x4_shuffle::<0, 2, 4, 6>(self.0, self.1))
        }
        #[cfg(not(all(target_family = "wasm", target_feature = "simd128")))]
        {
            Word(self.0.map(|a| a as u32))
        }
    }
}
impl Add for Wide {
    type Output = Self;
    #[inline(always)]
    fn add(self, b: Self) -> Self {
        #[cfg(all(target_family = "wasm", target_feature = "simd128"))]
        {
            Self(i64x2_add(self.0, b.0), i64x2_add(self.1, b.1))
        }
        #[cfg(not(all(target_family = "wasm", target_feature = "simd128")))]
        {
            Self(core::array::from_fn(|i| {
                self.0[i]
                    .checked_add(b.0[i])
                    .expect("interleaved carry schedule u64 bound")
            }))
        }
    }
}
impl AddAssign for Wide {
    #[inline(always)]
    fn add_assign(&mut self, b: Self) {
        *self = *self + b;
    }
}
impl BitAnd<u64> for Wide {
    type Output = Self;
    #[inline(always)]
    fn bitand(self, n: u64) -> Self {
        #[cfg(all(target_family = "wasm", target_feature = "simd128"))]
        {
            Self(
                v128_and(self.0, u64x2_splat(n)),
                v128_and(self.1, u64x2_splat(n)),
            )
        }
        #[cfg(not(all(target_family = "wasm", target_feature = "simd128")))]
        {
            Self(self.0.map(|a| a & n))
        }
    }
}
impl Shr<u32> for Wide {
    type Output = Self;
    #[inline(always)]
    fn shr(self, n: u32) -> Self {
        #[cfg(all(target_family = "wasm", target_feature = "simd128"))]
        {
            Self(u64x2_shr(self.0, n), u64x2_shr(self.1, n))
        }
        #[cfg(not(all(target_family = "wasm", target_feature = "simd128")))]
        {
            Self(self.0.map(|a| a >> n))
        }
    }
}
impl ShrAssign<u32> for Wide {
    #[inline(always)]
    fn shr_assign(&mut self, n: u32) {
        *self = *self >> n;
    }
}
impl Mul<u64> for Wide {
    type Output = Self;
    #[inline(always)]
    fn mul(self, n: u64) -> Self {
        #[cfg(all(target_family = "wasm", target_feature = "simd128"))]
        {
            if n.is_power_of_two() {
                Self(
                    i64x2_shl(self.0, n.trailing_zeros()),
                    i64x2_shl(self.1, n.trailing_zeros()),
                )
            } else {
                Self(
                    i64x2_mul(self.0, u64x2_splat(n)),
                    i64x2_mul(self.1, u64x2_splat(n)),
                )
            }
        }
        #[cfg(not(all(target_family = "wasm", target_feature = "simd128")))]
        {
            Self(self.0.map(|a| {
                a.checked_mul(n)
                    .expect("interleaved reduction product u64 bound")
            }))
        }
    }
}
