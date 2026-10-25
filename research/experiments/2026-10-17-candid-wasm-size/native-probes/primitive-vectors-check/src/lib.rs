#![cfg(test)]

use candid::{CandidType, Deserialize};

#[cfg(test)]
mod tests {
    use super::*;
    use serde::de::DeserializeOwned;

    fn measured<T: CandidType + DeserializeOwned>(bytes: &[u8]) -> (candid::Result<T>, usize) {
        let mut config = candid::DecoderConfig::new();
        config
            .set_decoding_quota(1_000_000)
            .set_skipping_quota(100_000)
            .set_full_error_message(false);
        let mut decoder = candid::de::IDLDeserialize::new_with_config(bytes, &config).unwrap();
        let result = decoder
            .get_value::<T>()
            .and_then(|v| decoder.done().map(|()| v));
        let cost = decoder.get_config().compute_cost(&config);
        (result, cost.decoding_quota.unwrap())
    }

    fn roundtrip<T: CandidType + DeserializeOwned + std::fmt::Debug + PartialEq>(
        value: Vec<T>,
        name: &str,
    ) {
        let bytes = candid::encode_one(&value).unwrap();
        let (decoded, quota) = measured::<Vec<T>>(&bytes);
        assert_eq!(decoded.unwrap(), value);
        println!("{name}: quota={quota}");
        for len in 0..bytes.len() {
            assert!(
                candid::decode_one::<Vec<T>>(&bytes[..len]).is_err(),
                "accepted prefix {len}"
            );
        }
    }

    #[test]
    fn all_primitive_vectors() {
        roundtrip(vec![false, true, false], "bool");
        roundtrip(vec![0u8, 1, u8::MAX], "u8");
        roundtrip(vec![i8::MIN, 0, i8::MAX], "i8");
        roundtrip(vec![0u16, 1, u16::MAX], "u16");
        roundtrip(vec![i16::MIN, 0, i16::MAX], "i16");
        roundtrip(vec![0u32, 1, u32::MAX], "u32");
        roundtrip(vec![i32::MIN, 0, i32::MAX], "i32");
        roundtrip(vec![0u64, 1, u64::MAX], "u64");
        roundtrip(vec![i64::MIN, 0, i64::MAX], "i64");
        roundtrip(vec![f32::NEG_INFINITY, -0.0, f32::INFINITY], "f32");
        roundtrip(vec![f64::NEG_INFINITY, -0.0, f64::INFINITY], "f64");
        roundtrip(Vec::<u64>::new(), "empty_u64");
    }

    #[derive(Debug, PartialEq, CandidType, Deserialize)]
    struct Inner(u64);
    #[derive(Debug, PartialEq, CandidType, Deserialize)]
    struct Outer(Inner);

    #[test]
    fn nested_newtypes_and_bool_error() {
        roundtrip(vec![Outer(Inner(0)), Outer(Inner(u64::MAX))], "newtype");
        let mut bytes = candid::encode_one(vec![true, false, true]).unwrap();
        *bytes.last_mut().unwrap() = 2;
        let (result, quota) = measured::<Vec<bool>>(&bytes);
        assert!(format!("{:?}", result.unwrap_err()).contains("Expect 00 or 01"));
        println!("bad_bool: quota={quota}");
    }

    #[derive(Debug, PartialEq, CandidType)]
    struct Prefix<const FAIL: bool>(Vec<u32>);
    impl<'de, const FAIL: bool> Deserialize<'de> for Prefix<FAIL> {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            struct Visitor<const FAIL: bool>;
            impl<'de, const FAIL: bool> serde::de::Visitor<'de> for Visitor<FAIL> {
                type Value = Prefix<FAIL>;
                fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    f.write_str("u32 vector")
                }
                fn visit_seq<A: serde::de::SeqAccess<'de>>(
                    self,
                    mut seq: A,
                ) -> Result<Self::Value, A::Error> {
                    let first = seq.next_element::<u32>()?.unwrap();
                    if FAIL {
                        Err(serde::de::Error::custom("prefix rejected"))
                    } else {
                        Ok(Prefix(vec![first]))
                    }
                }
            }
            deserializer.deserialize_seq(Visitor::<FAIL>)
        }
    }

    #[test]
    fn partial_consumption_on_success_and_error() {
        let bytes = candid::encode_one(vec![10u32, 20, 30]).unwrap();
        let mut decoder = candid::de::IDLDeserialize::new(&bytes).unwrap();
        assert_eq!(
            decoder.get_value::<Prefix<false>>().unwrap(),
            Prefix(vec![10])
        );
        assert!(decoder.done().is_err());
        let mut decoder = candid::de::IDLDeserialize::new(&bytes).unwrap();
        assert!(
            format!("{:?}", decoder.get_value::<Prefix<true>>().unwrap_err())
                .contains("prefix rejected")
        );
        assert!(decoder.done().is_err());
    }

    #[test]
    fn nan_payload_bits_and_quota_failure() {
        let values = vec![
            f64::from_bits(0x7ff8000000012345),
            f64::from_bits(0xfff0000000000001),
            -0.0,
        ];
        let bytes = candid::encode_one(&values).unwrap();
        let decoded: Vec<f64> = candid::decode_one(&bytes).unwrap();
        assert_eq!(
            decoded.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
            values.iter().map(|x| x.to_bits()).collect::<Vec<_>>()
        );
        let bytes = candid::encode_one(vec![3u8; 100]).unwrap();
        let mut config = candid::DecoderConfig::new();
        config.set_decoding_quota(100);
        let mut decoder = candid::de::IDLDeserialize::new_with_config(&bytes, &config).unwrap();
        assert!(decoder.get_value::<Vec<u8>>().is_err());
        println!(
            "quota_failure: {}",
            decoder
                .get_config()
                .compute_cost(&config)
                .decoding_quota
                .unwrap()
        );
    }
}

#[cfg(test)]
mod element_contract {
    use super::*;
    #[derive(Debug, CandidType)]
    struct IgnoreBool(bool);
    impl<'de> Deserialize<'de> for IgnoreBool {
        fn deserialize<D: serde::Deserializer<'de>>(_deserializer: D) -> Result<Self, D::Error> {
            Ok(Self(false))
        }
    }
    #[test]
    fn ignoring_seed_still_validates_bool_and_advances_before_error() {
        let mut bytes = candid::encode_args((vec![true, false], 37u8)).unwrap();
        let invalid = bytes.len() - 2;
        bytes[invalid] = 2;
        let mut decoder = candid::de::IDLDeserialize::new(&bytes).unwrap();
        let error = decoder.get_value::<Vec<IgnoreBool>>().unwrap_err();
        assert!(format!("{error:?}").contains("Expect 00 or 01"));
        assert_eq!(decoder.get_value::<u8>().unwrap(), 37);
        decoder.done().unwrap();
    }
    #[derive(Debug, PartialEq, CandidType)]
    struct WideFromByte(u8);
    impl<'de> Deserialize<'de> for WideFromByte {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            u64::deserialize(deserializer).map(|n| Self(n as u8))
        }
    }
    #[test]
    fn requested_scalar_width_does_not_reject_serde_numeric_conversion() {
        let bytes = candid::encode_one(vec![0u8, 255]).unwrap();
        let decoded: Vec<WideFromByte> = candid::decode_one(&bytes).unwrap();
        assert_eq!(decoded, vec![WideFromByte(0), WideFromByte(255)]);
    }
}

#[cfg(test)]
mod fallback_contract {
    use super::*;
    use serde::de::{IntoDeserializer, Visitor};
    use std::marker::PhantomData;
    #[derive(Debug, PartialEq, CandidType)]
    struct Any<T>(T);
    impl<'de, T: Deserialize<'de>> Deserialize<'de> for Any<T> {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            struct AnyVisitor<T>(PhantomData<T>);
            macro_rules! visit {
                ($method:ident, $ty:ty) => {
                    fn $method<E: serde::de::Error>(self, value: $ty) -> Result<Self::Value, E> {
                        T::deserialize(value.into_deserializer()).map(Any)
                    }
                };
            }
            impl<'de, T: Deserialize<'de>> Visitor<'de> for AnyVisitor<T> {
                type Value = Any<T>;
                fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    f.write_str("primitive")
                }
                visit!(visit_bool, bool);
                visit!(visit_u8, u8);
                visit!(visit_i8, i8);
                visit!(visit_u16, u16);
                visit!(visit_i16, i16);
                visit!(visit_u32, u32);
                visit!(visit_i32, i32);
                visit!(visit_u64, u64);
                visit!(visit_i64, i64);
                visit!(visit_f32, f32);
                visit!(visit_f64, f64);
            }
            assert!(!deserializer.is_human_readable());
            deserializer.deserialize_any(AnyVisitor(PhantomData))
        }
    }
    fn check<T: CandidType + serde::de::DeserializeOwned + std::fmt::Debug + PartialEq>(value: T) {
        let bytes = candid::encode_one(vec![Any(value)]).unwrap();
        let a: Vec<Any<T>> = candid::decode_one(&bytes).unwrap();
        assert_eq!(candid::encode_one(&a).unwrap(), bytes);
    }
    #[test]
    fn fallback_reader_preserves_all_wire_scalar_visits() {
        check(true);
        check(u8::MAX);
        check(i8::MIN);
        check(u16::MAX);
        check(i16::MIN);
        check(u32::MAX);
        check(i32::MIN);
        check(u64::MAX);
        check(i64::MIN);
        check(f32::NEG_INFINITY);
        check(f64::INFINITY);
        let bits = [
            0x7ff8000000012345u64,
            0xfff0000000000001,
            (-0.0f64).to_bits(),
        ];
        let values = bits
            .into_iter()
            .map(|n| Any(f64::from_bits(n)))
            .collect::<Vec<_>>();
        let encoded = candid::encode_one(&values).unwrap();
        let decoded: Vec<Any<f64>> = candid::decode_one(&encoded).unwrap();
        assert_eq!(
            decoded.iter().map(|v| v.0.to_bits()).collect::<Vec<_>>(),
            bits
        );
    }
}
