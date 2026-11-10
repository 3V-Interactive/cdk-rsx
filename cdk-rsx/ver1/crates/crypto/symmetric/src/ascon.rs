//! Final NIST SP 800-232 only (little endian, final IVs).
// Mechanically adapted from ascon/ascon-c reference at
// 446347f21b209f3921c65ece70027c366cbe1693, CC0-1.0.
// Modified 2026-10-25: Rust slices, detached in-place buffers, zero-on-failure,
// owned key erasure, and an explicitly named unrolled-permutation candidate.
use subtle::ConstantTimeEq;
use zeroize::Zeroize;

const RC: [u8; 12] = [
    0xf0, 0xe1, 0xd2, 0xc3, 0xb4, 0xa5, 0x96, 0x87, 0x78, 0x69, 0x5a, 0x4b,
];
#[inline(always)]
fn round(s: &mut [u64; 5], c: u8) {
    let [mut x0, mut x1, mut x2, mut x3, mut x4] = *s;
    x2 ^= c as u64;
    x0 ^= x4;
    x4 ^= x3;
    x2 ^= x1;
    let mut t0 = x0 ^ (!x1 & x2);
    let mut t1 = x1 ^ (!x2 & x3);
    let mut t2 = x2 ^ (!x3 & x4);
    let mut t3 = x3 ^ (!x4 & x0);
    let t4 = x4 ^ (!x0 & x1);
    t1 ^= t0;
    t0 ^= t4;
    t3 ^= t2;
    t2 = !t2;
    s[0] = t0 ^ t0.rotate_right(19) ^ t0.rotate_right(28);
    s[1] = t1 ^ t1.rotate_right(61) ^ t1.rotate_right(39);
    s[2] = t2 ^ t2.rotate_right(1) ^ t2.rotate_right(6);
    s[3] = t3 ^ t3.rotate_right(10) ^ t3.rotate_right(17);
    s[4] = t4 ^ t4.rotate_right(7) ^ t4.rotate_right(41);
}
#[inline(always)]
fn permute<const UNROLLED: bool>(s: &mut [u64; 5], short: bool) {
    if UNROLLED {
        if !short {
            round(s, 0xf0);
            round(s, 0xe1);
            round(s, 0xd2);
            round(s, 0xc3);
        }
        round(s, 0xb4);
        round(s, 0xa5);
        round(s, 0x96);
        round(s, 0x87);
        round(s, 0x78);
        round(s, 0x69);
        round(s, 0x5a);
        round(s, 0x4b);
    } else {
        for &c in &RC[if short { 4 } else { 0 }..] {
            round(s, c);
        }
    }
}

struct State([u64; 5]);
impl Drop for State {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}
fn load(bytes: &[u8]) -> u64 {
    let mut word = 0;
    for (i, byte) in bytes.iter().enumerate() {
        word |= (*byte as u64) << (8 * i);
    }
    word
}
fn pad(s: &mut [u64; 5], index: usize) {
    s[index / 8] ^= 1u64 << (8 * (index % 8));
}

/// 128-bit key/nonce/tag, rate 16. Owns only two key words and erases on drop.
pub struct AsconAead128 {
    key: [u64; 2],
}
impl AsconAead128 {
    pub fn new(key: &[u8; 16]) -> Self {
        Self {
            key: [load(&key[..8]), load(&key[8..])],
        }
    }
    fn start<const U: bool>(&self, nonce: &[u8; 16], aad: &[u8]) -> State {
        let mut s = State([
            0x00001000808c0001,
            self.key[0],
            self.key[1],
            load(&nonce[..8]),
            load(&nonce[8..]),
        ]);
        permute::<U>(&mut s.0, false);
        s.0[3] ^= self.key[0];
        s.0[4] ^= self.key[1];
        if !aad.is_empty() {
            let mut blocks = aad.chunks_exact(16);
            for block in &mut blocks {
                s.0[0] ^= load(&block[..8]);
                s.0[1] ^= load(&block[8..]);
                permute::<U>(&mut s.0, true);
            }
            for (i, byte) in blocks.remainder().iter().enumerate() {
                s.0[i / 8] ^= (*byte as u64) << (8 * (i % 8));
            }
            pad(&mut s.0, blocks.remainder().len());
            permute::<U>(&mut s.0, true);
        }
        s.0[4] ^= 1u64 << 63;
        s
    }
    fn finish<const U: bool>(&self, s: &mut State) -> [u8; 16] {
        s.0[2] ^= self.key[0];
        s.0[3] ^= self.key[1];
        permute::<U>(&mut s.0, false);
        s.0[3] ^= self.key[0];
        s.0[4] ^= self.key[1];
        let mut tag = [0; 16];
        tag[..8].copy_from_slice(&s.0[3].to_le_bytes());
        tag[8..].copy_from_slice(&s.0[4].to_le_bytes());
        tag
    }
    fn seal_inner<const U: bool>(&self, nonce: &[u8; 16], aad: &[u8], body: &mut [u8]) -> [u8; 16] {
        let mut s = self.start::<U>(nonce, aad);
        let mut blocks = body.chunks_exact_mut(16);
        for block in &mut blocks {
            s.0[0] ^= load(&block[..8]);
            s.0[1] ^= load(&block[8..]);
            block[..8].copy_from_slice(&s.0[0].to_le_bytes());
            block[8..].copy_from_slice(&s.0[1].to_le_bytes());
            permute::<U>(&mut s.0, true);
        }
        let tail = blocks.into_remainder();
        for (i, byte) in tail.iter_mut().enumerate() {
            s.0[i / 8] ^= (*byte as u64) << (8 * (i % 8));
            *byte = (s.0[i / 8] >> (8 * (i % 8))) as u8;
        }
        pad(&mut s.0, tail.len());
        self.finish::<U>(&mut s)
    }
    fn open_inner<const U: bool>(
        &self,
        nonce: &[u8; 16],
        aad: &[u8],
        body: &mut [u8],
        tag: &[u8; 16],
    ) -> Result<(), crate::Error> {
        let mut s = self.start::<U>(nonce, aad);
        let mut blocks = body.chunks_exact_mut(16);
        for block in &mut blocks {
            let c0 = load(&block[..8]);
            let c1 = load(&block[8..]);
            block[..8].copy_from_slice(&(s.0[0] ^ c0).to_le_bytes());
            block[8..].copy_from_slice(&(s.0[1] ^ c1).to_le_bytes());
            s.0[0] = c0;
            s.0[1] = c1;
            permute::<U>(&mut s.0, true);
        }
        let tail = blocks.into_remainder();
        for (i, byte) in tail.iter_mut().enumerate() {
            let shift = 8 * (i % 8);
            let cipher = *byte;
            *byte ^= (s.0[i / 8] >> shift) as u8;
            s.0[i / 8] = (s.0[i / 8] & !(0xffu64 << shift)) | ((cipher as u64) << shift);
        }
        pad(&mut s.0, tail.len());
        let mut expected = self.finish::<U>(&mut s);
        let valid = bool::from(expected.ct_eq(tag));
        expected.zeroize();
        if valid {
            Ok(())
        } else {
            body.fill(0);
            Err(crate::Error::Authentication)
        }
    }
    pub fn seal(
        &self,
        nonce: &[u8; 16],
        aad: &[u8],
        body: &mut [u8],
    ) -> Result<[u8; 16], crate::Error> {
        Ok(self.seal_inner::<false>(nonce, aad, body))
    }
    pub fn open(
        &self,
        nonce: &[u8; 16],
        aad: &[u8],
        body: &mut [u8],
        tag: &[u8; 16],
    ) -> Result<(), crate::Error> {
        self.open_inner::<false>(nonce, aad, body, tag)
    }
    /// Same standardized algorithm, explicitly unrolled permutation candidate.
    pub fn seal_unrolled(
        &self,
        nonce: &[u8; 16],
        aad: &[u8],
        body: &mut [u8],
    ) -> Result<[u8; 16], crate::Error> {
        Ok(self.seal_inner::<true>(nonce, aad, body))
    }
    pub fn open_unrolled(
        &self,
        nonce: &[u8; 16],
        aad: &[u8],
        body: &mut [u8],
        tag: &[u8; 16],
    ) -> Result<(), crate::Error> {
        self.open_inner::<true>(nonce, aad, body, tag)
    }
}
impl Drop for AsconAead128 {
    fn drop(&mut self) {
        self.key.zeroize();
    }
}

fn absorb(s: &mut State, input: &[u8]) {
    let mut blocks = input.chunks_exact(8);
    for block in &mut blocks {
        s.0[0] ^= load(block);
        permute::<false>(&mut s.0, false);
    }
    s.0[0] ^= load(blocks.remainder());
    s.0[0] ^= 1u64 << (8 * blocks.remainder().len());
    permute::<false>(&mut s.0, false);
}
fn squeeze(s: &mut State, output: &mut [u8]) {
    let n = output.len();
    for (i, part) in output.chunks_mut(8).enumerate() {
        part.copy_from_slice(&s.0[0].to_le_bytes()[..part.len()]);
        if (i + 1) * 8 < n {
            permute::<false>(&mut s.0, false);
        }
    }
}
pub fn hash256(input: &[u8]) -> [u8; 32] {
    let mut s = State([0x0000080100cc0002, 0, 0, 0, 0]);
    permute::<false>(&mut s.0, false);
    absorb(&mut s, input);
    let mut out = [0; 32];
    squeeze(&mut s, &mut out);
    out
}
pub fn xof128(input: &[u8], output: &mut [u8]) {
    let mut s = State([0x0000080000cc0003, 0, 0, 0, 0]);
    permute::<false>(&mut s.0, false);
    absorb(&mut s, input);
    squeeze(&mut s, output);
}
pub fn cxof128(customization: &[u8], input: &[u8], output: &mut [u8]) -> Result<(), crate::Error> {
    if customization.len() > 256 {
        return Err(crate::Error::InvalidCustomization);
    }
    let mut s = State([0x0000080000cc0004, 0, 0, 0, 0]);
    permute::<false>(&mut s.0, false);
    s.0[0] ^= customization.len() as u64 * 8;
    permute::<false>(&mut s.0, false);
    absorb(&mut s, customization);
    absorb(&mut s, input);
    squeeze(&mut s, output);
    Ok(())
}
