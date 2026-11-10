//! Borrowed-buffer ChaCha/Poly1305 candidates. These leave the pinned wrappers
//! available as independent controls; IC qualification chooses a default.
use crate::{CHACHAPOLY1305_RFC_MAX_BODY_BYTES, ChaCha20Key, Error, Poly1305WideKey};
use subtle::ConstantTimeEq;
use zeroize::Zeroize;

/// Explicit execution candidates; all produce the same standard wire format.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChaChaBackend {
    Words,
    Simd,
    Simd4,
}
impl ChaChaBackend {
    fn xor(self, key: &ChaCha20Key, nonce: &[u8; 12], body: &mut [u8]) -> Result<(), Error> {
        match self {
            Self::Words => key.xor_words(nonce, 1, body),
            Self::Simd => key.xor_simd(nonce, 1, body),
            Self::Simd4 => key.xor_simd4(nonce, 1, body),
        }
    }
    fn poly_key(self, key: &ChaCha20Key, nonce: &[u8; 12]) -> Poly1305WideKey {
        let mut first = match self {
            Self::Words => key.block(nonce, 0),
            Self::Simd | Self::Simd4 => key.block_simd(nonce, 0),
        };
        let poly = Poly1305WideKey::new(first[..32].try_into().expect("one-time key"));
        first.zeroize();
        poly
    }
}

pub struct ChaCha20Poly1305Wide {
    key: ChaCha20Key,
    backend: ChaChaBackend,
}
impl ChaCha20Poly1305Wide {
    pub const MAX_BODY_BYTES: u64 = CHACHAPOLY1305_RFC_MAX_BODY_BYTES;
    pub const MAX_AAD_BYTES: u64 = u64::MAX;
    pub const fn validate_lengths(body_bytes: u128, aad_bytes: u128) -> Result<(), Error> {
        if body_bytes > Self::MAX_BODY_BYTES as u128 || aad_bytes > Self::MAX_AAD_BYTES as u128 {
            Err(Error::MessageTooLong)
        } else {
            Ok(())
        }
    }
    pub fn new(key: &[u8; 32], backend: ChaChaBackend) -> Self {
        Self {
            key: ChaCha20Key::new(key),
            backend,
        }
    }
    pub fn seal(&self, nonce: &[u8; 12], aad: &[u8], body: &mut [u8]) -> Result<[u8; 16], Error> {
        Self::validate_lengths(body.len() as u128, aad.len() as u128)?;
        let poly = self.backend.poly_key(&self.key, nonce);
        self.backend.xor(&self.key, nonce, body)?;
        Ok(poly.aead_tag(aad, body))
    }
    pub fn open(
        &self,
        nonce: &[u8; 12],
        aad: &[u8],
        body: &mut [u8],
        tag: &[u8; 16],
    ) -> Result<(), Error> {
        Self::validate_lengths(body.len() as u128, aad.len() as u128)?;
        let poly = self.backend.poly_key(&self.key, nonce);
        if bool::from(poly.aead_tag(aad, body).ct_eq(tag)) {
            self.backend.xor(&self.key, nonce, body)
        } else {
            body.fill(0);
            Err(Error::Authentication)
        }
    }
}

pub struct XChaCha20Poly1305Wide {
    key: ChaCha20Key,
    backend: ChaChaBackend,
}
impl XChaCha20Poly1305Wide {
    pub const MAX_BODY_BYTES: u64 = ChaCha20Poly1305Wide::MAX_BODY_BYTES;
    pub const MAX_AAD_BYTES: u64 = ChaCha20Poly1305Wide::MAX_AAD_BYTES;
    pub const fn validate_lengths(body_bytes: u128, aad_bytes: u128) -> Result<(), Error> {
        ChaCha20Poly1305Wide::validate_lengths(body_bytes, aad_bytes)
    }
    pub fn new(key: &[u8; 32], backend: ChaChaBackend) -> Self {
        Self {
            key: ChaCha20Key::new(key),
            backend,
        }
    }
    fn derived(&self, nonce: &[u8; 24]) -> (ChaCha20Poly1305Wide, [u8; 12]) {
        let mut subkey = self.key.hchacha(
            nonce[..16].try_into().expect("HChaCha nonce"),
            self.backend != ChaChaBackend::Words,
        );
        let cipher = ChaCha20Poly1305Wide::new(&subkey, self.backend);
        subkey.zeroize();
        let mut iv = [0; 12];
        iv[4..].copy_from_slice(&nonce[16..]);
        (cipher, iv)
    }
    pub fn seal(&self, nonce: &[u8; 24], aad: &[u8], body: &mut [u8]) -> Result<[u8; 16], Error> {
        Self::validate_lengths(body.len() as u128, aad.len() as u128)?;
        let (cipher, iv) = self.derived(nonce);
        cipher.seal(&iv, aad, body)
    }
    pub fn open(
        &self,
        nonce: &[u8; 24],
        aad: &[u8],
        body: &mut [u8],
        tag: &[u8; 16],
    ) -> Result<(), Error> {
        Self::validate_lengths(body.len() as u128, aad.len() as u128)?;
        let (cipher, iv) = self.derived(nonce);
        cipher.open(&iv, aad, body, tag)
    }
}
