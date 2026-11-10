//! A deterministic source-known API population, shared by native and Wasm builds.
use std::{collections::BTreeSet, env, fs, path::PathBuf};

fn fields(index: usize) -> Vec<(String, String)> {
    (0..index % 10 + 1)
        .map(|position| {
            let kind = (index * 7 + index / 10 + position * 3) % 10;
            let ty = match kind {
                0 => "u8".into(),
                1 => "u16".into(),
                2 => "u32".into(),
                3 => "u64".into(),
                4 => "u128".into(),
                5 => "i64".into(),
                6 => "bool".into(),
                7 => format!("[u8; {}]", 1 + (index * 3 + position * 5) % 24),
                8 => format!("Bytes<{}>", 32 + index % 4 * 16),
                9 => format!("Text<{}>", 24 + index % 4 * 8),
                _ => unreachable!(),
            };
            (format!("field{position:02}"), ty)
        })
        .collect()
}

fn reply_fields(index: usize) -> Vec<(&'static str, String, String)> {
    let ordinal = index + 1;
    let marker = || {
        (
            "marker",
            format!("[u8; {}]", 1 + index % 16),
            format!("[{}; {}]", index, 1 + index % 16),
        )
    };
    let checksum = || ("checksum", "u64".into(), "checksum".into());
    let code = || ("code", "u16".into(), format!("{ordinal}"));
    let sample = || ("sample", "Bytes<16>".into(), "&sample".into());
    let label = || ("label", "Text<16>".into(), "label".into());
    match index % 6 {
        0 => vec![checksum(), code(), marker()],
        1 => vec![code(), checksum(), sample()],
        2 => vec![marker(), label(), checksum()],
        3 => vec![
            sample(),
            checksum(),
            ("accepted", "bool".into(), "checksum & 1 == 0".into()),
            label(),
        ],
        4 => vec![
            ("negative", "i64".into(), format!("-{ordinal}")),
            (
                "total",
                "u128".into(),
                format!("(u128::from(checksum) << 64) | {ordinal}"),
            ),
            checksum(),
            marker(),
        ],
        5 => vec![label(), marker(), sample(), checksum()],
        _ => unreachable!(),
    }
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let count = if env::var_os("CARGO_FEATURE_METHODS_100").is_some() {
        100
    } else if env::var_os("CARGO_FEATURE_METHODS_10").is_some() {
        10
    } else if env::var_os("CARGO_FEATURE_METHODS_1").is_some() {
        1
    } else {
        0
    };
    // Ignore message/field names: every ordered carrier layout is itself unique.
    let layouts = (0..100)
        .map(|index| {
            fields(index)
                .into_iter()
                .map(|(_, ty)| ty)
                .collect::<Vec<_>>()
        })
        .collect::<BTreeSet<_>>();
    assert_eq!(layouts.len(), 100, "every request layout must be distinct");
    let mut source = format!("pub const METHOD_COUNT: usize = {count};\n");
    let mut manifests = Vec::new();
    for index in 0..count {
        let ordinal = index + 1;
        let request = format!("Request{ordinal:03}");
        let reply = format!("Reply{ordinal:03}");
        let method = format!("method{ordinal:03}");
        let arguments = fields(index);
        let responses = reply_fields(index);
        source.push_str(&format!(
            "#[cdk_rsx::tripwire::message]\npub struct {request} {{\n"
        ));
        for (name, ty) in &arguments {
            source.push_str(&format!("    {name}: {ty},\n"));
        }
        source.push_str("}\n");
        source.push_str(&format!(
            "#[cdk_rsx::tripwire::message]\npub struct {reply} {{\n"
        ));
        for (name, ty, _) in &responses {
            source.push_str(&format!("    {name}: {ty},\n"));
        }
        source.push_str("}\n");
        source.push_str(&format!(
            "#[cfg_attr(target_family = \"wasm\", cdk_rsx::update(tripwire, max_arg_bytes = crate::REQUEST_LIMIT))]\nfn {method}(request: {request}<'_>) -> Vec<u8> {{\n    let mut checksum = crate::INITIAL ^ {ordinal};\n"
        ));
        for (name, ty) in &arguments {
            let expression = if ty.starts_with("Bytes") {
                format!("crate::bytes(checksum, request.{name}().expect(\"selected bytes\"))")
            } else if ty.starts_with("Text") {
                format!("crate::text(checksum, request.{name}().expect(\"selected text\"))")
            } else if ty.starts_with('[') {
                format!("crate::mix(checksum, &request.{name}())")
            } else if ty == "bool" {
                format!("crate::mix(checksum, &[u8::from(request.{name}().expect(\"boolean\"))])")
            } else {
                format!("crate::mix(checksum, &request.{name}().to_le_bytes())")
            };
            source.push_str(&format!("    checksum = {expression};\n"));
        }
        if responses.iter().any(|(name, _, _)| *name == "sample") {
            source.push_str("    let sample = checksum.to_le_bytes();\n");
        }
        if responses.iter().any(|(name, _, _)| *name == "label") {
            source.push_str("    let label_bytes = crate::hex(checksum);\n    let label = core::str::from_utf8(&label_bytes).expect(\"ASCII hex\");\n");
        }
        source.push_str(&format!("    let reply = {reply}Args {{\n"));
        for (name, _, value) in &responses {
            source.push_str(&format!("        {name}: {value},\n"));
        }
        source.push_str("    };\n");
        if index % 2 == 0 {
            source.push_str("    reply.encode().expect(\"small generated reply\")\n}\n");
        } else {
            source.push_str("    let mut storage = [0; 128];\n    reply.encode_into(&mut storage).expect(\"small generated reply\").to_vec()\n}\n");
        }
        manifests.push(format!("serde_json::json!({{\"method\":\"{method}\",\"ordinal\":{ordinal},\"builder\":\"{}\",\"request\":{{\"descriptor\":{request}::DESCRIPTOR,\"schema\":{request}::SCHEMA}},\"response\":{{\"descriptor\":{reply}::DESCRIPTOR,\"schema\":{reply}::SCHEMA}}}})", if index % 2 == 0 {"encode"} else {"encode_into"}));
    }
    source.push_str(&format!(
        "#[cfg(not(target_family = \"wasm\"))]\npub fn layout_manifest() -> serde_json::Value {{\n    let methods: Vec<serde_json::Value> = vec![{}];\n    serde_json::json!({{\"format\":\"tripwire-methods-layout-v1\",\"method_count\":METHOD_COUNT,\"request_limit\":REQUEST_LIMIT,\"methods\":methods}})\n}}\n",
        manifests.join(",\n")
    ));
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("methods.rs"),
        source,
    )
    .unwrap();
}
