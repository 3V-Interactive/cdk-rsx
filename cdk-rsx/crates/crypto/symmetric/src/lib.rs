//! Allocation-free symmetric primitives, detached AEADs and final NIST Ascon.
//! Callers supply nonces. Authentication failures clear the supplied body;
//! length preflight failures return before touching it.
#![no_std]
#![allow(deprecated)] // Pinned RustCrypto 0.8/0.10 uses generic-array 0.14.
#![cfg_attr(target_arch = "wasm64", feature(simd_wasm64))]

mod aead;
mod aes_candidates;
pub mod ascon;
mod block;
mod chacha;
mod chacha_cohort;
pub use chacha_cohort::{
    ChaChaCohortBackend, ChaChaCohortError, ChaChaKeySet, ChaChaOpenRecord, chachapoly_open_cohort,
};
mod chachapoly_wide;
pub use chachapoly_wide::{ChaCha20Poly1305Wide, ChaChaBackend, XChaCha20Poly1305Wide};
mod poly1305_wide;
mod polyval64;
pub use aead::{
    AES_GCM_BACKEND_MAX_AAD_BYTES, AES_GCM_MAX_BODY_BYTES, AES_GCM_SIV_MAX_AAD_BYTES,
    AES_GCM_SIV_MAX_BODY_BYTES, AES_GCM_STANDARD_MAX_AAD_BYTES,
    CHACHAPOLY1305_BACKEND_MAX_BODY_BYTES, CHACHAPOLY1305_RFC_MAX_BODY_BYTES,
};
pub use aead::{
    Aes128Gcm, Aes128GcmSiv, Aes256Gcm, Aes256GcmSiv, ChaCha20Poly1305, XChaCha20Poly1305,
};
pub use aes_candidates::{
    Aes128GcmPrepared64, Aes128GcmSivBatched, Aes256GcmPrepared64, Aes256GcmSivBatched,
};
pub use ascon::AsconAead128;
pub use block::{Aes128Key, Aes256Key, Poly1305Key, ghash, poly1305_tag, polyval};
pub use chacha::{
    ChaCha20Key, chacha20_block, chacha20_xor, chacha20_xor_reference, hchacha20, hchacha20_simd,
};
pub use poly1305_wide::Poly1305WideKey;
pub use polyval64::{GHashPrepared64, PolyvalPrepared64};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Authentication,
    MessageTooLong,
    InvalidCustomization,
}

#[cfg(test)]
extern crate std;
#[cfg(test)]
mod chacha_candidates_tests;
#[cfg(test)]
mod tests;
