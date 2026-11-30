//! Const SHA-256 for cdk-rsx structural contract identities.
//!
//! Adapted from sha2-const-stable 0.1.0; see NOTICE and UPSTREAM.json.
//! Modified 2026-10-19: keep only SHA-256 and use fixed shift/or rotations.
//! The initialization, round schedule, padding, byte order and digest are unchanged.
#![no_std]

use core::mem;

const H256: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];

const K256: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// Streaming SHA-256 context for compile-time contract construction.
#[derive(Clone)]
pub struct Sha256 {
    state: [u32; 8],
    buffer: [u8; 16 * mem::size_of::<u32>()],
    offset: usize,
    length: u64,
}

impl Sha256 {
    /// The internal block size of the hash function.
    const BLOCK_SIZE: usize = 16 * Self::WORD_SIZE;
    const DIGEST_SIZE: usize = 8 * Self::WORD_SIZE;
    const LENGTH_OFFSET: usize = Self::BLOCK_SIZE - Self::LENGTH_SIZE;
    const LENGTH_SIZE: usize = mem::size_of::<u64>();
    const WORD_SIZE: usize = mem::size_of::<u32>();

    /// Construct a new instance.
    pub const fn new() -> Self {
        Self {
            state: H256,
            buffer: [0; Self::BLOCK_SIZE],
            offset: 0,
            length: 0,
        }
    }

    /// Add input data to the hash context.
    #[must_use]
    pub const fn update(mut self, input: &[u8]) -> Self {
        let offset = self.offset;
        let needed = Self::BLOCK_SIZE - offset;

        if needed > input.len() {
            self.buffer = memcpy(self.buffer, offset, input, 0, input.len());
            self.offset += input.len();
        } else {
            self.buffer = memcpy(self.buffer, offset, input, 0, needed);
            self.state = Self::compress(self.state, &self.buffer, 0);

            let mut i = needed;
            loop {
                let remain = input.len() - i;
                if remain < Self::BLOCK_SIZE {
                    self.buffer = memcpy(self.buffer, 0, input, i, remain);
                    self.offset = remain;
                    break;
                } else {
                    self.state = Self::compress(self.state, input, i);
                    i += Self::BLOCK_SIZE;
                }
            }
        }

        self.length += (input.len() as u64) * 8;
        self
    }

    /// Add an input prefixed by its length as a little-endian `u64`.
    #[must_use]
    pub const fn update_length_prefixed(self, input: &[u8]) -> Self {
        self.update(&(input.len() as u64).to_le_bytes())
            .update(input)
    }

    /// Append standard padding and return the 32-byte digest.
    #[must_use]
    pub const fn finalize(mut self) -> [u8; 32] {
        let mut offset = self.offset;
        self.buffer[offset] = 0x80;
        offset += 1;

        if offset > Self::LENGTH_OFFSET {
            self.buffer = memset(self.buffer, offset, 0, Self::BLOCK_SIZE - offset);
            self.state = Self::compress(self.state, &self.buffer, 0);
            offset = 0;
        }

        self.buffer = memset(self.buffer, offset, 0, Self::LENGTH_OFFSET - offset);
        self.buffer = store_u64_be(self.buffer, Self::LENGTH_OFFSET, self.length);
        self.state = Self::compress(self.state, &self.buffer, 0);

        let mut digest = [0; Self::DIGEST_SIZE];
        let mut i = 0;
        while i < self.state.len() {
            digest = store_u32_be(digest, i * Self::WORD_SIZE, self.state[i]);
            i += 1
        }

        digest
    }

    /// SHA compression function.
    ///
    /// Read a block at `offset` without allocating a temporary buffer.
    const fn compress(mut state: [u32; 8], buffer: &[u8], offset: usize) -> [u32; 8] {
        #[inline(always)]
        const fn ch(x: u32, y: u32, z: u32) -> u32 {
            (x & y) ^ ((!x) & z)
        }
        #[inline(always)]
        const fn maj(x: u32, y: u32, z: u32) -> u32 {
            (x & y) ^ (x & z) ^ (y & z)
        }
        #[inline(always)]
        const fn big_sigma0(x: u32) -> u32 {
            ((x >> 2) | (x << (<u32>::BITS - 2)))
                ^ ((x >> 13) | (x << (<u32>::BITS - 13)))
                ^ ((x >> 22) | (x << (<u32>::BITS - 22)))
        }
        #[inline(always)]
        const fn big_sigma1(x: u32) -> u32 {
            ((x >> 6) | (x << (<u32>::BITS - 6)))
                ^ ((x >> 11) | (x << (<u32>::BITS - 11)))
                ^ ((x >> 25) | (x << (<u32>::BITS - 25)))
        }
        #[inline(always)]
        const fn sigma0(x: u32) -> u32 {
            ((x >> 7) | (x << (<u32>::BITS - 7)))
                ^ ((x >> 18) | (x << (<u32>::BITS - 18)))
                ^ (x >> 3)
        }
        #[inline(always)]
        const fn sigma1(x: u32) -> u32 {
            ((x >> 17) | (x << (<u32>::BITS - 17)))
                ^ ((x >> 19) | (x << (<u32>::BITS - 19)))
                ^ (x >> 10)
        }

        let mut w: [u32; K256.len()] = [0; K256.len()];

        let mut i = 0;
        while i < 16 {
            w[i] = load_u32_be(buffer, offset + i * mem::size_of::<u32>());
            i += 1;
        }
        while i < K256.len() {
            w[i] = sigma1(w[i - 2])
                .wrapping_add(w[i - 7])
                .wrapping_add(sigma0(w[i - 15]))
                .wrapping_add(w[i - 16]);
            i += 1;
        }

        let mut a = state[0];
        let mut b = state[1];
        let mut c = state[2];
        let mut d = state[3];
        let mut e = state[4];
        let mut f = state[5];
        let mut g = state[6];
        let mut h = state[7];

        let mut i = 0;
        while i < K256.len() {
            let t1 = h
                .wrapping_add(big_sigma1(e))
                .wrapping_add(ch(e, f, g))
                .wrapping_add(K256[i])
                .wrapping_add(w[i]);
            let t2 = big_sigma0(a).wrapping_add(maj(a, b, c));

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);

            i += 1;
        }

        state[0] = state[0].wrapping_add(a);
        state[1] = state[1].wrapping_add(b);
        state[2] = state[2].wrapping_add(c);
        state[3] = state[3].wrapping_add(d);
        state[4] = state[4].wrapping_add(e);
        state[5] = state[5].wrapping_add(f);
        state[6] = state[6].wrapping_add(g);
        state[7] = state[7].wrapping_add(h);

        state
    }
}

#[inline(always)]
const fn memcpy<const N: usize>(
    mut dest: [u8; N],
    dest_offset: usize,
    src: &[u8],
    src_offset: usize,
    n: usize,
) -> [u8; N] {
    let mut i = 0;
    while i < n {
        dest[dest_offset + i] = src[src_offset + i];
        i += 1;
    }
    dest
}

#[inline(always)]
const fn memset<const N: usize>(mut dest: [u8; N], offset: usize, val: u8, n: usize) -> [u8; N] {
    let mut i = 0;
    while i < n {
        dest[offset + i] = val;
        i += 1;
    }
    dest
}

#[inline(always)]
const fn load_u32_be(src: &[u8], offset: usize) -> u32 {
    u32::from_be_bytes([
        src[offset],
        src[offset + 1],
        src[offset + 2],
        src[offset + 3],
    ])
}

#[inline(always)]
const fn store_u32_be<const N: usize>(dest: [u8; N], offset: usize, n: u32) -> [u8; N] {
    let bytes = u32::to_be_bytes(n);
    memcpy(dest, offset, &bytes, 0, bytes.len())
}

#[inline(always)]
const fn store_u64_be<const N: usize>(dest: [u8; N], offset: usize, n: u64) -> [u8; N] {
    let bytes = u64::to_be_bytes(n);
    memcpy(dest, offset, &bytes, 0, bytes.len())
}
