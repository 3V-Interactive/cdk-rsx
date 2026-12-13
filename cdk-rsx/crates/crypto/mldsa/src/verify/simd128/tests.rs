use super::super::scalar;
use super::*;

#[test]
fn shoup_bounds_and_residues() {
    let inputs = [0, 17 * Q - 1, 256 * Q - 1, u32::MAX];
    for w in ROOTS {
        let mut products = [0; 4];
        let root = Twiddle::new(w, w, w, w);
        store(&mut products, root.mul(load(&inputs)));
        for (x, t) in inputs.into_iter().zip(products) {
            assert!(t < 2 * Q);
            assert_eq!(u64::from(t % Q), u64::from(x) * u64::from(w) % u64::from(Q));
        }
    }
}

#[test]
fn forward_and_inverse_match_scalar_independently() {
    fn check(input: Poly) {
        let (mut expected, mut actual) = (input, input);
        scalar::ntt(&mut expected);
        ntt(&mut actual);
        assert_eq!(actual, expected);
        let mut lazy = input;
        forward::<true>(&mut lazy);
        for (x, y) in lazy.into_iter().zip(expected) {
            assert!(x < 17 * Q);
            assert_eq!(x % Q, y);
        }

        let (mut expected, mut actual) = (input, input);
        scalar::inverse_product(&mut expected);
        inverse_product(&mut actual);
        assert_eq!(actual, expected);
    }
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
                assert_eq!(actual, expected);
            }
        }
    }
}

#[test]
fn prefix_rejections_preserve_order_and_refill_length() {
    use super::super::ENTRY_PREFIX;
    for rejects in [0, 1, 2, 15, 16, 17, 23, 24, 25, 280] {
        for start in 0..16 {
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
            assert_eq!(actual, expected);
        }
    }
}

#[test]
fn prepared_row_matches_signed_equation() {
    let mut seed = 17u32;
    for trial in 0..32 {
        let mut polynomial = |max_at: usize| {
            core::array::from_fn(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                if trial > 1 {
                    seed % Q
                } else if trial == max_at {
                    Q - 1
                } else {
                    0
                }
            })
        };
        let row = core::array::from_fn(|_| polynomial(0));
        let z = core::array::from_fn(|_| polynomial(0));
        let (t1, c) = (polynomial(1), polynomial(1));
        let mut actual = [Q; N];
        row_product(&row, &t1, &z, &c, &mut actual, false);
        // Keep the residues identical but exercise the worst possible
        // positive and negative terms of the lazy accumulator.
        let lift = |poly: Poly| poly.map(|x| x + 16 * Q);
        let mut lazy = [Q; N];
        row_product(&row, &t1, &z.map(lift), &lift(c), &mut lazy, true);
        assert_eq!(lazy, actual);
        for n in 0..N {
            let mut sum = -i64::from(t1[n]) * i64::from(c[n]);
            for k in 0..L {
                sum += i64::from(row[k][n]) * i64::from(z[k][n]);
            }
            assert!(actual[n] < Q);
            assert_eq!(
                (i64::from(actual[n]) << 32) % i64::from(Q),
                sum.rem_euclid(i64::from(Q))
            );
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
