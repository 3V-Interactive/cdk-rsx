// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Composition of the existing public Jacobian accumulator and tables with
//! direct-destination signed recoding. No point/scalar formula or table changes.
use super::super::public_jacobian::PublicJacobian;
use super::pipeline::{digits_into, signed_wnaf_into};
use super::window8::{generator_point, recode_component};
use super::{decompose_scalar, NativeVerificationTable, Scalar, GENERATOR};
use elliptic_curve::scalar::IsHigh;

fn window8_digits_into(k: &Scalar, l: &Scalar, result: &mut [[i8; 129]; 4]) {
    let (a, b) = decompose_scalar(k);
    for (row, component) in [a, b].into_iter().enumerate() {
        let negative = bool::from(component.is_high());
        let small = if negative { -component } else { component };
        let bytes = small.to_bytes();
        debug_assert!(bytes[..16].iter().all(|&byte| byte == 0));
        let lo = u64::from_be_bytes(bytes[24..32].try_into().unwrap());
        let hi = u64::from_be_bytes(bytes[16..24].try_into().unwrap());
        recode_component(lo, hi, negative, &mut result[row]);
    }
    let (a, b) = decompose_scalar(l);
    signed_wnaf_into(a, &mut result[2]);
    signed_wnaf_into(b, &mut result[3]);
}

impl NativeVerificationTable {
    /// Existing width-five public Jacobian path with direct signed digit rows.
    /// Only public verification scalars may enter these data-dependent lookups.
    pub fn lincomb_generator_x_matches_jacobian_pipeline_vartime(
        &self,
        k: &Scalar,
        l: &Scalar,
        r: &Scalar,
    ) -> bool {
        let mut digits = [[0i8; 129]; 4];
        digits_into(k, l, &mut digits);
        let mut acc = PublicJacobian::IDENTITY;
        for bit in (0..129).rev() {
            acc = acc.double();
            for term in 0..4 {
                let digit = digits[term][bit];
                if digit == 0 {
                    continue;
                }
                let index = (term % 2) * 8 + (digit.unsigned_abs() as usize - 1) / 2;
                let point = if term < 2 {
                    &GENERATOR[index]
                } else {
                    &self.points[index]
                };
                acc = acc.add_affine(point, digit < 0);
            }
        }
        acc.x_matches_scalar(r)
    }

    /// Existing shared width-eight G / width-five Q public Jacobian path with
    /// direct signed rows for Q as well as G. Tables and formulas are unchanged.
    pub fn lincomb_generator_x_matches_jacobian_window8_pipeline_vartime(
        &self,
        k: &Scalar,
        l: &Scalar,
        r: &Scalar,
    ) -> bool {
        let mut digits = [[0i8; 129]; 4];
        window8_digits_into(k, l, &mut digits);
        let mut acc = PublicJacobian::IDENTITY;
        for bit in (0..129).rev() {
            acc = acc.double();
            for term in 0..4 {
                let digit = digits[term][bit];
                if digit == 0 {
                    continue;
                }
                let odd = (digit.unsigned_abs() as usize - 1) / 2;
                let point = if term < 2 {
                    generator_point(term * 64 + odd)
                } else {
                    &self.points[(term - 2) * 8 + odd]
                };
                acc = acc.add_affine(point, digit < 0);
            }
        }
        acc.x_matches_scalar(r)
    }
}
