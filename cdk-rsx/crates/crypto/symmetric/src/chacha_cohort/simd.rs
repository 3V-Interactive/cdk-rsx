//! Four independent ChaCha records in SIMD lanes, including block zero.
use super::{ChaChaCohortBackend, ChaChaOpenRecord, poly2};
use crate::Error;
#[cfg(target_arch = "wasm32")]
use core::arch::wasm32::*;
#[cfg(target_arch = "wasm64")]
use core::arch::wasm64::*;
use subtle::ConstantTimeEq;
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
    ($a:ident,$b:ident,$c:ident,$d:ident) => {{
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
fn wipe<const N: usize>(v: &mut [v128; N]) {
    unsafe {
        core::slice::from_raw_parts_mut(v.as_mut_ptr().cast::<u8>(), N * 16).zeroize();
    }
}
struct Lanes4 {
    initial: [v128; 16],
}
impl Lanes4 {
    #[target_feature(enable = "simd128")]
    fn new(keys: [&[u8; 32]; 4], shared: Option<&[u32; 8]>, nonces: [&[u8; 12]; 4]) -> Self {
        let key_vectors = if let Some(words) = shared {
            [
                u32x4_splat(words[0]),
                u32x4_splat(words[1]),
                u32x4_splat(words[2]),
                u32x4_splat(words[3]),
                u32x4_splat(words[4]),
                u32x4_splat(words[5]),
                u32x4_splat(words[6]),
                u32x4_splat(words[7]),
            ]
        } else {
            let low = unsafe {
                transpose(
                    v128_load(keys[0].as_ptr().cast()),
                    v128_load(keys[1].as_ptr().cast()),
                    v128_load(keys[2].as_ptr().cast()),
                    v128_load(keys[3].as_ptr().cast()),
                )
            };
            let high = unsafe {
                transpose(
                    v128_load(keys[0].as_ptr().add(16).cast()),
                    v128_load(keys[1].as_ptr().add(16).cast()),
                    v128_load(keys[2].as_ptr().add(16).cast()),
                    v128_load(keys[3].as_ptr().add(16).cast()),
                )
            };
            [
                low[0], low[1], low[2], low[3], high[0], high[1], high[2], high[3],
            ]
        };
        let n = |r: usize, w: usize| {
            u32::from_le_bytes(nonces[r][w * 4..w * 4 + 4].try_into().expect("nonce"))
        };
        Self {
            initial: [
                u32x4_splat(0x61707865),
                u32x4_splat(0x3320646e),
                u32x4_splat(0x79622d32),
                u32x4_splat(0x6b206574),
                key_vectors[0],
                key_vectors[1],
                key_vectors[2],
                key_vectors[3],
                key_vectors[4],
                key_vectors[5],
                key_vectors[6],
                key_vectors[7],
                u32x4_splat(0),
                u32x4(n(0, 0), n(1, 0), n(2, 0), n(3, 0)),
                u32x4(n(0, 1), n(1, 1), n(2, 1), n(3, 1)),
                u32x4(n(0, 2), n(1, 2), n(2, 2), n(3, 2)),
            ],
        }
    }
    #[inline]
    #[target_feature(enable = "simd128")]
    fn block(&self, counter: u32) -> [v128; 16] {
        let mut x0 = self.initial[0];
        let mut x1 = self.initial[1];
        let mut x2 = self.initial[2];
        let mut x3 = self.initial[3];
        let mut x4 = self.initial[4];
        let mut x5 = self.initial[5];
        let mut x6 = self.initial[6];
        let mut x7 = self.initial[7];
        let mut x8 = self.initial[8];
        let mut x9 = self.initial[9];
        let mut x10 = self.initial[10];
        let mut x11 = self.initial[11];
        let mut x12 = u32x4_splat(counter);
        let mut x13 = self.initial[13];
        let mut x14 = self.initial[14];
        let mut x15 = self.initial[15];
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
        [
            u32x4_add(x0, self.initial[0]),
            u32x4_add(x1, self.initial[1]),
            u32x4_add(x2, self.initial[2]),
            u32x4_add(x3, self.initial[3]),
            u32x4_add(x4, self.initial[4]),
            u32x4_add(x5, self.initial[5]),
            u32x4_add(x6, self.initial[6]),
            u32x4_add(x7, self.initial[7]),
            u32x4_add(x8, self.initial[8]),
            u32x4_add(x9, self.initial[9]),
            u32x4_add(x10, self.initial[10]),
            u32x4_add(x11, self.initial[11]),
            u32x4_add(x12, u32x4_splat(counter)),
            u32x4_add(x13, self.initial[13]),
            u32x4_add(x14, self.initial[14]),
            u32x4_add(x15, self.initial[15]),
        ]
    }
    #[target_feature(enable = "simd128")]
    fn poly_keys(&self) -> [[u8; 32]; 4] {
        let mut output = [[0; 32]; 4];
        let mut state = self.block(0);
        for row in 0..2 {
            let vectors = transpose(
                state[row * 4],
                state[row * 4 + 1],
                state[row * 4 + 2],
                state[row * 4 + 3],
            );
            for lane in 0..4 {
                unsafe {
                    v128_store(
                        output[lane].as_mut_ptr().add(row * 16).cast(),
                        vectors[lane],
                    );
                }
            }
        }
        wipe(&mut state);
        output
    }
    #[target_feature(enable = "simd128")]
    fn decrypt(&self, records: &mut [ChaChaOpenRecord<'_>], valid: [bool; 4]) {
        for lane in 0..4 {
            if !valid[lane] {
                records[lane].body.fill(0);
            }
        }
        if !valid.iter().any(|&v| v) {
            return;
        }
        let len = records[0].body.len();
        for index in 0..len.div_ceil(64) {
            let mut state = self.block(1 + index as u32);
            for row in 0..4 {
                let offset = index * 64 + row * 16;
                if offset >= len {
                    break;
                }
                let vectors = transpose(
                    state[row * 4],
                    state[row * 4 + 1],
                    state[row * 4 + 2],
                    state[row * 4 + 3],
                );
                let n = (len - offset).min(16);
                for lane in 0..4 {
                    if !valid[lane] {
                        continue;
                    }
                    let part = &mut records[lane].body[offset..offset + n];
                    if n == 16 {
                        unsafe {
                            let ptr = part.as_mut_ptr().cast();
                            v128_store(ptr, v128_xor(v128_load(ptr), vectors[lane]));
                        }
                    } else {
                        let mut bytes = [0; 16];
                        unsafe {
                            v128_store(bytes.as_mut_ptr().cast(), vectors[lane]);
                        }
                        for (out, key) in part.iter_mut().zip(bytes.iter()) {
                            *out ^= *key;
                        }
                        bytes.zeroize();
                    }
                }
            }
            wipe(&mut state);
        }
    }
}
impl Drop for Lanes4 {
    fn drop(&mut self) {
        wipe(&mut self.initial);
    }
}

#[target_feature(enable = "simd128")]
pub(super) unsafe fn open4(
    keys: [&[u8; 32]; 4],
    shared: Option<&[u32; 8]>,
    records: &mut [ChaChaOpenRecord<'_>],
    results: &mut [Result<(), Error>],
    backend: ChaChaCohortBackend,
) {
    let lanes = Lanes4::new(
        keys,
        shared,
        [
            records[0].nonce,
            records[1].nonce,
            records[2].nonce,
            records[3].nonce,
        ],
    );
    let mut poly_keys = lanes.poly_keys();
    let mut tags = [[0; 16]; 4];
    if backend == ChaChaCohortBackend::Simd4Poly2 {
        for pair in 0..2 {
            let i = pair * 2;
            let pair_keys: &[[u8; 32]; 2] = poly_keys[i..i + 2].try_into().expect("pair");
            let t = poly2::tags(
                pair_keys,
                [records[i].aad, records[i + 1].aad],
                [records[i].body, records[i + 1].body],
            );
            tags[i] = t[0];
            tags[i + 1] = t[1];
        }
    } else {
        for i in 0..4 {
            tags[i] = crate::Poly1305WideKey::new(&poly_keys[i])
                .aead_tag(records[i].aad, records[i].body);
        }
    }
    poly_keys.zeroize();
    let valid = core::array::from_fn(|i| bool::from(tags[i].ct_eq(records[i].tag)));
    for i in 0..4 {
        results[i] = if valid[i] {
            Ok(())
        } else {
            Err(Error::Authentication)
        };
    }
    lanes.decrypt(records, valid);
}
