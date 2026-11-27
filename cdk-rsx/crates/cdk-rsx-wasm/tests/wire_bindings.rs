use serde_json::json;

#[test]
fn selecting_runtime_import_preserves_serde_labels() {
    let interface = json!({"format":"cdk-rsx-wire-v1","encoding":"postcard","constructor":null,
        "types":{"Record":{"k":"record","fields":[{"name":"./wire-runtime.mjs","value":{"k":"u","bits":64}}]}},
        "methods":[{"name":"read","mode":"query","request":{"k":"extension-tuple","items":[],"extensions":[]},"response":{"k":"extension-tuple","items":[{"k":"ref","name":"Record"}],"extensions":[]},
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

#[test]
fn cli_escapes_apostrophe_bearing_output_stems() {
    let directory = std::env::temp_dir().join(format!(
        "cdk-rsx-wire-quotes-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&directory).unwrap();
    let interface = directory.join("interface.json");
    std::fs::write(
        &interface,
        serde_json::to_vec(&json!({
            "format":"cdk-rsx-wire-v1", "encoding":"postcard", "constructor":null,
            "types":{}, "methods":[]
        }))
        .unwrap(),
    )
    .unwrap();
    let result = std::process::Command::new(env!("CARGO_BIN_EXE_cdk-rsx-wasm"))
        .arg("wire-bindings")
        .arg(&interface)
        .arg(directory.join("team's.wire.ts"))
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let adapter = std::fs::read_to_string(directory.join("team's.wire.runtime.mts")).unwrap();
    let codec_exists = directory.join("team's.wire.codec.mts").is_file();
    std::fs::remove_dir_all(&directory).unwrap();
    let prefix = "import {createPayloadCodec as upstreamPayloadCodec, WireError} from ";
    let import = adapter
        .lines()
        .find_map(|line| line.strip_prefix(prefix))
        .unwrap();
    let module: String = serde_json::from_str(import.strip_suffix(';').unwrap()).unwrap();
    assert_eq!(module, "./team's.wire.codec.mjs");
    assert!(codec_exists);
}
