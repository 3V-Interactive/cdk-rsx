//! Allocation-free symmetric primitives, detached AEADs and final NIST Ascon.
//! Callers supply nonces. Authentication failures clear the supplied body;
//! length preflight failures return before touching it.
#![no_std]
#![allow(deprecated)] // Pinned RustCrypto 0.8/0.10 uses generic-array 0.14.

mod aead;
pub mod ascon;
mod block;
mod chacha;
pub use aead::{
    AES_GCM_BACKEND_MAX_AAD_BYTES, AES_GCM_MAX_BODY_BYTES, AES_GCM_SIV_MAX_AAD_BYTES,
    AES_GCM_SIV_MAX_BODY_BYTES, AES_GCM_STANDARD_MAX_AAD_BYTES,
    CHACHAPOLY1305_BACKEND_MAX_BODY_BYTES, CHACHAPOLY1305_RFC_MAX_BODY_BYTES,
};
pub use aead::{
    Aes128Gcm, Aes128GcmSiv, Aes256Gcm, Aes256GcmSiv, ChaCha20Poly1305, XChaCha20Poly1305,
};
pub use ascon::AsconAead128;
pub use block::{Aes128Key, Aes256Key, Poly1305Key, ghash, poly1305_tag, polyval};
pub use chacha::{ChaCha20Key, chacha20_block, chacha20_xor, chacha20_xor_reference, hchacha20};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Authentication,
    MessageTooLong,
    InvalidCustomization,
}

#[cfg(test)]
extern crate std;
#[cfg(test)]
mod tests;
