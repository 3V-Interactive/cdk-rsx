//! Scratch candidate: standard IETF ChaCha with unchanged 8/12/20-round bytes.
//! Row SIMD handles a single block; word-transposed SIMD handles four blocks.
//! Public methods are crate-private and reached through the existing Stream
//! preflight and upstream buffering wrapper. This is not a new PRG profile.

use chacha20::{R8, R12, R20, Rounds, variants::Ietf};
use cipher::{
    Block, BlockSizeUser, IvSizeUser, KeyIvInit, KeySizeUser, ParBlocks, ParBlocksSizeUser,
    StreamCipherBackend, StreamCipherClosure, StreamCipherCore, StreamCipherCoreWrapper,
    StreamCipherSeekCore,
    consts::{U4, U12, U32, U64},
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

pub(crate) type ChaCha8 = StreamCipherCoreWrapper<ChaChaCore<R8, Ietf>>;
pub(crate) type ChaCha12 = StreamCipherCoreWrapper<ChaChaCore<R12, Ietf>>;
pub(crate) type ChaCha20 = StreamCipherCoreWrapper<ChaChaCore<R20, Ietf>>;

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
impl<R: Rounds> BlockSizeUser for ChaChaCore<R, Ietf> {
    type BlockSize = U64;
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
    pub(crate) fn get_block_pos(&self) -> u32 {
        self.state[12]
    }
    #[inline(always)]
    pub(crate) fn set_block_pos(&mut self, block: u32) {
        self.state[12] = block;
    }
}

impl<R: Rounds> StreamCipherSeekCore for ChaChaCore<R, Ietf> {
    type Counter = u32;
    fn get_block_pos(&self) -> u32 {
        self.state[12]
    }
    fn set_block_pos(&mut self, block: u32) {
        self.state[12] = block;
    }
}

impl<R: Rounds> StreamCipherCore for ChaChaCore<R, Ietf> {
    fn remaining_blocks(&self) -> Option<usize> {
        // Preserve upstream's conservative checked-wrapper contract. The
        // existing private Stream's raw-write path owns the full 2^38 cap.
        Some((u32::MAX - self.state[12]) as usize)
    }
    fn process_with_backend(&mut self, f: impl StreamCipherClosure<BlockSize = U64>) {
        f.call(&mut Backend(self));
    }
}

impl<R: Rounds, V> Drop for ChaChaCore<R, V> {
    fn drop(&mut self) {
        self.state.zeroize();
    }
}
impl<R: Rounds, V> ZeroizeOnDrop for ChaChaCore<R, V> {}

struct Backend<'a, R: Rounds>(&'a mut ChaChaCore<R, Ietf>);
impl<R: Rounds> BlockSizeUser for Backend<'_, R> {
    type BlockSize = U64;
}
impl<R: Rounds> ParBlocksSizeUser for Backend<'_, R> {
    type ParBlocksSize = U4;
}
impl<R: Rounds> StreamCipherBackend for Backend<'_, R> {
    #[inline(always)]
    fn gen_ks_block(&mut self, out: &mut Block<Self>) {
        row_block::<R>(&self.0.state, out.as_mut());
        // IETF counter arithmetic cannot carry into the nonce. Existing Stream
        // rejects all future blocks after the final legal counter is consumed.
        self.0.state[12] = self.0.state[12].wrapping_add(1);
    }
    #[inline(always)]
    fn gen_par_ks_blocks(&mut self, out: &mut ParBlocks<Self>) {
        four_blocks::<R>(&self.0.state, out);
        self.0.state[12] = self.0.state[12].wrapping_add(4);
    }
}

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
fn row_block<R: Rounds>(state: &[u32; 16], out: &mut [u8; 64]) {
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
    for row in 0..4 {
        store_row(out, row, i32x4_add(s.0[row], load_row(state, row)));
    }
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
fn four_blocks<R: Rounds>(state: &[u32; 16], out: &mut ParBlocks<Backend<'_, R>>) {
    let mut s = SecretVectors(core::array::from_fn::<_, 16, _>(|i| {
        if i == 12 {
            counters(state[12])
        } else {
            i32x4_splat(state[i] as i32)
        }
    }));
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
        store_row(
            (&mut out[0]).as_mut(),
            group,
            i64x2_shuffle::<0, 2>(ab0, cd0),
        );
        store_row(
            (&mut out[1]).as_mut(),
            group,
            i64x2_shuffle::<1, 3>(ab0, cd0),
        );
        store_row(
            (&mut out[2]).as_mut(),
            group,
            i64x2_shuffle::<0, 2>(ab1, cd1),
        );
        store_row(
            (&mut out[3]).as_mut(),
            group,
            i64x2_shuffle::<1, 3>(ab1, cd1),
        );
    }
}
