use cdk_rsx_wire::{
    DEFAULT_LIMITS, Error, Int, LARGE_PAYLOAD_LIMITS, LimitKind, Nat, Registry, WireType, decode,
    encode,
};
use serde::{Deserialize, Serialize};
#[derive(Debug, PartialEq, Serialize, Deserialize, WireType)]
struct Record {
    z: u64,
    #[serde(rename = "first")]
    a: bool,
    #[serde(with = "serde_bytes")]
    bytes: Vec<u8>,
}
#[derive(Debug, PartialEq, Serialize, Deserialize, WireType)]
enum Choice {
    Zebra,
    Alpha(u64),
    Pair(u8, bool),
    Record { z: u64, a: u8 },
}
#[derive(Serialize, Deserialize, WireType)]
struct Recursive {
    children: Vec<Recursive>,
}
#[test]
fn schema_keeps_source_order_and_real_variant_indices() {
    let mut r = Registry::default();
    let node = Record::wire_type(&mut r);
    let schema = &r.types[node["name"].as_str().unwrap()];
    assert_eq!(schema["fields"][0]["name"], "z");
    assert_eq!(schema["fields"][1]["name"], "first");
    assert_eq!(schema["fields"][2]["value"]["k"], "bytes");
    let node = Choice::wire_type(&mut r);
    let schema = &r.types[node["name"].as_str().unwrap()];
    assert_eq!(schema["variants"][0]["name"], "Zebra");
    assert_eq!(schema["variants"][1]["id"], 1);
    assert_eq!(
        encode(&Choice::Alpha(300), DEFAULT_LIMITS).unwrap(),
        vec![1, 172, 2, 0]
    );
    let value = Record {
        z: 300,
        a: true,
        bytes: vec![1, 255],
    };
    let bytes = encode(&value, DEFAULT_LIMITS).unwrap();
    assert_eq!(bytes, vec![172, 2, 1, 2, 1, 255, 0]);
    assert_eq!(decode::<Record>(&bytes, DEFAULT_LIMITS).unwrap(), value);
}
#[test]
fn recursive_metadata_is_finite() {
    let mut r = Registry::default();
    Recursive::wire_type(&mut r);
    assert_eq!(r.types.len(), 1);
    assert_eq!(
        r.types["Type0"]["fields"][0]["value"]["item"]["name"],
        "Type0"
    );
}
#[test]
fn principal_and_integer_native_wire_are_not_candid() {
    let p = ic_principal::Principal::from_slice(&[1, 2, 3]);
    let bytes = encode(&p, DEFAULT_LIMITS).unwrap();
    assert_eq!(bytes, vec![3, 1, 2, 3, 0]);
    assert_eq!(
        decode::<ic_principal::Principal>(&bytes, DEFAULT_LIMITS).unwrap(),
        p
    );
    assert!(Nat::from(255u64) < Nat::from(256u64));
    assert!(Int::from(-256i64) < Int::from(-255i64));
    let n = Nat::from(256u64);
    assert_eq!(encode(&n, DEFAULT_LIMITS).unwrap(), vec![2, 0, 1, 0]);
    assert_eq!(decode::<Nat>(&[2, 0, 1, 0], DEFAULT_LIMITS).unwrap(), n);
    assert!(decode::<Nat>(&[1, 0], DEFAULT_LIMITS).is_err());
    assert!(decode::<Int>(&[1, 0], DEFAULT_LIMITS).is_err());
}
#[test]
fn public_budgets_reject_trailing_and_oversized_values() {
    let limits = cdk_rsx_wire::Limits::new(3);
    assert!(encode(&vec![1u8; 8], limits).is_err());
    assert!(decode::<u64>(&[1, 0, 0], limits).is_err());
    assert!(decode::<Vec<u64>>(&[255, 255, 255, 255, 15], limits).is_err());
}

#[test]
fn serde_bytes_preserves_optional_wrappers_and_aliases() {
    type MaybeBytes = Option<Vec<u8>>;
    #[derive(Serialize, Deserialize, WireType)]
    struct Account {
        #[serde(with = "serde_bytes")]
        subaccount: MaybeBytes,
    }
    let mut registry = Registry::default();
    let node = Account::wire_type(&mut registry);
    let field = &registry.types[node["name"].as_str().unwrap()]["fields"][0]["value"];
    assert_eq!(
        field,
        &serde_json::json!({"k":"option","item":{"k":"bytes"}})
    );
    assert_eq!(
        encode(&Account { subaccount: None }, DEFAULT_LIMITS).unwrap(),
        [0, 0]
    );
    assert_eq!(
        encode(
            &Account {
                subaccount: Some(vec![0, 255])
            },
            DEFAULT_LIMITS
        )
        .unwrap(),
        [1, 2, 0, 255, 0]
    );
}

#[test]
fn endpoint_override_still_rejects_larger_frames_under_the_new_default() {
    assert_eq!(DEFAULT_LIMITS.bytes, 2 * 1024 * 1024);
    assert_eq!(DEFAULT_LIMITS.bytes, LARGE_PAYLOAD_LIMITS.bytes);
    let tight = cdk_rsx_wire::Limits::new(400 * 1024);
    let body = vec![0xa5; tight.bytes - 3];
    // Three length bytes and one sparse root byte.
    let full = cdk_rsx_wire::bytes::Bytes::new(&body[..body.len() - 1]);
    let encoded = encode(full, tight).unwrap();
    assert_eq!(encoded.len(), tight.bytes);
    let decoded: serde_bytes::ByteBuf = decode(&encoded, tight).unwrap();
    assert_eq!(decoded.as_ref(), full.as_ref());

    let larger = cdk_rsx_wire::bytes::Bytes::new(&body);
    assert_eq!(encode(larger, tight), Err(Error::Limit(LimitKind::Bytes)));
    let encoded = encode(larger, DEFAULT_LIMITS).unwrap();
    assert_eq!(encoded.len(), tight.bytes + 1);
    assert_eq!(
        decode::<serde_bytes::ByteBuf>(&encoded, tight),
        Err(Error::Limit(LimitKind::Bytes))
    );
    let decoded: serde_bytes::ByteBuf = decode(&encoded, DEFAULT_LIMITS).unwrap();
    assert_eq!(decoded.as_ref(), body);
}

#[test]
fn largest_byte_request_decodes_under_large_limits_as_bulk_bytes() {
    // Three Postcard length bytes and the root block fill the byte cap.
    let raw = vec![0x8du8; LARGE_PAYLOAD_LIMITS.bytes - 4];
    // Element-wise Vec<u8> visits > 1M nodes and is rejected; bulk bytes pass.
    assert!(matches!(
        encode(&(&raw,), LARGE_PAYLOAD_LIMITS),
        Err(Error::Limit(LimitKind::Nodes | LimitKind::Allocation))
    ));
    let bulk = (&cdk_rsx_wire::bytes::Bytes::new(&raw),);
    let encoded = encode(&bulk, LARGE_PAYLOAD_LIMITS).unwrap();
    assert_eq!(encoded.len(), 2 * 1024 * 1024);
    let (decoded,): (serde_bytes::ByteBuf,) = decode(&encoded, LARGE_PAYLOAD_LIMITS).unwrap();
    assert_eq!(decoded.as_ref(), raw.as_slice());
    let excessive = vec![0; LARGE_PAYLOAD_LIMITS.bytes - 2];
    assert_eq!(
        encode(
            &cdk_rsx_wire::bytes::Bytes::new(&excessive),
            LARGE_PAYLOAD_LIMITS
        ),
        Err(Error::Limit(LimitKind::Bytes))
    );
    // An impossible sequence length must be rejected before allocating it.
    assert!(decode::<Vec<u8>>(&[255, 255, 255, 255, 15], DEFAULT_LIMITS).is_err());
}

#[test]
fn zero_sized_sequences_still_have_a_finite_default_node_budget() {
    let value = vec![(); 1_048_576 + 1];
    assert_eq!(
        encode(&value, DEFAULT_LIMITS),
        Err(Error::Limit(LimitKind::Nodes))
    );
    // Postcard length for 2^32-1 zero-byte unit elements.
    assert!(decode::<Vec<()>>(&[255, 255, 255, 255, 15], DEFAULT_LIMITS).is_err());
}

#[test]
fn large_element_wise_sequences_remain_bounded() {
    let value = vec![[0u64; 4]; 300_000];
    assert!(matches!(
        encode(&value, LARGE_PAYLOAD_LIMITS),
        Err(Error::Limit(LimitKind::Nodes | LimitKind::Allocation))
    ));
}
