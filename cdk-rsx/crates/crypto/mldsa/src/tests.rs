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
        let mut bytes = Aligned([0xff; WORKSPACE_BYTES + 16]);
        assert_eq!(
            with_workspace(&mut bytes.0, |w| {
                w.prepare_paired(&pk);
                w.verify(&msg, &ctx, &sig)
            }),
            Some(true)
        );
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

#[repr(align(8))]
struct Aligned([u8; WORKSPACE_BYTES + 16]);

#[test]
fn byte_workspace_admission_and_key_replacement() {
    assert_eq!(WORKSPACE_BYTES, 28_736);
    assert_eq!(WORKSPACE_ALIGN, core::mem::align_of::<u64>());
    let mut buffer = Aligned([0xa5; WORKSPACE_BYTES + 16]);
    for len in [0, 1, WORKSPACE_BYTES - 1] {
        assert!(with_workspace(&mut buffer.0[..len], |_| panic!("short")).is_none());
    }
    for offset in 1..WORKSPACE_ALIGN {
        assert!(with_workspace(&mut buffer.0[offset..], |_| panic!("misaligned")).is_none());
    }
    assert!(buffer.0.iter().all(|&b| b == 0xa5));

    let a = keygen_from_seed(&[21; 32]);
    let b = keygen_from_seed(&[22; 32]);
    let msg = b"reuse after any result";
    let ctx = &[7; MAX_CONTEXT_BYTES];
    let sig_a = a.secret.sign_deterministic(msg, ctx).unwrap();
    let sig_b = b.secret.sign_deterministic(msg, ctx).unwrap();
    let mut extended = [0; SIGNATURE_BYTES + 1];
    extended[..SIGNATURE_BYTES].copy_from_slice(&sig_a);
    let mut bad_hint = sig_a;
    bad_hint[SIGNATURE_BYTES - 1] = 81;
    let mut bad_norm = sig_a;
    bad_norm[32..35].fill(0);

    // Reborrow the same dirty bytes, first at exact length then with a tail.
    for len in [WORKSPACE_BYTES, WORKSPACE_BYTES + 8] {
        let result = with_workspace(&mut buffer.0[8..8 + len], |w| {
            assert!(!w.verify(msg, ctx, &sig_a));
            for (key, valid, wrong) in [
                (&a.public, &sig_a, &sig_b),
                (&b.public, &sig_b, &sig_a),
                (&a.public, &sig_a, &sig_b),
            ] {
                w.prepare_paired_bytes(key.as_bytes());
                let control = key.prepare_paired();
                for (m, c, s) in [
                    (msg.as_slice(), ctx.as_slice(), valid.as_slice()),
                    (msg, ctx, wrong),
                    (msg, ctx, &valid[..SIGNATURE_BYTES - 1]),
                    (msg, ctx, &extended),
                    (msg, &[0; MAX_CONTEXT_BYTES + 1], valid),
                    (msg, ctx, &bad_hint),
                    (msg, ctx, &bad_norm),
                    (b"other", ctx, valid),
                    (msg, b"", valid),
                ] {
                    assert_eq!(w.verify(m, c, s), control.verify(m, c, s));
                    assert!(w.verify(msg, ctx, valid));
                }
            }
            3
        });
        assert_eq!(result, Some(3));
        assert_eq!(&buffer.0[..8], &[0xa5; 8]);
        assert_eq!(&buffer.0[8 + WORKSPACE_BYTES..], &[0xa5; 8]);
    }
}

#[test]
fn fresh_pairs_preserve_order_and_expire_preparation() {
    // Independent RustCrypto signatures, different message and context lengths.
    let a = ml_dsa::SigningKey::<MlDsa44>::from_seed(&[81; 32].into());
    let b = ml_dsa::SigningKey::<MlDsa44>::from_seed(&[82; 32].into());
    let keys = [a.verifying_key().encode(), b.verifying_key().encode()];
    let keys = keys
        .each_ref()
        .map(|key| key.as_slice().try_into().unwrap());
    let messages: [&[u8]; 2] = [b"", &[4; 8192]];
    let contexts: [&[u8]; 2] = [b"ctx", &[5; MAX_CONTEXT_BYTES]];
    let signatures = [a.expanded_key(), b.expanded_key()];
    let sig = [0, 1].map(|i| {
        signatures[i]
            .sign_deterministic(messages[i], contexts[i])
            .unwrap()
            .encode()
    });
    let valid = sig.each_ref().map(|s| s.as_slice());
    let mut buffer = Aligned([0xa5; WORKSPACE_BYTES + 16]);
    with_workspace(&mut buffer.0[8..], |work| {
        for lane in 0..2 {
            let mut wrong = sig[lane];
            wrong[0] ^= 1;
            let mut hint = sig[lane];
            hint[SIGNATURE_BYTES - 1] = 81;
            let mut norm = sig[lane];
            norm[32..35].fill(0);
            let mut expected = [true; 2];
            expected[lane] = false;
            for invalid in [
                wrong.as_slice(),
                hint.as_slice(),
                norm.as_slice(),
                &valid[lane][..SIGNATURE_BYTES - 1],
                &[0; SIGNATURE_BYTES + 1],
                valid[1 - lane],
            ] {
                let mut inputs = valid;
                inputs[lane] = invalid;
                work.prepare_paired_bytes(keys[0]);
                assert!(work.verify(messages[0], contexts[0], valid[0]));
                assert_eq!(
                    work.verify_pair_bytes(keys, messages, contexts, inputs),
                    expected
                );
                assert!(!work.verify(messages[0], contexts[0], valid[0]));
                assert_eq!(
                    work.verify_pair_bytes(keys, messages, contexts, valid),
                    [true; 2]
                );
                assert!(!work.verify(messages[1], contexts[1], valid[1]));
            }
            let mut bad_ctx = contexts;
            bad_ctx[lane] = &[0; MAX_CONTEXT_BYTES + 1];
            assert_eq!(
                work.verify_pair_bytes(keys, messages, bad_ctx, valid),
                expected
            );
            let mut bad_msg = messages;
            bad_msg[lane] = b"wrong";
            assert_eq!(
                work.verify_pair_bytes(keys, bad_msg, contexts, valid),
                expected
            );
            let mut bad_keys = keys;
            bad_keys[lane] = keys[1 - lane];
            assert_eq!(
                work.verify_pair_bytes(bad_keys, messages, contexts, valid),
                expected
            );
        }
        assert_eq!(
            work.verify_pair_bytes(keys, messages, contexts, [b""; 2]),
            [false; 2]
        );
        assert_eq!(
            work.verify_pair_bytes(keys, messages, contexts, valid),
            [true; 2]
        );
    })
    .unwrap();
    assert_eq!(&buffer.0[..8], &[0xa5; 8]);
    assert_eq!(&buffer.0[8 + WORKSPACE_BYTES..], &[0xa5; 8]);
}

#[test]
fn pairs_and_odd_tail_match_upstream_after_rejection_and_key_changes() {
    let a = keygen_from_seed(&[90; 32]);
    let b = keygen_from_seed(&[91; 32]);
    let keys = [&a.public, &b.public];
    let mut bytes = Aligned([0x5a; WORKSPACE_BYTES + 16]);
    with_workspace(&mut bytes.0, |w| {
        // Equal lengths select paired hashing. Include both sides of the
        // padded SHAKE256 rate boundary and a multi-block input.
        for (m, c) in [(36, 0), (65, 4), (66, 4), (512, MAX_CONTEXT_BYTES)] {
            let messages: [&[u8]; 2] = [&[1; 512][..m], &[2; 512][..m]];
            let contexts: [&[u8]; 2] = [&[3; MAX_CONTEXT_BYTES][..c], &[4; MAX_CONTEXT_BYTES][..c]];
            let secrets = [&a.secret, &b.secret];
            let sigs = [0, 1].map(|i| {
                secrets[i]
                    .sign_deterministic(messages[i], contexts[i])
                    .unwrap()
            });
            let valid = sigs.each_ref().map(|s| s.as_slice());
            let mut bad = sigs;
            bad[0][31] ^= 0x80;
            bad[1][0] ^= 1;
            let mut malformed = sigs[0];
            malformed[SIGNATURE_BYTES - 4] = 81;
            let mut check =
                |keys: [&PublicKey; 2], msgs: [&[u8]; 2], ctx: [&[u8]; 2], sigs: [&[u8]; 2]| {
                    let oracle = [0, 1].map(|i| keys[i].verify(msgs[i], ctx[i], sigs[i]));
                    assert_eq!(
                        w.verify_pair_bytes(keys.map(PublicKey::as_bytes), msgs, ctx, sigs),
                        oracle
                    );
                };
            check(keys, messages, contexts, valid);
            check([keys[1], keys[0]], messages, contexts, valid);
            check([keys[1]; 2], messages, contexts, valid);
            check(keys, [messages[0]; 2], contexts, valid);
            check(keys, messages, [contexts[1]; 2], valid);
            check(keys, messages, contexts, [&bad[0], &bad[1]]);
            check(keys, messages, contexts, [&malformed, &bad[1]]);
            check(keys, messages, contexts, [&malformed, &valid[1][1..]]);
            check(
                keys,
                messages,
                contexts,
                [valid[0], &[0; SIGNATURE_BYTES + 1]],
            );
            check(keys, messages, contexts, valid);
            for i in [1, 0] {
                assert!(!w.verify(messages[i], contexts[i], valid[i]));
                w.prepare_paired_bytes(keys[i].as_bytes());
                for sig in [bad[i].as_slice(), &malformed, valid[i]] {
                    assert_eq!(
                        w.verify(messages[i], contexts[i], sig),
                        keys[i].verify(messages[i], contexts[i], sig)
                    );
                }
                // A new pair consumes the odd tail's preparation.
                assert_eq!(
                    w.verify_pair_bytes(keys.map(PublicKey::as_bytes), messages, contexts, valid),
                    [true; 2]
                );
            }
        }
    })
    .unwrap();
    assert_eq!(bytes.0[WORKSPACE_BYTES..], [0x5a; 16]);
}
