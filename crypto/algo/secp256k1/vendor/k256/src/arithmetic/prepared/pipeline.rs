//! Scratch-only public-verification experiment. The width-five recoder follows
//! the existing `mul::wnaf_128_vartime`, but emits signed digits into their final
//! zeroed rows. This avoids a temporary row and a separate sign-negation pass.
//! RustCrypto k256 0.13.4 / local pinned public wNAF adaptation; MIT OR Apache-2.0.
use super::{GENERATOR, NativeVerificationTable, ProjectivePoint, Scalar, decompose_scalar};
use elliptic_curve::scalar::IsHigh;

pub(super) fn signed_wnaf_into(component: Scalar, digits: &mut [i8; 129]) {
    let negative = bool::from(component.is_high());
    let magnitude = if negative { -component } else { component };
    let bytes = magnitude.to_bytes();
    debug_assert!(bytes[..16].iter().all(|&b| b == 0));
    let lo = u64::from_be_bytes(bytes[24..32].try_into().unwrap());
    let hi = u64::from_be_bytes(bytes[16..24].try_into().unwrap());
    signed_wnaf_128_into(lo, hi, negative, digits);
}

pub(super) fn signed_wnaf_128_into(lo: u64, hi: u64, negative: bool, digits: &mut [i8; 129]) {
    // The caller provides a freshly zeroed final row. Only nonzero digits need
    // stores; a reused uncleared row is deliberately not an accepted input.
    debug_assert!(digits.iter().all(|&digit| digit == 0));
    let mut position = 0;
    let mut carry = 0;
    while position < 128 || carry != 0 {
        let bits = if position < 64 {
            (lo >> position)
                | if position > 59 {
                    hi << (64 - position)
                } else {
                    0
                }
        } else if position < 128 {
            hi >> (position - 64)
        } else {
            0
        };
        let window = (bits & 31) as i8 + carry;
        if window & 1 == 0 {
            position += 1;
            continue;
        }
        carry = i8::from(window >= 16);
        let digit = window - (carry << 5);
        digits[position] = if negative { -digit } else { digit };
        position += 5;
    }
}

pub(super) fn digits_into(k: &Scalar, l: &Scalar, result: &mut [[i8; 129]; 4]) {
    let (k1, k2) = decompose_scalar(k);
    signed_wnaf_into(k1, &mut result[0]);
    signed_wnaf_into(k2, &mut result[1]);
    let (l1, l2) = decompose_scalar(l);
    signed_wnaf_into(l1, &mut result[2]);
    signed_wnaf_into(l2, &mut result[3]);
}

impl NativeVerificationTable {
    /// k*G+l*Q using direct-destination signed wNAF scratch. Only public inputs
    /// are allowed. Tables and complete mixed-add/doubling formulas are the
    /// baseline's; the ordinary method remains an independent control.
    pub fn lincomb_generator_pipeline_vartime(&self, k: &Scalar, l: &Scalar) -> ProjectivePoint {
        let mut digits = [[0i8; 129]; 4];
        digits_into(k, l, &mut digits);
        let mut acc = ProjectivePoint::IDENTITY;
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
                if digit < 0 {
                    acc += -*point;
                } else {
                    acc += point;
                }
            }
        }
        acc
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_direct_rows_equal_baseline_for_boundaries_and_glv_components() {
        for k in [
            Scalar::ZERO,
            Scalar::ONE,
            -Scalar::ONE,
            Scalar::from(u64::MAX),
        ] {
            for l in [
                Scalar::ZERO,
                Scalar::ONE,
                -Scalar::ONE,
                Scalar::from(1u64 << 63),
            ] {
                let mut actual = [[0i8; 129]; 4];
                digits_into(&k, &l, &mut actual);
                assert_eq!(actual, super::super::digits(&k, &l));
            }
        }
        let mut k = Scalar::ONE;
        let mut l = -Scalar::ONE;
        for _ in 0..512 {
            k = k * Scalar::from(0x1000003du64) + Scalar::from(0xdeadbeefu64);
            l = l * Scalar::from(0x10001u64) + k;
            let mut actual = [[0i8; 129]; 4];
            digits_into(&k, &l, &mut actual);
            assert_eq!(actual, super::super::digits(&k, &l));
        }
    }
}
