// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Fresh exact public Schnorr equations using the existing Jacobian formulas.
//! No parsing, hashing, randomized aggregation or secret multiplication occurs.
use super::super::public_jacobian::PublicJacobian;
use super::generator_wide::public_generator_point;
use super::pipeline::signed_wnaf_into;
use super::{decompose_scalar, AffinePoint, NativeVerificationTable, ProjectivePoint, Scalar};
use elliptic_curve::{group::prime::PrimeCurveAffine, scalar::IsHigh};

#[path = "generator_wide_recode.rs"]
mod recode;

impl ProjectivePoint {
    /// Check the exact public equation s*G-e*P=R, with fresh key preparation
    /// inside this call. W selects the existing G8 or G12 prefix at compile
    /// time; Q uses eight odd multiples and their endomorphism images.
    ///
    /// This is a variable-time equation helper, not a complete BIP340 parser.
    /// The caller must already validate canonical/even/on-curve public and
    /// nonce coordinates, canonical s, and the exact standard challenge e.
    /// Typed points cannot import unchecked coordinates. Identity P/R reject;
    /// s=0 and e=0 remain legal scalars and the exact equation decides validity.
    /// No table, point, scalar or successful result is retained across calls.
    pub fn verify_schnorr_equation_fresh_vartime<const W: usize>(
        s: &Scalar,
        public: &AffinePoint,
        challenge: &Scalar,
        nonce: &AffinePoint,
    ) -> bool {
        const {
            assert!(matches!(W, 8 | 12));
        }
        if bool::from(public.is_identity()) || bool::from(nonce.is_identity()) {
            return false;
        }
        let Ok(key) = crate::PublicKey::from_affine(*public) else {
            return false;
        };
        let table = NativeVerificationTable::from_public_key(&key);
        let mut g = [[0i16; 129]; 2];
        let (a, b) = decompose_scalar(s);
        for (row, component) in [a, b].into_iter().enumerate() {
            let negative = bool::from(component.is_high());
            let small = if negative { -component } else { component };
            let bytes = small.to_bytes();
            debug_assert!(bytes[..16].iter().all(|&byte| byte == 0));
            recode::recode::<W>(
                u64::from_be_bytes(bytes[24..].try_into().unwrap()),
                u64::from_be_bytes(bytes[16..24].try_into().unwrap()),
                negative,
                &mut g[row],
            );
        }
        let mut q = [[0i8; 129]; 2];
        let (a, b) = decompose_scalar(&-*challenge);
        signed_wnaf_into(a, &mut q[0]);
        signed_wnaf_into(b, &mut q[1]);
        let mut acc = PublicJacobian::IDENTITY;
        for bit in (0..129).rev() {
            acc = acc.double();
            for term in 0..2 {
                let digit = g[term][bit];
                if digit != 0 {
                    let odd = (digit.unsigned_abs() as usize - 1) / 2;
                    acc = acc.add_affine(public_generator_point(2 * odd + term), digit < 0);
                }
            }
            for term in 0..2 {
                let digit = q[term][bit];
                if digit != 0 {
                    let odd = (digit.unsigned_abs() as usize - 1) / 2;
                    acc = acc.add_affine(&table.points[8 * term + odd], digit < 0);
                }
            }
        }
        acc.matches_affine(nonce)
    }
}
