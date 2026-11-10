// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Experimental public MSM coordinates: x=X/ZZ, y=Y/ZZZ, ZZ^3=ZZZ^2.
//!
//! Independent formulas from EFD XYZZ add/madd/mmadd-2008-s. The a=0
//! doubling reuses the established Jacobian A/B/C/D/E/F core. This separate
//! type never enters signing or the independent Schnorr verification ladder.
//! Finite inputs enter only through already validated affine points.
//!
//! Invariant: X magnitude<=6, Y<=3, ZZ<=1, ZZZ<=1; every multiplication
//! and square input is<=8. Identity flags select canonical padding explicitly.

use super::{AffinePoint, FieldElement, ProjectivePoint, PublicSimdAffine, Word, F1, F4};

/// Opaque public MSM bucket with cached squared/cubed projective denominator.
#[derive(Clone, Copy)]
pub struct PublicXyzzPoint {
    x: F1,
    y: F1,
    zz: F1,
    zzz: F1,
    infinity: bool,
}

impl PublicXyzzPoint {
    /// Canonical identity, suitable for caller-owned public scratch.
    pub const IDENTITY: Self = Self {
        x: F1::ZERO,
        y: F1::ONE,
        zz: F1::ZERO,
        zzz: F1::ZERO,
        infinity: true,
    };

    /// Assign a freshly checked affine point without point arithmetic.
    pub fn from_affine(point: &PublicSimdAffine, negative: bool) -> Self {
        if point.infinity {
            return Self::IDENTITY;
        }
        Self {
            x: point.x,
            y: if negative {
                point.y.negate_unit()
            } else {
                point.y
            },
            zz: F1::ONE,
            zzz: F1::ONE,
            infinity: false,
        }
    }

    /// Test identity without normalization or inversion.
    pub fn is_identity(&self) -> bool {
        self.infinity
    }

    /// Representation test permitting the checked affine-pair leaf.
    pub fn is_affine_z1(&self) -> bool {
        !self.infinity && self.zz.0 == F1::ONE.0 && self.zzz.0 == F1::ONE.0
    }

    /// Public scalar wrapper; bulk users should retain four active lanes.
    pub fn double(&self) -> Self {
        let point =
            PublicXyzzPoint4::from_points(&[*self, Self::IDENTITY, Self::IDENTITY, Self::IDENTITY]);
        let mut result = Self::IDENTITY;
        point.double().scatter_lane::<0>(&mut result);
        result
    }

    /// Public scalar addition with complete exceptional-case handling.
    pub fn add(&self, other: &Self) -> Self {
        let a =
            PublicXyzzPoint4::from_points(&[*self, Self::IDENTITY, Self::IDENTITY, Self::IDENTITY]);
        let b = PublicXyzzPoint4::from_points(&[
            *other,
            Self::IDENTITY,
            Self::IDENTITY,
            Self::IDENTITY,
        ]);
        let mut result = Self::IDENTITY;
        a.add(&b).scatter_lane::<0>(&mut result);
        result
    }

    /// Negate public scratch while preserving coordinate bounds.
    pub fn negate(&self) -> Self {
        let point =
            PublicXyzzPoint4::from_points(&[*self, Self::IDENTITY, Self::IDENTITY, Self::IDENTITY]);
        let mut result = Self::IDENTITY;
        point.negate().scatter_lane::<0>(&mut result);
        result
    }

    /// Normalize an explicitly bounded array using one public field inversion.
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
                product = product * field(&point.zzz);
            }
        }
        let mut inverse = product.invert().unwrap();
        let mut output = [AffinePoint::IDENTITY; N];
        for i in (0..N).rev() {
            let point = &points[i];
            if point.infinity {
                continue;
            }
            let zzz_inverse = inverse * prefixes[i];
            inverse = inverse * field(&point.zzz);
            // (ZZ/ZZZ)^2=1/ZZ, because ZZ^3=ZZZ^2.
            let zz_inverse = (field(&point.zz) * zzz_inverse).square();
            output[i] = AffinePoint::new(
                (field(&point.x) * zz_inverse).normalize(),
                (field(&point.y) * zzz_inverse).normalize(),
            );
        }
        output
    }

    /// Convert a public result; a finite conversion performs one inversion.
    pub fn to_affine(&self) -> AffinePoint {
        if self.infinity {
            AffinePoint::IDENTITY
        } else {
            Self::batch_to_affine(&[*self])[0]
        }
    }

    /// Group-type convenience conversion for differential checks.
    pub fn to_projective(&self) -> ProjectivePoint {
        self.to_affine().into()
    }
}

/// Four public MSM accumulators; the independent Schnorr point type is separate.
#[derive(Clone, Copy)]
pub struct PublicXyzzPoint4 {
    x: F4,
    y: F4,
    zz: F4,
    zzz: F4,
    infinity: u8,
}

impl PublicXyzzPoint4 {
    /// Four canonical identity lanes.
    pub fn identity() -> Self {
        Self {
            x: F4::zero(),
            y: F4::one(),
            zz: F4::zero(),
            zzz: F4::zero(),
            infinity: 15,
        }
    }

    /// Pack validated public scratch without normalizing its coordinates.
    pub fn from_points(points: &[PublicXyzzPoint; 4]) -> Self {
        Self {
            x: F4::from_lane_refs(points.each_ref().map(|p| &p.x)),
            y: F4::from_lane_refs(points.each_ref().map(|p| &p.y)),
            zz: F4::from_lane_refs(points.each_ref().map(|p| &p.zz)),
            zzz: F4::from_lane_refs(points.each_ref().map(|p| &p.zzz)),
            infinity: (0..4).fold(0, |m, i| m | (u8::from(points[i].infinity) << i)),
        }
    }

    /// Unpack all four lanes, retaining lazy magnitudes.
    pub fn to_points(&self) -> [PublicXyzzPoint; 4] {
        let x = self.x.to_lanes();
        let y = self.y.to_lanes();
        let zz = self.zz.to_lanes();
        let zzz = self.zzz.to_lanes();
        core::array::from_fn(|i| PublicXyzzPoint {
            x: x[i],
            y: y[i],
            zz: zz[i],
            zzz: zzz[i],
            infinity: self.infinity & (1 << i) != 0,
        })
    }

    /// Gather an active prefix; inactive indices are never read.
    pub fn gather_indexed(points: &[PublicXyzzPoint], indices: &[usize; 4], count: usize) -> Self {
        assert!(count <= 4);
        Self::gather_masked(points, indices, ((1u16 << count) - 1) as u8)
    }

    /// Gather fixed residue lanes under a public mask.
    #[inline(always)]
    pub fn gather_masked(points: &[PublicXyzzPoint], indices: &[usize; 4], mask: u8) -> Self {
        let mask = mask & 15;
        if mask == 0 {
            return Self::identity();
        }
        let lanes: [&PublicXyzzPoint; 4] = core::array::from_fn(|i| {
            if mask & (1 << i) != 0 {
                &points[indices[i]]
            } else {
                &PublicXyzzPoint::IDENTITY
            }
        });
        Self {
            x: F4::from_lane_refs(lanes.map(|p| &p.x)),
            y: F4::from_lane_refs(lanes.map(|p| &p.y)),
            zz: F4::from_lane_refs(lanes.map(|p| &p.zz)),
            zzz: F4::from_lane_refs(lanes.map(|p| &p.zzz)),
            infinity: (0..4).fold(0, |m, i| m | (u8::from(lanes[i].infinity) << i)),
        }
    }

    /// Scatter a public prefix into distinct checked bucket destinations.
    pub fn scatter_indexed(
        &self,
        points: &mut [PublicXyzzPoint],
        indices: &[usize; 4],
        count: usize,
    ) {
        assert!(count <= 4);
        self.scatter_masked(points, indices, ((1u16 << count) - 1) as u8);
    }

    /// Scatter selected lanes, validating every destination before any write.
    #[inline(always)]
    pub fn scatter_masked(&self, points: &mut [PublicXyzzPoint], indices: &[usize; 4], mask: u8) {
        let mask = mask & 15;
        if mask == 0 {
            return;
        }
        if mask == 15 {
            let [a, b, c, d] = points
                .get_disjoint_mut(*indices)
                .expect("distinct in-bounds XYZZ buckets");
            self.scatter_refs([a, b, c, d]);
            return;
        }
        for lane in 0..4 {
            if mask & (1 << lane) != 0 {
                assert!(indices[lane] < points.len());
                for earlier in 0..lane {
                    if mask & (1 << earlier) != 0 {
                        assert_ne!(indices[lane], indices[earlier]);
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

    #[inline(always)]
    fn scatter_refs(&self, [a, b, c, d]: [&mut PublicXyzzPoint; 4]) {
        for limb in 0..10 {
            let x = self.x.0[limb].array();
            let y = self.y.0[limb].array();
            let zz = self.zz.0[limb].array();
            let zzz = self.zzz.0[limb].array();
            a.x.0[limb] = x[0];
            b.x.0[limb] = x[1];
            c.x.0[limb] = x[2];
            d.x.0[limb] = x[3];
            a.y.0[limb] = y[0];
            b.y.0[limb] = y[1];
            c.y.0[limb] = y[2];
            d.y.0[limb] = y[3];
            a.zz.0[limb] = zz[0];
            b.zz.0[limb] = zz[1];
            c.zz.0[limb] = zz[2];
            d.zz.0[limb] = zz[3];
            a.zzz.0[limb] = zzz[0];
            b.zzz.0[limb] = zzz[1];
            c.zzz.0[limb] = zzz[2];
            d.zzz.0[limb] = zzz[3];
        }
        a.infinity = self.infinity & 1 != 0;
        b.infinity = self.infinity & 2 != 0;
        c.infinity = self.infinity & 4 != 0;
        d.infinity = self.infinity & 8 != 0;
    }

    #[inline(always)]
    fn scatter_lane<const LANE: usize>(&self, point: &mut PublicXyzzPoint) {
        for limb in 0..10 {
            point.x.0[limb] = self.x.0[limb].lane::<LANE>();
            point.y.0[limb] = self.y.0[limb].lane::<LANE>();
            point.zz.0[limb] = self.zz.0[limb].lane::<LANE>();
            point.zzz.0[limb] = self.zzz.0[limb].lane::<LANE>();
        }
        point.infinity = self.infinity & (1 << LANE) != 0;
    }

    /// Select b in set public lanes, otherwise a.
    #[inline(always)]
    pub fn select(a: &Self, b: &Self, mask: u8) -> Self {
        Self {
            x: F4::select(&a.x, &b.x, mask),
            y: F4::select(&a.y, &b.y, mask),
            zz: F4::select(&a.zz, &b.zz, mask),
            zzz: F4::select(&a.zzz, &b.zzz, mask),
            infinity: ((a.infinity & !mask) | (b.infinity & mask)) & 15,
        }
    }

    /// Negate finite lanes; restore canonical identity padding.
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

    // Shared a=0 doubling core; also exposes D=4XY^2 and C=Y^4 for tripling.
    #[inline(always)]
    fn double_core(&self) -> (Self, F4, F4) {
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
        let x = e.square().add(&d.mul_small(2).negate(2));
        let y = e
            .mul(&d.add(&x.negate(4)))
            .add(&c.mul_small(8).negate(8))
            .normalize_weak();
        let zz = self.zz.mul(&b.mul_small(4));
        let zzz = self.zzz.mul(&self.y.mul(&b).mul_small(8));
        (
            Self {
                x,
                y,
                zz,
                zzz,
                infinity: 0,
            },
            d,
            c,
        )
    }

    /// Four a=0 doublings, 4M+5S; finite prime-order points have nonzero Y.
    #[inline(always)]
    pub fn double(&self) -> Self {
        if self.infinity == 15 {
            return *self;
        }
        let (result, _, _) = self.double_core();
        if self.infinity == 0 {
            result
        } else {
            Self::select(&result, &Self::identity(), self.infinity)
        }
    }

    /// Share the doubling core and common-denominator addition for 2P and 3P.
    #[inline(always)]
    pub fn double_and_triple(&self) -> (Self, Self) {
        if self.infinity == 15 {
            return (*self, *self);
        }
        let (doubled, d, c) = self.double_core();
        let original_y = c.mul_small(8).normalize_weak();
        let h = doubled.x.add(&d.negate(1));
        let r = doubled.y.add(&original_y.negate(1));
        debug_assert_eq!(h.zero_mask() & !self.infinity & 15, 0);
        let hh = h.square();
        let hhh = h.mul(&hh);
        let v = d.mul(&hh);
        let x = r
            .square()
            .add(&hhh.negate(1))
            .add(&v.mul_small(2).negate(2));
        let y = r
            .mul(&v.add(&x.negate(6)))
            .add(&original_y.mul(&hhh).negate(1));
        let tripled = Self {
            x,
            y,
            zz: doubled.zz.mul(&hh),
            zzz: doubled.zzz.mul(&hhh),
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
    fn affine_coordinates(x: F4, y: F4, infinity: u8) -> Self {
        let point = Self {
            x,
            y,
            zz: F4::one(),
            zzz: F4::one(),
            infinity: 0,
        };
        if infinity == 0 {
            point
        } else {
            Self::select(&point, &Self::identity(), infinity)
        }
    }

    fn affine_refs_indexed<'a>(
        points: &'a [PublicSimdAffine],
        indices: &[usize; 4],
        count: usize,
    ) -> [&'a PublicSimdAffine; 4] {
        assert!(count <= 4);
        Self::affine_refs_masked(points, indices, ((1u16 << count) - 1) as u8)
    }

    fn affine_refs_masked<'a>(
        points: &'a [PublicSimdAffine],
        indices: &[usize; 4],
        mask: u8,
    ) -> [&'a PublicSimdAffine; 4] {
        core::array::from_fn(|i| {
            if mask & (1 << i) != 0 {
                &points[indices[i]]
            } else {
                &PublicSimdAffine::IDENTITY
            }
        })
    }

    /// Four checked mixed additions, 8M+2S on finite general lanes.
    pub fn add_affine(&self, points: &[PublicSimdAffine; 4], negative: u8) -> Self {
        self.add_affine_refs(points.each_ref(), negative)
    }

    /// Borrow indexed affine inputs; inactive indices are ignored.
    pub fn add_affine_indexed(
        &self,
        points: &[PublicSimdAffine],
        indices: &[usize; 4],
        count: usize,
        negative: u8,
    ) -> Self {
        self.add_affine_refs(Self::affine_refs_indexed(points, indices, count), negative)
    }

    /// Preserve residue lanes under a public input mask.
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

    /// Update public bucket-chain lanes in place. Ordinary finite additions
    /// write their coordinates directly into the accumulator, without returning
    /// a complete four-point value. Masked input indices are never read, and
    /// their existing lanes retain their exact bounded representations.
    pub fn add_affine_masked_indexed_assign(
        &mut self,
        points: &[PublicSimdAffine],
        indices: &[usize; 4],
        mask: u8,
        negative: u8,
    ) {
        let points = Self::affine_refs_masked(points, indices, mask & 15);
        let qinf = (0..4).fold(0, |m, i| m | (u8::from(points[i].infinity) << i));
        if qinf == 15 {
            return;
        }
        // Identity and equal/opposite points keep the established complete
        // formula. No accumulator field changes before either fallback.
        if self.infinity != 0 {
            *self = self.mixed::<false>(points, negative);
            return;
        }
        let qx = F4::from_lane_refs(points.map(|p| &p.x));
        let y = F4::from_lane_refs(points.map(|p| &p.y));
        let qy = F4::select(&y, &y.negate(1), negative);
        let u = qx.mul(&self.zz);
        let s = qy.mul(&self.zzz);
        let h = u.add(&self.x.negate(6)); // <=8
        let r = s.add(&self.y.negate(3)); // <=6
        if h.zero_mask() & !qinf & 15 != 0 {
            *self = self.mixed::<false>(points, negative);
            return;
        }
        let hh = h.square();
        let hhh = h.mul(&hh);
        let v = self.x.mul(&hh);
        let x = r
            .square()
            .add(&hhh.negate(1))
            .add(&v.mul_small(2).negate(2));
        let y = r.mul(&v.add(&x.negate(6))).add(&self.y.mul(&hhh).negate(1));
        // Every use of the old X/Y precedes its write. Each denominator's old
        // value is used only in its own output, so no whole-point copy is needed.
        if qinf == 0 {
            self.x = x;
            self.y = y;
            self.zz = self.zz.mul(&hh);
            self.zzz = self.zzz.mul(&hhh);
        } else {
            self.x = F4::select(&x, &self.x, qinf);
            self.y = F4::select(&y, &self.y, qinf);
            self.zz = F4::select(&self.zz.mul(&hh), &self.zz, qinf);
            self.zzz = F4::select(&self.zzz.mul(&hhh), &self.zzz, qinf);
        }
    }

    #[inline(always)]
    fn add_affine_refs(&self, points: [&PublicSimdAffine; 4], negative: u8) -> Self {
        self.mixed::<false>(points, negative)
    }

    /// Checked 4M+2S affine-pair leaf, with general mixed fallback.
    pub fn add_affine_z1(&self, points: &[PublicSimdAffine; 4], negative: u8) -> Self {
        self.add_affine_z1_refs(points.each_ref(), negative)
    }

    /// Indexed checked affine-pair leaf, including inactive padding.
    pub fn add_affine_z1_indexed(
        &self,
        points: &[PublicSimdAffine],
        indices: &[usize; 4],
        count: usize,
        negative: u8,
    ) -> Self {
        self.add_affine_z1_refs(Self::affine_refs_indexed(points, indices, count), negative)
    }

    #[inline(always)]
    fn add_affine_z1_refs(&self, points: [&PublicSimdAffine; 4], negative: u8) -> Self {
        let qinf = (0..4).fold(0, |m, i| m | (u8::from(points[i].infinity) << i));
        let finite = !(self.infinity | qinf) & 15;
        let mut mismatch = (self.zz.0[0] ^ Word::splat(1)) | (self.zzz.0[0] ^ Word::splat(1));
        for i in 1..10 {
            mismatch = mismatch | self.zz.0[i] | self.zzz.0[i];
        }
        let one = mismatch.eq(Word::splat(0)).bits();
        if finite & !one != 0 {
            self.mixed::<false>(points, negative)
        } else {
            self.mixed::<true>(points, negative)
        }
    }

    #[inline(always)]
    fn mixed<const UNIT: bool>(&self, points: [&PublicSimdAffine; 4], negative: u8) -> Self {
        let qinf = (0..4).fold(0, |m, i| m | (u8::from(points[i].infinity) << i));
        if qinf == 15 {
            return *self;
        }
        let qx = F4::from_lane_refs(points.map(|p| &p.x));
        let y = F4::from_lane_refs(points.map(|p| &p.y));
        let qy = F4::select(&y, &y.negate(1), negative);
        if self.infinity == 15 {
            return Self::affine_coordinates(qx, qy, qinf);
        }
        let u = if UNIT { qx } else { qx.mul(&self.zz) };
        let s = if UNIT { qy } else { qy.mul(&self.zzz) };
        let h = u.add(&self.x.negate(6)); // <=8
        let r = s.add(&self.y.negate(3)); // <=6, including negated unit affine.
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
        let mut result = Self {
            x,
            y,
            zz: if UNIT { hh } else { self.zz.mul(&hh) },
            zzz: if UNIT { hhh } else { self.zzz.mul(&hhh) },
            infinity: 0,
        };
        if exceptional != 0 {
            let equal = exceptional & r.zero_mask();
            if equal != 0 {
                result = Self::select(&result, &self.double(), equal);
            }
            let opposite = exceptional & !equal;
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

    /// Four complete public general additions, 12M+2S on ordinary finite lanes.
    #[inline(always)]
    pub fn add(&self, other: &Self) -> Self {
        if self.infinity == 15 {
            return *other;
        }
        if other.infinity == 15 {
            return *self;
        }
        let u1 = self.x.mul(&other.zz);
        let u2 = other.x.mul(&self.zz);
        let s1 = self.y.mul(&other.zzz);
        let s2 = other.y.mul(&self.zzz);
        let h = u2.add(&u1.negate(1));
        let r = s2.add(&s1.negate(1));
        let finite = !(self.infinity | other.infinity) & 15;
        let exceptional = h.zero_mask() & finite;
        let hh = h.square();
        let hhh = h.mul(&hh);
        let v = u1.mul(&hh);
        let x = r
            .square()
            .add(&hhh.negate(1))
            .add(&v.mul_small(2).negate(2));
        let y = r.mul(&v.add(&x.negate(6))).add(&s1.mul(&hhh).negate(1));
        let mut result = Self {
            x,
            y,
            zz: self.zz.mul(&other.zz).mul(&hh),
            zzz: self.zzz.mul(&other.zzz).mul(&hhh),
            infinity: 0,
        };
        if exceptional != 0 {
            let equal = exceptional & r.zero_mask();
            if equal != 0 {
                result = Self::select(&result, &self.double(), equal);
            }
            let opposite = exceptional & !equal;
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

    /// Sum all lanes without affine conversion.
    pub fn sum_lanes(&self) -> PublicXyzzPoint {
        let lanes = self.to_points();
        let pairs = Self::from_points(&[
            lanes[0],
            lanes[2],
            PublicXyzzPoint::IDENTITY,
            PublicXyzzPoint::IDENTITY,
        ])
        .add(&Self::from_points(&[
            lanes[1],
            lanes[3],
            PublicXyzzPoint::IDENTITY,
            PublicXyzzPoint::IDENTITY,
        ]))
        .to_points();
        Self::from_points(&[
            pairs[0],
            PublicXyzzPoint::IDENTITY,
            PublicXyzzPoint::IDENTITY,
            PublicXyzzPoint::IDENTITY,
        ])
        .add(&Self::from_points(&[
            pairs[1],
            PublicXyzzPoint::IDENTITY,
            PublicXyzzPoint::IDENTITY,
            PublicXyzzPoint::IDENTITY,
        ]))
        .to_points()[0]
    }
}

#[cfg(test)]
#[path = "xyzz/tests.rs"]
mod tests;
