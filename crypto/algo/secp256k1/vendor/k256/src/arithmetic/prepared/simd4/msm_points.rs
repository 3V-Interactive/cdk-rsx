// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Four independent public Jacobian operations on the existing SIMD128 field.
//! Formulas and lazy bounds match the scalar public_jacobian module. Finite
//! points enter only through validated AffinePoint values; no unchecked public
//! coordinate constructor is exposed. Secret multiplication is unchanged.

use super::super::super::{
    AffinePoint, FieldElement, ProjectivePoint, projective::ENDOMORPHISM_BETA,
};
use super::{PublicField1 as F1, PublicField4 as F4};
use elliptic_curve::group::prime::PrimeCurveAffine;

/// Opaque single-lane affine scratch, created from an already validated point.
#[derive(Clone, Copy)]
pub struct PublicSimdAffine {
    x: F1,
    y: F1,
    infinity: bool,
}

impl PublicSimdAffine {
    /// Affine identity for unused lanes.
    pub const IDENTITY: Self = Self {
        x: F1::ZERO,
        y: F1::ZERO,
        infinity: true,
    };

    /// Convert a validated public affine point to radix26 scratch. Construction
    /// and normalization remain inside the measured verification call.
    pub fn from_affine(point: &AffinePoint) -> Self {
        if bool::from(point.is_identity()) {
            return Self::IDENTITY;
        }
        Self {
            x: F1::from_bytes(&point.x.normalize().to_bytes().into()),
            y: F1::from_bytes(&point.y.normalize().to_bytes().into()),
            infinity: false,
        }
    }

    /// Derive four public endomorphism images with one four-lane field multiply.
    pub fn endomorphism4(points: &[Self; 4]) -> [Self; 4] {
        let beta = F1::from_bytes(&ENDOMORPHISM_BETA.normalize().to_bytes().into());
        let x = F4::from_lanes(&points.map(|p| p.x));
        let images = x.mul(&F4::from_lanes(&[beta; 4])).to_lanes();
        core::array::from_fn(|i| Self {
            x: images[i],
            ..points[i]
        })
    }
}

/// Opaque scalar storage for a public SIMD bucket. Coordinates retain the
/// scalar Jacobian bounds X<=6,Y<=3,Z<=2 and x=X/Z²,y=Y/Z³.
#[derive(Clone, Copy)]
pub struct PublicSimdPoint {
    x: F1,
    y: F1,
    z: F1,
    infinity: bool,
}

impl PublicSimdPoint {
    /// Additive identity, suitable for caller-owned scratch backing.
    pub const IDENTITY: Self = Self {
        x: F1::ZERO,
        y: F1::ONE,
        z: F1::ZERO,
        infinity: true,
    };

    /// First-entry bucket assignment without a full point-addition formula.
    /// The supplied scratch came from a validated affine point this call.
    pub fn from_affine(point: &PublicSimdAffine, negative: bool) -> Self {
        if point.infinity {
            return Self::IDENTITY;
        }
        let y = if negative {
            F4::from_lanes(&[point.y; 4]).negate(1).to_lanes()[0]
        } else {
            point.y
        };
        Self {
            x: point.x,
            y,
            z: F1::ONE,
            infinity: false,
        }
    }

    /// Identity test without any affine conversion.
    pub fn is_identity(&self) -> bool {
        self.infinity
    }

    /// Convert a public result for differential tests or a group-type consumer.
    /// Finite conversion performs an inversion; batch acceptance uses the
    /// identity flag directly and does not invoke this method.
    pub fn to_affine(&self) -> AffinePoint {
        if self.infinity {
            return AffinePoint::IDENTITY;
        }
        let field = |value: &F1| {
            let bytes = value.to_canonical_bytes();
            Option::<FieldElement>::from(FieldElement::from_bytes((&bytes).into())).unwrap()
        };
        let zinv = field(&self.z).invert().unwrap();
        let zz = zinv.square();
        AffinePoint::new(
            (field(&self.x) * zz).normalize(),
            (field(&self.y) * zz * zinv).normalize(),
        )
    }

    /// Group-type convenience conversion. Prefer to_affine when a caller needs
    /// affine coordinates directly, to avoid a second conversion/inversion.
    pub fn to_projective(&self) -> ProjectivePoint {
        self.to_affine().into()
    }
}

/// Four independently evolving public Jacobian points across SIMD lanes.
#[derive(Clone, Copy)]
pub struct PublicSimdPoint4 {
    x: F4,
    y: F4,
    z: F4,
    infinity: u8,
}

impl PublicSimdPoint4 {
    /// Four identity lanes.
    pub fn identity() -> Self {
        Self {
            x: F4::zero(),
            y: F4::one(),
            z: F4::zero(),
            infinity: 15,
        }
    }

    /// Pack bucket coordinates without encoding, normalization or inversion.
    pub fn from_points(points: &[PublicSimdPoint; 4]) -> Self {
        Self {
            x: F4::from_lanes(&points.map(|p| p.x)),
            y: F4::from_lanes(&points.map(|p| p.y)),
            z: F4::from_lanes(&points.map(|p| p.z)),
            infinity: (0..4).fold(0, |mask, i| mask | (u8::from(points[i].infinity) << i)),
        }
    }

    /// Unpack every lane while retaining the lazy coordinate magnitudes.
    pub fn to_points(&self) -> [PublicSimdPoint; 4] {
        let x = self.x.to_lanes();
        let y = self.y.to_lanes();
        let z = self.z.to_lanes();
        core::array::from_fn(|i| PublicSimdPoint {
            x: x[i],
            y: y[i],
            z: z[i],
            infinity: self.infinity & (1 << i) != 0,
        })
    }

    /// Select b for set public lane-mask bits, a otherwise.
    pub fn select(a: &Self, b: &Self, mask: u8) -> Self {
        Self {
            x: F4::select(&a.x, &b.x, mask),
            y: F4::select(&a.y, &b.y, mask),
            z: F4::select(&a.z, &b.z, mask),
            infinity: ((a.infinity & !mask) | (b.infinity & mask)) & 15,
        }
    }

    /// Negate each finite public lane, preserving identity and output bounds.
    pub fn negate(&self) -> Self {
        let result = Self {
            y: self.y.negate(3).normalize_weak(),
            ..*self
        };
        Self::select(&result, &Self::identity(), self.infinity)
    }

    /// Four copies of the established public dbl-2009-l formula.
    pub fn double(&self) -> Self {
        if self.infinity == 15 {
            return *self;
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
        let result = Self {
            x,
            y,
            z,
            infinity: 0,
        };
        Self::select(&result, &Self::identity(), self.infinity)
    }

    /// Four established madd-2004-hmv operations. Each exceptional lane is
    /// explicitly selected as identity, doubled point or unchanged operand.
    pub fn add_affine(&self, points: &[PublicSimdAffine; 4], negative: u8) -> Self {
        let qx = F4::from_lanes(&points.map(|p| p.x));
        let y = F4::from_lanes(&points.map(|p| p.y));
        let qy = F4::select(&y, &y.negate(1), negative);
        let qinf = (0..4).fold(0, |mask, i| mask | (u8::from(points[i].infinity) << i));
        let q = Self::select(
            &Self {
                x: qx,
                y: qy,
                z: F4::one(),
                infinity: 0,
            },
            &Self::identity(),
            qinf,
        );
        if self.infinity == 15 {
            return q;
        }
        if qinf == 15 {
            return *self;
        }
        let zz = self.z.square();
        let u = qx.mul(&zz);
        let s = qy.mul(&zz).mul(&self.z);
        let h = u.add(&self.x.negate(6));
        let r = s.add(&self.y.negate(3));
        let hz = h.zero_mask();
        let rz = r.zero_mask();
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
        let finite = !(self.infinity | qinf) & 15;
        let equal = hz & rz & finite;
        if equal != 0 {
            result = Self::select(&result, &self.double(), equal);
        }
        result = Self::select(&result, &Self::identity(), hz & !rz & finite);
        result = Self::select(&result, &q, self.infinity);
        Self::select(&result, self, qinf)
    }

    /// Four established add-1998-cmo-2 operations with all public exceptional
    /// cases handled per lane, retaining X<=6,Y<=3,Z<=2 after any sequence.
    pub fn add(&self, other: &Self) -> Self {
        if self.infinity == 15 {
            return *other;
        }
        if other.infinity == 15 {
            return *self;
        }
        let z1z1 = self.z.square();
        let z2z2 = other.z.square();
        let u1 = self.x.mul(&z2z2);
        let u2 = other.x.mul(&z1z1);
        let s1 = self.y.mul(&other.z).mul(&z2z2);
        let s2 = other.y.mul(&self.z).mul(&z1z1);
        let h = u2.add(&u1.negate(1));
        let r = s2.add(&s1.negate(1));
        let hz = h.zero_mask();
        let rz = r.zero_mask();
        let hh = h.square();
        let hhh = h.mul(&hh);
        let v = u1.mul(&hh);
        let x = r
            .square()
            .add(&hhh.negate(1))
            .add(&v.mul_small(2).negate(2));
        let y = r.mul(&v.add(&x.negate(6))).add(&s1.mul(&hhh).negate(1));
        let z = self.z.mul(&other.z).mul(&h);
        let mut result = Self {
            x,
            y,
            z,
            infinity: 0,
        };
        let finite = !(self.infinity | other.infinity) & 15;
        let equal = hz & rz & finite;
        if equal != 0 {
            result = Self::select(&result, &self.double(), equal);
        }
        result = Self::select(&result, &Self::identity(), hz & !rz & finite);
        result = Self::select(&result, other, self.infinity);
        Self::select(&result, self, other.infinity)
    }

    /// Sum all four lanes. Two public point4 additions perform the reduction;
    /// no affine conversion or inverse is used.
    pub fn sum_lanes(&self) -> PublicSimdPoint {
        let lanes = self.to_points();
        let a = Self::from_points(&[
            lanes[0],
            lanes[2],
            PublicSimdPoint::IDENTITY,
            PublicSimdPoint::IDENTITY,
        ]);
        let b = Self::from_points(&[
            lanes[1],
            lanes[3],
            PublicSimdPoint::IDENTITY,
            PublicSimdPoint::IDENTITY,
        ]);
        let pairs = a.add(&b).to_points();
        Self::from_points(&[
            pairs[0],
            PublicSimdPoint::IDENTITY,
            PublicSimdPoint::IDENTITY,
            PublicSimdPoint::IDENTITY,
        ])
        .add(&Self::from_points(&[
            pairs[1],
            PublicSimdPoint::IDENTITY,
            PublicSimdPoint::IDENTITY,
            PublicSimdPoint::IDENTITY,
        ]))
        .to_points()[0]
    }

    /// Reduce four interleaved Pippenger sums: lane r contains
    /// S_r=sum_q(q+1)B_(4q+r), R_r=sum_q B_(4q+r), with r=1..4.
    /// Therefore sum_d dB_d=sum_r(4S_r-(4-r)R_r).
    pub fn weighted_bucket_sum(sums: &Self, running: &Self) -> PublicSimdPoint {
        let doubled = running.double();
        let tripled = doubled.add(running);
        let mut correction = Self::select(running, &doubled, 2);
        correction = Self::select(&correction, &tripled, 1);
        correction = Self::select(&correction, &Self::identity(), 8);
        sums.double().double().add(&correction.negate()).sum_lanes()
    }
}
