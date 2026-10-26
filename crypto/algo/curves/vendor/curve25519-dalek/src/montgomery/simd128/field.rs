// Selected X25519 output-parameter kernels; shared Ed field is unchanged.
// Dalek4.1.3 serial32 / shared SIMD field, BSD-3-Clause, with an exact
// even/odd Karatsuba product. Carry/output bounds and subtraction are unchanged.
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
    // The exact serial32 carry schedule and bounds, applied independently to
    // all four u64 lanes. Input products fit u64; the final narrow is exact.
    carry(&mut z, 0);
    carry(&mut z, 4);
    carry(&mut z, 1);
    carry(&mut z, 5);
    carry(&mut z, 2);
    carry(&mut z, 6);
    carry(&mut z, 3);
    carry(&mut z, 7);
    carry(&mut z, 4);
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
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(super) fn mul_into(out: &mut Fe, a: &Fe, b: &Fe) {
    // Let t=2^51 and f=E(t)+2^26 O(t), with five even and odd limbs.
    // Three cyclic convolutions modulo t^5=19 give A=E*G, B=O*H,
    // C=(E+O)*(G+H). Even outputs are A+2tB (38B4 at limb0),
    // odd outputs C-A-B. Every subtraction is nonnegative termwise.
    // Inputs <=2*(radix-1+65536) keep (even+odd)*19 <2^32 and
    // all convolution sums <2^62. The reconstructed z values are identical
    // to the original 100-product formula, so reduction returns the same limbs.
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
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(super) fn square_into(out: &mut Fe, a: &Fe) {
    // Symmetry needs only55 products. Move each off-diagonal factor2 into
    // an unsigned input limb, rather than doubling two widened result halves.
    // Even limbs need at most2x, odd limbs at most4x: for inputs <=2R the
    // largest pre-doubled limb is268959736 (<2^29). The separate *19 values
    // also fitu32, so every widened product remains exact. Raw z coefficients
    // and the fixed reduction/output envelope are unchanged.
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
    let c = pack([121665; 4]);
    reduce_into(out, core::array::from_fn(|i| product(a.0[i], c)));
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
    // Same16p bias and exact carry order as shared Fe::sub/reduce. Each limb
    // input is <3.5*2^26 (odd <3.5*2^25), so adding16p stays <2^31.
    // Bias exceeds b. Carry propagation adds <32; final c*19 <608. Every
    // intermediate fitsu32; widened lanes are unnecessary for subtraction.
    let mut z = core::array::from_fn(|i| {
        let bits = if i % 2 == 0 { 26 } else { 25 };
        let p = (1u32 << bits) - if i == 0 { 19 } else { 1 };
        sub(add(a.0[i], pack([16 * p; 4])), b.0[i])
    });
    carry_narrow(&mut z, 0);
    carry_narrow(&mut z, 4);
    carry_narrow(&mut z, 1);
    carry_narrow(&mut z, 5);
    carry_narrow(&mut z, 2);
    carry_narrow(&mut z, 6);
    carry_narrow(&mut z, 3);
    carry_narrow(&mut z, 7);
    carry_narrow(&mut z, 4);
    carry_narrow(&mut z, 8);
    let c = shr(z[9], 25);
    z[0] = add(z[0], scale(c, 19));
    z[9] = and(z[9], pack([(1u32 << 25) - 1; 4]));
    carry_narrow(&mut z, 0);
    for i in 0..10 {
        out.0[i] = z[i];
    }
}
