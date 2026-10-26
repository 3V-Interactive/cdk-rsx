//! Existing wasm SIMD128 only; no AVX/NEON/relaxed-SIMD dependency.
#[cfg(target_arch = "wasm32")]
use core::arch::wasm32::*;
#[cfg(target_arch = "wasm64")]
use core::arch::wasm64::*;
#[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn schoolbook(a: &[u16], b: &[u16], out: &mut [u16]) {
    // All callers use lengths divisible by eight and reserve 2*n coefficients.
    // Every lane computes a distinct consecutive coefficient modulo2^16.
    for (i, &x) in a.iter().enumerate() {
        let x = i16x8_splat(x as i16);
        for j in (0..b.len()).step_by(8) {
            unsafe {
                let y = v128_load(b.as_ptr().add(j).cast());
                let ptr = out.as_mut_ptr().add(i + j).cast();
                v128_store(ptr, i16x8_add(v128_load(ptr), i16x8_mul(x, y)));
            }
        }
    }
}

// Register leaf shared with a scalar-lane model on native hosts. The model
// exercises the same Horner/Karatsuba formulas in KAT and C-oracle tests;
// native execution is not evidence that actual wasm SIMD ran.
#[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
type Vector = v128;
#[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
type Vector = [u16; 8];
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn add(a: Vector, b: Vector) -> Vector {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        i16x8_add(a, b)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        core::array::from_fn(|i| a[i].wrapping_add(b[i]))
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn sub(a: Vector, b: Vector) -> Vector {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        i16x8_sub(a, b)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        core::array::from_fn(|i| a[i].wrapping_sub(b[i]))
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn mul(a: Vector, b: Vector) -> Vector {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        i16x8_mul(a, b)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        core::array::from_fn(|i| a[i].wrapping_mul(b[i]))
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn zero() -> Vector {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        i16x8_splat(0)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        [0; 8]
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn broadcast<const LANE: usize>(a: Vector) -> Vector {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        i16x8_splat(i16x8_extract_lane::<LANE>(a))
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        [a[LANE]; 8]
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn shift(previous: Vector, current: Vector) -> Vector {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        i8x16_shuffle::<14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29>(
            previous, current,
        )
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        [
            previous[7],
            current[0],
            current[1],
            current[2],
            current[3],
            current[4],
            current[5],
            current[6],
        ]
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn load(a: &[u16]) -> Vector {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    unsafe {
        v128_load(a.as_ptr().cast())
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        a[..8].try_into().expect("fixed leaf")
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn store(out: &mut [u16], a: Vector) {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    unsafe {
        v128_store(out.as_mut_ptr().cast(), a);
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        out[..8].copy_from_slice(&a);
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn convolution8(a: Vector, b: Vector) -> [Vector; 2] {
    // Horner evaluation in the polynomial ring over Z_(2^16). Shifting two
    // vectors transfers the high coefficient of lo into hi, without lane carry.
    let mut lo = mul(broadcast::<7>(a), b);
    let mut hi = zero();
    macro_rules! step {
        ($lane:literal) => {{
            hi = shift(lo, hi);
            lo = add(shift(zero(), lo), mul(broadcast::<$lane>(a), b));
        }};
    }
    step!(6);
    step!(5);
    step!(4);
    step!(3);
    step!(2);
    step!(1);
    step!(0);
    [lo, hi]
}
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(super) unsafe fn convolution16(a: &[u16], b: &[u16], out: &mut [u16]) {
    // Call graph supplies a/b lengths16 and out length32. Unaligned vector
    // accesses are valid on Wasm; native model uses checked slice conversion.
    let a0 = load(a);
    let a1 = load(&a[8..]);
    let b0 = load(b);
    let b1 = load(&b[8..]);
    let low = convolution8(a0, b0);
    let high = convolution8(a1, b1);
    let middle = convolution8(add(a0, a1), add(b0, b1));
    let c1 = add(low[1], sub(sub(middle[0], low[0]), high[0]));
    let c2 = add(high[0], sub(sub(middle[1], low[1]), high[1]));
    store(out, low[0]);
    store(&mut out[8..], c1);
    store(&mut out[16..], c2);
    store(&mut out[24..], high[1]);
}

#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(super) unsafe fn karatsuba_sums<const HALF: usize>(
    a: &[u16],
    b: &[u16],
    sa: &mut [u16],
    sb: &mut [u16],
) {
    for i in (0..HALF).step_by(8) {
        store(&mut sa[i..], add(load(&a[i..]), load(&a[i + HALF..])));
        store(&mut sb[i..], add(load(&b[i..]), load(&b[i + HALF..])));
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(super) unsafe fn karatsuba_subtract<const N: usize>(
    middle: &mut [u16],
    low: &[u16],
    high: &[u16],
) {
    // Finish every middle coefficient before overlapping out += middle.
    for i in (0..N).step_by(8) {
        let value = sub(sub(load(&middle[i..]), load(&low[i..])), load(&high[i..]));
        store(&mut middle[i..], value);
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(super) unsafe fn karatsuba_add<const N: usize>(out: &mut [u16], middle: &[u16]) {
    for i in (0..N).step_by(8) {
        let value = add(load(&out[i..]), load(&middle[i..]));
        store(&mut out[i..], value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vector_karatsuba_combinations_preserve_full16bit_convolution() {
        for seed in 0..128u64 {
            let mut state = seed + 1;
            let mut a = [0u16; 64];
            let mut b = [0u16; 64];
            for value in a.iter_mut().chain(&mut b) {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                *value = state as u16;
            }
            if seed == 0 {
                a.fill(u16::MAX);
                b.fill(u16::MAX);
            }
            let mut expected = [0u16; 128];
            for i in 0..64 {
                for j in 0..64 {
                    expected[i + j] = expected[i + j].wrapping_add(a[i].wrapping_mul(b[j]));
                }
            }
            let mut actual = [0x9371u16; 128];
            super::super::conv64(&a, &b, &mut actual);
            assert_eq!(actual, expected, "seed {seed}");
        }
    }
    #[test]
    fn register_leaf_overwrites_all_coefficients_and_preserves_all_guard_bits() {
        for seed in 0..1024u64 {
            let mut state = seed + 1;
            let mut a = [0u16; 16];
            let mut b = [0u16; 16];
            for value in a.iter_mut().chain(&mut b) {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                *value = state as u16;
            }
            if seed == 0 {
                a.fill(u16::MAX);
                b.fill(u16::MAX);
            }
            if seed == 1 {
                a.fill(0);
                b.fill(0);
                a[15] = u16::MAX;
                b[15] = u16::MAX;
            }
            let mut expected = [0u16; 32];
            for i in 0..16 {
                for j in 0..16 {
                    expected[i + j] = expected[i + j].wrapping_add(a[i].wrapping_mul(b[j]));
                }
            }
            let mut actual = [0x9371u16; 32];
            unsafe {
                convolution16(&a, &b, &mut actual);
            }
            assert_eq!(actual, expected, "seed {seed}");
        }
    }
}
