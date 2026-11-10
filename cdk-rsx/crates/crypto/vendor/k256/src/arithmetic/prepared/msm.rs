// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Narrow public-input helpers for caller-owned multi-scalar multiplication.
//! These reuse the established decomposition and endomorphism without changing
//! any signing or secret multiplication path. No table or input is cached.

use super::super::{
    mul::decompose_scalar, projective::ENDOMORPHISM_BETA, public_jacobian::PublicJacobian,
    AffinePoint, ProjectivePoint, Scalar,
};
use elliptic_curve::{group::prime::PrimeCurveAffine, scalar::IsHigh};

/// Opaque process-local accumulator for variable-time public-input MSM.
/// Coordinates and unchecked constructors remain private. All branches and
/// operation scheduling are public; never use this type for secret material.
#[derive(Clone, Copy)]
pub struct PublicMsmPoint(PublicJacobian);

impl PublicMsmPoint {
    /// Additive identity, suitable for caller-owned bucket backing.
    pub const IDENTITY: Self = Self(PublicJacobian::IDENTITY);

    /// Public identity check without affine conversion or inversion.
    pub fn is_identity(&self) -> bool {
        self.0.is_identity()
    }

    /// Double a public accumulator.
    pub fn double(&self) -> Self {
        Self(self.0.double())
    }

    /// Add another public accumulator, including identity/equal/opposite cases.
    pub fn add(&self, other: &Self) -> Self {
        Self(self.0.add(&other.0))
    }

    /// Add a validated public affine point, optionally negating it. Affine
    /// identity is supported; no input serialization or decoding is bypassed.
    pub fn add_affine(&self, point: &AffinePoint, negative: bool) -> Self {
        if bool::from(point.is_identity()) {
            *self
        } else {
            Self(self.0.add_affine(point, negative))
        }
    }

    /// Convert a public result to the ordinary group type. A finite point
    /// requires one field inversion; identity needs none. Batch acceptance uses
    /// `is_identity` directly and does not pay for this representation change.
    pub fn to_projective(&self) -> ProjectivePoint {
        self.0.to_affine().into()
    }
}

/// Split a public scalar as signed 128-bit magnitudes `(a, b)` such that
/// `k = a + lambda*b (mod n)`. Each boolean negates its associated magnitude.
/// This API is for variable-time public-input MSM, never secret material.
pub fn public_msm_split_scalar(scalar: &Scalar) -> [(Scalar, bool); 2] {
    let (a, b) = decompose_scalar(scalar);
    [a, b].map(|component| {
        let negative = bool::from(component.is_high());
        let magnitude = if negative { -component } else { component };
        debug_assert!(bool::from(magnitude.shr_vartime(128).is_zero()));
        (magnitude, negative)
    })
}

/// The established secp256k1 endomorphism on a validated public affine point.
/// Identity is preserved. This API supplies no decoding or validation bypass.
pub fn public_msm_endomorphism(point: &AffinePoint) -> AffinePoint {
    AffinePoint {
        x: point.x * ENDOMORPHISM_BETA,
        y: point.y,
        infinity: point.infinity,
    }
}
