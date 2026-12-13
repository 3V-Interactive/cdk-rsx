//! Four simultaneous public butterflies, with ordinary (non-Montgomery) roots.
use super::{N, Poly, Q};
#[cfg(target_arch = "wasm32")]
use core::arch::wasm32::*;
#[cfg(target_arch = "wasm64")]
use core::arch::wasm64::*;

// These bounds also cover the largest forward intermediate (17q).
const _: () = {
    assert!(N == 256 && (N as u64) * (Q as u64) < 1 << 32);
    assert!(Q < 1 << 23 && (1 << 23) + 16 * ((1 << 23) - Q) < 2 * Q);
};

const ROOTS: Poly = super::roots(1);

const fn quotient(w: u32) -> u32 {
    (((w as u64) << 32) / Q as u64) as u32
}

#[derive(Clone, Copy)]
struct Twiddle {
    w: v128,
    quotient: v128,
}

impl Twiddle {
    const fn new(a: u32, b: u32, c: u32, d: u32) -> Self {
        Self {
            w: u32x4(a, b, c, d),
            quotient: u32x4(quotient(a), quotient(b), quotient(c), quotient(d)),
        }
    }

    // Shoup multiplication. For x < R = 2^32 the high word underestimates
    // x*w/q by less than two. The true residue lies in [0,2q), so the low
    // word of the wrapping subtraction is exact.
    #[inline(always)]
    fn mul(self, x: v128) -> v128 {
        let low = u64x2_extmul_low_u32x4(x, self.quotient);
        let high = u64x2_extmul_high_u32x4(x, self.quotient);
        let estimate = u32x4_shuffle::<1, 3, 5, 7>(low, high);
        u32x4_sub(u32x4_mul(x, self.w), u32x4_mul(estimate, u32x4_splat(Q)))
    }

    #[inline(always)]
    fn forward(self, a: v128, b: v128) -> (v128, v128) {
        let t = self.mul(b);
        (
            u32x4_add(a, t),
            u32x4_sub(u32x4_add(a, u32x4_splat(2 * Q)), t),
        )
    }

    #[inline(always)]
    fn inverse(self, a: v128, b: v128, half: u32) -> (v128, v128) {
        // Inputs < half*q. Reverse the difference to negate the root.
        let diff = u32x4_sub(u32x4_add(b, u32x4_splat(half * Q)), a);
        (u32x4_add(a, b), self.mul(diff))
    }
}

// Packing two adjacent pairs lets LLVM form one unaligned v128.load.
#[inline(always)]
fn load(&[a, b, c, d]: &[u32; 4]) -> v128 {
    u64x2(a as u64 | ((b as u64) << 32), c as u64 | ((d as u64) << 32))
}

#[inline(always)]
fn store(out: &mut [u32; 4], x: v128) {
    *out = [
        u32x4_extract_lane::<0>(x),
        u32x4_extract_lane::<1>(x),
        u32x4_extract_lane::<2>(x),
        u32x4_extract_lane::<3>(x),
    ];
}

// Long stages have one root per block. Keep only the two scalar words
// for each root and broadcast them once for the whole block.
static LONG: [(u32, u32); N / 4] = {
    let mut table = [(0, 0); N / 4];
    let mut i = 1;
    while i < table.len() {
        table[i] = (ROOTS[i], quotient(ROOTS[i]));
        i += 1;
    }
    table
};

#[inline(always)]
fn stage<const HALF: usize, const INVERSE: bool>(poly: &mut Poly) {
    const { assert!(HALF >= 4 && HALF <= N / 2 && HALF.is_power_of_two()) };
    let blocks = N / (2 * HALF);
    for (i, block) in poly.chunks_exact_mut(2 * HALF).enumerate() {
        let index = if INVERSE {
            2 * blocks - 1 - i
        } else {
            blocks + i
        };
        let (w, quotient) = LONG[index];
        let root = Twiddle {
            w: u32x4_splat(w),
            quotient: u32x4_splat(quotient),
        };
        let (lo, hi) = block.split_at_mut(HALF);
        for (a, b) in lo
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(hi.as_chunks_mut::<4>().0)
        {
            let (x, y) = if INVERSE {
                root.inverse(load(a), load(b), HALF as u32)
            } else {
                root.forward(load(a), load(b))
            };
            store(a, x);
            store(b, y);
        }
    }
}

// For eight adjacent coefficients the last two forward stages use two
// roots twice each, then four consecutive roots. The inverse walks the
// same table in reverse, including the group order within each vector.
static SHORT: [[Twiddle; 2]; N / 8] = {
    let mut table = [[Twiddle::new(0, 0, 0, 0); 2]; N / 8];
    let mut i = 0;
    while i < table.len() {
        let j = N / 4 + 2 * i;
        let k = N / 2 + 4 * i;
        table[i] = [
            Twiddle::new(ROOTS[j], ROOTS[j], ROOTS[j + 1], ROOTS[j + 1]),
            Twiddle::new(ROOTS[k], ROOTS[k + 1], ROOTS[k + 2], ROOTS[k + 3]),
        ];
        i += 1;
    }
    table
};

#[inline(always)]
fn canonical(x: v128) -> v128 {
    u32x4_min(x, u32x4_sub(x, u32x4_splat(Q)))
}

// Each forward stage adds at most 2q to the upper bound. For x < 17q,
// subtracting floor(x/2^23)*q leaves less than 2^23 + 16*(2^23-q) < 2q.
#[inline(always)]
fn finish(x: v128) -> v128 {
    canonical(u32x4_sub(x, u32x4_mul(u32x4_shr(x, 23), u32x4_splat(Q))))
}

pub(super) fn ntt(poly: &mut Poly) {
    stage::<128, false>(poly);
    stage::<64, false>(poly);
    stage::<32, false>(poly);
    stage::<16, false>(poly);
    stage::<8, false>(poly);
    stage::<4, false>(poly);
    let groups = poly.as_chunks_mut::<4>().0.as_chunks_mut::<2>().0;
    for ([lo, hi], &[two, one]) in groups.iter_mut().zip(&SHORT) {
        let (x, y) = (load(lo), load(hi));
        let (a, b) = two.forward(
            u32x4_shuffle::<0, 1, 4, 5>(x, y),
            u32x4_shuffle::<2, 3, 6, 7>(x, y),
        );
        let (a, b) = one.forward(
            u32x4_shuffle::<0, 4, 2, 6>(a, b),
            u32x4_shuffle::<1, 5, 3, 7>(a, b),
        );
        store(lo, finish(u32x4_shuffle::<0, 4, 1, 5>(a, b)));
        store(hi, finish(u32x4_shuffle::<2, 6, 3, 7>(a, b)));
    }
}

pub(super) fn inverse_product(poly: &mut Poly) {
    let groups = poly.as_chunks_mut::<4>().0.as_chunks_mut::<2>().0;
    for ([lo, hi], &[two, one]) in groups.iter_mut().zip(SHORT.iter().rev()) {
        // Feed pairs in reverse order so each lane uses the inverse root.
        let (x, y) = (load(lo), load(hi));
        let (a, b) = one.inverse(
            u32x4_shuffle::<6, 4, 2, 0>(x, y),
            u32x4_shuffle::<7, 5, 3, 1>(x, y),
            1,
        );
        let (a, b) = two.inverse(
            u32x4_shuffle::<1, 5, 3, 7>(a, b),
            u32x4_shuffle::<0, 4, 2, 6>(a, b),
            2,
        );
        store(lo, u32x4_shuffle::<2, 3, 6, 7>(a, b));
        store(hi, u32x4_shuffle::<0, 1, 4, 5>(a, b));
    }
    stage::<4, true>(poly);
    stage::<8, true>(poly);
    stage::<16, true>(poly);
    stage::<32, true>(poly);
    stage::<64, true>(poly);
    stage::<128, true>(poly);

    // Input < 256q < 2^32. Undo the transform length and the factor R^-1
    // from pointwise Montgomery reduction in one ordinary multiplication.
    const S: u32 = ((1u64 << 32) / N as u64 % Q as u64) as u32;
    const SCALE: Twiddle = Twiddle::new(S, S, S, S);
    for chunk in poly.as_chunks_mut::<4>().0 {
        store(chunk, canonical(SCALE.mul(load(chunk))));
    }
}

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
        super::scalar::ntt(&mut expected);
        ntt(&mut actual);
        assert_eq!(actual, expected);

        let (mut expected, mut actual) = (input, input);
        super::scalar::inverse_product(&mut expected);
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
