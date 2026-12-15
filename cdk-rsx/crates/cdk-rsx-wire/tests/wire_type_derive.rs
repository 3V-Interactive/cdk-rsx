use cdk_rsx_wire::{DEFAULT_LIMITS, Registry, WireType, decode, encode};
use serde::{Deserialize, Serialize};
use std::marker::PhantomData;

#[derive(Serialize, Deserialize, WireType)]
struct Id<T, U> {
    values: Vec<T>,
    #[serde(skip)]
    marker: PhantomData<U>,
}

#[test]
fn metadata_only_requires_serialized_type_parameters() {
    struct Marker;
    let mut registry = Registry::default();
    let node = Id::<u64, Marker>::wire_type(&mut registry);
    let fields = &registry.types[node["name"].as_str().unwrap()]["fields"];
    assert_eq!(fields.as_array().unwrap().len(), 1);
    assert_eq!(fields[0]["name"], "values");
}

#[derive(Debug, PartialEq, Serialize, Deserialize, WireType)]
enum Item {
    #[serde(with = "serde_bytes")]
    Variant([u8; 2]),
    Field(#[serde(with = "cdk_rsx_wire::bytes")] [u8; 2]),
    #[wire(bytes)]
    #[serde(with = "cdk_rsx_wire::bytes")]
    Explicit([u8; 2]),
}

#[test]
fn variant_and_field_adapters_describe_the_same_length_prefixed_bytes() {
    let mut registry = Registry::default();
    let node = Item::wire_type(&mut registry);
    let variants = &registry.types[node["name"].as_str().unwrap()]["variants"];
    for (index, item) in [
        Item::Variant([1, 8]),
        Item::Field([1, 8]),
        Item::Explicit([1, 8]),
    ]
    .into_iter()
    .enumerate()
    {
        let payload = &variants[index]["value"]["item"];
        assert_eq!(payload["k"], "bytes");
        assert_eq!(payload["min"], 2);
        assert_eq!(payload["max"], 2);
        let bytes = encode(&item, DEFAULT_LIMITS).unwrap();
        assert_eq!(bytes, [index as u8, 2, 1, 8, 0]);
        assert_eq!(decode::<Item>(&bytes, DEFAULT_LIMITS).unwrap(), item);
    }
}
