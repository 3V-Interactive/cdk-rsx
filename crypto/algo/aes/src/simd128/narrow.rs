//! One/two/four-block byte-vector AES. Eight blocks keep the bitslice kernel.
//!
//! The table-free-address S-box follows OpenSSL's maintained vpaes core:
//! register-only 16-byte permutations implement the GF(16) inversion and
//! linear maps. Native emulation scans fixed public table positions. Wasm
//! constant-time use requires a runtime that lowers swizzle to hardware SIMD
//! register instructions; a software fallback may index memory with secrets.
//! No host detection is performed. The caller selects this opt-in contract.
//! Its omitted affine 0x63 is already absorbed in encryption round keys.
//!
//! Adapted from crypto/aes/asm/vpaes-x86_64.pl, OpenSSL commit
//! 474f0e27bc6b23bbc3ae18543ede9315adfddf1a (openssl-3.4.3).
//! Copyright 2011-2024 The OpenSSL Project Authors. Apache-2.0.
//! Original constant-time core: Mike Hamburg, Stanford University, 2009,
//! public domain. See vendor/vpaes/LICENSE-APACHE2 and UPSTREAM.json.

use super::{KeySource, V};
use zeroize::Zeroizing;

include!("narrow_tables.rs");

// All table bytes are public. They do not need secret-owner wiping.
struct Tables {
    mask: V,
    inv: V,
    inva: V,
    input_low: V,
    input_high: V,
    output_u: V,
    output_t: V,
}
impl Tables {
    #[inline(always)]
    fn new() -> Self {
        Self {
            mask: V::splat(0x0f),
            inv: V::load(&INV_LO),
            inva: V::load(&INV_HI),
            input_low: V::load(&IPT_LO),
            input_high: V::load(&IPT_HI),
            output_u: V::load(&SBO_LO),
            output_t: V::load(&SBO_HI),
        }
    }
}

#[inline(always)]
pub(super) fn zero_round_key(round: usize) -> V {
    V::load(&ZERO_KEYS[round])
}

#[inline]
pub(super) fn encrypt<const N: usize>(
    keys: &impl KeySource,
    input: &[[u8; 16]; N],
    output: &mut [[u8; 16]; N],
) {
    let state = encrypt_state(keys, input);
    for i in 0..N { state[i].store(&mut output[i]); }
}

#[inline]
pub(super) fn encrypt_in_place<const N: usize>(keys: &impl KeySource, blocks: &mut [[u8; 16]; N]) {
    let state = encrypt_state(keys, blocks);
    for i in 0..N { state[i].store(&mut blocks[i]); }
}

// Only the fixed public block/two/four methods instantiate this helper. State and
// the one reusable key scratch owner wipe on return/unwind. Scalar vector
// temporaries retain the same compiler-copy/register erasure limitation as
// the selected bitslice kernel; caller-owned bytes are never erased here.
#[inline]
fn encrypt_state<const N: usize>(keys: &impl KeySource, input: &[[u8; 16]; N]) -> Zeroizing<[V; N]> {
    let tables = Tables::new();
    let mut state = Zeroizing::new(core::array::from_fn(|i| V::load(&input[i])));
    let mut round_key = Zeroizing::new(keys.narrow_round_key(0));
    for value in &mut *state { *value = *value ^ *round_key; }
    for round in 1..10 {
        *round_key = keys.narrow_round_key(round);
        for value in &mut *state {
            let substituted = sub_bytes(*value, &tables).shift_rows_1();
            let rotated = substituted.rotate_1_0();
            let sum = substituted ^ rotated;
            *value = rotated ^ sum.rotate_2_0() ^ sum.xtime() ^ *round_key;
        }
    }
    *round_key = keys.narrow_round_key(10);
    for value in &mut *state {
        *value = sub_bytes(*value, &tables).shift_rows_1() ^ *round_key;
    }
    state
}

// Exact vpaes input map, inversion core and final output map. The table's
// 0x80..0x8f zero sentinels make swizzle return zero, matching SSSE3 pshufb.
// Every other generated index is 0..15; Wasm's full-range swizzle semantics
// therefore agree with the pinned core for every possible input byte.
#[inline(always)]
fn sub_bytes(value: V, t: &Tables) -> V {
    let low = value & t.mask;
    let high = (value >> 4) & t.mask;
    let mapped = t.input_low.swizzle(low) ^ t.input_high.swizzle(high);
    let i = (mapped >> 4) & t.mask;
    let k = mapped & t.mask;
    let j = i ^ k;
    let ak = t.inva.swizzle(k);
    let iak = t.inv.swizzle(i) ^ ak;
    let jak = t.inv.swizzle(j) ^ ak;
    let io = t.inv.swizzle(iak) ^ j;
    let jo = t.inv.swizzle(jak) ^ i;
    t.output_u.swizzle(io) ^ t.output_t.swizzle(jo)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn multiply(mut a: u8, mut b: u8) -> u8 {
        let mut product = 0;
        for _ in 0..8 {
            product ^= a & 0u8.wrapping_sub(b & 1);
            a = (a << 1) ^ (0u8.wrapping_sub(a >> 7) & 0x1b);
            b >>= 1;
        }
        product
    }
    fn oracle_sbox(input: u8) -> u8 {
        let mut result = 1;
        let mut power = input;
        for bit in 0..8 {
            if (254u8 >> bit) & 1 != 0 { result = multiply(result, power); }
            power = multiply(power, power);
        }
        result ^ result.rotate_left(1) ^ result.rotate_left(2)
            ^ result.rotate_left(3) ^ result.rotate_left(4) ^ 0x63
    }

    #[test]
    fn every_sbox_input_matches_polynomial_inversion() {
        let tables = Tables::new();
        for base in (0..256).step_by(16) {
            let input = core::array::from_fn(|i| (base + i) as u8);
            let mut output = [0u8; 16];
            (sub_bytes(V::load(&input), &tables) ^ V::splat(0x63)).store(&mut output);
            assert_eq!(output, input.map(oracle_sbox));
        }
    }

    #[test]
    fn every_swizzle_index_matches_wasm_zero_semantics() {
        let table = core::array::from_fn(|i| (i as u8).wrapping_mul(17));
        let vector = V::load(&table);
        for index in 0..=255u8 {
            let mut actual = [0u8; 16];
            vector.swizzle(V::splat(index)).store(&mut actual);
            assert_eq!(actual, [if index < 16 { table[index as usize] } else { 0 }; 16]);
        }
    }
}
