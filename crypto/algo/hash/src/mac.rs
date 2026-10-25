//! RFC 2104/4231 HMAC and RFC 5869 HKDF with caller-owned direct state.
use crate::{Error, INITIAL256, INITIAL512, Sha256, Sha512, compress256, compress512};
use crate::{sha256::compress256_words, sha512::compress512_words};
use subtle::ConstantTimeEq;
use zeroize::Zeroize;
mod sha256_fixed;

macro_rules! hmac {
    ($prepared:ident, $stream:ident, $hash:ident, $digest:path, $compress:ident, $compress_words:ident, $initial:ident, $word:ty, $block:expr, $size:expr) => {
        /// Reusable key-equivalent inner/outer chaining values; erases on drop.
        #[derive(Clone)]
        pub struct $prepared {
            inner: [$word; 8],
            outer: [$word; 8],
        }
        impl $prepared {
            fn new_general(key: &[u8]) -> Self {
                let mut pad = [0x36u8; $block];
                if key.len() > $block {
                    let mut shortened = $digest(key);
                    for (a, b) in pad.iter_mut().zip(shortened.iter()) {
                        *a ^= *b;
                    }
                    shortened.zeroize();
                } else {
                    for (a, b) in pad.iter_mut().zip(key) {
                        *a ^= *b;
                    }
                }
                let mut inner = $initial;
                $compress(&mut inner, &pad);
                for byte in &mut pad {
                    *byte ^= 0x6a;
                }
                let mut outer = $initial;
                $compress(&mut outer, &pad);
                pad.zeroize();
                Self { inner, outer }
            }
            pub fn stream(&self) -> $stream {
                $stream {
                    hash: $hash::from_prefix(self.inner, $block),
                    outer: self.outer,
                }
            }
        }
        impl Drop for $prepared {
            fn drop(&mut self) {
                self.inner.zeroize();
                self.outer.zeroize();
            }
        }
        pub struct $stream {
            hash: $hash,
            outer: [$word; 8],
        }
        impl $stream {
            pub fn update(&mut self, input: &[u8]) -> Result<(), Error> {
                self.hash.update(input)
            }
            pub fn finalize(mut self) -> [u8; $size] {
                let words = self.hash.finalize_words();
                // HMAC's outer message always contains exactly one inner
                // digest. Its remaining schedule words are fixed padding and
                // length, so no second stream or digest byte round-trip is
                // needed. Both owned states still erase when self drops.
                $compress_words(
                    &mut self.outer,
                    [
                        words[0],
                        words[1],
                        words[2],
                        words[3],
                        words[4],
                        words[5],
                        words[6],
                        words[7],
                        1 << (<$word>::BITS - 1),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        (($block + $size) * 8) as $word,
                    ],
                );
                let mut output = [0; $size];
                for (word, bytes) in self.outer.iter().zip(output.chunks_exact_mut($size / 8)) {
                    bytes.copy_from_slice(&word.to_be_bytes());
                }
                output
            }
        }
        impl Drop for $stream {
            fn drop(&mut self) {
                self.outer.zeroize();
            }
        }
    };
}

// The macro shares only HMAC's construction, not different hash representations.
hmac!(
    PreparedHmacSha256,
    HmacSha256,
    Sha256,
    crate::sha256,
    compress256,
    compress256_words,
    INITIAL256,
    u32,
    64,
    32
);
hmac!(
    PreparedHmacSha512,
    HmacSha512,
    Sha512,
    crate::sha512,
    compress512,
    compress512_words,
    INITIAL512,
    u64,
    128,
    64
);

macro_rules! authenticate {
    ($prepared:ident, $size:expr) => {
        impl $prepared {
            fn tag_general(&self, input: &[u8]) -> [u8; $size] {
                let mut state = self.stream();
                state.update(input).expect("HMAC input bound");
                state.finalize()
            }
            pub fn verify(&self, input: &[u8], tag: &[u8; $size]) -> bool {
                bool::from(self.tag(input).ct_eq(tag))
            }
        }
    };
}
authenticate!(PreparedHmacSha256, 32);
authenticate!(PreparedHmacSha512, 64);

impl PreparedHmacSha512 {
    pub fn new(key: &[u8]) -> Self {
        Self::new_general(key)
    }
    pub fn tag(&self, input: &[u8]) -> [u8; 64] {
        self.tag_general(input)
    }
}

// RFC 5869's omitted salt is HashLen zero bytes. HMAC pads that key to a
// completely zero block, so its two prefixes are immutable algorithm constants.
// Evaluate the actual compression at compile time, without a runtime cache or
// a secret-dependent test for all-zero caller keys.
static EMPTY_SALT: PreparedHmacSha256 = PreparedHmacSha256 {
    inner: {
        let mut state = INITIAL256;
        compress256_words(&mut state, [0x36363636; 16]);
        state
    },
    outer: {
        let mut state = INITIAL256;
        compress256_words(&mut state, [0x5c5c5c5c; 16]);
        state
    },
};

/// HKDF-SHA256 Expand context, holding a prepared PRK rather than original IKM.
pub struct HkdfSha256 {
    prk: PreparedHmacSha256,
}
impl HkdfSha256 {
    pub fn extract(salt: Option<&[u8]>, ikm: &[u8]) -> [u8; 32] {
        match salt {
            Some(salt) => PreparedHmacSha256::new(salt).tag(ikm),
            None => EMPTY_SALT.tag(ikm),
        }
    }
    pub fn extract_parts(salt: Option<&[u8]>, ikm: &[&[u8]]) -> Result<[u8; 32], Error> {
        let owned = salt.map(PreparedHmacSha256::new);
        let key = owned.as_ref().unwrap_or(&EMPTY_SALT);
        let mut mac = key.stream();
        for part in ikm {
            mac.update(part)?;
        }
        Ok(mac.finalize())
    }
    pub fn new(salt: Option<&[u8]>, ikm: &[u8]) -> Self {
        if let Ok(ikm) = <&[u8; 32]>::try_from(ikm) {
            return match salt {
                Some(salt) => Self::from_prepared_salt(&PreparedHmacSha256::new(salt), ikm),
                None => Self::from_prepared_salt(&EMPTY_SALT, ikm),
            };
        }
        let mut prk = Self::extract(salt, ikm);
        let result = Self::from_prk(&prk);
        prk.zeroize();
        result
    }
    /// Extract with a salt whose HMAC prefixes were prepared by this caller.
    /// The salt context is key-equivalent secret state and erases on drop.
    pub fn from_prepared_salt(salt: &PreparedHmacSha256, ikm: &[u8]) -> Self {
        if let Ok(ikm) = <&[u8; 32]>::try_from(ikm) {
            // Extract's words are already the PRK's big-endian key words.
            // Prepare Expand directly, without a byte encode/decode round-trip.
            let mut prk = salt.tag_words32(ikm);
            let result = Self {
                prk: PreparedHmacSha256::from_key_words(&prk),
            };
            prk.zeroize();
            return result;
        }
        let mut prk = salt.tag(ikm);
        let result = Self::from_prk(&prk);
        prk.zeroize();
        result
    }
    pub fn from_prk(prk: &[u8; 32]) -> Self {
        Self {
            prk: PreparedHmacSha256::new(prk),
        }
    }
    /// Rejects oversized output before writing any byte. Empty output is valid.
    pub fn expand(&self, info: &[u8], output: &mut [u8]) -> Result<(), Error> {
        if output.len() <= 32 && info.len() <= 54 {
            if !output.is_empty() {
                let mut block = self.prk.tag_short_suffix(info, 1);
                output.copy_from_slice(&block[..output.len()]);
                block.zeroize();
            }
            return Ok(());
        }
        self.expand_parts_general(&[info], output)
    }
    pub fn expand_parts(&self, info: &[&[u8]], output: &mut [u8]) -> Result<(), Error> {
        if let [info] = info {
            return self.expand(info, output);
        }
        self.expand_parts_general(info, output)
    }
    fn expand_parts_general(&self, info: &[&[u8]], output: &mut [u8]) -> Result<(), Error> {
        if output.len() > 255 * 32 {
            return Err(Error::OutputTooLong);
        }
        let mut previous = [0u8; 32];
        for (i, part) in output.chunks_mut(32).enumerate() {
            let mut mac = self.prk.stream();
            if i != 0 {
                mac.update(&previous)?;
            }
            for bytes in info {
                mac.update(bytes)?;
            }
            mac.update(&[(i + 1) as u8])?;
            previous = mac.finalize();
            part.copy_from_slice(&previous[..part.len()]);
        }
        previous.zeroize();
        Ok(())
    }
}
