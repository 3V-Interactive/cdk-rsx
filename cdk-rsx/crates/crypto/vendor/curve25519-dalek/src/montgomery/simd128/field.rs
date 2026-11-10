// Selected X25519 output-parameter kernels; shared Ed field is unchanged.
// Dalek4.1.3 serial32 / shared SIMD field, BSD-3-Clause, with an exact
// even/odd Karatsuba product and fixed forward carry chains. Input/output
// bounds and represented field values are unchanged.
use crate::backend::serial::wasm_simd128::{field::Fe, lanes::*};
#[cfg(target_arch = "wasm32")]
use core::arch::wasm32::*;
#[cfg(target_arch = "wasm64")]
use core::arch::wasm64::*;
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn carry(z: &mut [Wide; 10], i: usize) {
    let bits = if i % 2 == 0 { 26 } else { 25 };
    z[i + 1] = wadd(z[i + 1], wshr(z[i], bits));
    z[i] = wmask(z[i], bits);
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn reduce_into(out: &mut Fe, mut z: [Wide; 10]) {
    // A fixed forward chain needs one fewer carry than the interleaved
    // latency-oriented schedule. Every carry preserves the represented integer;
    // folding bit255 changes it by a multiple ofp. Products fitu64, outputs
    // remain <=radix-1+65536, and final narrowing is exact (see tools proof).
    carry(&mut z, 0);
    carry(&mut z, 1);
    carry(&mut z, 2);
    carry(&mut z, 3);
    carry(&mut z, 4);
    carry(&mut z, 5);
    carry(&mut z, 6);
    carry(&mut z, 7);
    carry(&mut z, 8);
    let c = wshr(z[9], 25);
    let c19 = wadd(wadd(wshl(c, 4), wshl(c, 1)), c);
    z[0] = wadd(z[0], c19);
    z[9] = wmask(z[9], 25);
    carry(&mut z, 0);
    for i in 0..10 {
        out.0[i] = narrow(z[i]);
    }
}

#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn wsub(a: Wide, b: Wide) -> Wide {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        Wide(u64x2_sub(a.0, b.0), u64x2_sub(a.1, b.1))
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        Wide(
            core::array::from_fn(|i| a.0[i] - b.0[i]),
            core::array::from_fn(|i| a.1[i] - b.1[i]),
        )
    }
}

#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn wscale(a: Wide, factor: u64) -> Wide {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        Wide(
            u64x2_mul(a.0, u64x2_splat(factor)),
            u64x2_mul(a.1, u64x2_splat(factor)),
        )
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        Wide(
            core::array::from_fn(|i| a.0[i] * factor),
            core::array::from_fn(|i| a.1[i] * factor),
        )
    }
}
// Inline through guarded ladder state when SIMD is globally available. Keep
// the explicit target-feature entry for opt-in builds without that flag.
#[cfg_attr(
    all(
        any(target_arch = "wasm32", target_arch = "wasm64"),
        target_feature = "simd128"
    ),
    inline(always)
)]
#[cfg_attr(
    not(all(
        any(target_arch = "wasm32", target_arch = "wasm64"),
        target_feature = "simd128"
    )),
    inline
)]
#[cfg_attr(
    all(
        any(target_arch = "wasm32", target_arch = "wasm64"),
        not(target_feature = "simd128")
    ),
    target_feature(enable = "simd128")
)]
pub(super) fn mul_into(out: &mut Fe, a: &Fe, b: &Fe) {
    // Let t=2^51 and f=E(t)+2^26 O(t), with five even and odd limbs.
    // Three cyclic convolutions modulo t^5=19 give A=E*G, B=O*H,
    // C=(E+O)*(G+H). Even outputs are A+2tB (38B4 at limb0),
    // odd outputs C-A-B. Every subtraction is nonnegative termwise.
    // Inputs <=2*(radix-1+65536) keep (even+odd)*19 <2^32 and
    // all convolution sums <2^62. The reconstructed z values are identical
    // to the original 100-product formula; reduction keeps the field value and R bound.
    let x = &a.0;
    let y = &b.0;
    let s0 = add(x[0], x[1]);
    let t0 = add(y[0], y[1]);
    let s1 = add(x[2], x[3]);
    let t1 = add(y[2], y[3]);
    let s2 = add(x[4], x[5]);
    let t2 = add(y[4], y[5]);
    let s3 = add(x[6], x[7]);
    let t3 = add(y[6], y[7]);
    let s4 = add(x[8], x[9]);
    let t4 = add(y[8], y[9]);
    let y2_19 = scale(y[2], 19);
    let y3_19 = scale(y[3], 19);
    let t1_19 = add(y2_19, y3_19);
    let y4_19 = scale(y[4], 19);
    let y5_19 = scale(y[5], 19);
    let t2_19 = add(y4_19, y5_19);
    let y6_19 = scale(y[6], 19);
    let y7_19 = scale(y[7], 19);
    let t3_19 = add(y6_19, y7_19);
    let y8_19 = scale(y[8], 19);
    let y9_19 = scale(y[9], 19);
    let t4_19 = add(y8_19, y9_19);
    let a0 = wadd(
        wadd(product(x[0], y[0]), product(x[2], y8_19)),
        wadd(
            product(x[4], y6_19),
            wadd(product(x[6], y4_19), product(x[8], y2_19)),
        ),
    );
    let b0 = wadd(
        wadd(product(x[1], y[1]), product(x[3], y9_19)),
        wadd(
            product(x[5], y7_19),
            wadd(product(x[7], y5_19), product(x[9], y3_19)),
        ),
    );
    let c0 = wadd(
        wadd(product(s0, t0), product(s1, t4_19)),
        wadd(
            product(s2, t3_19),
            wadd(product(s3, t2_19), product(s4, t1_19)),
        ),
    );
    let z1 = wsub(wsub(c0, a0), b0);
    let a1 = wadd(
        wadd(product(x[0], y[2]), product(x[2], y[0])),
        wadd(
            product(x[4], y8_19),
            wadd(product(x[6], y6_19), product(x[8], y4_19)),
        ),
    );
    let b1 = wadd(
        wadd(product(x[1], y[3]), product(x[3], y[1])),
        wadd(
            product(x[5], y9_19),
            wadd(product(x[7], y7_19), product(x[9], y5_19)),
        ),
    );
    let c1 = wadd(
        wadd(product(s0, t1), product(s1, t0)),
        wadd(
            product(s2, t4_19),
            wadd(product(s3, t3_19), product(s4, t2_19)),
        ),
    );
    let z3 = wsub(wsub(c1, a1), b1);
    let z2 = wadd(a1, wadd(b0, b0));
    let a2 = wadd(
        wadd(product(x[0], y[4]), product(x[2], y[2])),
        wadd(
            product(x[4], y[0]),
            wadd(product(x[6], y8_19), product(x[8], y6_19)),
        ),
    );
    let b2 = wadd(
        wadd(product(x[1], y[5]), product(x[3], y[3])),
        wadd(
            product(x[5], y[1]),
            wadd(product(x[7], y9_19), product(x[9], y7_19)),
        ),
    );
    let c2 = wadd(
        wadd(product(s0, t2), product(s1, t1)),
        wadd(
            product(s2, t0),
            wadd(product(s3, t4_19), product(s4, t3_19)),
        ),
    );
    let z5 = wsub(wsub(c2, a2), b2);
    let z4 = wadd(a2, wadd(b1, b1));
    let a3 = wadd(
        wadd(product(x[0], y[6]), product(x[2], y[4])),
        wadd(
            product(x[4], y[2]),
            wadd(product(x[6], y[0]), product(x[8], y8_19)),
        ),
    );
    let b3 = wadd(
        wadd(product(x[1], y[7]), product(x[3], y[5])),
        wadd(
            product(x[5], y[3]),
            wadd(product(x[7], y[1]), product(x[9], y9_19)),
        ),
    );
    let c3 = wadd(
        wadd(product(s0, t3), product(s1, t2)),
        wadd(product(s2, t1), wadd(product(s3, t0), product(s4, t4_19))),
    );
    let z7 = wsub(wsub(c3, a3), b3);
    let z6 = wadd(a3, wadd(b2, b2));
    let a4 = wadd(
        wadd(product(x[0], y[8]), product(x[2], y[6])),
        wadd(
            product(x[4], y[4]),
            wadd(product(x[6], y[2]), product(x[8], y[0])),
        ),
    );
    let b4 = wadd(
        wadd(product(x[1], y[9]), product(x[3], y[7])),
        wadd(
            product(x[5], y[5]),
            wadd(product(x[7], y[3]), product(x[9], y[1])),
        ),
    );
    let c4 = wadd(
        wadd(product(s0, t4), product(s1, t3)),
        wadd(product(s2, t2), wadd(product(s3, t1), product(s4, t0))),
    );
    let z9 = wsub(wsub(c4, a4), b4);
    let z8 = wadd(a4, wadd(b3, b3));
    let z0 = wadd(a0, wscale(b4, 38));
    reduce_into(out, [z0, z1, z2, z3, z4, z5, z6, z7, z8, z9])
}
// Inline through guarded ladder state when SIMD is globally available. Keep
// the explicit target-feature entry for opt-in builds without that flag.
#[cfg_attr(
    all(
        any(target_arch = "wasm32", target_arch = "wasm64"),
        target_feature = "simd128"
    ),
    inline(always)
)]
#[cfg_attr(
    not(all(
        any(target_arch = "wasm32", target_arch = "wasm64"),
        target_feature = "simd128"
    )),
    inline
)]
#[cfg_attr(
    all(
        any(target_arch = "wasm32", target_arch = "wasm64"),
        not(target_feature = "simd128")
    ),
    target_feature(enable = "simd128")
)]
pub(super) fn square_into(out: &mut Fe, a: &Fe) {
    // Symmetry needs only55 products. Move each off-diagonal factor2 into
    // an unsigned input limb, rather than doubling two widened result halves.
    // Even limbs need at most2x, odd limbs at most4x: for inputs <=2R the
    // largest pre-doubled limb is268959736 (<2^29). The separate *19 values
    // also fitu32, so every widened product remains exact. Raw z coefficients
    // and the output envelope are unchanged.
    let x = &a.0;
    let x0_2 = add(x[0], x[0]);
    let x1_2 = add(x[1], x[1]);
    let x2_2 = add(x[2], x[2]);
    let x3_2 = add(x[3], x[3]);
    let x4_2 = add(x[4], x[4]);
    let x5_2 = add(x[5], x[5]);
    let x6_2 = add(x[6], x[6]);
    let x7_2 = add(x[7], x[7]);
    let x8_2 = add(x[8], x[8]);
    let x9_2 = add(x[9], x[9]);
    let x1_4 = add(x1_2, x1_2);
    let x3_4 = add(x3_2, x3_2);
    let x5_4 = add(x5_2, x5_2);
    let x7_4 = add(x7_2, x7_2);
    let y5_19 = scale(x[5], 19);
    let y6_19 = scale(x[6], 19);
    let y7_19 = scale(x[7], 19);
    let y8_19 = scale(x[8], 19);
    let y9_19 = scale(x[9], 19);
    let z0 = wadd(
        wadd(
            product(x[0], x[0]),
            wadd(product(x1_4, y9_19), product(x2_2, y8_19)),
        ),
        wadd(
            product(x3_4, y7_19),
            wadd(product(x4_2, y6_19), product(x5_2, y5_19)),
        ),
    );
    let z1 = wadd(
        wadd(product(x0_2, x[1]), product(x2_2, y9_19)),
        wadd(
            product(x3_2, y8_19),
            wadd(product(x4_2, y7_19), product(x5_2, y6_19)),
        ),
    );
    let z2 = wadd(
        wadd(
            product(x0_2, x[2]),
            wadd(product(x1_2, x[1]), product(x3_4, y9_19)),
        ),
        wadd(
            product(x4_2, y8_19),
            wadd(product(x5_4, y7_19), product(x[6], y6_19)),
        ),
    );
    let z3 = wadd(
        wadd(product(x0_2, x[3]), product(x1_2, x[2])),
        wadd(
            product(x4_2, y9_19),
            wadd(product(x5_2, y8_19), product(x6_2, y7_19)),
        ),
    );
    let z4 = wadd(
        wadd(
            product(x0_2, x[4]),
            wadd(product(x1_4, x[3]), product(x[2], x[2])),
        ),
        wadd(
            product(x5_4, y9_19),
            wadd(product(x6_2, y8_19), product(x7_2, y7_19)),
        ),
    );
    let z5 = wadd(
        wadd(product(x0_2, x[5]), product(x1_2, x[4])),
        wadd(
            product(x2_2, x[3]),
            wadd(product(x6_2, y9_19), product(x7_2, y8_19)),
        ),
    );
    let z6 = wadd(
        wadd(
            product(x0_2, x[6]),
            wadd(product(x1_4, x[5]), product(x2_2, x[4])),
        ),
        wadd(
            product(x3_2, x[3]),
            wadd(product(x7_4, y9_19), product(x[8], y8_19)),
        ),
    );
    let z7 = wadd(
        wadd(product(x0_2, x[7]), product(x1_2, x[6])),
        wadd(
            product(x2_2, x[5]),
            wadd(product(x3_2, x[4]), product(x8_2, y9_19)),
        ),
    );
    let z8 = wadd(
        wadd(
            product(x0_2, x[8]),
            wadd(product(x1_4, x[7]), product(x2_2, x[6])),
        ),
        wadd(
            product(x3_4, x[5]),
            wadd(product(x[4], x[4]), product(x9_2, y9_19)),
        ),
    );
    let z9 = wadd(
        wadd(product(x0_2, x[9]), product(x1_2, x[8])),
        wadd(
            product(x2_2, x[7]),
            wadd(product(x3_2, x[6]), product(x4_2, x[5])),
        ),
    );
    reduce_into(out, [z0, z1, z2, z3, z4, z5, z6, z7, z8, z9])
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(super) fn add_into(out: &mut Fe, a: &Fe, b: &Fe) {
    for i in 0..10 {
        out.0[i] = add(a.0[i], b.0[i]);
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(super) fn a24_into(out: &mut Fe, a: &Fe) {
    // Split each limb at15bits so both products by121665 fitu32. Recover
    // the exact radix25/26 quotient and remainder before passing the carry.
    // Every partial addition fitsu32 for inputs<=2R; final fold returns<=R.
    // Fixed schedule, no widened/full64-bit constant multiplication needed.
    let hi0 = scale(shr(a.0[0], 15), 121665);
    let lo0 = scale(and(a.0[0], pack([32767; 4])), 121665);
    let p0 = add(lo0, shl(and(hi0, pack([2047; 4])), 15));
    let c0 = add(shr(hi0, 11), shr(p0, 26));
    let z0 = and(p0, pack([67108863; 4]));
    let hi1 = scale(shr(a.0[1], 15), 121665);
    let lo1 = scale(and(a.0[1], pack([32767; 4])), 121665);
    let p1 = add(add(lo1, shl(and(hi1, pack([1023; 4])), 15)), c0);
    let c1 = add(shr(hi1, 10), shr(p1, 25));
    let z1 = and(p1, pack([33554431; 4]));
    let hi2 = scale(shr(a.0[2], 15), 121665);
    let lo2 = scale(and(a.0[2], pack([32767; 4])), 121665);
    let p2 = add(add(lo2, shl(and(hi2, pack([2047; 4])), 15)), c1);
    let c2 = add(shr(hi2, 11), shr(p2, 26));
    out.0[2] = and(p2, pack([67108863; 4]));
    let hi3 = scale(shr(a.0[3], 15), 121665);
    let lo3 = scale(and(a.0[3], pack([32767; 4])), 121665);
    let p3 = add(add(lo3, shl(and(hi3, pack([1023; 4])), 15)), c2);
    let c3 = add(shr(hi3, 10), shr(p3, 25));
    out.0[3] = and(p3, pack([33554431; 4]));
    let hi4 = scale(shr(a.0[4], 15), 121665);
    let lo4 = scale(and(a.0[4], pack([32767; 4])), 121665);
    let p4 = add(add(lo4, shl(and(hi4, pack([2047; 4])), 15)), c3);
    let c4 = add(shr(hi4, 11), shr(p4, 26));
    out.0[4] = and(p4, pack([67108863; 4]));
    let hi5 = scale(shr(a.0[5], 15), 121665);
    let lo5 = scale(and(a.0[5], pack([32767; 4])), 121665);
    let p5 = add(add(lo5, shl(and(hi5, pack([1023; 4])), 15)), c4);
    let c5 = add(shr(hi5, 10), shr(p5, 25));
    out.0[5] = and(p5, pack([33554431; 4]));
    let hi6 = scale(shr(a.0[6], 15), 121665);
    let lo6 = scale(and(a.0[6], pack([32767; 4])), 121665);
    let p6 = add(add(lo6, shl(and(hi6, pack([2047; 4])), 15)), c5);
    let c6 = add(shr(hi6, 11), shr(p6, 26));
    out.0[6] = and(p6, pack([67108863; 4]));
    let hi7 = scale(shr(a.0[7], 15), 121665);
    let lo7 = scale(and(a.0[7], pack([32767; 4])), 121665);
    let p7 = add(add(lo7, shl(and(hi7, pack([1023; 4])), 15)), c6);
    let c7 = add(shr(hi7, 10), shr(p7, 25));
    out.0[7] = and(p7, pack([33554431; 4]));
    let hi8 = scale(shr(a.0[8], 15), 121665);
    let lo8 = scale(and(a.0[8], pack([32767; 4])), 121665);
    let p8 = add(add(lo8, shl(and(hi8, pack([2047; 4])), 15)), c7);
    let c8 = add(shr(hi8, 11), shr(p8, 26));
    out.0[8] = and(p8, pack([67108863; 4]));
    let hi9 = scale(shr(a.0[9], 15), 121665);
    let lo9 = scale(and(a.0[9], pack([32767; 4])), 121665);
    let p9 = add(add(lo9, shl(and(hi9, pack([1023; 4])), 15)), c8);
    let c9 = add(shr(hi9, 10), shr(p9, 25));
    out.0[9] = and(p9, pack([33554431; 4]));
    let folded = add(z0, scale(c9, 19));
    out.0[0] = and(folded, pack([67108863; 4]));
    out.0[1] = add(z1, shr(folded, 26));
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn shl(a: V, bits: u32) -> V {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        u32x4_shl(a, bits)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        core::array::from_fn(|i| a[i] << bits)
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn shr(a: V, b: u32) -> V {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        u32x4_shr(a, b)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        core::array::from_fn(|i| a[i] >> b)
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn and(a: V, b: V) -> V {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        v128_and(a, b)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        core::array::from_fn(|i| a[i] & b[i])
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn carry_narrow(z: &mut [V; 10], i: usize) {
    let bits = if i % 2 == 0 { 26 } else { 25 };
    z[i + 1] = add(z[i + 1], shr(z[i], bits));
    z[i] = and(z[i], pack([(1u32 << bits) - 1; 4]));
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(super) fn sub_into(out: &mut Fe, a: &Fe, b: &Fe) {
    // Same16p bias, with the fixed forward carry chain above. Each limb
    // input is <3.5*2^26 (odd <3.5*2^25), so adding16p stays <2^31.
    // Bias exceeds b. Carry propagation adds <32; final c*19 <608. Every
    // intermediate fitsu32; widened lanes are unnecessary for subtraction.
    let mut z = core::array::from_fn(|i| {
        let bits = if i % 2 == 0 { 26 } else { 25 };
        let p = (1u32 << bits) - if i == 0 { 19 } else { 1 };
        sub(add(a.0[i], pack([16 * p; 4])), b.0[i])
    });
    carry_narrow(&mut z, 0);
    carry_narrow(&mut z, 1);
    carry_narrow(&mut z, 2);
    carry_narrow(&mut z, 3);
    carry_narrow(&mut z, 4);
    carry_narrow(&mut z, 5);
    carry_narrow(&mut z, 6);
    carry_narrow(&mut z, 7);
    carry_narrow(&mut z, 8);
    let c = shr(z[9], 25);
    z[0] = add(z[0], scale(c, 19));
    z[9] = and(z[9], pack([(1u32 << 25) - 1; 4]));
    carry_narrow(&mut z, 0);
    for i in 0..10 {
        out.0[i] = z[i];
    }
}
