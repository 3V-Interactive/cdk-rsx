// Four independent field elements per SIMD128 vector; no point/scalar policy.
// Local adaptation of the vendored Dalek serial32 radix25.5 formulas, BSD-3-Clause.
// See SIMD128-SOURCE.json and the crate LICENSE.
#[cfg(target_arch = "wasm32")]
use core::arch::wasm32::*;
#[cfg(target_arch = "wasm64")]
use core::arch::wasm64::*;
#[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
pub(crate) type V = v128;
#[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
pub(crate) type V = [u32; 4];
#[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
type H = v128;
#[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
type H = [u64; 2];
#[derive(Clone, Copy)]
pub(crate) struct Wide(pub H, pub H);
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(crate) fn add(a: V, b: V) -> V {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        u32x4_add(a, b)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        core::array::from_fn(|i| a[i] + b[i])
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(crate) fn sub(a: V, b: V) -> V {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        u32x4_sub(a, b)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        core::array::from_fn(|i| a[i] - b[i])
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(crate) fn scale(a: V, b: u32) -> V {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        u32x4_mul(a, u32x4_splat(b))
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        core::array::from_fn(|i| a[i] * b)
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(crate) fn pack(a: [u32; 4]) -> V {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        u32x4(a[0], a[1], a[2], a[3])
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        a
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(crate) fn unpack(a: V) -> [u32; 4] {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        [
            u32x4_extract_lane::<0>(a),
            u32x4_extract_lane::<1>(a),
            u32x4_extract_lane::<2>(a),
            u32x4_extract_lane::<3>(a),
        ]
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        a
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(crate) fn choose(a: V, b: V, c: V, d: V) -> V {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        let lo = i32x4_shuffle::<0, 5, 0, 5>(a, b);
        let hi = i32x4_shuffle::<2, 7, 2, 7>(c, d);
        i32x4_shuffle::<0, 1, 4, 5>(lo, hi)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        [a[0], b[1], c[2], d[3]]
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(crate) fn widen(a: V) -> Wide {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        Wide(u64x2_extend_low_u32x4(a), u64x2_extend_high_u32x4(a))
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        Wide([a[0] as u64, a[1] as u64], [a[2] as u64, a[3] as u64])
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(crate) fn narrow(a: Wide) -> V {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        i32x4_shuffle::<0, 2, 4, 6>(a.0, a.1)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        [
            u32::try_from(a.0[0]).unwrap(),
            u32::try_from(a.0[1]).unwrap(),
            u32::try_from(a.1[0]).unwrap(),
            u32::try_from(a.1[1]).unwrap(),
        ]
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(crate) fn product(a: V, b: V) -> Wide {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        // Exact unsigned 32x32 ->64 products. Never replace with low32 mul.
        Wide(u64x2_extmul_low_u32x4(a, b), u64x2_extmul_high_u32x4(a, b))
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        Wide(
            [a[0] as u64 * b[0] as u64, a[1] as u64 * b[1] as u64],
            [a[2] as u64 * b[2] as u64, a[3] as u64 * b[3] as u64],
        )
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(crate) fn wadd(a: Wide, b: Wide) -> Wide {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        Wide(u64x2_add(a.0, b.0), u64x2_add(a.1, b.1))
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        Wide(
            core::array::from_fn(|i| a.0[i] + b.0[i]),
            core::array::from_fn(|i| a.1[i] + b.1[i]),
        )
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(crate) fn wshr(a: Wide, bits: u32) -> Wide {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        Wide(u64x2_shr(a.0, bits), u64x2_shr(a.1, bits))
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        Wide(
            core::array::from_fn(|i| a.0[i] >> bits),
            core::array::from_fn(|i| a.1[i] >> bits),
        )
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(crate) fn wshl(a: Wide, bits: u32) -> Wide {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        Wide(u64x2_shl(a.0, bits), u64x2_shl(a.1, bits))
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        Wide(
            core::array::from_fn(|i| a.0[i] << bits),
            core::array::from_fn(|i| a.1[i] << bits),
        )
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(crate) fn wmask(a: Wide, bits: u32) -> Wide {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        {
            let m = u64x2_splat((1u64 << bits) - 1);
            Wide(v128_and(a.0, m), v128_and(a.1, m))
        }
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        Wide(
            core::array::from_fn(|i| a.0[i] & ((1u64 << bits) - 1)),
            core::array::from_fn(|i| a.1[i] & ((1u64 << bits) - 1)),
        )
    }
}
