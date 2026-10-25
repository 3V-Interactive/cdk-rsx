use blake2::digest::{KeyInit, Mac};
use blake2::{Blake2s256, Blake2sMac256, Digest};
use subtle::ConstantTimeEq;

pub type Blake2s = Blake2s256;
pub fn blake2s(input: &[u8]) -> [u8; 32] {
    Blake2s256::digest(input).into()
}

/// Reusable BLAKE2s-256 keyed context. Keys are 0..=32 bytes per RFC 7693.
/// The underlying pinned crate does not promise complete erasure of all copies.
#[derive(Clone)]
pub struct Blake2sKey(Option<Blake2sMac256>);
impl Blake2sKey {
    pub fn new(key: &[u8]) -> Result<Self, crate::Error> {
        if key.is_empty() {
            return Ok(Self(None));
        }
        <Blake2sMac256 as KeyInit>::new_from_slice(key)
            .map(|mac| Self(Some(mac)))
            .map_err(|_| crate::Error::InvalidKey)
    }
    pub fn tag(&self, input: &[u8]) -> [u8; 32] {
        let Some(mut mac) = self.0.clone() else {
            return blake2s(input);
        };
        Mac::update(&mut mac, input);
        mac.finalize().into_bytes().into()
    }
    pub fn verify(&self, input: &[u8], tag: &[u8; 32]) -> bool {
        bool::from(self.tag(input).ct_eq(tag))
    }
}
pub fn blake2s_keyed(key: &[u8], input: &[u8]) -> Result<[u8; 32], crate::Error> {
    Ok(Blake2sKey::new(key)?.tag(input))
}
