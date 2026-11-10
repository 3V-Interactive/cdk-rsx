use super::*;
use k256::ProjectivePoint;
use k256::elliptic_curve::PrimeField;
use std::{vec, vec::Vec};

fn bounded_bytes(bits: usize, pattern: usize) -> [u8; 32] {
    let mut bytes = core::array::from_fn(|i| match pattern {
        0 => 0,
        1 => 0xff,
        _ => (i * 109 + bits * 73 + pattern * 31) as u8,
    });
    for bit in bits..256 {
        bytes[31 - bit / 8] &= !(1 << (bit % 8));
    }
    bytes
}

fn reconstruct(digits: &[u8], width: usize) -> [u8; 34] {
    // Independent, unreduced integer Horner evaluation, with room for every
    // supported 256-bit input and the signed intermediate carry.
    let mut result = [0u8; 34];
    for digit in digits.iter().rev() {
        let mut carry = 0u16;
        for byte in result.iter_mut().rev() {
            let value = (u16::from(*byte) << width) | carry;
            *byte = value as u8;
            carry = value >> 8;
        }
        assert_eq!(carry, 0);
        let mut carry = i16::from(*digit as i8);
        for byte in result.iter_mut().rev() {
            let value = i16::from(*byte) + carry;
            *byte = value as u8;
            carry = value >> 8;
        }
        assert_eq!(carry, 0);
    }
    result
}

#[test]
fn byte_digits_reconstruct_exact_integers_at_every_fitting_alignment() {
    let mut saw_negative_128 = false;
    for bits in 0usize..=256 {
        for width in 2usize..=8 {
            let groups = (bits + 2).div_ceil(width);
            if groups > msm::ENCODING_BYTES {
                continue;
            }
            for pattern in 0..5 {
                let bytes = bounded_bytes(bits, pattern);
                let mut digits = [0xa5; msm::ENCODING_BYTES];
                recode_byte_digits(&bytes, &mut digits, width, groups);
                assert!(digits[groups..].iter().all(|digit| *digit == 0xa5));
                assert!(digits[groups - 1] as i8 >= 0);
                let mut expected = [0; 34];
                expected[2..].copy_from_slice(&bytes);
                assert_eq!(reconstruct(&digits[..groups], width), expected);

                let mut packed = [0; msm::ENCODING_BYTES];
                packed[1..].copy_from_slice(&bytes);
                msm::recenter(&mut packed, width, bits + 2);
                for group in 0..groups {
                    let digit = digits[group] as i8;
                    assert!(i16::from(digit) >= -(1i16 << (width - 1)));
                    assert!(i16::from(digit) < 1i16 << (width - 1));
                    saw_negative_128 |= digit == -128;
                    assert_eq!(
                        signed_digit::<true>(&digits, group, width),
                        signed_digit::<false>(&packed, group, width),
                        "bits{bits}/w{width}/pattern{pattern}/group{group}"
                    );
                }
            }
        }
    }
    assert!(saw_negative_128);
}

fn run<const AFFINITY: bool, const BYTE_DIGITS: bool>(
    terms: &[Term],
    window: Window,
    bits: usize,
) -> (PublicSimdPoint, Stats) {
    let mut encodings = vec![[0xa5; msm::ENCODING_BYTES]; terms.len()];
    let mut affine = vec![PublicSimdAffine::IDENTITY; terms.len()];
    let mut buckets = vec![PublicSimdPoint::IDENTITY; 1usize << (window.bits() - 1)];
    weighted_msm_bucket_chains::<AFFINITY, true, BYTE_DIGITS>(
        terms,
        &mut Workspace {
            encodings: &mut encodings,
            affine: &mut affine,
            buckets: &mut buckets,
        },
        Config { window, glv: false },
        bits + 2,
    )
    .unwrap()
}

#[test]
fn byte_encoding_preserves_packed_results_and_every_scheduling_count() {
    for (bits, width, count) in [
        (0, 2, 17),
        (1, 2, 17),
        (63, 2, 65),
        (127, 4, 17),
        (173, 6, 217),
        (195, 7, 217),
        (256, 8, 17),
    ] {
        let terms: Vec<_> = (0..count)
            .map(|i| {
                let scalar = if bits == 256 && i % 7 == 1 {
                    -Scalar::ONE
                } else {
                    let mut bytes = bounded_bytes(bits, if i % 7 == 0 { 0 } else { i + 2 });
                    bytes[0] &= 0x7f;
                    Scalar::from_repr(bytes.into()).unwrap()
                };
                let point = match i % 5 {
                    0 => AffinePoint::IDENTITY,
                    1 => AffinePoint::GENERATOR,
                    2 => -AffinePoint::GENERATOR,
                    _ => {
                        (ProjectivePoint::GENERATOR * Scalar::from((i % 13 + 1) as u64)).to_affine()
                    }
                };
                Term { point, scalar }
            })
            .collect();
        let expected = terms.iter().fold(ProjectivePoint::IDENTITY, |sum, term| {
            sum + term.point * term.scalar
        });
        let window = Window::new(width).unwrap();
        let (packed, packed_stats) = if count <= 8 * (1usize << (width - 1)) {
            run::<true, false>(&terms, window, bits)
        } else {
            run::<false, false>(&terms, window, bits)
        };
        let (byte, byte_stats) = if count <= 8 * (1usize << (width - 1)) {
            run::<true, true>(&terms, window, bits)
        } else {
            run::<false, true>(&terms, window, bits)
        };
        assert_eq!(packed.to_projective(), expected);
        assert_eq!(byte.to_projective(), expected);
        assert_eq!(byte_stats.prepared_affines, packed_stats.prepared_affines);
        assert_eq!(byte_stats.groups, packed_stats.groups);
        assert_eq!(byte_stats.first_assignments, packed_stats.first_assignments);
        assert_eq!(
            byte_stats.vector_mixed_calls,
            packed_stats.vector_mixed_calls
        );
        assert_eq!(byte_stats.mixed_lanes, packed_stats.mixed_lanes);
        assert_eq!(byte_stats.collision_flushes, packed_stats.collision_flushes);
        assert_eq!(byte_stats.bucket_blocks, packed_stats.bucket_blocks);
        assert_eq!(
            byte_stats.sharded_top_groups,
            packed_stats.sharded_top_groups
        );
        assert_eq!(byte_stats.affine_z1_calls, packed_stats.affine_z1_calls);
        assert_eq!(byte_stats.affine_z1_lanes, packed_stats.affine_z1_lanes);
    }
}
