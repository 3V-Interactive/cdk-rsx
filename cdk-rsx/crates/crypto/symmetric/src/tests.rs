use super::*;
use hex_literal::hex;
use std::{collections::BTreeMap, vec, vec::Vec};

fn decode(s: &str) -> Vec<u8> {
    s.as_bytes()
        .chunks_exact(2)
        .map(|p| u8::from_str_radix(core::str::from_utf8(p).unwrap(), 16).unwrap())
        .collect()
}
fn records(s: &str) -> Vec<BTreeMap<&str, &str>> {
    s.trim()
        .split("\n\n")
        .map(|r| {
            r.lines()
                .filter_map(|l| l.split_once('='))
                .map(|(k, v)| (k.trim(), v.trim()))
                .collect()
        })
        .collect()
}
#[test]
fn rfc8439_chacha_block_poly1305_and_hchacha() {
    let key = hex!("000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f");
    assert_eq!(
        chacha20_block(&key, &hex!("000000090000004a00000000"), 1),
        hex!(
            "10f1e7e4d13b5915500fdd1fa32071c4c7d1f4c733c068030422aa9ac3d46c4ed2826446079faa0914c2d705d98b02a2b5129cd1de164eb9cbd083e8a2503c4e"
        )
    );
    assert_eq!(
        hchacha20(&key, &hex!("000000090000004a0000000031415927")),
        hex!("82413b4227b27bfed30e42508a877d73a0f9e4d58a74a853c12ec41326d3ecdc")
    );
    let key = hex!("85d6be7857556d337f4452fe42d506a80103808afb0db2fd4abff6af4149f51b");
    assert_eq!(
        poly1305_tag(&key, b"Cryptographic Forum Research Group"),
        hex!("a8061dc1305136c6c22b8baf0c0127a9")
    );
    for n in [0, 1, 15, 16, 17, 63, 64, 65, 127, 128, 129, 2048] {
        let mut actual = vec![0x51; n];
        let mut expected = actual.clone();
        chacha20_xor(&key, &[0x27; 12], 7, &mut actual).unwrap();
        chacha20_xor_reference(&key, &[0x27; 12], 7, &mut expected).unwrap();
        assert_eq!(actual, expected);
        chacha20_xor(&key, &[0x27; 12], 7, &mut actual).unwrap();
        assert!(actual.iter().all(|&b| b == 0x51));
        let mac = Poly1305Key::new(&key);
        assert!(mac.verify(&expected, &mac.tag(&expected)));
        let mut bad = mac.tag(&expected);
        bad[15] ^= 1;
        assert!(!mac.verify(&expected, &bad));
    }
    let mut last = [0x51; 64];
    chacha20_xor(&key, &[0; 12], u32::MAX, &mut last).unwrap();
    let mut beyond = [0x51; 65];
    assert_eq!(
        chacha20_xor(&key, &[0; 12], u32::MAX, &mut beyond),
        Err(Error::MessageTooLong)
    );
    assert_eq!(beyond, [0x51; 65]);
}
#[test]
fn nist_aes_blocks_and_gcm_known_answers() {
    let mut block = hex!("00112233445566778899aabbccddeeff");
    let original = block;
    let key = Aes128Key::new(&hex!("000102030405060708090a0b0c0d0e0f"));
    key.encrypt(&mut block);
    assert_eq!(block, hex!("69c4e0d86a7b0430d8cdb78070b4c55a"));
    key.decrypt(&mut block);
    assert_eq!(block, original);
    let key = Aes256Key::new(&hex!(
        "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f"
    ));
    key.encrypt(&mut block);
    assert_eq!(block, hex!("8ea2b7ca516745bfeafc49904b496089"));
    key.decrypt(&mut block);
    assert_eq!(block, original);
    let mut blocks = [original; 7];
    key.encrypt_blocks(&mut blocks);
    for b in &blocks {
        assert_eq!(*b, hex!("8ea2b7ca516745bfeafc49904b496089"));
    }
    let mut body = [0; 16];
    let tag = Aes128Gcm::new(&[0; 16])
        .seal(&[0; 12], b"", &mut body)
        .unwrap();
    assert_eq!(body, hex!("0388dace60b6a392f328c2b971b2fe78"));
    assert_eq!(tag, hex!("ab6e47d42cec13bdf53a67b21257bddf"));
    let mut body = [0; 16];
    let tag = Aes256Gcm::new(&[0; 32])
        .seal(&[0; 12], b"", &mut body)
        .unwrap();
    assert_eq!(body, hex!("cea7403d4d606b6e074ec5d3baf39d18"));
    assert_eq!(tag, hex!("d0d1c8a799996bf0265b98b5d48ab919"));
}
#[test]
fn rfc8452_gcm_siv_known_answers() {
    let nonce = hex!("030000000000000000000000");
    let cipher = Aes128GcmSiv::new(&hex!("01000000000000000000000000000000"));
    assert_eq!(
        cipher.seal(&nonce, b"", &mut []).unwrap(),
        hex!("dc20e2d83f25705bb49e439eca56de25")
    );
    let cipher = Aes256GcmSiv::new(&hex!(
        "0100000000000000000000000000000000000000000000000000000000000000"
    ));
    let mut body = hex!("0100000000000000");
    let tag = cipher.seal(&nonce, b"", &mut body).unwrap();
    assert_eq!(body, hex!("c2ef328e5c71c83b"));
    assert_eq!(tag, hex!("843122130f7364b761e0b97427e3df28"));
}
#[test]
fn rfc8439_and_xchacha_aead_vectors() {
    let key = hex!("808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9f");
    let aad = hex!("50515253c0c1c2c3c4c5c6c7");
    let plain=b"Ladies and Gentlemen of the class of '99: If I could offer you only one tip for the future, sunscreen would be it.";
    let mut body = *plain;
    let cipher = ChaCha20Poly1305::new(&key);
    let tag = cipher
        .seal(&hex!("070000004041424344454647"), &aad, &mut body)
        .unwrap();
    assert_eq!(
        body,
        hex!(
            "d31a8d34648e60db7b86afbc53ef7ec2a4aded51296e08fea9e2b5a736ee62d63dbea45e8ca9671282fafb69da92728b1a71de0a9e060b2905d6a5b67ecd3b3692ddbd7f2d778b8c9803aee328091b58fab324e4fad675945585808b4831d7bc3ff4def08e4b7a9de576d26586cec64b6116"
        )
    );
    assert_eq!(tag, hex!("1ae10b594f09e26a7e902ecbd0600691"));
    let mut body = *plain;
    let nonce = hex!("404142434445464748494a4b4c4d4e4f5051525354555657");
    let cipher = XChaCha20Poly1305::new(&key);
    let tag = cipher.seal(&nonce, &aad, &mut body).unwrap();
    assert_eq!(
        body,
        hex!(
            "bd6d179d3e83d43b9576579493c0e939572a1700252bfaccbed2902c21396cbb731c7f1b0b4aa6440bf3a82f4eda7e39ae64c6708c54c216cb96b72e1213b4522f8c9ba40db5d945b11b69b982c1bb9e3f3fac2bc369488f76b2383565d3fff921f9664c97637da9768812f615c68b13b52e"
        )
    );
    assert_eq!(tag, hex!("c0875924c1c7987947deafd8780acf49"));
    cipher.open(&nonce, &aad, &mut body, &tag).unwrap();
    assert_eq!(&body, plain);
}
#[test]
fn all_aeads_reject_tampering_and_wipe_every_byte() {
    macro_rules! exercise {
        ($cipher:expr,$nonce:expr) => {{
            let cipher = $cipher;
            let nonce = $nonce;
            for n in [
                0, 1, 7, 8, 9, 15, 16, 17, 31, 32, 63, 64, 65, 127, 128, 129, 512, 2048,
            ] {
                let plain = vec![0x69; n];
                let mut body = plain.clone();
                let tag = cipher.seal(&nonce, b"context", &mut body).unwrap();
                let ciphertext = body.clone();
                cipher.open(&nonce, b"context", &mut body, &tag).unwrap();
                assert_eq!(body, plain);
                for i in [0, 15] {
                    let mut bad = tag;
                    bad[i] ^= 1;
                    let mut body = ciphertext.clone();
                    assert_eq!(
                        cipher.open(&nonce, b"context", &mut body, &bad),
                        Err(Error::Authentication)
                    );
                    assert!(body.iter().all(|&b| b == 0));
                }
                let mut body = ciphertext.clone();
                assert!(cipher.open(&nonce, b"changed", &mut body, &tag).is_err());
                assert!(body.iter().all(|&b| b == 0));
                if n != 0 {
                    let mut body = ciphertext.clone();
                    body[n / 2] ^= 1;
                    assert!(cipher.open(&nonce, b"context", &mut body, &tag).is_err());
                    assert!(body.iter().all(|&b| b == 0));
                }
            }
        }};
    }
    exercise!(ChaCha20Poly1305::new(&[3; 32]), [7; 12]);
    exercise!(XChaCha20Poly1305::new(&[3; 32]), [7; 24]);
    exercise!(Aes128Gcm::new(&[3; 16]), [7; 12]);
    exercise!(Aes256Gcm::new(&[3; 32]), [7; 12]);
    exercise!(Aes128GcmSiv::new(&[3; 16]), [7; 12]);
    exercise!(Aes256GcmSiv::new(&[3; 32]), [7; 12]);
    exercise!(AsconAead128::new(&[3; 16]), [7; 16]);
}
#[test]
fn final_nist_ascon_aead_official_kats_both_permutations() {
    for r in records(include_str!("../tests/vectors/LWC_AEAD_KAT_128_128.txt")) {
        let key: [u8; 16] = decode(r["Key"]).try_into().unwrap();
        let nonce: [u8; 16] = decode(r["Nonce"]).try_into().unwrap();
        let plain = decode(r["PT"]);
        let aad = decode(r["AD"]);
        let expected = decode(r["CT"]);
        let cipher = AsconAead128::new(&key);
        for unrolled in [false, true] {
            let mut body = plain.clone();
            let tag = if unrolled {
                cipher.seal_unrolled(&nonce, &aad, &mut body)
            } else {
                cipher.seal(&nonce, &aad, &mut body)
            }
            .unwrap();
            assert_eq!(body, expected[..plain.len()]);
            assert_eq!(tag.as_slice(), &expected[plain.len()..]);
            if unrolled {
                cipher.open_unrolled(&nonce, &aad, &mut body, &tag)
            } else {
                cipher.open(&nonce, &aad, &mut body, &tag)
            }
            .unwrap();
            assert_eq!(body, plain);
            let mut bad = tag;
            bad[15] ^= 1;
            body.copy_from_slice(&expected[..plain.len()]);
            let result = if unrolled {
                cipher.open_unrolled(&nonce, &aad, &mut body, &bad)
            } else {
                cipher.open(&nonce, &aad, &mut body, &bad)
            };
            assert_eq!(result, Err(Error::Authentication));
            assert!(body.iter().all(|&b| b == 0));
        }
    }
}
#[test]
fn final_nist_ascon_hash_xof_cxof_official_kats() {
    for r in records(include_str!("../tests/vectors/LWC_HASH_KAT_128_256.txt")) {
        assert_eq!(
            ascon::hash256(&decode(r["Msg"])).as_slice(),
            decode(r["MD"])
        );
    }
    for r in records(include_str!("../tests/vectors/LWC_XOF_KAT_128_512.txt")) {
        let mut out = [0; 64];
        ascon::xof128(&decode(r["Msg"]), &mut out);
        assert_eq!(out.as_slice(), decode(r["MD"]));
    }
    for r in records(include_str!("../tests/vectors/LWC_CXOF_KAT_128_512.txt")) {
        let mut out = [0; 64];
        ascon::cxof128(&decode(r["Z"]), &decode(r["Msg"]), &mut out).unwrap();
        assert_eq!(out.as_slice(), decode(r["MD"]));
    }
    let mut out = [0x19; 32];
    assert_eq!(
        ascon::cxof128(&[0; 257], b"", &mut out),
        Err(Error::InvalidCustomization)
    );
    assert_eq!(out, [0x19; 32]);
}
