use serde_json::json;

#[test]
fn selecting_runtime_import_preserves_serde_labels() {
    let interface = json!({"format":"cdk-rsx-wire-v1","encoding":"postcard","constructor":null,
        "types":{"Record":{"k":"record","fields":[{"name":"./wire-runtime.mjs","value":{"k":"u","bits":64}}]}},
        "methods":[{"name":"read","mode":"query","request":{"k":"unit"},"response":{"k":"ref","name":"Record"},
            "requestBytes":256,"responseBytes":256,"requestAllocation":4096,"responseAllocation":4096,
            "requestNodes":64,"responseNodes":64,"requestDepth":16,"responseDepth":16}]});
    let output = cdk_rsx_wasm::wire_bindings_with_runtime(
        &serde_json::to_vec(&interface).unwrap(),
        "./custom.runtime.mjs",
    )
    .unwrap();
    assert!(output.contains("from \"./custom.runtime.mjs\""));
    assert!(output.contains("readonly \"./wire-runtime.mjs\": bigint"));
    assert!(!output.contains("readonly \"./custom.runtime.mjs\""));
}
