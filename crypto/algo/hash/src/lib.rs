//! Allocation-free hash, MAC and KDF building blocks. No state is serialized or
//! retained behind pointers. Callers own their buffers, keys and contexts.
#![no_std]
#![cfg_attr(
    all(target_arch = "wasm64", feature = "wasm-simd"),
    feature(simd_wasm64)
)]
#![allow(deprecated)] // Pinned RustCrypto 0.10 compression uses generic-array.

mod blake;
pub mod blake_candidates;
mod keccak;
mod mac;
mod sha256;
pub mod sha256_simd4;
pub mod sha256_sms4;
mod sha512;
pub mod user_kdf;

pub use blake::{Blake2s, Blake2sKey, blake2s, blake2s_keyed};
pub use blake3;
pub use keccak::{Keccak256, keccak256, keccak256_parts};
pub use mac::{HkdfSha256, HmacSha256, HmacSha512, PreparedHmacSha256, PreparedHmacSha512};
pub use sha256::{INITIAL256, Sha256, compress256, sha256};
pub use sha512::{INITIAL512, Sha512, compress512, sha384, sha512};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InputTooLong,
    OutputTooLong,
    InvalidKey,
}

pub fn sha256_parts(parts: &[&[u8]]) -> Result<[u8; 32], Error> {
    let mut hash = Sha256::new();
    for part in parts {
        hash.update(part)?;
    }
    Ok(hash.finalize())
}

/// Independently maintained upstream controls for tests and matched benchmarks.
pub mod baseline {
    use hmac::{Hmac, Mac};
    use sha2::{Digest, Sha256, Sha512};

    pub fn sha256(input: &[u8]) -> [u8; 32] {
        Sha256::digest(input).into()
    }
    pub fn sha512(input: &[u8]) -> [u8; 64] {
        Sha512::digest(input).into()
    }
    pub fn hmac_sha256(key: &[u8], input: &[u8]) -> [u8; 32] {
        let mut mac =
            <Hmac<Sha256> as Mac>::new_from_slice(key).expect("HMAC accepts any key length");
        mac.update(input);
        mac.finalize().into_bytes().into()
    }
    pub fn hmac_sha512(key: &[u8], input: &[u8]) -> [u8; 64] {
        let mut mac =
            <Hmac<Sha512> as Mac>::new_from_slice(key).expect("HMAC accepts any key length");
        mac.update(input);
        mac.finalize().into_bytes().into()
    }
    pub fn hkdf_sha256(
        salt: Option<&[u8]>,
        ikm: &[u8],
        info: &[u8],
        out: &mut [u8],
    ) -> Result<(), super::Error> {
        hkdf::Hkdf::<Sha256>::new(salt, ikm)
            .expand(info, out)
            .map_err(|_| super::Error::OutputTooLong)
    }
    pub fn hkdf_expand_sha256(
        prk: &[u8; 32],
        info: &[u8],
        out: &mut [u8],
    ) -> Result<(), super::Error> {
        hkdf::Hkdf::<Sha256>::from_prk(prk)
            .expect("full PRK")
            .expand(info, out)
            .map_err(|_| super::Error::OutputTooLong)
    }
    pub fn compress256(state: &mut [u32; 8], block: &[u8; 64]) {
        sha2::compress256(
            state,
            core::slice::from_ref(sha2::digest::generic_array::GenericArray::from_slice(block)),
        );
    }
    pub fn compress512(state: &mut [u64; 8], block: &[u8; 128]) {
        sha2::compress512(
            state,
            core::slice::from_ref(sha2::digest::generic_array::GenericArray::from_slice(block)),
        );
    }
}

#[cfg(test)]
extern crate std;
#[cfg(test)]
mod tests;
