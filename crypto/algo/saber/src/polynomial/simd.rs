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

#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn constant(v: u16) -> Vector {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        i16x8_splat(v as i16)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        [v; 8]
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn shl<const N: u32>(v: Vector) -> Vector {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        i16x8_shl(v, N)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        core::array::from_fn(|i| v[i].wrapping_shl(N))
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn and(a: Vector, b: Vector) -> Vector {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        v128_and(a, b)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        core::array::from_fn(|i| a[i] & b[i])
    }
}
#[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn low16(a: v128, b: v128) -> Vector {
    // Exact truncation of eight u32 lanes after the required wide shift.
    i8x16_shuffle::<0, 1, 4, 5, 8, 9, 12, 13, 16, 17, 20, 21, 24, 25, 28, 29>(a, b)
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn half_difference(a: Vector, b: Vector) -> Vector {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        let lo = i32x4_shr(
            i32x4_sub(i32x4_extend_low_u16x8(a), i32x4_extend_low_u16x8(b)),
            1,
        );
        let hi = i32x4_shr(
            i32x4_sub(i32x4_extend_high_u16x8(a), i32x4_extend_high_u16x8(b)),
            1,
        );
        low16(lo, hi)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        core::array::from_fn(|i| ((a[i] as i32 - b[i] as i32) >> 1) as u16)
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn divided_linear<
    const SCALE: u32,
    const BS: u32,
    const PLUS: bool,
    const INV: u32,
    const DS: u32,
>(
    a: Vector,
    b: Vector,
) -> Vector {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        let mut al = i32x4_extend_low_u16x8(a);
        let mut ah = i32x4_extend_high_u16x8(a);
        if SCALE != 1 {
            al = u32x4_mul(al, u32x4_splat(SCALE));
            ah = u32x4_mul(ah, u32x4_splat(SCALE));
        }
        let mut bl = i32x4_extend_low_u16x8(b);
        let mut bh = i32x4_extend_high_u16x8(b);
        if BS != 0 {
            bl = u32x4_shl(bl, BS);
            bh = u32x4_shl(bh, BS);
        }
        let lo = if PLUS {
            u32x4_add(al, bl)
        } else {
            u32x4_sub(al, bl)
        };
        let hi = if PLUS {
            u32x4_add(ah, bh)
        } else {
            u32x4_sub(ah, bh)
        };
        low16(
            u32x4_shr(u32x4_mul(lo, u32x4_splat(INV)), DS),
            u32x4_shr(u32x4_mul(hi, u32x4_splat(INV)), DS),
        )
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        core::array::from_fn(|i| {
            let a = (a[i] as u32).wrapping_mul(SCALE);
            let b = (b[i] as u32).wrapping_shl(BS);
            let value = if PLUS {
                a.wrapping_add(b)
            } else {
                a.wrapping_sub(b)
            };
            (value.wrapping_mul(INV) >> DS) as u16
        })
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(super) unsafe fn evaluate(a: &[u16; 256], out: &mut [[u16; 64]; 7]) {
    for i in (0..64).step_by(8) {
        let a0 = load(&a[i..]);
        let a1 = load(&a[i + 64..]);
        let a2 = load(&a[i + 128..]);
        let a3 = load(&a[i + 192..]);
        let even = add(a0, a2);
        let odd = add(a1, a3);
        store(&mut out[2][i..], add(even, odd));
        store(&mut out[3][i..], sub(even, odd));
        let even = shl::<1>(add(shl::<2>(a0), a2));
        let odd = add(shl::<2>(a1), a3);
        store(&mut out[4][i..], add(even, odd));
        store(&mut out[5][i..], sub(even, odd));
        store(
            &mut out[1][i..],
            add(add(add(shl::<3>(a3), shl::<2>(a2)), shl::<1>(a1)), a0),
        );
        store(&mut out[6][i..], a0);
        store(&mut out[0][i..], a3);
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(super) unsafe fn interpolate(w: &[[u16; 128]; 7], out: &mut [u16; 512]) {
    // Every conv64 output has final coefficient127 zero. Processing128 rather
    // than127 entries therefore adds exactly zero in the final vector lane.
    for i in (0..128).step_by(8) {
        let r0 = load(&w[0][i..]);
        let mut r1 = load(&w[1][i..]);
        let mut r2 = load(&w[2][i..]);
        let mut r3 = load(&w[3][i..]);
        let mut r4 = load(&w[4][i..]);
        let mut r5 = load(&w[5][i..]);
        let r6 = load(&w[6][i..]);
        r1 = add(r1, r4);
        r5 = sub(r5, r4);
        r3 = half_difference(r3, r2);
        r4 = sub(sub(r4, r0), shl::<6>(r6));
        r4 = add(shl::<1>(r4), r5);
        r2 = add(r2, r3);
        r1 = sub(sub(r1, shl::<6>(r2)), r2);
        r2 = sub(sub(r2, r6), r0);
        r1 = add(r1, mul(constant(45), r2));
        r4 = divided_linear::<1, 3, false, 43691, 3>(r4, r2);
        r5 = add(r5, r1);
        r1 = divided_linear::<1, 4, true, 36409, 1>(r1, r3);
        r3 = sub(zero(), add(r3, r1));
        r5 = divided_linear::<30, 0, false, 61167, 2>(r1, r5);
        r2 = sub(r2, r4);
        r1 = sub(r1, r5);
        macro_rules! accumulate {
            ($value:ident,$part:literal) => {{
                let offset = i + $part * 64;
                let v = add(load(&out[offset..]), $value);
                store(&mut out[offset..], v);
            }};
        }
        accumulate!(r6, 0);
        accumulate!(r5, 1);
        accumulate!(r4, 2);
        accumulate!(r3, 3);
        accumulate!(r2, 4);
        accumulate!(r1, 5);
        accumulate!(r0, 6);
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(super) unsafe fn reduce(product: &[u16; 512], out: &mut [u16; 256]) {
    for i in (0..256).step_by(8) {
        let v = and(
            add(
                load(&out[i..]),
                sub(load(&product[i..]), load(&product[i + 256..])),
            ),
            constant(8191),
        );
        store(&mut out[i..], v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    #[test]
    fn full_toom_products_match_official_c_before_negacyclic_reduction() {
        use std::{
            fs,
            io::Write,
            path::{Path, PathBuf},
            process::{Command, Stdio},
            vec::Vec,
        };
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
        let scratch = std::env::var_os("CARGO_TARGET_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| manifest.join("target"))
            .join("saber-toom-guard-oracle");
        fs::create_dir_all(&scratch).unwrap();
        let executable = scratch.join("oracle");
        let compiled = Command::new("cc")
            .args(["-O2", "-std=c99", "-fno-strict-aliasing", "-I"])
            .arg(manifest.join("tests/oracle"))
            .arg(manifest.join("research/lightsaber-rounds-20261026/tests/toom-guard.c"))
            .arg("-o")
            .arg(&executable)
            .output()
            .unwrap();
        assert!(
            compiled.status.success(),
            "{}",
            std::string::String::from_utf8_lossy(&compiled.stderr)
        );
        let mut inputs = Vec::new();
        let mut expected = Vec::new();
        for seed in 0..100u64 {
            let mut state = seed + 1;
            let mut a = [0u16; 256];
            let mut b = [0u16; 256];
            for c in a.iter_mut().chain(&mut b) {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                *c = state as u16;
            }
            if seed == 0 {
                a.fill(u16::MAX);
                b.fill(u16::MAX);
            }
            if seed == 1 {
                a.fill(0);
                b.fill(0);
                a[255] = u16::MAX;
                b[255] = u16::MAX;
            }
            for c in a.iter().chain(&b) {
                inputs.extend_from_slice(&c.to_le_bytes());
            }
            let mut out = [0u16; 512];
            super::super::toom4(&a, &b, &mut out);
            for c in out {
                expected.extend_from_slice(&c.to_le_bytes());
            }
        }
        let mut child = Command::new(executable)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdin = child.stdin.take().unwrap();
        let writer = std::thread::spawn(move || stdin.write_all(&inputs).unwrap());
        let output = child.wait_with_output().unwrap();
        writer.join().unwrap();
        assert!(output.status.success());
        assert_eq!(output.stdout.len(), 100 * 1024);
        assert_eq!(
            output.stdout, expected,
            "full16-bit Toom outputs including guard bits"
        );
    }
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
