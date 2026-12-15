//! Import-free Chromium fixture. All inputs and keys are disposable test data.
mod batch;
mod worker;
use cdk_rsx_crypto_hash::{baseline, keccak as k};
use cdk_rsx_crypto_mldsa as ml;
use cdk_rsx_crypto_slhdsa as slh;
use ml_dsa::MlDsa44;
use serde_json::Value;

// Reuse the leanVM byte comparisons, bit flip and short-signature rejection.
// Exports verify_kat and sign_kat.
#[path = "../../../../../cdk-rsx/crates/crypto/lean-sphincs/examples/lean_sphincs_kat.rs"]
mod lean;

macro_rules! vector {
    ($path:literal) => {
        include_str!(concat!("../../../../../cdk-rsx/crates/crypto/", $path))
    };
}

#[unsafe(no_mangle)]
pub extern "C" fn wasm32_simd128() -> bool {
    cfg!(all(target_arch = "wasm32", target_feature = "simd128"))
}

#[unsafe(no_mangle)]
pub extern "C" fn keccak256() -> bool {
    let abc =
        hex::decode("4e03657aea45a94fc7d47ba826c8d667c0d1e6e33a64a036ec44f58fa12d6c45").unwrap();
    assert_eq!(k::keccak256_fixed(b"abc"), abc.as_slice());
    let mut scalar = k::Keccak256Scalar::new();
    let mut pair = k::Keccak256x2::new();
    let a = [0xa3; 200];
    let b = [0x5c; 200];
    for (left, right) in a.chunks(13).zip(b.chunks(13)) {
        scalar.update(left);
        pair.update([left, right]).unwrap();
    }
    let expected = [baseline::keccak256(&a), baseline::keccak256(&b)];
    assert_eq!(scalar.finalize(), expected[0]);
    pair.finalize() == expected
}

// Exercise non-aligned reads and writes across both sponge rates. The first
// lane uses the NIST answer and the second uses a distinct RustCrypto control.
macro_rules! shake {
    ($name:ident, $scalar:ident, $pair:ident, $empty:literal, $long:literal) => {
        #[unsafe(no_mangle)]
        pub extern "C" fn $name() -> bool {
            for (len, answer) in [(0, vector!($empty)), (200, vector!($long))] {
                let mut scalar = k::$scalar::new();
                let mut pair = k::$pair::new();
                let a = &[0xa3; 200][..len];
                let b = &[0x5c; 200][..len];
                for (left, right) in a.chunks(13).zip(b.chunks(13)) {
                    scalar.update(left);
                    pair.update([left, right]).unwrap();
                }
                let mut scalar = scalar.finalize();
                let mut pair = pair.finalize();
                let mut single = [0; 512];
                let mut first = [0; 512];
                let mut second = [0; 512];
                for ((out, left), right) in single
                    .chunks_mut(19)
                    .zip(first.chunks_mut(19))
                    .zip(second.chunks_mut(19))
                {
                    scalar.squeeze(out);
                    pair.squeeze([left, right]).unwrap();
                }
                let expected = hex::decode(answer.lines().collect::<String>()).unwrap();
                assert_eq!(single, expected.as_slice());
                assert_eq!(first, single);
                baseline::$name(b, &mut single);
                assert_eq!(second, single);
            }
            true
        }
    };
}

shake!(
    shake128,
    Shake128,
    Shake128x2,
    "hash/tests/vectors/SHAKE128_Msg0.txt",
    "hash/tests/vectors/SHAKE128_Msg1600.txt"
);
shake!(
    shake256,
    Shake256,
    Shake256x2,
    "hash/tests/vectors/SHAKE256_Msg0.txt",
    "hash/tests/vectors/SHAKE256_Msg1600.txt"
);

fn bytes(case: &Value, field: &str) -> Vec<u8> {
    hex::decode(case[field].as_str().unwrap()).unwrap()
}

fn check_signature(case: &Value, valid: bool, verify: impl Fn(&[u8], &[u8], &[u8], bool)) {
    let mut msg = bytes(case, "message");
    let mut ctx = bytes(case, "context");
    let mut sig = bytes(case, "signature");
    verify(&msg, &ctx, &sig, valid);
    if valid {
        msg[0] ^= 1;
        verify(&msg, &ctx, &sig, false);
        msg[0] ^= 1;
        ctx[0] ^= 1;
        verify(&msg, &ctx, &sig, false);
        ctx[0] ^= 1;
        for i in [0, sig.len() - 1] {
            sig[i] ^= 1;
            verify(&msg, &ctx, &sig, false);
            sig[i] ^= 1;
        }
        verify(&msg, &ctx, &sig[1..], false);
        verify(&msg, &ctx, &sig, true);
    }
}

fn check_ml(pk: &ml::PublicKey, msg: &[u8], ctx: &[u8], sig: &[u8], expected: bool) {
    assert_eq!(pk.verify(msg, ctx, sig), expected);
    assert_eq!(pk.verify_streaming(msg, ctx, sig), expected);
    assert_eq!(pk.prepare().verify(msg, ctx, sig), expected);
    assert_eq!(pk.prepare_paired().verify(msg, ctx, sig), expected);
}

#[unsafe(no_mangle)]
pub extern "C" fn mldsa44() -> bool {
    let key: Value = serde_json::from_str(vector!("mldsa/tests/vectors/keyGen-1.json")).unwrap();
    let seed: [u8; 32] = bytes(&key, "seed").try_into().unwrap();
    let pair = ml::keygen_from_seed(&seed);
    assert_eq!(pair.public.as_bytes(), bytes(&key, "pk").as_slice());
    assert_eq!(
        *pair.secret.to_expanded_bytes(),
        bytes(&key, "sk").as_slice()
    );

    // ACVP sigGen supplies expanded keys without the seeds required by the
    // SDK signer. Verify those signatures, then sign the same inputs with
    // keyGen-1 and compare all bytes with independent RustCrypto signatures.
    let reference = ml_dsa::SigningKey::<MlDsa44>::from_seed(&seed.into());
    for text in [
        vector!("mldsa/tests/vectors/sigGen-6.json"),
        vector!("mldsa/tests/vectors/sigGen-182.json"),
    ] {
        let case: Value = serde_json::from_str(text).unwrap();
        let pk = ml::PublicKey::from_bytes(&bytes(&case, "pk")).unwrap();
        check_signature(&case, true, |m, c, s, valid| check_ml(&pk, m, c, s, valid));
        let msg = bytes(&case, "message");
        let ctx = bytes(&case, "context");
        let (actual, expected) = if case["rnd"].is_null() {
            (
                pair.secret.sign_deterministic(&msg, &ctx).unwrap(),
                reference
                    .expanded_key()
                    .sign_deterministic(&msg, &ctx)
                    .unwrap(),
            )
        } else {
            let rnd: [u8; 32] = bytes(&case, "rnd").try_into().unwrap();
            (
                pair.secret.sign(&msg, &ctx, &rnd).unwrap(),
                reference
                    .expanded_key()
                    .sign_internal(&[&[0, ctx.len() as u8], &ctx, &msg], &rnd.into()),
            )
        };
        assert_eq!(actual, expected.encode().as_slice());
        check_ml(&pair.public, &msg, &ctx, &actual, true);
    }
    true
}

#[unsafe(no_mangle)]
pub extern "C" fn slhdsa_shake_128s() -> bool {
    let cases: Vec<Value> =
        serde_json::from_str(vector!("slhdsa/tests/vectors/sigver.json")).unwrap();
    assert_eq!(cases.len(), 14);
    let mut accepted = 0;
    for case in cases {
        let pk = slh::PublicKey::from_bytes(&bytes(&case, "pk")).unwrap();
        let expected = case["testPassed"].as_bool().unwrap();
        accepted += usize::from(expected);
        check_signature(&case, expected, |m, c, s, valid| {
            assert_eq!(pk.verify(m, c, s), valid);
            assert_eq!(pk.verify_paired(m, c, s), valid);
        });
    }
    accepted == 2
}

#[unsafe(no_mangle)]
pub extern "C" fn slhdsa_sign() -> bool {
    let cases: Vec<Value> =
        serde_json::from_str(vector!("slhdsa/tests/vectors/siggen.json")).unwrap();
    // One deterministic and one hedged pure signing example from ACVP.
    for (i, id) in [(0, 214), (7, 526)] {
        let c = &cases[i];
        assert_eq!(c["tcId"], id);
        let sk = bytes(c, "sk");
        let pair = slh::keygen_from_seed(sk[..slh::SEED_BYTES].try_into().unwrap());
        assert_eq!(pair.public.as_bytes(), bytes(c, "pk").as_slice());
        assert_eq!(*pair.secret.to_expanded_bytes(), sk.as_slice());
        let msg = bytes(c, "message");
        let ctx = bytes(c, "context");
        let sig = if i == 0 {
            pair.secret.sign_deterministic(&msg, &ctx)
        } else {
            pair.secret.sign(
                &msg,
                &ctx,
                bytes(c, "additionalRandomness")
                    .as_slice()
                    .try_into()
                    .unwrap(),
            )
        }
        .unwrap();
        assert_eq!(sig, bytes(c, "signature").as_slice());
        assert!(pair.public.verify_paired(&msg, &ctx, &sig));
    }
    true
}

#[unsafe(no_mangle)]
pub extern "C" fn lean_xmss() -> bool {
    use cdk_rsx_crypto_lean_xmss as xm;
    let row =
        include_bytes!("../../../../../cdk-rsx/crates/crypto/lean-xmss/tests/vectors/known.kat");
    let (key, tail) = row.split_at(xm::PUBLIC_KEY_BYTES);
    let (message, sig) = tail.split_at(xm::MESSAGE_BYTES);
    let mut bad = sig.to_vec();
    bad[xm::SIGNATURE_BYTES - 1] ^= 1;
    assert!(xm::verify_bytes(key, message, sig));
    assert!(xm::verify_bytes_paired(key, message, sig));
    assert_eq!(
        xm::verify_bytes_x2([key, key], [message, message], [sig, &bad]),
        [true, false]
    );
    xm::verify_bytes_x2([key, key], [message, message], [&bad[..10], sig]) == [false, true]
}

#[unsafe(no_mangle)]
pub extern "C" fn xwing() -> bool {
    use cdk_rsx_crypto_xwing as x;
    let rows: &[u8; 3 * 2464] =
        include_bytes!("../../../../../cdk-rsx/crates/crypto/xwing/tests/vectors/draft11.kat");
    for r in rows.as_chunks::<2464>().0 {
        let keys = x::keygen_from_seed(r[..32].try_into().unwrap());
        assert_eq!(keys.public.to_bytes(), r[32..1248]);
        let pk = x::EncapsulationKey::from_bytes(&r[32..1248]).unwrap();
        let (ct, ss) = pk.encapsulate_from_seed(r[1248..1312].try_into().unwrap());
        assert_eq!(ct.to_bytes(), r[1312..2432]);
        assert_eq!(ss.as_bytes(), &r[2432..]);
        let ct = x::Ciphertext::from_bytes(&r[1312..2432]).unwrap();
        assert_eq!(
            keys.secret.decapsulate(&ct).unwrap().as_bytes(),
            ss.as_bytes()
        );
        assert_eq!(
            keys.secret.prepare().decapsulate(&ct).unwrap().as_bytes(),
            ss.as_bytes()
        );
    }
    true
}
