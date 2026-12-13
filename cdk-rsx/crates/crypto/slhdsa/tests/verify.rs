use cdk_rsx_crypto_slhdsa::{PublicKey, SIGNATURE_BYTES};
use fips205::{
    slh_dsa_shake_128s as reference,
    traits::{SerDes, Verifier},
};

fn decode(hex: &serde_json::Value) -> Vec<u8> {
    let hex = hex.as_str().unwrap();
    assert!(hex.len().is_multiple_of(2));
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect()
}

#[test]
fn acvp_external_pure_and_reference() {
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("vectors/sigver.json")).unwrap();
    assert_eq!(cases.len(), 14);
    for case in cases {
        let bytes = decode(&case["pk"]);
        let pk = PublicKey::from_bytes(&bytes).unwrap();
        let other =
            reference::PublicKey::try_from_bytes(bytes.as_slice().try_into().unwrap()).unwrap();
        let message = decode(&case["message"]);
        let mut signature = decode(&case["signature"]);
        let context = decode(&case["context"]);
        let expected = case["testPassed"].as_bool().unwrap();
        let check = |sig: &[u8], ctx: &[u8], valid| {
            assert_eq!(pk.verify(&message, ctx, sig), valid, "{}", case["tcId"]);
            assert_eq!(
                pk.verify_paired(&message, ctx, sig),
                valid,
                "{}",
                case["tcId"]
            );
            if let Ok(fixed) = sig.try_into() {
                assert_eq!(other.verify(&message, fixed, ctx), valid);
            }
        };
        check(&signature, &context, expected);
        if expected {
            check(&signature, &[], false);
            check(&signature, &[0; 256], false);
            check(&signature[..SIGNATURE_BYTES - 1], &context, false);
            for offset in [0, 16, 32, 2928, 3488, SIGNATURE_BYTES - 1] {
                signature[offset] ^= 1;
                check(&signature, &context, false);
                signature[offset] ^= 1;
            }
            signature.push(0);
            check(&signature, &context, false);
        }
    }
    assert!(PublicKey::from_bytes(&[0; 31]).is_none());
    assert!(PublicKey::from_bytes(&[0; 33]).is_none());
}
