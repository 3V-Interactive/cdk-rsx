use super::*;
use crate::tests::hex;

// Binary shift/add with byte carries, independent of the radix32 product and
// carry kernels. The bound fits in 32 bytes, so no modular scalar arithmetic
// is part of this oracle.
fn integer_oracle(
    scalar: &Scalar,
    params: Params,
    challenges: &[Challenge; MAX_COLUMNS],
) -> [u8; 32] {
    let scalar = scalar.to_bytes();
    let mut little = [0u8; 32];
    for (column, challenge) in challenges[..params.columns()].iter().enumerate() {
        let r = challenge.scalar.to_bytes();
        for bit in 0..usize::from(params.digit_bits()) {
            let position = column * usize::from(params.digit_bits()) + bit;
            if position >= 256 || scalar[31 - position / 8] & (1 << (position % 8)) == 0 {
                continue;
            }
            let mut carry = 0u16;
            for (i, out) in little.iter_mut().enumerate() {
                let shifted = if i >= bit / 8 {
                    u16::from(r[31 - (i - bit / 8)]) << (bit % 8)
                } else {
                    0
                };
                let value = u16::from(*out) + (shifted & 255) + carry;
                *out = value as u8;
                carry = (shifted >> 8) + (value >> 8);
            }
            assert_eq!(carry, 0);
        }
    }
    little.reverse();
    little
}

#[test]
fn lazy_and_wide_coefficients_match_binary_integer_oracle_at_every_width() {
    for b in 8..=32 {
        let columns = 256usize.div_ceil(usize::from(b));
        let top = 256 - usize::from(b) * (columns - 1);
        let max_digit_sum = (columns - 1) as u64 * ((1u64 << b) - 1) + ((1u64 << top) - 1);
        assert_eq!(max_digit_sum < 1u64 << 32, b <= 28);
        for t in [128, 160] {
            let params = Params::new(b, t).unwrap();
            let random = challenges(params, &core::array::from_fn(|i| i as u8));
            let mut maximum = Challenge::ZERO;
            let mut bytes = [0; 32];
            bytes[32 - usize::from(t) / 8..].fill(255);
            maximum.scalar = Option::<Scalar>::from(Scalar::from_repr(bytes.into())).unwrap();
            maximum.limbs[..usize::from(t) / 32].fill(u32::MAX);
            let all_maximum = [maximum; MAX_COLUMNS];
            for coefficients in [&random, &all_maximum] {
                for scalar in [
                    Scalar::ZERO,
                    Scalar::ONE,
                    -Scalar::ONE,
                    -Scalar::from(3u64),
                    Scalar::from(0x00ff_ffff_ffff_ffffu64),
                    random[0].scalar,
                ] {
                    let expected = integer_oracle(&scalar, params, coefficients);
                    assert_eq!(
                        bounded_coefficient(&scalar, params, coefficients)
                            .unwrap()
                            .to_bytes()
                            .as_slice(),
                        expected,
                        "b{b}t{t}"
                    );
                    if b <= 28 {
                        let bytes = scalar.to_bytes().into();
                        let lazy = if t == 128 {
                            accumulate_lazy::<4>(&bytes, params, coefficients)
                        } else {
                            accumulate_lazy::<5>(&bytes, params, coefficients)
                        };
                        assert_eq!(lazy, accumulate_wide(&bytes, params, coefficients).unwrap());
                    }
                }
            }
        }
    }
}

#[test]
fn coefficients_match_independent_python_bigint_vectors_across_lazy_boundary() {
    // hashlib computes each tagged/indexed challenge; Python integers compute
    // sum(((n-1)>>(b*j) & (2**b-1))*r[j]) without modular reduction.
    let seed = core::array::from_fn(|i| i as u8);
    for (b, t, expected) in [
        (
            16,
            128,
            "00000000000000000000000000073455f7501b3d1e4a7f6958db8bbf43e5d656",
        ),
        (
            16,
            160,
            "000000000000000000073455f7501b3d1e4a7f6958db8bbf43ec5ddd4d4f3532",
        ),
        (
            20,
            128,
            "00000000000000000000000000535c57df6450bf9fd7348c1f957750d9b73419",
        ),
        (
            20,
            160,
            "000000000000000000535c57df6450bf9fd7348c1f957750da04fa8ff0ec64af",
        ),
        (
            28,
            128,
            "0000000000000000000000003d5acff0eedda13eae915da3a4cce9afb06fc968",
        ),
        (
            28,
            160,
            "00000000000000003d5acff0eedda13eae915da3a4cce9afd88fe7cd75c850ef",
        ),
        (
            29,
            128,
            "0000000000000000000000007df109f1cf5f41e809b90149d7845e749cbe9c3a",
        ),
        (
            29,
            160,
            "00000000000000007df109f1cf5f41e809b90149d7845e74f2672fb9b5974fbd",
        ),
        (
            32,
            128,
            "00000000000000000000000416c7428809cf33ee204fdeb202321e335e14f896",
        ),
        (
            32,
            160,
            "000000000000000416c7428809cf33ee204fdeb202321e361cc5a575f73b542b",
        ),
    ] {
        let params = Params::new(b, t).unwrap();
        let coefficients = challenges(params, &seed);
        let actual = bounded_coefficient(&-Scalar::ONE, params, &coefficients).unwrap();
        assert_eq!(actual.to_bytes().as_slice(), hex(expected));
    }
}
