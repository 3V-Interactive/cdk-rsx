use chacha20poly1305::aead::{AeadInPlace, KeyInit};

/// RFC 8439 permits counters 1..=u32::MAX for plaintext.
pub const CHACHAPOLY1305_RFC_MAX_BODY_BYTES: u64 = u32::MAX as u64 * 64;
/// The pinned chacha20 0.9.1 stream wrapper excludes its final counter block.
/// This backend limit is 64 bytes below RFC 8439's plaintext maximum.
pub const CHACHAPOLY1305_BACKEND_MAX_BODY_BYTES: u64 = (u32::MAX as u64 - 1) * 64;
/// NIST SP 800-38D 5.2.1.1: (2^39 - 256) bits, with the tag detached.
pub const AES_GCM_MAX_BODY_BYTES: u64 = (1u64 << 36) - 32;
/// NIST permits floor((2^64 - 1) / 8) AAD bytes. The pinned AES-GCM backend
/// deliberately supports only 2^36 bytes; keep that smaller range explicit.
pub const AES_GCM_STANDARD_MAX_AAD_BYTES: u64 = u64::MAX / 8;
pub const AES_GCM_BACKEND_MAX_AAD_BYTES: u64 = 1u64 << 36;
/// RFC 8452 section 6: both plaintext and AAD permit 2^36 bytes. The extra
/// 16 bytes in C_MAX describe a combined ciphertext+tag, not a detached body.
pub const AES_GCM_SIV_MAX_BODY_BYTES: u64 = 1u64 << 36;
pub const AES_GCM_SIV_MAX_AAD_BYTES: u64 = 1u64 << 36;

macro_rules! cipher {
    ($name:ident, $inner:ty, $key:expr, $nonce:expr, $body_limit:expr, $aad_limit:expr) => {
        pub struct $name($inner);
        impl $name {
            pub const MAX_BODY_BYTES: u64 = $body_limit;
            pub const MAX_AAD_BYTES: u64 = $aad_limit;

            /// Pure admission check. Lengths describe a detached body and AAD.
            /// u128 permits testing unreachable lengths without allocating data.
            #[inline(always)]
            pub const fn validate_lengths(
                body_bytes: u128,
                aad_bytes: u128,
            ) -> Result<(), crate::Error> {
                if body_bytes > Self::MAX_BODY_BYTES as u128
                    || aad_bytes > Self::MAX_AAD_BYTES as u128
                {
                    Err(crate::Error::MessageTooLong)
                } else {
                    Ok(())
                }
            }

            pub fn new(key: &[u8; $key]) -> Self {
                Self(<$inner>::new(key.into()))
            }
            pub fn seal(
                &self,
                nonce: &[u8; $nonce],
                aad: &[u8],
                body: &mut [u8],
            ) -> Result<[u8; 16], crate::Error> {
                Self::validate_lengths(body.len() as u128, aad.len() as u128)?;
                self.0
                    .encrypt_in_place_detached(nonce.into(), aad, body)
                    .map(Into::into)
                    .map_err(|_| crate::Error::MessageTooLong)
            }
            /// Bounds errors leave the body untouched. Authentication errors
            /// zero the complete body; never parse it before Ok.
            pub fn open(
                &self,
                nonce: &[u8; $nonce],
                aad: &[u8],
                body: &mut [u8],
                tag: &[u8; 16],
            ) -> Result<(), crate::Error> {
                Self::validate_lengths(body.len() as u128, aad.len() as u128)?;
                match self
                    .0
                    .decrypt_in_place_detached(nonce.into(), aad, body, tag.into())
                {
                    Ok(()) => Ok(()),
                    Err(_) => {
                        body.fill(0);
                        Err(crate::Error::Authentication)
                    }
                }
            }
        }
    };
}
cipher!(
    ChaCha20Poly1305,
    chacha20poly1305::ChaCha20Poly1305,
    32,
    12,
    CHACHAPOLY1305_BACKEND_MAX_BODY_BYTES,
    u64::MAX
);
cipher!(
    XChaCha20Poly1305,
    chacha20poly1305::XChaCha20Poly1305,
    32,
    24,
    CHACHAPOLY1305_BACKEND_MAX_BODY_BYTES,
    u64::MAX
);
cipher!(
    Aes128Gcm,
    aes_gcm::Aes128Gcm,
    16,
    12,
    AES_GCM_MAX_BODY_BYTES,
    AES_GCM_BACKEND_MAX_AAD_BYTES
);
cipher!(
    Aes256Gcm,
    aes_gcm::Aes256Gcm,
    32,
    12,
    AES_GCM_MAX_BODY_BYTES,
    AES_GCM_BACKEND_MAX_AAD_BYTES
);
cipher!(
    Aes128GcmSiv,
    aes_gcm_siv::Aes128GcmSiv,
    16,
    12,
    AES_GCM_SIV_MAX_BODY_BYTES,
    AES_GCM_SIV_MAX_AAD_BYTES
);
cipher!(
    Aes256GcmSiv,
    aes_gcm_siv::Aes256GcmSiv,
    32,
    12,
    AES_GCM_SIV_MAX_BODY_BYTES,
    AES_GCM_SIV_MAX_AAD_BYTES
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detached_length_preflight_checks_exact_supported_boundaries_without_allocating() {
        macro_rules! check {
            ($cipher:ty, $body:expr, $aad:expr) => {{
                let body = $body as u128;
                let aad = $aad as u128;
                assert_eq!(<$cipher>::validate_lengths(0, 0), Ok(()));
                assert_eq!(<$cipher>::validate_lengths(body - 1, aad - 1), Ok(()));
                assert_eq!(<$cipher>::validate_lengths(body, aad), Ok(()));
                assert_eq!(
                    <$cipher>::validate_lengths(body + 1, 0),
                    Err(crate::Error::MessageTooLong)
                );
                assert_eq!(
                    <$cipher>::validate_lengths(0, aad + 1),
                    Err(crate::Error::MessageTooLong)
                );
                assert_eq!(
                    <$cipher>::validate_lengths(u128::MAX, u128::MAX),
                    Err(crate::Error::MessageTooLong)
                );
            }};
        }
        check!(ChaCha20Poly1305, (1u64 << 38) - 128, u64::MAX);
        check!(XChaCha20Poly1305, (1u64 << 38) - 128, u64::MAX);
        check!(Aes128Gcm, (1u64 << 36) - 32, 1u64 << 36);
        check!(Aes256Gcm, (1u64 << 36) - 32, 1u64 << 36);
        check!(Aes128GcmSiv, 1u64 << 36, 1u64 << 36);
        check!(Aes256GcmSiv, 1u64 << 36, 1u64 << 36);
    }

    #[test]
    fn chacha_backend_and_standard_ranges_are_distinct() {
        assert_eq!(CHACHAPOLY1305_RFC_MAX_BODY_BYTES, 274_877_906_880);
        assert_eq!(CHACHAPOLY1305_BACKEND_MAX_BODY_BYTES, 274_877_906_816);
        assert_eq!(
            CHACHAPOLY1305_RFC_MAX_BODY_BYTES - CHACHAPOLY1305_BACKEND_MAX_BODY_BYTES,
            64
        );
        // The old AEAD guard admitted these final 63 bytes, then the stream
        // wrapper's infallible apply_keystream panicked instead of returning Err.
        for extra in 1..=63 {
            let length = CHACHAPOLY1305_BACKEND_MAX_BODY_BYTES as u128 + extra;
            assert_eq!(
                ChaCha20Poly1305::validate_lengths(length, 0),
                Err(crate::Error::MessageTooLong)
            );
            assert_eq!(
                XChaCha20Poly1305::validate_lengths(length, 0),
                Err(crate::Error::MessageTooLong)
            );
        }
        assert_eq!(
            ChaCha20Poly1305::validate_lengths(CHACHAPOLY1305_RFC_MAX_BODY_BYTES as u128, 0),
            Err(crate::Error::MessageTooLong)
        );
        assert_eq!(AES_GCM_STANDARD_MAX_AAD_BYTES, (1u64 << 61) - 1);
        assert!(AES_GCM_BACKEND_MAX_AAD_BYTES < AES_GCM_STANDARD_MAX_AAD_BYTES);
    }

    #[test]
    fn pinned_chacha_stream_window_is_probed_near_its_end_with_small_buffers() {
        use chacha20::cipher::{KeyIvInit, StreamCipher, StreamCipherSeek};
        macro_rules! probe {
            ($cipher:ty, $nonce:expr) => {{
                let start = (u32::MAX as u64 - 1) * 64;
                let mut stream = <$cipher>::new((&[3u8; 32]).into(), (&[7u8; $nonce]).into());
                stream.try_seek(start).unwrap();
                let mut block = [0x19; 64];
                stream.try_apply_keystream(&mut block).unwrap();
                let mut extra = [0x19; 1];
                assert!(stream.try_apply_keystream(&mut extra).is_err());
                assert_eq!(extra, [0x19; 1]);

                let mut stream = <$cipher>::new((&[3u8; 32]).into(), (&[7u8; $nonce]).into());
                stream.try_seek(start).unwrap();
                let mut oversized = [0x19; 65];
                assert!(stream.try_apply_keystream(&mut oversized).is_err());
                assert_eq!(oversized, [0x19; 65]);
            }};
        }
        probe!(chacha20::ChaCha20, 12);
        probe!(chacha20::XChaCha20, 24);
    }
}
