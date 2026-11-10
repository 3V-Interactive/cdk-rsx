#![cfg(feature = "simd128")]
//! Compile the same SIMD leaf against its native lane model. The reference
//! below follows FIPS 203 with ordinary integer arithmetic, not the candidate
//! Montgomery representation or its shuffle schedule.
mod types {
    #[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
    #[repr(transparent)]
    pub(crate) struct Z(pub(crate) u16);
}
use types::Z;
const Q: u32 = 3329;
const fn pow(mut x: u32, mut exponent: u32) -> u32 {
    let mut result = 1;
    while exponent != 0 {
        if exponent & 1 != 0 {
            result = result * x % Q;
        }
        x = x * x % Q;
        exponent >>= 1;
    }
    result
}
const fn gen_zeta_table() -> [Z; 256] {
    let mut result = [Z(0); 256];
    let mut i = 0u32;
    while i < 256 {
        result[i as usize] = Z(pow(17, (i as u8).reverse_bits() as u32) as u16);
        i += 1;
    }
    result
}
#[path = "../../vendor/fips203/src/ntt/simd128.rs"]
mod kernel;
fn zeta(i: usize) -> u32 {
    pow(17, ((i as u8).reverse_bits() >> 1) as u32)
}
fn reference_ntt(poly: &mut [Z; 256], inverse: bool) {
    let mut i = if inverse { 127 } else { 1 };
    let lengths = if inverse {
        [2, 4, 8, 16, 32, 64, 128]
    } else {
        [128, 64, 32, 16, 8, 4, 2]
    };
    for len in lengths {
        for start in (0..256).step_by(2 * len) {
            let z = zeta(i);
            if inverse {
                i -= 1;
            } else {
                i += 1;
            }
            for j in start..start + len {
                let a = u32::from(poly[j].0);
                let b = u32::from(poly[j + len].0);
                let (a, b) = if inverse {
                    ((a + b) % Q, (b + Q - a) * z % Q)
                } else {
                    let t = b * z % Q;
                    ((a + t) % Q, (a + Q - t) % Q)
                };
                poly[j] = Z(a as u16);
                poly[j + len] = Z(b as u16);
            }
        }
    }
    if inverse {
        for x in poly {
            x.0 = (u32::from(x.0) * 3303 % Q) as u16;
        }
    }
}
fn random_poly(state: &mut u64) -> [Z; 256] {
    core::array::from_fn(|_| {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        Z((*state % u64::from(Q)) as u16)
    })
}
#[test]
fn ntt_and_inverse_match_integer_reference_for_random_and_basis_polynomials() {
    let mut state = 0x4d4c4b454d53494du64;
    for case in 0..516 {
        let original = match case {
            0 => [Z(0); 256],
            1 => [Z(3328); 256],
            2 => core::array::from_fn(|i| Z(if i % 2 == 0 { 0 } else { 3328 })),
            3 => core::array::from_fn(|i| Z(i as u16)),
            4..=259 => core::array::from_fn(|i| Z(u16::from(i == case - 4))),
            _ => random_poly(&mut state),
        };
        let mut actual = original;
        let mut expected = original;
        kernel::ntt(&mut actual);
        reference_ntt(&mut expected, false);
        assert_eq!(actual, expected, "forward case {case}");
        kernel::ntt_inv(&mut actual);
        reference_ntt(&mut expected, true);
        assert_eq!(actual, expected, "inverse transformed case {case}");
        assert_eq!(actual, original, "round trip case {case}");
        let mut arbitrary_inverse = original;
        let mut reference_inverse = original;
        kernel::ntt_inv(&mut arbitrary_inverse);
        reference_ntt(&mut reference_inverse, true);
        assert_eq!(
            arbitrary_inverse, reference_inverse,
            "arbitrary inverse case {case}"
        );
    }
}
#[test]
fn base_multiply_accumulate_matches_integer_reference_without_lane_mixing() {
    let mut state = 0x626173656d756c31u64;
    let table = gen_zeta_table();
    for case in 0..256 {
        let f = random_poly(&mut state);
        let g = random_poly(&mut state);
        let mut h = random_poly(&mut state);
        let mut expected = h;
        for i in 0..128 {
            let (a0, a1, b0, b1, gamma) = (
                u64::from(f[2 * i].0),
                u64::from(f[2 * i + 1].0),
                u64::from(g[2 * i].0),
                u64::from(g[2 * i + 1].0),
                u64::from(table[i ^ 0x80].0),
            );
            expected[2 * i].0 =
                ((u64::from(h[2 * i].0) + a0 * b0 + a1 * b1 * gamma) % u64::from(Q)) as u16;
            expected[2 * i + 1].0 =
                ((u64::from(h[2 * i + 1].0) + a0 * b1 + a1 * b0) % u64::from(Q)) as u16;
        }
        kernel::multiply_ntts_acc(&mut h, &f, &g);
        assert_eq!(h, expected, "base product case {case}");
    }
}

#[test]
fn polynomial_addition_covers_all_canonical_pairs_and_preserves_other_input() {
    // 0<=a+b<=6656<32768, matching the existing SIMD butterfly add bounds.
    for a in 0..Q {
        for first in (0..Q).step_by(256) {
            let b = core::array::from_fn(|i| Z(((first + i as u32) % Q) as u16));
            let original_b = b;
            let mut out = [Z(a as u16); 256];
            kernel::add_poly(&mut out, &b);
            for i in 0..256 {
                assert_eq!(u32::from(out[i].0), (a + u32::from(b[i].0)) % Q);
            }
            assert_eq!(b, original_b);
        }
    }
}
