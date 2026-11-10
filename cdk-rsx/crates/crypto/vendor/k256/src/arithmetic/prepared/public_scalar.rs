// SPDX-License-Identifier: Apache-2.0
//! Exact radix32 GLV preparation for variable-time public verification only.
//! Port of crypto/algo/batch/src/public_scalar.rs at f9892f331ff093f9cf934ec9d9491ce2c915e045.
//! The constants, rounded quotients and signed lattice equations are those of
//! the pinned arithmetic/mul.rs. No signing or secret multiplication calls here.

use super::Scalar;

type Words = [u32; 8];

const G1: Words = [
    0x45dbb031, 0xe893209a, 0x71e8ca7f, 0x3daa8a14, 0x9284eb15, 0xe86c90e4, 0xa7d46bcd, 0x3086d221,
];
const G2: Words = [
    0x8ac47f71, 0x1571b4ae, 0x9df506c6, 0x221208ac, 0x0abfe4c4, 0x6f547fa9, 0x010e8828, 0xe4437ed6,
];
const A1: [u32; 4] = [0x9284eb15, 0xe86c90e4, 0xa7d46bcd, 0x3086d221];
const A2: [u32; 5] = [0x9d44cfd8, 0x57c1108d, 0xa8e2f3f6, 0x14ca50f7, 1];
const MINUS_B1: [u32; 4] = [0x0abfe4c3, 0x6f547fa9, 0x010e8828, 0xe4437ed6];

fn scalar_words(scalar: &Scalar) -> Words {
    let bytes = scalar.to_bytes();
    core::array::from_fn(|i| {
        u32::from_be_bytes(bytes[(7 - i) * 4..(8 - i) * 4].try_into().unwrap())
    })
}

// Every column adds one 32x32 product, one word and one carry:
// (2^32-1)^2 + 2*(2^32-1) = 2^64-1. OUT may discard only upper
// words, exactly representing signed integer arithmetic modulo 2^256.
#[inline(always)]
fn product<const A: usize, const B: usize, const OUT: usize>(
    left: &[u32; A],
    right: &[u32; B],
) -> [u32; OUT] {
    let mut result = [0u32; OUT];
    for (i, a) in left.iter().copied().enumerate() {
        let mut carry = 0u64;
        for (j, b) in right.iter().copied().enumerate() {
            if i + j >= OUT {
                break;
            }
            let value = u64::from(a) * u64::from(b) + u64::from(result[i + j]) + carry;
            result[i + j] = value as u32;
            carry = value >> 32;
        }
        if i + B < OUT {
            // No earlier row reaches this word; the prior carry was consumed
            // at the final multiplication of this row.
            result[i + B] = carry as u32;
        }
    }
    result
}

fn subtract(left: Words, right: &Words) -> (Words, bool) {
    let mut borrow = 0u64;
    let result = core::array::from_fn(|i| {
        let value = (1u64 << 32) + u64::from(left[i]) - u64::from(right[i]) - borrow;
        borrow = 1 - (value >> 32);
        value as u32
    });
    (result, borrow != 0)
}

fn rounded_quotient(scalar: &Words, factor: &Words) -> [u32; 4] {
    let wide = product::<8, 8, 16>(scalar, factor);
    // round(k*g/2^384), including the exact highmost discarded bit.
    let mut carry = u64::from(wide[11] >> 31);
    let quotient = core::array::from_fn(|i| {
        let value = u64::from(wide[12 + i]) + carry;
        carry = value >> 32;
        value as u32
    });
    debug_assert_eq!(carry, 0);
    quotient
}

fn signed_magnitude(mut value: Words) -> ([u8; 16], bool) {
    let negative = value[7] >> 31 != 0;
    if negative {
        // The exact signed lattice result has magnitude below 2^128, so its
        // residue modulo 2^256 has the same two's-complement sign and magnitude.
        value = subtract([0; 8], &value).0;
    }
    debug_assert_eq!(value[4..], [0; 4]);
    let mut bytes = [0; 16];
    for (i, word) in value[..4].iter().enumerate() {
        bytes[(3 - i) * 4..(4 - i) * 4].copy_from_slice(&word.to_be_bytes());
    }
    (bytes, negative)
}

/// Split a public scalar into signed 128-bit magnitudes `(a,b)` satisfying
/// k=a+lambda*b (mod n). Each bool negates its associated big-endian magnitude.
/// Full-width quotients retain the bit383 rounding term; neither component is
/// truncated. Variable-time public verification only; never pass secret data.
pub fn public_verification_split_scalar(scalar: &Scalar) -> [([u8; 16], bool); 2] {
    let k = scalar_words(scalar);
    let c1 = rounded_quotient(&k, &G1);
    let c2 = rounded_quotient(&k, &G2);
    // k1 = k - c1*a1 - c2*a2; k2 = c1*abs(b1) - c2*b2.
    // b2 = a1. Wrapping subtraction here is only signed integer encoding;
    // the exact results satisfy the upstream proof's |k1|,|k2| < 2^128.
    let r1 = subtract(
        subtract(k, &product::<4, 4, 8>(&c1, &A1)).0,
        &product::<4, 5, 8>(&c2, &A2),
    )
    .0;
    let r2 = subtract(
        product::<4, 4, 8>(&c1, &MINUS_B1),
        &product::<4, 4, 8>(&c2, &A1),
    )
    .0;
    [signed_magnitude(r1), signed_magnitude(r2)]
}
