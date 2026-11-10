#![cfg(not(target_family = "wasm"))]

use cdk_rsx::serde::{Deserialize, Serialize, de::DeserializeOwned};
use cdk_rsx::wire::{DEFAULT_LIMITS, Registry, WireType, decode, encode};
use core::fmt::Debug;

fn same<T, U>(derived: T, handwritten: U)
where
    T: Serialize + DeserializeOwned + WireType + Debug + PartialEq,
    U: Serialize + DeserializeOwned + WireType + Debug + PartialEq,
{
    let derived_bytes = encode(&derived, DEFAULT_LIMITS).unwrap();
    let handwritten_bytes = encode(&handwritten, DEFAULT_LIMITS).unwrap();
    assert_eq!(derived_bytes, handwritten_bytes);
    assert_eq!(
        decode::<T>(&handwritten_bytes, DEFAULT_LIMITS).unwrap(),
        derived
    );
    assert_eq!(
        decode::<U>(&derived_bytes, DEFAULT_LIMITS).unwrap(),
        handwritten
    );

    let mut derived_registry = Registry::default();
    let mut handwritten_registry = Registry::default();
    assert_eq!(
        T::wire_type(&mut derived_registry),
        U::wire_type(&mut handwritten_registry)
    );
    assert_eq!(derived_registry.types, handwritten_registry.types);
}

#[cdk_rsx::dto]
#[derive(Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
struct Request {
    account_id: u64,
    #[serde(rename = "payload")]
    #[serde(with = "cdk_rsx::wire::bytes")]
    bytes: Vec<u8>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize, cdk_rsx::WireType)]
#[serde(crate = "cdk_rsx::serde", rename_all = "camelCase")]
struct ManualRequest {
    account_id: u64,
    #[serde(rename = "payload")]
    #[serde(with = "cdk_rsx::wire::bytes")]
    bytes: Vec<u8>,
}

#[test]
fn dto_preserves_named_fields_renames_bytes_and_existing_derives() {
    same(
        Request {
            account_id: 300,
            bytes: vec![0, 128, 255],
        },
        ManualRequest {
            account_id: 300,
            bytes: vec![0, 128, 255],
        },
    );
}

#[cdk_rsx::dto]
#[derive(Debug, PartialEq)]
enum Choice {
    Empty,
    Count(u64),
    #[serde(rename = "value")]
    Pair {
        left: u64,
        right: bool,
    },
}

#[derive(Debug, PartialEq, Serialize, Deserialize, cdk_rsx::WireType)]
#[serde(crate = "cdk_rsx::serde")]
enum ManualChoice {
    Empty,
    Count(u64),
    #[serde(rename = "value")]
    Pair {
        left: u64,
        right: bool,
    },
}

#[test]
fn dto_preserves_every_enum_representation() {
    same(Choice::Empty, ManualChoice::Empty);
    same(Choice::Count(300), ManualChoice::Count(300));
    same(
        Choice::Pair {
            left: 300,
            right: true,
        },
        ManualChoice::Pair {
            left: 300,
            right: true,
        },
    );
}

use cdk_rsx::serde as serde_alias;

#[cdk_rsx::dto]
#[derive(Debug, PartialEq)]
#[serde(crate = "serde_alias")]
struct Generic<T> {
    values: Vec<T>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize, cdk_rsx::WireType)]
#[serde(crate = "serde_alias")]
struct ManualGeneric<T> {
    values: Vec<T>,
}

#[test]
fn dto_preserves_generic_bounds_and_explicit_serde_crate() {
    same(
        Generic {
            values: vec![Choice::Count(300), Choice::Empty],
        },
        ManualGeneric {
            values: vec![ManualChoice::Count(300), ManualChoice::Empty],
        },
    );
}

#[cdk_rsx::dto]
#[derive(Debug, PartialEq)]
struct Pair(u64, bool);

#[derive(Debug, PartialEq, Serialize, Deserialize, cdk_rsx::WireType)]
#[serde(crate = "cdk_rsx::serde")]
struct ManualPair(u64, bool);

#[cdk_rsx::dto]
#[derive(Debug, PartialEq)]
struct Empty;

#[derive(Debug, PartialEq, Serialize, Deserialize, cdk_rsx::WireType)]
#[serde(crate = "cdk_rsx::serde")]
struct ManualEmpty;

#[test]
fn dto_preserves_tuple_and_unit_structs() {
    same(Pair(300, true), ManualPair(300, true));
    same(Empty, ManualEmpty);
}
