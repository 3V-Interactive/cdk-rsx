//! Two independent standard 26-bit Poly1305 accumulators.
//! The scalar-vector form runs the same arithmetic in native differential tests.
//! No limb is shared between messages; SIMD lanes never carry into one another.
#[cfg(target_arch = "wasm32")]
use core::arch::wasm32::*;
#[cfg(target_arch = "wasm64")]
use core::arch::wasm64::*;
use zeroize::Zeroize;
#[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
type V = v128;
#[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
type V = [u64; 2];
// Cached operands for exact 32x32->64 products. The two independent operands
// occupy the low two 32-bit lanes, rather than the low halves of 64-bit lanes.
#[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
type Packed = v128;
#[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
type Packed = [u32; 4];
const MASK: u64 = (1 << 26) - 1;
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn add(a: V, b: V) -> V {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        u64x2_add(a, b)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        [a[0].wrapping_add(b[0]), a[1].wrapping_add(b[1])]
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn sub(a: V, b: V) -> V {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        u64x2_sub(a, b)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        [a[0].wrapping_sub(b[0]), a[1].wrapping_sub(b[1])]
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn mul(a: V, b: V) -> V {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        u64x2_mul(a, b)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        [a[0].wrapping_mul(b[0]), a[1].wrapping_mul(b[1])]
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn pack32(a: V) -> Packed {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        i32x4_shuffle::<0, 2, 0, 2>(a, a)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        // Tests exercise the same low 32-bit operand representation as Wasm.
        #[cfg(test)]
        assert!(a.iter().all(|&word| word <= u32::MAX as u64));
        [a[0] as u32, a[1] as u32, a[0] as u32, a[1] as u32]
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn mul32(a: Packed, b: Packed) -> V {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        u64x2_extmul_low_u32x4(a, b)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        [a[0] as u64 * b[0] as u64, a[1] as u64 * b[1] as u64]
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn and(a: V, b: V) -> V {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        v128_and(a, b)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        [a[0] & b[0], a[1] & b[1]]
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn or(a: V, b: V) -> V {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        v128_or(a, b)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        [a[0] | b[0], a[1] | b[1]]
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn xor(a: V, b: V) -> V {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        v128_xor(a, b)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        [a[0] ^ b[0], a[1] ^ b[1]]
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn shl<const N: u32>(a: V) -> V {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        u64x2_shl(a, N)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        [a[0] << N, a[1] << N]
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn shr<const N: u32>(a: V) -> V {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        u64x2_shr(a, N)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        [a[0] >> N, a[1] >> N]
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn splat(v: u64) -> V {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        u64x2_splat(v)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        [v; 2]
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn words(a: &[u8; 16], b: &[u8; 16]) -> [V; 4] {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    unsafe {
        let a = v128_load(a.as_ptr().cast());
        let b = v128_load(b.as_ptr().cast());
        let lo = i32x4_shuffle::<0, 4, 1, 5>(a, b);
        let hi = i32x4_shuffle::<2, 6, 3, 7>(a, b);
        [
            u64x2_extend_low_u32x4(lo),
            u64x2_extend_high_u32x4(lo),
            u64x2_extend_low_u32x4(hi),
            u64x2_extend_high_u32x4(hi),
        ]
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        core::array::from_fn(|i| {
            [
                u32::from_le_bytes(a[i * 4..i * 4 + 4].try_into().expect("word")) as u64,
                u32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().expect("word")) as u64,
            ]
        })
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn store(words: [V; 4]) -> [[u8; 16]; 2] {
    let mut output = [[0; 16]; 2];
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    unsafe {
        let ab = i32x4_shuffle::<0, 4, 2, 6>(words[0], words[1]);
        let cd = i32x4_shuffle::<0, 4, 2, 6>(words[2], words[3]);
        v128_store(
            output[0].as_mut_ptr().cast(),
            i32x4_shuffle::<0, 1, 4, 5>(ab, cd),
        );
        v128_store(
            output[1].as_mut_ptr().cast(),
            i32x4_shuffle::<2, 3, 6, 7>(ab, cd),
        );
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        for lane in 0..2 {
            for i in 0..4 {
                output[lane][i * 4..i * 4 + 4]
                    .copy_from_slice(&(words[i][lane] as u32).to_le_bytes());
            }
        }
    }
    output
}

struct Poly2 {
    r: [Packed; 5],
    s: [Packed; 4],
    h: [V; 5],
    pad: [V; 4],
}
impl Poly2 {
    #[inline]
    #[cfg_attr(
        any(target_arch = "wasm32", target_arch = "wasm64"),
        target_feature(enable = "simd128")
    )]
    fn new(keys: &[[u8; 32]; 2]) -> Self {
        let [w0, w1, w2, w3] = words(
            keys[0][..16].try_into().expect("key"),
            keys[1][..16].try_into().expect("key"),
        );
        let r = [
            and(w0, splat(0x3ff_ffff)),
            and(or(shr::<26>(w0), shl::<6>(w1)), splat(0x3ff_ff03)),
            and(or(shr::<20>(w1), shl::<12>(w2)), splat(0x3ff_c0ff)),
            and(or(shr::<14>(w2), shl::<18>(w3)), splat(0x3f0_3fff)),
            and(shr::<8>(w3), splat(0x00f_ffff)),
        ];
        Self {
            s: [
                pack32(mul(r[1], splat(5))),
                pack32(mul(r[2], splat(5))),
                pack32(mul(r[3], splat(5))),
                pack32(mul(r[4], splat(5))),
            ],
            r: r.map(|value| pack32(value)),
            h: [splat(0); 5],
            pad: words(
                keys[0][16..].try_into().expect("pad"),
                keys[1][16..].try_into().expect("pad"),
            ),
        }
    }
    #[inline]
    #[cfg_attr(
        any(target_arch = "wasm32", target_arch = "wasm64"),
        target_feature(enable = "simd128")
    )]
    fn block(&mut self, a: &[u8; 16], b: &[u8; 16]) {
        let [w0, w1, w2, w3] = words(a, b);
        let h0 = pack32(add(self.h[0], and(w0, splat(MASK))));
        let h1 = pack32(add(
            self.h[1],
            and(or(shr::<26>(w0), shl::<6>(w1)), splat(MASK)),
        ));
        let h2 = pack32(add(
            self.h[2],
            and(or(shr::<20>(w1), shl::<12>(w2)), splat(MASK)),
        ));
        let h3 = pack32(add(
            self.h[3],
            and(or(shr::<14>(w2), shl::<18>(w3)), splat(MASK)),
        ));
        let h4 = pack32(add(self.h[4], or(shr::<8>(w3), splat(1 << 24))));
        let [r0, r1, r2, r3, r4] = self.r;
        let [s1, s2, s3, s4] = self.s;
        // Inductive invariant: h0,h2,h3,h4 < 2^26; h1 < 2^26+2^12.
        // After adding a block all limbs < 2^28. r < 2^26, 5*r < 2^29.
        // Five products total < 2^60; propagated carries keep each d < 2^61.
        // Final d4>>26 < 2^35, so folded h0 < 2^38 and h1 regains the
        // invariant. Thus h/r/s fit 32-bit operands, packed once per block/key;
        // mul32 produces the same exact 64-bit product in each message lane.
        // The carry fold below remains a full-width multiply: d4>>26 can
        // exceed 32 bits. Every multiplication/addition fits an unsigned 64-bit
        // lane without modular overflow. Only final conditional subtraction
        // intentionally wraps. SIMD carries are entirely lane-local.
        let d0 = add(
            add(
                add(add(mul32(h0, r0), mul32(h1, s4)), mul32(h2, s3)),
                mul32(h3, s2),
            ),
            mul32(h4, s1),
        );
        let d1 = add(
            add(
                add(
                    add(add(mul32(h0, r1), mul32(h1, r0)), mul32(h2, s4)),
                    mul32(h3, s3),
                ),
                mul32(h4, s2),
            ),
            shr::<26>(d0),
        );
        let d2 = add(
            add(
                add(
                    add(add(mul32(h0, r2), mul32(h1, r1)), mul32(h2, r0)),
                    mul32(h3, s4),
                ),
                mul32(h4, s3),
            ),
            shr::<26>(d1),
        );
        let d3 = add(
            add(
                add(
                    add(add(mul32(h0, r3), mul32(h1, r2)), mul32(h2, r1)),
                    mul32(h3, r0),
                ),
                mul32(h4, s4),
            ),
            shr::<26>(d2),
        );
        let d4 = add(
            add(
                add(
                    add(add(mul32(h0, r4), mul32(h1, r3)), mul32(h2, r2)),
                    mul32(h3, r1),
                ),
                mul32(h4, r0),
            ),
            shr::<26>(d3),
        );
        let folded = add(and(d0, splat(MASK)), mul(shr::<26>(d4), splat(5)));
        self.h = [
            and(folded, splat(MASK)),
            add(and(d1, splat(MASK)), shr::<26>(folded)),
            and(d2, splat(MASK)),
            and(d3, splat(MASK)),
            and(d4, splat(MASK)),
        ];
    }
    #[inline]
    #[cfg_attr(
        any(target_arch = "wasm32", target_arch = "wasm64"),
        target_feature(enable = "simd128")
    )]
    fn padded(&mut self, data: [&[u8]; 2]) {
        let n = data[0].len() / 16;
        for i in 0..n {
            self.block(
                data[0][i * 16..i * 16 + 16].try_into().expect("block"),
                data[1][i * 16..i * 16 + 16].try_into().expect("block"),
            );
        }
        if data[0].len() % 16 != 0 {
            let mut blocks = [[0; 16]; 2];
            for lane in 0..2 {
                let tail = &data[lane][n * 16..];
                blocks[lane][..tail.len()].copy_from_slice(tail);
            }
            self.block(&blocks[0], &blocks[1]);
            blocks.zeroize();
        }
    }
    #[inline]
    #[cfg_attr(
        any(target_arch = "wasm32", target_arch = "wasm64"),
        target_feature(enable = "simd128")
    )]
    fn finish(&self) -> [[u8; 16]; 2] {
        let [mut h0, mut h1, mut h2, mut h3, mut h4] = self.h;
        h2 = add(h2, shr::<26>(h1));
        h1 = and(h1, splat(MASK));
        h3 = add(h3, shr::<26>(h2));
        h2 = and(h2, splat(MASK));
        h4 = add(h4, shr::<26>(h3));
        h3 = and(h3, splat(MASK));
        h0 = add(h0, mul(shr::<26>(h4), splat(5)));
        h4 = and(h4, splat(MASK));
        h1 = add(h1, shr::<26>(h0));
        h0 = and(h0, splat(MASK));
        let g0 = add(h0, splat(5));
        let g1 = add(h1, shr::<26>(g0));
        let g2 = add(h2, shr::<26>(g1));
        let g3 = add(h3, shr::<26>(g2));
        let g4 = sub(add(h4, shr::<26>(g3)), splat(1 << 26));
        let mask = sub(shr::<63>(g4), splat(1));
        let keep = xor(mask, splat(u64::MAX));
        h0 = or(and(h0, keep), and(and(g0, splat(MASK)), mask));
        h1 = or(and(h1, keep), and(and(g1, splat(MASK)), mask));
        h2 = or(and(h2, keep), and(and(g2, splat(MASK)), mask));
        h3 = or(and(h3, keep), and(and(g3, splat(MASK)), mask));
        h4 = or(and(h4, keep), and(g4, mask));
        let words = [
            and(or(h0, shl::<26>(h1)), splat(u32::MAX as u64)),
            and(or(shr::<6>(h1), shl::<20>(h2)), splat(u32::MAX as u64)),
            and(or(shr::<12>(h2), shl::<14>(h3)), splat(u32::MAX as u64)),
            and(or(shr::<18>(h3), shl::<8>(h4)), splat(u32::MAX as u64)),
        ];
        let mut carry = splat(0);
        let mut result = [splat(0); 4];
        for i in 0..4 {
            let f = add(add(words[i], self.pad[i]), carry);
            result[i] = and(f, splat(u32::MAX as u64));
            carry = shr::<32>(f);
        }
        store(result)
    }
}
impl Drop for Poly2 {
    fn drop(&mut self) {
        // Both packed and expanded forms have an all-bit-pattern-valid
        // 16-byte representation. Erase every cached operand and accumulator.
        // Erase addressable state; no claim about compiler register temporaries.
        for array in [&mut self.r[..], &mut self.s[..]] {
            unsafe {
                core::slice::from_raw_parts_mut(array.as_mut_ptr().cast::<u8>(), array.len() * 16)
                    .zeroize();
            }
        }
        for array in [&mut self.h[..], &mut self.pad[..]] {
            unsafe {
                core::slice::from_raw_parts_mut(array.as_mut_ptr().cast::<u8>(), array.len() * 16)
                    .zeroize();
            }
        }
    }
}
#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
pub(super) fn tags(keys: &[[u8; 32]; 2], aad: [&[u8]; 2], bodies: [&[u8]; 2]) -> [[u8; 16]; 2] {
    if aad[0].len() != aad[1].len() || bodies[0].len() != bodies[1].len() {
        return core::array::from_fn(|i| {
            crate::Poly1305WideKey::new(&keys[i]).aead_tag(aad[i], bodies[i])
        });
    }
    let mut state = Poly2::new(keys);
    state.padded(aad);
    state.padded(bodies);
    let mut lengths = [[0; 16]; 2];
    for lane in 0..2 {
        lengths[lane][..8].copy_from_slice(&(aad[lane].len() as u64).to_le_bytes());
        lengths[lane][8..].copy_from_slice(&(bodies[lane].len() as u64).to_le_bytes());
    }
    state.block(&lengths[0], &lengths[1]);
    state.finish()
}

#[cfg(all(test, not(any(target_arch = "wasm32", target_arch = "wasm64"))))]
mod tests {
    use super::*;

    #[test]
    fn exact_unsigned_products_preserve_both_lanes_and_high_halves() {
        for a in [0, 1, (1 << 26) - 1, (1 << 29) - 1, u32::MAX as u64] {
            for b in [0, 5, (1 << 28) - 1, 1 << 31, u32::MAX as u64] {
                let left = [a, b];
                let right = [b, a ^ 0x3871_5209];
                assert_eq!(
                    mul32(pack32(left), pack32(right)),
                    [left[0] * right[0], left[1] * right[1]]
                );
            }
        }
    }
}
