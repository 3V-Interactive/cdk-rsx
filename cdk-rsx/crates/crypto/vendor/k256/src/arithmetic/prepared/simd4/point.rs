// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Four independent public Jacobian lanes, with explicit exceptional masks.
use super::super::{AffinePoint, Scalar};
use super::field::{PublicField1 as F1, PublicField4 as F4};

#[derive(Clone, Copy)]
pub(super) struct RawAffine {
    pub(super) x: F1,
    pub(super) y: F1,
}
impl RawAffine {
    pub(super) fn from_native(p: &AffinePoint) -> Self {
        #[cfg(all(target_arch = "wasm64", not(debug_assertions)))]
        {
            Self {
                x: F1(p.x.public_verification_limbs26()),
                y: F1(p.y.public_verification_limbs26()),
            }
        }
        #[cfg(not(all(target_arch = "wasm64", not(debug_assertions))))]
        {
            Self {
                x: F1::from_bytes(&p.x.to_bytes().into()),
                y: F1::from_bytes(&p.y.to_bytes().into()),
            }
        }
    }
}
#[derive(Clone, Copy)]
pub(super) struct Point1 {
    x: F1,
    y: F1,
    z: F1,
    infinity: bool,
}
impl Point1 {
    pub(super) const IDENTITY: Self = Self {
        x: F1::ZERO,
        y: F1::ONE,
        z: F1::ZERO,
        infinity: true,
    };
}
#[derive(Clone, Copy)]
pub(super) struct Point4 {
    x: F4,
    y: F4,
    z: F4,
    infinity: u8,
}
impl Point4 {
    pub(super) fn identity() -> Self {
        Self {
            x: F4::zero(),
            y: F4::one(),
            z: F4::zero(),
            infinity: 15,
        }
    }
    pub(super) fn gather(rows: &[Point1; 4]) -> Self {
        Self {
            x: F4::from_lanes(&rows.map(|p| p.x)),
            y: F4::from_lanes(&rows.map(|p| p.y)),
            z: F4::from_lanes(&rows.map(|p| p.z)),
            infinity: rows
                .iter()
                .enumerate()
                .fold(0, |m, (i, p)| m | (u8::from(p.infinity) << i)),
        }
    }
    pub(super) fn scatter(self) -> [Point1; 4] {
        let x = self.x.to_lanes();
        let y = self.y.to_lanes();
        let z = self.z.to_lanes();
        core::array::from_fn(|i| Point1 {
            x: x[i],
            y: y[i],
            z: z[i],
            infinity: self.infinity & (1 << i) != 0,
        })
    }
    fn select(a: &Self, b: &Self, mask: u8) -> Self {
        Self {
            x: F4::select(&a.x, &b.x, mask),
            y: F4::select(&a.y, &b.y, mask),
            z: F4::select(&a.z, &b.z, mask),
            infinity: (a.infinity & !mask) | (b.infinity & mask),
        }
    }
    /// Existing dbl-2009-l,2M+5S. X<=6,Y<=3,Z<=2 at every boundary.
    pub(super) fn double(&self) -> Self {
        if self.infinity == 15 {
            return Self::identity();
        }
        let a = self.x.square();
        let b = self.y.square();
        let c = b.square();
        let d = self
            .x
            .add(&b)
            .square()
            .add(&a.negate(1))
            .add(&c.negate(1))
            .mul_small(2)
            .normalize_weak();
        let e = a.mul_small(3);
        let f = e.square();
        let x = f.add(&d.mul_small(2).negate(2));
        let y = e
            .mul(&d.add(&x.negate(4)))
            .add(&c.mul_small(8).negate(8))
            .normalize_weak();
        let z = self.y.mul(&self.z).mul_small(2);
        Self {
            x,
            y,
            z,
            infinity: self.infinity,
        }
    }
    #[inline(always)]
    fn affine_coordinates(x: F4, y: F4) -> Self {
        Self {
            x,
            y,
            z: F4::one(),
            infinity: 0,
        }
    }
    /// Existing madd-2004-hmv,8M+3S; every selected point came from a validated
    /// native table. Inactive lanes preserve their original accumulator.
    pub(super) fn add_affine(&self, points: &[RawAffine; 4], negative: u8, active: u8) -> Self {
        if active == 0 {
            return *self;
        }
        let qx = F4::from_lanes(&points.map(|p| p.x));
        let qy = F4::from_lanes(&points.map(|p| p.y));
        let qy = F4::select(&qy, &qy.negate(1), negative);
        let inserted = self.infinity & active;
        if inserted == active {
            let affine = Self::affine_coordinates(qx, qy);
            return if active == 15 {
                affine
            } else {
                Self::select(self, &affine, active)
            };
        }
        let zz = self.z.square();
        let u = qx.mul(&zz);
        let s = qy.mul(&zz).mul(&self.z);
        let h = u.add(&self.x.negate(6));
        let r = s.add(&self.y.negate(3));
        let hh = h.square();
        let hhh = h.mul(&hh);
        let v = self.x.mul(&hh);
        let x = r
            .square()
            .add(&hhh.negate(1))
            .add(&v.mul_small(2).negate(2));
        let y = r.mul(&v.add(&x.negate(6))).add(&self.y.mul(&hhh).negate(1));
        let z = self.z.mul(&h);
        let mut result = Self {
            x,
            y,
            z,
            infinity: 0,
        };
        let exceptional = h.zero_mask() & active & !self.infinity;
        if exceptional != 0 {
            let equal = exceptional & r.zero_mask();
            if equal != 0 {
                result = Self::select(&result, &self.double(), equal);
            }
            result.infinity |= exceptional & !equal;
        }
        if inserted != 0 {
            result = Self::select(&result, &Self::affine_coordinates(qx, qy), inserted);
        }
        if active == 15 {
            result
        } else {
            Self::select(self, &result, active)
        }
    }
    /// Exact ECDSA X/Z² relation; r+n is considered only for r<p-n.
    pub(super) fn x_matches(&self, r: &[Scalar; 4]) -> [bool; 4] {
        let bytes = r.map(|s| <[u8; 32]>::from(s.to_bytes()));
        let candidate = F4::from_bytes_unchecked(&bytes);
        let zz = self.z.square();
        let mut matched = self.x.add(&candidate.mul(&zz).negate(1)).zero_mask() & !self.infinity;
        const P_MINUS_N: [u8; 32] = [
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0x45, 0x51, 0x23, 0x19, 0x50, 0xb7,
            0x5f, 0xc4, 0x40, 0x2d, 0xa1, 0x72, 0x2f, 0xc9, 0xba, 0xee,
        ];
        const ORDER: [u8; 32] = [
            0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
            0xff, 0xfe, 0xba, 0xae, 0xdc, 0xe6, 0xaf, 0x48, 0xa0, 0x3b, 0xbf, 0xd2, 0x5e, 0x8c,
            0xd0, 0x36, 0x41, 0x41,
        ];
        let mut eligible = 0;
        let mut second = bytes;
        for lane in 0..4 {
            if bytes[lane] < P_MINUS_N {
                eligible |= 1 << lane;
                let mut carry = 0u16;
                for i in (0..32).rev() {
                    let n = u16::from(bytes[lane][i]) + u16::from(ORDER[i]) + carry;
                    second[lane][i] = n as u8;
                    carry = n >> 8;
                }
                debug_assert_eq!(carry, 0);
            }
        }
        if eligible & !matched & !self.infinity != 0 {
            let candidate = F4::from_bytes_unchecked(&second);
            matched |=
                self.x.add(&candidate.mul(&zz).negate(1)).zero_mask() & eligible & !self.infinity;
        }
        core::array::from_fn(|i| matched & (1 << i) != 0)
    }
}
