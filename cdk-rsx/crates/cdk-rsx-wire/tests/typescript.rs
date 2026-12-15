use cdk_rsx_wire::typescript::{self, GenerationError};
use serde_json::json;
use std::{cell::Cell, collections::BTreeMap};

#[test]
fn method_bindings_keep_sdk_domains_and_have_no_frame_identity() {
    let types = BTreeMap::from([("Amount".into(), json!({"k":"nat","check":"positive"}))]);
    let methods = [json!({"name":"pay","mode":"update",
        "request":{"k":"extension-tuple","items":[{"k":"principal"},{"k":"ref","name":"Amount"}],"extensions":[]},
        "response":{"k":"extension-tuple","items":[{"k":"result","ok":{"k":"int"},"err":{"k":"text"}}],"extensions":[]},
        "requestBytes":128,"responseBytes":128})];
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
        "requestBytes":128,"responseBytes":256});
    let original = typescript::api_manifests(&types, std::slice::from_ref(&method)).unwrap();
    let pay = &original["pay"];
    assert_eq!(pay["mode"], "update");
    assert_eq!(pay["request"]["payload_limits"]["bytes"], 128);
    assert_eq!(pay["response"]["payload_limits"]["bytes"], 256);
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
        "requestBytes":128,"responseBytes":128})];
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
        "bytes":128}),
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
        let payload = json!({"name":"Empty","schema":{"k":"unit"},"bytes":bytes});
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
    let payload = json!({"name":"class","schema":{"k":"nat"},"bytes":128});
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
fn own_property_aliases_and_runtime_sources_use_the_upstream_boundary() {
    let types = BTreeMap::from([("__proto__".into(), json!({"k":"principal"}))]);
    let output = typescript::generate_payload_registry(
        &types,
        &[],
        "./runtime.mjs",
        &BTreeMap::new(),
        |_| {},
    )
    .unwrap();
    assert!(output.contains("const $types = JSON.parse("));
    assert!(typescript::RUNTIME.contains("from './wire-codec.mjs'"));
    assert!(typescript::UPSTREAM_RUNTIME.contains("export function createPayloadCodec"));
}

#[test]
fn validate_method_name_reports_reserved_and_invalid_identifiers() {
    assert!(typescript::validate_method_name("get_items").is_ok());
    assert!(typescript::validate_method_name("remove_item").is_ok());

    let reserved = typescript::validate_method_name("delete").unwrap_err();
    assert!(reserved.contains("delete"));
    assert!(reserved.contains("reserved JavaScript/TypeScript identifier"));

    let global = typescript::validate_method_name("globalThis").unwrap_err();
    assert!(global.contains("globalThis"));
    assert!(global.contains("reserved"));

    let invalid = typescript::validate_method_name("bad-name").unwrap_err();
    assert!(invalid.contains("bad-name"));
    assert!(invalid.contains("not a valid JavaScript/TypeScript identifier"));
}

#[test]
fn sdk_runtime_avoids_non_erasable_parameter_properties() {
    assert!(!typescript::RUNTIME.contains("constructor(public "));
    assert!(!typescript::RUNTIME.contains("constructor(readonly "));
    assert!(!typescript::RUNTIME.contains("constructor(private "));
    assert!(!typescript::RUNTIME.contains("constructor(protected "));
}

#[test]
fn bounded_word_list_generates_a_typed_array_with_the_declared_maximum() {
    use cdk_rsx_wire::{Packed, Registry, WireType};
    let mut registry = Registry::default();
    let words = Packed::<u32, 200_000>::wire_type(&mut registry);
    let methods = [json!({"name":"numbers","mode":"query",
        "request":{"k":"extension-tuple","items":[],"extensions":[]},
        "response":{"k":"extension-tuple","items":[words],"extensions":[]},
        "requestBytes":64,"responseBytes":2_097_152})];
    let output = typescript::generate_method_registry(
        &registry.types,
        &methods,
        "./wire-runtime.mjs",
        &BTreeMap::new(),
        |_| {},
    )
    .unwrap();
    assert!(output.contains("globalThis.Uint32Array"));
    let literal = output
        .lines()
        .find_map(|line| {
            line.strip_prefix("const $types = JSON.parse(")?
                .strip_suffix(");")
        })
        .unwrap();
    let schema: String = serde_json::from_str(literal).unwrap();
    let types: serde_json::Value = serde_json::from_str(&schema).unwrap();
    assert_eq!(types, json!(registry.types));
    assert!(
        types
            .as_object()
            .unwrap()
            .values()
            .any(|node| { node == &json!({"k": "packed", "word": "u32", "max": 200_000}) })
    );
}
