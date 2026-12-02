//! One native tool handles both target representations without a Cargo switch.
use cdk_rsx_platform::profile::MemoryProfile;
use cdk_rsx_wasm::{features, inspect, page_profile, transform};
use wasmparser::{DataKind, Operator, Parser, Payload, Validator};

fn source(width: u32, imports: &str, extra: &str) -> String {
    let (memory, maximum) = if width == 32 {
        ("memory", 65535)
    } else {
        ("memory i64", 98304)
    };
    format!(
        r#"(module {imports}
        ({memory} 481 {maximum})
        (global (export "__stack_pointer") (mut i{width}) (i{width}.const 1081344))
        (global (export "__heap_base") i{width} (i{width}.const 1085568))
        (global (export "__data_end") i{width} (i{width}.const 1085456))
        (func (export "canister_init"))
        (func (export "canister_pre_upgrade"))
        (func (export "canister_post_upgrade"))
        (func (export "__cdk_rsx_memory_abi_admit") (param i32) (result i32) i32.const 1)
        (data (i{width}.const 1085440) "test") {extra})"#
    )
}

fn module(width: u32, imports: &str, extra: &str) -> Vec<u8> {
    wat::parse_str(source(width, imports, extra)).unwrap()
}

fn import(name: &str, params: String, results: String) -> String {
    format!(r#"(import "ic0" "{name}" (func (param {params}) (result {results})))"#)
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

fn is_address(op: &Operator<'_>, width: u32, address: u64) -> bool {
    match op {
        Operator::I32Const { value } => width == 32 && u64::from(*value as u32) == address,
        Operator::I64Const { value } => width == 64 && *value as u64 == address,
        _ => false,
    }
}

#[test]
fn one_host_process_alternates_profiles_with_guarded_width_correct_startup() {
    for width in [32, 64, 32, 64] {
        let profile = if width == 32 {
            MemoryProfile::Wasm32
        } else {
            MemoryProfile::Wasm64
        };
        let (out, manifest) = transform(&module(width, "", ""), None).unwrap();
        Validator::new_with_features(features())
            .validate_all(&out)
            .unwrap();
        assert_eq!(
            manifest["profile"],
            format!("cdk-rsx-shared-pages-wasm{width}-v2")
        );
        assert_eq!(manifest["pointer_width"], width);
        assert_eq!(manifest["memory64"], width == 64);
        assert_eq!(manifest["address_limit"], profile.address_limit());
        assert_eq!(manifest["platform_format"], profile.platform_format());
        assert!(
            manifest["validator"]
                .as_str()
                .unwrap()
                .starts_with(concat!("cdk-rsx-wasm/", env!("CARGO_PKG_VERSION"), " "))
        );
        assert_eq!(inspect(&out).unwrap()["pointer_width"], width);
        for payload in Parser::new(0).parse_all(&out) {
            if let Payload::DataSection(data) = payload.unwrap() {
                for segment in data {
                    assert!(matches!(segment.unwrap().kind, DataKind::Passive));
                }
            }
        }
        let bodies = operators(&out);
        let reset = &bodies[bodies.len() - 3];
        assert!(is_address(&reset[0], width, 1081344));
        assert!(matches!(reset[1], Operator::I32Const { value: 0 }));
        assert!(is_address(&reset[2], width, 4112));
        assert!(matches!(reset[3], Operator::MemoryFill { mem: 0 }));
        assert!(is_address(&reset[4], width, 1085440));
        assert!(matches!(
            &reset[5..8],
            [
                Operator::I32Const { value: 0 },
                Operator::I32Const { value: 4 },
                Operator::MemoryInit { mem: 0, .. }
            ]
        ));
        let upgrade = bodies.last().unwrap();
        let first_call = upgrade
            .iter()
            .position(|op| matches!(op, Operator::Call { .. }))
            .unwrap();
        let clean = first_call - 10;
        assert!(is_address(&upgrade[clean], width, 31457360));
        assert!(is_address(&upgrade[first_call - 3], width, 31457360));
        assert!(matches!(upgrade[first_call - 1], Operator::I64Store { .. }));
        assert!(upgrade[..clean].iter().all(|op| !matches!(
            op,
            Operator::Call { .. }
                | Operator::MemoryFill { .. }
                | Operator::MemoryInit { .. }
                | Operator::I64Store { .. }
        )));
        let mut sizes = 0;
        for pair in upgrade.windows(2) {
            if matches!(pair[0], Operator::MemorySize { mem: 0 }) {
                sizes += 1;
                assert_eq!(matches!(pair[1], Operator::I64ExtendI32U), width == 32);
            }
        }
        assert_eq!(sizes, 4);
        for (base, words) in [
            (31457280, profile.anchor_words().to_vec()),
            (16777792, profile.provider_words().to_vec()),
            // Current-only provider protection is required even if payload bytes
            // happen to resemble the current anchor at its new address.
            (16777216, vec![(512, 224), (520, 1)]),
        ] {
            for (offset, expected) in words {
                assert!(upgrade[..clean].windows(4).any(|ops| {
                    is_address(&ops[0], width, base) && matches!(&ops[1..],
                        [Operator::I64Load { memarg }, Operator::I64Const { value }, Operator::I64Ne]
                        if memarg.offset == offset as u64 && *value as u64 == expected)
                }), "missing {width}-bit geometry check at {base}+{offset}");
            }
        }
    }
}

#[test]
fn both_import_abis_distinguish_pointer_operands_from_fixed_quantities() {
    for width in [32, 64] {
        let p = if width == 32 { "i32" } else { "i64" };
        for (name, params, results) in [
            ("msg_arg_data_size", "".into(), p.into()),
            ("msg_arg_data_copy", format!("{p} {p} {p}"), "".into()),
            ("call_new", vec![p; 8].join(" "), "".into()),
            ("call_on_cleanup", format!("{p} {p}"), "".into()),
            ("time", "".into(), "i64".into()),
            ("msg_deadline", "".into(), "i64".into()),
            ("msg_cycles_accept128", format!("i64 i64 {p}"), "".into()),
            ("cycles_burn128", format!("i64 i64 {p}"), "".into()),
            ("call_cycles_add128", "i64 i64".into(), "".into()),
            ("cost_call", format!("i64 i64 {p}"), "".into()),
            ("cost_http_request", format!("i64 i64 {p}"), "".into()),
            ("cost_http_request_v2", format!("{p} {p} {p}"), "".into()),
            (
                "cost_sign_with_ecdsa",
                format!("{p} {p} i32 {p}"),
                "i32".into(),
            ),
            ("env_var_name_size", p.into(), p.into()),
            ("env_var_name_copy", vec![p; 4].join(" "), "".into()),
            ("env_var_value_size", format!("{p} {p}"), p.into()),
            ("env_var_value_copy", vec![p; 5].join(" "), "".into()),
            ("performance_counter", "i32".into(), "i64".into()),
            ("global_timer_set", "i64".into(), "i64".into()),
            ("stable64_size", "".into(), "i64".into()),
            ("stable64_grow", "i64".into(), "i64".into()),
            ("stable64_read", "i64 i64 i64".into(), "".into()),
            ("stable64_write", "i64 i64 i64".into(), "".into()),
        ] {
            let import = import(name, params, results);
            transform(&module(width, &import, ""), None)
                .unwrap_or_else(|e| panic!("{width}: {name}: {e}"));
        }
        let other = if width == 32 { "i64" } else { "i32" };
        for (name, params, results) in [
            ("msg_arg_data_size", "".into(), other.into()),
            ("call_new", vec![other; 8].join(" "), "".into()),
            ("call_on_cleanup", format!("{p} {other}"), "".into()),
            ("env_var_name_size", other.into(), p.into()),
            ("time", "".into(), "i32".into()),
            ("msg_cycles_accept128", format!("i32 i64 {p}"), "".into()),
            ("stable64_read", "i32 i64 i64".into(), "".into()),
        ] {
            let import = import(name, params, results);
            assert!(
                transform(&module(width, &import, ""), None).is_err(),
                "accepted {width}: {import}"
            );
        }
    }
}

#[test]
fn unused_integer_globals_preserve_all_constant_bits_on_both_profiles() {
    for width in [32, 64] {
        let extra = format!("(global i{width} (i{width}.const -1))");
        transform(&module(width, "", &extra), None).unwrap();
    }
}

#[test]
fn exact_memory_geometry_and_linker_types_are_required_for_both_profiles() {
    for (width, expected) in [(32, "65535"), (64, "98304")] {
        let raw = source(width, "", "");
        let memory = if width == 32 {
            "memory 481"
        } else {
            "memory i64 481"
        };
        for bad in ["65536", "32768", "98303", ""] {
            assert!(
                transform(
                    &wat::parse_str(
                        raw.replace(&format!("{memory} {expected}"), &format!("{memory} {bad}"))
                    )
                    .unwrap(),
                    None
                )
                .is_err()
            );
        }
        for initial in ["257", "480", "482"] {
            assert!(
                transform(
                    &wat::parse_str(raw.replace(
                        &format!("{memory} {expected}"),
                        &format!(
                            "{} {initial} {expected}",
                            if width == 32 { "memory" } else { "memory i64" }
                        )
                    ))
                    .unwrap(),
                    None
                )
                .is_err()
            );
        }
        let wrong = if width == 32 { "i64" } else { "i32" };
        let bad_globals = raw.replace(
            &format!("(mut i{width}) (i{width}.const 1081344)"),
            &format!("(mut {wrong}) ({wrong}.const 1081344)"),
        );
        assert!(transform(&wat::parse_str(bad_globals).unwrap(), None).is_err());
        // i32.const -1 denotes 0xffffffff, not an offset preceding the statics.
        let offset = raw.replace(
            &format!("(i{width}.const 1085440)"),
            &format!("(i{width}.const -1)"),
        );
        assert!(transform(&wat::parse_str(offset).unwrap(), None).is_err());
        let bad_hook = raw.replace(
            "(param i32) (result i32) i32.const 1",
            "(param i64) (result i64) i64.const 1",
        );
        assert!(transform(&wat::parse_str(bad_hook).unwrap(), None).is_err());
    }
    for raw in [
        "(module (import \"ic0\" \"memory\" (memory 481 65535)))",
        "(module (memory 481 65535) (memory 1 1))",
        "(module (memory 481 65535 shared))",
    ] {
        assert!(transform(&wat::parse_str(raw).unwrap(), None).is_err());
    }
    let mut custom = wasm_encoder::Module::new();
    let mut memory = wasm_encoder::MemorySection::new();
    memory.memory(wasm_encoder::MemoryType {
        minimum: 481,
        maximum: Some(65535),
        memory64: false,
        shared: false,
        page_size_log2: Some(12),
    });
    custom.section(&memory);
    assert!(transform(&custom.finish(), None).is_err());
}

#[test]
fn memory32_profile_diagnostics_reject_on_every_final_artifact_path() {
    for name in [
        page_profile::RESERVATION,
        page_profile::TRANSFORMED,
        "cdk-rsx:page-scopes",
    ] {
        let extra = match name {
            page_profile::RESERVATION => format!(r#"(@custom "{name}" "v1\09" "2162688\0a")"#),
            page_profile::TRANSFORMED => format!(r#"(@custom "{name}" "{{}}")"#),
            _ => format!(r#"(@custom "{name}" "")"#),
        };
        let raw = module(32, "", &extra);
        assert!(
            page_profile::check_final(&raw)
                .unwrap_err()
                .to_string()
                .contains("requires memory64")
        );
        assert!(transform(&raw, None).is_err());
        assert!(inspect(&raw).is_err());
        assert!(cdk_rsx_wasm::check_wire(&raw, b"{}").is_err());
    }
    let raw = module(32, "", r#"(func (export "__cdk_rsx_page_profile_enter"))"#);
    assert!(
        page_profile::check_final(&raw)
            .unwrap_err()
            .to_string()
            .contains("requires memory64")
    );
}

#[test]
fn static_growth_uses_the_reservation_and_resets_only_the_linked_extent() {
    use cdk_rsx_platform::profile::{STACK_SIZE, STATIC_LIMIT};
    for width in [32, 64] {
        for end in [2 * 1024 * 1024 + 16, 10 * 1024 * 1024, STATIC_LIMIT] {
            let raw = source(width, "", "")
                .replace("1085568", &end.to_string())
                .replace("1085456", &end.to_string())
                .replace(
                    &format!("(data (i{width}.const 1085440)"),
                    &format!("(data (i{width}.const {})", end - 4),
                );
            let (_, manifest) = transform(&wat::parse_str(raw).unwrap(), None).unwrap();
            assert_eq!(manifest["startup_reset_bytes"], end - STACK_SIZE);
            assert_eq!(manifest["control_base"], STATIC_LIMIT);
        }
        for end in [STATIC_LIMIT + 16, 30 * 1024 * 1024] {
            let raw = source(width, "", "")
                .replace("1085568", &end.to_string())
                .replace("1085456", &end.to_string());
            assert!(transform(&wat::parse_str(raw).unwrap(), None).is_err());
        }
    }
}
