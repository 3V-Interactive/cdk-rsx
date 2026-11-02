// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Four exact independent public Schnorr equations. The established SIMD field
//! and point formulas are unchanged; no randomized aggregate is constructed.
use super::super::super::{
    generator_wide, pipeline::signed_wnaf_128_into, AffinePoint,
    PackedNativeVerificationBatchWorkspace, Scalar,
};
use super::{PublicSimdAffine, PublicSimdPoint4, F4};
use elliptic_curve::group::prime::PrimeCurveAffine;

#[path = "../generator_wide_recode.rs"]
mod recode;

#[path = "schnorr_chunk16.rs"]
mod chunk16;
pub use chunk16::PublicSchnorrChunkWorkspace;

/// One already admitted exact public equation s*G-e*P=R. Callers must check
/// canonical/even/on-curve P/R, canonical s, and the full standard challenge.
/// Typed identity P/R reject; zero s and zero challenge remain legal.
#[derive(Clone, Copy)]
pub struct PublicSchnorrSimdEquation {
    /// Validated public point P.
    pub public: AffinePoint,
    /// Canonical signature scalar s, including zero.
    pub s: Scalar,
    /// Exact standard BIP340 challenge e.
    pub challenge: Scalar,
    /// Validated even nonce point R from the original signature x.
    pub nonce: AffinePoint,
}

impl PublicSchnorrSimdEquation {
    /// Padding for unoccupied caller scratch; not a valid finite equation.
    pub const EMPTY: Self = Self {
        public: AffinePoint::IDENTITY,
        s: Scalar::ZERO,
        challenge: Scalar::ZERO,
        nonce: AffinePoint::IDENTITY,
    };
}

#[derive(Clone, Copy)]
struct Digits {
    g: [[i16; 129]; 2],
    q: [[i8; 129]; 2],
}

impl Digits {
    const ZERO: Self = Self {
        g: [[0; 129]; 2],
        q: [[0; 129]; 2],
    };

    fn new(equation: &PublicSchnorrSimdEquation) -> Self {
        let mut out = Self::ZERO;
        for (term, (bytes, negative)) in crate::public_verification_split_scalar(&equation.s)
            .into_iter()
            .enumerate()
        {
            recode::recode::<12>(
                u64::from_be_bytes(bytes[8..].try_into().unwrap()),
                u64::from_be_bytes(bytes[..8].try_into().unwrap()),
                negative,
                &mut out.g[term],
            );
        }
        for (term, (bytes, negative)) in
            crate::public_verification_split_scalar(&-equation.challenge)
                .into_iter()
                .enumerate()
        {
            signed_wnaf_128_into(
                u64::from_be_bytes(bytes[8..].try_into().unwrap()),
                u64::from_be_bytes(bytes[..8].try_into().unwrap()),
                negative,
                &mut out.q[term],
            );
        }
        out
    }

    fn get(&self, term: usize, bit: usize) -> i16 {
        if term < 2 {
            self.g[term][bit]
        } else {
            self.q[term - 2][bit].into()
        }
    }
}

/// Caller-owned scratch for exactly four independent equations. Every group
/// rebuilds its Q tables and digits. Scratch can be reused for another group
/// within the same call, but no prepared key or verification result is reused.
pub struct PublicSchnorrSimdWorkspace {
    tables: PackedNativeVerificationBatchWorkspace<4>,
    digits: [Digits; 4],
}

impl Default for PublicSchnorrSimdWorkspace {
    fn default() -> Self {
        Self {
            tables: Default::default(),
            digits: [Digits::ZERO; 4],
        }
    }
}

impl PublicSchnorrSimdWorkspace {
    /// Exact target-dependent scratch, excluding borrowed equations/outputs and
    /// transient SIMD frames. Construction and drop belong inside fresh timing.
    pub const fn storage_bytes(&self) -> usize {
        core::mem::size_of::<Self>()
    }

    /// Check four supplied equations independently with immutable G12 constants.
    /// Fresh Q preparation shares one coordinate-field inverse within this
    /// group. All four equations execute, including after a false result. Both
    /// target coordinates are checked without inversion. Variable-time branches
    /// and table indices use only public inputs. No byte admission, hashing,
    /// batch coefficient or probabilistic acceptance occurs in this helper.
    pub fn verify_fresh_g12(&mut self, equations: &[PublicSchnorrSimdEquation; 4]) -> [bool; 4] {
        self.tables.begin();
        for (lane, equation) in equations.iter().enumerate() {
            // A typed identity must reject. A finite dummy Q lets the other
            // lanes execute their unchanged independent complete equations.
            let public = if bool::from(equation.public.is_identity()) {
                AffinePoint::GENERATOR
            } else {
                equation.public
            };
            let key = crate::PublicKey::from_affine(public).unwrap();
            assert!(self.tables.push_public_key(&key), "four prechecked slots");
            self.digits[lane] = Digits::new(equation);
        }
        self.tables.finish();
        let mut acc = PublicSimdPoint4::identity();
        for bit in (0..129).rev() {
            acc = acc.double();
            let mut next_term = [0; 4];
            loop {
                let mut points = [PublicSimdAffine::IDENTITY; 4];
                let mut negative = 0;
                let mut active = 0;
                for lane in 0..4 {
                    // Each lane drains G0,G1,Q0,Q1 in its original order.
                    // Mixing term kinds across lanes fills more useful adds
                    // while every destination is a distinct fixed record.
                    while next_term[lane] < 4 {
                        let term = next_term[lane];
                        next_term[lane] += 1;
                        let digit = self.digits[lane].get(term, bit);
                        if digit == 0 {
                            continue;
                        }
                        let odd = (usize::from(digit.unsigned_abs()) - 1) / 2;
                        let point = if term < 2 {
                            generator_wide::public_generator_point(2 * odd + term)
                        } else {
                            &self.tables.table(lane).unwrap().points[8 * (term - 2) + odd]
                        };
                        points[lane] = PublicSimdAffine::from_affine(point);
                        negative |= u8::from(digit < 0) << lane;
                        active |= 1 << lane;
                        break;
                    }
                }
                if active == 0 {
                    break;
                }
                acc = acc.add_affine_refs(points.each_ref(), negative);
            }
        }
        let nonces = equations.map(|equation| PublicSimdAffine::from_affine(&equation.nonce));
        let matched = acc.matches_nonces(&nonces);
        core::array::from_fn(|lane| {
            matched & (1 << lane) != 0 && !bool::from(equations[lane].public.is_identity())
        })
    }
}

impl PublicSimdPoint4 {
    // Compare both X/Z² and Y/Z³. Bounds: X<=6 plus -(rx*Z²)<=2
    // gives<=8; Y<=3 plus -(ry*Z³)<=2 gives<=5, within zero_mask.
    fn matches_nonces(&self, nonces: &[PublicSimdAffine; 4]) -> u8 {
        let rx = F4::from_lane_refs(nonces.each_ref().map(|point| &point.x));
        let ry = F4::from_lane_refs(nonces.each_ref().map(|point| &point.y));
        let zz = self.z.square();
        let finite = !self.infinity
            & !(0..4).fold(0, |mask, lane| {
                mask | (u8::from(nonces[lane].infinity) << lane)
            })
            & 15;
        let x_matches = self.x.add(&rx.mul(&zz).negate(1)).zero_mask() & finite;
        if x_matches == 0 {
            return 0;
        }
        let zzz = zz.mul(&self.z);
        self.y.add(&ry.mul(&zzz).negate(1)).zero_mask() & x_matches
    }
}
