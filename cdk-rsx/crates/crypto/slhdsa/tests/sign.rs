#![cfg(feature = "signing")]

use cdk_rsx_crypto_slhdsa::{
    EXPANDED_SECRET_KEY_BYTES, Error, MAX_CONTEXT_BYTES, PublicKey, RANDOMNESS_BYTES, SEED_BYTES,
    SigningKey, keygen_from_seed,
};
mod common;
use common::decode;

#[test]
fn acvp_keygen() {
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("vectors/keygen.json")).unwrap();
    assert_eq!(cases.len(), 10);
    for case in cases {
        let seed = ["skSeed", "skPrf", "pkSeed"]
            .map(|k| decode(&case[k]))
            .concat();
        let pair = keygen_from_seed(seed.as_slice().try_into().unwrap());
        assert_eq!(pair.public.as_bytes().as_slice(), decode(&case["pk"]));
        assert_eq!(
            pair.secret.to_expanded_bytes().as_slice(),
            decode(&case["sk"])
        );
    }
}

fn acvp_sign(deterministic: bool) {
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("vectors/siggen.json")).unwrap();
    let mut count = 0;
    for case in cases {
        if case.get("additionalRandomness").is_none() != deterministic {
            continue;
        }
        let public = PublicKey::from_bytes(&decode(&case["pk"])).unwrap();
        let key = SigningKey::from_expanded_bytes(&decode(&case["sk"]), &public).unwrap();
        let message = decode(&case["message"]);
        let context = decode(&case["context"]);
        let signature = if deterministic {
            key.sign_deterministic(&message, &context)
        } else {
            let rnd = decode(&case["additionalRandomness"]);
            key.sign(&message, &context, rnd.as_slice().try_into().unwrap())
        }
        .unwrap();
        assert!(
            signature.as_slice() == decode(&case["signature"]),
            "tcId {}",
            case["tcId"]
        );
        // Both verification paths are independent of the signing backend.
        assert!(public.verify(&message, &context, &signature));
        assert!(public.verify_paired(&message, &context, &signature));
        count += 1;
    }
    assert_eq!(count, 7);
}

#[test]
fn acvp_external_pure_deterministic() {
    acvp_sign(true);
}

#[test]
fn acvp_external_pure_hedged() {
    acvp_sign(false);
}

#[test]
fn checked_import_and_context_limits() {
    let seed = core::array::from_fn(|i| i as u8);
    let pair = keygen_from_seed(&seed);
    let other = PublicKey::from_bytes(&[0; 32]).unwrap();
    let encoded = pair.secret.to_expanded_bytes();
    for length in [SEED_BYTES - 1, SEED_BYTES + 1] {
        assert_eq!(
            SigningKey::from_seed(&encoded[..length], &pair.public).err(),
            Some(Error::InvalidLength)
        );
    }
    for length in [EXPANDED_SECRET_KEY_BYTES - 1, EXPANDED_SECRET_KEY_BYTES + 1] {
        assert_eq!(
            SigningKey::from_expanded_bytes(&vec![0; length], &pair.public).err(),
            Some(Error::InvalidLength)
        );
    }
    assert_eq!(
        SigningKey::from_seed(&seed, &other).err(),
        Some(Error::KeyMismatch)
    );
    assert_eq!(
        SigningKey::from_expanded_bytes(&*encoded, &other).err(),
        Some(Error::KeyMismatch)
    );
    for offset in [0, 32, 63] {
        let mut bad = encoded.clone();
        bad[offset] ^= 1;
        assert_eq!(
            SigningKey::from_expanded_bytes(&*bad, &pair.public).err(),
            Some(Error::KeyMismatch)
        );
    }
    // SK.prf does not contribute to the public key. It needs separate integrity protection.
    let mut different_prf = encoded.clone();
    different_prf[16] ^= 1;
    assert!(SigningKey::from_expanded_bytes(&*different_prf, &pair.public).is_ok());

    let key = SigningKey::from_seed(&seed, &pair.public).unwrap();
    let oversized = &[0; MAX_CONTEXT_BYTES + 1];
    assert_eq!(
        key.sign_deterministic(b"", oversized).err(),
        Some(Error::ContextTooLong)
    );
    assert_eq!(
        key.sign(b"", oversized, &[0; RANDOMNESS_BYTES]).err(),
        Some(Error::ContextTooLong)
    );

    let deterministic = key.sign_deterministic(b"", b"").unwrap();
    let explicit = key.sign(b"", b"", seed[32..].try_into().unwrap()).unwrap();
    assert!(explicit == deterministic);
    let zero = key.sign(b"", b"", &[0; RANDOMNESS_BYTES]).unwrap();
    assert!(zero != deterministic);
    for signature in [&deterministic, &zero] {
        assert!(pair.public.verify(b"", b"", signature));
        assert!(!pair.public.verify(b"x", b"", signature));
        assert!(!pair.public.verify_paired(b"", b"x", signature));
    }
}
