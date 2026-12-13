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

const _: () = {
    assert!(N == 256 && (N as u64) * (Q as u64) < 1 << 31);
    assert!(Q < 1 << 23 && (1 << 23) + 25 * ((1 << 23) - Q) < 2 * Q);
};

const ROOTS: Poly = super::roots(1);

const fn centered(w: u32) -> i32 {
    if w > Q / 2 {
        w as i32 - Q as i32
    } else {
        w as i32
    }
}

const fn quotient(w: u32) -> i32 {
    ((centered(w) as i64) << 32).div_euclid(Q as i64) as i32
}

#[derive(Clone, Copy)]
struct Twiddle {
    w: v128,
    quotient: v128,
}

impl Twiddle {
    const fn new(a: u32, b: u32, c: u32, d: u32) -> Self {
        Self {
            w: i32x4(centered(a), centered(b), centered(c), centered(d)),
            quotient: i32x4(quotient(a), quotient(b), quotient(c), quotient(d)),
        }
    }

    // Signed Shoup multiplication. With R = 2^32, s = floor(wR/q)
    // and h = floor(xs/R), xw/q - h = frac(xs/R) + x/R * frac(wR/q).
    // For |x| < R/2 the residue is in (-q/2, 3q/2), so low-word
    // subtraction is exact and neither butterfly needs an offset.
    #[inline(always)]
    fn mul(self, x: v128) -> v128 {
        let low = i64x2_extmul_low_i32x4(x, self.quotient);
        let high = i64x2_extmul_high_i32x4(x, self.quotient);
        let estimate = i32x4_shuffle::<1, 3, 5, 7>(low, high);
        i32x4_sub(
            i32x4_mul(x, self.w),
            i32x4_mul(estimate, i32x4_splat(Q as i32)),
        )
    }

    #[inline(always)]
    fn forward(self, a: v128, b: v128) -> (v128, v128) {
        let t = self.mul(b);
        (i32x4_add(a, t), i32x4_sub(a, t))
    }

    #[inline(always)]
    fn inverse(self, a: v128, b: v128) -> (v128, v128) {
        // At half-width m, |a| and |b| < mq. Both results are below
        // 2mq in magnitude, at most 256q < 2^31. Reverse the difference
        // to negate the root.
        (i32x4_add(a, b), self.mul(i32x4_sub(b, a)))
    }
}

// Combine the last inverse root with S = R/256 mod q. Each operand
// has magnitude below 128q, so the sum and difference are below 256q in magnitude.
// This cancels the pointwise Montgomery factor and the transform length.
#[inline(always)]
fn inverse_scaled(a: v128, b: v128) -> (v128, v128) {
    const S: u32 = ((1u64 << 32) / N as u64 % Q as u64) as u32;
    const W: u32 = (ROOTS[1] as u64 * S as u64 % Q as u64) as u32;
    let (sum, diff) = Twiddle::new(W, W, W, W).inverse(a, b);
    (
        normalize(Twiddle::new(S, S, S, S).mul(sum)),
        normalize(diff),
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

// Stages with half-width at least four use one root in all four lanes.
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

// Two stages on four vectors. The wider block has root i and the
// two half-blocks use roots 2i and 2i+1, in reverse order for inverse.
#[inline(always)]
fn stage_pair<const INVERSE: bool, const SCALE: bool>(
    [x, y, z, w]: [v128; 4],
    index: usize,
) -> [v128; 4] {
    let root = LONG[index];
    let even = LONG[2 * index];
    let odd = LONG[2 * index + 1];
    if INVERSE {
        let (x, y) = odd.inverse(x, y);
        let (z, w) = even.inverse(z, w);
        let wide = |a, b| {
            if SCALE {
                inverse_scaled(a, b)
            } else {
                root.inverse(a, b)
            }
        };
        let (x, z) = wide(x, z);
        let (y, w) = wide(y, w);
        [x, y, z, w]
    } else {
        let (x, z) = root.forward(x, z);
        let (y, w) = root.forward(y, w);
        let (x, y) = even.forward(x, y);
        let (z, w) = odd.forward(z, w);
        [x, y, z, w]
    }
}

// Four long stages use sixteen equally spaced vectors at a time.
// The first two stages are vertical across four groups of four.
// The next two act within each group. Invert in the opposite order.
// Keep the row and column calls explicit so the compiler can hold the
// whole tile in Wasm locals. Share this pass between both forward paths.
#[inline(never)]
fn long_stages<const INVERSE: bool>(poly: &mut Poly) {
    let chunks = poly.as_chunks_mut::<4>().0;
    for i in 0..4 {
        let get = |j: usize| load(&chunks[4 * j + i]);
        let mut v = [
            [get(0), get(1), get(2), get(3)],
            [get(4), get(5), get(6), get(7)],
            [get(8), get(9), get(10), get(11)],
            [get(12), get(13), get(14), get(15)],
        ];
        let wide = |v: &mut [[v128; 4]; 4]| {
            let mut column = |j: usize| {
                [v[0][j], v[1][j], v[2][j], v[3][j]] =
                    stage_pair::<INVERSE, INVERSE>([v[0][j], v[1][j], v[2][j], v[3][j]], 1);
            };
            column(0);
            column(1);
            column(2);
            column(3);
        };
        let narrow = |v: &mut [[v128; 4]; 4]| {
            let mut row = |j: usize| {
                v[j] = stage_pair::<INVERSE, false>(v[j], if INVERSE { 7 - j } else { 4 + j });
            };
            row(0);
            row(1);
            row(2);
            row(3);
        };
        if INVERSE {
            narrow(&mut v);
            wide(&mut v);
        } else {
            wide(&mut v);
            narrow(&mut v);
        }
        let mut put = |j: usize| {
            for (k, x) in v[j].into_iter().enumerate() {
                store(&mut chunks[16 * j + 4 * k + i], x);
            }
        };
        put(0);
        put(1);
        put(2);
        put(3);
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

// A signed Shoup result needs at most one addition or subtraction.
#[inline(always)]
fn normalize(x: v128) -> v128 {
    canonical(u32x4_min(x, u32x4_add(x, u32x4_splat(Q))))
}

// Each forward stage adds less than 1.5q to the magnitude. For |x| < 13q,
// bias by 13q and reduce as an unsigned integer below 26q.
#[inline(always)]
fn finish(x: v128) -> v128 {
    let x = u32x4_add(x, u32x4_splat(13 * Q));
    canonical(u32x4_sub(x, u32x4_mul(u32x4_shr(x, 23), u32x4_splat(Q))))
}

pub(super) fn ntt(poly: &mut Poly) {
    forward::<false>(poly)
}

pub(super) fn forward<const LAZY: bool>(poly: &mut Poly) {
    let reduce = |x| if LAZY { x } else { finish(x) };
    long_stages::<false>(poly);
    let groups = poly.as_chunks_mut::<4>().0.as_chunks_mut::<4>().0;
    for (i, dst) in groups.iter_mut().enumerate() {
        let v = stage_pair::<false, false>(dst.each_ref().map(load), N / 16 + i);
        for j in 0..2 {
            let [two, one] = SHORT[2 * i + j];
            let (x, y) = (v[2 * j], v[2 * j + 1]);
            let (a, b) = two.forward(
                u32x4_shuffle::<0, 1, 4, 5>(x, y),
                u32x4_shuffle::<2, 3, 6, 7>(x, y),
            );
            let (a, b) = one.forward(
                u32x4_shuffle::<0, 4, 2, 6>(a, b),
                u32x4_shuffle::<1, 5, 3, 7>(a, b),
            );
            store(&mut dst[2 * j], reduce(u32x4_shuffle::<0, 4, 1, 5>(a, b)));
            store(
                &mut dst[2 * j + 1],
                reduce(u32x4_shuffle::<2, 6, 3, 7>(a, b)),
            );
        }
    }
}

pub(super) fn inverse_product(poly: &mut Poly) {
    let groups = poly.as_chunks_mut::<4>().0.as_chunks_mut::<4>().0;
    for (i, dst) in groups.iter_mut().enumerate() {
        let mut v = dst.each_ref().map(load);
        for j in 0..2 {
            // Reverse both group and lane order for the inverse roots.
            let [two, one] = SHORT[SHORT.len() - 1 - (2 * i + j)];
            let (x, y) = (v[2 * j], v[2 * j + 1]);
            let (a, b) = one.inverse(
                u32x4_shuffle::<6, 4, 2, 0>(x, y),
                u32x4_shuffle::<7, 5, 3, 1>(x, y),
            );
            let (a, b) = two.inverse(
                u32x4_shuffle::<1, 5, 3, 7>(a, b),
                u32x4_shuffle::<0, 4, 2, 6>(a, b),
            );
            v[2 * j] = u32x4_shuffle::<2, 3, 6, 7>(a, b);
            v[2 * j + 1] = u32x4_shuffle::<0, 1, 4, 5>(a, b);
        }
        let v = stage_pair::<true, false>(v, N / 8 - 1 - i);
        for (out, x) in dst.iter_mut().zip(v) {
            store(out, x);
        }
    }
    long_stages::<true>(poly);
}

// Compute one prepared row of A z - c t1 · 2^13. Carry two pairs of
// signed 64-bit lanes through all five products, then reduce once before storing.
// The pair also leaves t1 lazy. Even at |z|, |c|, |t1| < 13q,
// the sum has magnitude below (4·13 + 13²)q² = 221q² < Rq/2.
// The signed Montgomery correction m has |m| <= R/2. After cancellation
// the signed high word lies strictly between -q and q, ready for inverse.
pub(super) fn row_product(row: &[Poly; L], t1: &Poly, z: &[Poly; L], c: &Poly, out: &mut Poly) {
    const Q2: u64 = Q as u64 * Q as u64;
    const {
        assert!(L == 4 && (4 * 13 + 13 * 13) * Q2 < (Q as u64) << 31);
    }
    for (i, dst) in out.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let lanes = |poly: &Poly| load(&poly.as_chunks::<4>().0[i]);
        let (x, y) = (lanes(c), lanes(t1));
        let mut lo = i64x2_neg(i64x2_extmul_low_i32x4(x, y));
        let mut hi = i64x2_neg(i64x2_extmul_high_i32x4(x, y));
        for (a, b) in row.iter().zip(z) {
            let (x, y) = (lanes(a), lanes(b));
            lo = i64x2_add(lo, i64x2_extmul_low_i32x4(x, y));
            hi = i64x2_add(hi, i64x2_extmul_high_i32x4(x, y));
        }
        // The low word cancels with m*q as in super::montgomery.
        let m = i32x4_mul(
            i32x4_shuffle::<0, 2, 4, 6>(lo, hi),
            i32x4_splat(4_236_238_847_u32 as i32),
        );
        let q = i32x4_splat(Q as i32);
        lo = i64x2_add(lo, i64x2_extmul_low_i32x4(m, q));
        hi = i64x2_add(hi, i64x2_extmul_high_i32x4(m, q));
        store(dst, i32x4_shuffle::<1, 3, 5, 7>(lo, hi));
    }
}
