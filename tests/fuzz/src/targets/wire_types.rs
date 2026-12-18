//! Untrusted request bytes against the Wire shapes endpoints actually declare:
//! recursive enums, big integers, text, maps, tuples and Nyxus retained containers.
//!
//! Byte 0 selects tight limits. Payload probes use the remaining bytes as-is.
//! Request probes split off an independent little-endian method ID from the
//! first eight payload bytes and use the rest as the frame. Every type must
//! refuse or accept without panicking. An accepted value must round-trip by value
//! (maps and sets may normalize their input). A message longer than its byte limit
//! must be refused, as must a frame with the wrong method or direction. Nat and Int
//! ordering and conversions are checked against native integers.
//! Endpoint arguments are decoded as a tuple under DEFAULT_LIMITS, and frames built
//! with hostile length prefixes check that a declared count cannot allocate ahead of
//! the bytes present. Campaigns add libFuzzer's -malloc_limit_mb as the amplification
//! oracle, since an input here is at most 4 KiB.
use cdk_rsx_collections::nyxus;
use cdk_rsx_wire::{
    DEFAULT_LIMITS, Error, Int, Limits, Nat, decode, decode_request, decode_response, encode,
    encode_request, encoded_len,
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{collections::BTreeMap, fmt::Debug};

const ROOM: Limits = Limits {
    bytes: 1 << 18,
    allocation: 1 << 24,
    nodes: 1 << 18,
    depth: 128,
};
#[derive(Debug, PartialEq, Serialize, Deserialize)]
enum Shape {
    Unit,
    Byte(u8),
    Named { x: i32, y: Option<String> },
    Many(Vec<Shape>),
    Boxed(Box<Shape>),
    Raw(#[serde(with = "cdk_rsx_wire::bytes")] Vec<u8>),
}
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Mixed {
    flag: bool,
    letter: char,
    wide: i128,
    big: Nat,
    signed: Int,
    table: BTreeMap<String, Vec<u32>>,
    pair: (u16, Option<bool>),
}
fn probe<T: DeserializeOwned + Serialize + PartialEq + Debug>(raw: &[u8], limits: Limits) {
    let accepted = decode::<T>(raw, limits);
    if raw.len() > limits.bytes {
        assert!(accepted.is_err(), "message above its byte limit was accepted");
    }
    if let Ok(value) = accepted {
        let encoded = encode(&value, ROOM).expect("an admitted value must encode");
        assert_eq!(decode::<T>(&encoded, ROOM).expect("own encoding must decode"), value);
    }
    let _ = decode::<T>(raw, ROOM);
}
fn word(data: &[u8], at: usize) -> u128 {
    let mut bytes = [0; 16];
    for (i, byte) in bytes.iter_mut().enumerate() {
        *byte = data.get(at + i).copied().unwrap_or(0);
    }
    u128::from_le_bytes(bytes)
}
fn varint(mut value: u64, out: &mut Vec<u8>) {
    loop {
        let low = (value & 127) as u8;
        value >>= 7;
        out.push(low | if value == 0 { 0 } else { 128 });
        if value == 0 {
            break;
        }
    }
}
/// Claim a count far above the bytes present; refusal must not need the memory.
fn amplification(raw: &[u8]) {
    for claim in [1 << 20, 1 << 32, 1 << 48, u64::MAX, u64::MAX / 8] {
        let mut frame = Vec::new();
        varint(claim, &mut frame);
        frame.extend_from_slice(&raw[..raw.len().min(32)]);
        assert!(decode::<Vec<u64>>(&frame, DEFAULT_LIMITS).is_err(), "claim {claim}");
        assert!(decode::<String>(&frame, DEFAULT_LIMITS).is_err(), "claim {claim}");
        assert!(decode::<Vec<String>>(&frame, DEFAULT_LIMITS).is_err(), "claim {claim}");
        assert!(decode::<BTreeMap<u64, u64>>(&frame, DEFAULT_LIMITS).is_err(), "claim {claim}");
        assert!(decode::<nyxus::Vec<u64>>(&frame, DEFAULT_LIMITS).is_err(), "claim {claim}");
        assert!(decode::<nyxus::String>(&frame, DEFAULT_LIMITS).is_err(), "claim {claim}");
        let value = vec![0u64; raw.len().min(32)];
        assert!(encoded_len(&value, DEFAULT_LIMITS).is_ok());
    }
}
fn check_request(method: u64, frame: &[u8], limits: Limits) -> Result<Shape, Error> {
    let value = decode_request::<Shape>(method, frame, limits)?;
    assert_eq!(
        decode_request::<Shape>(method ^ 1, frame, limits),
        Err(Error::Identity)
    );
    assert_eq!(
        decode_response::<Shape>(method, frame, limits),
        Err(Error::Identity)
    );
    Ok(value)
}

fn request_parts(raw: &[u8]) -> (u64, &[u8]) {
    let (id, frame) = raw.split_at(raw.len().min(8));
    (word(id, 0) as u64, frame)
}

fn shape_requests(raw: &[u8], limits: Limits) {
    let (method, frame) = request_parts(raw);
    if let Ok(value) = check_request(method, frame, limits) {
        let encoded = encode_request(method, &value, ROOM).unwrap();
        assert_eq!(decode_request::<Shape>(method, &encoded, ROOM).unwrap(), value);
    }

    // Reach both identity checks even when the hostile frame is malformed.
    let value = Shape::Many(vec![
        Shape::Named { x: word(frame, 0) as i32, y: None },
        Shape::Raw(frame[..frame.len().min(256)].to_vec()),
    ]);
    let mut request = encode_request(method, &value, ROOM).unwrap();
    assert_eq!(check_request(method, &request, ROOM), Ok(value));
    assert_eq!(
        decode_request::<Shape>(method, &request[..request.len() - 1], ROOM),
        Err(Error::Malformed)
    );
    // Mutate one bit of the on-wire method independently of the expected ID.
    let bit = frame.first().copied().unwrap_or_default() % 64;
    request[2 + usize::from(bit / 8)] ^= 1 << (bit % 8);
    assert_eq!(decode_request::<Shape>(method, &request, ROOM), Err(Error::Identity));
}

fn limits(control: u8) -> Limits {
    Limits {
        bytes: 1 + (control as usize & 15) * 273,
        allocation: 64 << (control >> 4 & 7),
        nodes: 1 << (control & 11),
        depth: 1 + (control >> 2 & 15) as usize,
    }
}

pub fn check_shape_seed(data: &[u8]) {
    let (&control, raw) = data.split_first().expect("missing Shape request");
    let (method, frame) = request_parts(raw);
    assert_eq!(check_request(method, frame, limits(control)), Ok(Shape::Unit));
}

pub fn run(data: &[u8]) {
    let raw = data.get(1..).unwrap_or(&[]);
    let limits = limits(data.first().copied().unwrap_or(0));
    probe::<Shape>(raw, limits);
    probe::<Mixed>(raw, limits);
    probe::<Nat>(raw, limits);
    probe::<Int>(raw, limits);
    probe::<String>(raw, limits);
    probe::<Vec<Shape>>(raw, limits);
    probe::<BTreeMap<u64, Shape>>(raw, limits);
    probe::<Option<Box<Shape>>>(raw, limits);
    probe::<nyxus::String>(raw, limits);
    probe::<nyxus::Vec<u64>>(raw, limits);
    probe::<nyxus::Vec<nyxus::String>>(raw, limits);
    probe::<nyxus::Map<nyxus::String, u64>>(raw, limits);
    probe::<nyxus::Set<u64>>(raw, limits);
    probe::<nyxus::Queue<u32>>(raw, limits);
    probe::<nyxus::Box<u64>>(raw, limits);
    probe::<nyxus::Rc<nyxus::String>>(raw, limits);

    // cdk_rsx::decode_arguments is exactly this decode, with these limits.
    probe::<(u64, String, Vec<u32>)>(raw, DEFAULT_LIMITS);
    probe::<(Shape,)>(raw, DEFAULT_LIMITS);
    probe::<(Nat, Int, Option<String>)>(raw, DEFAULT_LIMITS);
    probe::<Vec<Vec<String>>>(raw, DEFAULT_LIMITS);
    probe::<nyxus::Map<u64, nyxus::Vec<u8>>>(raw, DEFAULT_LIMITS);
    amplification(raw);

    shape_requests(raw, limits);

    // Forms the integer types promise to refuse, built from valid encodings.
    let mut magnitude = Vec::new();
    magnitude.push(raw.first().copied().unwrap_or(1) | 1);
    magnitude.push(0);
    let trailing = encode(&cdk_rsx_wire::bytes::Bytes::new(&magnitude), ROOM).unwrap();
    assert!(decode::<Nat>(&trailing, ROOM).is_err(), "Nat kept a trailing zero");
    let empty = encode(&cdk_rsx_wire::bytes::Bytes::new(&[]), ROOM).unwrap();
    assert_eq!(decode::<Nat>(&empty, ROOM).unwrap(), Nat::default());
    // Sign, empty magnitude and one sparse root extension block.
    let negative_zero = [1, 0, 0];
    assert!(decode::<Int>(&negative_zero, ROOM).is_err(), "Int accepted negative zero");
    if let Ok(value) = decode::<Int>(raw, limits) {
        assert!(!(value.is_negative() && value.magnitude().as_le_bytes().is_empty()));
    }
    if let Ok(value) = decode::<Nat>(raw, limits) {
        assert_ne!(value.as_le_bytes().last(), Some(&0));
    }

    let (a, b) = (word(data, 1), word(data, 17));
    let (left, right) = (Nat::from(a), Nat::from(b));
    assert_eq!(left.cmp(&right), a.cmp(&b));
    assert_eq!(left.try_to_u128(), Some(a));
    assert_eq!(left.try_to_u64(), u64::try_from(a).ok());
    let (x, y) = (a as i128, b as i128);
    let (first, second) = (Int::from(x), Int::from(y));
    assert_eq!(first.cmp(&second), x.cmp(&y));
    assert_eq!(first.try_to_i64(), i64::try_from(x).ok());
    assert_eq!(first.try_to_u64(), u64::try_from(x).ok());
    assert_eq!(decode::<Int>(&encode(&first, ROOM).unwrap(), ROOM).unwrap(), first);
    assert_eq!(decode::<Nat>(&encode(&left, ROOM).unwrap(), ROOM).unwrap(), left);
}
