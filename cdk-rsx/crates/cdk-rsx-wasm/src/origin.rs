//! Exact coordinates between compiler DWARF and the installed SDK artifact.
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::ops::Range;
use wasmparser::{Parser, Payload, TypeRef};

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

struct Layout {
    imports: u32,
    code: usize,
    bodies: Vec<Range<usize>>,
}

fn layout(bytes: &[u8]) -> Result<Layout> {
    let mut result = Layout {
        imports: 0,
        code: 0,
        bodies: Vec::new(),
    };
    for payload in Parser::new(0).parse_all(bytes) {
        match payload? {
            Payload::ImportSection(reader) => {
                for import in reader.into_imports() {
                    if matches!(import?.ty, TypeRef::Func(_)) {
                        result.imports += 1;
                    }
                }
            }
            Payload::CodeSectionStart {
                unchecked_range, ..
            } => result.code = unchecked_range.start as usize,
            Payload::CodeSectionEntry(body) => {
                let range = body.range();
                result.bodies.push(range.start as usize..range.end as usize);
            }
            _ => {}
        }
    }
    ensure!(result.code != 0, "missing Code section");
    Ok(result)
}

/// Verify that objcopy removed only DWARF custom sections. In particular, the
/// name section, IC metadata, data and every executable byte must survive.
pub fn verify_debug_strip(raw: &[u8], stripped: &[u8]) -> Result<()> {
    let mut expected = raw.get(..8).context("Wasm header")?.to_vec();
    let mut previous = 8;
    let mut debug = 0;
    for payload in Parser::new(0).parse_all(raw) {
        let payload = payload?;
        if let Some((_, range)) = payload.as_section() {
            let is_debug = matches!(&payload, Payload::CustomSection(reader)
                if reader.name().starts_with(".debug_") || reader.name().starts_with(".zdebug_"));
            if is_debug {
                debug += 1;
            } else {
                expected.extend_from_slice(&raw[previous..range.end as usize]);
            }
            previous = range.end as usize;
        }
    }
    ensure!(debug != 0, "debug artifact contains no DWARF sections");
    ensure!(
        expected == stripped,
        "strip-debug changed non-DWARF section bytes"
    );
    Ok(())
}

/// Existing function indices and body bytes are invariant under `transform`.
/// Body starts and Code payload starts are not: appending three functions can
/// grow the function-count LEB, including at the 127/128 boundary.
pub fn sdk_origin_map(raw: &[u8], installed: &[u8]) -> Result<Value> {
    let source = layout(raw)?;
    let target = layout(installed)?;
    ensure!(source.imports == target.imports, "function imports changed");
    ensure!(
        target.bodies.len() == source.bodies.len() + 3,
        "SDK prepare must append exactly three functions"
    );
    let mut functions = Vec::new();
    for (index, body) in target.bodies.iter().enumerate() {
        let mut row = json!({
            "function_index": target.imports + u32::try_from(index)?,
            "installed_body_start": body.start.to_string(),
            "installed_body_end": body.end.to_string(),
            "installed_code_relative_start": (body.start - target.code).to_string(),
            "body_sha256": hash(&installed[body.clone()]),
        });
        if let Some(original) = source.bodies.get(index) {
            ensure!(
                raw[original.clone()] == installed[body.clone()],
                "SDK changed original function body {}",
                target.imports + u32::try_from(index)?
            );
            row["kind"] = json!("rust");
            row["raw_body_start"] = json!(original.start.to_string());
            row["raw_body_end"] = json!(original.end.to_string());
            row["raw_code_relative_start"] = json!((original.start - source.code).to_string());
        } else {
            row["kind"] = json!("sdk-generated");
            row["name"] = json!(
                [
                    "reset-and-replay-statics",
                    "canister-init",
                    "canister-post-upgrade"
                ][index - source.bodies.len()]
            );
        }
        functions.push(row);
    }
    Ok(json!({
        "format": "cdk-rsx-sdk-origin-v1",
        "raw_sha256": hash(raw),
        "installed_sha256": hash(installed),
        "raw_code_section_offset": source.code.to_string(),
        "installed_code_section_offset": target.code.to_string(),
        "body_offset_base": "FunctionBody.range().start (includes local declarations)",
        "dwarf_pc_base": "Code section payload start (includes function-count LEB)",
        "functions": functions,
    }))
}
