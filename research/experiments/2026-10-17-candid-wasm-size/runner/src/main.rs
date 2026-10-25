use anyhow::{Context, Result, ensure};
use candid::Principal;
use pocket_ic::{CanisterInstallMode, PocketIc};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, env, fs, path::Path};
use wasmparser::{KnownCustom, Name, Parser, Payload};

fn analyze(bytes: &[u8]) -> Result<Value> {
    let mut sections = BTreeMap::<u8, usize>::new();
    let mut custom = BTreeMap::new();
    let mut names = BTreeMap::new();
    let mut imported = 0u32;
    let mut replica_code_body_bytes = 0u32;
    let mut functions = Vec::new();
    let mut methods = Vec::new();
    for payload in Parser::new(0).parse_all(bytes) {
        let payload = payload?;
        if let Some((id, range)) = payload.as_section() {
            *sections.entry(id).or_default() += usize::try_from(range.end - range.start)?;
        }
        match payload {
            Payload::CodeSectionStart { size, .. } => replica_code_body_bytes = size,
            Payload::ImportSection(reader) => {
                for import in reader.into_imports() {
                    if matches!(import?.ty, wasmparser::TypeRef::Func(_)) {
                        imported += 1;
                    }
                }
            }
            Payload::CodeSectionEntry(body) => {
                let range = body.range();
                functions.push((
                    imported + functions.len() as u32,
                    usize::try_from(range.end - range.start)?,
                ));
            }
            Payload::ExportSection(reader) => {
                for export in reader {
                    let export = export?;
                    if let Some((kind, method)) = export.name.split_once(' ') {
                        if matches!(
                            kind,
                            "canister_query" | "canister_update" | "canister_composite_query"
                        ) {
                            methods.push(method.to_string());
                        }
                    }
                }
            }
            Payload::CustomSection(reader) => {
                custom.insert(reader.name().to_string(), reader.data().len());
                if let KnownCustom::Name(subsections) = reader.as_known() {
                    for subsection in subsections {
                        if let Name::Function(map) = subsection? {
                            for entry in map {
                                let entry = entry?;
                                names.insert(entry.index, entry.name.to_string());
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    functions.sort_by_key(|(_, len)| std::cmp::Reverse(*len));
    let mut categories = BTreeMap::<&str, usize>::new();
    for (index, len) in &functions {
        let name = names.get(index).map(String::as_str).unwrap_or("");
        // Name-based attribution, not a causal decomposition; compiler inlining
        // can put upstream code inside a function named for the fixture.
        let category = if name.contains("deserialize")
            || name.contains("Deserializer")
            || name.contains("Visitor")
        {
            "deserialize_or_visitor"
        } else if name.contains("candid") {
            "candid_or_fixture"
        } else if name.contains("cdk_rsx") {
            "sdk"
        } else {
            "other"
        };
        *categories.entry(category).or_default() += len;
    }
    Ok(json!({
        "bytes": bytes.len(), "sha256": format!("{:x}", Sha256::digest(bytes)),
        "code_section_bytes": sections.get(&10).copied().unwrap_or(0),
        "replica_code_body_bytes": replica_code_body_bytes,
        "data_section_bytes": sections.get(&11).copied().unwrap_or(0),
        "custom_section_bytes": sections.get(&0).copied().unwrap_or(0),
        "section_payload_bytes": sections, "custom_sections": custom,
        "defined_functions": functions.len(), "methods": methods.len(),
        "method_name_bytes": methods.iter().map(String::len).sum::<usize>(),
        "named_function_body_bytes": categories,
        "largest_functions": functions.iter().take(30).map(|(i, n)| json!({"index": i, "body_bytes": n, "name": names.get(i)})).collect::<Vec<_>>(),
    }))
}

fn install(dir: &Path) -> Result<Value> {
    let bytes = fs::read(dir.join("prepared.wasm"))?;
    cdk_rsx_wasm::check_candid(&bytes, &fs::read(dir.join("service.did"))?)?;
    let pic = PocketIc::new();
    let id = pic.create_canister();
    pic.add_cycles(id, 100_000_000_000_000);
    let hash = Sha256::digest(&bytes).to_vec();
    let mut chunks = Vec::new();
    for chunk in bytes.chunks(1024 * 1024) {
        chunks.push(
            pic.upload_chunk(id, None, chunk.to_vec())
                .map_err(|e| anyhow::anyhow!("upload: {e:?}"))?,
        );
    }
    // Explicit chunked upload avoids conflating ingress byte limits with the
    // module/code-section validation being investigated.
    if let Err(error) = pic.install_chunked_canister(
        id,
        None,
        CanisterInstallMode::Install,
        id,
        chunks,
        hash.clone(),
        candid::encode_args(())?,
    ) {
        return Ok(
            json!({"installed": false, "transport": "1 MiB chunks", "error": format!("{error:?}")}),
        );
    }
    ensure!(
        pic.canister_status(id, None)
            .map_err(|e| anyhow::anyhow!("status: {e:?}"))?
            .module_hash
            == Some(hash),
        "installed module hash differs"
    );
    let probes: Vec<Value> = serde_json::from_slice(&fs::read(dir.join("probes.json"))?)?;
    let mut calls = Vec::new();
    for probe in probes {
        let method = probe["method"].as_str().unwrap();
        let input = fs::read(dir.join(format!("{method}.args")))?;
        let reply = if probe["query"].as_bool().unwrap() {
            pic.query_call(id, Principal::anonymous(), method, input.clone())
        } else {
            pic.update_call(id, Principal::anonymous(), method, input.clone())
        }
        .map_err(|e| anyhow::anyhow!("{method}: {e:?}"))?;
        ensure!(reply == input, "{method}: Candid echo changed bytes");
        calls.push(json!({"method": method, "bytes": input.len(), "exact_roundtrip": true}));
    }
    Ok(
        json!({"installed": true, "transport": "1 MiB chunks", "module_hash_verified": true, "calls": calls}),
    )
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    ensure!(
        args.len() == 2,
        "usage: runner prepare|install <artifact-directory>"
    );
    let dir = Path::new(&args[1]);
    match args[0].as_str() {
        "prepare" => {
            let raw = fs::read(dir.join("raw.wasm"))?;
            let did = fs::read_to_string(dir.join("service.did"))?;
            let mut report = json!({"raw": analyze(&raw)?});
            match cdk_rsx_wasm::transform(&raw, Some(&did)) {
                Ok((prepared, memory)) => {
                    cdk_rsx_wasm::check_candid(&prepared, did.as_bytes())?;
                    report["prepared"] = analyze(&prepared)?;
                    report["memory"] = memory;
                    fs::write(dir.join("prepared.wasm"), prepared)?;
                }
                Err(error) => {
                    report["prepare_error"] = json!(format!("{error:#}"));
                }
            }
            fs::write(dir.join("size.json"), serde_json::to_vec_pretty(&report)?)?;
        }
        "install" => {
            let report = install(dir).context("PocketIC installation or roundtrip")?;
            fs::write(
                dir.join("install.json"),
                serde_json::to_vec_pretty(&report)?,
            )?;
            println!("{report}");
        }
        _ => anyhow::bail!("unknown command"),
    }
    Ok(())
}
