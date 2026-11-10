// Borrowed complete-block batching adapted from the SHA-512 Motoko plugin.
// Apache-2.0 WITH LLVM-exception; see MOTOKO-LICENSE and MOTOKO-NOTICE.
// Modified 2026-10-25: direct Rust context, scalar rolling-schedule compression
// and single-block padding scratch. SHA-512 operations/constants: FIPS 180-4.
// The scalar round structure follows this crate's SHA-256 kernel.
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

#[inline(always)]
fn sigma0(x: u64) -> u64 {
    x.rotate_right(1) ^ x.rotate_right(8) ^ (x >> 7)
}

#[inline(always)]
fn sigma1(x: u64) -> u64 {
    x.rotate_right(19) ^ x.rotate_right(61) ^ (x >> 6)
}

// Keep the hash state and rolling schedule in Wasm locals across blocks.
#[inline(always)]
pub fn compress512(state: &mut [u64; 8], block: &[u8; 128]) {
    let mut w = [0u64; 16];
    for (word, bytes) in w.iter_mut().zip(block.chunks_exact(8)) {
        *word = u64::from_be_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]);
    }
    compress512_words(state, w);
}

// The word carrier also serves HMAC's fixed outer block without serializing
// the inner digest to bytes only to decode those bytes again.
#[inline(always)]
pub(crate) fn compress512_words(state: &mut [u64; 8], mut w: [u64; 16]) {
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
            let s1 = $e.rotate_right(14) ^ $e.rotate_right(18) ^ $e.rotate_right(41);
            let choose = $g ^ ($e & ($f ^ $g));
            let t1 = $h
                .wrapping_add(s1)
                .wrapping_add(choose)
                .wrapping_add($k)
                .wrapping_add(w[$i & 15]);
            let s0 = $a.rotate_right(28) ^ $a.rotate_right(34) ^ $a.rotate_right(39);
            // The previous round's a ^ b becomes this round's b ^ c, so
            // LLVM can reuse that XOR instead of recomputing it.
            let majority = (($a ^ $b) & ($b ^ $c)) ^ $b;
            $d = $d.wrapping_add(t1);
            $h = t1.wrapping_add(s0).wrapping_add(majority);
        }};
    }

    round!(0, a, b, c, d, e, f, g, h, 0x428a2f98d728ae22);
    round!(1, h, a, b, c, d, e, f, g, 0x7137449123ef65cd);
    round!(2, g, h, a, b, c, d, e, f, 0xb5c0fbcfec4d3b2f);
    round!(3, f, g, h, a, b, c, d, e, 0xe9b5dba58189dbbc);
    round!(4, e, f, g, h, a, b, c, d, 0x3956c25bf348b538);
    round!(5, d, e, f, g, h, a, b, c, 0x59f111f1b605d019);
    round!(6, c, d, e, f, g, h, a, b, 0x923f82a4af194f9b);
    round!(7, b, c, d, e, f, g, h, a, 0xab1c5ed5da6d8118);
    round!(8, a, b, c, d, e, f, g, h, 0xd807aa98a3030242);
    round!(9, h, a, b, c, d, e, f, g, 0x12835b0145706fbe);
    round!(10, g, h, a, b, c, d, e, f, 0x243185be4ee4b28c);
    round!(11, f, g, h, a, b, c, d, e, 0x550c7dc3d5ffb4e2);
    round!(12, e, f, g, h, a, b, c, d, 0x72be5d74f27b896f);
    round!(13, d, e, f, g, h, a, b, c, 0x80deb1fe3b1696b1);
    round!(14, c, d, e, f, g, h, a, b, 0x9bdc06a725c71235);
    round!(15, b, c, d, e, f, g, h, a, 0xc19bf174cf692694);
    round!(16, a, b, c, d, e, f, g, h, 0xe49b69c19ef14ad2);
    round!(17, h, a, b, c, d, e, f, g, 0xefbe4786384f25e3);
    round!(18, g, h, a, b, c, d, e, f, 0x0fc19dc68b8cd5b5);
    round!(19, f, g, h, a, b, c, d, e, 0x240ca1cc77ac9c65);
    round!(20, e, f, g, h, a, b, c, d, 0x2de92c6f592b0275);
    round!(21, d, e, f, g, h, a, b, c, 0x4a7484aa6ea6e483);
    round!(22, c, d, e, f, g, h, a, b, 0x5cb0a9dcbd41fbd4);
    round!(23, b, c, d, e, f, g, h, a, 0x76f988da831153b5);
    round!(24, a, b, c, d, e, f, g, h, 0x983e5152ee66dfab);
    round!(25, h, a, b, c, d, e, f, g, 0xa831c66d2db43210);
    round!(26, g, h, a, b, c, d, e, f, 0xb00327c898fb213f);
    round!(27, f, g, h, a, b, c, d, e, 0xbf597fc7beef0ee4);
    round!(28, e, f, g, h, a, b, c, d, 0xc6e00bf33da88fc2);
    round!(29, d, e, f, g, h, a, b, c, 0xd5a79147930aa725);
    round!(30, c, d, e, f, g, h, a, b, 0x06ca6351e003826f);
    round!(31, b, c, d, e, f, g, h, a, 0x142929670a0e6e70);
    round!(32, a, b, c, d, e, f, g, h, 0x27b70a8546d22ffc);
    round!(33, h, a, b, c, d, e, f, g, 0x2e1b21385c26c926);
    round!(34, g, h, a, b, c, d, e, f, 0x4d2c6dfc5ac42aed);
    round!(35, f, g, h, a, b, c, d, e, 0x53380d139d95b3df);
    round!(36, e, f, g, h, a, b, c, d, 0x650a73548baf63de);
    round!(37, d, e, f, g, h, a, b, c, 0x766a0abb3c77b2a8);
    round!(38, c, d, e, f, g, h, a, b, 0x81c2c92e47edaee6);
    round!(39, b, c, d, e, f, g, h, a, 0x92722c851482353b);
    round!(40, a, b, c, d, e, f, g, h, 0xa2bfe8a14cf10364);
    round!(41, h, a, b, c, d, e, f, g, 0xa81a664bbc423001);
    round!(42, g, h, a, b, c, d, e, f, 0xc24b8b70d0f89791);
    round!(43, f, g, h, a, b, c, d, e, 0xc76c51a30654be30);
    round!(44, e, f, g, h, a, b, c, d, 0xd192e819d6ef5218);
    round!(45, d, e, f, g, h, a, b, c, 0xd69906245565a910);
    round!(46, c, d, e, f, g, h, a, b, 0xf40e35855771202a);
    round!(47, b, c, d, e, f, g, h, a, 0x106aa07032bbd1b8);
    round!(48, a, b, c, d, e, f, g, h, 0x19a4c116b8d2d0c8);
    round!(49, h, a, b, c, d, e, f, g, 0x1e376c085141ab53);
    round!(50, g, h, a, b, c, d, e, f, 0x2748774cdf8eeb99);
    round!(51, f, g, h, a, b, c, d, e, 0x34b0bcb5e19b48a8);
    round!(52, e, f, g, h, a, b, c, d, 0x391c0cb3c5c95a63);
    round!(53, d, e, f, g, h, a, b, c, 0x4ed8aa4ae3418acb);
    round!(54, c, d, e, f, g, h, a, b, 0x5b9cca4f7763e373);
    round!(55, b, c, d, e, f, g, h, a, 0x682e6ff3d6b2b8a3);
    round!(56, a, b, c, d, e, f, g, h, 0x748f82ee5defb2fc);
    round!(57, h, a, b, c, d, e, f, g, 0x78a5636f43172f60);
    round!(58, g, h, a, b, c, d, e, f, 0x84c87814a1f0ab72);
    round!(59, f, g, h, a, b, c, d, e, 0x8cc702081a6439ec);
    round!(60, e, f, g, h, a, b, c, d, 0x90befffa23631e28);
    round!(61, d, e, f, g, h, a, b, c, 0xa4506cebde82bde9);
    round!(62, c, d, e, f, g, h, a, b, 0xbef9a3f7b2c67915);
    round!(63, b, c, d, e, f, g, h, a, 0xc67178f2e372532b);
    round!(64, a, b, c, d, e, f, g, h, 0xca273eceea26619c);
    round!(65, h, a, b, c, d, e, f, g, 0xd186b8c721c0c207);
    round!(66, g, h, a, b, c, d, e, f, 0xeada7dd6cde0eb1e);
    round!(67, f, g, h, a, b, c, d, e, 0xf57d4f7fee6ed178);
    round!(68, e, f, g, h, a, b, c, d, 0x06f067aa72176fba);
    round!(69, d, e, f, g, h, a, b, c, 0x0a637dc5a2c898a6);
    round!(70, c, d, e, f, g, h, a, b, 0x113f9804bef90dae);
    round!(71, b, c, d, e, f, g, h, a, 0x1b710b35131c471b);
    round!(72, a, b, c, d, e, f, g, h, 0x28db77f523047d84);
    round!(73, h, a, b, c, d, e, f, g, 0x32caab7b40c72493);
    round!(74, g, h, a, b, c, d, e, f, 0x3c9ebe0a15c9bebc);
    round!(75, f, g, h, a, b, c, d, e, 0x431d67c49c100d4c);
    round!(76, e, f, g, h, a, b, c, d, 0x4cc5d4becb3e42b6);
    round!(77, d, e, f, g, h, a, b, c, 0x597f299cfc657e2a);
    round!(78, c, d, e, f, g, h, a, b, 0x5fcb6fab3ad6faec);
    round!(79, b, c, d, e, f, g, h, a, 0x6c44198c4a475817);

    for (current, next) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
        *current = current.wrapping_add(next);
    }
}

// Keep each block borrowed, with the compression rounds in the same loop body.
fn compress_blocks(state: &mut [u64; 8], bytes: &[u8]) {
    debug_assert_eq!(bytes.len() % 128, 0);
    for block in bytes.chunks_exact(128) {
        compress512(state, block.try_into().expect("full block"));
    }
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
            // Future updates overwrite the next live prefix; finalize writes
            // every padding byte. Drop still erases the entire owned buffer.
        }
        let full = input.len() / 128 * 128;
        if full != 0 {
            compress_blocks(&mut self.words, &input[..full]);
        }
        self.tail[..input.len() - full].copy_from_slice(&input[full..]);
        Ok(())
    }
    pub(crate) fn finalize_words(&mut self) -> &[u64; 8] {
        let used = self.length as usize % 128;
        self.tail[used] = 0x80;
        self.tail[used + 1..].fill(0);
        if used >= 112 {
            compress512(&mut self.words, &self.tail);
            self.tail.fill(0);
        }
        self.tail[112..].copy_from_slice(&(self.length << 3).to_be_bytes());
        compress512(&mut self.words, &self.tail);
        &self.words
    }
    pub fn finalize(mut self) -> [u8; 64] {
        let words = self.finalize_words();
        let mut out = [0; 64];
        for (word, bytes) in words.iter().zip(out.chunks_exact_mut(8)) {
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
