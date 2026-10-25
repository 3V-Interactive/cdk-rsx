// Borrowed complete-block batching adapted from the SHA-512 Motoko plugin.
// Apache-2.0 WITH LLVM-exception; see MOTOKO-LICENSE and MOTOKO-NOTICE.
// Modified 2026-10-25: direct Rust context and single-block padding scratch.
use sha2::digest::generic_array::GenericArray;
use zeroize::Zeroize;

pub const INITIAL512: [u64; 8] = [
    0x6a09e667f3bcc908,
    0xbb67ae8584caa73b,
    0x3c6ef372fe94f82b,
    0xa54ff53a5f1d36f1,
    0x510e527fade682d1,
    0x9b05688c2b3e6c1f,
    0x1f83d9abfb41bd6b,
    0x5be0cd19137e2179,
];
const INITIAL384: [u64; 8] = [
    0xcbbb9d5dc1059ed8,
    0x629a292a367cd507,
    0x9159015a3070dd17,
    0x152fecd8f70e5939,
    0x67332667ffc00b31,
    0x8eb44a8768581511,
    0xdb0c2e0d64f98fa7,
    0x47b5481dbefa4fa4,
];

pub fn compress512(state: &mut [u64; 8], block: &[u8; 128]) {
    sha2::compress512(
        state,
        core::slice::from_ref(GenericArray::from_slice(block)),
    );
}

fn compress_blocks(state: &mut [u64; 8], bytes: &[u8]) {
    const {
        assert!(core::mem::size_of::<GenericArray<u8, sha2::digest::typenum::U128>>() == 128);
        assert!(core::mem::align_of::<GenericArray<u8, sha2::digest::typenum::U128>>() == 1);
    }
    debug_assert_eq!(bytes.len() % 128, 0);
    // Public compression's byte-array contract has size 128, alignment one.
    let blocks = unsafe { core::slice::from_raw_parts(bytes.as_ptr().cast(), bytes.len() / 128) };
    sha2::compress512(state, blocks);
}

#[derive(Clone)]
pub struct Sha512 {
    words: [u64; 8],
    length: u128,
    tail: [u8; 128],
}
impl Default for Sha512 {
    fn default() -> Self {
        Self::new()
    }
}
impl Sha512 {
    pub fn new() -> Self {
        Self::from_prefix(INITIAL512, 0)
    }
    pub(crate) fn from_prefix(words: [u64; 8], length: u128) -> Self {
        Self {
            words,
            length,
            tail: [0; 128],
        }
    }
    pub fn update(&mut self, mut input: &[u8]) -> Result<(), crate::Error> {
        let next = self
            .length
            .checked_add(input.len() as u128)
            .ok_or(crate::Error::InputTooLong)?;
        if next >= 1u128 << 125 {
            return Err(crate::Error::InputTooLong);
        }
        let used = self.length as usize % 128;
        self.length = next;
        if used != 0 {
            let take = input.len().min(128 - used);
            self.tail[used..used + take].copy_from_slice(&input[..take]);
            input = &input[take..];
            if used + take != 128 {
                return Ok(());
            }
            compress512(&mut self.words, &self.tail);
            self.tail.fill(0);
        }
        let full = input.len() / 128 * 128;
        if full != 0 {
            compress_blocks(&mut self.words, &input[..full]);
        }
        self.tail[..input.len() - full].copy_from_slice(&input[full..]);
        Ok(())
    }
    pub fn finalize(mut self) -> [u8; 64] {
        let used = self.length as usize % 128;
        self.tail[used] = 0x80;
        self.tail[used + 1..].fill(0);
        if used >= 112 {
            compress512(&mut self.words, &self.tail);
            self.tail.fill(0);
        }
        self.tail[112..].copy_from_slice(&(self.length << 3).to_be_bytes());
        compress512(&mut self.words, &self.tail);
        let mut out = [0; 64];
        for (word, bytes) in self.words.iter().zip(out.chunks_exact_mut(8)) {
            bytes.copy_from_slice(&word.to_be_bytes());
        }
        out
    }
    pub fn digest(&self) -> [u8; 64] {
        self.clone().finalize()
    }
    pub fn reset(&mut self) {
        *self = Self::new();
    }
}
impl Drop for Sha512 {
    fn drop(&mut self) {
        self.words.zeroize();
        self.length.zeroize();
        self.tail.zeroize();
    }
}
pub fn sha512(input: &[u8]) -> [u8; 64] {
    if input.is_empty() {
        // Preserve the plugin's FIPS 180-4 empty-input specialization.
        return [
            0xcf, 0x83, 0xe1, 0x35, 0x7e, 0xef, 0xb8, 0xbd, 0xf1, 0x54, 0x28, 0x50, 0xd6, 0x6d,
            0x80, 0x07, 0xd6, 0x20, 0xe4, 0x05, 0x0b, 0x57, 0x15, 0xdc, 0x83, 0xf4, 0xa9, 0x21,
            0xd3, 0x6c, 0xe9, 0xce, 0x47, 0xd0, 0xd1, 0x3c, 0x5d, 0x85, 0xf2, 0xb0, 0xff, 0x83,
            0x18, 0xd2, 0x87, 0x7e, 0xec, 0x2f, 0x63, 0xb9, 0x31, 0xbd, 0x47, 0x41, 0x7a, 0x81,
            0xa5, 0x38, 0x32, 0x7a, 0xf9, 0x27, 0xda, 0x3e,
        ];
    }
    let mut h = Sha512::new();
    h.update(input).expect("SHA-512 input bound");
    h.finalize()
}
pub fn sha384(input: &[u8]) -> [u8; 48] {
    if input.is_empty() {
        return [
            0x38, 0xb0, 0x60, 0xa7, 0x51, 0xac, 0x96, 0x38, 0x4c, 0xd9, 0x32, 0x7e, 0xb1, 0xb1,
            0xe3, 0x6a, 0x21, 0xfd, 0xb7, 0x11, 0x14, 0xbe, 0x07, 0x43, 0x4c, 0x0c, 0xc7, 0xbf,
            0x63, 0xf6, 0xe1, 0xda, 0x27, 0x4e, 0xde, 0xbf, 0xe7, 0x6f, 0x65, 0xfb, 0xd5, 0x1a,
            0xd2, 0xf1, 0x48, 0x98, 0xb9, 0x5b,
        ];
    }
    let mut h = Sha512::from_prefix(INITIAL384, 0);
    h.update(input).expect("SHA-384 input bound");
    h.finalize()[..48].try_into().expect("digest size")
}
