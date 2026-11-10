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
            unsafe { simd::karatsuba_sums::<$half>(a, b, &mut sa[..], &mut sb[..]) };
            let mut middle = Zeroizing::new([0u16; $n]);
            $child(&sa[..], &sb[..], &mut middle[..]);
            unsafe { simd::karatsuba_subtract::<$n>(&mut middle[..], low, high) };
            unsafe { simd::karatsuba_add::<$n>(&mut out[$half..], &middle[..]) };
        }
    };
}
karatsuba!(conv32, conv16, 32, 16);
karatsuba!(conv64, conv32, 64, 32);
karatsuba!(conv128, conv64, 128, 64);
karatsuba!(conv256, conv128, 256, 128);

fn evaluate(a: &Polynomial) -> Zeroizing<[[u16; 64]; 7]> {
    let mut out = Zeroizing::new([[0u16; 64]; 7]);
    unsafe { simd::evaluate(a, &mut out) };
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
    // SIMD interpolation keeps widened u32 arithmetic through every reference
    // division. Exact byte shuffles truncate after shifts; no saturating narrow.
    unsafe { simd::interpolate(&w, out) };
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
    if backend == Backend::SimdToomCook4 {
        unsafe { simd::reduce(&product, out) };
    } else {
        for i in 0..256 {
            out[i] = out[i].wrapping_add(product[i].wrapping_sub(product[i + 256])) & 8191;
        }
    }
}
pub fn multiply(a: &Polynomial, b: &Polynomial, backend: Backend) -> Polynomial {
    let mut out = [0; 256];
    multiply_accumulate(a, b, &mut out, backend);
    out
}
