//! A downstream archive consumer. All seeds are public test inputs.
use cdk_rsx_crypto_lean_sphincs as lean;
use cdk_rsx_crypto_lean_xmss as xmss;
use cdk_rsx_crypto_mldsa as ml;
use cdk_rsx_crypto_slhdsa as slh;
use cdk_rsx_crypto_xwing as xwing;
use cdk_rsx_platform::scratch::Workspace;

#[unsafe(no_mangle)]
pub extern "C" fn check() -> bool {
    let keys = ml::keygen_from_seed(&[7; 32]);
    let other = ml::keygen_from_seed(&[8; 32]);
    let msg = b"downstream archive";
    let mut sig = keys.secret.sign_deterministic(msg, b"").unwrap();
    let other_sig = other.secret.sign_deterministic(msg, b"").unwrap();
    let scratch = Workspace::new(ml::WORKSPACE_BYTES);
    let ok = scratch
        .with_bytes(ml::WORKSPACE_BYTES, |bytes| {
            ml::with_workspace(bytes, |w| {
                w.prepare_paired_bytes(keys.public.as_bytes());
                let valid = w.verify(msg, b"", &sig);
                sig[0] ^= 1;
                let invalid = !w.verify(msg, b"", &sig);
                let verdicts = w.verify_pair_bytes(
                    [keys.public.as_bytes(), other.public.as_bytes()],
                    [msg, msg],
                    [b"", b""],
                    [&sig, &other_sig],
                );
                valid && invalid && verdicts == [false, true] && !w.verify(msg, b"", &other_sig)
            })
            .unwrap()
        })
        .unwrap();
    let clean = scratch
        .with_bytes(ml::WORKSPACE_BYTES, |bytes| bytes.iter().all(|b| *b == 0))
        .unwrap();
    let pair = xwing::keygen_from_seed(&[9; 32]);
    let (ciphertext, shared) = pair.public.encapsulate_from_seed(&[4; 64]);
    let opened = pair.secret.prepare().decapsulate(&ciphertext).unwrap();
    ok && clean
        && shared.as_bytes() == opened.as_bytes()
        && !lean::verify_bytes_paired(&[0; 36], &[0; 36], &[0; lean::SIGNATURE_SIZE])
        && xmss::verify_bytes_x2(
            [&[0; 36]; 2],
            [&[0; 36]; 2],
            [&[0; xmss::SIGNATURE_BYTES]; 2],
        ) == [false; 2]
        && !slh::PublicKey::from_bytes(&[0; 32]).unwrap().verify_paired(
            msg,
            b"",
            &[0; slh::SIGNATURE_BYTES],
        )
}

#[test]
fn downstream_round_trip() {
    assert!(check());
}
