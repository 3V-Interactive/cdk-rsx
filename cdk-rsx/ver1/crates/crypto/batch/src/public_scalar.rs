//! Public GLV preparation shared with the native independent verifiers.
//! No secret operation calls this module; signed magnitudes retain all128bits.
use k256::Scalar;

pub(crate) fn split(scalar: &Scalar) -> [([u8; 16], bool); 2] {
    k256::public_verification_split_scalar(scalar)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{TestRng, hex};
    use k256::elliptic_curve::{PrimeField, bigint::U256, ops::Reduce};
    use rand_core::RngCore;

    fn scalar(bytes: &[u8]) -> Scalar {
        let bytes: [u8; 32] = bytes.try_into().unwrap();
        Option::<Scalar>::from(Scalar::from_repr(bytes.into())).unwrap()
    }

    fn compare(value: Scalar) {
        for (actual, (expected, negative)) in split(&value)
            .into_iter()
            .zip(k256::public_msm_split_scalar(&value))
        {
            let bytes = expected.to_bytes();
            assert_eq!(bytes[..16], [0; 16]);
            assert_eq!(actual, (bytes[16..].try_into().unwrap(), negative));
        }
    }

    #[test]
    fn shared_public_glv_matches_established_arithmetic() {
        let minus_one = -Scalar::ONE;
        for value in [Scalar::ZERO, Scalar::ONE, minus_one] {
            compare(value);
        }
        for bit in 0..256 {
            let mut bytes = [0; 32];
            bytes[31 - bit / 8] = 1 << (bit % 8);
            let power = scalar(&bytes);
            for value in [power, power - Scalar::ONE, minus_one - power] {
                compare(value);
            }
        }
        let mut rng = TestRng::new();
        for _ in 0..4096 {
            let mut bytes = [0; 32];
            rng.fill_bytes(&mut bytes);
            compare(<Scalar as Reduce<U256>>::reduce_bytes(&bytes.into()));
        }
    }

    #[test]
    fn shared_public_glv_matches_independent_integer_vectors() {
        let mut count = 0;
        for row in include_str!("../tests/vectors/public-scalar.csv")
            .lines()
            .skip(1)
        {
            let fields: std::vec::Vec<_> = row.split(',').collect();
            let actual = split(&scalar(&hex(fields[0])));
            for (i, (magnitude, negative)) in actual.into_iter().enumerate() {
                assert_eq!(negative, fields[3 + 2 * i] == "1");
                assert_eq!(magnitude.as_slice(), hex(fields[4 + 2 * i]));
            }
            count += 1;
        }
        assert_eq!(count, 329);
    }
}
