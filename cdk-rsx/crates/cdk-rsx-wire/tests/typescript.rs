use cdk_rsx_wire::typescript::{self, GenerationError};
use serde_json::json;
use std::{cell::Cell, collections::BTreeMap};

#[test]
fn method_bindings_keep_sdk_domains_and_have_no_frame_identity() {
    let types = BTreeMap::from([("Amount".into(), json!({"k":"nat","check":"positive"}))]);
    let methods = [json!({"name":"pay","mode":"update",
        "request":{"k":"extension-tuple","items":[{"k":"principal"},{"k":"ref","name":"Amount"}],"extensions":[]},
        "response":{"k":"extension-tuple","items":[{"k":"result","ok":{"k":"int"},"err":{"k":"text"}}],"extensions":[]},
        "requestBytes":128,"responseBytes":128,"requestNodes":64,"responseNodes":64,
        "requestDepth":16,"responseDepth":16})];
    let called = Cell::new(false);
    let output = typescript::generate_method_registry(
        &types,
        &methods,
        "./wire-runtime.mjs",
        &BTreeMap::new(),
        |_| called.set(true),
    )
    .unwrap();
    assert!(called.get());
    assert!(output.contains("createMethodCodec"));
    assert!(output.contains("export type Amount = bigint"));
    assert!(output.contains("readonly [globalThis.Uint8Array, Amount]"));
    assert!(output.contains("readonly ok: bigint"));
    assert!(output.contains("positive"));
    assert!(!output.contains("\"id\""));
}

#[cfg(feature = "api-manifest")]
#[test]
fn manifests_preserve_sdk_domains_and_mounting_without_exporting_framed_ids() {
    let types = BTreeMap::from([("Amount".into(), json!({"k":"nat","check":"positive"}))]);
    let method = json!({"name":"pay","mode":"update",
        "request":{"k":"extension-tuple","items":[{"k":"principal"},{"k":"ref","name":"Amount"}],"extensions":[]},
        "response":{"k":"extension-tuple","items":[{"k":"int"}],"extensions":[]},
        "requestBytes":128,"responseBytes":256,"requestNodes":64,"responseNodes":128,
        "requestDepth":16,"responseDepth":24,"requestAllocation":4096,"responseAllocation":8192});
    let original = typescript::api_manifests(&types, std::slice::from_ref(&method)).unwrap();
    let pay = &original["pay"];
    assert_eq!(pay["mode"], "update");
    assert_eq!(pay["request"]["payload_limits"]["bytes"], 128);
    assert_eq!(pay["response"]["payload_limits"]["nodes"], 128);
    assert_eq!(pay["response"]["allocation_limit"], 8192);
    assert_eq!(pay["request"]["sdk_schema"]["items"][0]["k"], "principal");
    assert_eq!(pay["schemas"]["Amount"]["k"], "bytes");
    assert!(pay.get("id").is_none());

    let mut additional = method.clone();
    additional["name"] = json!("balance");
    let expanded = typescript::api_manifests(&types, &[additional, method]).unwrap();
    assert_eq!(expanded["pay"], *pay);
}

#[test]
fn evolving_bindings_render_nested_extensions_and_the_logical_reply() {
    let methods = [json!({"name":"pay","mode":"update",
        "request":{"k":"extension-tuple","items":[{"k":"extension-record","fields":[
            {"name":"owner","value":{"k":"principal"}}],"extensions":[
            {"id":7,"name":"amount","value":{"k":"nat"},"required":false}]}],"extensions":[]},
        "response":{"k":"extension-tuple","items":[{"k":"int"}],"extensions":[]},
        "requestBytes":128,"responseBytes":128,"requestNodes":64,"responseNodes":64,
        "requestDepth":16,"responseDepth":16})];
    let output = typescript::generate_method_registry(
        &BTreeMap::new(),
        &methods,
        "./wire-runtime.mjs",
        &BTreeMap::new(),
        |_| {},
    )
    .unwrap();
    assert!(output.contains("readonly \"owner\": globalThis.Uint8Array"));
    assert!(output.contains("readonly \"amount\": null | { readonly some: bigint }"));
    assert!(output.contains("encodeResponse: (value: bigint)"));
}

#[test]
fn standalone_payloads_use_the_published_payload_shape() {
    let payloads = [
        json!({"name":"Snapshot","schema":{"k":"tuple","items":[{"k":"nat"},{"k":"bytes"}]},
        "bytes":128,"nodes":64,"depth":16}),
    ];
    let output = typescript::generate_payload_registry(
        &BTreeMap::new(),
        &payloads,
        "./wire-runtime.mjs",
        &BTreeMap::new(),
        |_| {},
    )
    .unwrap();
    assert!(output.contains("createPayloadCodec"));
    assert!(output.contains("encode: (value: readonly [bigint, globalThis.Uint8Array])"));
    assert!(!output.contains("encodeRequest"));
    assert!(!output.contains("methodName"));
}

#[test]
fn standalone_payloads_require_a_byte_for_the_sparse_root() {
    for bytes in [0, 1] {
        let payload = json!({"name":"Empty","schema":{"k":"unit"},
            "bytes":bytes,"nodes":8,"depth":4});
        let result = typescript::generate_payload_registry(
            &BTreeMap::new(),
            &[payload],
            "./wire-runtime.mjs",
            &BTreeMap::new(),
            |_| {},
        );
        if bytes == 0 {
            assert_eq!(result, Err(GenerationError::Schema));
        } else {
            assert!(result.is_ok());
        }
    }
}

#[test]
fn recursive_domains_validate_without_expanding_aliases() {
    let types = BTreeMap::from([(
        "Tree".into(),
        json!({"k":"record","fields":[
        {"name":"amount","value":{"k":"int"}},
        {"name":"children","value":{"k":"list","item":{"k":"ref","name":"Tree"}}}]}),
    )]);
    typescript::validate_payload_schema(&types, &json!({"k":"ref","name":"Tree"})).unwrap();
    let aliases = BTreeMap::from([("Loop".into(), json!({"k":"ref","name":"Loop"}))]);
    assert_eq!(
        typescript::validate_payload_schema(&aliases, &json!({"k":"ref","name":"Loop"})),
        Err(GenerationError::Schema)
    );
    assert_eq!(
        typescript::validate_payload_schema(&types, &json!({"k":"ref","name":"Missing"})),
        Err(GenerationError::Schema)
    );
}

#[test]
fn identifiers_modes_and_domains_remain_checked() {
    let payload = json!({"name":"class","schema":{"k":"nat"},"bytes":128,"nodes":16,"depth":8});
    assert!(
        typescript::generate_payload_registry(
            &BTreeMap::new(),
            &[payload],
            "./runtime.mjs",
            &BTreeMap::new(),
            |_| {}
        )
        .is_err()
    );
    assert!(
        typescript::validate_payload_schema(&BTreeMap::new(), &json!({"k":"unknown"})).is_err()
    );
    assert!(
        typescript::validate_payload_schema(&BTreeMap::new(), &json!({"k":"nat","check":false}))
            .is_err()
    );
    let mut node = json!({"k":"nat"});
    for _ in 0..70 {
        node = json!({"k":"option","item":node});
    }
    assert_eq!(
        typescript::validate_payload_schema(&BTreeMap::new(), &node),
        Err(GenerationError::Complexity)
    );
}

#[test]
fn json_bindings_preserve_own_property_aliases_and_cannot_shadow_the_parser() {
    let types = BTreeMap::from([("__proto__".into(), json!({"k":"principal"}))]);
    let output = typescript::generate_payload_registry(
        &types,
        &[
            json!({"name":"JSON","schema":{"k":"ref","name":"__proto__"},
            "bytes":128,"nodes":16,"depth":8}),
        ],
        "./runtime.mjs",
        &BTreeMap::new(),
        |_| {},
    )
    .unwrap();
    assert!(output.contains("const $types = globalThis.JSON.parse("));
    assert!(output.contains("export const JSON = "));
    let method = |name| {
        typescript::generate_method_registry(
            &types,
            &[json!({"name":name,"mode":"query",
            "request":{"k":"extension-tuple","items":[],"extensions":[]},
            "response":{"k":"extension-tuple","items":[{"k":"u","bits":8}],"extensions":[]},
            "requestBytes":1,"responseBytes":2,"requestNodes":8,"responseNodes":8,
            "requestDepth":4,"responseDepth":4})],
            "./runtime.mjs",
            &BTreeMap::new(),
            |_| {},
        )
    };
    assert_eq!(method("globalThis"), Err(GenerationError::Schema));
    let method = method("JSON").unwrap();
    assert!(method.contains("const $types = globalThis.JSON.parse("));
    assert!(method.contains("export const JSON = "));
}

#[test]
fn plain_rust_floats_use_the_full_domain_and_one_little_endian_word() {
    use cdk_rsx_wire::{DEFAULT_LIMITS, Registry, WireType, encode};

    let mut registry = Registry::default();
    for (schema, bits) in [
        (f32::wire_type(&mut registry), 32),
        (f64::wire_type(&mut registry), 64),
    ] {
        assert_eq!(
            schema,
            json!({"k":"float","bits":bits,"allowNonFinite":true})
        );
        typescript::validate_payload_schema(&registry.types, &schema).unwrap();
    }
    // The generated runtime test reads these bytes, including NaNs with payloads.
    for (value, word) in [
        (f32::INFINITY, [0, 0, 128, 127]),
        (f32::from_bits(0x7f80_0001), [1, 0, 128, 127]),
    ] {
        assert_eq!(
            encode(&value, DEFAULT_LIMITS).unwrap(),
            [&word[..], &[0]].concat()
        );
    }
    for (value, word) in [
        (f64::INFINITY, [0, 0, 0, 0, 0, 0, 240, 127]),
        (
            f64::from_bits(0x7ff0_0000_0000_0001),
            [1, 0, 0, 0, 0, 0, 240, 127],
        ),
    ] {
        assert_eq!(
            encode(&value, DEFAULT_LIMITS).unwrap(),
            [&word[..], &[0]].concat()
        );
    }
    for schema in [
        json!({"k":"i","bits":32,"allowNonFinite":true}),
        json!({"k":"float","bits":32,"allowNonFinite":1}),
        json!({"k":"float","bits":32,"allowNonFinite":true,"min":0}),
        json!({"k":"float","bits":32,"allowNonFinite":true,"max":1}),
    ] {
        assert_eq!(
            typescript::validate_payload_schema(&registry.types, &schema),
            Err(GenerationError::Schema)
        );
    }
    assert!(typescript::RUNTIME.contains("from './wire-codec.mjs'"));
    assert!(typescript::UPSTREAM_RUNTIME.contains("export function createPayloadCodec"));
    assert_eq!(typescript::UPSTREAM_RUNTIME, ic_wire::typescript::RUNTIME);
    assert!(!typescript::UPSTREAM_RUNTIME.contains("allowNonFinite"));
    assert!(typescript::codec_runtime().contains("allowNonFinite"));
}
