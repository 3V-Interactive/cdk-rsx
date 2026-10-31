//! Standard IETF ChaCha with unchanged 8/12/20-round bytes.
//! Row SIMD handles individual blocks; word SIMD handles consecutive groups.
//! This private overwrite writer is reached only after the public Stream's
//! complete byte-domain preflight. It adds no PRG profile or raw public API.

use chacha20::{R8, R12, R20, Rounds, variants::Ietf};
use cipher::{
    IvSizeUser, KeyIvInit, KeySizeUser,
    consts::{U12, U32},
};
#[cfg(target_arch = "wasm32")]
use core::arch::wasm32::*;
#[cfg(target_arch = "wasm64")]
use core::arch::wasm64::*;
use core::{
    marker::PhantomData,
    sync::atomic::{Ordering, compiler_fence},
};
use zeroize::{Zeroize, ZeroizeOnDrop};

pub(crate) type ChaCha8 = ChaCha<R8, Ietf>;
pub(crate) type ChaCha12 = ChaCha<R12, Ietf>;
pub(crate) type ChaCha20 = ChaCha<R20, Ietf>;

/// Private overwrite-only buffering owner. The public Stream validates the
/// complete request before reaching this writer, including the final counter.
/// `cached == 64` means empty; otherwise buffer[cached..64] is the next output.
pub(crate) struct ChaCha<R: Rounds, V> {
    core: ChaChaCore<R, V>,
    buffer: [u8; 64],
    cached: usize,
}

impl<R: Rounds, V> ChaCha<R, V> {
    #[inline]
    pub(crate) fn from_core(core: ChaChaCore<R, V>) -> Self {
        Self {
            core,
            buffer: [0; 64],
            cached: 64,
        }
    }

    #[inline]
    pub(crate) fn unchecked_write_keystream(&mut self, mut output: &mut [u8]) {
        if self.cached != 64 {
            let take = core::cmp::min(64 - self.cached, output.len());
            let (head, rest) = output.split_at_mut(take);
            head.copy_from_slice(&self.buffer[self.cached..self.cached + take]);
            self.cached += take;
            output = rest;
        }
        let (groups, rest) = output.as_chunks_mut::<256>();
        four_blocks_many::<R>(&mut self.core.state, groups);
        let (blocks, tail) = rest.as_chunks_mut::<64>();
        for block in blocks {
            row_block::<R>(&self.core.state, block);
            self.core.state[12] = self.core.state[12].wrapping_add(1);
        }
        if !tail.is_empty() {
            row_block_prefix::<R>(&self.core.state, tail, &mut self.buffer);
            self.core.state[12] = self.core.state[12].wrapping_add(1);
            self.cached = tail.len();
        }
    }
}

impl<R: Rounds, V> Drop for ChaCha<R, V> {
    fn drop(&mut self) {
        self.buffer.zeroize();
        self.cached.zeroize();
        // The owned core drops and wipes its complete state separately.
    }
}
impl<R: Rounds, V> ZeroizeOnDrop for ChaCha<R, V> {}

pub(crate) struct ChaChaCore<R: Rounds, V> {
    state: [u32; 16],
    marker: PhantomData<(R, V)>,
}

impl<R: Rounds> KeySizeUser for ChaChaCore<R, Ietf> {
    type KeySize = U32;
}
impl<R: Rounds> IvSizeUser for ChaChaCore<R, Ietf> {
    type IvSize = U12;
}

impl<R: Rounds> KeyIvInit for ChaChaCore<R, Ietf> {
    fn new(key: &chacha20::Key, nonce: &chacha20::Nonce) -> Self {
        let mut state = [0; 16];
        state[..4].copy_from_slice(&[0x6170_7865, 0x3320_646e, 0x7962_2d32, 0x6b20_6574]);
        for i in 0..8 {
            state[i + 4] = u32::from_le_bytes(key[i * 4..i * 4 + 4].try_into().unwrap());
        }
        for i in 0..3 {
            state[i + 13] = u32::from_le_bytes(nonce[i * 4..i * 4 + 4].try_into().unwrap());
        }
        Self {
            state,
            marker: PhantomData,
        }
    }
}

impl<R: Rounds, V> ChaChaCore<R, V> {
    #[inline(always)]
    pub(crate) fn set_block_pos(&mut self, block: u32) {
        self.state[12] = block;
    }
}

impl<R: Rounds, V> Drop for ChaChaCore<R, V> {
    fn drop(&mut self) {
        self.state.zeroize();
    }
}
impl<R: Rounds, V> ZeroizeOnDrop for ChaChaCore<R, V> {}

// Named vector scratch is owned and wiped. This does not claim to erase
// compiler-generated copies or CPU registers, matching the baseline boundary.
struct SecretVectors<const N: usize>([v128; N]);
impl<const N: usize> Drop for SecretVectors<N> {
    fn drop(&mut self) {
        for word in &mut self.0 {
            // SAFETY: each pointer refers to one live initialized v128 slot.
            unsafe { core::ptr::write_volatile(word, i32x4_splat(0)) };
        }
        compiler_fence(Ordering::SeqCst);
    }
}

#[inline(always)]
fn rol16(x: v128) -> v128 {
    i8x16_shuffle::<2, 3, 0, 1, 6, 7, 4, 5, 10, 11, 8, 9, 14, 15, 12, 13>(x, x)
}
#[inline(always)]
fn rol8(x: v128) -> v128 {
    i8x16_shuffle::<3, 0, 1, 2, 7, 4, 5, 6, 11, 8, 9, 10, 15, 12, 13, 14>(x, x)
}
#[inline(always)]
fn rol12(x: v128) -> v128 {
    v128_or(u32x4_shl(x, 12), u32x4_shr(x, 20))
}
#[inline(always)]
fn rol7(x: v128) -> v128 {
    v128_or(u32x4_shl(x, 7), u32x4_shr(x, 25))
}

#[inline(always)]
fn quarter<const N: usize, const A: usize, const B: usize, const C: usize, const D: usize>(
    s: &mut [v128; N],
) {
    let (mut a, mut b, mut c, mut d) = (s[A], s[B], s[C], s[D]);
    a = i32x4_add(a, b);
    d = rol16(v128_xor(d, a));
    c = i32x4_add(c, d);
    b = rol12(v128_xor(b, c));
    a = i32x4_add(a, b);
    d = rol8(v128_xor(d, a));
    c = i32x4_add(c, d);
    b = rol7(v128_xor(b, c));
    (s[A], s[B], s[C], s[D]) = (a, b, c, d);
}

#[inline(always)]
fn load_row(state: &[u32; 16], row: usize) -> v128 {
    // SAFETY: all callers use rows0..4; each row contains exactly four u32s.
    unsafe { v128_load(state.as_ptr().add(row * 4).cast()) }
}
#[inline(always)]
fn store_row(out: &mut [u8; 64], row: usize, value: v128) {
    // SAFETY: all callers use rows0..4; the full16-byte row lies in out[64].
    unsafe { v128_store(out.as_mut_ptr().add(row * 16).cast(), value) };
}

#[inline(always)]
fn row_rounds<R: Rounds>(state: &[u32; 16]) -> SecretVectors<4> {
    let mut s = SecretVectors([
        load_row(state, 0),
        load_row(state, 1),
        load_row(state, 2),
        load_row(state, 3),
    ]);
    for _ in 0..R::COUNT {
        quarter::<4, 0, 1, 2, 3>(&mut s.0);
        s.0[1] = i32x4_shuffle::<1, 2, 3, 0>(s.0[1], s.0[1]);
        s.0[2] = i32x4_shuffle::<2, 3, 0, 1>(s.0[2], s.0[2]);
        s.0[3] = i32x4_shuffle::<3, 0, 1, 2>(s.0[3], s.0[3]);
        quarter::<4, 0, 1, 2, 3>(&mut s.0);
        s.0[1] = i32x4_shuffle::<3, 0, 1, 2>(s.0[1], s.0[1]);
        s.0[2] = i32x4_shuffle::<2, 3, 0, 1>(s.0[2], s.0[2]);
        s.0[3] = i32x4_shuffle::<1, 2, 3, 0>(s.0[3], s.0[3]);
    }
    s
}

#[inline(always)]
fn row_block<R: Rounds>(state: &[u32; 16], out: &mut [u8; 64]) {
    let s = row_rounds::<R>(state);
    for row in 0..4 {
        store_row(out, row, i32x4_add(s.0[row], load_row(state, row)));
    }
}

#[inline(always)]
fn row_block_prefix<R: Rounds>(state: &[u32; 16], out: &mut [u8], cache: &mut [u8; 64]) {
    // The caller supplies a nonempty tail shorter than one block. Full rows go
    // directly to output; only rows holding unread bytes need a cached copy.
    let s = row_rounds::<R>(state);
    let (rows, tail) = out.as_chunks_mut::<16>();
    let complete_rows = rows.len();
    for row in 0..4 {
        let value = i32x4_add(s.0[row], load_row(state, row));
        if row < complete_rows {
            // SAFETY: each typed output row contains exactly 16 initialized
            // bytes. The branch proves that this indexed row exists.
            unsafe { v128_store(rows[row].as_mut_ptr().cast(), value) };
        } else {
            store_row(cache, row, value);
        }
    }
    let start = complete_rows * 16;
    tail.copy_from_slice(&cache[start..start + tail.len()]);
}

#[inline(always)]
fn counters(counter: u32) -> v128 {
    i32x4(
        counter as i32,
        counter.wrapping_add(1) as i32,
        counter.wrapping_add(2) as i32,
        counter.wrapping_add(3) as i32,
    )
}

#[inline(always)]
fn four_blocks_many<R: Rounds>(state: &mut [u32; 16], output: &mut [[u8; 256]]) {
    if output.is_empty() {
        return;
    }
    let mut prefix = SecretVectors(core::array::from_fn::<_, 16, _>(|i| {
        i32x4_splat(state[i] as i32)
    }));
    // Only column zero reads the counter. The other three first-column
    // quarters depend solely on the fixed key and nonce, so compute them once
    // for this borrowed output. Every subsequent round remains unchanged.
    quarter::<16, 1, 5, 9, 13>(&mut prefix.0);
    quarter::<16, 2, 6, 10, 14>(&mut prefix.0);
    quarter::<16, 3, 7, 11, 15>(&mut prefix.0);
    let mut s = SecretVectors(prefix.0);
    for out in output {
        s.0 = prefix.0;
        s.0[12] = counters(state[12]);
        quarter::<16, 0, 4, 8, 12>(&mut s.0);
        quarter::<16, 0, 5, 10, 15>(&mut s.0);
        quarter::<16, 1, 6, 11, 12>(&mut s.0);
        quarter::<16, 2, 7, 8, 13>(&mut s.0);
        quarter::<16, 3, 4, 9, 14>(&mut s.0);
        for _ in 1..R::COUNT {
            quarter::<16, 0, 4, 8, 12>(&mut s.0);
            quarter::<16, 1, 5, 9, 13>(&mut s.0);
            quarter::<16, 2, 6, 10, 14>(&mut s.0);
            quarter::<16, 3, 7, 11, 15>(&mut s.0);
            quarter::<16, 0, 5, 10, 15>(&mut s.0);
            quarter::<16, 1, 6, 11, 12>(&mut s.0);
            quarter::<16, 2, 7, 8, 13>(&mut s.0);
            quarter::<16, 3, 4, 9, 14>(&mut s.0);
        }
        for i in 0..16 {
            let initial = if i == 12 {
                counters(state[12])
            } else {
                i32x4_splat(state[i] as i32)
            };
            s.0[i] = i32x4_add(s.0[i], initial);
        }
        for group in 0..4 {
            let (a, b, c, d) = (
                s.0[4 * group],
                s.0[4 * group + 1],
                s.0[4 * group + 2],
                s.0[4 * group + 3],
            );
            let ab0 = i32x4_shuffle::<0, 4, 1, 5>(a, b);
            let ab1 = i32x4_shuffle::<2, 6, 3, 7>(a, b);
            let cd0 = i32x4_shuffle::<0, 4, 1, 5>(c, d);
            let cd1 = i32x4_shuffle::<2, 6, 3, 7>(c, d);
            store_group_row(out, 0, group, i64x2_shuffle::<0, 2>(ab0, cd0));
            store_group_row(out, 1, group, i64x2_shuffle::<1, 3>(ab0, cd0));
            store_group_row(out, 2, group, i64x2_shuffle::<0, 2>(ab1, cd1));
            store_group_row(out, 3, group, i64x2_shuffle::<1, 3>(ab1, cd1));
        }
        // IETF counter arithmetic never carries into the nonce. Public Stream
        // preflight proves every lane is valid, even for the final group.
        state[12] = state[12].wrapping_add(4);
    }
}

#[inline(always)]
fn store_group_row(out: &mut [u8; 256], block: usize, row: usize, value: v128) {
    // SAFETY: all callers use block/row indices 0..4, so each complete
    // 16-byte write lies within the typed 256-byte output group.
    unsafe { v128_store(out.as_mut_ptr().add(block * 64 + row * 16).cast(), value) };
}

/// Four independent counter-zero query domains per vector group. The caller
/// preflights the complete query range before any write. Only the first eight
/// words of each completed block are emitted; this is the existing secret32.
pub(crate) fn fill_secrets<R: Rounds>(
    key: &[u8; 32],
    first_query: u64,
    purpose: u8,
    output: &mut [[u8; 32]],
) {
    let initial = SecretVectors(core::array::from_fn::<_, 16, _>(|i| {
        let word = match i {
            0 => 0x6170_7865,
            1 => 0x3320_646e,
            2 => 0x7962_2d32,
            3 => 0x6b20_6574,
            4..=11 => u32::from_le_bytes(key[(i - 4) * 4..(i - 3) * 4].try_into().unwrap()),
            15 => u32::from(purpose),
            _ => 0,
        };
        i32x4_splat(word as i32)
    }));
    let mut s = SecretVectors(initial.0);
    for (group_index, out) in output.chunks_mut(4).enumerate() {
        // Every active lane is in the preflighted range. Inactive final lanes
        // duplicate the last active query; they are never written to output.
        let first = first_query + group_index as u64 * 4;
        let last = out.len() - 1;
        let q0 = first;
        let q1 = first.wrapping_add(core::cmp::min(1, last) as u64);
        let q2 = first.wrapping_add(core::cmp::min(2, last) as u64);
        let q3 = first.wrapping_add(last as u64);
        s.0 = initial.0;
        s.0[13] = i32x4(q0 as i32, q1 as i32, q2 as i32, q3 as i32);
        s.0[14] = i32x4(
            (q0 >> 32) as i32,
            (q1 >> 32) as i32,
            (q2 >> 32) as i32,
            (q3 >> 32) as i32,
        );
        for _ in 0..R::COUNT {
            quarter::<16, 0, 4, 8, 12>(&mut s.0);
            quarter::<16, 1, 5, 9, 13>(&mut s.0);
            quarter::<16, 2, 6, 10, 14>(&mut s.0);
            quarter::<16, 3, 7, 11, 15>(&mut s.0);
            quarter::<16, 0, 5, 10, 15>(&mut s.0);
            quarter::<16, 1, 6, 11, 12>(&mut s.0);
            quarter::<16, 2, 7, 8, 13>(&mut s.0);
            quarter::<16, 3, 4, 9, 14>(&mut s.0);
        }
        for i in 0..8 {
            s.0[i] = i32x4_add(s.0[i], initial.0[i]);
        }
        for row in 0..2 {
            let (a, b, c, d) = (
                s.0[4 * row],
                s.0[4 * row + 1],
                s.0[4 * row + 2],
                s.0[4 * row + 3],
            );
            let ab0 = i32x4_shuffle::<0, 4, 1, 5>(a, b);
            let ab1 = i32x4_shuffle::<2, 6, 3, 7>(a, b);
            let cd0 = i32x4_shuffle::<0, 4, 1, 5>(c, d);
            let cd1 = i32x4_shuffle::<2, 6, 3, 7>(c, d);
            store_secret_row(&mut out[0], row, i64x2_shuffle::<0, 2>(ab0, cd0));
            if out.len() > 1 {
                store_secret_row(&mut out[1], row, i64x2_shuffle::<1, 3>(ab0, cd0));
            }
            if out.len() > 2 {
                store_secret_row(&mut out[2], row, i64x2_shuffle::<0, 2>(ab1, cd1));
            }
            if out.len() > 3 {
                store_secret_row(&mut out[3], row, i64x2_shuffle::<1, 3>(ab1, cd1));
            }
        }
    }
}

#[inline(always)]
fn store_secret_row(out: &mut [u8; 32], row: usize, value: v128) {
    // SAFETY: callers use rows 0..2, so both complete 16-byte writes lie in
    // the typed 32-byte secret. Only existing active output lanes are passed.
    unsafe { v128_store(out.as_mut_ptr().add(row * 16).cast(), value) };
}
