use cdk_rsx_wire::{
    DEFAULT_LIMITS, Error, Int, LARGE_PAYLOAD_LIMITS, LimitKind, Nat, Registry, WireType, decode,
    encode,
};
use core::mem::size_of_val;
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
    let limits = cdk_rsx_wire::Limits {
        bytes: 3,
        allocation: 128,
        nodes: 20,
        depth: 4,
    };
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
fn ordinary_frame_cap_admits_full_frame_and_large_budget_allows_bigger_value() {
    let body = vec![0xa5; DEFAULT_LIMITS.bytes - 3];
    // Three length bytes and one sparse root byte.
    let full = cdk_rsx_wire::bytes::Bytes::new(&body[..body.len() - 1]);
    let encoded = encode(full, DEFAULT_LIMITS).unwrap();
    assert_eq!(encoded.len(), 400 * 1024);
    let decoded: serde_bytes::ByteBuf = decode(&encoded, DEFAULT_LIMITS).unwrap();
    assert_eq!(decoded.as_ref(), full.as_ref());

    let larger = cdk_rsx_wire::bytes::Bytes::new(&body);
    assert_eq!(
        encode(larger, DEFAULT_LIMITS),
        Err(Error::Limit(LimitKind::Bytes))
    );
    let encoded = encode(larger, LARGE_PAYLOAD_LIMITS).unwrap();
    assert_eq!(encoded.len(), DEFAULT_LIMITS.bytes + 1);
    assert_eq!(
        decode::<serde_bytes::ByteBuf>(&encoded, DEFAULT_LIMITS),
        Err(Error::Limit(LimitKind::Bytes))
    );
    let decoded: serde_bytes::ByteBuf = decode(&encoded, LARGE_PAYLOAD_LIMITS).unwrap();
    assert_eq!(decoded.as_ref(), body);
}

#[test]
fn largest_byte_request_decodes_under_large_limits_with_explicit_producer_admission() {
    // Three Postcard length bytes and the root block fill the byte cap.
    let request = (vec![0x8du8; LARGE_PAYLOAD_LIMITS.bytes - 4],);
    assert_eq!(
        encode(&request, LARGE_PAYLOAD_LIMITS),
        Err(Error::Limit(LimitKind::Allocation))
    );
    // Upstream encoding charges both root/field geometry and the &u8 values
    // visited by Serde's sequence serializer. This is a producer policy only.
    let producer = cdk_rsx_wire::Limits {
        nodes: LARGE_PAYLOAD_LIMITS.nodes * 2,
        allocation: LARGE_PAYLOAD_LIMITS.bytes
            + 4096
            + 32 * (size_of_val(&request)
                + size_of::<Vec<u8>>()
                + request.0.len() * size_of::<&u8>()),
        ..LARGE_PAYLOAD_LIMITS
    };
    let encoded = encode(&request, producer).unwrap();
    assert_eq!(encoded.len(), 2 * 1024 * 1024);
    // A bulk byte projection preserves the exact tuple payload and fits the
    // ordinary producer allowance without per-element admission.
    let bulk = (&cdk_rsx_wire::bytes::Bytes::new(&request.0),);
    assert_eq!(encode(&bulk, LARGE_PAYLOAD_LIMITS).unwrap(), encoded);
    let (decoded,): (Vec<u8>,) = decode(&encoded, LARGE_PAYLOAD_LIMITS).unwrap();
    assert_eq!(decoded, request.0);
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
    let value = vec![(); DEFAULT_LIMITS.nodes / 4 + 1];
    assert!(encode(&value, DEFAULT_LIMITS).is_err());
    // Postcard length for 2^32-1 zero-byte unit elements.
    assert!(decode::<Vec<()>>(&[255, 255, 255, 255, 15], DEFAULT_LIMITS).is_err());
}

#[test]
fn explicit_producer_admission_does_not_waive_large_decode_allocation() {
    let value = vec![[0u64; 4]; 300_000];
    assert_eq!(
        encode(&value, LARGE_PAYLOAD_LIMITS),
        Err(Error::Limit(LimitKind::Allocation))
    );
    // Account for the Vec, each borrowed array, and its four scalar visits.
    // The receiver still uses the ordinary visitor allowance for large frames.
    let producer = cdk_rsx_wire::Limits {
        nodes: LARGE_PAYLOAD_LIMITS.nodes * 2,
        allocation: LARGE_PAYLOAD_LIMITS.bytes
            + 4096
            + 32 * (size_of_val(&value)
                + value.len() * (size_of::<&[u64; 4]>() + 4 * size_of::<u64>())),
        ..LARGE_PAYLOAD_LIMITS
    };
    let encoded = encode(&value, producer).unwrap();
    assert!(encoded.len() < LARGE_PAYLOAD_LIMITS.bytes);
    assert_eq!(
        decode::<Vec<[u64; 4]>>(&encoded, LARGE_PAYLOAD_LIMITS),
        Err(Error::Limit(LimitKind::Allocation))
    );
}
