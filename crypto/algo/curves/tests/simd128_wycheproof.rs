//! Frozen independent rejection corpus; no runtime JSON or extra dependencies.
#![cfg(feature = "wasm-simd128-verify")]
#[path = "wycheproof/cases.rs"]
mod vectors;
use cdk_rsx_crypto_curves::ed25519::*;

#[test]
fn official_wycheproof_strict_simd_parity_and_rejections() {
    let mut admitted = Vec::new();
    let mut expected = Vec::new();
    let mut length_rejections = 0;
    for (id, key, message, signature, result) in vectors::CASES {
        let signature: Result<&[u8; 64], _> = (*signature).try_into();
        match signature {
            Err(_) => {
                assert_eq!(*result, "invalid", "wrong length case {id}");
                length_rejections += 1;
            }
            Ok(signature) => {
                let actual = verify(key, message, signature);
                match *result {
                    "valid" => assert_eq!(actual, Ok(true), "valid case {id}"),
                    "invalid" => assert!(!actual.unwrap_or(false), "invalid case {id}"),
                    "acceptable" => {}
                    _ => panic!("unexpected fixture policy"),
                }
                admitted.push(VerificationItem {
                    key,
                    message,
                    signature,
                });
                expected.push(actual);
            }
        }
    }
    assert_eq!(vectors::CASES.len(), 210);
    assert_eq!(length_rejections, 12);
    assert_eq!(admitted.len(), 198);
    let mut actual = vec![Err(Error::Bounds); admitted.len()];
    verify_strict_simd128(&admitted, &mut actual).unwrap();
    assert_eq!(actual, expected, "fixed SIMD");
    actual.fill(Err(Error::Bounds));
    verify_strict_simd128_dense(&admitted, &mut actual).unwrap();
    assert_eq!(actual, expected, "dense SIMD");
}
