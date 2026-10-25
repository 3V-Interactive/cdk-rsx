use four_way_instrument::{METHODS, ResponseFormat, TOTALS, instrument};
use wasmparser::{ExternalKind, Operator, Parser, Payload};

fn input(memory64: bool, globals: bool) -> Vec<u8> {
    let address = if memory64 { "i64" } else { "i32" };
    let memory = if memory64 { "i64 1 4" } else { "1 4" };
    let global = if globals {
        "(global (mut i64) (i64.const 713))"
    } else {
        ""
    };
    wat::parse_str(format!(
        r#"(module
        (import "ic0" "performance_counter" (func $counter (param i32) (result i64)))
        (import "ic0" "msg_reply_data_append" (func $append (param {address} {address})))
        (import "ic0" "msg_reply" (func $reply))
        (memory (export "memory") {memory})
        {global}
        (data ({address}.const 31) "unchanged active data")
        (data "unchanged passive data")
        (func (export "canister_update measure") i32.const 0 call $counter drop call $reply)
        (func (export "canister_update benchmark_warmup") call $reply)
        (func (export "canister_query existing") call $reply)
    )"#
    ))
    .unwrap()
}

#[test]
fn preserves_original_bodies_data_and_exports_for_both_widths() {
    for memory64 in [false, true] {
        for globals in [false, true] {
            let raw = input(memory64, globals);
            let (out, receipt) = instrument(&raw, ResponseFormat::ReferenceCandid).unwrap();
            assert_eq!(receipt["memory64"], memory64);
            assert_eq!(receipt["original_functions"], 3);
            let mut bodies = Vec::new();
            let mut old_bodies = Vec::new();
            let mut old_data = Vec::new();
            let mut new_data = Vec::new();
            let mut exports = Vec::new();
            let mut saved_globals = 0;
            for p in Parser::new(0).parse_all(&raw) {
                match p.unwrap() {
                    Payload::CodeSectionEntry(b) => old_bodies
                        .push(raw[b.range().start as usize..b.range().end as usize].to_vec()),
                    Payload::DataSection(r) => {
                        old_data.extend(r.into_iter().map(|d| d.unwrap().data.to_vec()))
                    }
                    _ => {}
                }
            }
            for p in Parser::new(0).parse_all(&out) {
                match p.unwrap() {
                    Payload::CodeSectionEntry(b) => bodies.push(b),
                    Payload::DataSection(r) => {
                        new_data.extend(r.into_iter().map(|d| d.unwrap().data.to_vec()))
                    }
                    Payload::ExportSection(r) => exports.extend(r.into_iter().map(Result::unwrap)),
                    Payload::GlobalSection(r) => saved_globals = r.count(),
                    _ => {}
                }
            }
            assert_eq!(old_data, new_data);
            assert_eq!(saved_globals, 6 + u32::from(globals));
            assert_eq!(bodies.len(), 6);
            for (old, body) in old_bodies.iter().zip(&bodies) {
                assert_eq!(
                    old,
                    &out[body.range().start as usize..body.range().end as usize]
                );
            }
            for (offset, name) in METHODS.into_iter().enumerate() {
                let e = exports.iter().find(|e| e.name == name).unwrap();
                assert_eq!(e.kind, ExternalKind::Func);
                assert_eq!(e.index, 6 + offset as u32);
            }
            assert_eq!(
                exports
                    .iter()
                    .find(|e| e.name == "canister_query existing")
                    .unwrap()
                    .index,
                5
            );
            assert_eq!(exports.iter().find(|e| e.name == TOTALS).unwrap().index, 8);
            assert_eq!(
                exports
                    .iter()
                    .filter(|e| e.name.starts_with("__benchmark_"))
                    .count(),
                6
            );
            for (index, body) in bodies[3..5].iter().enumerate() {
                let ops = body
                    .get_operators_reader()
                    .unwrap()
                    .into_iter()
                    .map(Result::unwrap)
                    .collect::<Vec<_>>();
                assert!(
                    matches!(ops[0], Operator::Call { function_index } if function_index == 3 + index as u32)
                );
                assert!(matches!(ops[1], Operator::I32Const { value: 0 }));
                assert!(matches!(ops[2], Operator::Call { function_index: 0 }));
                assert_eq!(ops.len(), 13);
                assert!(
                    ops.iter().all(|op| matches!(
                        op,
                        Operator::Call { .. }
                            | Operator::I32Const { .. }
                            | Operator::I64Const { .. }
                            | Operator::GlobalGet { .. }
                            | Operator::GlobalSet { .. }
                            | Operator::I64Add
                            | Operator::End
                    )),
                    "observer wrapper must not access memory or invoke helpers"
                );
            }
            let ops = bodies[5]
                .get_operators_reader()
                .unwrap()
                .into_iter()
                .map(Result::unwrap)
                .collect::<Vec<_>>();
            assert_eq!(
                ops.iter()
                    .filter(|op| matches!(op, Operator::MemoryGrow { .. }))
                    .count(),
                1
            );
            assert_eq!(
                ops.iter()
                    .filter(|op| matches!(op, Operator::I64Store { .. }))
                    .count(),
                7
            );
            assert_eq!(
                ops.iter()
                    .filter(|op| matches!(op, Operator::I32Store { .. }))
                    .count(),
                1
            );
            let calls = ops
                .iter()
                .filter_map(|op| match op {
                    Operator::Call { function_index } => Some(*function_index),
                    _ => None,
                })
                .collect::<Vec<_>>();
            assert_eq!(
                calls,
                [1, 2],
                "query must only append reply and reply, never execute measured methods"
            );
            assert!(
                instrument(&out, ResponseFormat::ReferenceCandid).is_err(),
                "instrumentation must reject repeated wrapping"
            );
        }
    }
}

#[test]
fn rejects_missing_method_import_or_wrong_function_signature() {
    let source = r#"(module
        (import "ic0" "performance_counter" (func (param i32) (result i64)))
        (import "ic0" "msg_reply_data_append" (func (param i32 i32)))
        (import "ic0" "msg_reply" (func))
        (memory 1)
        (func (export "canister_update measure"))
        (func (export "canister_update benchmark_warmup"))
    )"#;
    for broken in [
        source.replace("canister_update measure", "canister_update other"),
        source.replace("performance_counter", "other_counter"),
        source.replace(
            "(export \"canister_update measure\")",
            "(export \"canister_update measure\") (param i32)",
        ),
        source.replace("(param i32 i32)", "(param i64 i64)"),
    ] {
        assert!(
            instrument(
                &wat::parse_str(broken).unwrap(),
                ResponseFormat::ReferenceCandid
            )
            .is_err()
        );
    }
}

#[test]
fn several_business_exports_share_counters_and_reject_duplicates() {
    let raw = wat::parse_str(
        r#"(module
        (import "ic0" "performance_counter" (func $counter (param i32) (result i64)))
        (import "ic0" "msg_reply_data_append" (func (param i64 i64)))
        (import "ic0" "msg_reply" (func $reply))
        (memory i64 1)
        (func (export "canister_update transfer") call $reply)
        (func (export "canister_update checkout") call $reply)
        (func (export "canister_update preview") call $reply)
        (func (export "canister_update benchmark_warmup") call $reply)
    )"#,
    )
    .unwrap();
    let business = [
        "canister_update transfer",
        "canister_update checkout",
        "canister_update preview",
    ];
    let (out, receipt) =
        four_way_instrument::instrument_methods(&raw, &business, METHODS[1], ResponseFormat::Wire)
            .unwrap();
    assert_eq!(receipt["original_functions"], 4);
    let mut bodies = Vec::new();
    for p in Parser::new(0).parse_all(&out) {
        if let Payload::CodeSectionEntry(body) = p.unwrap() {
            bodies.push(body);
        }
    }
    assert_eq!(bodies.len(), 9);
    for (i, body) in bodies[4..8].iter().enumerate() {
        let globals = body
            .get_operators_reader()
            .unwrap()
            .into_iter()
            .filter_map(|op| match op.unwrap() {
                Operator::GlobalSet { global_index } => Some(global_index),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(globals, if i == 3 { vec![5, 3, 4] } else { vec![2, 0, 1] });
    }
    assert!(
        four_way_instrument::instrument_methods(&raw, &[], METHODS[1], ResponseFormat::Wire)
            .is_err()
    );
    assert!(
        four_way_instrument::instrument_methods(
            &raw,
            &[business[0], business[0]],
            METHODS[1],
            ResponseFormat::Wire
        )
        .is_err()
    );
    assert!(
        four_way_instrument::instrument_methods(
            &raw,
            &[METHODS[1]],
            METHODS[1],
            ResponseFormat::Wire
        )
        .is_err()
    );
    assert!(
        four_way_instrument::instrument_methods(
            &raw,
            &["canister_update missing"],
            METHODS[1],
            ResponseFormat::Wire
        )
        .is_err()
    );
}

#[test]
fn wire_query_uses_six_bounded_unsigned_varint_loops_at_either_address_width() {
    for memory64 in [false, true] {
        let (out, receipt) = instrument(&input(memory64, false), ResponseFormat::Wire).unwrap();
        assert_eq!(receipt["response_protocol"], "wire");
        let bodies: Vec<_> = Parser::new(0)
            .parse_all(&out)
            .filter_map(|p| match p.unwrap() {
                Payload::CodeSectionEntry(body) => Some(body),
                _ => None,
            })
            .collect();
        let ops: Vec<_> = bodies
            .last()
            .unwrap()
            .get_operators_reader()
            .unwrap()
            .into_iter()
            .map(Result::unwrap)
            .collect();
        assert_eq!(
            ops.iter()
                .filter(|op| matches!(op, Operator::Loop { .. }))
                .count(),
            6
        );
        assert_eq!(
            ops.iter()
                .filter(|op| matches!(op, Operator::I32Store8 { .. }))
                .count(),
            6
        );
        assert!(
            !ops.iter()
                .any(|op| matches!(op, Operator::I64Store { .. } | Operator::I32Store { .. }))
        );
        assert_eq!(
            ops.iter()
                .filter(|op| matches!(op, Operator::I64ShrU))
                .count(),
            6
        );
        let globals: Vec<_> = ops
            .iter()
            .filter_map(|op| match op {
                Operator::GlobalGet { global_index } => Some(*global_index),
                _ => None,
            })
            .collect();
        assert_eq!(globals, [0, 1, 2, 3, 4, 5]);
    }
}

#[test]
fn observer_metadata_and_decoder_use_the_typed_native_contract() {
    let schema = four_way_instrument::observer_wire_interface();
    assert_eq!(
        schema["methods"][0]["response"],
        serde_json::json!({"k":"array","max":6,"item":{"k":"u","bits":64}})
    );
    for value in [0, 127, 128, 16384, u64::MAX] {
        let totals: four_way_instrument::ObserverTotals = [value, 0, 1, 128, u64::MAX, 99];
        let bytes = cdk_rsx_wire::encode(&totals, cdk_rsx_wire::DEFAULT_LIMITS).unwrap();
        assert_eq!(four_way_instrument::decode_totals(&bytes).unwrap(), totals);
        assert!(four_way_instrument::decode_totals(&[bytes, vec![0]].concat()).is_err());
    }
}
