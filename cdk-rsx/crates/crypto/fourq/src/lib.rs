//! Research-only portable64 cofactor ECDH on FourQ.
//!
//! Upstream is unmaintained. This port has no production security or compiled
//! constant-time qualification. Variable-time public-point decoding/encoding
//! remains. Raw shared-coordinate output requires a transcript-bound KDF before
//! use; ECDH does not authenticate peers or provide forward secrecy by itself.
#![no_std]

pub const RESEARCH_ONLY: bool = true;
pub const KEY_BYTES: usize = 32;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    ZeroSecret,
    InvalidPublicKey,
    WeakSharedSecret,
}

unsafe extern "C" {
    fn rsx_fourq_validate(bytes: *const u8) -> i32;
    fn rsx_fourq_public(secret: *const u8, out: *mut u8) -> i32;
    fn rsx_fourq_agree(secret: *const u8, peer: *const u8, out: *mut u8) -> i32;
}

/// Caller-owned uniformly random scalar bytes. No Debug, Clone or implicit RNG.
pub struct SecretKey([u8; KEY_BYTES]);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PublicKey([u8; KEY_BYTES]);
pub struct SharedSecret([u8; KEY_BYTES]);

fn wipe(bytes: &mut [u8]) {
    for byte in bytes {
        // SAFETY: valid exclusive bytes; volatile prevents DSE.
        unsafe { core::ptr::write_volatile(byte, 0) };
    }
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
}
impl Drop for SecretKey {
    fn drop(&mut self) {
        wipe(&mut self.0)
    }
}
impl Drop for SharedSecret {
    fn drop(&mut self) {
        wipe(&mut self.0)
    }
}

impl SecretKey {
    pub fn from_bytes(bytes: [u8; KEY_BYTES]) -> Result<Self, Error> {
        if bytes.iter().all(|b| *b == 0) {
            return Err(Error::ZeroSecret);
        }
        Ok(Self(bytes))
    }
    pub fn public_key(&self) -> Result<PublicKey, Error> {
        let mut out = [0; KEY_BYTES];
        // SAFETY: exact live regions; adapter copies to aligned bounded scratch.
        if unsafe { rsx_fourq_public(self.0.as_ptr(), out.as_mut_ptr()) } == 1 {
            Ok(PublicKey(out))
        } else {
            Err(Error::WeakSharedSecret)
        }
    }
    pub fn agree(&self, peer: &PublicKey) -> Result<SharedSecret, Error> {
        let mut out = SharedSecret([0; KEY_BYTES]);
        // SAFETY: owned valid buffers, no retained pointers or heap allocations.
        if unsafe { rsx_fourq_agree(self.0.as_ptr(), peer.0.as_ptr(), out.0.as_mut_ptr()) } == 1 {
            Ok(out)
        } else {
            Err(Error::WeakSharedSecret)
        }
    }
}
impl PublicKey {
    /// Requires canonical compressed encoding and a non-neutral curve point.
    /// ECDH additionally clears the cofactor and rejects a neutral result.
    pub fn from_bytes(bytes: [u8; KEY_BYTES]) -> Result<Self, Error> {
        // SAFETY: exact live region, copied before all native word accesses.
        if unsafe { rsx_fourq_validate(bytes.as_ptr()) } == 1 {
            Ok(Self(bytes))
        } else {
            Err(Error::InvalidPublicKey)
        }
    }
    pub fn as_bytes(&self) -> &[u8; KEY_BYTES] {
        &self.0
    }
}
impl SharedSecret {
    pub fn as_bytes(&self) -> &[u8; KEY_BYTES] {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    unsafe extern "C" {
        fn rsx_fourq_upstream_doubling_test() -> i32;
    }
    #[test]
    fn upstream_known_answer() {
        assert_eq!(unsafe { rsx_fourq_upstream_doubling_test() }, 1);
    }
    #[test]
    fn symmetric_ecdh_and_checked_encodings() {
        for i in 1..=64u8 {
            let a = SecretKey::from_bytes([i; 32]).unwrap();
            let b = SecretKey::from_bytes([i ^ 0xa5; 32]).unwrap();
            let ap = a.public_key().unwrap();
            let bp = b.public_key().unwrap();
            assert_eq!(PublicKey::from_bytes(*ap.as_bytes()).unwrap(), ap);
            assert_eq!(
                a.agree(&bp).unwrap().as_bytes(),
                b.agree(&ap).unwrap().as_bytes()
            );
            let mut malformed = *bp.as_bytes();
            malformed[15] |= 128;
            assert_eq!(
                PublicKey::from_bytes(malformed).err(),
                Some(Error::InvalidPublicKey)
            );
        }
        assert_eq!(
            SecretKey::from_bytes([0; 32]).err(),
            Some(Error::ZeroSecret)
        );
        let mut neutral = [0; 32];
        neutral[0] = 1;
        assert!(PublicKey::from_bytes(neutral).is_err());
        assert!(PublicKey::from_bytes([255; 32]).is_err());
        let mut field_p = [255; 32];
        field_p[15] = 127;
        field_p[16..].fill(0);
        assert!(PublicKey::from_bytes(field_p).is_err());
        field_p[..16].fill(0);
        field_p[16..].fill(255);
        field_p[31] = 127;
        assert!(PublicKey::from_bytes(field_p).is_err());
        // A canonical small-order point may parse, but never yields a secret.
        if let Ok(small_order) = PublicKey::from_bytes([0; 32]) {
            let scalar = SecretKey::from_bytes([23; 32]).unwrap();
            assert!(scalar.agree(&small_order).is_err());
        }
    }
}
