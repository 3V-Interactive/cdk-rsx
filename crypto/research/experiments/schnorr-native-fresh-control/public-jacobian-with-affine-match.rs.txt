// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Variable-time Jacobian arithmetic used only by public verification.
//!
//! This is a separate accumulator: existing complete homogeneous formulas and
//! every secret-scalar operation remain unchanged. Coordinates represent
//! x = X/Z^2 and y = Y/Z^3. The formulas are independently expressed from EFD
//! `dbl-2009-l` (a=0), `madd-2004-hmv` and `add-1998-cmo-2`:
//! <https://www.hyperelliptic.org/EFD/g1p/auto-shortw-jacobian-0.html>.
//!
//! The incomplete addition formula explicitly handles infinity, equal points
//! and opposite points. Only validated affine points enter this module.

use super::{AffinePoint, FieldElement, Scalar};
use elliptic_curve::group::prime::PrimeCurveAffine;

/// Private process-local public accumulator. The lazy-reduction invariants are
/// X magnitude <= 6, Y <= 3, and Z <= 2. Every multiplication/square operand is
/// consequently <= 8, including differences passed to a multiplication.
#[derive(Clone, Copy)]
pub(super) struct PublicJacobian {
    x: FieldElement,
    y: FieldElement,
    z: FieldElement,
    infinity: bool,
}

impl PublicJacobian {
    pub(super) const IDENTITY: Self = Self {
        x: FieldElement::ZERO,
        y: FieldElement::ONE,
        z: FieldElement::ZERO,
        infinity: true,
    };

    pub(super) fn is_identity(&self) -> bool {
        self.infinity
    }

    pub(super) fn to_affine(&self) -> AffinePoint {
        if self.infinity {
            return AffinePoint::IDENTITY;
        }
        let inverse = self.z.invert().unwrap();
        let square = inverse.square();
        AffinePoint::new(
            (self.x * square).normalize(),
            (self.y * square * inverse).normalize(),
        )
    }

    /// Compare a finite public result with a validated affine target without
    /// inversion. Both coordinates are checked; opposite-Y points never match.
    pub(super) fn matches_affine(&self, point: &AffinePoint) -> bool {
        if self.infinity || bool::from(point.is_identity()) {
            return false;
        }
        let zz = self.z.square();
        if !bool::from((self.x + (point.x * zz).negate(1)).normalizes_to_zero()) {
            return false;
        }
        let zzz = zz * self.z;
        bool::from((self.y + (point.y * zzz).negate(1)).normalizes_to_zero())
    }

    /// Public-input Jacobian addition,12M+4S. This is the same unscaled
    /// Jacobian relation as add-1998-cmo-2. Both identities and the equal/opposite
    /// exceptional cases are explicit; output magnitudes remain X<=6,Y<=3,Z<=2.
    pub(super) fn add(&self, other: &Self) -> Self {
        if self.infinity {
            return *other;
        }
        if other.infinity {
            return *self;
        }
        let z1z1 = self.z.square();
        let z2z2 = other.z.square();
        let u1 = self.x * z2z2;
        let u2 = other.x * z1z1;
        let s1 = self.y * other.z * z2z2;
        let s2 = other.y * self.z * z1z1;
        let h = u2 + u1.negate(1); // <=3
        let r = s2 + s1.negate(1); // <=3
        if bool::from(h.normalizes_to_zero()) {
            return if bool::from(r.normalizes_to_zero()) {
                self.double()
            } else {
                Self::IDENTITY
            };
        }
        let hh = h.square();
        let hhh = h * hh;
        let v = u1 * hh;
        let x = r.square() + hhh.negate(1) + v.double().negate(2); // <=6
        let y = r * (v + x.negate(6)) + (s1 * hhh).negate(1); // <=3
        let z = self.z * other.z * h;
        Self {
            x,
            y,
            z,
            infinity: false,
        }
    }

    /// 2M + 5S. On the validated prime-order curve a finite point cannot have
    /// Y=0, so doubling a finite point cannot produce infinity.
    pub(super) fn double(&self) -> Self {
        if self.infinity {
            return Self::IDENTITY;
        }
        let a = self.x.square();
        let b = self.y.square();
        let c = b.square();
        // (X+B) has magnitude <= 7. The unreduced D has magnitude <= 10.
        let d = ((self.x + b).square() + a.negate(1) + c.negate(1))
            .double()
            .normalize_weak();
        let e = a.mul_single(3);
        let f = e.square();
        let x = f + d.double().negate(2); // magnitude <= 4
        let y = (e * (d + x.negate(4)) + c.mul_single(8).negate(8)).normalize_weak();
        let z = (self.y * self.z).double();
        Self {
            x,
            y,
            z,
            infinity: false,
        }
    }

    /// 8M + 3S, with public exceptional-case branches. Avoiding redundant weak
    /// reductions here is intentional: the output magnitude bounds also hold
    /// after arbitrarily many consecutive additions between two doublings.
    pub(super) fn add_affine(&self, point: &AffinePoint, negative: bool) -> Self {
        // Factory-created odd multiples are nonidentity and have magnitude 1.
        // Negation has magnitude 2 and is consumed directly by multiplication.
        let qy = if negative { point.y.negate(1) } else { point.y };
        if self.infinity {
            return Self {
                x: point.x,
                y: qy,
                z: FieldElement::ONE,
                infinity: false,
            };
        }
        let zz = self.z.square();
        let u = point.x * zz;
        let s = qy * zz * self.z;
        let h = u + self.x.negate(6); // magnitude <= 8
        let r = s + self.y.negate(3); // magnitude <= 5
        if bool::from(h.normalizes_to_zero()) {
            return if bool::from(r.normalizes_to_zero()) {
                self.double()
            } else {
                Self::IDENTITY
            };
        }
        let hh = h.square();
        let hhh = h * hh;
        let v = self.x * hh;
        let x = r.square() + hhh.negate(1) + v.double().negate(2); // <= 6
        let y = r * (v + x.negate(6)) + (self.y * hhh).negate(1); // <= 3
        let z = self.z * h;
        Self {
            x,
            y,
            z,
            infinity: false,
        }
    }

    /// Match the ordinary ECDSA X equation without affine conversion/inversion.
    /// Since n < p < 2n, only r and the strictly bounded candidate r+n exist.
    pub(super) fn x_matches_scalar(&self, r: &Scalar) -> bool {
        if self.infinity {
            return false;
        }
        const P_MINUS_N: [u8; 32] = [
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0x45, 0x51, 0x23, 0x19, 0x50, 0xb7,
            0x5f, 0xc4, 0x40, 0x2d, 0xa1, 0x72, 0x2f, 0xc9, 0xba, 0xee,
        ];
        const ORDER: FieldElement = FieldElement::from_bytes_unchecked(&[
            0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
            0xff, 0xfe, 0xba, 0xae, 0xdc, 0xe6, 0xaf, 0x48, 0xa0, 0x3b, 0xbf, 0xd2, 0x5e, 0x8c,
            0xd0, 0x36, 0x41, 0x41,
        ]);
        let bytes: [u8; 32] = r.to_bytes().into();
        let candidate = FieldElement::from_bytes_unchecked(&bytes);
        let zz = self.z.square();
        if bool::from(((candidate * zz).negate(1) + self.x).normalizes_to_zero()) {
            return true;
        }
        if bytes >= P_MINUS_N {
            return false;
        }
        bool::from((((candidate + ORDER) * zz).negate(1) + self.x).normalizes_to_zero())
    }
}
