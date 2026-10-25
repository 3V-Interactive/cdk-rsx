// Adapted from RustCrypto poly1305 0.8.0 src/backend/soft.rs,
// MIT OR Apache-2.0 (original poly1305-donna arithmetic).
// Source hash and licenses: provenance/rustcrypto.json and poly1305 licenses.
// Local changes: u64 26-bit limbs, retained 5*r, borrowed block input,
// distinct raw/padded updates and no generic-array/backend dispatch.
use subtle::ConstantTimeEq;
use zeroize::Zeroize;

const MASK: u64 = (1 << 26) - 1;

#[inline(always)]
fn load(bytes: &[u8]) -> u64 {
    u32::from_le_bytes(bytes[..4].try_into().expect("word")) as u64
}

/// Explicit widened-limb candidate. This is key-equivalent secret state.
/// Poly1305 keys are one-time keys: separate messages require separate keys.
pub struct Poly1305WideKey {
    r: [u64; 5],
    s: [u64; 4],
    pad: [u32; 4],
}
impl Poly1305WideKey {
    pub fn new(key: &[u8; 32]) -> Self {
        let r = [
            load(key) & 0x3ff_ffff,
            (load(&key[3..]) >> 2) & 0x3ff_ff03,
            (load(&key[6..]) >> 4) & 0x3ff_c0ff,
            (load(&key[9..]) >> 6) & 0x3f0_3fff,
            (load(&key[12..]) >> 8) & 0x00f_ffff,
        ];
        Self {
            s: [r[1] * 5, r[2] * 5, r[3] * 5, r[4] * 5],
            r,
            pad: core::array::from_fn(|i| load(&key[16 + i * 4..]) as u32),
        }
    }
    pub fn tag(&self, message: &[u8]) -> [u8; 16] {
        let mut state = State {
            key: self,
            h: [0; 5],
        };
        let mut chunks = message.chunks_exact(16);
        for chunk in &mut chunks {
            state.block(chunk, 1 << 24);
        }
        let tail = chunks.remainder();
        if !tail.is_empty() {
            let mut block = [0; 16];
            block[..tail.len()].copy_from_slice(tail);
            block[tail.len()] = 1;
            state.block(&block, 0);
            block.zeroize();
        }
        state.finish()
    }
    pub fn verify(&self, message: &[u8], tag: &[u8; 16]) -> bool {
        bool::from(self.tag(message).ct_eq(tag))
    }
    /// RFC 8439 AEAD framing: independent zero-padding of AAD/ciphertext,
    /// followed by their exact little-endian byte lengths.
    pub(crate) fn aead_tag(&self, aad: &[u8], ciphertext: &[u8]) -> [u8; 16] {
        let mut state = State {
            key: self,
            h: [0; 5],
        };
        state.padded(aad);
        state.padded(ciphertext);
        let mut lengths = [0; 16];
        lengths[..8].copy_from_slice(&(aad.len() as u64).to_le_bytes());
        lengths[8..].copy_from_slice(&(ciphertext.len() as u64).to_le_bytes());
        state.block(&lengths, 1 << 24);
        state.finish()
    }
}
impl Drop for Poly1305WideKey {
    fn drop(&mut self) {
        self.r.zeroize();
        self.s.zeroize();
        self.pad.zeroize();
    }
}

struct State<'a> {
    key: &'a Poly1305WideKey,
    h: [u64; 5],
}
impl State<'_> {
    fn padded(&mut self, bytes: &[u8]) {
        let mut chunks = bytes.chunks_exact(16);
        for chunk in &mut chunks {
            self.block(chunk, 1 << 24);
        }
        let tail = chunks.remainder();
        if !tail.is_empty() {
            let mut block = [0; 16];
            block[..tail.len()].copy_from_slice(tail);
            self.block(&block, 1 << 24);
            block.zeroize();
        }
    }
    #[inline(always)]
    fn block(&mut self, block: &[u8], hibit: u64) {
        let [r0, r1, r2, r3, r4] = self.key.r;
        let [s1, s2, s3, s4] = self.key.s;
        let h0 = self.h[0] + (load(block) & MASK);
        let h1 = self.h[1] + ((load(&block[3..]) >> 2) & MASK);
        let h2 = self.h[2] + ((load(&block[6..]) >> 4) & MASK);
        let h3 = self.h[3] + ((load(&block[9..]) >> 6) & MASK);
        let h4 = self.h[4] + ((load(&block[12..]) >> 8) | hibit);

        let d0 = h0 * r0 + h1 * s4 + h2 * s3 + h3 * s2 + h4 * s1;
        let d1 = h0 * r1 + h1 * r0 + h2 * s4 + h3 * s3 + h4 * s2 + (d0 >> 26);
        let d2 = h0 * r2 + h1 * r1 + h2 * r0 + h3 * s4 + h4 * s3 + (d1 >> 26);
        let d3 = h0 * r3 + h1 * r2 + h2 * r1 + h3 * r0 + h4 * s4 + (d2 >> 26);
        let d4 = h0 * r4 + h1 * r3 + h2 * r2 + h3 * r1 + h4 * r0 + (d3 >> 26);
        let h0 = (d0 & MASK) + (d4 >> 26) * 5;
        self.h = [
            h0 & MASK,
            (d1 & MASK) + (h0 >> 26),
            d2 & MASK,
            d3 & MASK,
            d4 & MASK,
        ];
    }

    fn finish(&self) -> [u8; 16] {
        let [mut h0, mut h1, mut h2, mut h3, mut h4] = self.h;
        h2 += h1 >> 26;
        h1 &= MASK;
        h3 += h2 >> 26;
        h2 &= MASK;
        h4 += h3 >> 26;
        h3 &= MASK;
        h0 += (h4 >> 26) * 5;
        h4 &= MASK;
        h1 += h0 >> 26;
        h0 &= MASK;

        let g0 = h0 + 5;
        let g1 = h1 + (g0 >> 26);
        let g2 = h2 + (g1 >> 26);
        let g3 = h3 + (g2 >> 26);
        let g4 = (h4 + (g3 >> 26)).wrapping_sub(1 << 26);
        let mask = (g4 >> 63).wrapping_sub(1);
        h0 = (h0 & !mask) | (g0 & MASK & mask);
        h1 = (h1 & !mask) | (g1 & MASK & mask);
        h2 = (h2 & !mask) | (g2 & MASK & mask);
        h3 = (h3 & !mask) | (g3 & MASK & mask);
        h4 = (h4 & !mask) | (g4 & mask);

        let words = [
            (h0 | h1 << 26) as u32,
            (h1 >> 6 | h2 << 20) as u32,
            (h2 >> 12 | h3 << 14) as u32,
            (h3 >> 18 | h4 << 8) as u32,
        ];
        let mut carry = 0u64;
        let mut tag = [0; 16];
        for (i, word) in words.iter().enumerate() {
            let f = *word as u64 + self.key.pad[i] as u64 + carry;
            tag[i * 4..i * 4 + 4].copy_from_slice(&(f as u32).to_le_bytes());
            carry = f >> 32;
        }
        tag
    }
}
impl Drop for State<'_> {
    fn drop(&mut self) {
        self.h.zeroize();
    }
}
