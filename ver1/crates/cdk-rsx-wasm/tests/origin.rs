use cdk_rsx_wasm::{
    origin::{sdk_origin_map, verify_debug_strip},
    transform, transform_with_names,
};
use serde_json::Value;
use wasm_encoder::{CustomSection, Module};
use wasmparser::{Parser, Payload};

fn module(functions: usize) -> Vec<u8> {
    assert!(functions >= 4);
    wat::parse_str(format!(
        r#"(module
        (import "ic0" "time" (func (result i64)))
        (memory i64 257 98304)
        (global (export "__stack_pointer") (mut i64) (i64.const 1081344))
        (global (export "__heap_base") i64 (i64.const 1085568))
        (global (export "__data_end") i64 (i64.const 1085456))
        (func (export "canister_init") (local i64) i64.const 1 local.set 0)
        (func (export "canister_post_upgrade"))
        (func (export "canister_pre_upgrade"))
        (func (export "__cdk_rsx_memory_abi_admit") (param i32) (result i32) i32.const 1)
        {})"#,
        "(func)".repeat(functions - 4)
    ))
    .unwrap()
}

fn number(value: &Value) -> usize {
    value.as_str().unwrap().parse().unwrap()
}

#[test]
fn body_relative_coordinates_survive_count_leb_growth_and_imports() {
    let raw = module(125);
    let (installed, _) = transform(&raw, None).unwrap();
    let map = sdk_origin_map(&raw, &installed).unwrap();
    let first = &map["functions"][0];
    assert_eq!(first["function_index"], 1);
    // Raw has 125 bodies, installed has 128: only the vector-count LEB grew.
    assert_eq!(number(&first["raw_code_relative_start"]), 2);
    assert_eq!(number(&first["installed_code_relative_start"]), 3);
    let original_operator = Parser::new(0)
        .parse_all(&raw)
        .find_map(|p| match p.unwrap() {
            Payload::CodeSectionEntry(body) => Some((
                body.range().start as usize,
                body.get_operators_reader().unwrap().original_position() as usize,
            )),
            _ => None,
        })
        .unwrap();
    let body_offset = original_operator.1 - original_operator.0;
    assert!(
        body_offset > 1,
        "offset must include the local declarations"
    );
    let dwarf_pc = number(&first["raw_code_relative_start"]) + body_offset;
    let installed_file_pc = number(&first["installed_body_start"]) + body_offset;
    assert_eq!(
        raw[dwarf_pc + number(&map["raw_code_section_offset"])],
        installed[installed_file_pc]
    );
    assert_eq!(
        map["functions"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|f| f["kind"] == "sdk-generated")
            .count(),
        3
    );
}

#[test]
fn mismatched_bodies_cannot_borrow_dwarf() {
    let raw = module(4);
    let (mut installed, _) = transform(&raw, None).unwrap();
    let map = sdk_origin_map(&raw, &installed).unwrap();
    let start = number(&map["functions"][0]["installed_body_start"]);
    installed[start + 4] ^= 1;
    assert!(
        sdk_origin_map(&raw, &installed)
            .unwrap_err()
            .to_string()
            .contains("changed original function body")
    );
}

fn custom(name: &str, data: &[u8]) -> Vec<u8> {
    let mut module = Module::new();
    module.section(&CustomSection {
        name: name.into(),
        data: data.into(),
    });
    module.finish()[8..].to_vec()
}

#[test]
fn debug_strip_preserves_all_non_debug_custom_sections_and_code() {
    let mut stripped = module(4);
    stripped.extend(custom("icp:public test-contract", b"permanent metadata"));
    stripped.extend(custom("name", &[0, 2, 1, b'x']));
    let mut raw = stripped.clone();
    raw.extend(custom(".debug_info", &[1, 2, 3]));
    raw.extend(custom(".debug_line", &[4, 5]));
    verify_debug_strip(&raw, &stripped).unwrap();
    let mut wrong = stripped.clone();
    wrong.pop();
    assert!(verify_debug_strip(&raw, &wrong).is_err());
    assert!(verify_debug_strip(&stripped, &stripped).is_err());
}

#[test]
fn external_names_change_only_the_name_section_and_keep_exact_origins() {
    let module = module(4);
    let names = custom("name", &[0, 2, 1, b'x']);
    let mut raw = module[..8].to_vec();
    raw.extend(&names);
    raw.extend(&module[8..]); // names may precede Code and change file offsets
    raw.extend(custom("icp:public test-contract", b"permanent metadata"));
    let wire = r#"{"format":"cdk-rsx-wire-v1","encoding":"postcard","methods":[],"types":{}}"#;
    let (external, external_profile) = transform(&raw, Some(wire)).unwrap();
    let (kept, kept_profile) = transform_with_names(&raw, Some(wire)).unwrap();
    assert_eq!(external_profile, kept_profile);
    assert_eq!(kept.len() - external.len(), names.len());
    let without_names = |bytes: &[u8]| {
        let mut result = bytes[..8].to_vec();
        let mut previous = 8;
        for payload in Parser::new(0).parse_all(bytes) {
            let payload = payload.unwrap();
            if let Some((_, range)) = payload.as_section() {
                if !matches!(&payload, Payload::CustomSection(s) if s.name() == "name") {
                    result.extend_from_slice(&bytes[previous..range.end as usize]);
                }
                previous = range.end as usize;
            }
        }
        result
    };
    // Includes every Code/Data/export/custom section byte and section framing.
    assert_eq!(without_names(&kept), external);
    let kept_map = sdk_origin_map(&raw, &kept).unwrap();
    let external_map = sdk_origin_map(&raw, &external).unwrap();
    for (kept, external) in kept_map["functions"]
        .as_array()
        .unwrap()
        .iter()
        .zip(external_map["functions"].as_array().unwrap())
    {
        assert_eq!(kept["function_index"], external["function_index"]);
        assert_eq!(kept["body_sha256"], external["body_sha256"]);
        assert_eq!(
            number(&kept["installed_body_start"]),
            number(&external["installed_body_start"]) + names.len()
        );
    }
    assert_ne!(
        kept_map["installed_sha256"],
        external_map["installed_sha256"]
    );
}
