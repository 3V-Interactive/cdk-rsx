use cdk_rsx_wasm::compatibility;
use serde_json::json;
use wasm_encoder::{CustomSection, Module};

const NAME: &str = "icp:private cdk-rsx-compatibility";
fn record(raw: char, identity: char) -> serde_json::Value {
    json!({"context": "c".repeat(64), "scope": "recipe/cdk-rsx-source-policy",
        "raw": raw.to_string().repeat(64), "identity": identity.to_string().repeat(64)})
}
fn module(sections: &[&[u8]]) -> Vec<u8> {
    let mut module = Module::new();
    for bytes in sections {
        module.section(&CustomSection {
            name: NAME.into(),
            data: (*bytes).into(),
        });
    }
    module.finish()
}
fn line(value: serde_json::Value) -> String {
    value.to_string() + "\n"
}

#[test]
fn inventories_sort_and_deduplicate_actual_codegen_records() {
    let a = line(record('a', 'a'));
    let b = line(record('b', 'a'));
    let bytes = module(&[b.as_bytes(), a.as_bytes(), b.as_bytes()]);
    assert_eq!(
        compatibility(&bytes).unwrap(),
        json!({
            "format": "cdk-rsx-policy-inputs-v1", "entries": [record('a', 'a'), record('b', 'a')]
        })
    );
    assert_eq!(
        compatibility(&Module::new().finish()).unwrap()["entries"],
        json!([])
    );
}

#[test]
fn inventories_reject_conflicts_and_malformed_fields() {
    let first = line(record('a', 'a'));
    let conflict = line(record('a', 'b'));
    assert!(compatibility(&module(&[first.as_bytes(), conflict.as_bytes()])).is_err());
    for value in [
        json!({"context":"c".repeat(64),"scope":"owner/memory/v1","raw":"a".repeat(64),"identity":"a".repeat(64)}),
        json!({"context":"C".repeat(64),"scope":"recipe/cdk-rsx-source-policy","raw":"a".repeat(64),"identity":"a".repeat(64)}),
        json!({"context":"c".repeat(64),"scope":"recipe/cdk-rsx-source-policy","raw":"a".repeat(64),"identity":"a".repeat(64),"extra":true}),
    ] {
        assert!(compatibility(&module(&[line(value).as_bytes()])).is_err());
    }
    let duplicate = first.replacen(
        "\"context\":",
        &format!("\"context\":\"{}\",\"context\":", "c".repeat(64)),
        1,
    );
    assert!(compatibility(&module(&[duplicate.as_bytes()])).is_err());
    assert!(compatibility(&module(&[first.trim_end().as_bytes()])).is_err());
    assert!(compatibility(&module(&[&[255, b'\n']])).is_err());
}

#[test]
fn inventories_bound_total_bytes_lines_and_duplicate_record_work() {
    assert!(compatibility(&module(&[&vec![b' '; 8 * 1024 * 1024 + 1]])).is_err());
    assert!(compatibility(&module(&[(" ".repeat(4097) + "\n").as_bytes()])).is_err());
    let repeated = line(record('a', 'a')).repeat(16_385);
    assert!(compatibility(&module(&[repeated.as_bytes()])).is_err());
}

#[test]
fn preparation_preserves_actual_policy_inventory() {
    let raw = wat::parse_str(
        r#"(module
        (memory i64 481 98304)
        (global (export "__stack_pointer") (mut i64) (i64.const 1081344))
        (global (export "__heap_base") i64 (i64.const 1085568))
        (global (export "__data_end") i64 (i64.const 1085456))
        (func (export "canister_pre_upgrade"))
        (func (export "canister_init"))
        (func (export "canister_post_upgrade"))
        (func (export "__cdk_rsx_memory_abi_admit") (param i32) (result i32) i32.const 1)
        (data (i64.const 1085440) "test"))"#,
    )
    .unwrap();
    let value = line(record('a', 'b'));
    let section = module(&[value.as_bytes()]);
    let mut raw = raw;
    raw.extend_from_slice(&section[8..]);
    let (prepared, _) = cdk_rsx_wasm::transform(&raw, None).unwrap();
    assert_eq!(
        compatibility(&raw).unwrap(),
        compatibility(&prepared).unwrap()
    );
}
