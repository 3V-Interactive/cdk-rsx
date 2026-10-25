use super::*;
use hex_literal::hex;
use std::{vec, vec::Vec};

fn decode(text: &str) -> Vec<u8> {
    if text == "-" {
        return Vec::new();
    }
    text.as_bytes()
        .chunks_exact(2)
        .map(|p| u8::from_str_radix(core::str::from_utf8(p).unwrap(), 16).unwrap())
        .collect()
}
#[test]
fn sha_published_answers_and_independent_boundaries() {
    assert_eq!(
        sha256(b"abc"),
        hex!("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
    );
    assert_eq!(
        sha512(b"abc"),
        hex!(
            "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"
        )
    );
    for size in [
        0, 1, 31, 32, 33, 55, 56, 57, 63, 64, 65, 111, 112, 113, 127, 128, 129, 255, 256, 257,
        1023, 1024, 1025, 1_000_000,
    ] {
        let input: Vec<_> = (0..size).map(|i| (i % 251) as u8).collect();
        assert_eq!(sha256(&input), baseline::sha256(&input));
        assert_eq!(sha512(&input), baseline::sha512(&input));
        for chunk in [1, 7, 63, 64, 65, 127, 128, 129, 1024] {
            if size == 1_000_000 && chunk < 63 {
                continue;
            }
            let mut a = Sha256::new();
            let mut b = Sha512::new();
            for part in input.chunks(chunk) {
                a.update(part).unwrap();
                b.update(part).unwrap();
                a.update(&[]).unwrap();
                b.update(&[]).unwrap();
            }
            assert_eq!(a.digest(), baseline::sha256(&input));
            assert_eq!(b.digest(), baseline::sha512(&input));
            a.update(b"tail").unwrap();
            b.update(b"tail").unwrap();
            let mut branch = input.clone();
            branch.extend_from_slice(b"tail");
            assert_eq!(a.finalize(), baseline::sha256(&branch));
            assert_eq!(b.finalize(), baseline::sha512(&branch));
        }
    }
}
#[test]
fn sha256_compression_matches_independent_kernel() {
    let mut ours = INITIAL256;
    let mut reference = INITIAL256;
    for i in 0..20u8 {
        let block = [i; 64];
        compress256(&mut ours, &block);
        baseline::compress256(&mut reference, &block);
        assert_eq!(ours, reference);
    }
}
#[test]
fn sha512_compression_matches_independent_kernel_with_arbitrary_states() {
    for seed in [0, 1, 0x877623f728376723, u64::MAX] {
        let mut random = seed;
        let mut next = || {
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            random
        };
        let mut ours = core::array::from_fn(|_| next());
        let mut reference = ours;
        for _ in 0..20 {
            let block = core::array::from_fn(|_| next() as u8);
            compress512(&mut ours, &block);
            baseline::compress512(&mut reference, &block);
            assert_eq!(ours, reference);
        }
    }
}
#[test]
fn hmac_rfc4231_and_prepared_partitions() {
    let key = [0x0b; 20];
    assert_eq!(
        PreparedHmacSha256::new(&key).tag(b"Hi There"),
        hex!("b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7")
    );
    assert_eq!(
        PreparedHmacSha512::new(&key).tag(b"Hi There"),
        hex!(
            "87aa7cdea5ef619d4ff0b4241a1d6cb02379f4e2ce4ec2787ad0b30545e17cde daa833b7d6b8a702038b274eaea3f4e4be9d914eeb61f1702e696c203a126854"
        )
    );
    for key_size in [0, 1, 32, 63, 64, 65, 127, 128, 129, 257] {
        let key: Vec<_> = (0..key_size).map(|i| (i * 83 + 97) as u8).collect();
        let a = PreparedHmacSha256::new(&key);
        let b = PreparedHmacSha512::new(&key);
        for size in [0, 1, 55, 56, 63, 64, 65, 111, 112, 127, 128, 129, 1025] {
            let input: Vec<_> = (0..size).map(|i| (i * 29 + 157) as u8).collect();
            assert_eq!(a.tag(&input), baseline::hmac_sha256(&key, &input));
            assert_eq!(b.tag(&input), baseline::hmac_sha512(&key, &input));
            let mut sa = a.stream();
            let mut sb = b.stream();
            for part in input.chunks(7) {
                sa.update(part).unwrap();
                sb.update(part).unwrap();
            }
            assert_eq!(sa.finalize(), a.tag(&input));
            assert_eq!(sb.finalize(), b.tag(&input));
            let mut bad = a.tag(&input);
            bad[31] ^= 1;
            assert!(!a.verify(&input, &bad));
            assert!(a.verify(&input, &a.tag(&input)));
        }
    }
}
#[test]
fn hkdf_rfc5869_and_limits() {
    let ikm = [0x0b; 22];
    let salt = hex!("000102030405060708090a0b0c");
    let info = hex!("f0f1f2f3f4f5f6f7f8f9");
    let prk = HkdfSha256::extract(Some(&salt), &ikm);
    assert_eq!(
        prk,
        hex!("077709362c2e32df0ddc3f0dc47bba6390b6c73bb50f9c3122ec844ad7c2b3e5")
    );
    let mut out = [0; 42];
    HkdfSha256::from_prk(&prk).expand(&info, &mut out).unwrap();
    assert_eq!(
        out,
        hex!(
            "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865"
        )
    );
    let mut first_key = [0; 32];
    HkdfSha256::from_prk(&prk)
        .expand(&info, &mut first_key)
        .unwrap();
    assert_eq!(first_key, out[..32]);
    assert_eq!(
        HkdfSha256::extract_parts(Some(&salt), &[&ikm[..7], &ikm[7..]]).unwrap(),
        prk
    );
    for n in [0, 1, 31, 32, 33, 64, 65, 255 * 32] {
        let mut out = vec![0; n];
        let mut expected = vec![0; n];
        HkdfSha256::new(None, &ikm)
            .expand_parts(&[&info[..3], &info[3..]], &mut out)
            .unwrap();
        baseline::hkdf_sha256(None, &ikm, &info, &mut expected).unwrap();
        assert_eq!(out, expected);
    }
    let mut invalid = vec![0x91; 255 * 32 + 1];
    assert_eq!(
        HkdfSha256::from_prk(&prk).expand(&info, &mut invalid),
        Err(Error::OutputTooLong)
    );
    assert!(invalid.iter().all(|&b| b == 0x91));
}
#[test]
fn hkdf_reuses_caller_salt_and_omitted_salt_matches_zero_key() {
    let salt = [0x31; 32];
    let prepared_salt = PreparedHmacSha256::new(&salt);
    for size in [0, 1, 32, 55, 56, 63, 64, 65, 128, 512, 2048] {
        let input: Vec<_> = (0..size).map(|i| (i * 59 + 119) as u8).collect();
        let omitted = HkdfSha256::extract(None, &input);
        assert_eq!(omitted, baseline::hmac_sha256(&[0; 32], &input));
        assert_eq!(omitted, HkdfSha256::extract(Some(&[]), &input));
        assert_eq!(omitted, HkdfSha256::extract(Some(&[0; 32]), &input));
        let split = size / 2;
        assert_eq!(
            omitted,
            HkdfSha256::extract_parts(None, &[&input[..split], &[], &input[split..]]).unwrap()
        );
        let mut result = [0; 97];
        let mut expected = [0; 97];
        HkdfSha256::from_prepared_salt(&prepared_salt, &input)
            .expand(b"same salt, independent IKM", &mut result)
            .unwrap();
        baseline::hkdf_sha256(
            Some(&salt),
            &input,
            b"same salt, independent IKM",
            &mut expected,
        )
        .unwrap();
        assert_eq!(result, expected);
    }
}

#[test]
fn fixed32_hmac_matches_independent_tags_for_many_keys_and_messages() {
    let mut state = 0x12a4_6c82_8f18_a721u64;
    let mut bytes = || {
        core::array::from_fn::<u8, 32, _>(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state as u8
        })
    };
    for _ in 0..1024 {
        let key = bytes();
        let input = bytes();
        let prepared = PreparedHmacSha256::new(&key);
        let expected = baseline::hmac_sha256(&key, &input);
        assert_eq!(prepared.tag(&input), expected);
        let mut stream = prepared.stream();
        stream.update(&input[..13]).unwrap();
        stream.update(&input[13..]).unwrap();
        assert_eq!(stream.finalize(), expected);
    }
}

#[test]
fn hkdf_fixed_paths_match_independent_full_derivations_across_padding_boundaries() {
    let mut state = 0xc932_189b_d733_2a77u64;
    let mut bytes = |len| -> Vec<u8> {
        (0..len)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state as u8
            })
            .collect()
    };
    let mut compared = 0;
    for _ in 0..8 {
        for salt_len in [0, 1, 13, 31, 32, 33, 63, 64, 65, 129] {
            let salt = bytes(salt_len);
            let prepared_salt = PreparedHmacSha256::new(&salt);
            for ikm_len in [0, 31, 32, 33, 64] {
                let ikm = bytes(ikm_len);
                let derived = HkdfSha256::new(Some(&salt), &ikm);
                let reused = HkdfSha256::from_prepared_salt(&prepared_salt, &ikm);
                assert_eq!(
                    HkdfSha256::extract(Some(&salt), &ikm),
                    baseline::hmac_sha256(&salt, &ikm)
                );
                for info_len in [
                    0, 1, 2, 3, 4, 15, 31, 32, 33, 46, 47, 48, 53, 54, 55, 56, 57, 63, 64, 65, 128,
                ] {
                    let info = bytes(info_len);
                    for output_len in [0, 1, 16, 31, 32, 33, 64] {
                        let mut actual = vec![0xa5; output_len];
                        let mut expected = vec![0; output_len];
                        derived.expand(&info, &mut actual).unwrap();
                        baseline::hkdf_sha256(Some(&salt), &ikm, &info, &mut expected).unwrap();
                        assert_eq!(
                            actual, expected,
                            "salt{salt_len}/IKM{ikm_len}/info{info_len}/out{output_len}"
                        );
                        reused.expand_parts(&[&info], &mut actual).unwrap();
                        assert_eq!(actual, expected);
                        let split = info.len() / 2;
                        derived
                            .expand_parts(&[&info[..split], &[], &info[split..]], &mut actual)
                            .unwrap();
                        assert_eq!(actual, expected);
                        compared += 1;
                    }
                }
            }
        }
    }
    assert_eq!(compared, 58_800);
}
#[test]
fn blake2s_official_hash_and_keyed_corpus() {
    for line in include_str!("../tests/vectors/blake2s-official.txt").lines() {
        let v: Vec<_> = line.split_whitespace().collect();
        let key = decode(v[0]);
        let input = decode(v[1]);
        let expected = decode(v[2]);
        assert_eq!(blake2s_keyed(&key, &input).unwrap().as_slice(), expected);
        assert_eq!(
            Blake2sKey::new(&key).unwrap().tag(&input).as_slice(),
            expected
        );
        if key.is_empty() {
            assert_eq!(blake2s(&input).as_slice(), expected);
        }
    }
    assert!(matches!(Blake2sKey::new(&[0; 33]), Err(Error::InvalidKey)));
}
#[test]
fn blake3_official_all_modes_portable_and_selected() {
    let key = *b"whats the Elvish word for friend";
    let context = "BLAKE3 2019-12-27 16:29:52 test vectors context";
    for line in include_str!("../tests/vectors/blake3-official.txt").lines() {
        let fields: Vec<_> = line.split_whitespace().collect();
        let n: usize = fields[0].parse().unwrap();
        let input: Vec<_> = (0..n).map(|i| (i % 251) as u8).collect();
        for (mode, expected) in fields[1..].iter().enumerate() {
            for portable in [false, true] {
                let mut h = match (mode, portable) {
                    (0, false) => blake3::Hasher::new(),
                    (0, true) => blake3::Hasher::new_portable(),
                    (1, false) => blake3::Hasher::new_keyed(&key),
                    (1, true) => blake3::Hasher::new_keyed_portable(&key),
                    (_, false) => blake3::Hasher::new_derive_key(context),
                    (_, true) => blake3::Hasher::new_derive_key_portable(context),
                };
                for part in input.chunks(1023) {
                    h.update(part);
                }
                let mut actual = vec![0; expected.len() / 2];
                h.finalize_xof().fill(&mut actual);
                assert_eq!(actual, decode(expected));
                let mut middle = [0; 65];
                let mut reader = h.finalize_xof();
                reader.set_position(63);
                reader.fill(&mut middle);
                assert_eq!(&middle[..], &actual[63..128]);
            }
        }
    }
}
