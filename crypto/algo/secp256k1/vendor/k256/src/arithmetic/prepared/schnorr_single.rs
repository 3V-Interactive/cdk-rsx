// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Fresh exact public Schnorr equations using the existing Jacobian formulas.
//! No parsing, hashing, randomized aggregation or secret multiplication occurs.
use super::generator_wide::public_generator_point;
use super::pipeline::signed_wnaf_128_into;
use super::public_scalar::public_verification_split_scalar;
use super::{AffinePoint, ProjectivePoint, Scalar};

mod global_z;
#[path = "generator_wide_recode.rs"]
mod recode;

impl ProjectivePoint {
    /// Check the exact public equation s*G-e*P=R, with fresh key preparation
    /// inside this call, without a coordinate-field inversion. W selects the
    /// existing G8, G10 or G12 prefix at compile time; Q uses eight odd multiples
    /// and their endomorphism images with one common denominator.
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
        global_z::verify::<W>(s, public, challenge, nonce)
    }
}
