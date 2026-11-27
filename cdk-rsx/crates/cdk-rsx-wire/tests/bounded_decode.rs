//! Input admission and deterministic output are separate contracts.
use cdk_rsx_wire::{
    Error, Int, LimitKind, Limits, Nat, decode, decode_request, decode_response, encode,
    encode_request, encode_response,
};

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const LIMITS: Limits = Limits {
    bytes: 4096,
    allocation: 131_072,
    nodes: 4096,
    depth: 64,
};
#[derive(Debug, PartialEq, Serialize, Deserialize)]
enum Tree {
    Leaf(String, u128),
    Branch(Vec<Self>),
}
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Payload {
    number: Nat,
    signed: Int,
    tree: Tree,
    #[serde(with = "cdk_rsx_wire::bytes")]
    body: Vec<u8>,
}

#[test]
fn values_and_frames_round_trip_with_encoder_goldens() {
    for len in [0, 1, 7, 127, 128, 255] {
        let value = Payload {
            number: Nat::from(u128::MAX),
            signed: Int::from(i64::MIN),
            tree: Tree::Branch(vec![Tree::Leaf("é🦀".into(), u128::MAX)]),
            body: (0..len).map(|i| i as u8).collect(),
        };
        let bytes = encode(&value, LIMITS).unwrap();
        assert_eq!(decode::<Payload>(&bytes, LIMITS).unwrap(), value);
        let request = encode_request(7, &value, LIMITS).unwrap();
        let response = encode_response(7, &value, LIMITS).unwrap();
        assert_eq!(
            decode_request::<Payload>(7, &request, LIMITS).unwrap(),
            value
        );
        assert_eq!(
            decode_response::<Payload>(7, &response, LIMITS).unwrap(),
            value
        );
    }
    // These bytes are encoder goldens, independent of decoder acceptance.
    assert_eq!(encode(&128u64, LIMITS).unwrap(), [0x80, 1, 0]);
    assert_eq!(
        encode_request(7, &128u64, LIMITS).unwrap(),
        [b'I', b'W', 7, 0, 0, 0, 0, 0, 0, 0, 0, 0x80, 1, 0]
    );
}

#[test]
fn decode_requires_no_serializer_and_never_calls_one() {
    #[derive(Debug, PartialEq, Deserialize)]
    struct DecodeOnly {
        value: u64,
    }
    assert_eq!(
        decode::<DecodeOnly>(&[17, 0], LIMITS).unwrap(),
        DecodeOnly { value: 17 }
    );
    #[derive(Debug, PartialEq, Deserialize)]
    struct Explosive(u64);
    impl Serialize for Explosive {
        fn serialize<S: serde::Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
            panic!("production decode must never invoke Serialize")
        }
    }
    assert_eq!(
        decode::<Explosive>(&[17, 0], LIMITS).unwrap(),
        Explosive(17)
    );
}

#[test]
fn postcard_accepts_overlong_primitives_and_lengths() {
    for (alternate, value) in [([0x80, 0, 0], 0), ([0x81, 0, 0], 1)] {
        assert_eq!(decode::<u64>(&alternate, LIMITS), Ok(value));
        for direction in [0, 1] {
            let mut frame = encode_request(7, &0u64, LIMITS).unwrap();
            frame[10] = direction;
            frame.truncate(11);
            frame.extend_from_slice(&alternate);
            if direction == 0 {
                assert_eq!(decode_request::<u64>(7, &frame, LIMITS), Ok(value));
            } else {
                assert_eq!(decode_response::<u64>(7, &frame, LIMITS), Ok(value));
            }
        }
    }
    assert_eq!(decode::<String>(&[0x80, 0, 0], LIMITS), Ok(String::new()));
    assert_eq!(decode::<Vec<u8>>(&[0x80, 0, 0], LIMITS), Ok(Vec::new()));
}

#[test]
fn domain_integer_minimality_is_checked_without_a_comparison_pass() {
    assert_eq!(Nat::from_le_bytes(vec![0]), Err(Error::Malformed));
    assert_eq!(Int::new(true, Nat::default()), Err(Error::Malformed));
    assert_eq!(decode::<Nat>(&[1, 0, 0], LIMITS), Err(Error::Malformed));
    assert_eq!(decode::<Int>(&[1, 0, 0], LIMITS), Err(Error::Malformed));
    assert_eq!(decode::<Int>(&[0, 1, 0, 0], LIMITS), Err(Error::Malformed));
    assert_eq!(decode::<Nat>(&[0, 0], LIMITS), Ok(Nat::default()));
    assert_eq!(decode::<Int>(&[0, 0, 0], LIMITS), Ok(Int::default()));
}

#[test]
fn typed_maps_own_order_and_duplicate_normalization() {
    let reordered = decode::<BTreeMap<u8, u8>>(&[2, 2, 20, 1, 10, 0], LIMITS).unwrap();
    assert_eq!(reordered, BTreeMap::from([(1, 10), (2, 20)]));
    assert_eq!(encode(&reordered, LIMITS).unwrap(), [2, 1, 10, 2, 20, 0]);
    assert_eq!(
        decode::<BTreeMap<u8, u8>>(&[2, 1, 10, 1, 20, 0], LIMITS).unwrap(),
        BTreeMap::from([(1, 20)])
    );
}

#[test]
fn framing_malformed_values_and_complete_consumption_still_reject() {
    let frame = encode_request(7, &(17u64, "owned"), LIMITS).unwrap();
    for end in 0..frame.len() {
        assert!(decode_request::<(u64, String)>(7, &frame[..end], LIMITS).is_err());
    }
    assert_eq!(
        decode_request::<(u64, String)>(8, &frame, LIMITS),
        Err(Error::Identity)
    );
    assert_eq!(
        decode_response::<(u64, String)>(7, &frame, LIMITS),
        Err(Error::Identity)
    );
    for (offset, value) in [(0, b'X'), (1, b'X'), (10, 2)] {
        let mut wrong = frame.clone();
        wrong[offset] = value;
        assert_eq!(
            decode_request::<(u64, String)>(7, &wrong, LIMITS),
            Err(Error::Identity)
        );
    }
    let mut trailing = frame;
    trailing.push(0);
    assert_eq!(
        decode_request::<(u64, String)>(7, &trailing, LIMITS),
        Err(Error::Trailing)
    );
    assert_eq!(decode::<bool>(&[2], LIMITS), Err(Error::Malformed));
    assert_eq!(decode::<String>(&[1, 255], LIMITS), Err(Error::Malformed));
    assert_eq!(decode::<Tree>(&[2], LIMITS), Err(Error::Malformed));
    assert_eq!(decode::<Vec<u8>>(&[3, 1], LIMITS), Err(Error::Malformed));
    assert_eq!(decode::<u64>(&[0x80; 11], LIMITS), Err(Error::Malformed));
}

#[test]
fn every_input_budget_keeps_its_exact_boundary() {
    let limits = Limits {
        bytes: 11,
        allocation: 11 + 3 * size_of::<(u64, &[u8])>() * 8,
        nodes: 6,
        depth: 2,
    };
    let bytes = encode(&u64::MAX, LIMITS).unwrap();
    assert_eq!(decode::<u64>(&bytes, limits), Ok(u64::MAX));
    for (refused, kind) in [
        (
            Limits {
                bytes: limits.bytes - 1,
                ..limits
            },
            LimitKind::Bytes,
        ),
        (
            Limits {
                allocation: limits.allocation - 1,
                ..limits
            },
            LimitKind::Allocation,
        ),
        (
            Limits {
                nodes: limits.nodes - 1,
                ..limits
            },
            LimitKind::Nodes,
        ),
        (
            Limits {
                depth: limits.depth - 1,
                ..limits
            },
            LimitKind::Depth,
        ),
    ] {
        assert_eq!(decode::<u64>(&bytes, refused), Err(Error::Limit(kind)));
    }
    let text = "x".repeat(128);
    let bytes = encode(&text, LIMITS).unwrap();
    for (refused, kind) in [
        (Limits { bytes: 1, ..LIMITS }, LimitKind::Bytes),
        (
            Limits {
                allocation: 8,
                ..LIMITS
            },
            LimitKind::Allocation,
        ),
        (Limits { nodes: 0, ..LIMITS }, LimitKind::Nodes),
        (Limits { depth: 0, ..LIMITS }, LimitKind::Depth),
    ] {
        assert_eq!(decode::<String>(&bytes, refused), Err(Error::Limit(kind)));
    }
    let exact = Limits {
        bytes: 12,
        allocation: 12 + 3 * size_of::<((), &[u8])>() * 8,
        ..LIMITS
    };
    let frame = encode_request(7, &(), LIMITS).unwrap();
    assert_eq!(decode_request::<()>(7, &frame, exact), Ok(()));
    let refused = Limits {
        allocation: exact.allocation - 1,
        ..exact
    };
    assert_eq!(
        decode_request::<()>(7, &frame, refused),
        Err(Error::Limit(LimitKind::Allocation))
    );
    assert_eq!(
        decode_request::<()>(8, &frame, refused),
        Err(Error::Identity)
    );
    for short in 0..exact.bytes {
        assert_eq!(
            decode_request::<()>(
                7,
                &frame,
                Limits {
                    bytes: short,
                    ..exact
                }
            ),
            Err(Error::Limit(LimitKind::Bytes))
        );
        if short < 11 {
            assert_eq!(
                decode_request::<()>(7, &frame[..short], exact),
                Err(Error::Malformed)
            );
        }
    }
}

#[test]
fn huge_zero_sized_sequences_and_nested_values_cannot_bypass_budgets() {
    let units = encode(&vec![(); 100], LIMITS).unwrap();
    assert_eq!(
        decode::<Vec<()>>(
            &units,
            Limits {
                nodes: 16,
                ..LIMITS
            }
        ),
        Err(Error::Limit(LimitKind::Nodes))
    );
    let huge = encode(&u64::MAX, LIMITS).unwrap();
    assert!(decode::<Vec<()>>(&huge, LIMITS).is_err());
    assert!(decode::<Vec<u128>>(&huge, LIMITS).is_err());
    assert!(decode::<String>(&huge, LIMITS).is_err());
    let mut tree = Tree::Leaf("leaf".into(), 0);
    let shallow = Limits {
        depth: 16,
        ..LIMITS
    };
    let mut accepted = 0;
    let mut refused = 0;
    for _ in 0..20 {
        let bytes = encode(&tree, LIMITS).unwrap();
        match decode::<Tree>(&bytes, shallow) {
            Ok(actual) => {
                accepted += 1;
                assert_eq!(actual, tree);
            }
            Err(error) => {
                refused += 1;
                assert_eq!(error, Error::Limit(LimitKind::Depth));
            }
        }
        tree = Tree::Branch(vec![tree]);
    }
    assert!(accepted > 0 && refused > 0);
}

#[test]
fn borrowing_keeps_input_admission_and_uses_the_borrowed_value_geometry() {
    // The value's two fields are charged by their seeds and visitors.
    let bytes = [3, b'a', b'b', b'c', 0];
    let limits = Limits {
        bytes: bytes.len(),
        allocation: bytes.len() + (3 * size_of::<(&str, &[u8])>() + 3) * 8,
        nodes: 6,
        depth: 2,
    };
    let text: &str = decode(&bytes, limits).unwrap();
    assert_eq!(text, "abc");
    assert_eq!(text.as_ptr(), bytes[1..].as_ptr());
    assert_eq!(
        decode::<&str>(
            &bytes,
            Limits {
                allocation: limits.allocation - 1,
                ..limits
            }
        ),
        Err(Error::Limit(LimitKind::Allocation))
    );
    assert_eq!(
        decode::<&str>(&bytes, Limits { nodes: 0, ..limits }),
        Err(Error::Limit(LimitKind::Nodes))
    );
    assert_eq!(
        decode::<&str>(&bytes, Limits { depth: 0, ..limits }),
        Err(Error::Limit(LimitKind::Depth))
    );
    assert_eq!(
        decode::<String>(&bytes, limits),
        Err(Error::Limit(LimitKind::Allocation))
    );
    assert_eq!(decode::<&str>(&[1, 255], LIMITS), Err(Error::Malformed));
    assert_eq!(
        decode::<&str>(&[3, b'a', b'b', b'c', 0, 0], LIMITS),
        Err(Error::Trailing)
    );
}

#[test]
fn encoder_visits_twice_and_reuses_successful_storage() {
    use cdk_rsx_wire::{encode_into, encode_request_into};
    use core::cell::Cell;
    use serde::{Serialize, Serializer};
    struct Counted<'a>(&'a Cell<u32>, &'a [u8]);
    impl Serialize for Counted<'_> {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            self.0.set(self.0.get() + 1);
            serializer.serialize_bytes(self.1)
        }
    }
    let visits = Cell::new(0);
    let payload = vec![13; 1024];
    let mut output = Vec::with_capacity(2048);
    let pointer = output.as_ptr();
    encode_into(&Counted(&visits, &payload), LIMITS, &mut output).unwrap();
    assert_eq!(visits.get(), 2);
    assert_eq!(output.as_ptr(), pointer);
    let mut expected = vec![0x80, 8];
    expected.extend_from_slice(&payload);
    expected.push(0);
    assert_eq!(output, expected);
    let durable = output.clone();
    let small = Limits {
        bytes: 12,
        ..LIMITS
    };
    assert_eq!(
        encode_request_into(7, &Counted(&visits, &payload), small, &mut output),
        Err(Error::Limit(LimitKind::Bytes))
    );
    assert_eq!(visits.get(), 3); // The refused preflight never runs a write pass.
    assert!(output.is_empty());
    assert_eq!(durable, expected);
    encode_into(&7u64, LIMITS, &mut output).unwrap();
    assert_eq!(output, [7, 0]);
    assert_eq!(durable, expected);
}

#[test]
fn serialization_failure_clears_reused_output_without_a_capacity_promise() {
    use cdk_rsx_wire::encode_into;
    use core::cell::Cell;
    use serde::Serializer;
    struct FailsOnWrite<'a>(&'a Cell<u32>);
    impl Serialize for FailsOnWrite<'_> {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            self.0.set(self.0.get() + 1);
            let result = serializer.serialize_bytes(&[7; 256])?;
            if self.0.get() == 2 {
                Err(serde::ser::Error::custom(
                    "failure after output was written",
                ))
            } else {
                Ok(result)
            }
        }
    }
    let mut output = encode_request(7, &19u64, LIMITS).unwrap();
    let durable = output.clone();
    let visits = Cell::new(0);
    assert_eq!(
        encode_into(&FailsOnWrite(&visits), LIMITS, &mut output),
        Err(Error::Malformed)
    );
    assert_eq!(visits.get(), 2);
    assert!(output.is_empty());
    assert_eq!(durable, [b'I', b'W', 7, 0, 0, 0, 0, 0, 0, 0, 0, 19, 0]);
    encode_into(&23u64, LIMITS, &mut output).unwrap();
    assert_eq!(output, [23, 0]);
}

#[test]
fn slice_output_checks_capacity_before_writing_and_preserves_frames() {
    use cdk_rsx_wire::{encode_request_to_slice, encode_response_to_slice, encode_to_slice};
    let value = (128u64, "x");
    let mut short = [0xa5; 3];
    assert_eq!(
        encode_to_slice(&value, LIMITS, &mut short),
        Err(Error::Limit(LimitKind::Output))
    );
    assert_eq!(short, [0xa5; 3]);
    let mut storage = [0; 128];
    assert_eq!(
        encode_to_slice(&value, LIMITS, &mut storage).unwrap(),
        [0x80, 1, 1, b'x', 0]
    );
    assert_eq!(
        encode_request_to_slice(7, &value, LIMITS, &mut storage).unwrap(),
        [b'I', b'W', 7, 0, 0, 0, 0, 0, 0, 0, 0, 0x80, 1, 1, b'x', 0]
    );
    assert_eq!(
        encode_response_to_slice(7, &value, LIMITS, &mut storage).unwrap(),
        [b'I', b'W', 7, 0, 0, 0, 0, 0, 0, 0, 1, 0x80, 1, 1, b'x', 0]
    );
}

#[test]
fn encoder_keeps_byte_and_traversal_limits_in_both_passes() {
    for length in [0, 1, 63, 64, 65, 127, 128, 255, 1024] {
        let payload = serde_bytes::ByteBuf::from(vec![91; length]);
        let expected = encode(&payload, LIMITS).unwrap();
        let exact = Limits {
            bytes: expected.len(),
            allocation: expected.len()
                + (8 * size_of::<(&serde_bytes::ByteBuf, &[u8])>() + 2 * length) * 8,
            ..LIMITS
        };
        assert_eq!(encode(&payload, exact).unwrap(), expected);
        for (refused, kind) in [
            (
                Limits {
                    bytes: exact.bytes - 1,
                    ..exact
                },
                LimitKind::Bytes,
            ),
            (Limits { nodes: 0, ..exact }, LimitKind::Nodes),
            (Limits { depth: 0, ..exact }, LimitKind::Depth),
            (
                Limits {
                    allocation: exact.allocation - 1,
                    ..exact
                },
                LimitKind::Allocation,
            ),
        ] {
            assert_eq!(encode(&payload, refused), Err(Error::Limit(kind)));
        }
    }
}
