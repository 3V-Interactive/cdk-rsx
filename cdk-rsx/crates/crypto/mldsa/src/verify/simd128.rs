//! Four simultaneous public butterflies, with ordinary (non-Montgomery) roots.
use super::{L, N, Poly, Q};

mod packed;
pub(super) use packed::{decode_z, encode_high_bits, sample_prefix, unpack_t1};
#[cfg(test)]
mod tests;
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

// Combine the last inverse root with S = R/256 mod q. Each operand
// is below 128q, so both inputs to Shoup multiplication are below 256q.
// This cancels the pointwise Montgomery factor and the transform length.
#[inline(always)]
fn inverse_scaled(a: v128, b: v128) -> (v128, v128) {
    const S: u32 = ((1u64 << 32) / N as u64 % Q as u64) as u32;
    const W: u32 = (ROOTS[1] as u64 * S as u64 % Q as u64) as u32;
    let (sum, diff) = Twiddle::new(W, W, W, W).inverse(a, b, N as u32 / 2);
    (
        canonical(Twiddle::new(S, S, S, S).mul(sum)),
        canonical(diff),
    )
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

// Two long stages share four vectors. The wider block has root i,
// its two halves have roots 2i and 2i+1, in reverse order for inverse.
static LONG: [Twiddle; N / 4] = {
    let mut table = [Twiddle::new(0, 0, 0, 0); N / 4];
    let mut i = 1;
    while i < table.len() {
        let w = ROOTS[i];
        table[i] = Twiddle::new(w, w, w, w);
        i += 1;
    }
    table
};

#[inline(always)]
fn stage_pair<const D: usize, const INVERSE: bool>(poly: &mut Poly) {
    const { assert!(D >= 4 && D <= N / 4 && D.is_power_of_two()) };
    let blocks = N / (4 * D);
    for (i, block) in poly.chunks_exact_mut(4 * D).enumerate() {
        let index = if INVERSE {
            2 * blocks - 1 - i
        } else {
            blocks + i
        };
        let root = LONG[index];
        let even = LONG[2 * index];
        let odd = LONG[2 * index + 1];
        let (a, rest) = block.split_at_mut(D);
        let (b, rest) = rest.split_at_mut(D);
        let (c, d) = rest.split_at_mut(D);
        fn chunks(x: &mut [u32]) -> core::slice::IterMut<'_, [u32; 4]> {
            x.as_chunks_mut::<4>().0.iter_mut()
        }
        for (((a, b), c), d) in chunks(a).zip(chunks(b)).zip(chunks(c)).zip(chunks(d)) {
            let (x, y, z, w) = (load(a), load(b), load(c), load(d));
            let (x, y, z, w) = if INVERSE {
                let (x, y) = odd.inverse(x, y, D as u32);
                let (z, w) = even.inverse(z, w, D as u32);
                let wide = |a, b| {
                    if D == N / 4 {
                        inverse_scaled(a, b)
                    } else {
                        root.inverse(a, b, 2 * D as u32)
                    }
                };
                let (x, z) = wide(x, z);
                let (y, w) = wide(y, w);
                (x, y, z, w)
            } else {
                let (x, z) = root.forward(x, z);
                let (y, w) = root.forward(y, w);
                let (x, y) = even.forward(x, y);
                let (z, w) = odd.forward(z, w);
                (x, y, z, w)
            };
            store(a, x);
            store(b, y);
            store(c, z);
            store(d, w);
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
    forward::<false>(poly)
}

pub(super) fn forward<const LAZY: bool>(poly: &mut Poly) {
    let reduce = |x| if LAZY { x } else { finish(x) };
    stage_pair::<64, false>(poly);
    stage_pair::<16, false>(poly);
    stage_pair::<4, false>(poly);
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
        store(lo, reduce(u32x4_shuffle::<0, 4, 1, 5>(a, b)));
        store(hi, reduce(u32x4_shuffle::<2, 6, 3, 7>(a, b)));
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
    stage_pair::<4, true>(poly);
    stage_pair::<16, true>(poly);
    stage_pair::<64, true>(poly);
}

// Compute one prepared row of A z - c t1 · 2^13. Carry two pairs of
// u64 lanes through all five products, then reduce once before storing.
// Lazy z and c are below 17q. The matrix and t1 remain below q, so
// adding 17q² before subtracting c*t1 keeps the sum in [0,85q²). This
// is a multiple-of-q bias and 85q² < Rq, enough for one Montgomery step.
pub(super) fn row_product(
    row: &[Poly; L],
    t1: &Poly,
    z: &[Poly; L],
    c: &Poly,
    out: &mut Poly,
    lazy: bool,
) {
    const Q2: u64 = Q as u64 * Q as u64;
    const {
        assert!(L == 4 && 85 * Q2 < (Q as u64) << 32);
    }
    let bias = if lazy { 17 * Q2 } else { Q2 };
    for (i, dst) in out.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let lanes = |poly: &Poly| load(&poly.as_chunks::<4>().0[i]);
        let (x, y) = (lanes(c), lanes(t1));
        let mut lo = u64x2_sub(u64x2_splat(bias), u64x2_extmul_low_u32x4(x, y));
        let mut hi = u64x2_sub(u64x2_splat(bias), u64x2_extmul_high_u32x4(x, y));
        for (a, b) in row.iter().zip(z) {
            let (x, y) = (lanes(a), lanes(b));
            lo = u64x2_add(lo, u64x2_extmul_low_u32x4(x, y));
            hi = u64x2_add(hi, u64x2_extmul_high_u32x4(x, y));
        }
        // Same Montgomery cancellation as super::montgomery. Before
        // cancellation each sum is in [0,Rq), afterwards in [0,2Rq).
        let m = u32x4_mul(
            u32x4_shuffle::<0, 2, 4, 6>(lo, hi),
            u32x4_splat(4_236_238_847),
        );
        let q = u32x4_splat(Q);
        lo = u64x2_add(lo, u64x2_extmul_low_u32x4(m, q));
        hi = u64x2_add(hi, u64x2_extmul_high_u32x4(m, q));
        store(dst, canonical(u32x4_shuffle::<1, 3, 5, 7>(lo, hi)));
    }
}
