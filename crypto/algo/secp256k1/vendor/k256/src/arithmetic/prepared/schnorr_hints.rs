// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Checked public coordinates for the unique even lift used by BIP340.
use super::super::{AffinePoint, FieldElement, CURVE_EQUATION_B};

/// Validate canonical public x/y field encodings, even y and y²=x³+7, then
/// construct the finite curve point. No square root is needed. secp256k1 has
/// cofactor one; an accepted finite point is a nonidentity prime-order point.
/// This API is only for public verification data, never secret coordinates.
pub fn public_schnorr_lift_even_with_y(x: &[u8; 32], y: &[u8; 32]) -> Option<AffinePoint> {
    if y[31] & 1 != 0 {
        return None;
    }
    let x = Option::<FieldElement>::from(FieldElement::from_bytes(x.into()))?;
    let y = Option::<FieldElement>::from(FieldElement::from_bytes(y.into()))?;
    let rhs = x.square() * x + CURVE_EQUATION_B;
    if !bool::from((y.square().negate(1) + rhs).normalizes_to_zero()) {
        return None;
    }
    Some(AffinePoint::new(x, y))
}
