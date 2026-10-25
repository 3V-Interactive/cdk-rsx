// Standard ChaCha20 rounds in SIMD lanes; local implementation of RFC 8439.
// This does not alter the scalar default. Only the named candidates call it.
#[cfg(target_arch = "wasm32")]
use core::arch::wasm32::*;
#[cfg(target_arch = "wasm64")]
use core::arch::wasm64::*;
use zeroize::Zeroize;

#[inline]
#[target_feature(enable = "simd128")]
fn rot16(v: v128) -> v128 {
    i8x16_shuffle::<2, 3, 0, 1, 6, 7, 4, 5, 10, 11, 8, 9, 14, 15, 12, 13>(v, v)
}
#[inline]
#[target_feature(enable = "simd128")]
fn rot8(v: v128) -> v128 {
    i8x16_shuffle::<3, 0, 1, 2, 7, 4, 5, 6, 11, 8, 9, 10, 15, 12, 13, 14>(v, v)
}
macro_rules! quarter {
    ($a:ident, $b:ident, $c:ident, $d:ident) => {{
        $a = u32x4_add($a, $b);
        $d = rot16(v128_xor($d, $a));
        $c = u32x4_add($c, $d);
        $b = v128_xor($b, $c);
        $b = v128_or(u32x4_shl($b, 12), u32x4_shr($b, 20));
        $a = u32x4_add($a, $b);
        $d = rot8(v128_xor($d, $a));
        $c = u32x4_add($c, $d);
        $b = v128_xor($b, $c);
        $b = v128_or(u32x4_shl($b, 7), u32x4_shr($b, 25));
    }};
}

#[inline]
#[target_feature(enable = "simd128")]
fn rounds1(mut a: v128, mut b: v128, mut c: v128, mut d: v128) -> [v128; 4] {
    for _ in 0..10 {
        quarter!(a, b, c, d);
        b = i32x4_shuffle::<1, 2, 3, 0>(b, b);
        c = i32x4_shuffle::<2, 3, 0, 1>(c, c);
        d = i32x4_shuffle::<3, 0, 1, 2>(d, d);
        quarter!(a, b, c, d);
        b = i32x4_shuffle::<3, 0, 1, 2>(b, b);
        c = i32x4_shuffle::<2, 3, 0, 1>(c, c);
        d = i32x4_shuffle::<1, 2, 3, 0>(d, d);
    }
    [a, b, c, d]
}

#[inline]
fn wipe<const N: usize>(state: &mut [v128; N]) {
    // v128 has an all-bit-patterns-valid 16-byte representation. As with the
    // scalar backend, erase addressable state; register copies are not promised.
    unsafe {
        core::slice::from_raw_parts_mut(state.as_mut_ptr().cast::<u8>(), N * 16).zeroize();
    }
}

#[target_feature(enable = "simd128")]
pub(super) unsafe fn hchacha(key: &[u32; 8], nonce: &[u8; 16]) -> [u8; 32] {
    let a = u32x4(0x61707865, 0x3320646e, 0x79622d32, 0x6b206574);
    let b = unsafe { v128_load(key.as_ptr().cast()) };
    let c = unsafe { v128_load(key.as_ptr().add(4).cast()) };
    let d = unsafe { v128_load(nonce.as_ptr().cast()) };
    let mut state = rounds1(a, b, c, d);
    let mut output = [0; 32];
    unsafe {
        v128_store(output.as_mut_ptr().cast(), state[0]);
        v128_store(output.as_mut_ptr().add(16).cast(), state[3]);
    }
    wipe(&mut state);
    output
}

#[target_feature(enable = "simd128")]
pub(super) unsafe fn xor(
    key: &[u32; 8],
    nonce: &[u8; 12],
    mut counter: u32,
    body: &mut [u8],
    four: bool,
) {
    let a = u32x4(0x61707865, 0x3320646e, 0x79622d32, 0x6b206574);
    let b = unsafe { v128_load(key.as_ptr().cast()) };
    let c = unsafe { v128_load(key.as_ptr().add(4).cast()) };
    let n0 = u32::from_le_bytes(nonce[..4].try_into().expect("nonce"));
    let n1 = u32::from_le_bytes(nonce[4..8].try_into().expect("nonce"));
    let n2 = u32::from_le_bytes(nonce[8..].try_into().expect("nonce"));
    let mut offset = 0;
    if four {
        while body.len() - offset >= 256 {
            unsafe { xor4(key, [n0, n1, n2], counter, &mut body[offset..offset + 256]) };
            counter = counter.wrapping_add(4);
            offset += 256;
        }
    }
    for part in body[offset..].chunks_mut(64) {
        let d = u32x4(counter, n0, n1, n2);
        let mut state = rounds1(a, b, c, d);
        state[0] = u32x4_add(state[0], a);
        state[1] = u32x4_add(state[1], b);
        state[2] = u32x4_add(state[2], c);
        state[3] = u32x4_add(state[3], d);
        let complete = part.len() / 16;
        for (i, vector) in state[..complete].iter().enumerate() {
            unsafe {
                let ptr = part.as_mut_ptr().add(i * 16);
                v128_store(ptr.cast(), v128_xor(v128_load(ptr.cast()), *vector));
            }
        }
        if part.len() % 16 != 0 {
            let mut tail = [0; 16];
            unsafe { v128_store(tail.as_mut_ptr().cast(), state[complete]) };
            for (byte, key) in part[complete * 16..].iter_mut().zip(tail.iter()) {
                *byte ^= *key;
            }
            tail.zeroize();
        }
        wipe(&mut state);
        counter = counter.wrapping_add(1);
    }
}

#[inline]
#[target_feature(enable = "simd128")]
fn transpose(a: v128, b: v128, c: v128, d: v128) -> [v128; 4] {
    let ab0 = i32x4_shuffle::<0, 4, 1, 5>(a, b);
    let ab1 = i32x4_shuffle::<2, 6, 3, 7>(a, b);
    let cd0 = i32x4_shuffle::<0, 4, 1, 5>(c, d);
    let cd1 = i32x4_shuffle::<2, 6, 3, 7>(c, d);
    [
        i32x4_shuffle::<0, 1, 4, 5>(ab0, cd0),
        i32x4_shuffle::<2, 3, 6, 7>(ab0, cd0),
        i32x4_shuffle::<0, 1, 4, 5>(ab1, cd1),
        i32x4_shuffle::<2, 3, 6, 7>(ab1, cd1),
    ]
}

#[target_feature(enable = "simd128")]
unsafe fn xor4(key: &[u32; 8], nonce: [u32; 3], counter: u32, body: &mut [u8]) {
    let mut x0 = u32x4_splat(0x61707865);
    let mut x1 = u32x4_splat(0x3320646e);
    let mut x2 = u32x4_splat(0x79622d32);
    let mut x3 = u32x4_splat(0x6b206574);
    let mut x4 = u32x4_splat(key[0]);
    let mut x5 = u32x4_splat(key[1]);
    let mut x6 = u32x4_splat(key[2]);
    let mut x7 = u32x4_splat(key[3]);
    let mut x8 = u32x4_splat(key[4]);
    let mut x9 = u32x4_splat(key[5]);
    let mut x10 = u32x4_splat(key[6]);
    let mut x11 = u32x4_splat(key[7]);
    let mut x12 = u32x4(
        counter,
        counter.wrapping_add(1),
        counter.wrapping_add(2),
        counter.wrapping_add(3),
    );
    let mut x13 = u32x4_splat(nonce[0]);
    let mut x14 = u32x4_splat(nonce[1]);
    let mut x15 = u32x4_splat(nonce[2]);
    for _ in 0..10 {
        quarter!(x0, x4, x8, x12);
        quarter!(x1, x5, x9, x13);
        quarter!(x2, x6, x10, x14);
        quarter!(x3, x7, x11, x15);
        quarter!(x0, x5, x10, x15);
        quarter!(x1, x6, x11, x12);
        quarter!(x2, x7, x8, x13);
        quarter!(x3, x4, x9, x14);
    }
    x0 = u32x4_add(x0, u32x4_splat(0x61707865));
    x1 = u32x4_add(x1, u32x4_splat(0x3320646e));
    x2 = u32x4_add(x2, u32x4_splat(0x79622d32));
    x3 = u32x4_add(x3, u32x4_splat(0x6b206574));
    x4 = u32x4_add(x4, u32x4_splat(key[0]));
    x5 = u32x4_add(x5, u32x4_splat(key[1]));
    x6 = u32x4_add(x6, u32x4_splat(key[2]));
    x7 = u32x4_add(x7, u32x4_splat(key[3]));
    x8 = u32x4_add(x8, u32x4_splat(key[4]));
    x9 = u32x4_add(x9, u32x4_splat(key[5]));
    x10 = u32x4_add(x10, u32x4_splat(key[6]));
    x11 = u32x4_add(x11, u32x4_splat(key[7]));
    x12 = u32x4_add(
        x12,
        u32x4(
            counter,
            counter.wrapping_add(1),
            counter.wrapping_add(2),
            counter.wrapping_add(3),
        ),
    );
    x13 = u32x4_add(x13, u32x4_splat(nonce[0]));
    x14 = u32x4_add(x14, u32x4_splat(nonce[1]));
    x15 = u32x4_add(x15, u32x4_splat(nonce[2]));
    let mut state = [
        transpose(x0, x1, x2, x3),
        transpose(x4, x5, x6, x7),
        transpose(x8, x9, x10, x11),
        transpose(x12, x13, x14, x15),
    ];
    for (row, vectors) in state.iter().enumerate() {
        for (block, vector) in vectors.iter().enumerate() {
            unsafe {
                let ptr = body.as_mut_ptr().add(block * 64 + row * 16);
                v128_store(ptr.cast(), v128_xor(v128_load(ptr.cast()), *vector));
            }
        }
    }
    for vectors in &mut state {
        wipe(vectors);
    }
}
