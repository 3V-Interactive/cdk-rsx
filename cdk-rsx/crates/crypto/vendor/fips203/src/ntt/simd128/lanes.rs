//! Named Wasm SIMD128 operations plus their exact native lane semantics.
//! Unsafe memory access is restricted to eight consecutive transparent u16
//! coefficients inside a 256-coefficient array, or an exact eight-i16 table.
use crate::types::Z;
#[cfg(target_arch = "wasm32")]
use core::arch::wasm32::*;
#[cfg(target_arch = "wasm64")]
use core::arch::wasm64::*;
#[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
pub(super) type V8 = v128;
#[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
pub(super) type V8 = [i16; 8];
#[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
#[cfg(not(feature = "simd128-q15"))]
pub(super) type V4 = v128;
#[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
#[cfg(not(feature = "simd128-q15"))]
pub(super) type V4 = [i32; 4];

macro_rules! binary16 {
    ($name:ident, $wasm:ident, $native:expr) => {
        #[inline]
        #[cfg_attr(
            any(target_arch = "wasm32", target_arch = "wasm64"),
            target_feature(enable = "simd128")
        )]
        pub(super) fn $name(a: V8, b: V8) -> V8 {
            #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
            {
                $wasm(a, b)
            }
            #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
            {
                core::array::from_fn(|i| ($native)(a[i], b[i]))
            }
        }
    };
}
binary16!(add16, i16x8_add, i16::wrapping_add);
binary16!(sub16, i16x8_sub, i16::wrapping_sub);
binary16!(mul16, i16x8_mul, i16::wrapping_mul);
binary16!(and16, v128_and, |a: i16, b: i16| a & b);
binary16!(lt16, i16x8_lt, |a: i16, b: i16| -i16::from(a < b));

#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(super) fn splat(value: i16) -> V8 {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        i16x8_splat(value)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        [value; 8]
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(super) fn from_array(value: &[i16; 8]) -> V8 {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        unsafe { v128_load(value.as_ptr().cast()) }
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        *value
    }
}
#[cfg(test)]
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(super) fn to_array(value: V8) -> [i16; 8] {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        let mut out = [0; 8];
        unsafe { v128_store(out.as_mut_ptr().cast(), value) };
        out
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        value
    }
}
#[inline]
#[allow(clippy::cast_possible_wrap)] // canonical coefficients < 3329 < i16::MAX
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(super) fn load(poly: &[Z; 256], at: usize) -> V8 {
    debug_assert!(at + 8 <= 256);
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    // Z is repr(transparent) u16. All callers use public fixed bounds with
    // at+8<=256. v128_load permits unaligned input; it reads exactly 16 bytes.
    {
        unsafe { v128_load(poly.as_ptr().add(at).cast()) }
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        core::array::from_fn(|i| poly[at + i].0 as i16)
    }
}
#[inline]
#[allow(clippy::cast_sign_loss)] // every stored SIMD result is canonical
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(super) fn store(poly: &mut [Z; 256], at: usize, value: V8) {
    debug_assert!(at + 8 <= 256);
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    // Same transparent layout and bounds as load; the sole mutable borrow
    // owns this array, and no borrowed pointer escapes this write.
    {
        unsafe { v128_store(poly.as_mut_ptr().add(at).cast(), value) };
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        for i in 0..8 {
            poly[at + i].0 = value[i] as u16;
        }
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
#[cfg(not(feature = "simd128-q15"))]
pub(super) fn extmul_low(a: V8, b: V8) -> V4 {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        i32x4_extmul_low_i16x8(a, b)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        core::array::from_fn(|i| i32::from(a[i]) * i32::from(b[i]))
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
#[cfg(not(feature = "simd128-q15"))]
pub(super) fn extmul_high(a: V8, b: V8) -> V4 {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        i32x4_extmul_high_i16x8(a, b)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        core::array::from_fn(|i| i32::from(a[i + 4]) * i32::from(b[i + 4]))
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
#[cfg(not(feature = "simd128-q15"))]
pub(super) fn sub32(a: V4, b: V4) -> V4 {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        i32x4_sub(a, b)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        core::array::from_fn(|i| a[i].wrapping_sub(b[i]))
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
#[cfg(not(feature = "simd128-q15"))]
pub(super) fn shr32<const BITS: u32>(a: V4) -> V4 {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        i32x4_shr(a, BITS)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        core::array::from_fn(|i| a[i] >> BITS)
    }
}
#[inline]
#[allow(clippy::cast_possible_truncation)] // exact Wasm signed saturation semantics
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
#[cfg(not(feature = "simd128-q15"))]
pub(super) fn narrow(low: V4, high: V4) -> V8 {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        i16x8_narrow_i32x4(low, high)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        core::array::from_fn(|i| {
            let x = if i < 4 { low[i] } else { high[i - 4] };
            x.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16
        })
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(super) fn select(a: V8, b: V8, mask: V8) -> V8 {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        v128_bitselect(a, b, mask)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        core::array::from_fn(|i| (a[i] & mask[i]) | (b[i] & !mask[i]))
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(super) fn shuffle<
    const A: usize,
    const B: usize,
    const C: usize,
    const D: usize,
    const E: usize,
    const F: usize,
    const G: usize,
    const H: usize,
>(
    a: V8,
    b: V8,
) -> V8 {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        i16x8_shuffle::<A, B, C, D, E, F, G, H>(a, b)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        let indices = [A, B, C, D, E, F, G, H];
        core::array::from_fn(|i| {
            let at = indices[i];
            if at < 8 { a[at] } else { b[at - 8] }
        })
    }
}

#[cfg(feature = "simd128-q15")]
#[inline]
#[allow(clippy::cast_possible_truncation)] // exact Wasm signed saturation semantics
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(super) fn q15_mul(a: V8, b: V8) -> V8 {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        i16x8_q15mulr_sat(a, b)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        core::array::from_fn(|i| {
            let rounded = (i32::from(a[i]) * i32::from(b[i]) + (1 << 14)) >> 15;
            rounded.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16
        })
    }
}
#[cfg(feature = "simd128-q15")]
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(super) fn shr16<const BITS: u32>(a: V8) -> V8 {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        i16x8_shr(a, BITS)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        core::array::from_fn(|i| a[i] >> BITS)
    }
}
