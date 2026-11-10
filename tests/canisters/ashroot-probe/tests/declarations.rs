//! Portable records preserve ordinary message-field attributes.
#![feature(rustc_attrs)]
#![allow(internal_features)]
use cdk_rsx::wire::{DEFAULT_LIMITS, Registry, WireType, decode, encode};

cdk_rsx_ashroot::record! {
    #[cdk_rsx::dto]
    pub struct Record {
        /// Message names can differ from private stored field names.
        #[serde(rename = "displayScore")]
        pub score: u64,
    }
}
#[cdk_rsx::dto]
#[derive(Debug, PartialEq)]
struct Manual {
    #[serde(rename = "displayScore")]
    score: u64,
}
#[test]
fn portable_record_forwards_serde_attributes() {
    let actual = Record { score: 300 };
    let expected = Manual { score: 300 };
    let wire = encode(&actual, DEFAULT_LIMITS).unwrap();
    assert_eq!(wire, encode(&expected, DEFAULT_LIMITS).unwrap());
    assert_eq!(decode::<Record>(&wire, DEFAULT_LIMITS).unwrap(), actual);
    let mut a = Registry::default();
    let mut b = Registry::default();
    assert_eq!(Record::wire_type(&mut a), Manual::wire_type(&mut b));
    assert_eq!(a.types, b.types);
}

#[cfg(feature = "mixed")]
#[test]
fn portable_record_preserves_hylix_encoding() {
    // The row's Hylix codec remains fixed little-endian, independent of Wire.
    use cdk_rsx_engine_hylix::Codec;
    let actual = Record { score: 300 };
    let mut stable = vec![0; Record::SIZE];
    actual.encode(&mut stable);
    assert_eq!(stable, 300u64.to_le_bytes());
}
