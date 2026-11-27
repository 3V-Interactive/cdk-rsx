use cdk_rsx_dcid::{
    Error, Nat, Principal, decode, decode_with_id, encode, encode_with_id, parse_nat, to_decimal,
    to_hex,
};
use num_bigint::BigUint;
use proptest::prelude::*;

const WIRE_LIMITS: cdk_rsx_wire::Limits = cdk_rsx_wire::Limits {
    bytes: 2048,
    // The largest generated key pays for both sizing and writing its magnitude.
    allocation: 16 * 1024,
    nodes: 1024,
    depth: 8,
};

fn nat(bytes: &[u8]) -> Nat {
    let mut bytes = bytes.to_vec();
    while bytes.last() == Some(&0) {
        bytes.pop();
    }
    Nat::from_le_bytes(bytes).unwrap()
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 10_000, rng_seed: proptest::test_runner::RngSeed::Fixed(0xDC1D2026), ..ProptestConfig::default() })]
    #[test]
    fn roundtrip(number in any::<u64>(), bytes in prop::collection::vec(any::<u8>(), 0..513)) {
        let p = decode(&Nat::from(number)).unwrap();
        let o = nat(&bytes);
        let key = encode_with_id(&p, &o).unwrap();
        prop_assert_eq!(encode(&p).unwrap(), Nat::from(number));
        prop_assert_eq!(decode_with_id(&key).unwrap(), (p, o));
        prop_assert_eq!(parse_nat(&to_decimal(&key)).unwrap(), key.clone());
        prop_assert_eq!(parse_nat(&to_hex(&key)).unwrap(), key.clone());
        let wire = cdk_rsx_wire::encode(&key, WIRE_LIMITS).unwrap();
        prop_assert_eq!(cdk_rsx_wire::decode::<Nat>(&wire, WIRE_LIMITS).unwrap(), key);
    }
    #[test]
    fn canonical_raw_keys(bytes in prop::collection::vec(any::<u8>(), 0..513)) {
        let key = nat(&bytes);
        match decode_with_id(&key) {
            Ok((p, o)) => prop_assert_eq!(encode_with_id(&p, &o).unwrap(), key),
            Err(e) => prop_assert_eq!(e, Error::NonCanonical),
        }
    }
    #[test]
    fn arbitrary_principals(bytes in prop::collection::vec(any::<u8>(), 0..30)) {
        let p = Principal::from_slice(&bytes);
        let valid = bytes.len() == 10 && bytes[8..] == [1, 1];
        prop_assert_eq!(cdk_rsx_dcid::is_canister(&p), valid);
        if valid { prop_assert_eq!(decode(&encode(&p).unwrap()).unwrap(), p); }
        else { prop_assert_eq!(encode(&p), Err(Error::InvalidPrincipal)); }
    }
}

#[test]
fn exhaustive_small_pairs() {
    for c in 0..256u64 {
        let p = decode(&Nat::from(c)).unwrap();
        for o in 0..256u64 {
            let object = Nat::from(o);
            let key = encode_with_id(&p, &object).unwrap();
            assert_eq!(key, Nat::from((o * 256 + c) * 8));
            assert_eq!(decode_with_id(&key).unwrap(), (p, object));
        }
    }
}

#[test]
fn bounds_text_and_known_vectors() {
    assert_eq!(
        decode(&nat(&(BigUint::from(1u8) << 64usize).to_bytes_le())),
        Err(Error::Overflow)
    );
    for text in ["", "-1", "+1", "1.1", "1e9", "0x", "-0x1", "1_000", "NaN"] {
        assert!(parse_nat(text).is_err(), "{text}");
    }
    for (c, expected) in [(2, 479727632), (7, 479727672)] {
        let p = decode(&Nat::from(c as u64)).unwrap();
        assert_eq!(
            encode_with_id(&p, &Nat::from(234242u64)).unwrap(),
            Nat::from(expected as u64)
        );
    }
    for result in [
        Ok(Nat::from(42u64)),
        Err(Error::NonCanonical),
        Err(Error::Overflow),
        Err(Error::InvalidPrincipal),
    ] {
        let bytes = cdk_rsx_wire::encode(&result, WIRE_LIMITS).unwrap();
        assert_eq!(
            cdk_rsx_wire::decode::<Result<Nat, Error>>(&bytes, WIRE_LIMITS).unwrap(),
            result
        );
    }
}
