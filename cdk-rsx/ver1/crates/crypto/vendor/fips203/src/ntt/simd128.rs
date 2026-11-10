//! Eight canonical coefficients per existing Wasm SIMD128 vector.
//!
//! FIPS 203 Algorithms 9--12 with the reference Kyber Montgomery reduction
//! (R=2^16, QINV=-3327). Twiddles are public constants multiplied by R.
//! Canonical coefficients remain in [0,q), including at every store. No lazy
//! range, changed NTT ordering, secret-dependent branch or secret index is used.
//! Native builds execute an exact lane model; Wasm uses the named intrinsics.
use crate::types::Z;
#[path = "simd128/lanes.rs"]
mod lanes;
use lanes::*;

const QI: i16 = 3329;
const QINV: i16 = -3327;
const R2: i16 = 1353; // 2^32 mod q, used to turn a canonical value into a*R.

#[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
const fn mont_zetas() -> [i16; 256] {
    let zetas = super::gen_zeta_table();
    let mut out = [0; 256];
    let mut i = 0;
    while i < 256 {
        out[i] = ((zetas[i].0 as u32 * 65536) % 3329) as i16;
        i += 1;
    }
    out
}
const MONT_ZETAS: [i16; 256] = mont_zetas();

const fn small_zetas<const LEN: usize, const INVERSE: bool>() -> [[i16; 8]; 16] {
    let mut out = [[0; 8]; 16];
    let groups = 8 / LEN;
    let first = 128 / LEN;
    let mut block = 0;
    while block < 16 {
        let mut lane = 0;
        while lane < 8 {
            let n = block * groups + lane / LEN;
            let i = if INVERSE {
                2 * first - 1 - n
            } else {
                first + n
            };
            out[block][lane] = MONT_ZETAS[i * 2];
            lane += 1;
        }
        block += 1;
    }
    out
}
static FORWARD4: [[i16; 8]; 16] = small_zetas::<4, false>();
static FORWARD2: [[i16; 8]; 16] = small_zetas::<2, false>();
static INVERSE2: [[i16; 8]; 16] = small_zetas::<2, true>();
static INVERSE4: [[i16; 8]; 16] = small_zetas::<4, true>();
const fn gamma_zetas() -> [[i16; 8]; 32] {
    let mut out = [[0; 8]; 32];
    let mut block = 0;
    while block < 32 {
        let mut lane = 0;
        while lane < 8 {
            out[block][lane] = MONT_ZETAS[(4 * block + lane / 2) ^ 0x80];
            lane += 1;
        }
        block += 1;
    }
    out
}
static GAMMA: [[i16; 8]; 32] = gamma_zetas();

#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn nonnegative(a: V8) -> V8 {
    add16(a, and16(lt16(a, splat(0)), splat(QI)))
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn add_mod(a: V8, b: V8) -> V8 {
    // a+b < 2q < 2^15, so the signed comparison is exact.
    nonnegative(sub16(add16(a, b), splat(QI)))
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn sub_mod(a: V8, b: V8) -> V8 {
    nonnegative(sub16(a, b))
}

#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
#[cfg(not(feature = "simd128-q15"))]
fn montgomery(a: V8, b: V8) -> V8 {
    // a,b in [0,q). p < (q-1)^2. t is signed low16(p*QINV).
    // p-t*q lies in (-q*2^15, (q-1)^2+q*2^15), safely inside i32.
    // (p-t*q)>>16 is in (-q,q), so signed narrowing cannot saturate.
    let p_low = extmul_low(a, b);
    let p_high = extmul_high(a, b);
    let t = mul16(mul16(a, b), splat(QINV));
    let tq_low = extmul_low(t, splat(QI));
    let tq_high = extmul_high(t, splat(QI));
    let low = shr32::<16>(sub32(p_low, tq_low));
    let high = shr32::<16>(sub32(p_high, tq_high));
    nonnegative(narrow(low, high))
}

#[cfg(feature = "simd128-q15")]
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn montgomery(a: V8, b: V8) -> V8 {
    // Same Montgomery quotient as the widening implementation. Put p=a*b,
    // t=signedlow16(p*QINV), s=t*q, and R=65536. Then p-s=k*R exactly.
    // Q15(x,y)=floor((x*y+16384)/32768) here: neither product can saturate.
    // Thus Q15(a,b)-Q15(t,q)=2*k, since shifting a numerator by k*65536
    // translates its floor by exactly 2*k. The difference is even and in
    // (-2q,2q), so subtraction cannot overflow i16 and >>1 is exact.
    // This uses POSITIVE modular inverse QINV and subtraction; no parity
    // assumption or approximate quotient is involved.
    let t = mul16(mul16(a, b), splat(QINV));
    let doubled = sub16(q15_mul(a, b), q15_mul(t, splat(QI)));
    nonnegative(shr16::<1>(doubled))
}

#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn butterfly<const INVERSE: bool>(a: V8, b: V8, zeta_mont: V8) -> (V8, V8) {
    if INVERSE {
        (add_mod(a, b), montgomery(sub_mod(b, a), zeta_mont))
    } else {
        let t = montgomery(b, zeta_mont);
        (add_mod(a, t), sub_mod(a, t))
    }
}

#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
unsafe fn large_layers<const INVERSE: bool>(poly: &mut [Z; 256]) {
    let lengths = if INVERSE {
        [8, 16, 32, 64, 128]
    } else {
        [128, 64, 32, 16, 8]
    };
    let mut i = if INVERSE { 31 } else { 1 };
    for len in lengths {
        for start in (0..256).step_by(2 * len) {
            let zeta = splat(MONT_ZETAS[i * 2]);
            if INVERSE {
                i -= 1;
            } else {
                i += 1;
            }
            for j in (start..start + len).step_by(8) {
                let (lo, hi) = butterfly::<INVERSE>(load(poly, j), load(poly, j + len), zeta);
                store(poly, j, lo);
                store(poly, j + len, hi);
            }
        }
    }
}

#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
unsafe fn small_layer<const LEN: usize, const INVERSE: bool>(
    poly: &mut [Z; 256],
    zetas: &[[i16; 8]; 16],
) {
    for (block, table) in zetas.iter().enumerate() {
        let at = block * 16;
        let first = load(poly, at);
        let second = load(poly, at + 8);
        let (a, b) = if LEN == 4 {
            (
                shuffle::<0, 1, 2, 3, 8, 9, 10, 11>(first, second),
                shuffle::<4, 5, 6, 7, 12, 13, 14, 15>(first, second),
            )
        } else {
            (
                shuffle::<0, 1, 4, 5, 8, 9, 12, 13>(first, second),
                shuffle::<2, 3, 6, 7, 10, 11, 14, 15>(first, second),
            )
        };
        let (lo, hi) = butterfly::<INVERSE>(a, b, from_array(table));
        let (first, second) = if LEN == 4 {
            (
                shuffle::<0, 1, 2, 3, 8, 9, 10, 11>(lo, hi),
                shuffle::<4, 5, 6, 7, 12, 13, 14, 15>(lo, hi),
            )
        } else {
            (
                shuffle::<0, 1, 8, 9, 2, 3, 10, 11>(lo, hi),
                shuffle::<4, 5, 12, 13, 6, 7, 14, 15>(lo, hi),
            )
        };
        store(poly, at, first);
        store(poly, at + 8, second);
    }
}

#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
unsafe fn ntt_inner(poly: &mut [Z; 256]) {
    unsafe {
        large_layers::<false>(poly);
        small_layer::<4, false>(poly, &FORWARD4);
        small_layer::<2, false>(poly, &FORWARD2);
    }
}
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
unsafe fn inv_inner(poly: &mut [Z; 256]) {
    unsafe {
        small_layer::<2, true>(poly, &INVERSE2);
        small_layer::<4, true>(poly, &INVERSE4);
        large_layers::<true>(poly);
    }
    // 3303 = 128^-1 mod q. The public factor includes R for Montgomery.
    let scale = splat(512); // 3303 * 2^16 mod q
    for at in (0..256).step_by(8) {
        store(poly, at, montgomery(load(poly, at), scale));
    }
}
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
unsafe fn multiply_inner(h: &mut [Z; 256], f: &[Z; 256], g: &[Z; 256]) {
    for (block, gamma) in GAMMA.iter().enumerate() {
        let at = block * 8;
        let a = load(f, at);
        let b_mont = montgomery(load(g, at), splat(R2));
        let diagonal = montgomery(a, b_mont);
        let cross = montgomery(a, shuffle::<1, 0, 3, 2, 5, 4, 7, 6>(b_mont, b_mont));
        let weighted = montgomery(diagonal, from_array(gamma));
        let even = add_mod(
            diagonal,
            shuffle::<1, 0, 3, 2, 5, 4, 7, 6>(weighted, weighted),
        );
        let odd = add_mod(cross, shuffle::<1, 0, 3, 2, 5, 4, 7, 6>(cross, cross));
        let value = select(even, odd, from_array(&[-1, 0, -1, 0, -1, 0, -1, 0]));
        store(h, at, add_mod(load(h, at), value));
    }
}

// Same canonical addition as the butterflies: inputs <q, so the sum <2q
// fits signed16 and one masked subtraction is exact. In-place output ownership
// and the enclosing Zeroizing buffer's drop/wipe behavior are unchanged.
#[cfg_attr(target_arch = "wasm64", target_feature(enable = "simd128"))]
unsafe fn add_poly_inner(a: &mut [Z; 256], b: &[Z; 256]) {
    for at in (0..256).step_by(8) {
        store(a, at, add_mod(load(a, at), load(b, at)));
    }
}
pub(crate) fn add_poly(a: &mut [Z; 256], b: &[Z; 256]) {
    unsafe { add_poly_inner(a, b) }
}

// Feature opt-in is compile-time. IC already supports SIMD128; native builds
// call the exact lane model and require no host feature. No CPU feature query
// or secret-dependent backend selection occurs.
pub(crate) fn ntt(poly: &mut [Z; 256]) {
    unsafe { ntt_inner(poly) }
}
pub(crate) fn ntt_inv(poly: &mut [Z; 256]) {
    unsafe { inv_inner(poly) }
}
pub(crate) fn multiply_ntts_acc(h: &mut [Z; 256], f: &[Z; 256], g: &[Z; 256]) {
    unsafe { multiply_inner(h, f, g) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg_attr(
        any(target_arch = "wasm32", target_arch = "wasm64"),
        target_feature(enable = "simd128")
    )]
    unsafe fn exhaustive() {
        const Q: u32 = 3329;
        assert_eq!((1u32 << 16) * 169 % Q, 1);
        for a in 0..Q {
            for first_b in (0..Q).step_by(8) {
                let b = core::array::from_fn(|i| ((first_b + i as u32) % Q) as i16);
                let actual = to_array(montgomery(from_array(&[a as i16; 8]), from_array(&b)));
                for (result, b) in actual.into_iter().zip(b) {
                    assert_eq!(
                        result,
                        (a * b as u32 * 169 % Q) as i16,
                        "Montgomery({a},{b})"
                    );
                }
            }
        }
    }
    #[test]
    fn montgomery_exhaustive_all_canonical_operand_pairs() {
        unsafe { exhaustive() }
    }
}
