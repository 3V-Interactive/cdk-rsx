// Adapted from the Motoko plugin allocation-free SHA-256 kernel.
// Apache-2.0 WITH LLVM-exception; see MOTOKO-LICENSE and MOTOKO-NOTICE.
// Modified 2026-10-25: expose safe Rust compression/streaming, retain kernel rounds.

pub const INITIAL256: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];

#[inline(always)]
const fn sigma0(x: u32) -> u32 {
    x.rotate_right(7) ^ x.rotate_right(18) ^ (x >> 3)
}

#[inline(always)]
const fn sigma1(x: u32) -> u32 {
    x.rotate_right(17) ^ x.rotate_right(19) ^ (x >> 10)
}

// Keep the hash state and rolling schedule in Wasm locals across blocks.
#[inline(always)]
pub fn compress256(state: &mut [u32; 8], block: &[u8; 64]) {
    let mut w = [0u32; 16];
    for (word, bytes) in w.iter_mut().zip(block.chunks_exact(4)) {
        *word = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    }
    compress256_words(state, w);
}

// The word carrier also serves HMAC's fixed outer block without serializing
// the inner digest to bytes only to decode those bytes again.
#[inline(always)]
pub(crate) const fn compress256_words(state: &mut [u32; 8], mut w: [u32; 16]) {
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;

    // Constant indices and rotated variable names let LLVM keep the rolling
    // schedule in Wasm locals and remove loop/index overhead from every round.
    macro_rules! round {
        ($i:expr, $a:ident, $b:ident, $c:ident, $d:ident,
            $e:ident, $f:ident, $g:ident, $h:ident, $k:expr) => {{
            if $i >= 16 {
                w[$i & 15] = sigma1(w[($i + 14) & 15])
                    .wrapping_add(w[($i + 9) & 15])
                    .wrapping_add(sigma0(w[($i + 1) & 15]))
                    .wrapping_add(w[$i & 15]);
            }
            let s1 = $e.rotate_right(6) ^ $e.rotate_right(11) ^ $e.rotate_right(25);
            let choose = $g ^ ($e & ($f ^ $g));
            let t1 = $h
                .wrapping_add(s1)
                .wrapping_add(choose)
                .wrapping_add($k)
                .wrapping_add(w[$i & 15]);
            let s0 = $a.rotate_right(2) ^ $a.rotate_right(13) ^ $a.rotate_right(22);
            // The previous round's a ^ b becomes this round's b ^ c, so
            // LLVM can reuse that XOR instead of recomputing it.
            let majority = (($a ^ $b) & ($b ^ $c)) ^ $b;
            $d = $d.wrapping_add(t1);
            $h = t1.wrapping_add(s0).wrapping_add(majority);
        }};
    }

    round!(0, a, b, c, d, e, f, g, h, 0x428a2f98);
    round!(1, h, a, b, c, d, e, f, g, 0x71374491);
    round!(2, g, h, a, b, c, d, e, f, 0xb5c0fbcf);
    round!(3, f, g, h, a, b, c, d, e, 0xe9b5dba5);
    round!(4, e, f, g, h, a, b, c, d, 0x3956c25b);
    round!(5, d, e, f, g, h, a, b, c, 0x59f111f1);
    round!(6, c, d, e, f, g, h, a, b, 0x923f82a4);
    round!(7, b, c, d, e, f, g, h, a, 0xab1c5ed5);
    round!(8, a, b, c, d, e, f, g, h, 0xd807aa98);
    round!(9, h, a, b, c, d, e, f, g, 0x12835b01);
    round!(10, g, h, a, b, c, d, e, f, 0x243185be);
    round!(11, f, g, h, a, b, c, d, e, 0x550c7dc3);
    round!(12, e, f, g, h, a, b, c, d, 0x72be5d74);
    round!(13, d, e, f, g, h, a, b, c, 0x80deb1fe);
    round!(14, c, d, e, f, g, h, a, b, 0x9bdc06a7);
    round!(15, b, c, d, e, f, g, h, a, 0xc19bf174);
    round!(16, a, b, c, d, e, f, g, h, 0xe49b69c1);
    round!(17, h, a, b, c, d, e, f, g, 0xefbe4786);
    round!(18, g, h, a, b, c, d, e, f, 0x0fc19dc6);
    round!(19, f, g, h, a, b, c, d, e, 0x240ca1cc);
    round!(20, e, f, g, h, a, b, c, d, 0x2de92c6f);
    round!(21, d, e, f, g, h, a, b, c, 0x4a7484aa);
    round!(22, c, d, e, f, g, h, a, b, 0x5cb0a9dc);
    round!(23, b, c, d, e, f, g, h, a, 0x76f988da);
    round!(24, a, b, c, d, e, f, g, h, 0x983e5152);
    round!(25, h, a, b, c, d, e, f, g, 0xa831c66d);
    round!(26, g, h, a, b, c, d, e, f, 0xb00327c8);
    round!(27, f, g, h, a, b, c, d, e, 0xbf597fc7);
    round!(28, e, f, g, h, a, b, c, d, 0xc6e00bf3);
    round!(29, d, e, f, g, h, a, b, c, 0xd5a79147);
    round!(30, c, d, e, f, g, h, a, b, 0x06ca6351);
    round!(31, b, c, d, e, f, g, h, a, 0x14292967);
    round!(32, a, b, c, d, e, f, g, h, 0x27b70a85);
    round!(33, h, a, b, c, d, e, f, g, 0x2e1b2138);
    round!(34, g, h, a, b, c, d, e, f, 0x4d2c6dfc);
    round!(35, f, g, h, a, b, c, d, e, 0x53380d13);
    round!(36, e, f, g, h, a, b, c, d, 0x650a7354);
    round!(37, d, e, f, g, h, a, b, c, 0x766a0abb);
    round!(38, c, d, e, f, g, h, a, b, 0x81c2c92e);
    round!(39, b, c, d, e, f, g, h, a, 0x92722c85);
    round!(40, a, b, c, d, e, f, g, h, 0xa2bfe8a1);
    round!(41, h, a, b, c, d, e, f, g, 0xa81a664b);
    round!(42, g, h, a, b, c, d, e, f, 0xc24b8b70);
    round!(43, f, g, h, a, b, c, d, e, 0xc76c51a3);
    round!(44, e, f, g, h, a, b, c, d, 0xd192e819);
    round!(45, d, e, f, g, h, a, b, c, 0xd6990624);
    round!(46, c, d, e, f, g, h, a, b, 0xf40e3585);
    round!(47, b, c, d, e, f, g, h, a, 0x106aa070);
    round!(48, a, b, c, d, e, f, g, h, 0x19a4c116);
    round!(49, h, a, b, c, d, e, f, g, 0x1e376c08);
    round!(50, g, h, a, b, c, d, e, f, 0x2748774c);
    round!(51, f, g, h, a, b, c, d, e, 0x34b0bcb5);
    round!(52, e, f, g, h, a, b, c, d, 0x391c0cb3);
    round!(53, d, e, f, g, h, a, b, c, 0x4ed8aa4a);
    round!(54, c, d, e, f, g, h, a, b, 0x5b9cca4f);
    round!(55, b, c, d, e, f, g, h, a, 0x682e6ff3);
    round!(56, a, b, c, d, e, f, g, h, 0x748f82ee);
    round!(57, h, a, b, c, d, e, f, g, 0x78a5636f);
    round!(58, g, h, a, b, c, d, e, f, 0x84c87814);
    round!(59, f, g, h, a, b, c, d, e, 0x8cc70208);
    round!(60, e, f, g, h, a, b, c, d, 0x90befffa);
    round!(61, d, e, f, g, h, a, b, c, 0xa4506ceb);
    round!(62, c, d, e, f, g, h, a, b, 0xbef9a3f7);
    round!(63, b, c, d, e, f, g, h, a, 0xc67178f2);

    state[0] = state[0].wrapping_add(a);
    state[1] = state[1].wrapping_add(b);
    state[2] = state[2].wrapping_add(c);
    state[3] = state[3].wrapping_add(d);
    state[4] = state[4].wrapping_add(e);
    state[5] = state[5].wrapping_add(f);
    state[6] = state[6].wrapping_add(g);
    state[7] = state[7].wrapping_add(h);
}

// This leaf kernel keeps the padding buffer off the fixed-size and empty paths.
#[inline(never)]
unsafe fn sha256_general(input: *const u8, len: usize, output: *mut u8) {
    let input = unsafe { core::slice::from_raw_parts(input, len) };
    let mut state = INITIAL256;
    let mut blocks = input.chunks_exact(64);
    let remaining = blocks.remainder();
    let mut tail = [0u8; 128];
    tail[..remaining.len()].copy_from_slice(remaining);
    tail[remaining.len()] = 0x80;
    let padded = if remaining.len() < 56 { 64 } else { 128 };
    tail[padded - 8..padded].copy_from_slice(&(input.len() as u64 * 8).to_be_bytes());
    // One compression loop avoids both state spills between calls and
    // duplicating the unrolled rounds for the one- and two-block tails.
    // ChunksExact is fused, so no Chain exhaustion state is needed.
    let mut padding = tail[..padded].chunks_exact(64);
    while let Some(block) = blocks.next().or_else(|| padding.next()) {
        compress256(&mut state, block.try_into().expect("block length"));
    }
    unsafe { write_digest(&state, output) };
}

#[inline(always)]
unsafe fn write_digest(state: &[u32; 8], output: *mut u8) {
    // Write all bytes without first referencing the uninitialized Blob payload.
    // Blob payloads need not be aligned to u32.
    for (i, word) in state.iter().enumerate() {
        unsafe {
            output
                .add(i * 4)
                .cast::<u32>()
                .write_unaligned(word.to_be())
        };
    }
}

// A 64-byte Merkle-parent input has an entirely constant second message
// schedule. Keep it separate from the general loop so it avoids the loop's
// padding setup and state spills.
#[inline(never)]
unsafe fn sha256_merkle_parent(input: *const u8, output: *mut u8) {
    let input = unsafe { &*input.cast::<[u8; 64]>() };
    let mut state = INITIAL256;
    compress256(&mut state, input);
    let mut tail = [0u8; 64];
    tail[0] = 0x80;
    tail[62] = 2;
    compress256(&mut state, &tail);
    unsafe { write_digest(&state, output) };
}

// Hashes and compressed SEC1 public keys share eight complete input words.
// The ninth word and encoded bit length differ; all other padding words are
// constant, so one specialization serves both lengths without duplicated rounds.
#[inline(never)]
unsafe fn sha256_digest_or_public_key(input: *const u8, len: usize, output: *mut u8) {
    let mut state = INITIAL256;
    let mut tail = [0u8; 64];
    unsafe { core::ptr::copy_nonoverlapping(input, tail.as_mut_ptr(), 32) };
    if len == 33 {
        tail[32] = unsafe { input.add(32).read() };
        tail[33] = 0x80;
        tail[63] = 8;
    } else {
        tail[32] = 0x80;
    }
    tail[62] = 1;
    compress256(&mut state, &tail);
    unsafe { write_digest(&state, output) };
}

/// # Safety
/// Input points to `len` readable bytes and output to 32 writable bytes.
/// Neither pointer may be invalidated by a GC increment during this call.
unsafe fn sha256_digest(input: *const u8, len: usize, output: *mut u8) {
    if len == 0 {
        // The empty message has a fixed digest. Write it directly so LLVM
        // does not spill the nonempty path's state to merge array results.
        const EMPTY: [u8; 32] = [
            0xe3, 0xb0, 0xc4, 0x42, 0x98, 0xfc, 0x1c, 0x14, 0x9a, 0xfb, 0xf4, 0xc8, 0x99, 0x6f,
            0xb9, 0x24, 0x27, 0xae, 0x41, 0xe4, 0x64, 0x9b, 0x93, 0x4c, 0xa4, 0x95, 0x99, 0x1b,
            0x78, 0x52, 0xb8, 0x55,
        ];
        // Explicit word stores become immediate Wasm constants, avoiding
        // loads from a static data segment. Unaligned Blob payloads are valid.
        for (i, bytes) in EMPTY.chunks_exact(8).enumerate() {
            let word = u64::from_ne_bytes(bytes.try_into().expect("word length"));
            unsafe { output.add(i * 8).cast::<u64>().write_unaligned(word) };
        }
        return;
    }
    if len == 32 || len == 33 {
        unsafe { sha256_digest_or_public_key(input, len, output) };
    } else if len == 64 {
        unsafe { sha256_merkle_parent(input, output) };
    } else {
        unsafe { sha256_general(input, len, output) };
    }
}

/// Complete SHA-256, retaining the optimized empty and fixed-length kernels.
pub fn sha256(input: &[u8]) -> [u8; 32] {
    assert!(
        input.len() as u128 <= u64::MAX as u128 / 8,
        "SHA-256 input too long"
    );
    let mut output = core::mem::MaybeUninit::<[u8; 32]>::uninit();
    // Kernel writes all 32 bytes, has no safepoints, and the ranges do not overlap.
    unsafe {
        sha256_digest(input.as_ptr(), input.len(), output.as_mut_ptr().cast());
        output.assume_init()
    }
}

/// Direct Rust streaming context; complete input blocks are borrowed in place.
#[derive(Clone)]
pub struct Sha256 {
    pub(crate) words: [u32; 8],
    tail: [u8; 64],
    length: u64,
}

impl Default for Sha256 {
    fn default() -> Self {
        Self::new()
    }
}
impl Sha256 {
    pub fn new() -> Self {
        Self::from_prefix(INITIAL256, 0)
    }
    pub(crate) fn from_prefix(words: [u32; 8], length: u64) -> Self {
        Self {
            words,
            tail: [0; 64],
            length,
        }
    }
    pub fn update(&mut self, mut input: &[u8]) -> Result<(), crate::Error> {
        let next = self
            .length
            .checked_add(input.len() as u64)
            .ok_or(crate::Error::InputTooLong)?;
        if next > u64::MAX / 8 {
            return Err(crate::Error::InputTooLong);
        }
        let used = self.length as usize % 64;
        self.length = next;
        if used != 0 {
            let take = input.len().min(64 - used);
            self.tail[used..used + take].copy_from_slice(&input[..take]);
            input = &input[take..];
            if used + take != 64 {
                return Ok(());
            }
            compress256(&mut self.words, &self.tail);
            // Future updates overwrite the next live prefix; finalize writes
            // every padding byte. Drop still erases the entire owned buffer.
        }
        let mut blocks = input.chunks_exact(64);
        for block in &mut blocks {
            compress256(&mut self.words, block.try_into().expect("full block"));
        }
        self.tail[..blocks.remainder().len()].copy_from_slice(blocks.remainder());
        Ok(())
    }
    pub(crate) fn finalize_words(&mut self) -> &[u32; 8] {
        let used = self.length as usize % 64;
        self.tail[used] = 0x80;
        self.tail[used + 1..].fill(0);
        if used >= 56 {
            compress256(&mut self.words, &self.tail);
            self.tail.fill(0);
        }
        self.tail[56..].copy_from_slice(&(self.length * 8).to_be_bytes());
        compress256(&mut self.words, &self.tail);
        &self.words
    }
    pub fn finalize(mut self) -> [u8; 32] {
        let words = self.finalize_words();
        let mut out = [0; 32];
        for (word, bytes) in words.iter().zip(out.chunks_exact_mut(4)) {
            bytes.copy_from_slice(&word.to_be_bytes());
        }
        out
    }
    pub fn digest(&self) -> [u8; 32] {
        self.clone().finalize()
    }
    pub fn reset(&mut self) {
        *self = Self::new();
    }
}
impl Drop for Sha256 {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        self.words.zeroize();
        self.tail.zeroize();
        self.length.zeroize();
    }
}
