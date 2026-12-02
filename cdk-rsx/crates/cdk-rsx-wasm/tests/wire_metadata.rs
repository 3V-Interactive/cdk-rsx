use cdk_rsx_wasm::{WIRE_NAME, check_wire, transform, wire_bindings, wire_manifest};
use serde_json::{Value, json};
use wasm_encoder::{CustomSection, Module, RawSection, Section};
use wasmparser::{Parser, Payload};

fn replace_wire(raw: &[u8], replacement: Option<&[u8]>) -> Vec<u8> {
    let mut module = Module::new();
    for payload in Parser::new(0).parse_all(raw) {
        let payload = payload.unwrap();
        if matches!(&payload, Payload::CustomSection(section) if section.name() == WIRE_NAME) {
            if let Some(data) = replacement {
                module.section(&CustomSection {
                    name: WIRE_NAME.into(),
                    data: data.into(),
                });
            }
        } else if let Some((id, range)) = payload.as_section() {
            module.section(&RawSection {
                id,
                data: &raw
                    [usize::try_from(range.start).unwrap()..usize::try_from(range.end).unwrap()],
            });
        }
    }
    module.finish()
}

#[test]
fn installed_wire_is_compact_and_preserves_schema_strings_and_clients() {
    let raw = wat::parse_str(
        r#"(module
        (memory i64 481 98304)
        (global (export "__stack_pointer") (mut i64) (i64.const 1081344))
        (global (export "__heap_base") i64 (i64.const 1085568))
        (global (export "__data_end") i64 (i64.const 1085456))
        (func (export "canister_init"))
        (func (export "canister_post_upgrade"))
        (func (export "canister_pre_upgrade"))
        (func (export "__cdk_rsx_memory_abi_admit") (param i32) (result i32) i32.const 1)
        (func (export "canister_query lookup"))
        (data (i64.const 1085440) "test"))"#,
    )
    .unwrap();
    let interface = json!({
        "format": "cdk-rsx-wire-v1", "encoding": "postcard", "constructor": null,
        "types": {"Named": {"k": "record", "fields": [
            {"name": "label with spaces λ", "value": {"k": "text"}}
        ]}},
        "methods": [{"name": "lookup", "mode": "query",
            "request": {"k": "extension-tuple", "projected": true, "items": [{"k": "ref", "name": "Named"}], "extensions": []},
            "response": {"k": "extension-tuple", "items": [{"k": "unit"}], "extensions": []},
            "requestBytes": 2097152, "responseBytes": 2097152,
            "requestAllocation": 67108864, "responseAllocation": 67108864,
            "requestNodes": 1048576, "responseNodes": 1048576,
            "requestDepth": 64, "responseDepth": 64}]
    });
    let pretty = serde_json::to_string_pretty(&interface).unwrap();
    let compact = serde_json::to_string(&interface).unwrap();
    let (installed, _) = transform(&raw, Some(&pretty)).unwrap();
    let embedded = Parser::new(0)
        .parse_all(&installed)
        .find_map(|payload| match payload.unwrap() {
            Payload::CustomSection(section) if section.name() == WIRE_NAME => {
                Some(section.data().to_vec())
            }
            _ => None,
        })
        .unwrap();
    assert_eq!(embedded, compact.as_bytes());
    assert!(embedded.len() < pretty.len());
    assert_eq!(
        serde_json::from_slice::<Value>(&embedded).unwrap(),
        interface
    );
    assert_eq!(transform(&raw, Some(&compact)).unwrap().0, installed);
    check_wire(&installed, pretty.as_bytes()).unwrap();
    check_wire(&installed, compact.as_bytes()).unwrap();
    let contract = wire_manifest(&installed, pretty.as_bytes()).unwrap();
    assert_eq!(
        contract,
        wire_manifest(&installed, compact.as_bytes()).unwrap()
    );
    assert_eq!(contract["framing"]["header_bytes"], 0);
    assert_eq!(contract["methods"]["lookup"]["mode"], "query");
    assert_eq!(
        contract["methods"]["lookup"]["request"]["payload_limits"]["bytes"],
        2097152
    );
    assert_eq!(
        contract["methods"]["lookup"]["request"]["allocation_limit"],
        67108864
    );
    assert!(contract["methods"]["lookup"].get("id").is_none());
    let root = contract["methods"]["lookup"]["request"]["root"]
        .as_str()
        .unwrap();
    assert_eq!(
        contract["methods"]["lookup"]["schemas"][root]["projected"],
        true
    );
    assert_eq!(
        wire_bindings(pretty.as_bytes()).unwrap(),
        wire_bindings(compact.as_bytes()).unwrap()
    );

    let mut changed = interface.clone();
    changed["methods"][0]["response"]["items"][0] = json!({"k": "bool"});
    assert!(check_wire(&installed, &serde_json::to_vec(&changed).unwrap()).is_err());
    let mut changed = interface.clone();
    changed["methods"][0]["requestBytes"] = json!(1048576);
    assert!(check_wire(&installed, &serde_json::to_vec(&changed).unwrap()).is_err());
    assert!(wire_manifest(&installed, &serde_json::to_vec(&changed).unwrap()).is_err());
    let mut changed = interface.clone();
    changed["extra"] = json!(true);
    assert!(check_wire(&installed, &serde_json::to_vec(&changed).unwrap()).is_err());
    let mut changed = interface;
    changed.as_object_mut().unwrap().remove("constructor");
    assert!(check_wire(&installed, &serde_json::to_vec(&changed).unwrap()).is_err());
    assert!(check_wire(&replace_wire(&installed, None), pretty.as_bytes()).is_err());
    assert!(check_wire(&replace_wire(&installed, Some(b"{")), pretty.as_bytes()).is_err());
    let mut duplicate = installed;
    CustomSection {
        name: WIRE_NAME.into(),
        data: compact.as_bytes().into(),
    }
    .append_to(&mut duplicate);
    assert!(check_wire(&duplicate, pretty.as_bytes()).is_err());
}
