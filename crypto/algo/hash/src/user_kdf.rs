//! Fixed user-key protocols built from standard BLAKE3 modes.
//!
//! Derive-key: `derive_key("rsx.user-key.v1", secret32 || user_id32)` -> 32 bytes.
//! Both fields have exactly 32 bytes; the order and domain are protocol bytes.
//! This is a new protocol, not RFC 5869 HKDF or an RFC 9180 HPKE key schedule.
//! The keyed PRF below is a separate alternative for a uniformly random
//! 32-byte master key, not a raw X25519 shared secret or password.

use crate::blake_candidates::{self, Blake3DeriveKey};
use zeroize::Zeroize;

/// Frozen public application domain, also used as the keyed PRF prefix.
pub const USER_KEY_DOMAIN: &str = "rsx.user-key.v1";

/// Public output of `hash_derive_key_context(USER_KEY_DOMAIN)`. This is not
/// `hash(domain)` or a caller secret. Tests and the native example reproduce it.
const USER_CONTEXT_KEY: [u8; 32] = [
    0x68, 0x91, 0x95, 0xc7, 0xa6, 0xe3, 0x1f, 0x22, 0x26, 0x26, 0x33, 0x10, 0xd8, 0xe6, 0xc5, 0xbb,
    0xf8, 0x5e, 0x5c, 0x6c, 0x20, 0x4c, 0x94, 0x67, 0x25, 0x5b, 0xcd, 0x2b, 0x34, 0x68, 0xef, 0x50,
];

/// Retains only the public domain context. No user secret or result is cached.
pub struct Blake3UserKey(Blake3DeriveKey);

impl Blake3UserKey {
    /// A checked build-time public context constant; no preparation call.
    pub const fn fixed_public_domain() -> Self {
        Self(Blake3DeriveKey::from_context_key(USER_CONTEXT_KEY))
    }

    /// Hash the public domain now, for callers/benchmarks that prepare once
    /// inside the same call. This yields exactly the same protocol outputs.
    pub fn prepare_public_domain() -> Self {
        Self(Blake3DeriveKey::new(USER_KEY_DOMAIN))
    }

    pub fn derive(&self, secret: &[u8; 32], user_id: &[u8; 32]) -> [u8; 32] {
        let mut material = [0; 64];
        material[..32].copy_from_slice(secret);
        material[32..].copy_from_slice(user_id);
        let output = self.0.derive64(&material);
        material.zeroize();
        output
    }

    /// Four independent users, with four exact 64-byte stack inputs and
    /// caller-owned output slots. Wasm uses the existing four-lane SIMD kernel.
    pub fn derive4(
        &self,
        secrets: [&[u8; 32]; 4],
        user_ids: [&[u8; 32]; 4],
        outputs: &mut [[u8; 32]; 4],
    ) {
        let mut material = [[0; 64]; 4];
        for i in 0..4 {
            material[i][..32].copy_from_slice(secrets[i]);
            material[i][32..].copy_from_slice(user_ids[i]);
        }
        self.0
            .derive4(material.each_ref().map(|block| block.as_slice()), outputs);
        material.zeroize();
    }
}

/// Standard BLAKE3 derive-key, including public context hashing on every call.
/// Kept as the complete-mode control for the fixed-domain/packed helpers.
pub fn blake3_user_key_fresh(secret: &[u8; 32], user_id: &[u8; 32]) -> [u8; 32] {
    let mut material = [0; 64];
    material[..32].copy_from_slice(secret);
    material[32..].copy_from_slice(user_id);
    let output = blake3::derive_key(USER_KEY_DOMAIN, &material);
    material.zeroize();
    output
}

const PRF_MESSAGE_LEN: usize = USER_KEY_DOMAIN.len() + 32;
const _: () = assert!(PRF_MESSAGE_LEN == 47);

/// A distinct keyed-BLAKE3 PRF protocol: `keyed_hash(uniform_master32,
/// "rsx.user-key.v1" || user_id32)` -> 32 bytes. The key must already be
/// uniformly random; this function is not an extractor for raw DH material.
pub fn blake3_uniform_master_user_prf(master: &[u8; 32], user_id: &[u8; 32]) -> [u8; 32] {
    let mut block = [0; 64];
    block[..USER_KEY_DOMAIN.len()].copy_from_slice(USER_KEY_DOMAIN.as_bytes());
    block[USER_KEY_DOMAIN.len()..PRF_MESSAGE_LEN].copy_from_slice(user_id);
    let mut cv =
        core::array::from_fn(|i| u32::from_le_bytes(master[i * 4..i * 4 + 4].try_into().unwrap()));
    // Standard KEYED_HASH | CHUNK_START | CHUNK_END | ROOT, one short block.
    blake3::platform::Platform::detect().compress_in_place(
        &mut cv,
        &block,
        PRF_MESSAGE_LEN as u8,
        0,
        16 | 1 | 2 | 8,
    );
    let mut output = [0; 32];
    for (word, dest) in cv.iter().zip(output.chunks_exact_mut(4)) {
        dest.copy_from_slice(&word.to_le_bytes());
    }
    cv.zeroize();
    output
}

/// Four standard keyed-BLAKE3 PRFs under one uniformly random master. No
/// key-equivalent context survives this operation; every output is retained.
pub fn blake3_uniform_master_user_prf4(
    master: &[u8; 32],
    user_ids: [&[u8; 32]; 4],
    outputs: &mut [[u8; 32]; 4],
) {
    let mut messages = [[0; PRF_MESSAGE_LEN]; 4];
    for i in 0..4 {
        messages[i][..USER_KEY_DOMAIN.len()].copy_from_slice(USER_KEY_DOMAIN.as_bytes());
        messages[i][USER_KEY_DOMAIN.len()..].copy_from_slice(user_ids[i]);
    }
    blake_candidates::blake3_keyed_hash4(
        [master; 4],
        messages.each_ref().map(|block| block.as_slice()),
        outputs,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference(secret: &[u8; 32], id: &[u8; 32]) -> [u8; 32] {
        let mut material = [0; 64];
        material[..32].copy_from_slice(secret);
        material[32..].copy_from_slice(id);
        let mut state = blake3::Hasher::new_derive_key_portable(USER_KEY_DOMAIN);
        // Independent streaming call shape exercises the exact 32/32 split.
        state.update(&material[..32]).update(&material[32..]);
        *state.finalize().as_bytes()
    }

    fn prf_reference(master: &[u8; 32], id: &[u8; 32]) -> [u8; 32] {
        let mut state = blake3::Hasher::new_keyed_portable(master);
        state.update(USER_KEY_DOMAIN.as_bytes()).update(id);
        *state.finalize().as_bytes()
    }

    #[test]
    fn public_context_constant_is_the_standard_derive_context_hash() {
        assert_eq!(
            USER_CONTEXT_KEY,
            blake3::hazmat::hash_derive_key_context(USER_KEY_DOMAIN)
        );
        assert_ne!(
            USER_CONTEXT_KEY,
            *blake3::hash(USER_KEY_DOMAIN.as_bytes()).as_bytes()
        );
    }

    #[test]
    fn every_secret_and_user_id_bit_matches_standard_modes() {
        let fixed = Blake3UserKey::fixed_public_domain();
        let in_call = Blake3UserKey::prepare_public_domain();
        for bit in 0..=256 {
            let secrets: [[u8; 32]; 4] = core::array::from_fn(|lane| {
                let mut secret = [if lane % 2 == 0 { 0 } else { 0xff }; 32];
                if bit < 256 {
                    secret[bit / 8] ^= 1 << (bit % 8);
                }
                secret
            });
            let ids: [[u8; 32]; 4] = core::array::from_fn(|lane| {
                let mut id = [if lane < 2 { 0 } else { 0xff }; 32];
                if bit < 256 {
                    id[(255 - bit) / 8] ^= 1 << ((255 - bit) % 8);
                }
                id
            });
            let mut outputs = [[0; 32]; 4];
            fixed.derive4(secrets.each_ref(), ids.each_ref(), &mut outputs);
            for lane in 0..4 {
                let expected = reference(&secrets[lane], &ids[lane]);
                assert_eq!(outputs[lane], expected);
                assert_eq!(fixed.derive(&secrets[lane], &ids[lane]), expected);
                assert_eq!(in_call.derive(&secrets[lane], &ids[lane]), expected);
                assert_eq!(blake3_user_key_fresh(&secrets[lane], &ids[lane]), expected);
            }
            in_call.derive4(secrets.each_ref(), ids.each_ref(), &mut outputs);
            for lane in 0..4 {
                assert_eq!(outputs[lane], reference(&secrets[lane], &ids[lane]));
            }
            let master = secrets[0];
            blake3_uniform_master_user_prf4(&master, ids.each_ref(), &mut outputs);
            for lane in 0..4 {
                assert_eq!(outputs[lane], prf_reference(&master, &ids[lane]));
                assert_eq!(
                    blake3_uniform_master_user_prf(&master, &ids[lane]),
                    outputs[lane]
                );
            }
        }
    }

    #[test]
    fn fixed_fields_keep_order_and_last_bytes() {
        let key = Blake3UserKey::fixed_public_domain();
        let secret = [0x37; 32];
        let mut id = [0x29; 32];
        let original = key.derive(&secret, &id);
        id[31] ^= 1;
        assert_ne!(original, key.derive(&secret, &id));
        assert_ne!(original, key.derive(&[0x29; 32], &secret));
        assert_ne!(
            original,
            blake3_uniform_master_user_prf(&secret, &[0x29; 32])
        );
    }
}
