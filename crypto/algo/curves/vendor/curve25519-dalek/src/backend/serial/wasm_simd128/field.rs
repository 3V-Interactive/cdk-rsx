// Four independent field elements per SIMD128 vector; no point/scalar policy.
// Local adaptation of the vendored Dalek serial32 radix25.5 formulas, BSD-3-Clause.
// See SIMD128-SOURCE.json and the crate LICENSE.
use super::lanes::*;
use crate::field::FieldElement;
#[derive(Clone, Copy)]
pub(crate) struct Fe(pub [V; 10]);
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
pub(crate) fn reduce(mut z: [Wide; 10]) -> Fe {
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
    Fe(core::array::from_fn(|i| narrow(z[i])))
}
impl Fe {
    #[inline]
    #[cfg_attr(
        any(target_arch = "wasm32", target_arch = "wasm64"),
        target_feature(enable = "simd128")
    )]
    pub fn zero() -> Self {
        Self([pack([0; 4]); 10])
    }
    #[inline]
    #[cfg_attr(
        any(target_arch = "wasm32", target_arch = "wasm64"),
        target_feature(enable = "simd128")
    )]
    pub fn one() -> Self {
        let mut x = Self::zero();
        x.0[0] = pack([1; 4]);
        x
    }
    #[inline]
    #[cfg_attr(
        any(target_arch = "wasm32", target_arch = "wasm64"),
        target_feature(enable = "simd128")
    )]
    pub fn from_fields(x: [&FieldElement; 4]) -> Self {
        #[cfg(all(curve25519_dalek_bits = "32", not(curve25519_dalek_backend = "fiat")))]
        {
            return Self::from_limbs(x.map(|f| &f.0));
        }
        #[cfg(not(all(curve25519_dalek_bits = "32", not(curve25519_dalek_backend = "fiat"))))]
        {
            let bytes = x.map(FieldElement::as_bytes);
            let mut shift = 0;
            Self(core::array::from_fn(|i| {
                let bits = if i % 2 == 0 { 26 } else { 25 };
                let value = pack(core::array::from_fn(|lane| {
                    let mut v = 0u32;
                    for b in 0..bits {
                        v |=
                            (((bytes[lane][(shift + b) / 8] >> ((shift + b) % 8)) & 1) as u32) << b;
                    }
                    v
                }));
                shift += bits;
                value
            }))
        }
    }
    #[inline]
    #[cfg_attr(
        any(target_arch = "wasm32", target_arch = "wasm64"),
        target_feature(enable = "simd128")
    )]
    pub fn fields(&self) -> [FieldElement; 4] {
        let limbs = self.0.map(|value| unpack(value));
        #[cfg(all(curve25519_dalek_bits = "32", not(curve25519_dalek_backend = "fiat")))]
        {
            return core::array::from_fn(|lane| {
                FieldElement::from_limbs(core::array::from_fn(|i| limbs[i][lane]))
            });
        }
        #[cfg(not(all(curve25519_dalek_bits = "32", not(curve25519_dalek_backend = "fiat"))))]
        {
            core::array::from_fn(|lane| {
                let mut h = core::array::from_fn::<u64, 10, _>(|i| limbs[i][lane] as u64);
                // Serialization only; arithmetic uses the vector carry schedule.
                for _ in 0..3 {
                    for i in 0..9 {
                        let bits = if i % 2 == 0 { 26 } else { 25 };
                        h[i + 1] += h[i] >> bits;
                        h[i] &= (1u64 << bits) - 1;
                    }
                    h[0] += 19 * (h[9] >> 25);
                    h[9] &= (1 << 25) - 1;
                }
                let mut bytes = [0u8; 32];
                let mut shift = 0;
                for i in 0..10 {
                    let bits = if i % 2 == 0 { 26 } else { 25 };
                    for b in 0..bits {
                        bytes[(shift + b) / 8] |= (((h[i] >> b) & 1) as u8) << ((shift + b) % 8);
                    }
                    shift += bits;
                }
                FieldElement::from_bytes(&bytes)
            })
        }
    }
    #[inline]
    #[cfg_attr(
        any(target_arch = "wasm32", target_arch = "wasm64"),
        target_feature(enable = "simd128")
    )]
    pub fn add(&self, b: &Self) -> Self {
        Self(core::array::from_fn(|i| add(self.0[i], b.0[i])))
    }
    #[inline]
    #[cfg_attr(
        any(target_arch = "wasm32", target_arch = "wasm64"),
        target_feature(enable = "simd128")
    )]
    pub fn sub(&self, b: &Self) -> Self {
        let limbs = core::array::from_fn(|i| {
            let p = if i == 0 {
                (1u32 << 26) - 19
            } else if i % 2 == 0 {
                (1 << 26) - 1
            } else {
                (1 << 25) - 1
            };
            widen(sub(add(self.0[i], pack([p << 4; 4])), b.0[i]))
        });
        reduce(limbs)
    }
    #[inline]
    #[cfg_attr(
        any(target_arch = "wasm32", target_arch = "wasm64"),
        target_feature(enable = "simd128")
    )]
    pub fn neg(&self) -> Self {
        Self::zero().sub(self)
    }
    #[inline]
    #[cfg_attr(
        any(target_arch = "wasm32", target_arch = "wasm64"),
        target_feature(enable = "simd128")
    )]
    pub fn select(a: &Self, b: &Self, c: &Self, d: &Self) -> Self {
        Self(core::array::from_fn(|i| {
            choose(a.0[i], b.0[i], c.0[i], d.0[i])
        }))
    }
    #[inline]
    #[cfg_attr(
        any(target_arch = "wasm32", target_arch = "wasm64"),
        target_feature(enable = "simd128")
    )]
    pub fn from_limbs(limbs: [&[u32; 10]; 4]) -> Self {
        Self(core::array::from_fn(|i| {
            pack(core::array::from_fn(|lane| limbs[lane][i]))
        }))
    }
    #[inline]
    #[cfg_attr(
        any(target_arch = "wasm32", target_arch = "wasm64"),
        target_feature(enable = "simd128")
    )]
    pub fn mul(&self, b: &Self) -> Self {
        let x = &self.0;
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
        reduce([z0, z1, z2, z3, z4, z5, z6, z7, z8, z9])
    }
    #[inline]
    #[cfg_attr(
        any(target_arch = "wasm32", target_arch = "wasm64"),
        target_feature(enable = "simd128")
    )]
    pub fn square(&self) -> Self {
        let x = &self.0;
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
        reduce([z0, z1, z2, z3, z4, z5, z6, z7, z8, z9])
    }
}
