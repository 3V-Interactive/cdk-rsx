//! Compiler-emitted policy literals; this parser grants no compatibility alias.
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use wasmparser::{Parser, Payload};

const SECTION: &str = "icp:private cdk-rsx-compatibility";
const MAX_BYTES: usize = 8 * 1024 * 1024;
const MAX_RECORDS: usize = 16_384;
const MAX_LINE: usize = 4096;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Record {
    context: String,
    scope: String,
    raw: String,
    identity: String,
}

fn hash(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn scope(value: &str) -> bool {
    if value.len() > 2048 {
        return false;
    }
    if matches!(
        value,
        "recipe/cdk-rsx-source-policy"
            | "compiler/wasm32-unknown-unknown"
            | "compiler/wasm64-unknown-unknown"
    ) {
        return true;
    }
    let Some((caller, recipes)) = value.strip_prefix("sdk/").and_then(|s| s.split_once(':')) else {
        return false;
    };
    let parts: Vec<_> = caller.split('/').collect();
    let path_byte = |byte: u8| byte.is_ascii_alphanumeric() || b"_./-".contains(&byte);
    caller.starts_with("ver1/crates/")
        && parts.len() >= 5
        && parts[2].starts_with("cdk-rsx-")
        && caller.ends_with(".rs")
        && !parts.iter().any(|part| matches!(*part, "" | "." | ".."))
        && caller.bytes().all(path_byte)
        && recipes.split(',').all(|recipe| {
            !recipe.is_empty() && !recipe.starts_with('/') && recipe.bytes().all(path_byte)
        })
}

/// Extract bounded newline-JSON records using the existing Wasm parser. Equal
/// records may occur in several codegen units; conflicting identities reject.
pub fn inventory(wasm: &[u8]) -> Result<Value> {
    let mut records = BTreeMap::new();
    let (mut bytes, mut count) = (0usize, 0usize);
    for payload in Parser::new(0).parse_all(wasm) {
        let Payload::CustomSection(section) = payload? else {
            continue;
        };
        if section.name() != SECTION {
            continue;
        }
        bytes = bytes
            .checked_add(section.data().len())
            .context("compatibility metadata size")?;
        ensure!(
            bytes <= MAX_BYTES,
            "compatibility metadata exceeds byte bound"
        );
        let text = std::str::from_utf8(section.data()).context("compatibility metadata UTF-8")?;
        ensure!(
            text.is_empty() || text.ends_with('\n'),
            "unterminated compatibility record"
        );
        for line in text.split_terminator('\n') {
            count += 1;
            ensure!(
                count <= MAX_RECORDS,
                "compatibility metadata exceeds record bound"
            );
            ensure!(
                !line.is_empty() && line.len() <= MAX_LINE,
                "compatibility record size"
            );
            let row: Record = serde_json::from_str(line).context("invalid compatibility record")?;
            ensure!(
                scope(&row.scope),
                "ineligible compatibility scope: {}",
                row.scope
            );
            ensure!(
                hash(&row.context) && hash(&row.raw) && hash(&row.identity),
                "invalid compatibility digest"
            );
            let key = (row.context.clone(), row.scope.clone(), row.raw.clone());
            if let Some(previous) = records.insert(key, row.clone()) {
                ensure!(
                    previous == row,
                    "conflicting compatibility identity for {}",
                    row.scope
                );
            }
        }
    }
    Ok(
        json!({"format": "cdk-rsx-policy-inputs-v1", "entries": records.into_values().collect::<Vec<_>>()}),
    )
}
