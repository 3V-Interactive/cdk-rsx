use super::super::scalar;
use super::*;

#[test]
fn shoup_bounds_and_residues() {
    let q = i32::try_from(Q).unwrap();
    for w in ROOTS {
        let root = Twiddle::new(w, w, w, w);
        for inputs in [
            [i32::MIN + 1, -256 * q + 1, 256 * q - 1, i32::MAX],
            [-13 * q + 1, -1, 0, 13 * q - 1],
        ] {
            let mut products = [0; 4];
            store(&mut products, root.mul(load(&inputs.map(|x| x as u32))));
            for (x, t) in inputs.into_iter().zip(products) {
                let t = t as i32;
                assert!(-q < 2 * t && 2 * t < 3 * q);
                assert_eq!(
                    i64::from(t).rem_euclid(i64::from(q)),
                    (i64::from(x) * i64::from(w)).rem_euclid(i64::from(q))
                );
            }
        }
    }
}

#[test]
fn forward_and_inverse_match_scalar_independently() {
    fn check(input: Poly) {
        let mut forward_expected = input;
        scalar::ntt(&mut forward_expected);
        let mut inverse_expected = input;
        scalar::inverse_product(&mut inverse_expected);
        // Negative response and Montgomery representatives use the same
        // u32 storage as canonical coefficients, interpreted as i32 lanes.
        let negative = input.map(|x| if x == 0 { 0 } else { x.wrapping_sub(Q) });
        for values in [input, negative] {
            let mut actual = values;
            ntt(&mut actual);
            assert_eq!(actual, forward_expected);
            let mut lazy = values;
            forward::<true>(&mut lazy);
            for (x, y) in lazy.into_iter().zip(forward_expected) {
                assert!((x as i32).unsigned_abs() < 13 * Q);
                assert_eq!((x as i32).rem_euclid(Q as i32) as u32, y);
            }
            let mut actual = values;
            inverse_product(&mut actual);
            assert_eq!(actual, inverse_expected);
        }
    }
    check([1; N]);
    check([0; N]);
    check([Q - 1; N]);
    check(core::array::from_fn(|i| [1, Q - 1, Q / 2, 0][i % 4]));
    for i in 0..N {
        let mut basis = [0; N];
        basis[i] = 1;
        check(basis);
    }
    let mut seed = 0x20444u32;
    for _ in 0..128 {
        check(core::array::from_fn(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed % Q
        }));
    }
}

#[test]
fn packed_coefficients_match_scalar_in_every_lane() {
    use super::super::{BETA, GAMMA1};
    let mut seed = 0x20444u32;
    let mut random = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 24) as u8
    };
    let (mut expected, mut actual) = ([0; N], [0; N]);
    // Every ten-bit value in each of the four possible bit alignments.
    for value in 0..1024_u64 {
        let packed = (value | value << 10 | value << 20 | value << 30).to_le_bytes();
        let bytes = core::array::from_fn(|i| packed[i % 5]);
        unpack_t1(&bytes, &mut actual);
        assert_eq!(actual, [(value as u32) << 13; N]);
    }
    for trial in 0..64 {
        let bytes = match trial {
            0 => [0; 320],
            1 => [255; 320],
            _ => core::array::from_fn(|_| random()),
        };
        scalar::unpack_t1(&bytes, &mut expected);
        unpack_t1(&bytes, &mut actual);
        assert_eq!(actual, expected);
    }
    // Start with a nonuniform accepted polynomial. Move each strict norm
    // endpoint and its accepted neighbor through every field in turn.
    let mut bytes = loop {
        let bytes = core::array::from_fn(|_| random());
        if scalar::decode_z(&bytes, &mut expected) {
            break bytes;
        }
    };
    for n in 0..N {
        for packed in [
            0,
            BETA,
            BETA + 1,
            2 * GAMMA1 - BETA - 1,
            2 * GAMMA1 - BETA,
            2 * GAMMA1 - 1,
            GAMMA1, // Leave this field valid for the next iteration.
        ] {
            for j in 0..18 {
                let bit = n * 18 + j;
                let dst = &mut bytes[bit / 8];
                *dst = (*dst & !(1 << (bit % 8))) | (((packed >> j) as u8 & 1) << (bit % 8));
            }
            let valid = scalar::decode_z(&bytes, &mut expected);
            assert_eq!(decode_z(&bytes, &mut actual), valid);
            if valid {
                for (x, y) in actual.into_iter().zip(expected) {
                    assert!((x as i32).unsigned_abs() < GAMMA1 - BETA);
                    assert_eq!((x as i32).rem_euclid(Q as i32) as u32, y);
                }
            }
        }
    }
}

#[test]
fn prefix_rejections_preserve_order_and_refill_length() {
    use super::super::ENTRY_PREFIX;
    for rejects in [0, 1, 2, 15, 16, 17, 23, 24, 25, 63, 64, 65, 279, 280] {
        for start in 0..280 {
            let mut input = [0; ENTRY_PREFIX];
            for (i, triple) in input.as_chunks_mut::<3>().0.iter_mut().enumerate() {
                let x = if (i + start) % 280 < rejects {
                    if i % 2 == 0 { Q } else { (1 << 23) - 1 }
                } else {
                    Q - 1 - i as u32
                };
                triple.copy_from_slice(&(x | ((i as u32 & 1) << 23)).to_le_bytes()[..3]);
            }
            let (mut expected, mut actual) = ([Q; N], [Q; N]);
            let len = scalar::sample_prefix(&input, &mut expected);
            assert_eq!(sample_prefix(&input, &mut actual), len);
            // Only the accepted prefix is live. A short prefix is
            // overwritten by scalar replay in sample_entry.
            assert_eq!(actual[..len], expected[..len]);
        }
    }
}

#[test]
fn prepared_row_matches_signed_equation() {
    let mut seed = 17u32;
    for trial in 0..32 {
        let mut polynomial = |max: u32| {
            core::array::from_fn(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                if trial < 2 { max - 1 } else { seed % max }
            })
        };
        let row = core::array::from_fn(|_| polynomial(Q));
        // Use opposite signs for the matrix and challenge terms to
        // exercise both extremes of the signed five-product sum.
        for (bound, public_bound) in [(Q, Q), (13 * Q, Q), (13 * Q, 13 * Q)] {
            let mut signed = |bound, challenge: bool| {
                let mut p: Poly = polynomial(bound);
                for x in &mut p {
                    let negative = if trial < 2 {
                        (trial == 1) != challenge
                    } else {
                        bound != Q && *x & 1 != 0
                    };
                    if negative {
                        *x = x.wrapping_neg();
                    }
                }
                p
            };
            let z = core::array::from_fn(|_| signed(bound, false));
            let c = signed(bound, true);
            let mut t1 = signed(public_bound, false);
            if trial < 2 || public_bound == Q {
                for x in &mut t1 {
                    *x = (*x as i32).unsigned_abs();
                }
            }
            let mut actual = [Q; N];
            row_product(&row, &t1, &z, &c, &mut actual);
            for n in 0..N {
                let mut sum = -i64::from(t1[n] as i32) * i64::from(c[n] as i32);
                for k in 0..L {
                    sum += i64::from(row[k][n]) * i64::from(z[k][n] as i32);
                }
                let x = actual[n] as i32;
                assert!(x.unsigned_abs() < Q);
                assert_eq!(
                    (i64::from(x) << 32).rem_euclid(i64::from(Q)),
                    sum.rem_euclid(i64::from(Q))
                );
            }
        }
    }
}

#[test]
fn packed_high_bits_cover_every_residue() {
    let indices: [u8; 64] = core::array::from_fn(|i| (4 * i) as u8);
    for base in (0..Q).step_by(N) {
        let row = core::array::from_fn(|i| (base + i as u32) % Q);
        for hints in [&[][..], &indices[..], &[1, 74, 199, 255]] {
            let mut scratch = row;
            assert_eq!(
                encode_high_bits(&mut scratch, hints),
                scalar::encode_high_bits(&row, hints)
            );
        }
    }
}
