//! Multiplication in Z_(8192)[X]/(X^256+1), explicit candidate backends.
//! The low16 ring is a homomorphic lift for q=2^13 (and p=2^10).
//! Karatsuba uses only additions/subtractions/multiplications; Toom4 preserves
//! the official reference's widened interpolation and three guard bits.
use zeroize::Zeroizing;
pub type Polynomial = [u16; 256];
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Backend {
    ScalarSchoolbook,
    SimdSchoolbook,
    SimdKaratsuba,
    SimdToomCook4,
}
pub const BACKENDS: [Backend; 4] = [
    Backend::ScalarSchoolbook,
    Backend::SimdSchoolbook,
    Backend::SimdKaratsuba,
    Backend::SimdToomCook4,
];
mod simd;

fn schoolbook(a: &[u16], b: &[u16], out: &mut [u16], vector: bool) {
    out.fill(0);
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    if vector {
        unsafe { simd::schoolbook(a, b, out) };
        return;
    }
    let _ = vector;
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            out[i + j] = out[i + j].wrapping_add(x.wrapping_mul(y));
        }
    }
}
fn conv16(a: &[u16], b: &[u16], out: &mut [u16]) {
    // Fixed-size leaf: register convolution overwrites all 32 coefficients,
    // including the final zero, without a preliminary output fill.
    unsafe { simd::convolution16(a, b, out) };
}
macro_rules! karatsuba {
    ($name:ident,$child:ident,$n:literal,$half:literal) => {
        fn $name(a: &[u16], b: &[u16], out: &mut [u16]) {
            let (low, high) = out.split_at_mut($n);
            $child(&a[..$half], &b[..$half], low);
            $child(&a[$half..], &b[$half..], high);
            let mut sa = Zeroizing::new([0u16; $half]);
            let mut sb = Zeroizing::new([0u16; $half]);
            for i in 0..$half {
                sa[i] = a[i].wrapping_add(a[i + $half]);
                sb[i] = b[i].wrapping_add(b[i + $half]);
            }
            let mut middle = Zeroizing::new([0u16; $n]);
            $child(&sa[..], &sb[..], &mut middle[..]);
            for i in 0..$n {
                middle[i] = middle[i].wrapping_sub(low[i]).wrapping_sub(high[i]);
            }
            for i in 0..$n {
                out[i + $half] = out[i + $half].wrapping_add(middle[i]);
            }
        }
    };
}
karatsuba!(conv32, conv16, 32, 16);
karatsuba!(conv64, conv32, 64, 32);
karatsuba!(conv128, conv64, 128, 64);
karatsuba!(conv256, conv128, 256, 128);

fn evaluate(a: &Polynomial) -> Zeroizing<[[u16; 64]; 7]> {
    let mut out = Zeroizing::new([[0u16; 64]; 7]);
    for i in 0..64 {
        let [a0, a1, a2, a3] = [a[i], a[i + 64], a[i + 128], a[i + 192]];
        let even = a0.wrapping_add(a2);
        let odd = a1.wrapping_add(a3);
        out[2][i] = even.wrapping_add(odd);
        out[3][i] = even.wrapping_sub(odd);
        let even = a0.wrapping_shl(2).wrapping_add(a2).wrapping_shl(1);
        let odd = a1.wrapping_shl(2).wrapping_add(a3);
        out[4][i] = even.wrapping_add(odd);
        out[5][i] = even.wrapping_sub(odd);
        out[1][i] = a3
            .wrapping_shl(3)
            .wrapping_add(a2.wrapping_shl(2))
            .wrapping_add(a1.wrapping_shl(1))
            .wrapping_add(a0);
        out[6][i] = a0;
        out[0][i] = a3;
    }
    out
}
fn toom4(a: &Polynomial, b: &Polynomial, out: &mut [u16; 512]) {
    let av = evaluate(a);
    let bv = evaluate(b);
    let mut w = Zeroizing::new([[0u16; 128]; 7]);
    for i in 0..7 {
        conv64(&av[i], &bv[i], &mut w[i]);
    }
    out.fill(0);
    // Exact transcription of official poly_mul.c's interpolation. u16 stores
    // wrap; products before shifts retain the reference's u32 guard bits.
    // No saturating narrow, signed secret branch or inexact integer division.
    for i in 0..127 {
        let [r0, mut r1, mut r2, mut r3, mut r4, mut r5, r6] = core::array::from_fn(|j| w[j][i]);
        r1 = r1.wrapping_add(r4);
        r5 = r5.wrapping_sub(r4);
        r3 = ((r3 as i32 - r2 as i32) >> 1) as u16;
        r4 = r4.wrapping_sub(r0).wrapping_sub(r6.wrapping_shl(6));
        r4 = r4.wrapping_shl(1).wrapping_add(r5);
        r2 = r2.wrapping_add(r3);
        r1 = r1.wrapping_sub(r2.wrapping_shl(6)).wrapping_sub(r2);
        r2 = r2.wrapping_sub(r6).wrapping_sub(r0);
        r1 = r1.wrapping_add(45u16.wrapping_mul(r2));
        r4 = ((r4 as u32)
            .wrapping_sub((r2 as u32) << 3)
            .wrapping_mul(43691)
            >> 3) as u16;
        r5 = r5.wrapping_add(r1);
        r1 = ((r1 as u32)
            .wrapping_add((r3 as u32) << 4)
            .wrapping_mul(36409)
            >> 1) as u16;
        r3 = 0u16.wrapping_sub(r3.wrapping_add(r1));
        r5 = (30u32
            .wrapping_mul(r1 as u32)
            .wrapping_sub(r5 as u32)
            .wrapping_mul(61167)
            >> 2) as u16;
        r2 = r2.wrapping_sub(r4);
        r1 = r1.wrapping_sub(r5);
        for (part, value) in [r6, r5, r4, r3, r2, r1, r0].into_iter().enumerate() {
            out[i + part * 64] = out[i + part * 64].wrapping_add(value);
        }
    }
}
/// Adds one full negacyclic product; fixed loops and addresses depend only on
/// public polynomial dimensions/backend. Inputs may contain any u16 residues.
pub fn multiply_accumulate(a: &Polynomial, b: &Polynomial, out: &mut Polynomial, backend: Backend) {
    let mut product = Zeroizing::new([0u16; 512]);
    match backend {
        Backend::ScalarSchoolbook => schoolbook(a, b, &mut product[..], false),
        Backend::SimdSchoolbook => schoolbook(a, b, &mut product[..], true),
        Backend::SimdKaratsuba => conv256(a, b, &mut product[..]),
        Backend::SimdToomCook4 => toom4(a, b, &mut product),
    }
    for i in 0..256 {
        out[i] = out[i].wrapping_add(product[i].wrapping_sub(product[i + 256])) & 8191;
    }
}
pub fn multiply(a: &Polynomial, b: &Polynomial, backend: Backend) -> Polynomial {
    let mut out = [0; 256];
    multiply_accumulate(a, b, &mut out, backend);
    out
}
