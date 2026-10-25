//! RFC 2104/4231 HMAC and RFC 5869 HKDF with caller-owned direct state.
use crate::{Error, INITIAL256, INITIAL512, Sha256, Sha512, compress256, compress512};
use subtle::ConstantTimeEq;
use zeroize::Zeroize;

macro_rules! hmac {
    ($prepared:ident, $stream:ident, $hash:ident, $digest:path, $compress:ident, $initial:ident, $word:ty, $block:expr, $size:expr) => {
        /// Reusable key-equivalent inner/outer chaining values; erases on drop.
        #[derive(Clone)]
        pub struct $prepared {
            inner: [$word; 8],
            outer: [$word; 8],
        }
        impl $prepared {
            pub fn new(key: &[u8]) -> Self {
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
            pub fn finalize(self) -> [u8; $size] {
                let mut digest = self.hash.clone().finalize();
                let mut outer = $hash::from_prefix(self.outer, $block);
                outer.update(&digest).expect("fixed digest length");
                digest.zeroize();
                outer.finalize()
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
    INITIAL512,
    u64,
    128,
    64
);

macro_rules! authenticate {
    ($prepared:ident, $size:expr) => {
        impl $prepared {
            pub fn tag(&self, input: &[u8]) -> [u8; $size] {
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

/// HKDF-SHA256 Expand context, holding a prepared PRK rather than original IKM.
pub struct HkdfSha256 {
    prk: PreparedHmacSha256,
}
impl HkdfSha256 {
    pub fn extract(salt: Option<&[u8]>, ikm: &[u8]) -> [u8; 32] {
        PreparedHmacSha256::new(salt.unwrap_or(&[0; 32])).tag(ikm)
    }
    pub fn extract_parts(salt: Option<&[u8]>, ikm: &[&[u8]]) -> Result<[u8; 32], Error> {
        let key = PreparedHmacSha256::new(salt.unwrap_or(&[0; 32]));
        let mut mac = key.stream();
        for part in ikm {
            mac.update(part)?;
        }
        Ok(mac.finalize())
    }
    pub fn new(salt: Option<&[u8]>, ikm: &[u8]) -> Self {
        let mut prk = Self::extract(salt, ikm);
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
        self.expand_parts(&[info], output)
    }
    pub fn expand_parts(&self, info: &[&[u8]], output: &mut [u8]) -> Result<(), Error> {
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
