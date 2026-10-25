//! Compatibility and work-accounting baseline for decoder size experiments.
//!
//! These DTOs do not depend on the generated endpoint count. Cost snapshots are
//! Candid 0.10.38's quota units, not IC instructions; PocketIC measures the latter.

use candid::{CandidType, DecoderConfig, Deserialize, Int, Nat, Principal, Reserved};
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize)]
struct Narrow {
    b: u64,
    d: String,
}

#[derive(Debug, CandidType, Deserialize)]
struct Wide {
    a: u8,
    b: u64,
    c: String,
    d: String,
    e: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq, CandidType, Deserialize)]
struct WithDefaults {
    a: Option<u8>,
    b: u64,
    c: (),
    d: String,
    e: Reserved,
}

#[derive(Debug, CandidType, Deserialize)]
struct WithRequired {
    b: u64,
    c: u32,
    d: String,
}

#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize)]
struct Leaf {
    a: u32,
    b: String,
    c: Option<(u64, bool)>,
}

#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize)]
enum Choice {
    Ready(Leaf),
    Empty,
}

#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize)]
struct Nested {
    a: u64,
    b: Option<Vec<Leaf>>,
    c: Choice,
    d: Vec<u8>,
    e: BTreeMap<String, BTreeMap<u64, Nat>>,
    f: Int,
    g: String,
    h: Vec<bool>,
}

fn nested() -> Nested {
    let leaf = Leaf {
        a: 7,
        b: "nested payload".into(),
        c: Some((123, true)),
    };
    Nested {
        a: 42,
        b: Some(vec![leaf.clone(), leaf.clone()]),
        c: Choice::Ready(leaf),
        d: (0..=255).collect(),
        e: BTreeMap::from([
            ("first".into(), BTreeMap::from([(1, Nat::from(300u64))])),
            ("second".into(), BTreeMap::from([(2, Nat::from(65_536u64))])),
        ]),
        f: Int::from(-123_456i64),
        g: "field after nested maps".into(),
        h: vec![true, false, true],
    }
}

fn decode<T: CandidType + DeserializeOwned>(bytes: &[u8]) -> candid::Result<T> {
    cdk_rsx::decode_arguments::<(T,)>(bytes).map(|(value,)| value)
}

fn rejection<T: CandidType + DeserializeOwned>(bytes: &[u8]) -> String {
    format!("{:?}", decode::<T>(bytes).err().expect("must reject"))
}

fn budget() -> DecoderConfig {
    let mut config = DecoderConfig::new();
    config
        .set_decoding_quota(10_000_000)
        .set_skipping_quota(100_000)
        .set_full_error_message(false);
    config
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Cost {
    decoding: usize,
    skipping: usize,
}

fn measured<T: CandidType + DeserializeOwned>(
    bytes: &[u8],
    config: &DecoderConfig,
) -> (candid::Result<T>, Cost) {
    let mut decoder = candid::de::IDLDeserialize::new_with_config(bytes, config)
        .expect("cost fixtures have a complete, permitted header");
    let result = decoder
        .get_value::<T>()
        .and_then(|value| decoder.done().map(|()| value));
    let cost = decoder.get_config().compute_cost(config);
    (
        result,
        Cost {
            decoding: cost.decoding_quota.unwrap(),
            skipping: cost.skipping_quota.unwrap(),
        },
    )
}

fn wide_bytes() -> Vec<u8> {
    candid::encode_one(Wide {
        a: 7,
        b: 42,
        c: "skip".into(),
        d: "kept".into(),
        e: vec![1, 2, 3],
    })
    .unwrap()
}

#[test]
fn record_width_subtyping_skips_fields_before_between_and_after_known_fields() {
    // One-character field names have the corresponding ASCII field IDs, so the
    // positions of the three unknown fields are intentional.
    assert_eq!(
        decode::<Narrow>(&wide_bytes()).unwrap(),
        Narrow {
            b: 42,
            d: "kept".into(),
        }
    );
}

#[test]
fn absent_optional_null_and_reserved_fields_default_but_required_fields_reject() {
    let bytes = candid::encode_one(Narrow {
        b: 42,
        d: "kept".into(),
    })
    .unwrap();
    assert_eq!(
        decode::<WithDefaults>(&bytes).unwrap(),
        WithDefaults {
            a: None,
            b: 42,
            c: (),
            d: "kept".into(),
            e: Reserved,
        }
    );
    assert!(decode::<WithRequired>(&bytes).is_err());
    let empty = candid::encode_args(()).unwrap();
    assert_eq!(
        cdk_rsx::decode_arguments::<(Option<u64>, (), Reserved)>(&empty).unwrap(),
        (None, (), Reserved)
    );
    assert!(cdk_rsx::decode_arguments::<(u64,)>(&empty).is_err());
}

#[test]
fn option_subtyping_wraps_compatible_values_and_skips_incompatible_values() {
    assert_eq!(
        decode::<Option<u64>>(&candid::encode_one(42u64).unwrap()).unwrap(),
        Some(42)
    );
    for bytes in [
        candid::encode_one("abc").unwrap(),
        candid::encode_one(Some("abc")).unwrap(),
        candid::encode_one(None::<String>).unwrap(),
        candid::encode_one(()).unwrap(),
        candid::encode_one(Reserved).unwrap(),
    ] {
        assert_eq!(decode::<Option<u64>>(&bytes).unwrap(), None);
    }
}

#[derive(Debug, CandidType, Deserialize)]
struct WirePair {
    a: u64,
    b: String,
}

#[derive(Debug, CandidType, Deserialize)]
struct ExpectedPair {
    a: u64,
    b: u64,
}

fn pair_bytes() -> Vec<u8> {
    candid::encode_one(WirePair {
        a: 42,
        b: "abc".into(),
    })
    .unwrap()
}

#[test]
fn option_backtracking_does_not_hide_truncation_or_quota_exhaustion() {
    let bytes = pair_bytes();
    assert!(decode::<Option<ExpectedPair>>(&bytes).unwrap().is_none());
    assert!(decode::<Option<ExpectedPair>>(&bytes[..bytes.len() - 1]).is_err());

    let bytes = candid::encode_one(42u64).unwrap();
    let mut config = budget();
    config.set_decoding_quota(36);
    let (result, _) = measured::<Option<u64>>(&bytes, &config);
    assert!(format!("{:?}", result.unwrap_err()).contains("Decoding cost exceeds"));

    let bytes = candid::encode_one("abc").unwrap();
    config = budget();
    config.set_skipping_quota(3);
    let (result, _) = measured::<Option<u64>>(&bytes, &config);
    assert!(format!("{:?}", result.unwrap_err()).contains("Skipping cost exceeds"));

    config = budget();
    config.set_decoding_quota(100);
    let (result, _) = measured::<Option<u64>>(&bytes, &config);
    assert!(format!("{:?}", result.unwrap_err()).contains("Decoding cost exceeds"));
}

#[test]
fn nested_record_roundtrips_and_every_truncated_prefix_is_rejected() {
    let value = nested();
    let bytes = candid::encode_one(&value).unwrap();
    assert_eq!(decode::<Nested>(&bytes).unwrap(), value);
    for end in 0..bytes.len() {
        assert!(
            decode::<Nested>(&bytes[..end]).is_err(),
            "accepted truncated prefix {end}/{}",
            bytes.len()
        );
    }
    let mut trailing = bytes;
    trailing.push(0);
    assert!(rejection::<Nested>(&trailing).contains("Trailing value"));
    assert!(decode::<Nested>(&candid::encode_one("wrong type").unwrap()).is_err());
}

#[derive(Debug, PartialEq, Eq, CandidType, Deserialize)]
struct MapsThenFields {
    a: BTreeMap<String, BTreeMap<u64, Nat>>,
    b: String,
    c: u16,
    d: Nat,
    e: BTreeMap<u8, Int>,
    f: bool,
}

#[test]
fn nested_map_fast_paths_restore_types_for_outer_entries_and_following_fields() {
    let value = MapsThenFields {
        a: BTreeMap::from([
            (
                "first".into(),
                BTreeMap::from([(1, Nat::from(7u8)), (2, Nat::from(300u64))]),
            ),
            (
                "second".into(),
                BTreeMap::from([(3, Nat::from(8u8)), (4, Nat::from(65_536u64))]),
            ),
        ]),
        b: "ordinary text".into(),
        c: 513,
        d: Nat::from(65_536u64),
        e: BTreeMap::from([(1, Int::from(-7i64)), (2, Int::from(300i64))]),
        f: true,
    };
    let bytes = candid::encode_one(&value).unwrap();
    assert_eq!(decode::<MapsThenFields>(&bytes).unwrap(), value);
}

type OrdinaryMap = BTreeMap<u32, String>;

fn ordinary_map() -> OrdinaryMap {
    BTreeMap::from([(1, "one".into()), (2, "two".into())])
}

#[derive(Debug, PartialEq, Eq, CandidType, Deserialize)]
struct OrdinaryMapsThenFields {
    a: BTreeMap<String, OrdinaryMap>,
    b: u64,
    c: String,
}

#[test]
fn ordinary_maps_roundtrip_empty_and_populated_values_and_restore_following_fields() {
    let map = ordinary_map();
    let bytes = candid::encode_one(&map).unwrap();
    assert_eq!(decode::<OrdinaryMap>(&bytes).unwrap(), map);
    let bytes = candid::encode_one(OrdinaryMap::new()).unwrap();
    assert!(decode::<OrdinaryMap>(&bytes).unwrap().is_empty());

    // The outer text-key fast path must not leak into the ordinary inner maps,
    // including an empty map after a populated one, or the following fields.
    let value = OrdinaryMapsThenFields {
        a: BTreeMap::from([
            ("a_populated".into(), map),
            ("b_empty".into(), OrdinaryMap::new()),
        ]),
        b: 42,
        c: "after ordinary maps".into(),
    };
    let bytes = candid::encode_one(&value).unwrap();
    assert_eq!(decode::<OrdinaryMapsThenFields>(&bytes).unwrap(), value);
}

#[test]
fn ordinary_maps_reject_malformed_values_and_key_or_value_preparation_quota_exhaustion() {
    let wrong_value = candid::encode_one(BTreeMap::from([(1u32, b"one".to_vec())])).unwrap();
    assert!(decode::<OrdinaryMap>(&wrong_value).is_err());
    let bytes = candid::encode_one(ordinary_map()).unwrap();
    let mut malformed = bytes.clone();
    *malformed.last_mut().unwrap() = 0xff;
    assert!(decode::<OrdinaryMap>(&malformed).is_err());
    assert!(decode::<OrdinaryMap>(&bytes[..bytes.len() - 1]).is_err());

    // Registry 0.10.38 reaches the ordinary key's extra four-unit charge with
    // 66 units spent, and value preparation's three-unit charge with 74 spent.
    for quota in [69, 76] {
        let mut config = budget();
        config.set_decoding_quota(quota);
        let (result, _) = measured::<OrdinaryMap>(&bytes, &config);
        assert!(format!("{:?}", result.unwrap_err()).contains("Decoding cost exceeds"));
    }
}

#[test]
fn text_map_keys_do_not_make_blob_values_acceptable_as_text() {
    let value = BTreeMap::from([("key".to_owned(), b"valid utf8 blob".to_vec())]);
    let bytes = candid::encode_one(value).unwrap();
    assert!(decode::<BTreeMap<String, String>>(&bytes).is_err());
}

#[test]
fn bignum_map_values_do_not_bypass_key_type_checks() {
    let nat_values = candid::encode_one(BTreeMap::from([(7u8, Nat::from(300u64))])).unwrap();
    assert!(decode::<BTreeMap<Nat, Nat>>(&nat_values).is_err());
    assert!(decode::<BTreeMap<Int, Int>>(&nat_values).is_err());

    let int_values = candid::encode_one(BTreeMap::from([(7u8, Int::from(-300i64))])).unwrap();
    assert!(decode::<BTreeMap<Int, Int>>(&int_values).is_err());
}

#[test]
fn extra_blob_work_is_bounded_even_when_the_envelope_is_small() {
    for len in [12_000, 20_000] {
        let bytes = candid::encode_args((42u64, vec![0u8; len])).unwrap();
        assert!(bytes.len() < cdk_rsx::MAX_ARGUMENT_BYTES);
        assert!(cdk_rsx::decode_arguments::<(u64,)>(&bytes).is_err());
    }
    // With a larger decoding budget, the 20 KB case specifically reaches the
    // skipping limit rather than the decoder's 50x penalty for skipped data.
    let bytes = candid::encode_args((42u64, vec![0u8; 20_000])).unwrap();
    let mut config = budget();
    assert_eq!(measured::<u64>(&bytes, &config).0.unwrap(), 42);
    config.set_skipping_quota(10_000);
    let (result, _) = measured::<u64>(&bytes, &config);
    assert!(format!("{:?}", result.unwrap_err()).contains("Skipping cost exceeds"));
}

fn append_uleb(bytes: &mut Vec<u8>, mut value: usize) {
    loop {
        let byte = (value & 0x7f) as u8;
        value >>= 7;
        bytes.push(byte | if value == 0 { 0 } else { 0x80 });
        if value == 0 {
            break;
        }
    }
}

fn unused_type_table(entries: usize) -> Vec<u8> {
    let mut bytes = b"DIDL".to_vec();
    append_uleb(&mut bytes, entries);
    for _ in 0..entries {
        bytes.extend_from_slice(&[0x6e, 0x7f]); // opt null
    }
    bytes.extend_from_slice(&[1, 0x78]); // one nat64 argument
    bytes.extend_from_slice(&42u64.to_le_bytes());
    bytes
}

#[test]
fn sdk_type_table_limit_accepts_128_entries_and_rejects_129() {
    assert_eq!(decode::<u64>(&unused_type_table(128)).unwrap(), 42);
    assert!(rejection::<u64>(&unused_type_table(129)).contains("type table size exceeded"));
}

fn null_argument_header(arguments: usize) -> Vec<u8> {
    let mut bytes = b"DIDL\0".to_vec();
    append_uleb(&mut bytes, arguments);
    bytes.resize(bytes.len() + arguments, 0x7f); // null has no value bytes
    bytes
}

#[test]
fn header_limit_bounds_the_header_and_allows_payload_bytes_beyond_it() {
    let bytes = candid::encode_one(42u64).unwrap();
    let mut config = budget();
    config.set_max_header_len(7);
    assert_eq!(measured::<u64>(&bytes, &config).0.unwrap(), 42);
    config.set_max_header_len(6);
    let error = candid::de::IDLDeserialize::new_with_config(&bytes, &config)
        .err()
        .expect("seven-byte header exceeds six-byte limit");
    assert!(format!("{error:?}").contains("header exceeds the limit of 6 bytes"));

    let boundary = null_argument_header(65_528);
    assert_eq!(boundary.len(), 65_536);
    assert!(candid::de::IDLDeserialize::new(&boundary).is_ok());
    let over_limit = null_argument_header(65_529);
    let error = candid::de::IDLDeserialize::new(&over_limit)
        .err()
        .expect("default header limit is 64 KiB");
    assert!(format!("{error:?}").contains("header exceeds the limit of 65536 bytes"));
    assert!(cdk_rsx::decode_arguments::<()>(&over_limit).is_err());
}

#[test]
fn sdk_envelope_limit_includes_the_candid_header() {
    // This blob's nine-byte type header and three-byte vector length prefix
    // leave exactly MAX_ARGUMENT_BYTES - 12 bytes for the actual byte vector.
    let payload = vec![0xa5u8; cdk_rsx::MAX_ARGUMENT_BYTES - 12];
    let bytes = candid::encode_one(&payload).unwrap();
    assert_eq!(bytes.len(), cdk_rsx::MAX_ARGUMENT_BYTES);
    assert_eq!(decode::<Vec<u8>>(&bytes).unwrap(), payload);
    let bytes = candid::encode_one(vec![0xa5u8; payload.len() + 1]).unwrap();
    assert_eq!(bytes.len(), cdk_rsx::MAX_ARGUMENT_BYTES + 1);
    assert!(rejection::<Vec<u8>>(&bytes).contains("128 KiB envelope limit"));
}

#[test]
fn malformed_bool_utf8_variant_and_vector_length_are_rejected() {
    let mut bytes = candid::encode_one(true).unwrap();
    *bytes.last_mut().unwrap() = 2;
    assert!(rejection::<bool>(&bytes).contains("Expect 00 or 01"));
    assert!(decode::<Option<bool>>(&bytes).is_err());

    let mut bytes = candid::encode_one(vec![false, true]).unwrap();
    *bytes.last_mut().unwrap() = 2;
    assert!(rejection::<Vec<bool>>(&bytes).contains("Expect 00 or 01"));

    let mut bytes = candid::encode_one("x").unwrap();
    *bytes.last_mut().unwrap() = 0xff;
    assert!(decode::<String>(&bytes).is_err());
    assert!(decode::<Option<u64>>(&bytes).is_err());

    let mut bytes = candid::encode_one(Choice::Empty).unwrap();
    *bytes.last_mut().unwrap() = 2;
    assert!(rejection::<Choice>(&bytes).contains("Variant index 2 larger than length 2"));

    let mut bytes = candid::encode_one(Vec::<u64>::new()).unwrap();
    assert_eq!(bytes.pop(), Some(0));
    append_uleb(&mut bytes, usize::MAX);
    assert!(decode::<Vec<u64>>(&bytes).is_err());
    assert!(decode::<Option<Vec<u64>>>(&bytes).is_err());
}

candid::define_service!(EmptyService : {});

#[test]
fn principal_accepts_service_references_but_rejects_empty_type_with_principal_bytes() {
    let principal = Principal::anonymous();
    let bytes = candid::encode_one(EmptyService::new(principal)).unwrap();
    assert_eq!(decode::<Principal>(&bytes).unwrap(), principal);

    let mut bytes = candid::encode_one(principal).unwrap();
    assert_eq!(bytes[6], 0x68); // principal opcode (-24)
    bytes[6] = 0x6f; // empty opcode (-17), retaining the principal's value bytes
    assert!(decode::<Principal>(&bytes).is_err());
}

#[derive(Debug, PartialEq, Eq, CandidType)]
struct PrimitivePrefix<const FAIL: bool>(Vec<u32>);

impl<'de, const FAIL: bool> Deserialize<'de> for PrimitivePrefix<FAIL> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct PrefixVisitor<const FAIL: bool>;

        impl<'de, const FAIL: bool> serde::de::Visitor<'de> for PrefixVisitor<FAIL> {
            type Value = PrimitivePrefix<FAIL>;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("at least one u32")
            }

            fn visit_seq<A: serde::de::SeqAccess<'de>>(
                self,
                mut sequence: A,
            ) -> Result<Self::Value, A::Error> {
                let first = sequence
                    .next_element::<u32>()?
                    .ok_or_else(|| serde::de::Error::invalid_length(0, &self))?;
                if FAIL {
                    Err(serde::de::Error::custom(
                        "visitor rejected after one element",
                    ))
                } else {
                    Ok(PrimitivePrefix(vec![first]))
                }
            }
        }

        deserializer.deserialize_seq(PrefixVisitor::<FAIL>)
    }
}

#[test]
fn primitive_vector_visitors_advance_only_past_consumed_elements_even_on_error() {
    let bytes = candid::encode_one(vec![10u32, 20, 30]).unwrap();
    let mut decoder = candid::de::IDLDeserialize::new(&bytes).unwrap();
    assert_eq!(
        decoder.get_value::<PrimitivePrefix<false>>().unwrap(),
        PrimitivePrefix(vec![10])
    );
    assert!(
        decoder.done().is_err(),
        "unread vector elements must remain"
    );

    let mut decoder = candid::de::IDLDeserialize::new(&bytes).unwrap();
    let error = decoder.get_value::<PrimitivePrefix<true>>().unwrap_err();
    assert!(format!("{error:?}").contains("visitor rejected after one element"));
    assert!(
        decoder.done().is_err(),
        "failed visitors must not consume the vector tail"
    );
}

#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize)]
struct Recursive<T> {
    a: T,
    b: Option<Box<Recursive<T>>>,
}

#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize)]
struct AlternateRecursive {
    b: Option<Box<AlternateRecursive>>,
    a: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize)]
enum RecursiveTree {
    Empty,
    Branch(Box<RecursiveBranch>),
}

#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize)]
struct RecursiveBranch {
    a: String,
    b: Vec<RecursiveTree>,
}

fn recursive_number(value: u64) -> Recursive<u64> {
    Recursive {
        a: value,
        b: Some(Box::new(Recursive {
            a: value + 1,
            b: None,
        })),
    }
}

fn recursive_tree(value: u64) -> RecursiveTree {
    RecursiveTree::Branch(Box::new(RecursiveBranch {
        a: format!("branch-{value}"),
        b: vec![
            RecursiveTree::Empty,
            RecursiveTree::Branch(Box::new(RecursiveBranch {
                a: format!("leaf-{value}"),
                b: vec![],
            })),
        ],
    }))
}

#[test]
fn recursive_schemas_cross_decode_without_conflating_distinct_rust_types() {
    for value in [7, 42] {
        let node = recursive_number(value);
        let bytes = candid::encode_one(&node).unwrap();
        let alternate = AlternateRecursive {
            b: Some(Box::new(AlternateRecursive {
                b: None,
                a: value + 1,
            })),
            a: value,
        };
        assert_eq!(decode::<AlternateRecursive>(&bytes).unwrap(), alternate);
        assert_eq!(
            decode::<Recursive<u64>>(&candid::encode_one(&alternate).unwrap()).unwrap(),
            node
        );
        assert!(decode::<Recursive<String>>(&bytes).is_err());
        let tree = recursive_tree(value);
        assert_eq!(
            decode::<RecursiveTree>(&candid::encode_one(&tree).unwrap()).unwrap(),
            tree
        );
    }
}

// The explicit builder remains the reference for the public typed tuple path.
// Clone::clone preserves each argument's exact type, including reference types.
macro_rules! assert_typed_encoding {
    ($($name:ident = $value:expr),* $(,)?) => {{
        $(let $name = $value;)*
        let first = candid::encode_args(($(Clone::clone(&$name),)*)).unwrap();
        let repeated = candid::encode_args(($(Clone::clone(&$name),)*)).unwrap();
        let mut builder = candid::ser::IDLBuilder::new();
        $(builder.arg(&$name).unwrap();)*
        let expected = builder.serialize_to_vec().unwrap();
        assert_eq!(first, expected);
        assert_eq!(repeated, expected);
    }};
}

#[test]
fn repeated_recursive_encodes_match_dynamic_builder_across_argument_orders_and_prefixes() {
    for value in [1, 100, 10_000] {
        let node = recursive_number(value);
        let tree = recursive_tree(value);
        assert_typed_encoding!();
        assert_typed_encoding!(node = &node);
        assert_typed_encoding!(tree = &tree);
        assert_typed_encoding!(node = &node, tree = &tree);
        assert_typed_encoding!(tree = &tree, node = &node);
        assert_typed_encoding!(prefix = value, node = &node, tree = &tree);
        assert_typed_encoding!(node = &node, tree = &tree, suffix = value);
        assert_typed_encoding!(first = &node, second = &node);
        assert_typed_encoding!(node = node);
    }
}

#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize)]
struct BorrowedFields<'a> {
    #[serde(borrow)]
    a: &'a str,
    #[serde(borrow)]
    b: &'a [u8],
}

#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize)]
struct GenericFields<T> {
    a: T,
    b: Option<T>,
}

#[test]
fn generic_and_borrowed_schemas_keep_current_values_and_match_dynamic_encoding() {
    for value in [1u64, 100, 10_000] {
        let text = format!("borrowed-{value}");
        let blob = value.to_le_bytes();
        let borrowed = BorrowedFields { a: &text, b: &blob };
        assert_typed_encoding!(borrowed = borrowed.clone());
        assert_typed_encoding!(text = text.as_str(), borrowed = borrowed.clone());
        assert_typed_encoding!(borrowed = borrowed.clone(), suffix = value);
        let bytes = candid::encode_one(&borrowed).unwrap();
        let (decoded,) = cdk_rsx::decode_arguments::<(BorrowedFields<'_>,)>(&bytes).unwrap();
        assert_eq!(decoded, borrowed);

        let numbers = GenericFields {
            a: value,
            b: Some(value + 1),
        };
        let strings = GenericFields {
            a: text.as_str(),
            b: None,
        };
        assert_typed_encoding!(numbers = numbers.clone(), strings = strings.clone());
        assert_typed_encoding!(strings = strings, numbers = numbers.clone());
        assert_eq!(
            decode::<GenericFields<u64>>(&candid::encode_one(&numbers).unwrap()).unwrap(),
            numbers
        );
    }
}

#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize)]
struct RenamedFields<T> {
    #[serde(rename = "b")]
    first: T,
    #[serde(rename = "a")]
    second: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize)]
enum RenamedVariant {
    #[serde(rename = "b")]
    Later(String),
    #[serde(rename = "a")]
    First(u64),
}

#[derive(Debug, PartialEq, Eq, CandidType, Deserialize)]
struct UnicodeField {
    #[serde(rename = "é")]
    value: u64,
}

#[test]
fn renamed_generic_fields_and_variants_keep_their_exact_wire_labels_and_order() {
    let record = RenamedFields {
        first: "ok".to_owned(),
        second: 42,
    };
    let mut expected = b"DIDL\x01\x6c\x02\x61\x78\x62\x71\x01\x00".to_vec();
    expected.extend_from_slice(&42u64.to_le_bytes());
    expected.extend_from_slice(b"\x02ok");
    assert_eq!(candid::encode_one(&record).unwrap(), expected);
    assert_eq!(decode::<RenamedFields<String>>(&expected).unwrap(), record);

    for value in [
        RenamedVariant::First(42),
        RenamedVariant::Later("ok".into()),
    ] {
        let mut expected = b"DIDL\x01\x6b\x02\x61\x78\x62\x71\x01\x00".to_vec();
        match &value {
            RenamedVariant::First(number) => {
                expected.push(0);
                expected.extend_from_slice(&number.to_le_bytes());
            }
            RenamedVariant::Later(text) => {
                expected.extend_from_slice(&[1, text.len() as u8]);
                expected.extend_from_slice(text.as_bytes());
            }
        }
        assert_eq!(candid::encode_one(&value).unwrap(), expected);
        assert_eq!(decode::<RenamedVariant>(&expected).unwrap(), value);
    }

    // The UTF-8 name é hashes to 43654, encoded as the ULEB128 bytes below.
    let value = UnicodeField { value: 42 };
    let mut expected = b"DIDL\x01\x6c\x01\x86\xd5\x02\x78\x01\x00".to_vec();
    expected.extend_from_slice(&42u64.to_le_bytes());
    assert_eq!(candid::encode_one(&value).unwrap(), expected);
    assert_eq!(decode::<UnicodeField>(&expected).unwrap(), value);
}

#[derive(Debug, PartialEq, Eq)]
struct NumericVariant(u64);

impl CandidType for NumericVariant {
    fn _ty() -> candid::types::Type {
        candid::types::TypeInner::Variant(vec![candid::types::Field {
            id: candid::types::Label::Id(7).into(),
            ty: u64::ty(),
        }])
        .into()
    }

    fn idl_serialize<S: candid::types::Serializer>(&self, serializer: S) -> Result<(), S::Error> {
        let mut variant = serializer.serialize_variant(0)?;
        candid::types::Compound::serialize_element(&mut variant, &self.0)
    }
}

impl<'de> Deserialize<'de> for NumericVariant {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Identifier;

        impl<'de> serde::de::DeserializeSeed<'de> for Identifier {
            type Value = String;

            fn deserialize<D: serde::Deserializer<'de>>(
                self,
                deserializer: D,
            ) -> Result<Self::Value, D::Error> {
                deserializer.deserialize_identifier(self)
            }
        }

        impl<'de> serde::de::Visitor<'de> for Identifier {
            type Value = String;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a variant identifier delivered as text")
            }

            // A valid custom visitor need only implement visit_str. Serde's
            // default visit_string forwards here if the decoder owns a String.
            fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Self::Value, E> {
                Ok(value.to_owned())
            }
        }

        struct VariantVisitor;

        impl<'de> serde::de::Visitor<'de> for VariantVisitor {
            type Value = NumericVariant;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("variant { 7 : nat64 }")
            }

            fn visit_enum<A: serde::de::EnumAccess<'de>>(
                self,
                data: A,
            ) -> Result<Self::Value, A::Error> {
                let (identifier, variant) = data.variant_seed(Identifier)?;
                if identifier != "7" {
                    return Err(serde::de::Error::custom("expected numeric variant label 7"));
                }
                serde::de::VariantAccess::newtype_variant::<u64>(variant).map(NumericVariant)
            }
        }

        deserializer.deserialize_enum("NumericVariant", &["7"], VariantVisitor)
    }
}

#[test]
fn numeric_variant_labels_remain_decimal_text_for_valid_custom_identifier_visitors() {
    let value = NumericVariant(42);
    let mut expected = b"DIDL\x01\x6b\x01\x07\x78\x01\x00\x00".to_vec();
    expected.extend_from_slice(&42u64.to_le_bytes());
    assert_eq!(candid::encode_one(&value).unwrap(), expected);
    assert_eq!(decode::<NumericVariant>(&expected).unwrap(), value);
}

#[derive(Debug, PartialEq, Eq, CandidType, Deserialize)]
struct CollisionLeft {
    #[serde(rename = "vhGgqdd")]
    value: u64,
}

#[derive(Debug, PartialEq, Eq, CandidType, Deserialize)]
struct CollisionRight {
    #[serde(rename = "dtBiRiM")]
    value: u64,
}

#[derive(Debug, PartialEq, Eq, CandidType, Deserialize)]
struct NamedZero {
    #[serde(rename = "")]
    value: u64,
}

#[test]
fn equivalent_wire_labels_retain_the_destination_serde_field_names() {
    assert_eq!(candid::idl_hash("vhGgqdd"), 3_856_696_191);
    assert_eq!(candid::idl_hash("dtBiRiM"), 3_856_696_191);
    let left = candid::encode_one(CollisionLeft { value: 42 }).unwrap();
    let _ = CollisionLeft::ty();
    let _ = CollisionRight::ty();
    assert_eq!(
        decode::<CollisionRight>(&left).unwrap(),
        CollisionRight { value: 42 }
    );
    let right = candid::encode_one(CollisionRight { value: 7 }).unwrap();
    let _ = CollisionRight::ty();
    let _ = CollisionLeft::ty();
    assert_eq!(
        decode::<CollisionLeft>(&right).unwrap(),
        CollisionLeft { value: 7 }
    );

    // The empty name hashes to zero, the same wire label as tuple field zero.
    let tuple = candid::encode_one((9u64,)).unwrap();
    assert_eq!(decode::<NamedZero>(&tuple).unwrap(), NamedZero { value: 9 });
    let named = candid::encode_one(NamedZero { value: 11 }).unwrap();
    assert_eq!(decode::<(u64,)>(&named).unwrap(), (11,));
}

#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize)]
enum WireEvent {
    Count(u64),
    Text(String),
}

#[derive(Debug, PartialEq, Eq, CandidType, Deserialize)]
enum CountEvent {
    Count(u64),
}

#[test]
fn recursive_optional_recovery_skips_only_the_incompatible_subtree() {
    let value = Recursive {
        a: WireEvent::Count(1),
        b: Some(Box::new(Recursive {
            a: WireEvent::Text("skip".into()),
            b: Some(Box::new(Recursive {
                a: WireEvent::Count(9),
                b: None,
            })),
        })),
    };
    let bytes = candid::encode_args((value, 123u64)).unwrap();
    assert_eq!(
        cdk_rsx::decode_arguments::<(Recursive<CountEvent>, u64)>(&bytes).unwrap(),
        (
            Recursive {
                a: CountEvent::Count(1),
                b: None
            },
            123
        )
    );
    let mut malformed = bytes;
    let position = malformed
        .windows(4)
        .position(|bytes| bytes == b"skip")
        .unwrap();
    malformed[position] = 0xff;
    assert!(cdk_rsx::decode_arguments::<(Recursive<CountEvent>, u64)>(&malformed).is_err());
}

#[test]
fn optional_map_recovery_rewinds_after_an_entry_and_preserves_following_arguments() {
    let value = BTreeMap::from([
        (1u32, WireEvent::Count(7)),
        (2u32, WireEvent::Text("skip".into())),
    ]);
    let bytes = candid::encode_args((value, 123u64)).unwrap();
    assert_eq!(
        cdk_rsx::decode_arguments::<(Option<BTreeMap<u32, CountEvent>>, u64)>(&bytes).unwrap(),
        (None, 123)
    );
}

#[test]
fn tuple_fields_default_only_for_nullable_expected_types() {
    let bytes = candid::encode_one((42u64,)).unwrap();
    assert_eq!(
        decode::<(u64, Option<String>, (), Reserved)>(&bytes).unwrap(),
        (42, None, (), Reserved)
    );
    assert!(decode::<(u64, String)>(&bytes).is_err());
    let wrong = candid::encode_one((42u64, true)).unwrap();
    assert!(decode::<(u64, String)>(&wrong).is_err());
}

#[test]
fn quota_costs_match_the_unmodified_candid_0_10_38_baseline() {
    let config = budget();
    let scalar = candid::encode_one(42u64).unwrap();
    let text = candid::encode_one("abc").unwrap();
    let optional_text = candid::encode_one(Some("abc")).unwrap();
    let pair = pair_bytes();
    let mut snapshots = Vec::new();
    let mut record = |name, result_ok, cost, expected_ok, decoding, skipping| {
        eprintln!("{name}: accepted={result_ok}, cost={cost:?}");
        snapshots.push((
            name,
            result_ok,
            cost,
            expected_ok,
            Cost { decoding, skipping },
        ));
    };
    macro_rules! snapshot {
        ($name:literal, $ty:ty, $bytes:expr, $config:expr, $ok:expr, $decode:literal, $skip:literal) => {{
            let (result, cost) = measured::<$ty>($bytes, $config);
            record($name, result.is_ok(), cost, $ok, $decode, $skip);
        }};
    }
    snapshot!("scalar", u64, &scalar, &config, true, 36, 0);
    snapshot!("wrong scalar type", u64, &text, &config, false, 28, 0);
    snapshot!(
        "truncated scalar",
        u64,
        &scalar[..scalar.len() - 1],
        &config,
        false,
        36,
        0
    );
    snapshot!(
        "option promotion",
        Option<u64>,
        &scalar,
        &config,
        true,
        37,
        0
    );
    snapshot!(
        "text option fallback",
        Option<u64>,
        &text,
        &config,
        true,
        239,
        4
    );
    snapshot!(
        "opt text option fallback",
        Option<u64>,
        &optional_text,
        &config,
        true,
        248,
        4
    );
    snapshot!(
        "record width",
        Narrow,
        &wide_bytes(),
        &config,
        true,
        733,
        12
    );
    snapshot!(
        "record option backtracking",
        Option<ExpectedPair>,
        &pair,
        &config,
        true,
        1835,
        35
    );
    snapshot!(
        "truncated option backtracking",
        Option<ExpectedPair>,
        &pair[..pair.len() - 1],
        &config,
        false,
        1635,
        31
    );
    let primitive_vector = candid::encode_one(vec![1u64, 2, 3]).unwrap();
    snapshot!(
        "primitive vector",
        Vec<u64>,
        &primitive_vector,
        &config,
        true,
        71,
        0
    );
    let map = candid::encode_one(BTreeMap::from([
        ("a".to_owned(), Nat::from(1u8)),
        ("b".to_owned(), Nat::from(300u64)),
    ]))
    .unwrap();
    snapshot!("text keys and Nat values", BTreeMap<String, Nat>, &map, &config, true, 95, 0);

    let ordinary = candid::encode_one(ordinary_map()).unwrap();
    let empty_ordinary = candid::encode_one(OrdinaryMap::new()).unwrap();
    let blob_value = candid::encode_one(BTreeMap::from([(1u32, b"one".to_vec())])).unwrap();
    let mut malformed_ordinary = ordinary.clone();
    *malformed_ordinary.last_mut().unwrap() = 0xff;
    snapshot!(
        "ordinary map",
        OrdinaryMap,
        &ordinary,
        &config,
        true,
        104,
        0
    );
    snapshot!(
        "empty ordinary map",
        OrdinaryMap,
        &empty_ordinary,
        &config,
        true,
        66,
        0
    );
    snapshot!(
        "ordinary map blob value",
        OrdinaryMap,
        &blob_value,
        &config,
        false,
        86,
        0
    );
    snapshot!(
        "ordinary map malformed text",
        OrdinaryMap,
        &malformed_ordinary,
        &config,
        false,
        100,
        0
    );

    let mut limited = budget();
    limited.set_decoding_quota(69);
    snapshot!(
        "ordinary map key preparation limit",
        OrdinaryMap,
        &ordinary,
        &limited,
        false,
        66,
        0
    );
    limited = budget();
    limited.set_decoding_quota(76);
    snapshot!(
        "ordinary map value preparation limit",
        OrdinaryMap,
        &ordinary,
        &limited,
        false,
        74,
        0
    );

    let mut limited = budget();
    limited.set_decoding_quota(36);
    snapshot!(
        "option hard decoding limit",
        Option<u64>,
        &scalar,
        &limited,
        false,
        29,
        0
    );
    limited = budget();
    limited.set_skipping_quota(3);
    snapshot!(
        "option hard skipping limit",
        Option<u64>,
        &text,
        &limited,
        false,
        239,
        0
    );
    limited = budget();
    limited.set_decoding_quota(100);
    snapshot!(
        "backtracking hard decoding limit",
        Option<u64>,
        &text,
        &limited,
        false,
        39,
        0
    );

    let mismatches: Vec<_> = snapshots
        .into_iter()
        .filter(|(_, ok, cost, expected_ok, expected_cost)| {
            ok != expected_ok || cost != expected_cost
        })
        .collect();
    assert!(
        mismatches.is_empty(),
        "quota-accounting changes: {mismatches:#?}"
    );
}

#[derive(Debug, PartialEq, Eq, CandidType)]
struct BinaryNonzeroWord(u32);

impl<'de> Deserialize<'de> for BinaryNonzeroWord {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        if deserializer.is_human_readable() {
            return Err(serde::de::Error::custom("expected a binary deserializer"));
        }
        let value = u32::deserialize(deserializer)?;
        if value == 0 {
            Err(serde::de::Error::custom("zero rejected by primitive seed"))
        } else {
            Ok(Self(value))
        }
    }
}

#[derive(Debug, PartialEq, Eq, CandidType, Deserialize)]
struct InnerBinaryWord(BinaryNonzeroWord);

#[derive(Debug, PartialEq, Eq, CandidType, Deserialize)]
struct NestedBinaryWord(InnerBinaryWord);

#[test]
fn primitive_vector_widths_newtypes_and_failing_seeds_preserve_values_and_cursor() {
    macro_rules! check_vector {
        ($ty:ty, $values:expr) => {{
            let expected: Vec<$ty> = $values;
            let bytes = candid::encode_args((expected.clone(), 9876u64)).unwrap();
            let decoded: (Vec<$ty>, u64) = candid::decode_args(&bytes).unwrap();
            assert_eq!(decoded, (expected, 9876));
        }};
    }
    check_vector!(bool, vec![false, true, false]);
    check_vector!(u8, vec![u8::MIN, 1, u8::MAX]);
    check_vector!(i8, vec![i8::MIN, -1, 0, i8::MAX]);
    check_vector!(u16, vec![u16::MIN, 1, u16::MAX]);
    check_vector!(i16, vec![i16::MIN, -1, 0, i16::MAX]);
    check_vector!(u32, vec![u32::MIN, 1, u32::MAX]);
    check_vector!(i32, vec![i32::MIN, -1, 0, i32::MAX]);
    check_vector!(u64, vec![u64::MIN, 1, u64::MAX]);
    check_vector!(i64, vec![i64::MIN, -1, 0, i64::MAX]);

    let f32_bits = [
        0u32,
        (-0.0f32).to_bits(),
        f32::MIN.to_bits(),
        f32::MAX.to_bits(),
        f32::INFINITY.to_bits(),
        f32::NEG_INFINITY.to_bits(),
        0x7fc0_1234, // Quiet NaN with a nonzero payload.
    ];
    let bytes = candid::encode_args((f32_bits.map(f32::from_bits).to_vec(), 9876u64)).unwrap();
    let (decoded, following): (Vec<f32>, u64) = candid::decode_args(&bytes).unwrap();
    assert_eq!(
        decoded.into_iter().map(f32::to_bits).collect::<Vec<_>>(),
        f32_bits
    );
    assert_eq!(following, 9876);

    let f64_bits = [
        0u64,
        (-0.0f64).to_bits(),
        f64::MIN.to_bits(),
        f64::MAX.to_bits(),
        f64::INFINITY.to_bits(),
        f64::NEG_INFINITY.to_bits(),
        0x7ff8_0000_0000_0042, // Quiet NaN with a nonzero payload.
    ];
    let bytes = candid::encode_args((f64_bits.map(f64::from_bits).to_vec(), 9876u64)).unwrap();
    let (decoded, following): (Vec<f64>, u64) = candid::decode_args(&bytes).unwrap();
    assert_eq!(
        decoded.into_iter().map(f64::to_bits).collect::<Vec<_>>(),
        f64_bits
    );
    assert_eq!(following, 9876);

    let bytes = candid::encode_one(vec![1u32, 2, u32::MAX]).unwrap();
    let expected: Vec<_> = [1, 2, u32::MAX]
        .into_iter()
        .map(|value| NestedBinaryWord(InnerBinaryWord(BinaryNonzeroWord(value))))
        .collect();
    assert_eq!(decode::<Vec<NestedBinaryWord>>(&bytes).unwrap(), expected);

    // The failed seed has consumed its primitive value. The next argument must
    // begin after it, even though the vector visitor returned an error.
    let bytes = candid::encode_args((vec![11u32, 0], 0xaabb_ccddu32)).unwrap();
    let mut decoder = candid::de::IDLDeserialize::new(&bytes).unwrap();
    let error = decoder.get_value::<Vec<NestedBinaryWord>>().unwrap_err();
    assert!(format!("{error:?}").contains("zero rejected by primitive seed"));
    assert_eq!(decoder.get_value::<u32>().unwrap(), 0xaabb_ccdd);
    decoder.done().unwrap();

    // Invalid bool bytes are rejected after consuming exactly that byte.
    let mut bytes = candid::encode_args((vec![true, false], 0xaabb_ccddu32)).unwrap();
    let last_bool = bytes.len() - std::mem::size_of::<u32>() - 1;
    bytes[last_bool] = 2;
    let mut decoder = candid::de::IDLDeserialize::new(&bytes).unwrap();
    let error = decoder.get_value::<Vec<bool>>().unwrap_err();
    assert!(format!("{error:?}").contains("Expect 00 or 01"));
    assert_eq!(decoder.get_value::<u32>().unwrap(), 0xaabb_ccdd);
    decoder.done().unwrap();
}
