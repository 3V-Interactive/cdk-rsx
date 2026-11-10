use cdk_rsx_crypto_rsa::{Backend, PreparedPublicKey, PublicKey};

fn hex(s: &str) -> Vec<u8> {
    assert_eq!(s.len() % 2, 0);
    s.as_bytes()
        .chunks_exact(2)
        .map(|b| u8::from_str_radix(core::str::from_utf8(b).unwrap(), 16).unwrap())
        .collect()
}

#[test]
fn complete_independent_pss_corpus_matches_all_kernels_and_key_forms() {
    let cases: serde_json::Value =
        serde_json::from_str(include_str!("vectors/corpus.json")).unwrap();
    let cases = cases.as_array().unwrap();
    assert_eq!(cases.len(), 174);
    for case in cases {
        let n = hex(case["modulus"].as_str().unwrap());
        let message = hex(case["message"].as_str().unwrap());
        let signature = hex(case["signature"].as_str().unwrap());
        let expected = case["expected"].as_bool().unwrap();
        let digest: Result<[u8; 32], _> = hex(case["digest"].as_str().unwrap()).try_into();
        let digest = match digest {
            Ok(digest) => digest,
            Err(bytes) => {
                // Two corpus cases supply31/33-byte digests. The safe API
                // requires &[u8;32], so admission fails before C can be called.
                assert!(!expected);
                assert!(matches!(bytes.len(), 31 | 33));
                continue;
            }
        };
        let key = PublicKey::from_modulus(&n);
        if key.is_err() {
            assert!(!expected, "{}", case["id"]);
            continue;
        }
        let key = key.unwrap();
        let prepared = PreparedPublicKey::new(&key).unwrap();
        for backend in [
            Backend::Baseline,
            Backend::Outer4,
            Backend::Public31,
            Backend::Public31Compact,
        ] {
            for actual in [
                key.verify(&message, &signature, backend),
                key.verify_digest(&digest, &signature, backend),
                prepared.verify(&message, &signature, backend),
                prepared.verify_digest(&digest, &signature, backend),
            ] {
                assert_eq!(actual, expected, "{} {backend:?}", case["id"]);
            }
        }
        assert_eq!(key.modulus().as_slice(), n);
    }
}

#[test]
fn key_and_signature_encodings_are_strict() {
    let f: serde_json::Value =
        serde_json::from_str(include_str!("vectors/openssl3072-public.json")).unwrap();
    let mut n = hex(f["publicKey"].as_str().unwrap());
    let key = PublicKey::from_modulus(&n).unwrap();
    let prepared = PreparedPublicKey::new(&key).unwrap();
    let signature = hex(f["signature"].as_str().unwrap());
    let message = hex(f["message"].as_str().unwrap());
    for backend in [
        Backend::Baseline,
        Backend::Outer4,
        Backend::Public31,
        Backend::Public31Compact,
    ] {
        assert!(!key.verify(&message, &signature[..383], backend));
        assert!(!prepared.verify(&message, &n, backend));
        assert!(!key.verify(b"changed", &signature, backend));
    }
    assert!(PublicKey::from_modulus(&n[..383]).is_err());
    n[0] &= 127;
    assert!(PublicKey::from_modulus(&n).is_err());
    n = key.modulus().to_vec();
    n[383] &= 254;
    assert!(PublicKey::from_modulus(&n).is_err());
}

#[test]
fn public_benchmark_fixtures_are_valid_for_all_kernels() {
    for (size, bytes) in [
        (32, include_bytes!("../fixtures/repeated-32.bin").as_slice()),
        (
            128,
            include_bytes!("../fixtures/repeated-128.bin").as_slice(),
        ),
        (
            256,
            include_bytes!("../fixtures/repeated-256.bin").as_slice(),
        ),
        (
            512,
            include_bytes!("../fixtures/repeated-512.bin").as_slice(),
        ),
        (
            2048,
            include_bytes!("../fixtures/repeated-2048.bin").as_slice(),
        ),
    ] {
        let key = PublicKey::from_modulus(&bytes[..384]).unwrap();
        let digest: &[u8; 32] = bytes[384 + size..416 + size].try_into().unwrap();
        let signature = &bytes[416 + size..];
        for backend in [
            Backend::Baseline,
            Backend::Outer4,
            Backend::Public31,
            Backend::Public31Compact,
        ] {
            assert!(key.verify(&bytes[384..384 + size], signature, backend));
            assert!(key.verify_digest(digest, signature, backend));
        }
    }
    let cohort = include_bytes!("../fixtures/cohort.bin");
    assert_eq!(cohort.len(), 500 * 1056);
    for row in cohort.chunks_exact(1056) {
        let key = PublicKey::from_modulus(&row[..384]).unwrap();
        let prepared = PreparedPublicKey::new(&key).unwrap();
        let digest: &[u8; 32] = row[640..672].try_into().unwrap();
        for backend in [
            Backend::Baseline,
            Backend::Outer4,
            Backend::Public31,
            Backend::Public31Compact,
        ] {
            assert!(key.verify(&row[384..640], &row[672..1056], backend));
            assert!(prepared.verify(&row[384..640], &row[672..1056], backend));
            assert!(prepared.verify_digest(digest, &row[672..1056], backend));
        }
    }
}
