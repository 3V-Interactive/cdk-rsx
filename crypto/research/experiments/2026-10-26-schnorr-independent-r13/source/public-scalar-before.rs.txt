//! Radix-32 preparation for public batch scalars. No secret operation calls
//! this module. The existing Scalar arithmetic and its signing users are
//! unchanged. Every product and coefficient retains its full width.
//!
//! GLV uses the exact lattice constants and rounded quotients documented in
//! the pinned k256 arithmetic/mul.rs. Signed integer subtraction directly
//! produces the two bounded magnitudes, avoiding three modular products.
//! Only GLV preparation is compiled for runtime. The rejected weighted-product
//! experiment remains a test-only oracle for the original independent vectors.

use k256::Scalar;
#[cfg(test)]
use k256::elliptic_curve::PrimeField;

type Words = [u32; 8];
#[cfg(test)]
const ORDER: Words = [
    0xd0364141, 0xbfd25e8c, 0xaf48a03b, 0xbaaedce6, 0xfffffffe, 0xffffffff, 0xffffffff, 0xffffffff,
];
// 2^256 - n = 2^128 + 0x4551231950b75fc4402da1732fc9bebf.
#[cfg(test)]
const ORDER_COMPLEMENT: [u32; 5] = [0x2fc9bebf, 0x402da173, 0x50b75fc4, 0x45512319, 1];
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

#[cfg(test)]
fn scalar_from_words(words: Words) -> Scalar {
    let mut bytes = [0; 32];
    for (i, word) in words.into_iter().enumerate() {
        bytes[(7 - i) * 4..(8 - i) * 4].copy_from_slice(&word.to_be_bytes());
    }
    Option::<Scalar>::from(Scalar::from_repr(bytes.into())).expect("reduced public scalar")
}

// Schoolbook columns accumulate one 32x32 product, one word, and one carry.
// Their maximum sum is (2^32-1)^2 + 2*(2^32-1) = 2^64-1.
// OUT may intentionally discard upper words for arithmetic modulo 2^256.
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

#[cfg(test)]
fn add_low<const OUT: usize>(result: &mut [u32; OUT], low: &Words) {
    let mut carry = 0u64;
    for (i, word) in result.iter_mut().enumerate() {
        let value = u64::from(*word) + u64::from(low.get(i).copied().unwrap_or(0)) + carry;
        *word = value as u32;
        carry = value >> 32;
    }
    debug_assert_eq!(carry, 0);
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

#[cfg(test)]
fn reduce(wide: [u32; 16]) -> Words {
    let low: Words = wide[..8].try_into().unwrap();
    let high: Words = wide[8..].try_into().unwrap();
    let mut first = product::<8, 5, 13>(&high, &ORDER_COMPLEMENT);
    add_low(&mut first, &low);
    debug_assert!(first[12] <= 1);

    let low: Words = first[..8].try_into().unwrap();
    let high: [u32; 5] = first[8..].try_into().unwrap();
    let mut second = product::<5, 5, 10>(&high, &ORDER_COMPLEMENT);
    add_low(&mut second, &low);
    debug_assert_eq!(second[9], 0);
    debug_assert!(second[8] <= 2);

    let mut carry = 0u64;
    let result = core::array::from_fn(|i| {
        let complement = ORDER_COMPLEMENT.get(i).copied().unwrap_or(0);
        let value = u64::from(second[i]) + u64::from(second[8]) * u64::from(complement) + carry;
        carry = value >> 32;
        value as u32
    });
    debug_assert!(carry <= 1);
    let (reduced, borrow) = subtract(result, &ORDER);
    if carry != 0 || !borrow {
        reduced
    } else {
        result
    }
}

/// Rejected weighted-product experiment, retained only as a vector-test oracle.
#[cfg(test)]
fn mul(left: &Scalar, right: &Scalar) -> Scalar {
    scalar_from_words(reduce(product::<8, 8, 16>(
        &scalar_words(left),
        &scalar_words(right),
    )))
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

/// Exact k256 GLV split, returned directly as signed 128-bit magnitudes. This
/// uses both full-width rounded products and the original lattice basis.
pub(crate) fn split(scalar: &Scalar) -> [([u8; 16], bool); 2] {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{TestRng, hex};
    use k256::elliptic_curve::{bigint::U256, ops::Reduce};
    use rand_core::RngCore;

    fn scalar(bytes: &[u8]) -> Scalar {
        let bytes: [u8; 32] = bytes.try_into().unwrap();
        Option::<Scalar>::from(Scalar::from_repr(bytes.into())).unwrap()
    }

    fn compare(left: Scalar, right: Scalar) {
        assert_eq!(mul(&left, &right), left * right);
        for (actual, (expected, negative)) in split(&left)
            .into_iter()
            .zip(k256::public_msm_split_scalar(&left))
        {
            let bytes = expected.to_bytes();
            assert_eq!(bytes[..16], [0; 16]);
            assert_eq!(actual, (bytes[16..].try_into().unwrap(), negative));
        }
    }

    #[test]
    fn radix32_public_products_and_glv_match_established_arithmetic() {
        let minus_one = -Scalar::ONE;
        for left in [Scalar::ZERO, Scalar::ONE, minus_one] {
            for right in [Scalar::ZERO, Scalar::ONE, minus_one] {
                compare(left, right);
            }
        }
        for bit in 0..256 {
            let mut bytes = [0; 32];
            bytes[31 - bit / 8] = 1 << (bit % 8);
            let power = scalar(&bytes);
            for value in [power, power - Scalar::ONE, minus_one - power] {
                compare(value, minus_one);
                compare(value, value);
            }
        }
        let mut rng = TestRng::new();
        for _ in 0..4096 {
            let mut bytes = [0; 64];
            rng.fill_bytes(&mut bytes);
            let left: [u8; 32] = bytes[..32].try_into().unwrap();
            let right: [u8; 32] = bytes[32..].try_into().unwrap();
            let left = <Scalar as Reduce<U256>>::reduce_bytes(&left.into());
            let right = <Scalar as Reduce<U256>>::reduce_bytes(&right.into());
            compare(left, right);
        }
    }

    #[test]
    fn radix32_matches_independent_python_integer_vectors() {
        let mut count = 0;
        for row in include_str!("../tests/vectors/public-scalar.csv")
            .lines()
            .skip(1)
        {
            let fields: std::vec::Vec<_> = row.split(',').collect();
            let left = scalar(&hex(fields[0]));
            let right = scalar(&hex(fields[1]));
            assert_eq!(&mul(&left, &right).to_bytes()[..], hex(fields[2]));
            let actual = split(&left);
            for (i, (magnitude, negative)) in actual.into_iter().enumerate() {
                assert_eq!(negative, fields[3 + 2 * i] == "1");
                assert_eq!(magnitude.as_slice(), hex(fields[4 + 2 * i]));
            }
            count += 1;
        }
        assert_eq!(count, 329);
    }
}
