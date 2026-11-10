use super::*;
use hex_literal::hex;
use std::{vec, vec::Vec};

fn bytes(mut state: u64, len: usize) -> Vec<u8> {
    (0..len)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state as u8
        })
        .collect()
}

#[test]
fn nist_gcm_and_rfc8452_siv_known_answers() {
    let mut body = [0; 16];
    assert_eq!(
        Aes128GcmPrepared64::new(&[0; 16])
            .seal(&[0; 12], b"", &mut body)
            .unwrap(),
        hex!("ab6e47d42cec13bdf53a67b21257bddf")
    );
    assert_eq!(body, hex!("0388dace60b6a392f328c2b971b2fe78"));
    let mut body = [0; 16];
    assert_eq!(
        Aes256GcmPrepared64::new(&[0; 32])
            .seal(&[0; 12], b"", &mut body)
            .unwrap(),
        hex!("d0d1c8a799996bf0265b98b5d48ab919")
    );
    assert_eq!(body, hex!("cea7403d4d606b6e074ec5d3baf39d18"));
    let nonce = hex!("030000000000000000000000");
    assert_eq!(
        Aes128GcmSivBatched::new(&hex!("01000000000000000000000000000000"))
            .seal(&nonce, b"", &mut [])
            .unwrap(),
        hex!("dc20e2d83f25705bb49e439eca56de25")
    );
    let mut body = hex!("0100000000000000");
    assert_eq!(
        Aes256GcmSivBatched::new(&hex!(
            "0100000000000000000000000000000000000000000000000000000000000000"
        ))
        .seal(&nonce, b"", &mut body)
        .unwrap(),
        hex!("843122130f7364b761e0b97427e3df28")
    );
    assert_eq!(body, hex!("c2ef328e5c71c83b"));
}

macro_rules! differential {
    ($name:ident, $candidate:ty, $reference:ty, $key_size:expr) => {
        #[test]
        fn $name() {
            for seed in 1..=8 {
                let key: [u8; $key_size] = bytes(seed + 0xf51, $key_size).try_into().unwrap();
                let candidate = <$candidate>::new(&key);
                let reference = <$reference>::new(&key);
                for n in [
                    0, 1, 7, 8, 15, 16, 17, 31, 32, 33, 63, 64, 65, 127, 128, 129, 511, 512, 513,
                    2048,
                ] {
                    let nonce: [u8; 12] = bytes(seed + 0x716df + n as u64, 12).try_into().unwrap();
                    let plain = bytes(seed + 0x29c5, n);
                    for aad_len in [0, 1, 15, 16, 17, 32, 63, 64, 65] {
                        let aad = bytes(seed + 0x37ed, aad_len);
                        let mut actual = plain.clone();
                        let mut expected = plain.clone();
                        let tag = candidate.seal(&nonce, &aad, &mut actual).unwrap();
                        let expected_tag = reference.seal(&nonce, &aad, &mut expected).unwrap();
                        assert_eq!(actual, expected, "body seed{seed} n{n} aad{aad_len}");
                        assert_eq!(tag, expected_tag, "tag seed{seed} n{n} aad{aad_len}");
                        candidate.open(&nonce, &aad, &mut actual, &tag).unwrap();
                        assert_eq!(actual, plain);
                        // Cross-backend decryption, not only candidate roundtrip.
                        reference.open(&nonce, &aad, &mut expected, &tag).unwrap();
                        assert_eq!(expected, plain);
                    }
                }
            }
        }
    };
}
differential!(
    gcm128_differential,
    Aes128GcmPrepared64,
    crate::Aes128Gcm,
    16
);
differential!(
    gcm256_differential,
    Aes256GcmPrepared64,
    crate::Aes256Gcm,
    32
);
differential!(
    siv128_differential,
    Aes128GcmSivBatched,
    crate::Aes128GcmSiv,
    16
);
differential!(
    siv256_differential,
    Aes256GcmSivBatched,
    crate::Aes256GcmSiv,
    32
);

#[test]
fn candidates_reject_all_tag_bits_and_changed_inputs_with_complete_wiping() {
    macro_rules! check {
        ($candidate:expr) => {{
            let candidate = $candidate;
            for n in [0, 1, 15, 16, 17, 32, 63, 64, 65, 128, 512, 2048] {
                let nonce = [0x73; 12];
                let plain = vec![0x9a; n];
                let mut ciphertext = plain.clone();
                let tag = candidate.seal(&nonce, b"auth", &mut ciphertext).unwrap();
                for bit in 0..128 {
                    let mut changed = tag;
                    changed[bit / 8] ^= 1 << (bit % 8);
                    let mut body = ciphertext.clone();
                    assert_eq!(
                        candidate.open(&nonce, b"auth", &mut body, &changed),
                        Err(Error::Authentication)
                    );
                    assert!(body.iter().all(|byte| *byte == 0));
                }
                for change in 0..3 {
                    let mut nonce = nonce;
                    let mut body = ciphertext.clone();
                    let aad = if change == 0 { b"buth" } else { b"auth" };
                    if change == 1 {
                        nonce[0] ^= 1;
                    }
                    if change == 2 {
                        if body.is_empty() {
                            continue;
                        }
                        body[n / 2] ^= 1;
                    }
                    assert_eq!(
                        candidate.open(&nonce, aad, &mut body, &tag),
                        Err(Error::Authentication)
                    );
                    assert!(body.iter().all(|byte| *byte == 0));
                }
            }
        }};
    }
    check!(Aes128GcmPrepared64::new(&[0x6d; 16]));
    check!(Aes256GcmPrepared64::new(&[0x6d; 32]));
    check!(Aes128GcmSivBatched::new(&[0x6d; 16]));
    check!(Aes256GcmSivBatched::new(&[0x6d; 32]));
}

#[test]
fn candidate_length_bounds_match_the_standard_wrappers() {
    macro_rules! check {
        ($candidate:ty, $reference:ty) => {
            for body in [
                0,
                <$reference>::MAX_BODY_BYTES as u128 - 1,
                <$reference>::MAX_BODY_BYTES as u128,
                <$reference>::MAX_BODY_BYTES as u128 + 1,
                u128::MAX,
            ] {
                for aad in [
                    0,
                    <$reference>::MAX_AAD_BYTES as u128 - 1,
                    <$reference>::MAX_AAD_BYTES as u128,
                    <$reference>::MAX_AAD_BYTES as u128 + 1,
                    u128::MAX,
                ] {
                    assert_eq!(
                        <$candidate>::validate_lengths(body, aad),
                        <$reference>::validate_lengths(body, aad)
                    );
                }
            }
        };
    }
    check!(Aes128GcmPrepared64, crate::Aes128Gcm);
    check!(Aes256GcmPrepared64, crate::Aes256Gcm);
    check!(Aes128GcmSivBatched, crate::Aes128GcmSiv);
    check!(Aes256GcmSivBatched, crate::Aes256GcmSiv);
}

#[test]
fn ctr_matches_independent_blocks_across_little_endian_wrap() {
    // GCM-SIV starts from a tag-derived counter; wrap is allowed, not exhaustion.
    // Compare four/five-block chunks with manual standard AES-CTR, including
    // a partial last block and wrap. No external CTR dependency is required.
    let aes = aes::Aes128Enc::new((&[0x39; 16]).into());
    for start in [0, 1, u32::MAX - 4, u32::MAX - 1, u32::MAX] {
        for len in [1usize, 16, 17, 63, 64, 65, 128, 129] {
            let mut initial = [0x92; 16];
            initial[..4].copy_from_slice(&start.to_le_bytes());
            let mut actual = vec![0x63; len];
            let mut expected = actual.clone();
            xor_ctr::<_, true>(&aes, &initial, &mut actual);
            for (i, chunk) in expected.chunks_mut(16).enumerate() {
                let mut block = initial;
                block[..4].copy_from_slice(&start.wrapping_add(i as u32).to_le_bytes());
                aes.encrypt_block(GenericArray::from_mut_slice(&mut block));
                for (byte, mask) in chunk.iter_mut().zip(block) {
                    *byte ^= mask;
                }
            }
            assert_eq!(actual, expected);
        }
    }
}
