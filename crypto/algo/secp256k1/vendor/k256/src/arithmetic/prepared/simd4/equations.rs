// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Exact independent equations, with either fixed quads or dense public adds.
use super::super::pipeline::signed_wnaf_into;
use super::super::{NativeVerificationTable, Scalar, decompose_scalar, generator_wide};
use super::point::{Point1, Point4, RawAffine};
use elliptic_curve::scalar::IsHigh;
#[path = "../generator_wide_recode.rs"]
mod recode;

/// Already admitted public equation r = x(kG+lQ) mod n. This type does not
/// validate signature or inverse bytes; strict enclosing APIs do so each call.
#[derive(Clone, Copy)]
pub struct PublicSimd4Equation {
    /// Generator coefficient.
    pub k: Scalar,
    /// Public-key coefficient.
    pub l: Scalar,
    /// Compact signature's canonical scalar r.
    pub r: Scalar,
}
/// Two independent-equation SIMD scheduling experiments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PublicSimd4Schedule {
    /// Keep four records in fixed SIMD lanes.
    FixedQuartets,
    /// At each bit and term, group additions to distinct records.
    DenseMixedAdds,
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
    fn new(eq: &PublicSimd4Equation) -> Self {
        let mut out = Self::ZERO;
        let (a, b) = decompose_scalar(&eq.k);
        for (term, c) in [a, b].into_iter().enumerate() {
            let negative = bool::from(c.is_high());
            let c = if negative { -c } else { c };
            let bytes = c.to_bytes();
            debug_assert!(bytes[..16].iter().all(|&v| v == 0));
            recode::recode::<12>(
                u64::from_be_bytes(bytes[24..].try_into().unwrap()),
                u64::from_be_bytes(bytes[16..24].try_into().unwrap()),
                negative,
                &mut out.g[term],
            );
        }
        let (a, b) = decompose_scalar(&eq.l);
        signed_wnaf_into(a, &mut out.q[0]);
        signed_wnaf_into(b, &mut out.q[1]);
        out
    }
    fn get(&self, term: usize, bit: usize) -> i16 {
        if term < 2 {
            self.g[term][bit]
        } else {
            i16::from(self.q[term - 2][bit])
        }
    }
}
/// Caller-owned fresh public SIMD scratch. Every invocation overwrites all
/// admitted digits and accumulators, with no retained key or result cache.
pub struct PublicSimd4Workspace<const N: usize> {
    rows: [Point1; N],
    digits: [Digits; N],
}
impl<const N: usize> Default for PublicSimd4Workspace<N> {
    fn default() -> Self {
        Self {
            rows: [Point1::IDENTITY; N],
            digits: [Digits::ZERO; N],
        }
    }
}
impl<const N: usize> PublicSimd4Workspace<N> {
    /// Exact target-dependent row/digit scratch, excluding native Q factory.
    pub const fn storage_bytes(&self) -> usize {
        core::mem::size_of::<Self>()
    }
    /// Solve each ordinary public equation independently. Native tables must
    /// have been constructed from validated keys. No randomized batch relation
    /// or result caching replaces any equation. False/absent rows skip no later
    /// equation. Capacity failures leave outputs unchanged.
    pub fn verify_with_g12(
        &mut self,
        tables: &[&NativeVerificationTable],
        equations: &[Option<PublicSimd4Equation>],
        output: &mut [bool],
        schedule: PublicSimd4Schedule,
    ) -> bool {
        let len = equations.len();
        if len > N || tables.len() != len || output.len() < len {
            return false;
        }
        for (i, eq) in equations.iter().enumerate() {
            self.rows[i] = Point1::IDENTITY;
            self.digits[i] = eq.as_ref().map_or(Digits::ZERO, Digits::new);
        }
        match schedule {
            PublicSimd4Schedule::FixedQuartets => self.fixed(tables, len),
            PublicSimd4Schedule::DenseMixedAdds => self.dense(tables, len),
        }
        for start in (0..len).step_by(4) {
            let count = (len - start).min(4);
            let rows = core::array::from_fn(|i| {
                if i < count {
                    self.rows[start + i]
                } else {
                    Point1::IDENTITY
                }
            });
            let r = core::array::from_fn(|i| {
                if i < count {
                    equations[start + i].map_or(Scalar::ONE, |e| e.r)
                } else {
                    Scalar::ONE
                }
            });
            let result = Point4::gather(&rows).x_matches(&r);
            for i in 0..count {
                output[start + i] = equations[start + i].is_some() && result[i];
            }
        }
        true
    }
    fn point(table: &NativeVerificationTable, term: usize, digit: i16) -> RawAffine {
        let odd = (usize::from(digit.unsigned_abs()) - 1) / 2;
        let p = if term < 2 {
            generator_wide::public_generator_point(2 * odd + term)
        } else {
            &table.points[8 * (term - 2) + odd]
        };
        RawAffine::from_native(p)
    }
    fn fixed(&mut self, tables: &[&NativeVerificationTable], len: usize) {
        for start in (0..len).step_by(4) {
            let count = (len - start).min(4);
            let filler = RawAffine::from_native(&tables[start].points[0]);
            let mut acc = Point4::identity();
            for bit in (0..129).rev() {
                acc = acc.double();
                for term in 0..4 {
                    let mut points = [filler; 4];
                    let mut active = 0;
                    let mut negative = 0;
                    for lane in 0..count {
                        let i = start + lane;
                        let digit = self.digits[i].get(term, bit);
                        if digit != 0 {
                            points[lane] = Self::point(tables[i], term, digit);
                            active |= 1 << lane;
                            negative |= u8::from(digit < 0) << lane;
                        }
                    }
                    if active != 0 {
                        acc = acc.add_affine(&points, negative, active);
                    }
                }
            }
            self.rows[start..start + count].copy_from_slice(&acc.scatter()[..count]);
        }
    }
    fn flush(&mut self, indices: &[usize; 4], points: &[RawAffine; 4], negative: u8, count: usize) {
        let rows = core::array::from_fn(|lane| {
            if lane < count {
                self.rows[indices[lane]]
            } else {
                Point1::IDENTITY
            }
        });
        let result = Point4::gather(&rows)
            .add_affine(points, negative, ((1u16 << count) - 1) as u8)
            .scatter();
        for lane in 0..count {
            self.rows[indices[lane]] = result[lane];
        }
    }
    fn dense(&mut self, tables: &[&NativeVerificationTable], len: usize) {
        if len == 0 {
            return;
        }
        let filler = RawAffine::from_native(&tables[0].points[0]);
        for bit in (0..129).rev() {
            for start in (0..len).step_by(4) {
                let count = (len - start).min(4);
                let rows = core::array::from_fn(|i| {
                    if i < count {
                        self.rows[start + i]
                    } else {
                        Point1::IDENTITY
                    }
                });
                let result = Point4::gather(&rows).double().scatter();
                self.rows[start..start + count].copy_from_slice(&result[..count]);
            }
            // Each term visits every record at most once, so all live queued
            // indices are distinct. Flush each term before the next term; this
            // preserves the existing per-record G0,G1,Q0,Q1 addition order.
            for term in 0..4 {
                let mut indices = [0; 4];
                let mut points = [filler; 4];
                let mut negative = 0;
                let mut count = 0;
                for i in 0..len {
                    let digit = self.digits[i].get(term, bit);
                    if digit == 0 {
                        continue;
                    }
                    indices[count] = i;
                    points[count] = Self::point(tables[i], term, digit);
                    negative |= u8::from(digit < 0) << count;
                    count += 1;
                    if count == 4 {
                        self.flush(&indices, &points, negative, 4);
                        count = 0;
                        negative = 0;
                    }
                }
                if count != 0 {
                    self.flush(&indices, &points, negative, count);
                }
            }
        }
    }
}
