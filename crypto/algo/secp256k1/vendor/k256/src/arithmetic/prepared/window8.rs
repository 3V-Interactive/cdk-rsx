// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Wider immutable generator window, with the unchanged per-key width-five table.
use super::super::mul::{decompose_scalar, wnaf_128_vartime};
use super::super::public_jacobian::PublicJacobian;
use super::{AffinePoint, FieldElement, NativeVerificationTable, Scalar};
use elliptic_curve::scalar::IsHigh;

#[path = "window8_recode.rs"]
mod recode;
#[path = "window8_table.rs"]
mod table;

// Narrow composition access for the decode-once/direct-Q-recoding candidate.
// Reuse the existing private recoder and frozen table without duplicating data.
#[inline]
pub(super) fn recode_component(lo: u64, hi: u64, negative: bool, row: &mut [i8; 129]) {
    recode::recode(lo, hi, negative, row);
}

#[inline]
pub(super) fn generator_point(index: usize) -> &'static AffinePoint {
    &table::GENERATOR[index]
}

fn digits(k: &Scalar, l: &Scalar) -> [[i8; 129]; 4] {
    let mut digits = [[0i8; 129]; 4];
    let (a, b) = decompose_scalar(k);
    for (row, component) in [a, b].into_iter().enumerate() {
        let negative = bool::from(component.is_high());
        let small = if negative { -component } else { component };
        let bytes = small.to_bytes();
        debug_assert!(bytes[..16].iter().all(|&byte| byte == 0));
        let lo = u64::from_be_bytes(bytes[24..32].try_into().unwrap());
        let hi = u64::from_be_bytes(bytes[16..24].try_into().unwrap());
        recode::recode(lo, hi, negative, &mut digits[row]);
    }
    let (a, b) = decompose_scalar(l);
    for (row, component) in [a, b].into_iter().enumerate() {
        let negative = bool::from(component.is_high());
        let small = if negative { -component } else { component };
        digits[row + 2] = wnaf_128_vartime(&small);
        if negative {
            for digit in &mut digits[row + 2] {
                *digit = -*digit;
            }
        }
    }
    digits
}

impl NativeVerificationTable {
    /// Public Jacobian candidate using width eight only for the shared G and
    /// beta*G streams. The validated per-key table and its storage are unchanged.
    /// A frozen table contains 64 odd G multiples followed by 64 beta images.
    /// Never pass secret scalars to these data-dependent lookups and branches.
    pub fn lincomb_generator_x_matches_jacobian_window8_vartime(
        &self,
        k: &Scalar,
        l: &Scalar,
        r: &Scalar,
    ) -> bool {
        let digits = digits(k, l);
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
                    &table::GENERATOR[term * 64 + odd]
                } else {
                    &self.points[(term - 2) * 8 + odd]
                };
                acc = acc.add_affine(point, digit < 0);
            }
        }
        acc.x_matches_scalar(r)
    }
}
