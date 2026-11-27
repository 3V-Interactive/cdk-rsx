use cdk_rsx_wasm::page_profile::instrument;

const BASE: &str = r#"(module
  (import "ic0" "msg_reply_data_append" (func $append (param i64 i64)))
  (import "ic0" "msg_reply" (func $reply))
  (import "ic0" "msg_cycles_available128" (func $out128 (param i64)))
  (memory i64 34 98304)
  (func (export "__cdk_rsx_page_profile_scratch_base") (result i64) (i64.const 65536))
  (func (export "__cdk_rsx_page_profile_scratch_len") (result i64) (i64.const 2162688))
  (func $enter (export "__cdk_rsx_page_profile_enter") (param i32) (result i32) (i32.const 0))
  (func $exit (export "__cdk_rsx_page_profile_exit") (param i32))
  (@custom "cdk-rsx:page-reservation" "v1\092162688\0a")
  (@custom "cdk-rsx:page-scopes" "32\09fixture.outer\0a")
  (func (export "canister_update test") (local $token i32)
    (local.set $token (call $enter (i32.const 32)))
    (i64.store (i64.const 4095) (i64.const 4))
    (drop (i64.load (i64.const 4095)))
    (v128.store (i64.const 8191) (v128.const i32x4 1 2 3 4))
    (drop (v128.load8_lane 3 (i64.const 8191) (v128.const i32x4 0 0 0 0)))
    (memory.copy (i64.const 16383) (i64.const 4095) (i64.const 16))
    (memory.fill (i64.const 20479) (i32.const 1) (i64.const 16))
    (memory.init $data (i64.const 24575) (i32.const 0) (i32.const 1))
    (drop (memory.grow (i64.const 0)))
    (call $exit (local.get $token))
    (call $append (i64.const 0) (i64.const 1)) (call $reply))
  (data $data "x")
)"#;

#[test]
fn rewrites_scalar_simd_bulk_and_preserves_geometry() {
    let raw = wat::parse_str(BASE).unwrap();
    let (out, receipt) = instrument(&raw).unwrap();
    assert!(out.len() > raw.len());
    assert_eq!(receipt["metric_count"], 14);
    assert_eq!(receipt["record_words"], 1835);
    assert_eq!(receipt["opcode_sites"]["MemoryInit"], 1);
    assert_eq!(receipt["opcode_sites"]["MemoryCopy"], 1);
    assert_eq!(receipt["opcode_sites"]["V128Load8Lane"], 1);
    assert!(receipt["app_memory_geometry_unchanged"].as_bool().unwrap());
    assert_eq!(receipt["scopes"][0]["label"], "fixture.outer");
    cdk_rsx_wasm::page_profile::check_final(&out).unwrap();
}

#[test]
fn final_packaging_requires_the_transform_and_keeps_query_out_of_wire() {
    use wasm_encoder::Section;
    let mut raw = wat::parse_str(BASE).unwrap();
    assert!(cdk_rsx_wasm::page_profile::check_final(&raw).is_err());
    assert!(
        cdk_rsx_wasm::transform(&raw, None)
            .unwrap_err()
            .to_string()
            .contains("profile-pages")
    );
    let did = br#"{"format":"cdk-rsx-wire-v1","encoding":"postcard","types":{},"methods":[{"name":"test","mode":"update","request":{"k":"extension-tuple","items":[],"extensions":[]},"response":{"k":"extension-tuple","items":[{"k":"unit"}],"extensions":[]},"requestBytes":2097152,"responseBytes":2097152,"requestAllocation":33554432,"responseAllocation":33554432,"requestNodes":1048576,"responseNodes":1048576,"requestDepth":64,"responseDepth":64}],"constructor":null}"#;
    wasm_encoder::CustomSection {
        name: cdk_rsx_wasm::WIRE_NAME.into(),
        data: (&did[..]).into(),
    }
    .append_to(&mut raw);
    assert!(cdk_rsx_wasm::check_wire(&raw, did).is_err());
    let (mut out, _) = instrument(&raw).unwrap();
    cdk_rsx_wasm::check_wire(&out, did).unwrap();
    assert!(
        cdk_rsx_wasm::check_wire(
            &out,
            br#"{"format":"cdk-rsx-wire-v1","encoding":"postcard","types":{},"methods":[{"name":"test","mode":"update","request":{"k":"extension-tuple","items":[],"extensions":[]},"response":{"k":"extension-tuple","items":[{"k":"unit"}],"extensions":[]},"requestBytes":2097152,"responseBytes":2097152,"requestAllocation":33554432,"responseAllocation":33554432,"requestNodes":1048576,"responseNodes":1048576,"requestDepth":64,"responseDepth":64},{"name":"__cdk_rsx_page_profile","mode":"query","request":{"k":"extension-tuple","items":[],"extensions":[]},"response":{"k":"extension-tuple","items":[{"k":"unit"}],"extensions":[]},"requestBytes":2097152,"responseBytes":2097152,"requestAllocation":33554432,"responseAllocation":33554432,"requestNodes":1048576,"responseNodes":1048576,"requestDepth":64,"responseDepth":64}],"constructor":null}"#
        )
        .is_err()
    );
    wasm_encoder::CustomSection {
        name: cdk_rsx_wasm::page_profile::TRANSFORMED.into(),
        data: (&b"{}"[..]).into(),
    }
    .append_to(&mut out);
    assert!(
        cdk_rsx_wasm::page_profile::check_final(&out)
            .unwrap_err()
            .to_string()
            .contains("duplicate")
    );
}

#[test]
fn rejects_absent_reservation_and_conflicting_labels() {
    let no_reservation = BASE.replace(
        "(@custom \"cdk-rsx:page-reservation\" \"v1\\092162688\\0a\")",
        "",
    );
    let err = instrument(&wat::parse_str(no_reservation).unwrap()).unwrap_err();
    assert!(err.to_string().contains("reservation"));
    let conflict = BASE.replace(
        "32\\09fixture.outer\\0a",
        "32\\09fixture.outer\\0a32\\09different\\0a",
    );
    assert!(
        instrument(&wat::parse_str(conflict).unwrap())
            .unwrap_err()
            .to_string()
            .contains("conflicting")
    );
}

#[test]
fn rejects_imported_function_table_bypass() {
    let raw = BASE.replace(
        "(memory i64 34 98304)",
        "(memory i64 34 98304) (table i64 1 funcref) (elem (i64.const 0) $out128)",
    );
    let err = instrument(&wat::parse_str(raw).unwrap()).unwrap_err();
    assert!(err.to_string().contains("imported function table"));
}

#[test]
fn rejects_unbounded_and_overlarge_memory_and_bad_marker() {
    for bad in ["(memory i64 34)", "(memory i64 34 98305)"] {
        let raw = BASE.replace("(memory i64 34 98304)", bad);
        assert!(instrument(&wat::parse_str(raw).unwrap()).is_err());
    }
    let bad = BASE.replace(
        "(func $exit (export \"__cdk_rsx_page_profile_exit\") (param i32))",
        "(func $exit (export \"__cdk_rsx_page_profile_exit\") (param i64))",
    );
    // This change also invalidates the original call type; rejection is before rewrite.
    assert!(instrument(&wat::parse_str(bad).unwrap()).is_err());
}

#[test]
fn rejects_a_second_instrumentation_pass() {
    let (out, _) = instrument(&wat::parse_str(BASE).unwrap()).unwrap();
    assert!(
        instrument(&out)
            .unwrap_err()
            .to_string()
            .contains("already")
    );
}
