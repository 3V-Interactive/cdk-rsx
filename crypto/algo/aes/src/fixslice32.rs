use crate::upstream;
use zeroize::{Zeroize, ZeroizeOnDrop};

/// AES-128 encryption using the portable constant-time u32 fixsliced backend.
///
/// The 352-byte expanded key is computed once and wiped on drop. The original
/// key is borrowed only during construction. This owner deliberately implements
/// neither `Clone`, `Debug` nor serialization traits.
pub struct Aes128 {
    round_keys: upstream::FixsliceKeys128,
}

impl Aes128 {
    /// Expand a caller-owned 128-bit key without retaining its original bytes.
    pub fn new(key: &[u8; 16]) -> Self {
        Self {
            round_keys: upstream::aes128_key_schedule(key),
        }
    }

    /// Encrypt one complete block, using a zero second lane internally.
    #[inline]
    pub fn encrypt_block(&self, input: &[u8; 16], output: &mut [u8; 16]) {
        let encrypted = self.encrypt_pair(input, &[0; 16]);
        output.copy_from_slice(&encrypted.0[0]);
    }

    /// Encrypt exactly two independent blocks in one two-lane operation.
    #[inline]
    pub fn encrypt_two(&self, input: &[[u8; 16]; 2], output: &mut [[u8; 16]; 2]) {
        let encrypted = self.encrypt_pair(&input[0], &input[1]);
        output[0].copy_from_slice(&encrypted.0[0]);
        output[1].copy_from_slice(&encrypted.0[1]);
    }

    /// Encrypt exactly four independent blocks using two two-lane operations.
    #[inline]
    pub fn encrypt_four(&self, input: &[[u8; 16]; 4], output: &mut [[u8; 16]; 4]) {
        let first = self.encrypt_pair(&input[0], &input[1]);
        output[0].copy_from_slice(&first.0[0]);
        output[1].copy_from_slice(&first.0[1]);
        drop(first);
        let second = self.encrypt_pair(&input[2], &input[3]);
        output[2].copy_from_slice(&second.0[0]);
        output[3].copy_from_slice(&second.0[1]);
    }

    /// Encrypt one complete block in the caller's buffer.
    #[inline]
    pub fn encrypt_block_in_place(&self, block: &mut [u8; 16]) {
        let encrypted = self.encrypt_pair(block, &[0; 16]);
        block.copy_from_slice(&encrypted.0[0]);
    }

    /// Encrypt exactly two complete blocks in the caller's buffer.
    #[inline]
    pub fn encrypt_two_in_place(&self, blocks: &mut [[u8; 16]; 2]) {
        let encrypted = self.encrypt_pair(&blocks[0], &blocks[1]);
        blocks[0].copy_from_slice(&encrypted.0[0]);
        blocks[1].copy_from_slice(&encrypted.0[1]);
    }

    /// Encrypt exactly four complete blocks in the caller's buffer.
    #[inline]
    pub fn encrypt_four_in_place(&self, blocks: &mut [[u8; 16]; 4]) {
        let first = self.encrypt_pair(&blocks[0], &blocks[1]);
        blocks[0].copy_from_slice(&first.0[0]);
        blocks[1].copy_from_slice(&first.0[1]);
        drop(first);
        let second = self.encrypt_pair(&blocks[2], &blocks[3]);
        blocks[2].copy_from_slice(&second.0[0]);
        blocks[3].copy_from_slice(&second.0[1]);
    }

    #[inline]
    fn encrypt_pair(&self, first: &[u8; 16], second: &[u8; 16]) -> BatchScratch {
        let mut input = BatchScratch(upstream::BatchBlocks::default());
        input.0[0].copy_from_slice(first);
        input.0[1].copy_from_slice(second);
        BatchScratch(upstream::aes128_encrypt(&self.round_keys, &input.0))
    }
}

impl Drop for Aes128 {
    fn drop(&mut self) {
        self.round_keys.zeroize();
    }
}

impl ZeroizeOnDrop for Aes128 {}

// Own every wrapper-created plaintext/ciphertext batch so every normal return
// and unwinding path wipes it. Caller-owned input and output are never erased.
struct BatchScratch(upstream::BatchBlocks);

impl Drop for BatchScratch {
    fn drop(&mut self) {
        for block in &mut self.0 {
            block.as_mut_slice().zeroize();
        }
    }
}

impl ZeroizeOnDrop for BatchScratch {}

#[cfg(test)]
mod tests;
