// Selected X25519 output-parameter kernels; shared Ed field is unchanged.
// Adapted verbatim arithmetic from Dalek4.1.3 serial32 / shared SIMD field,
// BSD-3-Clause. New carry variant has fixed u32x4 bounds documented below.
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
pub(super) fn mul_into(out: &mut Fe, a: &Fe, b: &Fe) {
    let x = &a.0;
    let y = &b.0;
    let x1_2 = add(x[1], x[1]);
    let x3_2 = add(x[3], x[3]);
    let x5_2 = add(x[5], x[5]);
    let x7_2 = add(x[7], x[7]);
    let x9_2 = add(x[9], x[9]);
    let y1_19 = scale(y[1], 19);
    let y2_19 = scale(y[2], 19);
    let y3_19 = scale(y[3], 19);
    let y4_19 = scale(y[4], 19);
    let y5_19 = scale(y[5], 19);
    let y6_19 = scale(y[6], 19);
    let y7_19 = scale(y[7], 19);
    let y8_19 = scale(y[8], 19);
    let y9_19 = scale(y[9], 19);
    let z0 = wadd(
        wadd(
            wadd(product(x[0], y[0]), product(x1_2, y9_19)),
            wadd(
                product(x[2], y8_19),
                wadd(product(x3_2, y7_19), product(x[4], y6_19)),
            ),
        ),
        wadd(
            wadd(product(x5_2, y5_19), product(x[6], y4_19)),
            wadd(
                product(x7_2, y3_19),
                wadd(product(x[8], y2_19), product(x9_2, y1_19)),
            ),
        ),
    );
    let z1 = wadd(
        wadd(
            wadd(product(x[0], y[1]), product(x[1], y[0])),
            wadd(
                product(x[2], y9_19),
                wadd(product(x[3], y8_19), product(x[4], y7_19)),
            ),
        ),
        wadd(
            wadd(product(x[5], y6_19), product(x[6], y5_19)),
            wadd(
                product(x[7], y4_19),
                wadd(product(x[8], y3_19), product(x[9], y2_19)),
            ),
        ),
    );
    let z2 = wadd(
        wadd(
            wadd(product(x[0], y[2]), product(x1_2, y[1])),
            wadd(
                product(x[2], y[0]),
                wadd(product(x3_2, y9_19), product(x[4], y8_19)),
            ),
        ),
        wadd(
            wadd(product(x5_2, y7_19), product(x[6], y6_19)),
            wadd(
                product(x7_2, y5_19),
                wadd(product(x[8], y4_19), product(x9_2, y3_19)),
            ),
        ),
    );
    let z3 = wadd(
        wadd(
            wadd(product(x[0], y[3]), product(x[1], y[2])),
            wadd(
                product(x[2], y[1]),
                wadd(product(x[3], y[0]), product(x[4], y9_19)),
            ),
        ),
        wadd(
            wadd(product(x[5], y8_19), product(x[6], y7_19)),
            wadd(
                product(x[7], y6_19),
                wadd(product(x[8], y5_19), product(x[9], y4_19)),
            ),
        ),
    );
    let z4 = wadd(
        wadd(
            wadd(product(x[0], y[4]), product(x1_2, y[3])),
            wadd(
                product(x[2], y[2]),
                wadd(product(x3_2, y[1]), product(x[4], y[0])),
            ),
        ),
        wadd(
            wadd(product(x5_2, y9_19), product(x[6], y8_19)),
            wadd(
                product(x7_2, y7_19),
                wadd(product(x[8], y6_19), product(x9_2, y5_19)),
            ),
        ),
    );
    let z5 = wadd(
        wadd(
            wadd(product(x[0], y[5]), product(x[1], y[4])),
            wadd(
                product(x[2], y[3]),
                wadd(product(x[3], y[2]), product(x[4], y[1])),
            ),
        ),
        wadd(
            wadd(product(x[5], y[0]), product(x[6], y9_19)),
            wadd(
                product(x[7], y8_19),
                wadd(product(x[8], y7_19), product(x[9], y6_19)),
            ),
        ),
    );
    let z6 = wadd(
        wadd(
            wadd(product(x[0], y[6]), product(x1_2, y[5])),
            wadd(
                product(x[2], y[4]),
                wadd(product(x3_2, y[3]), product(x[4], y[2])),
            ),
        ),
        wadd(
            wadd(product(x5_2, y[1]), product(x[6], y[0])),
            wadd(
                product(x7_2, y9_19),
                wadd(product(x[8], y8_19), product(x9_2, y7_19)),
            ),
        ),
    );
    let z7 = wadd(
        wadd(
            wadd(product(x[0], y[7]), product(x[1], y[6])),
            wadd(
                product(x[2], y[5]),
                wadd(product(x[3], y[4]), product(x[4], y[3])),
            ),
        ),
        wadd(
            wadd(product(x[5], y[2]), product(x[6], y[1])),
            wadd(
                product(x[7], y[0]),
                wadd(product(x[8], y9_19), product(x[9], y8_19)),
            ),
        ),
    );
    let z8 = wadd(
        wadd(
            wadd(product(x[0], y[8]), product(x1_2, y[7])),
            wadd(
                product(x[2], y[6]),
                wadd(product(x3_2, y[5]), product(x[4], y[4])),
            ),
        ),
        wadd(
            wadd(product(x5_2, y[3]), product(x[6], y[2])),
            wadd(
                product(x7_2, y[1]),
                wadd(product(x[8], y[0]), product(x9_2, y9_19)),
            ),
        ),
    );
    let z9 = wadd(
        wadd(
            wadd(product(x[0], y[9]), product(x[1], y[8])),
            wadd(
                product(x[2], y[7]),
                wadd(product(x[3], y[6]), product(x[4], y[5])),
            ),
        ),
        wadd(
            wadd(product(x[5], y[4]), product(x[6], y[3])),
            wadd(
                product(x[7], y[2]),
                wadd(product(x[8], y[1]), product(x[9], y[0])),
            ),
        ),
    );
    reduce_into(out, [z0, z1, z2, z3, z4, z5, z6, z7, z8, z9])
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(super) fn square_into(out: &mut Fe, a: &Fe) {
    let x = &a.0;
    let y = x;
    let x1_2 = add(x[1], x[1]);
    let x3_2 = add(x[3], x[3]);
    let x5_2 = add(x[5], x[5]);
    let x7_2 = add(x[7], x[7]);
    let x9_2 = add(x[9], x[9]);
    let y5_19 = scale(y[5], 19);
    let y6_19 = scale(y[6], 19);
    let y7_19 = scale(y[7], 19);
    let y8_19 = scale(y[8], 19);
    let y9_19 = scale(y[9], 19);
    let z0 = wadd(
        wadd(
            product(x[0], y[0]),
            wadd(
                wadd(product(x1_2, y9_19), product(x1_2, y9_19)),
                wadd(product(x[2], y8_19), product(x[2], y8_19)),
            ),
        ),
        wadd(
            wadd(product(x3_2, y7_19), product(x3_2, y7_19)),
            wadd(
                wadd(product(x[4], y6_19), product(x[4], y6_19)),
                product(x5_2, y5_19),
            ),
        ),
    );
    let z1 = wadd(
        wadd(
            wadd(product(x[0], y[1]), product(x[0], y[1])),
            wadd(product(x[2], y9_19), product(x[2], y9_19)),
        ),
        wadd(
            wadd(product(x[3], y8_19), product(x[3], y8_19)),
            wadd(
                wadd(product(x[4], y7_19), product(x[4], y7_19)),
                wadd(product(x[5], y6_19), product(x[5], y6_19)),
            ),
        ),
    );
    let z2 = wadd(
        wadd(
            wadd(product(x[0], y[2]), product(x[0], y[2])),
            wadd(
                product(x1_2, y[1]),
                wadd(product(x3_2, y9_19), product(x3_2, y9_19)),
            ),
        ),
        wadd(
            wadd(product(x[4], y8_19), product(x[4], y8_19)),
            wadd(
                wadd(product(x5_2, y7_19), product(x5_2, y7_19)),
                product(x[6], y6_19),
            ),
        ),
    );
    let z3 = wadd(
        wadd(
            wadd(product(x[0], y[3]), product(x[0], y[3])),
            wadd(product(x[1], y[2]), product(x[1], y[2])),
        ),
        wadd(
            wadd(product(x[4], y9_19), product(x[4], y9_19)),
            wadd(
                wadd(product(x[5], y8_19), product(x[5], y8_19)),
                wadd(product(x[6], y7_19), product(x[6], y7_19)),
            ),
        ),
    );
    let z4 = wadd(
        wadd(
            wadd(product(x[0], y[4]), product(x[0], y[4])),
            wadd(
                wadd(product(x1_2, y[3]), product(x1_2, y[3])),
                product(x[2], y[2]),
            ),
        ),
        wadd(
            wadd(product(x5_2, y9_19), product(x5_2, y9_19)),
            wadd(
                wadd(product(x[6], y8_19), product(x[6], y8_19)),
                product(x7_2, y7_19),
            ),
        ),
    );
    let z5 = wadd(
        wadd(
            wadd(product(x[0], y[5]), product(x[0], y[5])),
            wadd(product(x[1], y[4]), product(x[1], y[4])),
        ),
        wadd(
            wadd(product(x[2], y[3]), product(x[2], y[3])),
            wadd(
                wadd(product(x[6], y9_19), product(x[6], y9_19)),
                wadd(product(x[7], y8_19), product(x[7], y8_19)),
            ),
        ),
    );
    let z6 = wadd(
        wadd(
            wadd(product(x[0], y[6]), product(x[0], y[6])),
            wadd(
                wadd(product(x1_2, y[5]), product(x1_2, y[5])),
                wadd(product(x[2], y[4]), product(x[2], y[4])),
            ),
        ),
        wadd(
            product(x3_2, y[3]),
            wadd(
                wadd(product(x7_2, y9_19), product(x7_2, y9_19)),
                product(x[8], y8_19),
            ),
        ),
    );
    let z7 = wadd(
        wadd(
            wadd(product(x[0], y[7]), product(x[0], y[7])),
            wadd(product(x[1], y[6]), product(x[1], y[6])),
        ),
        wadd(
            wadd(product(x[2], y[5]), product(x[2], y[5])),
            wadd(
                wadd(product(x[3], y[4]), product(x[3], y[4])),
                wadd(product(x[8], y9_19), product(x[8], y9_19)),
            ),
        ),
    );
    let z8 = wadd(
        wadd(
            wadd(product(x[0], y[8]), product(x[0], y[8])),
            wadd(
                wadd(product(x1_2, y[7]), product(x1_2, y[7])),
                wadd(product(x[2], y[6]), product(x[2], y[6])),
            ),
        ),
        wadd(
            wadd(product(x3_2, y[5]), product(x3_2, y[5])),
            wadd(product(x[4], y[4]), product(x9_2, y9_19)),
        ),
    );
    let z9 = wadd(
        wadd(
            wadd(product(x[0], y[9]), product(x[0], y[9])),
            wadd(product(x[1], y[8]), product(x[1], y[8])),
        ),
        wadd(
            wadd(product(x[2], y[7]), product(x[2], y[7])),
            wadd(
                wadd(product(x[3], y[6]), product(x[3], y[6])),
                wadd(product(x[4], y[5]), product(x[4], y[5])),
            ),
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
