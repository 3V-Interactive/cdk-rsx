// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Four independent public Jacobian operations on the existing SIMD128 field.
//! Formulas and lazy bounds match the scalar public_jacobian module. Finite
//! points enter only through validated AffinePoint values; no unchecked public
//! coordinate constructor is exposed. Secret multiplication is unchanged.

use super::super::super::{
    AffinePoint, FieldElement, ProjectivePoint, projective::ENDOMORPHISM_BETA,
};
use super::lanes::Word;
use super::{PublicField1 as F1, PublicField4 as F4};
use elliptic_curve::group::prime::PrimeCurveAffine;

#[path = "schnorr_independent.rs"]
mod schnorr_independent;
pub use schnorr_independent::PublicSchnorrChunkWorkspace;
pub use schnorr_independent::{PublicSchnorrSimdEquation, PublicSchnorrSimdWorkspace};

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
        #[cfg(all(target_arch = "wasm64", not(debug_assertions)))]
        {
            // A validated affine may retain a noncanonical Y after negation.
            // Normalize before using the read-only 10x26 limb view; this has
            // exactly the same magnitude-one canonical limbs as byte decode.
            Self {
                x: F1(point.x.normalize().public_verification_limbs26()),
                y: F1(point.y.normalize().public_verification_limbs26()),
                infinity: false,
            }
        }
        #[cfg(not(all(target_arch = "wasm64", not(debug_assertions))))]
        {
            // to_bytes already performs full normalization on every backend.
            Self {
                x: F1::from_bytes(&point.x.to_bytes().into()),
                y: F1::from_bytes(&point.y.to_bytes().into()),
                infinity: false,
            }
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
            point.y.negate_unit()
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

    /// Whether a finite bucket is stored with exactly Z=1. This representation
    /// test needs no normalization; false permits the ordinary mixed formula.
    /// It is useful when grouping the second update of newly assigned buckets.
    pub fn is_affine_z1(&self) -> bool {
        !self.infinity && self.z.0 == F1::ONE.0
    }

    /// Public-input point addition through the existing SIMD Jacobian kernel.
    /// Identity padding leaves only lane zero logically active. A dependent
    /// single-point chain does not become four independent computations.
    pub fn add(&self, other: &Self) -> Self {
        let a =
            PublicSimdPoint4::from_points(&[*self, Self::IDENTITY, Self::IDENTITY, Self::IDENTITY]);
        let b = PublicSimdPoint4::from_points(&[
            *other,
            Self::IDENTITY,
            Self::IDENTITY,
            Self::IDENTITY,
        ]);
        let mut result = Self::IDENTITY;
        a.add(&b).scatter_lane::<0>(&mut result);
        result
    }

    /// Public-input doubling, preserving the existing Jacobian field bounds.
    pub fn double(&self) -> Self {
        let point =
            PublicSimdPoint4::from_points(&[*self, Self::IDENTITY, Self::IDENTITY, Self::IDENTITY]);
        let mut result = Self::IDENTITY;
        point.double().scatter_lane::<0>(&mut result);
        result
    }

    /// Negate a public point without changing its scalar or normalizing it.
    pub fn negate(&self) -> Self {
        let point =
            PublicSimdPoint4::from_points(&[*self, Self::IDENTITY, Self::IDENTITY, Self::IDENTITY]);
        let mut result = Self::IDENTITY;
        point.negate().scatter_lane::<0>(&mut result);
        result
    }

    /// Normalize a caller-bounded public point array with one field inversion.
    /// Identity slots contribute a unit prefix factor and remain identities.
    /// Scratch is stack-local and contains no secret data.
    pub fn batch_to_affine<const N: usize>(points: &[Self; N]) -> [AffinePoint; N] {
        let field = |value: &F1| {
            let bytes = value.to_canonical_bytes();
            Option::<FieldElement>::from(FieldElement::from_bytes((&bytes).into())).unwrap()
        };
        let mut prefixes = [FieldElement::ONE; N];
        let mut product = FieldElement::ONE;
        for (i, point) in points.iter().enumerate() {
            prefixes[i] = product;
            if !point.infinity {
                product = product * field(&point.z);
            }
        }
        let mut inverse = product.invert().unwrap();
        let mut output = [AffinePoint::IDENTITY; N];
        for i in (0..N).rev() {
            let point = &points[i];
            if point.infinity {
                continue;
            }
            let zinv = inverse * prefixes[i];
            inverse = inverse * field(&point.z);
            let zz = zinv.square();
            output[i] = AffinePoint::new(
                (field(&point.x) * zz).normalize(),
                (field(&point.y) * zz * zinv).normalize(),
            );
        }
        output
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
    #[inline(always)]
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

    /// Gather a prefix of up to four indexed public buckets without copying
    /// full point values. Inactive lanes become identity and their indices are
    /// ignored. Active indices must be in bounds; duplicates are valid reads.
    pub fn gather_indexed(points: &[PublicSimdPoint], indices: &[usize; 4], count: usize) -> Self {
        assert!(count <= 4, "at most four SIMD lanes");
        Self::gather_masked(points, indices, ((1u16 << count) - 1) as u8)
    }

    /// Gather indexed buckets in the original residue lanes. Only the low four
    /// mask bits matter; inactive indices are never dereferenced.
    #[inline(always)]
    pub fn gather_masked(points: &[PublicSimdPoint], indices: &[usize; 4], mask: u8) -> Self {
        let mask = mask & 15;
        if mask == 0 {
            return Self::identity();
        }
        let lanes: [&PublicSimdPoint; 4] = core::array::from_fn(|lane| {
            if mask & (1 << lane) != 0 {
                &points[indices[lane]]
            } else {
                &PublicSimdPoint::IDENTITY
            }
        });
        Self {
            x: F4::from_lane_refs(lanes.map(|p| &p.x)),
            y: F4::from_lane_refs(lanes.map(|p| &p.y)),
            z: F4::from_lane_refs(lanes.map(|p| &p.z)),
            infinity: (0..4).fold(0, |m, lane| m | (u8::from(lanes[lane].infinity) << lane)),
        }
    }

    /// Scatter a prefix of up to four lanes directly into distinct bucket
    /// slots, preserving all untouched slots. All active indices are checked
    /// before any write. Duplicate active destinations are rejected.
    pub fn scatter_indexed(
        &self,
        points: &mut [PublicSimdPoint],
        indices: &[usize; 4],
        count: usize,
    ) {
        assert!(count <= 4, "at most four SIMD lanes");
        self.scatter_masked(points, indices, ((1u16 << count) - 1) as u8);
    }

    /// Scatter only the low four active mask lanes, retaining residue order.
    /// Bounds and distinctness checks precede every write; inactive indices may
    /// be arbitrary. No full point array or field encoding is materialized.
    #[inline(always)]
    pub fn scatter_masked(&self, points: &mut [PublicSimdPoint], indices: &[usize; 4], mask: u8) {
        let mask = mask & 15;
        if mask == 0 {
            return;
        }
        if mask == 15 {
            let [a, b, c, d] = points
                .get_disjoint_mut(*indices)
                .expect("distinct in-bounds SIMD buckets");
            self.scatter_refs([a, b, c, d]);
            return;
        }
        // Partial groups retain constant SIMD extraction lanes. Validate the
        // whole active set before mutating a destination.
        for lane in 0..4 {
            if mask & (1 << lane) != 0 {
                assert!(indices[lane] < points.len(), "in-bounds SIMD bucket");
                for earlier in 0..lane {
                    if mask & (1 << earlier) != 0 {
                        assert_ne!(indices[lane], indices[earlier], "distinct SIMD buckets");
                    }
                }
            }
        }
        if mask & 1 != 0 {
            self.scatter_lane::<0>(&mut points[indices[0]]);
        }
        if mask & 2 != 0 {
            self.scatter_lane::<1>(&mut points[indices[1]]);
        }
        if mask & 4 != 0 {
            self.scatter_lane::<2>(&mut points[indices[2]]);
        }
        if mask & 8 != 0 {
            self.scatter_lane::<3>(&mut points[indices[3]]);
        }
    }

    /// Compute both 2P and 3P with 7M+7S per finite lane, reusing the doubling
    /// intermediates. At Z2=2YZ, the original point is (D,8C,Z2), where
    /// D=4XY² and C=Y⁴. Adding that point to 2P therefore uses common-Z
    /// arithmetic (5M+2S) instead of a separate general addition (12M+4S).
    ///
    /// Inputs and outputs retain X<=6,Y<=3,Z<=2. Every multiply/square input
    /// has magnitude <=8; 8C is reduced to one before the Y difference. For a
    /// finite point, H=0 would imply 2P=±P and thus order one or three, which
    /// cannot occur in this validated prime-order group. Identity lanes are
    /// selected back to the canonical identity after the shared arithmetic.
    #[inline(always)]
    pub fn double_and_triple(&self) -> (Self, Self) {
        if self.infinity == 15 {
            return (*self, *self);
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
        let x2 = e.square().add(&d.mul_small(2).negate(2)); // <=4
        let y2 = e
            .mul(&d.add(&x2.negate(4)))
            .add(&c.mul_small(8).negate(8))
            .normalize_weak(); // <=1
        let z2 = self.y.mul(&self.z).mul_small(2); // <=2

        let original_y = c.mul_small(8).normalize_weak(); // <=1
        let h = x2.add(&d.negate(1)); // <=6
        let r = y2.add(&original_y.negate(1)); // <=3
        debug_assert_eq!(h.zero_mask() & !self.infinity & 15, 0);
        let hh = h.square();
        let hhh = h.mul(&hh);
        let v = d.mul(&hh);
        let x3 = r
            .square()
            .add(&hhh.negate(1))
            .add(&v.mul_small(2).negate(2)); // <=6
        let y3 = r
            .mul(&v.add(&x3.negate(6)))
            .add(&original_y.mul(&hhh).negate(1)); // <=3
        let z3 = z2.mul(&h); // <=1
        let doubled = Self {
            x: x2,
            y: y2,
            z: z2,
            infinity: 0,
        };
        let tripled = Self {
            x: x3,
            y: y3,
            z: z3,
            infinity: 0,
        };
        if self.infinity == 0 {
            (doubled, tripled)
        } else {
            let identity = Self::identity();
            (
                Self::select(&doubled, &identity, self.infinity),
                Self::select(&tripled, &identity, self.infinity),
            )
        }
    }

    #[inline(always)]
    fn scatter_refs(&self, [a, b, c, d]: [&mut PublicSimdPoint; 4]) {
        for limb in 0..10 {
            let x = self.x.0[limb].array();
            let y = self.y.0[limb].array();
            let z = self.z.0[limb].array();
            a.x.0[limb] = x[0];
            b.x.0[limb] = x[1];
            c.x.0[limb] = x[2];
            d.x.0[limb] = x[3];
            a.y.0[limb] = y[0];
            b.y.0[limb] = y[1];
            c.y.0[limb] = y[2];
            d.y.0[limb] = y[3];
            a.z.0[limb] = z[0];
            b.z.0[limb] = z[1];
            c.z.0[limb] = z[2];
            d.z.0[limb] = z[3];
        }
        a.infinity = self.infinity & 1 != 0;
        b.infinity = self.infinity & 2 != 0;
        c.infinity = self.infinity & 4 != 0;
        d.infinity = self.infinity & 8 != 0;
    }

    #[inline(always)]
    fn scatter_lane<const LANE: usize>(&self, point: &mut PublicSimdPoint) {
        for limb in 0..10 {
            point.x.0[limb] = self.x.0[limb].lane::<LANE>();
            point.y.0[limb] = self.y.0[limb].lane::<LANE>();
            point.z.0[limb] = self.z.0[limb].lane::<LANE>();
        }
        point.infinity = self.infinity & (1 << LANE) != 0;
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
    #[inline(always)]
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
        if self.infinity == 0 {
            result
        } else {
            Self::select(&result, &Self::identity(), self.infinity)
        }
    }

    /// Four copies of the established public dbl-2009-l formula.
    #[inline(always)]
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
        if self.infinity == 0 {
            result
        } else {
            Self::select(&result, &Self::identity(), self.infinity)
        }
    }

    #[inline(always)]
    fn affine_coordinates(qx: F4, qy: F4, infinity: u8) -> Self {
        let point = Self {
            x: qx,
            y: qy,
            z: F4::one(),
            infinity: 0,
        };
        if infinity == 0 {
            point
        } else {
            Self::select(&point, &Self::identity(), infinity)
        }
    }

    /// Four established madd-2004-hmv operations. Each exceptional lane is
    /// explicitly selected as identity, doubled point or unchanged operand.
    pub fn add_affine(&self, points: &[PublicSimdAffine; 4], negative: u8) -> Self {
        self.add_affine_refs(points.each_ref(), negative)
    }

    /// Add indexed validated affine inputs without materializing affine values.
    /// Only the active prefix is read; unused indices may be arbitrary.
    pub fn add_affine_indexed(
        &self,
        points: &[PublicSimdAffine],
        indices: &[usize; 4],
        count: usize,
        negative: u8,
    ) -> Self {
        self.add_affine_refs(Self::affine_refs_indexed(points, indices, count), negative)
    }

    fn affine_refs_indexed<'a>(
        points: &'a [PublicSimdAffine],
        indices: &[usize; 4],
        count: usize,
    ) -> [&'a PublicSimdAffine; 4] {
        assert!(count <= 4, "at most four affine SIMD inputs");
        Self::affine_refs_masked(points, indices, ((1u16 << count) - 1) as u8)
    }

    fn affine_refs_masked<'a>(
        points: &'a [PublicSimdAffine],
        indices: &[usize; 4],
        mask: u8,
    ) -> [&'a PublicSimdAffine; 4] {
        core::array::from_fn(|lane| {
            if mask & (1 << lane) != 0 {
                &points[indices[lane]]
            } else {
                &PublicSimdAffine::IDENTITY
            }
        })
    }

    /// Add borrowed affine inputs in their original SIMD lanes. Inactive
    /// indices are ignored and use identity padding; only low mask bits matter.
    #[inline(always)]
    pub fn add_affine_masked_indexed(
        &self,
        points: &[PublicSimdAffine],
        indices: &[usize; 4],
        mask: u8,
        negative: u8,
    ) -> Self {
        self.add_affine_refs(
            Self::affine_refs_masked(points, indices, mask & 15),
            negative,
        )
    }

    #[inline(always)]
    fn add_affine_refs(&self, points: [&PublicSimdAffine; 4], negative: u8) -> Self {
        let qinf = (0..4).fold(0, |mask, i| mask | (u8::from(points[i].infinity) << i));
        if qinf == 15 {
            return *self;
        }
        let qx = F4::from_lane_refs(points.map(|p| &p.x));
        let y = F4::from_lane_refs(points.map(|p| &p.y));
        let qy = F4::select(&y, &y.negate(1), negative);
        if self.infinity == 15 {
            return Self::affine_coordinates(qx, qy, qinf);
        }
        let zz = self.z.square();
        let u = qx.mul(&zz);
        let s = qy.mul(&zz).mul(&self.z);
        let h = u.add(&self.x.negate(6));
        let r = s.add(&self.y.negate(3));
        let finite = !(self.infinity | qinf) & 15;
        let exceptional = h.zero_mask() & finite;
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
        if exceptional != 0 {
            // r==0 distinguishes doubling/opposite only when finite h==0.
            let rz = r.zero_mask();
            let equal = exceptional & rz;
            if equal != 0 {
                result = Self::select(&result, &self.double(), equal);
            }
            let opposite = exceptional & !rz;
            if opposite != 0 {
                result = Self::select(&result, &Self::identity(), opposite);
            }
        }
        if self.infinity != 0 {
            result = Self::select(
                &result,
                &Self::affine_coordinates(qx, qy, qinf),
                self.infinity,
            );
        }
        if qinf == 0 {
            result
        } else {
            Self::select(&result, self, qinf)
        }
    }

    /// Public mixed addition specialized to finite accumulator lanes stored at
    /// exactly Z=1. Those lanes use the established affine-pair 4M+2S formula;
    /// any finite Z!=1 lane falls back to ordinary mixed addition for the whole
    /// group. Identity, equal and opposite lanes retain the same handling.
    ///
    /// No unchecked coordinate import is needed: callers can group buckets by
    /// PublicSimdPoint::is_affine_z1(), while this method checks the condition
    /// again. The returned coordinates retain X<=6,Y<=3,Z<=2.
    pub fn add_affine_z1(&self, points: &[PublicSimdAffine; 4], negative: u8) -> Self {
        self.add_affine_z1_refs(points.each_ref(), negative)
    }

    /// Checked unit-Z addition with borrowed indexed affine inputs. Bounds and
    /// fallback are identical to add_affine_z1; no unchecked point is imported.
    pub fn add_affine_z1_indexed(
        &self,
        points: &[PublicSimdAffine],
        indices: &[usize; 4],
        count: usize,
        negative: u8,
    ) -> Self {
        self.add_affine_z1_refs(Self::affine_refs_indexed(points, indices, count), negative)
    }

    fn add_affine_z1_refs(&self, points: [&PublicSimdAffine; 4], negative: u8) -> Self {
        let qinf = (0..4).fold(0, |mask, i| mask | (u8::from(points[i].infinity) << i));
        if qinf == 15 {
            return *self;
        }
        let finite = !(self.infinity | qinf) & 15;
        let mut z_mismatch = self.z.0[0] ^ Word::splat(1);
        for limb in &self.z.0[1..] {
            z_mismatch = z_mismatch | *limb;
        }
        let z_one = z_mismatch.eq(Word::splat(0)).bits();
        if finite & !z_one != 0 {
            return self.add_affine_refs(points, negative);
        }

        let qx = F4::from_lane_refs(points.map(|p| &p.x));
        let y = F4::from_lane_refs(points.map(|p| &p.y));
        let qy = F4::select(&y, &y.negate(1), negative);
        if self.infinity == 15 {
            return Self::affine_coordinates(qx, qy, qinf);
        }
        // With Z=1, U=qx and S=qy. H enters at magnitude <=8; R at
        // <=6 even when the incoming affine Y is negated. Weak reduction of H
        // is needed because it is also the output Z (magnitude <=1).
        let h = qx.add(&self.x.negate(6)).normalize_weak();
        let r = qy.add(&self.y.negate(3));
        let exceptional = h.zero_mask() & finite;
        let hh = h.square();
        let hhh = h.mul(&hh);
        let v = self.x.mul(&hh);
        let x = r
            .square()
            .add(&hhh.negate(1))
            .add(&v.mul_small(2).negate(2));
        let y = r.mul(&v.add(&x.negate(6))).add(&self.y.mul(&hhh).negate(1));
        let mut result = Self {
            x,
            y,
            z: h,
            infinity: 0,
        };
        if exceptional != 0 {
            let rz = r.zero_mask();
            let equal = exceptional & rz;
            if equal != 0 {
                result = Self::select(&result, &self.double(), equal);
            }
            let opposite = exceptional & !rz;
            if opposite != 0 {
                result = Self::select(&result, &Self::identity(), opposite);
            }
        }
        if self.infinity != 0 {
            result = Self::select(
                &result,
                &Self::affine_coordinates(qx, qy, qinf),
                self.infinity,
            );
        }
        if qinf == 0 {
            result
        } else {
            Self::select(&result, self, qinf)
        }
    }

    /// Four 11M+5S public Jacobian additions. Squaring Z1+Z2 replaces one
    /// multiplication in the output Z, compared with add-1998-cmo-2. The
    /// doubled H/r representation scales the ordinary result by (4,8,2).
    /// Equal/opposite and identity cases remain explicit in every lane.
    /// Output bounds remain X<=6,Y<=3,Z<=2; weak Y reduction consumes its
    /// temporary magnitude four before the result can enter another formula.
    #[inline(always)]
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
        let finite = !(self.infinity | other.infinity) & 15;
        let exceptional = h.zero_mask() & finite;
        let i = h.mul_small(2).square(); // H<=3, so 2H<=6.
        let j = h.mul(&i);
        let r = r.mul_small(2); // <=6
        let v = u1.mul(&i);
        let x = r.square().add(&j.negate(1)).add(&v.mul_small(2).negate(2));
        let y = r
            .mul(&v.add(&x.negate(6)))
            .add(&s1.mul(&j).mul_small(2).negate(2))
            .normalize_weak(); // Temporary magnitude <=4, reduced to one.
        let z = self
            .z
            .add(&other.z)
            .square()
            .add(&z1z1.negate(1))
            .add(&z2z2.negate(1))
            .mul(&h); // Product inputs <=5 and <=3.
        let mut result = Self {
            x,
            y,
            z,
            infinity: 0,
        };
        if exceptional != 0 {
            let rz = r.zero_mask();
            let equal = exceptional & rz;
            if equal != 0 {
                result = Self::select(&result, &self.double(), equal);
            }
            let opposite = exceptional & !rz;
            if opposite != 0 {
                result = Self::select(&result, &Self::identity(), opposite);
            }
        }
        if self.infinity != 0 {
            result = Self::select(&result, other, self.infinity);
        }
        if other.infinity == 0 {
            result
        } else {
            Self::select(&result, self, other.infinity)
        }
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

#[cfg(test)]
mod lazy_bound_tests {
    use super::*;

    fn maximal_representatives(point: &PublicSimdPoint4) -> PublicSimdPoint4 {
        // Add field-zero multiples of p without changing the curve point.
        // negate(m) has magnitude m+1, so these reach exactly the public
        // input bounds X<=6,Y<=3,Z<=2 from normalized affine coordinates.
        let zero = F4::zero();
        PublicSimdPoint4 {
            x: point.x.add(&zero.negate(4)),
            y: point.y.add(&zero.negate(1)),
            z: point.z.add(&zero.negate(0)),
            infinity: point.infinity,
        }
    }

    fn equal(a: &PublicSimdPoint4, b: &PublicSimdPoint4) {
        for (a, b) in a.to_points().iter().zip(b.to_points()) {
            assert_eq!(a.to_affine(), b.to_affine());
            assert_eq!(a.is_identity(), b.is_identity());
        }
    }

    #[test]
    fn fused_double_triple_accepts_maximal_lazy_bounds_in_every_identity_lane_mask() {
        let g = ProjectivePoint::GENERATOR;
        let ordinary = [g, -g, g.double(), g.endomorphism()];
        let affine = ordinary.map(|point| PublicSimdAffine::from_affine(&point.to_affine()));
        let base = PublicSimdPoint4::identity().add_affine(&affine, 0);
        let maximum = maximal_representatives(&base);
        for mask in 0..16 {
            let point = PublicSimdPoint4::select(&maximum, &PublicSimdPoint4::identity(), mask);
            let original = PublicSimdPoint4::select(&base, &PublicSimdPoint4::identity(), mask);
            let (doubled, tripled) = point.double_and_triple();
            let twice = original.double();
            equal(&doubled, &twice);
            equal(&tripled, &twice.add(&original));
        }
    }

    #[test]
    fn jacobian_add_accepts_both_maximal_lazy_bounds_and_all_exception_masks() {
        let g = ProjectivePoint::GENERATOR;
        let a = [g, -g, g.double(), g.endomorphism()];
        let left = PublicSimdPoint4::identity().add_affine(
            &a.map(|point| PublicSimdAffine::from_affine(&point.to_affine())),
            0,
        );
        let left = maximal_representatives(&left);
        for b in [
            a,
            a.map(|point| -point),
            a.map(|point| point.endomorphism()),
            a.map(|point| point.double()),
        ] {
            let right = PublicSimdPoint4::identity().add_affine(
                &b.map(|point| PublicSimdAffine::from_affine(&point.to_affine())),
                0,
            );
            let right = maximal_representatives(&right);
            for left_mask in 0..16 {
                let input_left =
                    PublicSimdPoint4::select(&left, &PublicSimdPoint4::identity(), left_mask);
                for right_mask in 0..16 {
                    let input_right =
                        PublicSimdPoint4::select(&right, &PublicSimdPoint4::identity(), right_mask);
                    let actual = input_left.add(&input_right).to_points();
                    for lane in 0..4 {
                        let x = if left_mask & (1 << lane) == 0 {
                            a[lane]
                        } else {
                            ProjectivePoint::IDENTITY
                        };
                        let y = if right_mask & (1 << lane) == 0 {
                            b[lane]
                        } else {
                            ProjectivePoint::IDENTITY
                        };
                        assert_eq!(
                            actual[lane].to_projective(),
                            x + y,
                            "left{left_mask}/right{right_mask}/lane{lane}"
                        );
                    }
                }
            }
        }
    }
}
