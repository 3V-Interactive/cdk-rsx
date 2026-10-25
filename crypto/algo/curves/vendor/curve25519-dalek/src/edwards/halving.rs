// Point-halving subgroup test adapted from crrl, copyright (c) 2022 Thomas Pornin.
// The MIT license notice is retained in LICENSE-CRRL. See HALVING-SOURCE.json.
// Mathematical reference: https://eprint.iacr.org/2022/1164

use super::EdwardsPoint;
use crate::{constants, field::FieldElement, traits::IsIdentity};

/// Exact membership in the image of multiplication by eight. The map to
/// u*w^2 = u^2 + A*u + B and its two degree-two isogenies are from Pornin's
/// point-halving algorithm. We avoid inversions by tracking a curve isomorphism
/// scale e, halve twice, then test whether a third halving exists.
pub(super) fn is_torsion_free(point: &EdwardsPoint) -> bool {
    // The birational map is exceptional on small-order points. Only the
    // identity among them belongs to the prime-order subgroup.
    if point.is_small_order() {
        return point.is_identity();
    }

    let half = FieldElement::from_bytes(&[
        0xf7, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0x3f,
    ]);
    // sqrt(i * Bp), with i = Dalek's SQRT_M1, a = -1, A = 2*(a+d),
    // B = (a-d)^2 and Bp = A^2 - 4*B = 16*a*d.
    let sqrt_i_bp = FieldElement::from_bytes(&[
        0xac, 0xd1, 0x7a, 0x6e, 0x9b, 0x93, 0xde, 0x45, 0x5f, 0x2d, 0xaf, 0xc2, 0x3a, 0xa4, 0xcb,
        0xa5, 0x36, 0x93, 0xd8, 0x90, 0x7e, 0x55, 0xfe, 0x17, 0x82, 0xc8, 0x1a, 0xc6, 0xf7, 0xe1,
        0x80, 0x01,
    ]);
    let a_minus_d = &(-&FieldElement::ONE) - &constants::EDWARDS_D;
    let a_plus_d = &constants::EDWARDS_D - &FieldElement::ONE;
    let a0 = &a_plus_d + &a_plus_d;
    let ap0 = -&(&a0 + &a0);

    let z_minus_y = &point.Z - &point.Y;
    let mut e = &point.X * &z_minus_y;
    let mut u = &(&(&a_minus_d * &(&point.Z + &point.Y)) * &point.X) * &e;
    let zw = &point.Z * &z_minus_y;
    let mut w = &(&zw + &zw) - &FieldElement::ZERO;

    for _ in 0..2 {
        let two_u = &u + &u;
        // Serial32 multiplication permits <1.752 excess limb bits. Four
        // copies reach two excess bits, so carry-reduce before sqrt.
        let us = &(&two_u + &two_u) - &FieldElement::ZERO;
        let ws = &w + &w;
        let (square, mut wp) = FieldElement::sqrt_ratio_i(&us, &FieldElement::ONE);
        if !bool::from(square) {
            return false;
        }
        let up = &(&(&us - &(&ap0 * &e.square())) - &(&wp * &ws)) * &half;

        // Dalek returns sqrt(up) or sqrt(i*up). If up is nonsquare, use
        // the other inverse-isogeny solution, after scaling by sqrt(i*up).
        // This replaces crrl's sqrt_ext(up) convention (sqrt(±2*up)).
        let (square, root) = FieldElement::sqrt_ratio_i(&up, &FieldElement::ONE);
        if bool::from(square) {
            w = root;
        } else {
            wp = &wp * &root;
            w = &sqrt_i_bp * &e.square();
            e = &e * &root;
        }
        u = &(&(&w.square() - &(&a0 * &e.square())) - &(&w * &wp)) * &half;
        if !bool::from(square) {
            w = -&w;
        }
    }

    bool::from(FieldElement::sqrt_ratio_i(&u, &FieldElement::ONE).0)
}
