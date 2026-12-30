//! Cross-check the selected implementation against the published wire codec.
//! Separate DTOs ensure that neither side accidentally uses the other's traits.
use candid::{CandidType, DecoderConfig, Deserialize};

macro_rules! contract {
    () => {
        #[derive(Clone, Debug, PartialEq, candid::CandidType, serde::Deserialize)]
        #[candid_path("candid")]
        pub struct Record {
            pub owner: candid::Principal,
            pub amount: candid::Nat,
            pub delta: candid::Int,
            pub words: Vec<u64>,
            pub signed: Vec<i32>,
            pub text: String,
            pub choice: Choice,
        }

        #[derive(Clone, Debug, PartialEq, candid::CandidType, serde::Deserialize)]
        #[candid_path("candid")]
        pub enum Choice {
            Empty,
            Data(Vec<u8>),
            Next(Box<Record>),
        }

        pub fn value(seed: u64) -> Record {
            Record {
                owner: candid::Principal::from_slice(&[1, 2, 3, 4]),
                amount: "340282366920938463463374607431768211457".parse().unwrap(),
                delta: "-340282366920938463463374607431768211457".parse().unwrap(),
                words: vec![0, seed, u64::MAX],
                signed: vec![i32::MIN, -1, 0, i32::MAX],
                text: format!("payload-{seed}-λ"),
                choice: Choice::Data(vec![0, 255, seed as u8]),
            }
        }
    };
}

mod selected {
    use candid;
    contract!();
}
mod published {
    use upstream_candid as candid;
    contract!();
}

#[test]
fn recursive_records_and_primitive_vectors_keep_public_bytes() {
    for seed in [0, 1, 127, 128, u64::MAX] {
        let mut local = selected::value(seed);
        local.choice = selected::Choice::Next(Box::new(selected::value(seed.wrapping_add(1))));
        let mut upstream = published::value(seed);
        upstream.choice = published::Choice::Next(Box::new(published::value(seed.wrapping_add(1))));
        let expected = upstream_candid::encode_one(&upstream).unwrap();
        for _ in 0..3 {
            let actual = candid::encode_one(&local).unwrap();
            assert_eq!(actual, expected);
            assert_eq!(
                candid::decode_one::<selected::Record>(&expected).unwrap(),
                local
            );
            assert_eq!(
                upstream_candid::decode_one::<published::Record>(&actual).unwrap(),
                upstream
            );
        }
    }
}

#[test]
fn cached_headers_keep_per_message_values_and_owned_lifetimes() {
    let first = candid::encode_one(selected::value(7)).unwrap();
    let decoded: selected::Record = candid::decode_one(&first).unwrap();
    drop(first);
    for seed in 8..24 {
        let bytes = upstream_candid::encode_one(published::value(seed)).unwrap();
        let actual: selected::Record = candid::decode_one(&bytes).unwrap();
        assert_eq!(actual, selected::value(seed));
    }
    assert_eq!(decoded, selected::value(7));
}

#[test]
fn cache_hits_do_not_bypass_stricter_limits_or_input_validation() {
    let bytes = candid::encode_one(selected::value(7)).unwrap();
    candid::decode_one::<selected::Record>(&bytes).unwrap();
    let mut upstream = upstream_candid::DecoderConfig::new();
    let mut local = DecoderConfig::new();
    upstream.set_max_type_len(0);
    local.set_max_type_len(0);
    assert!(
        upstream_candid::utils::decode_one_with_config::<published::Record>(&bytes, &upstream)
            .is_err()
    );
    assert!(candid::utils::decode_one_with_config::<selected::Record>(&bytes, &local).is_err());
    upstream = upstream_candid::DecoderConfig::new();
    local = DecoderConfig::new();
    upstream.set_max_header_len(5);
    local.set_max_header_len(5);
    assert!(
        upstream_candid::utils::decode_one_with_config::<published::Record>(&bytes, &upstream)
            .is_err()
    );
    assert!(candid::utils::decode_one_with_config::<selected::Record>(&bytes, &local).is_err());
    upstream = upstream_candid::DecoderConfig::new();
    local = DecoderConfig::new();
    upstream.set_decoding_quota(1);
    local.set_decoding_quota(1);
    assert!(
        upstream_candid::utils::decode_one_with_config::<published::Record>(&bytes, &upstream)
            .is_err()
    );
    assert!(candid::utils::decode_one_with_config::<selected::Record>(&bytes, &local).is_err());
    let mut trailing = bytes.clone();
    trailing.push(0);
    for invalid in [
        &bytes[..bytes.len() - 1],
        trailing.as_slice(),
        b"DIDL\xff".as_slice(),
    ] {
        assert!(upstream_candid::decode_one::<published::Record>(invalid).is_err());
        assert!(candid::decode_one::<selected::Record>(invalid).is_err());
    }
    assert_eq!(
        candid::decode_one::<selected::Record>(&bytes).unwrap(),
        selected::value(7)
    );
}

#[test]
fn alternating_schema_and_optional_subtyping_remain_valid() {
    #[derive(CandidType, Deserialize, Debug, PartialEq)]
    struct Reader {
        value: u64,
        added: Option<String>,
    }
    #[derive(upstream_candid::CandidType)]
    #[candid_path("upstream_candid")]
    struct Writer {
        ignored: Vec<u8>,
        value: u64,
    }
    for value in 0..12 {
        let record = upstream_candid::encode_one(Writer {
            value,
            ignored: vec![0x72; 128],
        })
        .unwrap();
        let text = upstream_candid::encode_one(format!("{value}")).unwrap();
        assert_eq!(
            candid::decode_one::<Reader>(&record).unwrap(),
            Reader { value, added: None }
        );
        assert_eq!(
            candid::decode_one::<String>(&text).unwrap(),
            value.to_string()
        );
    }
}

#[test]
fn nested_user_deserialization_does_not_hold_a_cache_borrow() {
    #[derive(CandidType, Debug, PartialEq)]
    struct Nested(u64);
    impl<'de> serde::Deserialize<'de> for Nested {
        fn deserialize<D: serde::Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
            let value = u64::deserialize(input)?;
            let bytes = candid::encode_one("nested header").map_err(serde::de::Error::custom)?;
            assert_eq!(
                candid::decode_one::<String>(&bytes).unwrap(),
                "nested header"
            );
            Ok(Self(value))
        }
    }
    let bytes = candid::encode_one(42u64).unwrap();
    for _ in 0..3 {
        assert_eq!(candid::decode_one::<Nested>(&bytes).unwrap(), Nested(42));
    }
}

#[test]
fn independently_reachable_cold_caches_register_before_lifecycle_inspection() {
    let paths: [fn(); 4] = [
        || {
            candid::encode_args(()).unwrap();
        },
        || {
            candid::de::IDLDeserialize::new(b"DIDL\0\0")
                .unwrap()
                .done()
                .unwrap();
        },
        || {
            candid::types::TypeId::of::<selected::Record>().to_string();
        },
        || {
            selected::Record::ty();
        },
    ];
    for first_use in paths {
        std::thread::spawn(move || {
            first_use();
            cdk_rsx_executor::lifecycle::clear_providers();
            assert!(candid::lifecycle::caches_are_empty());
        })
        .join()
        .unwrap();
    }
}

#[test]
fn reset_boundaries_preserve_public_bytes_and_strict_cache_hit_limits() {
    let expected = upstream_candid::encode_one(published::value(17)).unwrap();
    for _ in 0..3 {
        candid::lifecycle::reset_caches();
        assert_eq!(candid::encode_one(selected::value(17)).unwrap(), expected);
        assert_eq!(
            candid::decode_one::<selected::Record>(&expected).unwrap(),
            selected::value(17)
        );
        let mut strict = DecoderConfig::new();
        strict.set_max_header_len(5);
        assert!(
            candid::utils::decode_one_with_config::<selected::Record>(&expected, &strict).is_err()
        );
    }
    candid::lifecycle::reset_caches();
}

#[test]
fn arrays_must_consume_the_whole_vector() {
    fn check<T: CandidType + for<'de> Deserialize<'de>>(bytes: &[u8]) {
        let mut args = candid::de::IDLDeserialize::new(bytes).unwrap();
        assert!(
            args.get_value::<T>().is_err(),
            "array accepted a partial vector"
        );
    }
    check::<[u8; 1]>(&candid::encode_args((vec![3u8, 4], 5u8)).unwrap());
    check::<[String; 1]>(&candid::encode_args((vec!["a", "b"], 5u8)).unwrap());
    let bytes = candid::encode_args((vec![3u8], 5u8)).unwrap();
    assert_eq!(
        candid::decode_args::<([u8; 1], u8)>(&bytes).unwrap(),
        ([3], 5)
    );
}

#[test]
fn extra_tuple_fields_are_skipped_before_following_arguments() {
    let bytes = candid::encode_args(((1u8, 2u8, 3u8), 4u8)).unwrap();
    type Short = ((u8, u8), u8);
    assert_eq!(candid::decode_args::<Short>(&bytes).unwrap(), ((1, 2), 4));
    let mut strict = DecoderConfig::new();
    strict.set_skipping_quota(0);
    assert!(candid::utils::decode_args_with_config::<Short>(&bytes, &strict).is_err());
}

#[test]
fn fixed_bytes_require_a_candid_blob() {
    type Pair = serde_bytes::ByteArray<2>;
    assert!(candid::decode_one::<Pair>(&candid::encode_one("ab").unwrap()).is_err());
    let bytes = candid::encode_one(b"ab".to_vec()).unwrap();
    assert_eq!(
        candid::decode_one::<Pair>(&bytes).unwrap(),
        Pair::new(*b"ab")
    );
}
#[test]
fn candid_alias_can_match_a_distinct_serialized_name() {
    #[derive(CandidType, Deserialize)]
    struct Account {
        #[serde(rename(serialize = "out", deserialize = "in"), alias = "out")]
        balance: Option<u8>,
    }
    let bytes = candid::encode_one(Account { balance: Some(5) }).unwrap();
    assert_eq!(
        candid::decode_one::<Account>(&bytes).unwrap().balance,
        Some(5)
    );
}
