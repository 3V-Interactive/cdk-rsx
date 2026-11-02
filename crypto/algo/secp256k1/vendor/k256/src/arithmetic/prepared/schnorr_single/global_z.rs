// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Verifier-private shared-denominator odd table, with no field inversion.
//! The isomorphic-curve/global-Z technique is described by Bitcoin Core
//! libsecp256k1's MIT-licensed ecmult_odd_multiples_table:
//! https://github.com/bitcoin-core/secp256k1/blob/v0.6.0/src/ecmult_impl.h
//! Formulas below are the existing local public Jacobian formulas. Private
//! coordinate types keep isomorphic points out of the ordinary AffinePoint API.
use super::super::super::projective::ENDOMORPHISM_BETA;
use super::{
    public_generator_point, public_verification_split_scalar, recode, signed_wnaf_128_into,
};
use super::{AffinePoint, Scalar};
use crate::arithmetic::FieldElement as F;
use elliptic_curve::group::prime::PrimeCurveAffine;

#[derive(Clone, Copy)]
struct Coordinates {
    x: F,
    y: F,
}
impl Coordinates {
    const ZERO: Self = Self {
        x: F::ZERO,
        y: F::ZERO,
    };
}

/// Coordinates on one fixed public isomorphic a=0 curve. The shared scale is
/// nonzero, so its finite points still have prime order and nonzero Y.
/// As in PublicJacobian, output bounds are X<=6,Y<=3,Z<=2.
#[derive(Clone, Copy)]
struct Point {
    x: F,
    y: F,
    z: F,
    infinity: bool,
}
impl Point {
    const IDENTITY: Self = Self {
        x: F::ZERO,
        y: F::ONE,
        z: F::ZERO,
        infinity: true,
    };
    fn affine(point: Coordinates) -> Self {
        Self {
            x: point.x,
            y: point.y,
            z: F::ONE,
            infinity: false,
        }
    }

    fn double(&self) -> Self {
        if self.infinity {
            return Self::IDENTITY;
        }
        let a = self.x.square();
        let b = self.y.square();
        let c = b.square();
        let d = ((self.x + b).square() + a.negate(1) + c.negate(1))
            .double()
            .normalize_weak();
        let e = a.mul_single(3);
        let f = e.square();
        let x = f + d.double().negate(2);
        let y = (e * (d + x.negate(4)) + c.mul_single(8).negate(8)).normalize_weak();
        let z = (self.y * self.z).double();
        Self {
            x,
            y,
            z,
            infinity: false,
        }
    }

    // H and R have bounds8/5. The same mixed formula applies on any a=0 curve;
    // b does not enter it. The ratio is needed only during table preparation.
    #[inline(always)]
    fn finish_mixed(&self, h: F, r: F) -> (Self, Option<F>) {
        if bool::from(h.normalizes_to_zero()) {
            return (
                if bool::from(r.normalizes_to_zero()) {
                    self.double()
                } else {
                    Self::IDENTITY
                },
                None,
            );
        }
        let hh = h.square();
        let hhh = h * hh;
        let v = self.x * hh;
        let x = r.square() + hhh.negate(1) + v.double().negate(2);
        let y = r * (v + x.negate(6)) + (self.y * hhh).negate(1);
        let z = self.z * h;
        (
            Self {
                x,
                y,
                z,
                infinity: false,
            },
            Some(h),
        )
    }

    #[inline(always)]
    fn add_affine(&self, point: &Coordinates, negative: bool) -> (Self, Option<F>) {
        let qy = if negative { point.y.negate(1) } else { point.y };
        if self.infinity {
            return (Self::affine(Coordinates { x: point.x, y: qy }), None);
        }
        let zz = self.z.square();
        let u = point.x * zz;
        let s = qy * zz * self.z;
        self.finish_mixed(u + self.x.negate(6), s + self.y.negate(3))
    }

    /// Add an original-curve generator entry on the table's isomorphic curve.
    /// Using az=Z*T incorporates the point scale with one extra multiplication,
    /// rather than separately forming Gx*T² and Gy*T³ on each finite addition.
    fn add_generator(&self, point: &AffinePoint, negative: bool, table: &Table) -> Self {
        let qy = if negative { point.y.negate(1) } else { point.y };
        if self.infinity {
            return Self::affine(Coordinates {
                x: point.x * table.scale2,
                y: qy * table.scale3,
            });
        }
        let az = self.z * table.scale;
        let zz = az.square();
        let u = point.x * zz;
        let s = qy * zz * az;
        self.finish_mixed(u + self.x.negate(6), s + self.y.negate(3))
            .0
    }

    fn matches_original(&self, nonce: &AffinePoint, scale: &F) -> bool {
        if self.infinity {
            return false;
        }
        // Undo phi_T only in the Jacobian denominator: Zoriginal=Ziso*T.
        let z = self.z * *scale;
        let zz = z.square();
        if !bool::from((self.x + (nonce.x * zz).negate(1)).normalizes_to_zero()) {
            return false;
        }
        bool::from((self.y + (nonce.y * zz * z).negate(1)).normalizes_to_zero())
    }
}

struct Table {
    points: [Coordinates; 16],
    scale: F,
    scale2: F,
    scale3: F,
}
impl Table {
    fn new(public: &AffinePoint) -> Option<Self> {
        let original = Coordinates {
            x: public.x.normalize_weak(),
            y: public.y.normalize_weak(),
        };
        let double = Point::affine(original).double();
        let c = double.z.normalize_weak();
        if bool::from(c.normalizes_to_zero()) {
            return None;
        }
        let c2 = c.square();
        let c3 = c2 * c;
        // phi_C(2P) is affine with coordinates (X(2P),Y(2P)); no inverse.
        let step = Coordinates {
            x: double.x.normalize_weak(),
            y: double.y.normalize_weak(),
        };
        let first = Point::affine(Coordinates {
            x: original.x * c2,
            y: original.y * c3,
        });
        let mut odd = [first; 8];
        let mut ratios = [F::ONE; 7];
        for i in 0..7 {
            let (next, ratio) = odd[i].add_affine(&step, false);
            // For nonidentity P of prime order n, (2i+1)P is never +/-2P
            // for i=0..6: n is larger than16. Thus every H ratio is nonzero.
            ratios[i] = ratio?;
            odd[i + 1] = next;
        }
        let scale = odd[7].z * c;
        let scale2 = scale.square();
        let scale3 = scale2 * scale;
        let mut points = [Coordinates::ZERO; 16];
        let mut ratio_product = F::ONE;
        for i in (0..8).rev() {
            let point = if i == 7 {
                Coordinates {
                    x: odd[i].x.normalize_weak(),
                    y: odd[i].y.normalize_weak(),
                }
            } else {
                ratio_product = ratio_product * ratios[i];
                let square = ratio_product.square();
                let cube = square * ratio_product;
                Coordinates {
                    x: odd[i].x * square,
                    y: odd[i].y * cube,
                }
            };
            points[i] = point;
            points[i + 8] = Coordinates {
                x: point.x * ENDOMORPHISM_BETA,
                y: point.y,
            };
        }
        Some(Self {
            points,
            scale,
            scale2,
            scale3,
        })
    }
}

pub(super) fn verify<const W: usize>(
    s: &Scalar,
    public: &AffinePoint,
    challenge: &Scalar,
    nonce: &AffinePoint,
) -> bool {
    const {
        assert!(matches!(W, 8 | 10 | 12));
    }
    if bool::from(public.is_identity()) || bool::from(nonce.is_identity()) {
        return false;
    }
    let Some(table) = Table::new(public) else {
        return false;
    };
    let mut g = [[0i16; 129]; 2];
    for (row, (bytes, negative)) in public_verification_split_scalar(s).into_iter().enumerate() {
        recode::recode::<W>(
            u64::from_be_bytes(bytes[8..].try_into().unwrap()),
            u64::from_be_bytes(bytes[..8].try_into().unwrap()),
            negative,
            &mut g[row],
        );
    }
    let mut q = [[0i8; 129]; 2];
    for (row, (bytes, negative)) in public_verification_split_scalar(&-*challenge)
        .into_iter()
        .enumerate()
    {
        signed_wnaf_128_into(
            u64::from_be_bytes(bytes[8..].try_into().unwrap()),
            u64::from_be_bytes(bytes[..8].try_into().unwrap()),
            negative,
            &mut q[row],
        );
    }
    let mut acc = Point::IDENTITY;
    for bit in (0..129).rev() {
        acc = acc.double();
        for term in 0..2 {
            let digit = g[term][bit];
            if digit != 0 {
                let odd = (digit.unsigned_abs() as usize - 1) / 2;
                acc = acc.add_generator(public_generator_point(2 * odd + term), digit < 0, &table);
            }
        }
        for term in 0..2 {
            let digit = q[term][bit];
            if digit != 0 {
                let odd = (digit.unsigned_abs() as usize - 1) / 2;
                acc = acc.add_affine(&table.points[8 * term + odd], digit < 0).0;
            }
        }
    }
    acc.matches_original(nonce, &table.scale)
}
