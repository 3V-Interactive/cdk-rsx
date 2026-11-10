//! AES-128 encryption using portable Wasm SIMD128 Boolean arithmetic.
//!
//! The default SIMD profile uses the qualified eight-plane Boolean kernel.
//! Optional `simd128-vpaes` selects vector-permutation AES for one/two/four blocks.
//! Its Wasm constant-time claim requires hardware register-swizzle lowering;
//! a runtime software fallback may use secret indices. Native emulation uses
//! a fixed public masked scan. Eight blocks retain the Boolean kernel.
//!
//! Wide calls retain the pinned RustCrypto 0.8.4 straight-line Boolean S-box.
//! Narrow calls adapt the maintained OpenSSL vpaes nibble-permutation S-box.
//! Both use exact FIPS 197 AES bytes and constant-time arithmetic. See the
//! source provenance and proof record before adopting this candidate.

mod sbox;
mod vector;
#[cfg(feature = "simd128-vpaes")]
mod narrow;

use sbox::sub_bytes;
use vector::V;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

type State = [V; 8];
type RoundKeys = [State; 11];

/// Exact implementation profile, distinct from the AES algorithm/byte format.
#[cfg(not(feature = "simd128-vpaes"))]
pub const PROFILE_ID: &str = "rustcrypto-aes128-simd128-byte-fixslice-v1";
#[cfg(feature = "simd128-vpaes")]
pub const PROFILE_ID: &str = "openssl-vpaes-rustcrypto-aes128-simd128-hybrid-v1";
/// Number of independent AES blocks held by the Boolean vector kernel.
pub const PARALLEL_BLOCKS: usize = 8;

/// A general secret-key AES-128 owner with a cached expanded schedule.
///
/// The 1,408-byte expanded schedule and named secret scratch are wiped on drop.
/// This is best effort: compiler temporaries and registers may retain copies.
/// This owner implements neither Clone, Debug nor serialization traits.
pub struct Aes128 {
    round_keys: RoundKeys,
}

/// A zero-sized AES-128 owner for the fixed public all-zero key.
///
/// Wide calls share a 1,408-byte immutable preexpanded schedule. Optional
/// narrow calls share separate 176-byte round bytes. The owner remains ZST.
/// Construction performs no key expansion, allocation, copy or secret wipe.
/// Named plaintext/ciphertext scratch is still wiped by the shared kernel.
pub struct ZeroKeyAes128;

impl ZeroKeyAes128 {
    pub const fn new() -> Self { Self }
}
impl Default for ZeroKeyAes128 {
    fn default() -> Self { Self::new() }
}

trait KeySource {
    fn add_to(&self, state: &mut State, round: usize);
    #[cfg(feature = "simd128-vpaes")]
    fn narrow_round_key(&self, round: usize) -> V;
}
impl KeySource for Aes128 {
    #[inline(always)]
    fn add_to(&self, state: &mut State, round: usize) {
        for bit in 0..8 { state[bit] = state[bit] ^ self.round_keys[round][bit]; }
    }
    #[cfg(feature = "simd128-vpaes")]
    #[inline(always)]
    fn narrow_round_key(&self, round: usize) -> V {
        // Every plane byte is 0x00 or 0xff for a replicated AES key.
        // Recombine its fixed bit and undo the public fixsliced row layout.
        let mut key = V::default();
        for bit in 0..8 {
            key = key ^ (self.round_keys[round][bit] & V::splat(1 << bit));
        }
        match if round == 10 { 0 } else { round % 4 } {
            0 => key,
            1 => key.shift_rows_1(),
            2 => key.final_rows(),
            3 => key.shift_rows_3(),
            _ => unreachable!(),
        }
    }
}
impl KeySource for ZeroKeyAes128 {
    #[inline(always)]
    fn add_to(&self, state: &mut State, round: usize) {
        for bit in 0..8 { state[bit] = state[bit] ^ V::load(&PUBLIC_ZERO_KEYS[round][bit]); }
    }
    #[cfg(feature = "simd128-vpaes")]
    #[inline(always)]
    fn narrow_round_key(&self, round: usize) -> V {
        narrow::zero_round_key(round)
    }
}

impl Aes128 {
    /// Expand a caller-owned AES-128 key with constant-time Boolean arithmetic.
    pub fn new(key: &[u8; 16]) -> Self {
        let mut words = Zeroizing::new([0u32; 44]);
        for i in 0..4 {
            words[i] = u32::from_le_bytes(key[i * 4..i * 4 + 4].try_into().unwrap());
        }
        let mut rcon = 1u8;
        for i in 4..44 {
            let mut temp = Zeroizing::new(words[i - 1]);
            if i % 4 == 0 {
                *temp = sub_word(temp.rotate_right(8)) ^ u32::from(rcon);
                rcon = (rcon << 1) ^ (0u8.wrapping_sub(rcon >> 7) & 0x1b);
            }
            words[i] = words[i - 4] ^ *temp;
        }
        let mut keys = Zeroizing::new([State::default(); 11]);
        for round in 0..11 {
            let mut raw = Zeroizing::new([0u8; 16]);
            for i in 0..4 {
                raw[i * 4..i * 4 + 4].copy_from_slice(&words[round * 4 + i].to_le_bytes());
            }
            let power = if round == 10 { 0 } else { (4 - round % 4) % 4 };
            for bit in 0..8 {
                let mut plane = Zeroizing::new([0u8; 16]);
                for j in 0..16 {
                    // P_round = ShiftRows^(-round); round 10 is ordinary.
                    let row = j % 4;
                    let column = (j / 4 + power * row) % 4;
                    let byte = raw[4 * column + row] ^ if round == 0 { 0 } else { 0x63 };
                    plane[j] = 0u8.wrapping_sub((byte >> bit) & 1);
                }
                keys[round][bit] = V::load(&plane);
            }
        }
        // Copying out of the guarded constructor result leaves its original
        // scratch owner to wipe; the returned owner's Drop wipes its schedule.
        Self { round_keys: *keys }
    }
}

macro_rules! encrypt_api {
    ($owner:ty) => {
        impl $owner {
            #[inline]
            pub fn encrypt_block(&self, input: &[u8; 16], output: &mut [u8; 16]) {
                #[cfg(feature = "simd128-vpaes")]
                narrow::encrypt(self, core::array::from_ref(input), core::array::from_mut(output));
                #[cfg(not(feature = "simd128-vpaes"))]
                {
                    let state = encrypt_state(self, core::array::from_ref(input));
                    output_from_state(&state, core::slice::from_mut(output));
                }
            }

            #[inline]
            pub fn encrypt_two(&self, input: &[[u8; 16]; 2], output: &mut [[u8; 16]; 2]) {
                self.encrypt_batch(input, output);
            }

            #[inline]
            pub fn encrypt_four(&self, input: &[[u8; 16]; 4], output: &mut [[u8; 16]; 4]) {
                self.encrypt_batch(input, output);
            }

            #[inline]
            pub fn encrypt_eight(&self, input: &[[u8; 16]; 8], output: &mut [[u8; 16]; 8]) {
                self.encrypt_batch(input, output);
            }

            #[inline]
            pub fn encrypt_block_in_place(&self, block: &mut [u8; 16]) {
                #[cfg(feature = "simd128-vpaes")]
                narrow::encrypt_in_place(self, core::array::from_mut(block));
                #[cfg(not(feature = "simd128-vpaes"))]
                {
                    let state = encrypt_state(self, core::array::from_ref(block));
                    output_from_state(&state, core::slice::from_mut(block));
                }
            }

            #[inline]
            pub fn encrypt_two_in_place(&self, blocks: &mut [[u8; 16]; 2]) {
                self.encrypt_batch_in_place(blocks);
            }

            #[inline]
            pub fn encrypt_four_in_place(&self, blocks: &mut [[u8; 16]; 4]) {
                self.encrypt_batch_in_place(blocks);
            }

            #[inline]
            pub fn encrypt_eight_in_place(&self, blocks: &mut [[u8; 16]; 8]) {
                self.encrypt_batch_in_place(blocks);
            }

            #[inline(always)]
            fn encrypt_batch<const N: usize>(&self, input: &[[u8; 16]; N], output: &mut [[u8; 16]; N]) {
                #[cfg(feature = "simd128-vpaes")]
                if N <= 4 {
                    narrow::encrypt(self, input, output);
                    return;
                }
                let state = encrypt_state(self, input);
                output_from_state(&state, output);
            }

            #[inline(always)]
            fn encrypt_batch_in_place<const N: usize>(&self, blocks: &mut [[u8; 16]; N]) {
                #[cfg(feature = "simd128-vpaes")]
                if N <= 4 {
                    narrow::encrypt_in_place(self, blocks);
                    return;
                }
                let state = encrypt_state(self, blocks);
                output_from_state(&state, blocks);
            }

        }
    };
}
encrypt_api!(Aes128);
encrypt_api!(ZeroKeyAes128);

// Only the fixed public APIs above call this helper (1, 2, 4 or 8 blocks).
#[inline]
fn encrypt_state<const N: usize>(keys: &impl KeySource, input: &[[u8; 16]; N]) -> Zeroizing<State> {
    let mut state = Zeroizing::new(core::array::from_fn(|i| {
        if i < N { V::load(&input[i]) } else { V::default() }
    }));
    orthogonalize(&mut state);
    keys.add_to(&mut state, 0);
    // Every round overwrites all scratch slots before reading them. Keep the
    // owners within this call and wipe once when the complete kernel returns.
    let mut rotated = Zeroizing::new(State::default());
    let mut sum = Zeroizing::new(State::default());
    let mut round = 1;
    loop {
        encrypt_round::<1>(&mut state, &mut rotated, &mut sum, keys, round);
        round += 1;
        if round == 10 { break; }
        encrypt_round::<2>(&mut state, &mut rotated, &mut sum, keys, round);
        encrypt_round::<3>(&mut state, &mut rotated, &mut sum, keys, round + 1);
        encrypt_round::<0>(&mut state, &mut rotated, &mut sum, keys, round + 2);
        round += 3;
    }
    // The state after round 9 carries P_9 = ShiftRows^-1. Applying
    // ShiftRows^2 before the final S-box restores the final ShiftRows.
    for value in &mut *state { *value = value.final_rows(); }
    sub_bytes(&mut state);
    keys.add_to(&mut state, 10);
    orthogonalize(&mut state);
    state
}

impl Drop for Aes128 {
    fn drop(&mut self) { self.round_keys.zeroize(); }
}
impl ZeroizeOnDrop for Aes128 {}

#[inline(always)]
fn output_from_state(state: &State, output: &mut [[u8; 16]]) {
    for (value, out) in state.iter().zip(output) { value.store(out); }
}

// Four parallel byte S-boxes for general-key expansion. Every bit stays at
// its original byte's low bit; the output NOT mask is explicit only here.
fn sub_word(word: u32) -> u32 {
    let mut state = Zeroizing::new(core::array::from_fn(|bit| (word >> bit) & 0x01010101));
    sub_bytes(&mut state);
    for bit in [0, 1, 5, 6] { state[bit] ^= 0x01010101; }
    let mut result = 0;
    for bit in 0..8 { result ^= state[bit] << bit; }
    result
}

// Transpose the eight input-byte bits against eight independent block lanes.
// Bit p in input block b becomes bit b in output vector p, byte j unchanged.
// Applying this involution again reconstructs every input byte exactly.
#[inline(always)]
fn orthogonalize(state: &mut State) {
    let m1 = V::splat(0x55);
    let m2 = V::splat(0x33);
    let m4 = V::splat(0x0f);
    swapmove::<1>(state, 1, 0, m1);
    swapmove::<1>(state, 3, 2, m1);
    swapmove::<1>(state, 5, 4, m1);
    swapmove::<1>(state, 7, 6, m1);
    swapmove::<2>(state, 2, 0, m2);
    swapmove::<2>(state, 3, 1, m2);
    swapmove::<2>(state, 6, 4, m2);
    swapmove::<2>(state, 7, 5, m2);
    swapmove::<4>(state, 4, 0, m4);
    swapmove::<4>(state, 5, 1, m4);
    swapmove::<4>(state, 6, 2, m4);
    swapmove::<4>(state, 7, 3, m4);
}

#[inline(always)]
fn swapmove<const SHIFT: u32>(state: &mut State, a: usize, b: usize, mask: V) {
    let temp = (state[a] ^ (state[b] >> SHIFT)) & mask;
    state[a] = state[a] ^ temp;
    state[b] = state[b] ^ (temp << SHIFT);
}

#[inline(always)]
fn encrypt_round<const ROUND: usize>(
    state: &mut State,
    rotated: &mut State,
    sum: &mut State,
    keys: &impl KeySource,
    round: usize,
) {
    sub_bytes(state);
    mix_columns::<ROUND>(state, rotated, sum);
    keys.add_to(state, round);
}

// MC(a) = R(a) XOR R^2(a XOR R(a)) XOR xtime(a XOR R(a)), where R rotates
// AES rows within each column. In round r use P_r R P_r^-1 instead of R.
// The fixed permutations below therefore absorb ShiftRows into the layout.
#[inline(always)]
fn mix_columns<const ROUND: usize>(state: &mut State, rotated: &mut State, sum: &mut State) {
    for bit in 0..8 {
        rotated[bit] = match ROUND {
            0 => state[bit].rotate_1_0(),
            1 => state[bit].rotate_1_1(),
            2 => state[bit].rotate_1_2(),
            3 => state[bit].rotate_1_3(),
            _ => unreachable!(),
        };
        sum[bit] = state[bit] ^ rotated[bit];
    }
    for bit in 0..8 {
        let twice = match ROUND {
            0 => sum[bit].rotate_2_0(),
            1 => sum[bit].rotate_2_1(),
            2 => sum[bit].rotate_2_2(),
            3 => sum[bit].rotate_2_3(),
            _ => unreachable!(),
        };
        let multiplied = match bit {
            0 => sum[7],
            1 => sum[0] ^ sum[7],
            2 => sum[1],
            3 => sum[2] ^ sum[7],
            4 => sum[3] ^ sum[7],
            5 => sum[4],
            6 => sum[5],
            7 => sum[6],
            _ => unreachable!(),
        };
        state[bit] = rotated[bit] ^ twice ^ multiplied;
    }
}

include!("simd128/zero_keys.rs");

#[cfg(test)]
mod tests;
