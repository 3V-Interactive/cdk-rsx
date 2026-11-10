use super::*;
use crate::{
    blake3,
    user_kdf::{Blake3UserKey, USER_KEY_DOMAIN},
};

fn reference(secret: &[u8; 32], user_id: &[u8; 32]) -> [u8; 32] {
    let mut state = blake3::Hasher::new_derive_key_portable(USER_KEY_DOMAIN);
    state.update(secret);
    state.update(user_id);
    *state.finalize().as_bytes()
}

#[test]
fn public_words_and_single_block_flags_are_standard_derive_key() {
    let mut bytes = [0; 32];
    for (word, output) in CONTEXT_WORDS.iter().zip(bytes.chunks_exact_mut(4)) {
        output.copy_from_slice(&word.to_le_bytes());
    }
    assert_eq!(
        bytes,
        blake3::hazmat::hash_derive_key_context(USER_KEY_DOMAIN)
    );
    assert_eq!(FLAGS, 75);
    assert_eq!(USER_KEY_DOMAIN.as_bytes(), b"rsx.user-key.v1");
}

#[test]
fn every_secret_and_id_bit_matches_portable_stream_and_existing_simd_path() {
    let baseline = Blake3UserKey::fixed_public_domain();
    for bit in 0..=256 {
        let mut secrets = [[0; 32], [255; 32], [73; 32], [0xa5; 32]];
        let mut ids = [[255; 32], [0; 32], [0x5a; 32], [132; 32]];
        if bit < 256 {
            for lane in 0..4 {
                secrets[lane][bit / 8] ^= 1 << (bit % 8);
                ids[lane][(255 - bit) / 8] ^= 1 << ((255 - bit) % 8);
            }
        }
        let mut expected = [[0; 32]; 4];
        baseline.derive4(secrets.each_ref(), ids.each_ref(), &mut expected);
        let mut output = [[0; 32]; 4];
        derive4(secrets.each_ref(), ids.each_ref(), &mut output);
        for lane in 0..4 {
            assert_eq!(output[lane], reference(&secrets[lane], &ids[lane]));
            assert_eq!(output[lane], expected[lane]);
        }
    }
}

#[test]
fn changed_next_call_and_one_changed_lane_do_not_reuse_user_results() {
    let mut seed = 0x83ab_2071_9251_680fu64;
    let mut next = || {
        core::array::from_fn(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed as u8
        })
    };
    for _ in 0..256 {
        let mut secrets = core::array::from_fn(|_| next());
        let mut ids = core::array::from_fn(|_| next());
        let mut old = [[0; 32]; 4];
        derive4(secrets.each_ref(), ids.each_ref(), &mut old);
        for changed_lane in 0..4 {
            let mut changed = [[0; 32]; 4];
            secrets[changed_lane][31] ^= 0x80;
            ids[changed_lane][15] ^= 1;
            derive4(secrets.each_ref(), ids.each_ref(), &mut changed);
            for lane in 0..4 {
                assert_eq!(changed[lane], reference(&secrets[lane], &ids[lane]));
                if lane == changed_lane {
                    assert_ne!(changed[lane], old[lane]);
                } else {
                    assert_eq!(changed[lane], old[lane]);
                }
            }
            old = changed;
        }
    }
}

#[test]
fn caller_application_contexts_and_changed_calls_match_standard_derive_key() {
    use crate::blake_candidates::Blake3DeriveKey;
    use std::{string::String, vec::Vec};

    let contexts: Vec<String> = [0usize, 16, 63, 64, 129]
        .into_iter()
        .map(|len| core::iter::repeat_n((b'a' + (len % 17) as u8) as char, len).collect())
        .chain([String::from("com.example.application user-key purpose v1")])
        .collect();
    let mut seed = 0xa4e9_60b1_735c_822fu64;
    let mut next = || {
        core::array::from_fn(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed as u8
        })
    };
    for application_domain in contexts {
        let context = Blake3DeriveKey::new(&application_domain);
        for _ in 0..32 {
            let mut secrets = core::array::from_fn(|_| next());
            let mut ids = core::array::from_fn(|_| next());
            let mut previous = [[0; 32]; 4];
            for call in 0..2 {
                if call != 0 {
                    for lane in 0..4 {
                        secrets[lane][31] ^= 0x80;
                        ids[lane][15] ^= 1;
                    }
                }
                let mut actual = [[0; 32]; 4];
                context.derive_parts4(secrets.each_ref(), ids.each_ref(), &mut actual);
                let material: [[u8; 64]; 4] = core::array::from_fn(|lane| {
                    let mut bytes = [0; 64];
                    bytes[..32].copy_from_slice(&secrets[lane]);
                    bytes[32..].copy_from_slice(&ids[lane]);
                    bytes
                });
                let mut generic = [[0; 32]; 4];
                context.derive4(material.each_ref().map(|m| m.as_slice()), &mut generic);
                for lane in 0..4 {
                    let mut standard = blake3::Hasher::new_derive_key_portable(&application_domain);
                    standard.update(&secrets[lane]).update(&ids[lane]);
                    assert_eq!(actual[lane], *standard.finalize().as_bytes());
                    assert_eq!(actual[lane], generic[lane]);
                    assert_eq!(
                        actual[lane],
                        blake3::derive_key(&application_domain, &material[lane])
                    );
                    if call != 0 {
                        assert_ne!(actual[lane], previous[lane]);
                    }
                }
                previous = actual;
            }
        }
    }
}

#[test]
fn exact_hundred_distinct_keys_messages_and_users_match_portable_references() {
    use crate::blake_candidates::{Blake3DeriveKey, blake3_hash4, blake3_keyed_hash4};
    use std::{vec, vec::Vec};

    let keys: [[u8; 32]; 100] = core::array::from_fn(|i| {
        core::array::from_fn(|j| (i as u8).wrapping_mul(41).wrapping_add(j as u8))
    });
    let ids: [[u8; 32]; 100] = core::array::from_fn(|i| {
        core::array::from_fn(|j| (i as u8).wrapping_mul(97).wrapping_sub(j as u8))
    });
    let domain = "com.example.r8 distinct user derivation";
    let context = Blake3DeriveKey::new(domain);
    for start in (0..100).step_by(4) {
        let secrets = core::array::from_fn(|i| &keys[start + i]);
        let users = core::array::from_fn(|i| &ids[start + i]);
        let mut fixed = [[0xa5; 32]; 4];
        let mut contextual = [[0x5a; 32]; 4];
        derive4(secrets, users, &mut fixed);
        context.derive_parts4(secrets, users, &mut contextual);
        for lane in 0..4 {
            assert_eq!(fixed[lane], reference(secrets[lane], users[lane]));
            let mut portable = blake3::Hasher::new_derive_key_portable(domain);
            portable.update(secrets[lane]).update(users[lane]);
            assert_eq!(contextual[lane], *portable.finalize().as_bytes());
        }
    }
    for size in [0, 32, 64, 128, 256, 512, 1024, 1025, 2048, 2049] {
        let messages: Vec<Vec<u8>> = (0..100)
            .map(|i| {
                let mut message = vec![0; size];
                for (j, byte) in message.iter_mut().enumerate() {
                    *byte = (i as u8).wrapping_mul(83).wrapping_add(j as u8);
                }
                message
            })
            .collect();
        for start in (0..100).step_by(4) {
            let inputs = core::array::from_fn(|i| messages[start + i].as_slice());
            let mut hashes = [[0xa5; 32]; 4];
            let mut tags = [[0x5a; 32]; 4];
            blake3_hash4(inputs, &mut hashes);
            blake3_keyed_hash4(
                core::array::from_fn(|i| &keys[start + i]),
                inputs,
                &mut tags,
            );
            for lane in 0..4 {
                assert_eq!(
                    hashes[lane],
                    *blake3::hash_portable(inputs[lane]).as_bytes()
                );
                assert_eq!(
                    tags[lane],
                    *blake3::keyed_hash_portable(&keys[start + lane], inputs[lane]).as_bytes()
                );
            }
        }
    }
}
