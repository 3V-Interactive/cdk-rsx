use cdk_rsx_wasm::{EOP_NAME, STACK_SIZE, WIRE_NAME, features, transform};
use wasmparser::{DataKind, Operator, Parser, Payload, Validator};

fn module(extra: &str) -> Vec<u8> {
    module_unchecked(&format!(
        r#"(func (export "canister_pre_upgrade"))
        (func (export "__cdk_rsx_memory_abi_admit") (param i32) (result i32) i32.const 1)
        {extra}"#
    ))
}

fn module_unchecked(extra: &str) -> Vec<u8> {
    wat::parse_str(format!(
        r#"(module
        (memory i64 481 98304)
        (global (export "__stack_pointer") (mut i64) (i64.const 1081344))
        (global (export "__heap_base") i64 (i64.const 1085568))
        (global (export "__data_end") i64 (i64.const 1085456))
        (func (export "canister_init"))
        (func (export "canister_post_upgrade"))
        (data (i64.const 1085440) "test")
        {extra})"#
    ))
    .unwrap()
}

fn bodies(raw: &[u8]) -> Vec<Vec<u8>> {
    Parser::new(0)
        .parse_all(raw)
        .filter_map(|p| match p.unwrap() {
            Payload::CodeSectionEntry(b) => {
                let r = b.range();
                Some(raw[r.start as usize..r.end as usize].to_vec())
            }
            _ => None,
        })
        .collect()
}

fn operators(raw: &[u8]) -> Vec<Vec<Operator<'_>>> {
    Parser::new(0)
        .parse_all(raw)
        .filter_map(|payload| match payload.unwrap() {
            Payload::CodeSectionEntry(body) => Some(
                body.get_operators_reader()
                    .unwrap()
                    .into_iter()
                    .map(Result::unwrap)
                    .collect(),
            ),
            _ => None,
        })
        .collect()
}

#[test]
fn typed_root_requires_shutdown_then_fresh_statics_then_catalog_before_startup() {
    use cdk_rsx_platform::profile::ROOT_CLEAN_MARKER_MAGIC;
    let raw = module_unchecked(
        r#"(func (export "canister_pre_upgrade"))
        (func (export "__cdk_rsx_memory_abi_admit") (param i32) (result i32) i32.const 1)"#,
    );
    let (out, manifest) = transform(&raw, None).unwrap();
    assert_eq!(
        manifest["typed_root"]["contract"],
        "cdk-rsx-closed-catalog-v1"
    );
    assert_eq!(manifest["typed_root"]["clean_marker_address"], 31457360);
    assert_eq!(
        manifest["typed_root"]["handoff_policy"],
        "quiescent-owners-runtime-recovery-v1"
    );
    assert!(manifest.get("static_root").is_none());
    assert_eq!(&bodies(&out)[..4], bodies(&raw));
    let funcs = operators(&out);
    for (function, mode, original) in [(5, 0, 0), (6, 1, 1)] {
        let calls = funcs[function]
            .iter()
            .filter_map(|op| match op {
                Operator::Call { function_index } => Some(*function_index),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(calls, [4, 3, original]);
        let reset = funcs[function]
            .iter()
            .position(|op| matches!(op, Operator::Call { .. }))
            .unwrap();
        assert!(matches!(&funcs[function][reset..], [
            Operator::Call { function_index: 4 },
            Operator::I32Const { value }, Operator::Call { function_index: 3 },
            Operator::I32Const { value: 1 }, Operator::I32Ne,
            Operator::If { .. }, Operator::Unreachable, Operator::End,
            Operator::Call { function_index }, Operator::End,
        ] if *value == mode && *function_index == original));
        if mode == 1 {
            // This fixed-format read must precede reset and every Rust call.
            assert!(matches!(&funcs[function][reset - 10..reset], [
                Operator::I64Const { value: 31457360 }, Operator::I64Load { .. },
                Operator::I64Const { value }, Operator::I64Ne,
                Operator::If { .. }, Operator::Unreachable, Operator::End,
                Operator::I64Const { value: 31457360 }, Operator::I64Const { value: 0 },
                Operator::I64Store { memarg },
            ] if *value == ROOT_CLEAN_MARKER_MAGIC as i64 && memarg.memory == 0 && memarg.offset == 0));
        } else {
            assert_eq!(reset, 0);
        }
    }
    // The hook is an internal raw compiler boundary, not a final export/API.
    for payload in Parser::new(0).parse_all(&out) {
        if let Payload::ExportSection(exports) = payload.unwrap() {
            assert!(
                exports
                    .into_iter()
                    .all(|e| e.unwrap().name != "__cdk_rsx_memory_abi_admit")
            );
        }
    }
}

#[test]
fn typed_root_rejects_missing_or_mistyped_admission_and_shutdown() {
    for (extra, expected) in [
        ("", "missing required export canister_pre_upgrade"),
        (
            r#"(func (export "__cdk_rsx_memory_abi_admit") (param i32) (result i32) i32.const 1)"#,
            "missing required export canister_pre_upgrade",
        ),
        (
            r#"(func (export "canister_pre_upgrade"))"#,
            "missing required export __cdk_rsx_memory_abi_admit. Use `#[cdk_rsx::root(state = ...)]` \
             to generate the admission export, as shown in Quickstart.",
        ),
        (
            r#"(func (export "canister_pre_upgrade")) (func (export "__cdk_rsx_memory_abi_admit"))"#,
            "__cdk_rsx_memory_abi_admit must have signature (i32) -> i32",
        ),
        (
            r#"(func (export "canister_pre_upgrade")) (func (export "__cdk_rsx_memory_abi_admit") (param i64) (result i32) i32.const 1)"#,
            "__cdk_rsx_memory_abi_admit must have signature (i32) -> i32",
        ),
    ] {
        let error = transform(&module_unchecked(extra), None).unwrap_err();
        assert_eq!(
            error.to_string(),
            expected,
            "unexpected diagnostic for {extra}"
        );
    }
}

#[test]
fn rejects_memory32_limit_outside_the_selected_profile() {
    let source = String::from_utf8(wat_source())
        .unwrap()
        .replace("memory i64 481 98304", "memory 481 65536")
        .replace("i64", "i32");
    let raw = wat::parse_str(source).unwrap();
    let error = transform(&raw, None).unwrap_err();
    assert!(error.to_string().contains("--max-memory=4294901760"));
}

#[test]
fn ic_imports_use_wasm64_pointers_and_fixed_width_quantities() {
    // Pointers and fixed 64-bit quantities use i64; statuses and cost flags
    // retain their i32 signatures.
    let signatures = [
        ("msg_arg_data_size", "", "i64"),
        ("msg_arg_data_copy", "i64 i64 i64", ""),
        ("msg_deadline", "", "i64"),
        ("time", "", "i64"),
        ("msg_cycles_accept128", "i64 i64 i64", ""),
        ("cycles_burn128", "i64 i64 i64", ""),
        ("call_new", "i64 i64 i64 i64 i64 i64 i64 i64", ""),
        ("call_on_cleanup", "i64 i64", ""),
        ("call_cycles_add128", "i64 i64", ""),
        ("cost_call", "i64 i64 i64", ""),
        ("cost_http_request", "i64 i64 i64", ""),
        ("cost_http_request_v2", "i64 i64 i64", ""),
        ("cost_sign_with_ecdsa", "i64 i64 i32 i64", "i32"),
        ("env_var_count", "", "i64"),
        ("env_var_name_size", "i64", "i64"),
        ("env_var_name_copy", "i64 i64 i64 i64", ""),
        ("env_var_value_size", "i64 i64", "i64"),
        ("env_var_value_copy", "i64 i64 i64 i64 i64", ""),
        ("stable64_size", "", "i64"),
        ("stable64_grow", "i64", "i64"),
        ("stable64_read", "i64 i64 i64", ""),
        ("stable64_write", "i64 i64 i64", ""),
    ];
    let base = String::from_utf8(wat_source()).unwrap();
    for (name, params, results) in signatures {
        let import =
            format!("(import \"ic0\" \"{name}\" (func (param {params}) (result {results})))");
        let raw =
            wat::parse_str(base.replacen("(module", &format!("(module {import}"), 1)).unwrap();
        transform(&raw, None).unwrap_or_else(|e| panic!("{name}: {e}"));
    }
    for import in [
        "(import \"ic0\" \"msg_arg_data_size\" (func (result i32)))",
        "(import \"ic0\" \"call_new\" (func (param i32 i32 i32 i32 i32 i32 i32 i32)))",
        "(import \"ic0\" \"msg_cycles_accept128\" (func (param i32 i32 i32)))",
        "(import \"ic0\" \"stable64_read\" (func (param i32 i64 i64)))",
        "(import \"ic0\" \"stable_read\" (func (param i32 i32 i32)))",
        "(import \"ic0\" \"stable_grow\" (func (param i32) (result i32)))",
    ] {
        let raw =
            wat::parse_str(base.replacen("(module", &format!("(module {import}"), 1)).unwrap();
        assert!(transform(&raw, None).is_err(), "accepted {import}");
    }
}
#[test]
fn startup_preserves_original_bodies_and_replays_only_active_data() {
    let raw = module("(data \"passive\")");
    let (out, manifest) = transform(&raw, Some(r#"{"format":"cdk-rsx-wire-v1","encoding":"postcard","types":{},"methods":[],"constructor":null}"#)).unwrap();
    Validator::new_with_features(features())
        .validate_all(&out)
        .unwrap();
    assert_eq!(manifest["active_data_segments"], 1);
    assert!(manifest.get("runtime_heap_span_bytes").is_none());
    assert_eq!(manifest["control_base"], 16u64 << 20);
    assert_eq!(manifest["page_size"], 65536);
    assert_eq!(manifest["initial_memory_bytes"], (30u64 << 20) + 65536);
    assert_eq!(manifest["startup_reset_offset"], STACK_SIZE);
    assert_eq!(manifest["hot_control_base"], STACK_SIZE);
    assert_eq!(manifest["hot_control_bytes"], 4096);
    assert_eq!(manifest["static_data_base"], 1085440);
    assert_eq!(manifest["startup_reset_bytes"], 4112);
    assert_eq!(manifest["bootstrap_address"], 30u64 << 20);
    assert!(manifest.get("durable_begin").is_none());
    assert_eq!(manifest["platform_format"], 4);
    assert_eq!(&bodies(&out)[..4], bodies(&raw));
    let mut funcs = Vec::new();
    let mut data_count = None;
    let mut segments = 0;
    for p in Parser::new(0).parse_all(&out) {
        match p.unwrap() {
            Payload::DataCountSection { count, .. } => data_count = Some(count),
            Payload::DataSection(r) => {
                for d in r {
                    assert!(matches!(d.unwrap().kind, DataKind::Passive));
                    segments += 1;
                }
            }
            Payload::CodeSectionEntry(b) => funcs.push(
                b.get_operators_reader()
                    .unwrap()
                    .into_iter()
                    .map(Result::unwrap)
                    .collect::<Vec<_>>(),
            ),
            _ => {}
        }
    }
    assert_eq!(data_count, Some(2));
    assert_eq!(segments, 2);
    assert!(matches!(
        &funcs[4][..4],
        [
            Operator::I64Const { value: 1081344 },
            Operator::I32Const { value: 0 },
            Operator::I64Const { value: 4112 },
            Operator::MemoryFill { mem: 0 }
        ]
    ));
    assert!(matches!(
        &funcs[4][4..],
        [
            Operator::I64Const { value: 1085440 },
            Operator::I32Const { value: 0 },
            Operator::I32Const { value: 4 },
            Operator::MemoryInit {
                data_index: 0,
                mem: 0
            },
            Operator::DataDrop { data_index: 0 },
            Operator::End
        ]
    ));
    let init_calls = funcs[5]
        .iter()
        .filter_map(|op| match op {
            Operator::Call { function_index } => Some(*function_index),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(init_calls, [4, 3, 0]);
    let first_call = funcs[6]
        .iter()
        .position(|op| matches!(op, Operator::Call { .. }))
        .unwrap();
    // The clean marker is consumed after the read-only physical guard.
    let guarded = &funcs[6][..first_call - 10];
    assert!(matches!(
        &guarded[..12],
        [
            Operator::MemorySize { mem: 0 },
            Operator::I64Const { value: 481 },
            Operator::I64LtU,
            Operator::If { .. },
            Operator::Unreachable,
            Operator::End,
            Operator::MemorySize { mem: 0 },
            Operator::I64Const { value: 98304 },
            Operator::I64GtU,
            Operator::If { .. },
            Operator::Unreachable,
            Operator::End
        ]
    ));
    for (chunk, (offset, expected)) in guarded[12..]
        .chunks_exact(7)
        .take(cdk_rsx_platform::profile::ANCHOR_WORDS.len())
        .zip(cdk_rsx_platform::profile::ANCHOR_WORDS)
    {
        assert!(matches!(chunk,
            [Operator::I64Const { value: 31457280 }, Operator::I64Load { memarg },
             Operator::I64Const { value }, Operator::I64Ne, Operator::If { .. },
             Operator::Unreachable, Operator::End]
            if memarg.offset == offset as u64 && memarg.memory == 0 && *value == expected as i64
        ));
    }
    // Provider bounds, root installation and complements are checked without
    // calling Rust or modifying any memory before the reset.
    assert!(guarded.iter().all(|op| !matches!(
        op,
        Operator::Call { .. }
            | Operator::MemoryFill { .. }
            | Operator::MemoryCopy { .. }
            | Operator::MemoryInit { .. }
            | Operator::I64Store { .. }
    )));
    assert_eq!(
        guarded
            .iter()
            .filter(|op| matches!(op, Operator::I64Xor))
            .count(),
        2
    );
    cdk_rsx_wasm::check_wire(&out, br#"{"format":"cdk-rsx-wire-v1","encoding":"postcard","types":{},"methods":[],"constructor":null}"#).unwrap();
    assert!(cdk_rsx_wasm::check_wire(&out, br#"{"format":"cdk-rsx-wire-v1","encoding":"postcard","types":{},"methods":[{"name":"changed","mode":"update","request":{"k":"extension-tuple","items":[],"extensions":[]},"response":{"k":"extension-tuple","items":[{"k":"unit"}],"extensions":[]},"requestBytes":2097152,"responseBytes":2097152,"requestAllocation":33554432,"responseAllocation":33554432,"requestNodes":1048576,"responseNodes":1048576,"requestDepth":64,"responseDepth":64}],"constructor":null}"#).is_err());
    assert!(transform(&out, None).is_err());
}

#[test]
fn aliased_init_and_upgrade_still_guard_only_upgrade() {
    let original = String::from_utf8(wat_source()).unwrap();
    let raw = wat::parse_str(original.replace(
        "(func (export \"canister_init\")) (func (export \"canister_post_upgrade\"))",
        "(func (export \"canister_init\") (export \"canister_post_upgrade\"))",
    ))
    .unwrap();
    let (out, _) = transform(&raw, None).unwrap();
    let mut functions = Vec::new();
    for payload in Parser::new(0).parse_all(&out) {
        if let Payload::CodeSectionEntry(body) = payload.unwrap() {
            functions.push(
                body.get_operators_reader()
                    .unwrap()
                    .into_iter()
                    .map(Result::unwrap)
                    .collect::<Vec<_>>(),
            );
        }
    }
    assert!(matches!(functions[4][0], Operator::Call { .. }));
    assert!(matches!(functions[5][0], Operator::MemorySize { .. }));
}
#[test]
fn rejects_protected_ranges_and_missing_or_wrong_profile() {
    let original = String::from_utf8(wat_source()).unwrap();
    for (from, to) in [
        ("481 98304", "481 98303"),
        ("481 98304", "480 98304"),
        ("481 98304", "16417 98304"),
        ("(data (i64.const 1085440)", "(data (i64.const 31457280)"),
        (
            "(mut i64) (i64.const 1081344)",
            "(mut i64) (i64.const 1081352)",
        ),
        ("__heap_base", "missing_heap"),
    ] {
        let raw = wat::parse_str(original.replace(from, to)).unwrap();
        assert!(transform(&raw, None).is_err(), "accepted {to}");
    }
}
fn wat_source() -> Vec<u8> {
    br#"(module (memory i64 481 98304) (global (export "__stack_pointer") (mut i64) (i64.const 1081344)) (global (export "__heap_base") i64 (i64.const 1085568)) (global (export "__data_end") i64 (i64.const 1085456)) (func (export "canister_init")) (func (export "canister_post_upgrade")) (func (export "canister_pre_upgrade")) (func (export "__cdk_rsx_memory_abi_admit") (param i32) (result i32) i32.const 1) (data (i64.const 1085440) "test"))"#.to_vec()
}
#[test]
fn rejects_ic_entrypoint_shapes() {
    for extra in [
        "(func (export \"canister_update bad\") (param i64))",
        "(func (export \"canister_unknown\"))",
        "(func (export \"canister_update x\")) (func (export \"canister_query x\"))",
        "(func $start) (start $start)",
    ] {
        assert!(transform(&module(extra), None).is_err(), "accepted {extra}");
    }
}
#[test]
fn validates_import_names_and_signatures() {
    let original = String::from_utf8(wat_source()).unwrap();
    for import in [
        "(import \"ic0\" \"time\" (func (param i32) (result i64)))",
        "(import \"ic0\" \"unknown\" (func))",
        "(import \"env\" \"time\" (func (result i64)))",
    ] {
        let raw =
            wat::parse_str(original.replacen("(module", &format!("(module {import}"), 1)).unwrap();
        assert!(transform(&raw, None).is_err());
    }
    let raw = wat::parse_str(original.replacen(
        "(module",
        "(module (import \"ic0\" \"time\" (func (result i64)))",
        1,
    ))
    .unwrap();
    transform(&raw, None).unwrap();
}
#[test]
fn deterministic_simd_is_valid_relaxed_simd_and_multi_memory_are_not() {
    let raw =
        module("(func (drop (i8x16.eq (v128.const i32x4 0 0 0 0) (v128.const i32x4 0 0 0 0))))");
    let (out, _) = transform(&raw, None).unwrap();
    assert_eq!(cdk_rsx_wasm::inspect(&out).unwrap()["simd_operators"], 3);
    let relaxed = module(
        "(func (drop (i8x16.relaxed_swizzle (v128.const i32x4 0 0 0 0) (v128.const i32x4 0 0 0 0))))",
    );
    assert!(transform(&relaxed, None).is_err());
    assert!(transform(&module("(memory i64 1 1)"), None).is_err());
}
#[test]
fn metadata_collision_and_malformed_input_rejected() {
    for name in [
        EOP_NAME,
        "icp:public enhanced-orthogonal-persistence",
        "icp:private cdk-rsx-memory-profile",
        WIRE_NAME,
        "icp:private candid:service",
    ] {
        let mut raw = module("");
        let custom = wasm_encoder::CustomSection {
            name: name.into(),
            data: (&[1][..]).into(),
        };
        use wasm_encoder::{Encode, Section};
        raw.push(custom.id());
        custom.encode(&mut raw);
        assert!(transform(&raw, None).is_err(), "accepted {name}");
    }
    assert!(transform(b"invalid wasm", None).is_err());
    assert!(transform(&module(""), Some(" ")).is_err());
}

#[test]
fn wire_must_match_final_method_names_and_modes() {
    let raw = module("(func (export \"canister_query value\"))");
    transform(&raw, Some(r#"{"format":"cdk-rsx-wire-v1","encoding":"postcard","types":{},"methods":[{"name":"value","mode":"query","request":{"k":"extension-tuple","items":[],"extensions":[]},"response":{"k":"extension-tuple","items":[{"k":"u","bits":64}],"extensions":[]},"requestBytes":2097152,"responseBytes":2097152,"requestAllocation":33554432,"responseAllocation":33554432,"requestNodes":1048576,"responseNodes":1048576,"requestDepth":64,"responseDepth":64}],"constructor":null}"#)).unwrap();
    for did in [
        r#"{"format":"cdk-rsx-wire-v1","encoding":"postcard","types":{},"methods":[],"constructor":null}"#,
        r#"{"format":"cdk-rsx-wire-v1","encoding":"postcard","types":{},"methods":[{"name":"value","mode":"update","request":{"k":"extension-tuple","items":[],"extensions":[]},"response":{"k":"extension-tuple","items":[{"k":"u","bits":64}],"extensions":[]},"requestBytes":2097152,"responseBytes":2097152,"requestAllocation":33554432,"responseAllocation":33554432,"requestNodes":1048576,"responseNodes":1048576,"requestDepth":64,"responseDepth":64}],"constructor":null}"#,
        r#"{"format":"cdk-rsx-wire-v1","encoding":"postcard","types":{},"methods":[{"name":"missing","mode":"query","request":{"k":"extension-tuple","items":[],"extensions":[]},"response":{"k":"extension-tuple","items":[{"k":"unit"}],"extensions":[]},"requestBytes":2097152,"responseBytes":2097152,"requestAllocation":33554432,"responseAllocation":33554432,"requestNodes":1048576,"responseNodes":1048576,"requestDepth":64,"responseDepth":64}],"constructor":null}"#,
    ] {
        assert!(transform(&raw, Some(did)).is_err(), "accepted {did}");
    }
}

#[test]
fn timer_transport_is_the_only_private_sdk_export() {
    use wasm_encoder::Section;
    fn with_metadata(mut raw: Vec<u8>) -> Vec<u8> {
        wasm_encoder::CustomSection {
            name: cdk_rsx_wasm::RAW_METHODS_NAME.into(),
            data: (&b"update\t<cdk-rsx internal> timer_executor\n"[..]).into(),
        }
        .append_to(&mut raw);
        raw
    }
    let timer = "(func (export \"canister_update <cdk-rsx internal> timer_executor\"))";
    let paired = format!("{timer} (func (export \"canister_global_timer\"))");
    transform(&with_metadata(module(&paired)), Some(r#"{"format":"cdk-rsx-wire-v1","encoding":"postcard","types":{},"methods":[],"constructor":null}"#)).unwrap();
    for extra in [
        timer.to_owned(),
        paired.replace("canister_update", "canister_query"),
        paired.replace("timer_executor", "unknown"),
        paired.replace("timer_executor\"))", "timer_executor\") (param i64))"),
    ] {
        assert!(transform(&with_metadata(module(&extra)), Some(r#"{"format":"cdk-rsx-wire-v1","encoding":"postcard","types":{},"methods":[],"constructor":null}"#)).is_err());
    }
    assert!(
        transform(
            &with_metadata(module(&paired)),
            Some(r#"{"format":"cdk-rsx-wire-v1","encoding":"postcard","types":{},"methods":[{"name":"<cdk-rsx internal> timer_executor","mode":"update","request":{"k":"extension-tuple","items":[],"extensions":[]},"response":{"k":"extension-tuple","items":[{"k":"unit"}],"extensions":[]},"requestBytes":2097152,"responseBytes":2097152,"requestAllocation":33554432,"responseAllocation":33554432,"requestNodes":1048576,"responseNodes":1048576,"requestDepth":64,"responseDepth":64}],"constructor":null}"#)
        )
        .is_err()
    );
}

#[test]
fn raw_methods_are_explicit_and_excluded_from_public_wire() {
    use wasm_encoder::Section;
    fn raw_with(metadata: &str) -> Vec<u8> {
        let mut raw = module("(func (export \"canister_update private_wire\"))");
        wasm_encoder::CustomSection {
            name: cdk_rsx_wasm::RAW_METHODS_NAME.into(),
            data: metadata.as_bytes().into(),
        }
        .append_to(&mut raw);
        raw
    }
    let raw = raw_with("update\tprivate_wire\n");
    let (out, profile) = transform(&raw, Some(r#"{"format":"cdk-rsx-wire-v1","encoding":"postcard","types":{},"methods":[],"constructor":null}"#)).unwrap();
    assert_eq!(profile["raw_methods"]["private_wire"], "update");
    cdk_rsx_wasm::check_wire(&out, br#"{"format":"cdk-rsx-wire-v1","encoding":"postcard","types":{},"methods":[],"constructor":null}"#).unwrap();
    assert!(transform(&raw, Some(r#"{"format":"cdk-rsx-wire-v1","encoding":"postcard","types":{},"methods":[{"name":"private_wire","mode":"update","request":{"k":"extension-tuple","items":[],"extensions":[]},"response":{"k":"extension-tuple","items":[{"k":"unit"}],"extensions":[]},"requestBytes":2097152,"responseBytes":2097152,"requestAllocation":33554432,"responseAllocation":33554432,"requestNodes":1048576,"responseNodes":1048576,"requestDepth":64,"responseDepth":64}],"constructor":null}"#)).is_err());
    assert!(transform(&raw_with("query\tprivate_wire\n"), Some(r#"{"format":"cdk-rsx-wire-v1","encoding":"postcard","types":{},"methods":[],"constructor":null}"#)).is_err());
    assert!(transform(&raw_with("update\tmissing\n"), Some(r#"{"format":"cdk-rsx-wire-v1","encoding":"postcard","types":{},"methods":[],"constructor":null}"#)).is_err());
    assert!(
        transform(
            &raw_with("update\tprivate_wire\nupdate\tprivate_wire\n"),
            Some(r#"{"format":"cdk-rsx-wire-v1","encoding":"postcard","types":{},"methods":[],"constructor":null}"#)
        )
        .is_err()
    );
    assert!(
        transform(
            &module("(func (export \"canister_update private_wire\"))"),
            Some(r#"{"format":"cdk-rsx-wire-v1","encoding":"postcard","types":{},"methods":[],"constructor":null}"#)
        )
        .is_err()
    );
}

#[test]
fn wire_constructor_and_resource_limits_are_validated() {
    let good = serde_json::json!({"format":"cdk-rsx-wire-v1","encoding":"postcard","types":{},"methods":[],
        "constructor":{"request":{"k":"extension-tuple","items":[{"k":"tuple","items":[{"k":"u","bits":64}]}],"extensions":[]},"requestBytes":1024,"requestAllocation":8192,"requestNodes":32,"requestDepth":8}});
    assert!(cdk_rsx_wasm::wire_interface(&serde_json::to_vec(&good).unwrap()).is_ok());
    for (key, bad) in [
        ("request", serde_json::json!({"k":"ref","name":"Missing"})),
        ("requestNodes", serde_json::json!(0)),
        ("requestDepth", serde_json::json!(0)),
        ("requestAllocation", serde_json::json!(1)),
        ("requestBytes", serde_json::json!(0)),
    ] {
        let mut value = good.clone();
        value["constructor"][key] = bad;
        assert!(
            cdk_rsx_wasm::wire_interface(&serde_json::to_vec(&value).unwrap()).is_err(),
            "{key}"
        );
    }
}

#[test]
fn startup_reset_uses_linker_bss_bound_and_rejects_inconsistent_active_data() {
    // __data_end can extend past active bytes because zero BSS is omitted from
    // the data section. It must still be reset after KEEP.
    let source = String::from_utf8(wat_source()).unwrap();
    let raw = wat::parse_str(source.replace("i64.const 1085456", "i64.const 1085504")).unwrap();
    let (out, manifest) = transform(&raw, None).unwrap();
    assert_eq!(manifest["startup_reset_bytes"], 4160);
    assert!(matches!(
        operators(&out)[4][2],
        Operator::I64Const { value: 4160 }
    ));

    let raw = module(r#"(data (i64.const 1085455) "too long")"#);
    let error = transform(&raw, None).unwrap_err();
    assert!(error.to_string().contains("active data exceeds __data_end"));
}

#[test]
fn empty_ordinary_statics_still_reset_the_private_control_gap() {
    let source = String::from_utf8(wat_source())
        .unwrap()
        .replace("i64.const 1085456", "i64.const 1085440")
        .replace(r#"(data (i64.const 1085440) "test")"#, "");
    let (out, manifest) = transform(&wat::parse_str(source).unwrap(), None).unwrap();
    assert_eq!(manifest["startup_reset_bytes"], 4096);
    assert!(matches!(
        &operators(&out)[4][..],
        [
            Operator::I64Const { value: 1081344 },
            Operator::I32Const { value: 0 },
            Operator::I64Const { value: 4096 },
            Operator::MemoryFill { mem: 0 },
            Operator::End,
        ]
    ));
}

#[test]
fn active_initializers_cannot_overlap_the_stack_or_control_gap() {
    let source = String::from_utf8(wat_source()).unwrap();
    for forbidden in [STACK_SIZE - 1, STACK_SIZE, STACK_SIZE + 4095] {
        let raw = wat::parse_str(source.replace(
            r#"(data (i64.const 1085440) "test")"#,
            &format!(r#"(data (i64.const {forbidden}) "test")"#),
        ))
        .unwrap();
        let error = transform(&raw, None).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("active data crosses protected zones")
        );
    }
}
