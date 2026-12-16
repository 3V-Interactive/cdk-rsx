//! Bounded Wire: independent payload encoder and malformed frames.
//!
//! Header: id:u64, method:u16, text token count:u8 (mod 33), text tokens,
//! body length:u8 (mod 97), body bytes, score count:u8 (mod 17), scores:u16,
//! flags:u8 (bit0 enabled, bit1 optional epoch), epoch:u16. Missing bytes zero.
//! The whole input also drives raw decoding, a mutated request and a recursive
//! fixed tree inside evolving records. Byte 0 selects extensions (bit 0 bytes,
//! bit 1 list, bit 2 flag present, bit 3 flag value) over up to 256 later bytes.
//! These are network message types, not serialized persistent records.
use crate::input::Input;
use cdk_rsx_wire::{
    Error, LimitKind, Limits, WireType,
    bytes::ByteBuf,
    decode, decode_request, decode_response, encode, encode_request, encode_response,
    encode_to_slice, encoded_len,
    evolve::{Fixed, decode_payload, encode_payload, with_encoded_payload},
    upstream::Wire,
};
use serde::{Deserialize, Serialize};

const LIMITS: Limits = Limits {
    bytes: 4096,
    allocation: 32768,
    nodes: 512,
    depth: 16,
};
// Admission and serialization count different Serde visits. A successfully
// admitted value gets a separate output allowance for round-trip comparison.
const ROUNDTRIP: Limits = Limits {
    bytes: 8192,
    allocation: 1 << 20,
    nodes: 8192,
    depth: 64,
};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Packet {
    id: u64,
    title: String,
    #[serde(with = "cdk_rsx_wire::bytes")]
    body: Vec<u8>,
    scores: Vec<u64>,
    enabled: bool,
    epoch: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, WireType)]
enum Tree {
    Leaf(u64),
    Branch(Vec<Tree>),
}

#[derive(Debug, PartialEq, Wire)]
#[wire(crate = "::cdk_rsx_wire::upstream")]
struct V1 {
    tree: Fixed<Tree>,
}

#[derive(Clone, Debug, PartialEq, Wire)]
#[wire(crate = "::cdk_rsx_wire::upstream")]
struct V2 {
    tree: Fixed<Tree>,
    #[wire(id = 129)]
    flag: Option<bool>,
    #[wire(id = 7)]
    bytes: Option<Fixed<ByteBuf>>,
    #[wire(id = 8)]
    list: Option<Fixed<Vec<u8>>>,
}

#[derive(Debug, PartialEq, Wire)]
#[wire(crate = "::cdk_rsx_wire::upstream")]
struct RequiredFlag {
    tree: Fixed<Tree>,
    #[wire(id = 129, required)]
    flag: bool,
}

fn evolving(raw: &[u8], tree: Tree, fixed: &[u8]) {
    let old = V1 { tree: Fixed(tree) };
    assert_eq!(encode_payload(&old, ROUNDTRIP).unwrap(), fixed);
    let mut current = V2 {
        tree: old.tree.clone(),
        bytes: None,
        list: None,
        flag: None,
    };
    assert_eq!(decode_payload::<V2>(fixed, ROUNDTRIP).unwrap(), current);
    assert_eq!(
        decode_payload::<RequiredFlag>(fixed, ROUNDTRIP),
        Err(Error::Incompatible)
    );

    let (&flags, tail) = raw.split_first().unwrap_or((&0, &[]));
    let data = &tail[..tail.len().min(256)];
    current.bytes = (flags & 1 != 0).then(|| Fixed(ByteBuf::from(data)));
    current.list = (flags & 2 != 0).then(|| Fixed(data.to_vec()));
    current.flag = (flags & 4 != 0).then_some(flags & 8 != 0);
    let mut bytes = encode_payload(&current, ROUNDTRIP).unwrap();
    assert_eq!(decode_payload::<V2>(&bytes, ROUNDTRIP).unwrap(), current);
    assert_eq!(decode_payload::<V1>(&bytes, ROUNDTRIP).unwrap(), old);

    let exact = Limits {
        bytes: bytes.len(),
        ..ROUNDTRIP
    };
    let short = Limits {
        bytes: bytes.len() - 1,
        ..ROUNDTRIP
    };
    assert_eq!(
        with_encoded_payload(current.clone(), short, |_| panic!(
            "emitted a refused payload"
        )),
        Err::<(), _>(Error::Limit(LimitKind::Bytes))
    );
    assert_eq!(
        decode_payload::<V1>(&bytes, short),
        Err(Error::Limit(LimitKind::Bytes))
    );
    let flag = current.flag;
    with_encoded_payload(current, exact, |actual| assert_eq!(actual, bytes)).unwrap();
    let required = decode_payload::<RequiredFlag>(&bytes, exact);
    if let Some(flag) = flag {
        assert_eq!(
            required,
            Ok(RequiredFlag {
                tree: old.tree.clone(),
                flag
            })
        );
        // IDs are written in ascending order. Only readers that know the last
        // field should interpret its boolean payload.
        assert!(bytes.ends_with(&[0x81, 1, 1, u8::from(flag)]));
        *bytes.last_mut().unwrap() = 2;
        assert_eq!(decode_payload::<V2>(&bytes, exact), Err(Error::Malformed));
        assert_eq!(decode_payload::<V1>(&bytes, exact), Ok(old));
    } else {
        assert_eq!(required, Err(Error::Incompatible));
    }
}

fn tree(input: &mut Input<'_>, depth: usize) -> Tree {
    let tag = input.byte();
    if depth == 0 || tag & 1 == 0 {
        Tree::Leaf(input.word() as u64)
    } else {
        Tree::Branch(
            (0..(tag >> 1) % 3)
                .map(|_| tree(input, depth - 1))
                .collect(),
        )
    }
}
fn tree_bytes(value: &Tree, bytes: &mut Vec<u8>) {
    match value {
        Tree::Leaf(number) => {
            unsigned(0, bytes);
            unsigned(*number, bytes);
        }
        Tree::Branch(children) => {
            unsigned(1, bytes);
            unsigned(children.len() as u64, bytes);
            for child in children {
                tree_bytes(child, bytes);
            }
        }
    }
}

fn unsigned(mut value: u64, bytes: &mut Vec<u8>) {
    loop {
        let low = (value & 127) as u8;
        value >>= 7;
        bytes.push(low | if value == 0 { 0 } else { 128 });
        if value == 0 {
            break;
        }
    }
}

fn expected(packet: &Packet) -> Vec<u8> {
    let mut bytes = Vec::new();
    unsigned(packet.id, &mut bytes);
    unsigned(packet.title.len() as u64, &mut bytes);
    bytes.extend_from_slice(packet.title.as_bytes());
    unsigned(packet.body.len() as u64, &mut bytes);
    bytes.extend_from_slice(&packet.body);
    unsigned(packet.scores.len() as u64, &mut bytes);
    for &score in &packet.scores {
        unsigned(score, &mut bytes);
    }
    bytes.push(packet.enabled as u8);
    bytes.push(packet.epoch.is_some() as u8);
    if let Some(epoch) = packet.epoch {
        unsigned(epoch as u64, &mut bytes);
    }
    bytes.push(0); // Empty sparse root extension block.
    bytes
}

fn raw_packet(raw: &[u8]) -> Result<Packet, Error> {
    let value = decode::<Packet>(raw, LIMITS)?;
    // Typed containers may normalize representations, so compare values here.
    let encoded = encode(&value, ROUNDTRIP).unwrap();
    assert_eq!(decode::<Packet>(&encoded, ROUNDTRIP).unwrap(), value);
    Ok(value)
}

/// Keep both named seeds on their intended paths even if the format changes.
pub fn check_budget_seeds(accepted: &[u8], truncated: &[u8]) {
    let packet = Packet {
        id: 0,
        title: String::new(),
        body: vec![],
        scores: vec![0; 130],
        enabled: false,
        epoch: None,
    };
    assert_eq!(accepted, expected(&packet));
    assert_eq!(truncated, &accepted[..accepted.len() - 1]);
    assert_eq!(raw_packet(truncated), Err(Error::Malformed));
    assert_eq!(encode(&packet, LIMITS), Err(Error::Limit(LimitKind::Nodes)));
    assert_eq!(raw_packet(accepted), Ok(packet));
}

pub fn run(data: &[u8]) {
    let mut input = Input::new(data);
    let id = u64::from_le_bytes(core::array::from_fn(|_| input.byte()));
    let method = input.word() as u64;
    let count = input.byte() as usize % 33;
    let mut title = String::new();
    for _ in 0..count {
        title.push_str(["a", "é", "🦀", "\0"][input.byte() as usize % 4]);
    }
    let body = (0..input.byte() % 97).map(|_| input.byte()).collect();
    let scores = (0..input.byte() % 17)
        .map(|_| input.word() as u64)
        .collect();
    let flags = input.byte();
    let packet = Packet {
        id,
        title,
        body,
        scores,
        enabled: flags & 1 != 0,
        epoch: (flags & 2 != 0).then(|| input.word() as u32),
    };
    let bytes = encode(&packet, LIMITS).unwrap();
    assert_eq!(bytes, expected(&packet));
    assert_eq!(encoded_len(&packet, LIMITS).unwrap(), bytes.len());
    assert_eq!(decode::<Packet>(&bytes, LIMITS).unwrap(), packet);
    let mut destination = vec![0xa5; bytes.len() + 13];
    assert_eq!(
        encode_to_slice(&packet, LIMITS, &mut destination).unwrap(),
        bytes
    );
    assert!(destination[bytes.len()..].iter().all(|&b| b == 0xa5));

    let request = encode_request(method, &packet, LIMITS).unwrap();
    let response = encode_response(method, &packet, LIMITS).unwrap();
    let mut framed = b"IW".to_vec();
    framed.extend_from_slice(&method.to_le_bytes());
    framed.push(0);
    framed.extend_from_slice(&bytes);
    assert_eq!(request, framed);
    framed[10] = 1;
    assert_eq!(response, framed);
    assert_eq!(
        decode_request::<Packet>(method, &request, LIMITS).unwrap(),
        packet
    );
    assert_eq!(
        decode_response::<Packet>(method, &response, LIMITS).unwrap(),
        packet
    );
    assert_eq!(
        decode_response::<Packet>(method, &request, LIMITS),
        Err(Error::Identity)
    );
    assert_eq!(
        decode_request::<Packet>(method ^ 1, &request, LIMITS),
        Err(Error::Identity)
    );
    let cut = input.word() as usize % request.len();
    assert!(decode_request::<Packet>(method, &request[..cut], LIMITS).is_err());
    let mut trailing = request.clone();
    trailing.push(input.byte());
    assert_eq!(
        decode_request::<Packet>(method, &trailing, LIMITS),
        Err(Error::Trailing)
    );
    let mut tight = LIMITS;
    tight.bytes = bytes.len() - 1;
    assert!(encode(&packet, tight).is_err());
    assert!(decode::<Packet>(&bytes, tight).is_err());

    let raw = &data[..data.len().min(4096)];
    let _ = raw_packet(raw);
    let mut mutated = request;
    for chunk in raw.chunks(3).take(16) {
        let at = chunk[0] as usize % mutated.len();
        mutated[at] ^= *chunk.get(1).unwrap_or(&0xff);
    }
    if let Ok(value) = decode_request::<Packet>(method, &mutated, LIMITS) {
        let encoded = encode_request(method, &value, ROUNDTRIP).unwrap();
        assert_eq!(
            decode_request::<Packet>(method, &encoded, ROUNDTRIP).unwrap(),
            value
        );
    }
    let limited = Limits {
        bytes: raw.len(),
        allocation: 64,
        nodes: 8,
        depth: 2,
    };
    let _ = decode::<Packet>(raw, limited);
    let nested = tree(&mut Input::new(raw), 5);
    let mut expected = Vec::new();
    tree_bytes(&nested, &mut expected);
    expected.push(0); // Fixed nested enum inside a sparse message root.
    // Encoder and decoder charge different Serde visits. The generated tree
    // has at most 63 nodes; leave room for both accounting paths, then separately
    // exercise tight admission limits on arbitrary input below.
    let encoded = encode(&nested, ROUNDTRIP).unwrap();
    assert_eq!(encoded, expected);
    assert_eq!(decode::<Tree>(&encoded, ROUNDTRIP).unwrap(), nested);
    evolving(raw, nested, &encoded);
    let _ = decode::<Tree>(raw, limited);
    if let Ok(value) = decode::<Tree>(raw, LIMITS) {
        let encoded = encode(&value, ROUNDTRIP).unwrap();
        assert_eq!(decode::<Tree>(&encoded, ROUNDTRIP).unwrap(), value);
    }
}
