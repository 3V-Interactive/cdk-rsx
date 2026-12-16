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
fn cli_rejects_url_delimiters_and_escapes_apostrophes_in_output_stems() {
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
    for stem in ["build#123", "build?123", "build%23", "build\t123"] {
        let rejected = std::process::Command::new(env!("CARGO_BIN_EXE_cdk-rsx-wasm"))
            .arg("wire-bindings")
            .arg(&interface)
            .arg(directory.join(format!("{stem}.wire.ts")))
            .output()
            .unwrap();
        assert!(!rejected.status.success(), "{stem:?}");
        assert!(String::from_utf8_lossy(&rejected.stderr).contains("Wire filename stem"));
        assert_eq!(std::fs::read_dir(&directory).unwrap().count(), 1);
    }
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
    let client = std::fs::read_to_string(directory.join("team's.wire.ts")).unwrap();
    let adapter = std::fs::read_to_string(directory.join("team's.wire.runtime.mts")).unwrap();
    let codec = std::fs::read_to_string(directory.join("team's.wire.codec.mts")).unwrap();
    cdk_rsx_wasm::command(&["wire-runtime".into(), directory.to_str().unwrap().into()]).unwrap();
    let generic = std::fs::read_to_string(directory.join("wire-codec.mts")).unwrap();
    std::fs::remove_dir_all(&directory).unwrap();
    let prefix = "import {createPayloadCodec as upstreamPayloadCodec, WireError} from ";
    let import = adapter
        .lines()
        .find_map(|line| line.strip_prefix(prefix))
        .unwrap();
    let module: String = serde_json::from_str(import.strip_suffix(';').unwrap()).unwrap();
    assert!(client.contains(r#"from "./team's.wire.runtime.mjs""#));
    assert_eq!(module, "./team's.wire.codec.mjs");
    assert_eq!(codec, cdk_rsx_wire::typescript::codec_runtime());
    assert_eq!(generic, codec);
}

#[cfg(unix)]
#[test]
fn cli_rejects_a_node_executable_that_changes_during_transformation() {
    use std::{fs, os::unix::fs::PermissionsExt, process::Command};

    let directory = std::env::temp_dir().join(format!(
        "cdk-rsx-wire-node-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&directory).unwrap();
    let node = directory.join("node");
    fs::write(
        &node,
        r#"#!/bin/sh
if [ "$1" = -p ]; then
    printf '["%s","v24.0.0"]\n' "$0"
else
    cat
    printf '# changed\n' >> "$0"
fi
"#,
    )
    .unwrap();
    fs::set_permissions(&node, fs::Permissions::from_mode(0o700)).unwrap();
    let generated = directory.join("generated");
    let result = Command::new(env!("CARGO_BIN_EXE_cdk-rsx-wasm"))
        .arg("wire-runtime-js")
        .arg(&generated)
        .arg("--node")
        .arg(&node)
        .output()
        .unwrap();
    let published =
        generated.join("wire-runtime.mjs").exists() || generated.join("wire-codec.mjs").exists();
    fs::remove_dir_all(&directory).unwrap();
    assert!(!result.status.success());
    assert!(
        String::from_utf8_lossy(&result.stderr).contains("Node executable changed"),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(!published);
}
