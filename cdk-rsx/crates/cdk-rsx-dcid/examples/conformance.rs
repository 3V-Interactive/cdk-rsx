//! Cross-language test runner; JSON support is a development dependency only.
use cdk_rsx_dcid::{
    Principal, decode, decode_with_id, encode, encode_with_id, parse_nat, to_decimal, to_hex,
};
use serde_json::Value;

const LIMITS: cdk_rsx_wire::Limits = cdk_rsx_wire::Limits {
    bytes: 1024 * 1024,
    allocation: 2 * 1024 * 1024,
    nodes: 4096,
    depth: 16,
};

fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("usage: conformance corpus.json");
    let corpus: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    for value in corpus["valid"].as_array().unwrap() {
        let principal = Principal::from_text(value["principal"].as_str().unwrap()).unwrap();
        let number = parse_nat(value["canister"].as_str().unwrap()).unwrap();
        let object = parse_nat(value["objectId"].as_str().unwrap()).unwrap();
        let key = parse_nat(value["key"].as_str().unwrap()).unwrap();
        assert_eq!(encode(&principal).unwrap(), number);
        assert_eq!(decode(&number).unwrap(), principal);
        assert_eq!(encode_with_id(&principal, &object).unwrap(), key);
        assert_eq!(decode_with_id(&key).unwrap(), (principal, object));
        assert_eq!(to_hex(&key), value["hex"].as_str().unwrap());
        let wire = cdk_rsx_wire::encode(&key, LIMITS).unwrap();
        assert_eq!(
            cdk_rsx_wire::decode::<cdk_rsx_dcid::Nat>(&wire, LIMITS).unwrap(),
            key
        );
    }
    for value in corpus["invalidPrincipals"].as_array().unwrap() {
        let text = value.as_str().unwrap();
        let raw: Vec<u8> = (0..text.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
            .collect();
        let p = Principal::from_slice(&raw);
        assert_eq!(encode(&p), Err(cdk_rsx_dcid::Error::InvalidPrincipal));
        assert_eq!(
            encode_with_id(&p, &cdk_rsx_dcid::Nat::from(0u64)),
            Err(cdk_rsx_dcid::Error::InvalidPrincipal)
        );
    }
    for value in corpus["invalidKeys"].as_array().unwrap() {
        assert_eq!(
            decode_with_id(&parse_nat(value.as_str().unwrap()).unwrap()),
            Err(cdk_rsx_dcid::Error::NonCanonical)
        );
    }
    for value in corpus["rawKeys"].as_array().unwrap() {
        let key = parse_nat(value.as_str().unwrap()).unwrap();
        match decode_with_id(&key) {
            Ok((p, o)) => assert_eq!(encode_with_id(&p, &o).unwrap(), key),
            Err(cdk_rsx_dcid::Error::NonCanonical) => {}
            Err(e) => panic!("Unexpected error {e}"),
        }
        assert_eq!(parse_nat(&to_decimal(&key)).unwrap(), key);
    }
    if let Some(output) = std::env::args().nth(2) {
        let mut messages = Vec::new();
        for v in corpus["valid"].as_array().unwrap().iter().take(20) {
            let key = parse_nat(v["key"].as_str().unwrap()).unwrap();
            let result: Result<cdk_rsx_dcid::Nat, cdk_rsx_dcid::Error> = Ok(key.clone());
            let wire = cdk_rsx_wire::encode(&result, LIMITS).unwrap();
            messages.push(serde_json::json!({
                "key": to_decimal(&key),
                "wire": wire.iter().map(|b| format!("{b:02x}")).collect::<String>()
            }));
        }
        for e in [
            cdk_rsx_dcid::Error::InvalidPrincipal,
            cdk_rsx_dcid::Error::Overflow,
            cdk_rsx_dcid::Error::NonCanonical,
        ] {
            let result: Result<cdk_rsx_dcid::Nat, cdk_rsx_dcid::Error> = Err(e);
            let wire = cdk_rsx_wire::encode(&result, LIMITS).unwrap();
            messages.push(serde_json::json!({
                "error": e.as_str(),
                "wire": wire.iter().map(|b| format!("{b:02x}")).collect::<String>()
            }));
        }
        std::fs::write(output, serde_json::to_vec(&messages).unwrap()).unwrap();
    }
    println!("Rust: DCID numeric corpus and bounded Wire roundtrips passed");
}
