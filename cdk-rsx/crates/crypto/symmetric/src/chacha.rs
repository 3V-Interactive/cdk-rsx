// Scalar rounds adapted from RustCrypto chacha20 0.9.1 src/backends/soft.rs
// and src/xchacha.rs, MIT OR Apache-2.0; see provenance/rustcrypto.json.
// Modified 2026-10-25: fixed 20-round safe APIs, explicit bounds, caller buffer.
use chacha20::cipher::{KeyIvInit, StreamCipher, StreamCipherSeek};
use zeroize::Zeroize;

#[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
#[path = "chacha_simd.rs"]
mod simd;

const CONSTANTS: [u32; 4] = [0x61707865, 0x3320646e, 0x79622d32, 0x6b206574];

#[inline(always)]
fn quarter(state: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize) {
    state[a] = state[a].wrapping_add(state[b]);
    state[d] = (state[d] ^ state[a]).rotate_left(16);
    state[c] = state[c].wrapping_add(state[d]);
    state[b] = (state[b] ^ state[c]).rotate_left(12);
    state[a] = state[a].wrapping_add(state[b]);
    state[d] = (state[d] ^ state[a]).rotate_left(8);
    state[c] = state[c].wrapping_add(state[d]);
    state[b] = (state[b] ^ state[c]).rotate_left(7);
}
#[inline(always)]
fn rounds(state: &mut [u32; 16]) {
    for _ in 0..10 {
        quarter(state, 0, 4, 8, 12);
        quarter(state, 1, 5, 9, 13);
        quarter(state, 2, 6, 10, 14);
        quarter(state, 3, 7, 11, 15);
        quarter(state, 0, 5, 10, 15);
        quarter(state, 1, 6, 11, 12);
        quarter(state, 2, 7, 8, 13);
        quarter(state, 3, 4, 9, 14);
    }
}

/// Prepared key words, reused across independent IETF nonce/counter inputs.
pub struct ChaCha20Key {
    words: [u32; 8],
}
impl ChaCha20Key {
    pub fn new(key: &[u8; 32]) -> Self {
        let mut words = [0; 8];
        for (word, bytes) in words.iter_mut().zip(key.chunks_exact(4)) {
            *word = u32::from_le_bytes(bytes.try_into().expect("word"));
        }
        Self { words }
    }
    pub fn block(&self, nonce: &[u8; 12], counter: u32) -> [u8; 64] {
        let mut initial = [0; 16];
        initial[..4].copy_from_slice(&CONSTANTS);
        initial[4..12].copy_from_slice(&self.words);
        initial[12] = counter;
        for (word, bytes) in initial[13..].iter_mut().zip(nonce.chunks_exact(4)) {
            *word = u32::from_le_bytes(bytes.try_into().expect("word"));
        }
        let mut state = initial;
        rounds(&mut state);
        let mut output = [0; 64];
        for ((word, initial), bytes) in state
            .iter()
            .zip(initial.iter())
            .zip(output.chunks_exact_mut(4))
        {
            bytes.copy_from_slice(&word.wrapping_add(*initial).to_le_bytes());
        }
        initial.zeroize();
        state.zeroize();
        output
    }
    /// Rejects counter exhaustion before modifying the caller buffer.
    pub fn xor(&self, nonce: &[u8; 12], counter: u32, body: &mut [u8]) -> Result<(), crate::Error> {
        let blocks = body.len() as u128 / 64 + u128::from(body.len() % 64 != 0);
        if blocks > (1u128 << 32) - counter as u128 {
            return Err(crate::Error::MessageTooLong);
        }
        for (i, part) in body.chunks_mut(64).enumerate() {
            let mut key_stream = self.block(nonce, counter.wrapping_add(i as u32));
            for (byte, key) in part.iter_mut().zip(key_stream.iter()) {
                *byte ^= *key;
            }
            key_stream.zeroize();
        }
        Ok(())
    }

    /// Scalar candidate: decode the nonce once and XOR complete words directly.
    /// The original scalar and upstream paths remain independent controls.
    pub fn xor_words(
        &self,
        nonce: &[u8; 12],
        counter: u32,
        body: &mut [u8],
    ) -> Result<(), crate::Error> {
        validate_counter(counter, body.len())?;
        let mut initial = self.initial(nonce, counter);
        let mut state = [0; 16];
        for part in body.chunks_mut(64) {
            state.copy_from_slice(&initial);
            rounds(&mut state);
            let word_count = part.len() / 4;
            let mut words = part.chunks_exact_mut(4);
            for (i, bytes) in words.by_ref().enumerate() {
                let word = u32::from_le_bytes(bytes.try_into().expect("word"));
                let key = state[i].wrapping_add(initial[i]);
                bytes.copy_from_slice(&(word ^ key).to_le_bytes());
            }
            let tail = words.into_remainder();
            if !tail.is_empty() {
                let i = word_count;
                let mut key = state[i].wrapping_add(initial[i]).to_le_bytes();
                for (byte, key) in tail.iter_mut().zip(key.iter()) {
                    *byte ^= *key;
                }
                key.zeroize();
            }
            initial[12] = initial[12].wrapping_add(1);
        }
        initial.zeroize();
        state.zeroize();
        Ok(())
    }

    /// SIMD candidate: four words of one block per vector. On non-Wasm hosts
    /// this uses the word-wise scalar candidate; Wasm fixtures check the SIMD
    /// output against the independent upstream reference after timing.
    pub fn xor_simd(
        &self,
        nonce: &[u8; 12],
        counter: u32,
        body: &mut [u8],
    ) -> Result<(), crate::Error> {
        validate_counter(counter, body.len())?;
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        // Wasm SIMD128 is part of the selected IC execution contract.
        unsafe {
            simd::xor(&self.words, nonce, counter, body, false)
        };
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        self.xor_words(nonce, counter, body)?;
        Ok(())
    }

    /// SIMD candidate: four independent counter blocks in parallel for complete
    /// 256-byte groups, with the one-block SIMD path for the remainder.
    pub fn xor_simd4(
        &self,
        nonce: &[u8; 12],
        counter: u32,
        body: &mut [u8],
    ) -> Result<(), crate::Error> {
        validate_counter(counter, body.len())?;
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        unsafe {
            simd::xor(&self.words, nonce, counter, body, true)
        };
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        self.xor_words(nonce, counter, body)?;
        Ok(())
    }

    pub fn block_simd(&self, nonce: &[u8; 12], counter: u32) -> [u8; 64] {
        let mut block = [0; 64];
        self.xor_simd(nonce, counter, &mut block)
            .expect("one block");
        block
    }

    pub(crate) fn hchacha(&self, nonce: &[u8; 16], vector: bool) -> [u8; 32] {
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        if vector {
            return unsafe { simd::hchacha(&self.words, nonce) };
        }
        let _ = vector;
        let mut state = [0; 16];
        state[..4].copy_from_slice(&CONSTANTS);
        state[4..12].copy_from_slice(&self.words);
        for (word, bytes) in state[12..].iter_mut().zip(nonce.chunks_exact(4)) {
            *word = u32::from_le_bytes(bytes.try_into().expect("word"));
        }
        rounds(&mut state);
        let mut output = [0; 32];
        for (word, bytes) in state[..4]
            .iter()
            .chain(state[12..].iter())
            .zip(output.chunks_exact_mut(4))
        {
            bytes.copy_from_slice(&word.to_le_bytes());
        }
        state.zeroize();
        output
    }

    fn initial(&self, nonce: &[u8; 12], counter: u32) -> [u32; 16] {
        let mut state = [0; 16];
        state[..4].copy_from_slice(&CONSTANTS);
        state[4..12].copy_from_slice(&self.words);
        state[12] = counter;
        for (word, bytes) in state[13..].iter_mut().zip(nonce.chunks_exact(4)) {
            *word = u32::from_le_bytes(bytes.try_into().expect("word"));
        }
        state
    }
}

fn validate_counter(counter: u32, len: usize) -> Result<(), crate::Error> {
    let blocks = len as u128 / 64 + u128::from(len % 64 != 0);
    if blocks > (1u128 << 32) - counter as u128 {
        Err(crate::Error::MessageTooLong)
    } else {
        Ok(())
    }
}
impl Drop for ChaCha20Key {
    fn drop(&mut self) {
        self.words.zeroize();
    }
}
pub fn chacha20_block(key: &[u8; 32], nonce: &[u8; 12], counter: u32) -> [u8; 64] {
    ChaCha20Key::new(key).block(nonce, counter)
}
pub fn chacha20_xor(
    key: &[u8; 32],
    nonce: &[u8; 12],
    counter: u32,
    body: &mut [u8],
) -> Result<(), crate::Error> {
    ChaCha20Key::new(key).xor(nonce, counter, body)
}
pub fn chacha20_xor_reference(
    key: &[u8; 32],
    nonce: &[u8; 12],
    counter: u32,
    body: &mut [u8],
) -> Result<(), crate::Error> {
    let mut cipher = chacha20::ChaCha20::new(key.into(), nonce.into());
    cipher
        .try_seek(counter as u64 * 64)
        .map_err(|_| crate::Error::MessageTooLong)?;
    cipher
        .try_apply_keystream(body)
        .map_err(|_| crate::Error::MessageTooLong)
}
pub fn hchacha20(key: &[u8; 32], nonce: &[u8; 16]) -> [u8; 32] {
    let prepared = ChaCha20Key::new(key);
    let mut state = [0; 16];
    state[..4].copy_from_slice(&CONSTANTS);
    state[4..12].copy_from_slice(&prepared.words);
    for (word, bytes) in state[12..].iter_mut().zip(nonce.chunks_exact(4)) {
        *word = u32::from_le_bytes(bytes.try_into().expect("word"));
    }
    rounds(&mut state);
    let mut output = [0; 32];
    for (word, bytes) in state[..4]
        .iter()
        .chain(state[12..].iter())
        .zip(output.chunks_exact_mut(4))
    {
        bytes.copy_from_slice(&word.to_le_bytes());
    }
    state.zeroize();
    output
}

/// One-block SIMD HChaCha candidate, scalar word rounds on non-Wasm hosts.
pub fn hchacha20_simd(key: &[u8; 32], nonce: &[u8; 16]) -> [u8; 32] {
    ChaCha20Key::new(key).hchacha(nonce, true)
}
