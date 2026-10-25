use super::*;
use hex_literal::hex;
use std::{vec, vec::Vec};

fn bytes(seed: u64, n: usize) -> Vec<u8> {
    let mut state = seed;
    (0..n)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state as u8
        })
        .collect()
}

#[test]
fn wide_poly1305_rfc_and_differential_partial_blocks() {
    let key = hex!("85d6be7857556d337f4452fe42d506a80103808afb0db2fd4abff6af4149f51b");
    assert_eq!(
        Poly1305WideKey::new(&key).tag(b"Cryptographic Forum Research Group"),
        hex!("a8061dc1305136c6c22b8baf0c0127a9")
    );
    for key in [[0; 32], [0xff; 32], [1; 32], key] {
        let wide = Poly1305WideKey::new(&key);
        let oracle = Poly1305Key::new(&key);
        assert_eq!(wide.tag(&[]), key[16..]);
        for n in 0..=1025 {
            let message = bytes(n as u64 + 7, n);
            let expected = oracle.tag(&message);
            assert_eq!(wide.tag(&message), expected, "length {n}");
            assert!(wide.verify(&message, &expected));
            for i in [0, 15] {
                let mut bad = expected;
                bad[i] ^= 1;
                assert!(!wide.verify(&message, &bad));
            }
        }
    }
    // Long messages, including maximal input bytes, exercise repeated carries.
    for n in [2048, 2049, 8192, 65_537] {
        let message = vec![0xff; n];
        let key = [0xff; 32];
        assert_eq!(
            Poly1305WideKey::new(&key).tag(&message),
            poly1305_tag(&key, &message)
        );
    }
}

#[test]
fn all_chacha_candidates_rfc_and_counter_exhaustion() {
    let key = hex!("000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f");
    let nonce = hex!("000000090000004a00000000");
    let expected = hex!(
        "10f1e7e4d13b5915500fdd1fa32071c4c7d1f4c733c068030422aa9ac3d46c4ed2826446079faa0914c2d705d98b02a2b5129cd1de164eb9cbd083e8a2503c4e"
    );
    let prepared = ChaCha20Key::new(&key);
    type Xor = fn(&ChaCha20Key, &[u8; 12], u32, &mut [u8]) -> Result<(), Error>;
    for apply in [
        ChaCha20Key::xor_words as Xor,
        ChaCha20Key::xor_simd,
        ChaCha20Key::xor_simd4,
    ] {
        let mut block = [0; 64];
        apply(&prepared, &nonce, 1, &mut block).unwrap();
        assert_eq!(block, expected);
        for n in [
            0, 1, 3, 4, 15, 16, 17, 31, 32, 63, 64, 65, 127, 128, 129, 255, 256, 257, 511, 512,
            513, 2048, 2049,
        ] {
            let mut actual = bytes(n as u64 + 3, n);
            let mut expected = actual.clone();
            chacha20_xor_reference(&key, &nonce, 7, &mut expected).unwrap();
            apply(&prepared, &nonce, 7, &mut actual).unwrap();
            assert_eq!(actual, expected, "length {n}");
        }
        for counter in [u32::MAX, u32::MAX - 1, u32::MAX - 3] {
            let capacity = (u32::MAX as u64 + 1 - counter as u64) as usize * 64;
            for n in [capacity - 1, capacity] {
                let mut actual = vec![0x39; n];
                let mut expected = actual.clone();
                for (i, chunk) in expected.chunks_mut(64).enumerate() {
                    let stream = prepared.block(&nonce, counter + i as u32);
                    for (b, k) in chunk.iter_mut().zip(stream) {
                        *b ^= k;
                    }
                }
                apply(&prepared, &nonce, counter, &mut actual).unwrap();
                assert_eq!(actual, expected);
            }
            let mut over = vec![0x39; capacity + 1];
            assert_eq!(
                apply(&prepared, &nonce, counter, &mut over),
                Err(Error::MessageTooLong)
            );
            assert!(over.iter().all(|&b| b == 0x39));
        }
    }
    assert_eq!(
        hchacha20_simd(&key, &hex!("000000090000004a0000000031415927")),
        hex!("82413b4227b27bfed30e42508a877d73a0f9e4d58a74a853c12ec41326d3ecdc")
    );
}

#[test]
fn wide_aead_rfc_vectors_and_exact_length_boundaries() {
    for backend in [
        ChaChaBackend::Words,
        ChaChaBackend::Simd,
        ChaChaBackend::Simd4,
    ] {
        let key = hex!("808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9f");
        let aad = hex!("50515253c0c1c2c3c4c5c6c7");
        let plain = b"Ladies and Gentlemen of the class of '99: If I could offer you only one tip for the future, sunscreen would be it.";
        let mut body = *plain;
        let nonce = hex!("070000004041424344454647");
        let cipher = ChaCha20Poly1305Wide::new(&key, backend);
        let tag = cipher.seal(&nonce, &aad, &mut body).unwrap();
        assert_eq!(
            body,
            hex!(
                "d31a8d34648e60db7b86afbc53ef7ec2a4aded51296e08fea9e2b5a736ee62d63dbea45e8ca9671282fafb69da92728b1a71de0a9e060b2905d6a5b67ecd3b3692ddbd7f2d778b8c9803aee328091b58fab324e4fad675945585808b4831d7bc3ff4def08e4b7a9de576d26586cec64b6116"
            )
        );
        assert_eq!(tag, hex!("1ae10b594f09e26a7e902ecbd0600691"));
        cipher.open(&nonce, &aad, &mut body, &tag).unwrap();
        assert_eq!(body, *plain);

        let nonce = hex!("404142434445464748494a4b4c4d4e4f5051525354555657");
        let cipher = XChaCha20Poly1305Wide::new(&key, backend);
        body = *plain;
        let tag = cipher.seal(&nonce, &aad, &mut body).unwrap();
        assert_eq!(
            body,
            hex!(
                "bd6d179d3e83d43b9576579493c0e939572a1700252bfaccbed2902c21396cbb731c7f1b0b4aa6440bf3a82f4eda7e39ae64c6708c54c216cb96b72e1213b4522f8c9ba40db5d945b11b69b982c1bb9e3f3fac2bc369488f76b2383565d3fff921f9664c97637da9768812f615c68b13b52e"
            )
        );
        assert_eq!(tag, hex!("c0875924c1c7987947deafd8780acf49"));
        cipher.open(&nonce, &aad, &mut body, &tag).unwrap();
        assert_eq!(body, *plain);
    }
    let max = CHACHAPOLY1305_RFC_MAX_BODY_BYTES as u128;
    for check in [
        ChaCha20Poly1305Wide::validate_lengths,
        XChaCha20Poly1305Wide::validate_lengths,
    ] {
        assert_eq!(check(max - 1, u64::MAX as u128), Ok(()));
        assert_eq!(check(max, u64::MAX as u128), Ok(()));
        assert_eq!(check(max + 1, 0), Err(Error::MessageTooLong));
        assert_eq!(check(0, u64::MAX as u128 + 1), Err(Error::MessageTooLong));
        assert_eq!(check(u128::MAX, u128::MAX), Err(Error::MessageTooLong));
    }
}

#[test]
fn wide_aead_exact_100_records_differential_and_tamper_wiping() {
    for backend in [
        ChaChaBackend::Words,
        ChaChaBackend::Simd,
        ChaChaBackend::Simd4,
    ] {
        for n in [
            0, 1, 15, 16, 17, 32, 63, 64, 65, 128, 255, 256, 257, 512, 2048,
        ] {
            let prepared_key = [0x49; 32];
            let prepared = ChaCha20Poly1305Wide::new(&prepared_key, backend);
            let xprepared = XChaCha20Poly1305Wide::new(&prepared_key, backend);
            let mut count = 0;
            for record in 0..100u64 {
                // Alternate fresh key setup and retained-key records. Nonces and
                // input/AAD vary for every record; no repeated identity shortcut.
                let key: [u8; 32] = if record % 2 == 0 {
                    prepared_key
                } else {
                    bytes(record, 32).try_into().unwrap()
                };
                let cipher = ChaCha20Poly1305Wide::new(&key, backend);
                let xc = XChaCha20Poly1305Wide::new(&key, backend);
                let (cipher, xc) = if record % 2 == 0 {
                    (&prepared, &xprepared)
                } else {
                    (&cipher, &xc)
                };
                let nonce: [u8; 24] = bytes(record * 13 + 9, 24).try_into().unwrap();
                let nonce12 = nonce[..12].try_into().unwrap();
                let aad = bytes(
                    record * 17 + 5,
                    [0, 1, 15, 16, 17, 32, 33][record as usize % 7],
                );
                let plain = bytes(record * 31 + 7, n);
                macro_rules! exercise {
                    ($candidate:expr, $reference:expr, $nonce:expr) => {{
                        let mut actual = plain.clone();
                        let mut expected = plain.clone();
                        let tag = $candidate.seal($nonce, &aad, &mut actual).unwrap();
                        let expected_tag = $reference.seal($nonce, &aad, &mut expected).unwrap();
                        assert_eq!(
                            actual, expected,
                            "backend {backend:?}, record {record}, length {n}"
                        );
                        assert_eq!(tag, expected_tag);
                        let ciphertext = actual.clone();
                        $candidate.open($nonce, &aad, &mut actual, &tag).unwrap();
                        assert_eq!(actual, plain);
                        for index in [0, 15] {
                            let mut bad = tag;
                            bad[index] ^= 1;
                            actual.copy_from_slice(&ciphertext);
                            assert_eq!(
                                $candidate.open($nonce, &aad, &mut actual, &bad),
                                Err(Error::Authentication)
                            );
                            assert!(actual.iter().all(|&b| b == 0));
                        }
                        actual.copy_from_slice(&ciphertext);
                        let mut bad_aad = aad.clone();
                        bad_aad.push(0x13);
                        assert_eq!(
                            $candidate.open($nonce, &bad_aad, &mut actual, &tag),
                            Err(Error::Authentication)
                        );
                        assert!(actual.iter().all(|&b| b == 0));
                        if n > 0 {
                            actual.copy_from_slice(&ciphertext);
                            actual[n / 2] ^= 1;
                            assert_eq!(
                                $candidate.open($nonce, &aad, &mut actual, &tag),
                                Err(Error::Authentication)
                            );
                            assert!(actual.iter().all(|&b| b == 0));
                        }
                    }};
                }
                exercise!(cipher, ChaCha20Poly1305::new(&key), nonce12);
                exercise!(xc, XChaCha20Poly1305::new(&key), &nonce);
                count += 1;
            }
            assert_eq!(count, 100);
        }
    }
}
