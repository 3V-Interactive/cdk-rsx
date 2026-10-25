use cdk_rsx_wasm::{CANDID_NAME, EOP_NAME, features, transform};
use wasmparser::{DataKind, Operator, Parser, Payload, Validator};

fn module(extra: &str) -> Vec<u8> {
    wat::parse_str(format!(
        r#"(module
        (memory i64 257 98304)
        (global (export "__stack_pointer") (mut i64) (i64.const 1048576))
        (global (export "__heap_base") i64 (i64.const 1048704))
        (global (export "__data_end") i64 (i64.const 1048592))
        (func (export "canister_init"))
        (func (export "canister_post_upgrade"))
        (data (i64.const 1048576) "test")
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
#[test]
fn startup_preserves_original_bodies_and_replays_only_active_data() {
    let raw = module("(data \"passive\")");
    let (out, manifest) = transform(&raw, Some("service : {}")).unwrap();
    Validator::new_with_features(features())
        .validate_all(&out)
        .unwrap();
    assert_eq!(manifest["active_data_segments"], 1);
    assert_eq!(&bodies(&out)[..2], bodies(&raw));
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
        &funcs[2][..4],
        [
            Operator::I64Const { value: 0 },
            Operator::I32Const { value: 0 },
            Operator::I64Const { value: 16777216 },
            Operator::MemoryFill { mem: 0 }
        ]
    ));
    assert!(matches!(
        &funcs[2][4..],
        [
            Operator::I64Const { value: 1048576 },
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
    assert!(matches!(
        &funcs[3][..],
        [
            Operator::Call { function_index: 2 },
            Operator::Call { function_index: 0 },
            Operator::End
        ]
    ));
    assert!(matches!(
        &funcs[4][..],
        [
            Operator::Call { function_index: 2 },
            Operator::Call { function_index: 1 },
            Operator::End
        ]
    ));
    cdk_rsx_wasm::check_candid(&out, b"service : {}").unwrap();
    assert!(cdk_rsx_wasm::check_candid(&out, b"service : {changed:()->()}").is_err());
    assert!(transform(&out, None).is_err());
}
#[test]
fn rejects_protected_ranges_and_missing_or_wrong_profile() {
    let original = String::from_utf8(wat_source()).unwrap();
    for (from, to) in [
        ("257 98304", "257 98303"),
        ("257 98304", "256 98304"),
        ("(data (i64.const 1048576)", "(data (i64.const 16777216)"),
        (
            "(mut i64) (i64.const 1048576)",
            "(mut i64) (i64.const 1048584)",
        ),
        ("__heap_base", "missing_heap"),
    ] {
        let raw = wat::parse_str(original.replace(from, to)).unwrap();
        assert!(transform(&raw, None).is_err(), "accepted {to}");
    }
}
fn wat_source() -> Vec<u8> {
    br#"(module (memory i64 257 98304) (global (export "__stack_pointer") (mut i64) (i64.const 1048576)) (global (export "__heap_base") i64 (i64.const 1048704)) (global (export "__data_end") i64 (i64.const 1048592)) (func (export "canister_init")) (func (export "canister_post_upgrade")) (data (i64.const 1048576) "test"))"#.to_vec()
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
        "icp:private icrustmem-memory-profile",
        CANDID_NAME,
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
fn candid_must_match_final_method_names_and_modes() {
    let raw = module("(func (export \"canister_query value\"))");
    transform(&raw, Some("service : { value : () -> (nat64) query }")).unwrap();
    for did in [
        "service : {}",
        "service : { value : () -> (nat64) }",
        "service : { missing : () -> () query }",
    ] {
        assert!(transform(&raw, Some(did)).is_err(), "accepted {did}");
    }
}

#[test]
fn timer_transport_is_the_only_private_sdk_export() {
    let timer = "(func (export \"canister_update <cdk-rsx internal> timer_executor\"))";
    let paired = format!("{timer} (func (export \"canister_global_timer\"))");
    transform(&module(&paired), Some("service : {}")).unwrap();
    for extra in [
        timer.to_owned(),
        paired.replace("canister_update", "canister_query"),
        paired.replace("timer_executor", "unknown"),
        paired.replace("timer_executor\"))", "timer_executor\") (param i64))"),
    ] {
        assert!(transform(&module(&extra), Some("service : {}")).is_err());
    }
    assert!(
        transform(
            &module(&paired),
            Some("service : {\"<cdk-rsx internal> timer_executor\": () -> ()}")
        )
        .is_err()
    );
}
