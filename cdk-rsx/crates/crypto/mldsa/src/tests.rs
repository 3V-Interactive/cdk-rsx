use super::*;
use ml_dsa::{Keypair, MlDsa44};
use serde_json::Value;

fn decode<const N: usize>(value: &Value) -> [u8; N] {
    let mut bytes = [0; N];
    hex::decode_to_slice(value.as_str().unwrap(), &mut bytes).unwrap();
    bytes
}

#[test]
fn acvp_keygen() {
    let v: Value = serde_json::from_str(include_str!("../tests/vectors/keyGen-1.json")).unwrap();
    let pair = keygen_from_seed(&decode(&v["seed"]));
    assert_eq!(pair.public.as_bytes(), &decode(&v["pk"]));
    assert_eq!(*pair.secret.to_expanded_bytes(), decode(&v["sk"]));
}

#[test]
fn acvp_external_pure_sign_and_verify() {
    for case in [
        include_str!("../tests/vectors/sigGen-6.json"),
        include_str!("../tests/vectors/sigGen-182.json"),
    ] {
        let v: Value = serde_json::from_str(case).unwrap();
        let msg = hex::decode(v["message"].as_str().unwrap()).unwrap();
        let ctx = hex::decode(v["context"].as_str().unwrap()).unwrap();
        // ACVP supplies expanded keys without ξ. Restrict this import to known
        // vectors. The public API always rebuilds secret material from ξ.
        let sk = SigningKey(backend::PrivateKey::try_from_bytes(decode(&v["sk"])).unwrap());
        let pk = PublicKey::from_bytes(&decode::<PUBLIC_KEY_BYTES>(&v["pk"])).unwrap();
        let sig = if v["rnd"].is_null() {
            sk.sign_deterministic(&msg, &ctx)
        } else {
            sk.sign(&msg, &ctx, &decode(&v["rnd"]))
        }
        .unwrap();
        assert_eq!(sig, decode(&v["signature"]));
        assert!(pk.verify(&msg, &ctx, &sig));
        assert!(pk.verify_streaming(&msg, &ctx, &sig));
        assert!(pk.prepare().verify(&msg, &ctx, &sig));
        assert!(pk.prepare_paired().verify(&msg, &ctx, &sig));
    }
}

#[test]
fn bidirectional_rustcrypto() {
    let message: [u8; 8192] = core::array::from_fn(|i| (i ^ (i >> 8)) as u8);
    for (i, len) in [
        0, 1, 32, 63, 135, 136, 137, 167, 168, 169, 2048, 8192,
        // With the corresponding contexts these fill 135 and 136 bytes of SHAKE256.
        69, 69,
    ]
    .into_iter()
    .enumerate()
    {
        let seed = [i as u8; SEED_BYTES];
        let msg = &message[..len];
        let ctx = &message[..[0, 1, 23, 255][i % 4]];
        let rnd = [0x80 + i as u8; RANDOMNESS_BYTES];
        let pair = keygen_from_seed(&seed);
        let reference = ml_dsa::SigningKey::<MlDsa44>::from_seed(&seed.into());
        let vk = reference.verifying_key();
        assert_eq!(vk.encode().as_slice(), pair.public.as_bytes());
        let imported = SigningKey::from_seed(&seed, &pair.public).unwrap();

        let deterministic = reference
            .expanded_key()
            .sign_deterministic(msg, ctx)
            .unwrap();
        // Independent producer with exact pure framing and externally supplied rnd.
        let hedged = reference
            .expanded_key()
            .sign_internal(&[&[0, ctx.len() as u8], ctx, msg], &rnd.into());
        for (ours, theirs) in [
            (
                imported.sign_deterministic(msg, ctx).unwrap(),
                deterministic,
            ),
            (pair.secret.sign(msg, ctx, &rnd).unwrap(), hedged),
        ] {
            let encoded = theirs.encode();
            assert_eq!(encoded.as_slice(), &ours);
            let decoded = ml_dsa::Signature::<MlDsa44>::try_from(ours.as_slice()).unwrap();
            assert!(vk.verify_with_context(msg, ctx, &decoded));
            assert!(pair.public.verify(msg, ctx, encoded.as_slice()));
            assert!(pair.public.verify_streaming(msg, ctx, encoded.as_slice()));
            assert!(pair.public.prepare().verify(msg, ctx, encoded.as_slice()));
            assert!(
                pair.public
                    .prepare_paired()
                    .verify(msg, ctx, encoded.as_slice())
            );
        }
    }
}

#[test]
fn import_and_context_boundaries() {
    let pair = keygen_from_seed(&[7; 32]);
    for len in [0, PUBLIC_KEY_BYTES - 1, PUBLIC_KEY_BYTES + 1] {
        assert!(matches!(
            PublicKey::from_bytes(&[0; PUBLIC_KEY_BYTES + 1][..len]),
            Err(Error::InvalidLength)
        ));
    }
    for seed in [&[7; 31][..], &[7; 33][..]] {
        assert!(matches!(
            SigningKey::from_seed(seed, &pair.public),
            Err(Error::InvalidLength)
        ));
    }
    assert!(matches!(
        SigningKey::from_seed(&[8; 32], &pair.public),
        Err(Error::KeyMismatch)
    ));
    assert_eq!(
        pair.secret.sign_deterministic(b"m", &[1; 256]),
        Err(Error::ContextTooLong)
    );
    let sig = pair.secret.sign_deterministic(b"m", b"").unwrap();
    assert_eq!(sig, pair.secret.sign(b"m", b"", &[0; 32]).unwrap());
    assert!(!pair.public.verify(b"m", &[0; 256], &sig));
    assert!(!pair.public.verify(b"m", b"", &sig[..SIGNATURE_BYTES - 1]));
    assert!(!pair.public.verify(b"m", b"", &[0; SIGNATURE_BYTES + 1]));
}

#[test]
fn negative_encodings_binding_and_recovery() {
    let pair = keygen_from_seed(&[3; 32]);
    let msg = b"bounded public workspace";
    let ctx = b"test";
    let sig = pair.secret.sign(msg, ctx, &[6; 32]).unwrap();
    let prepared = pair.public.prepare();
    let paired = pair.public.prepare_paired();
    let mut scratch = VerificationScratch::default();
    let mut reject = |m: &[u8], c: &[u8], s: &[u8]| {
        assert!(!pair.public.verify(m, c, s));
        assert!(
            !pair
                .public
                .verify_streaming_with_scratch(m, c, s, &mut scratch)
        );
        assert!(!prepared.verify_with_scratch(m, c, s, &mut scratch));
        assert!(!paired.verify_with_scratch(m, c, s, &mut scratch));
        assert!(paired.verify_with_scratch(msg, ctx, &sig, &mut scratch));
        assert!(prepared.verify_with_scratch(msg, ctx, &sig, &mut scratch));
        assert!(
            pair.public
                .verify_streaming_with_scratch(msg, ctx, &sig, &mut scratch)
        );
    };

    reject(b"changed", ctx, &sig);
    reject(msg, b"Test", &sig);
    reject(msg, &[0; 256], &sig);
    reject(msg, ctx, &sig[..SIGNATURE_BYTES - 1]);
    let mut extended = [0; SIGNATURE_BYTES + 1];
    extended[..SIGNATURE_BYTES].copy_from_slice(&sig);
    reject(msg, ctx, &extended);

    for i in (0..sig.len()).step_by(37) {
        let mut bad = sig;
        bad[i] ^= 0x80;
        reject(msg, ctx, &bad);
    }
    // Both signs of the strict norm boundary, plus packed extrema.
    for value in [0u32, 78, (2 << 17) - 78, (2 << 17) - 1] {
        let mut bad = sig;
        bad[32..34].copy_from_slice(&value.to_le_bytes()[..2]);
        bad[34] = (bad[34] & !3) | ((value >> 16) as u8);
        reject(msg, ctx, &bad);
    }
    const H: usize = SIGNATURE_BYTES - 84;
    for (positions, ends) in [
        ([1, 1], [2, 2, 2, 2]),  // duplicate
        ([2, 1], [2, 2, 2, 2]),  // descending
        ([0, 1], [1, 0, 1, 1]),  // decreasing endpoints
        ([0, 0], [0, 0, 0, 81]), // too many
        ([1, 0], [0, 0, 0, 0]),  // nonzero padding
    ] {
        let mut bad = sig;
        bad[H..].fill(0);
        bad[H..H + 2].copy_from_slice(&positions);
        bad[H + 80..].copy_from_slice(&ends);
        reject(msg, ctx, &bad);
    }
    // A nonzero padding byte on a real, otherwise valid signature would
    // preserve the equation if the verifier skipped canonicality checks.
    let mut bad = sig;
    let used = usize::from(bad[SIGNATURE_BYTES - 1]);
    assert!(used < 80);
    bad[H + used] = 1;
    reject(msg, ctx, &bad);

    for offset in [0, 32, PUBLIC_KEY_BYTES - 1] {
        let mut bytes = *pair.public.as_bytes();
        bytes[offset] ^= 1;
        let wrong = PublicKey::from_bytes(&bytes).unwrap();
        assert!(!wrong.verify(msg, ctx, &sig));
        assert!(!wrong.verify_streaming(msg, ctx, &sig));
        assert!(!wrong.prepare().verify(msg, ctx, &sig));
        assert!(!wrong.prepare_paired().verify(msg, ctx, &sig));
    }
}

#[test]
fn workspace_bounds() {
    assert_eq!(core::mem::size_of::<PreparedPublicKey>(), 20_544);
    assert_eq!(core::mem::size_of::<VerificationScratch>(), 8_192);
}
