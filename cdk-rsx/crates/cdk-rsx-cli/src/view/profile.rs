//! Project local profiler exports into a bounded, standalone view.
use anyhow::{Context, Result, ensure};
use flate2::read::MultiGzDecoder;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    fs::File,
    io::{BufRead, BufReader, Read},
    path::Path,
};

const CAPTURES: usize = 64;
const FUNCTIONS: usize = 20;
const MAX_BYTES: u64 = 256 << 20;
type Warnings = BTreeSet<&'static str>;

// Ignore module dictionaries, archived source, tool paths and rule catalogs
// while reading. Only the explicit projection below may reach the widget.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Export {
    format: String,
    format_version: u32,
    executions: Value,
    functions: Vec<Value>,
    function_count: Value,
    most_expensive_executions: Vec<Value>,
    instructions: Value,
    truncated: Option<bool>,
    trace_truncated: Option<bool>,
    dropped_executions: Value,
    dropped_instructions: Value,
    dropped_instructions_incomplete: bool,
    tracing: bool,
}

pub(super) fn data(path: &Path) -> Result<Value> {
    project(read(path)?)
}

pub(super) fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let mut file = BufReader::new(File::open(path)?);
    let reader: Box<dyn Read> = if file.fill_buf()?.starts_with(&[0x1f, 0x8b]) {
        Box::new(MultiGzDecoder::new(file))
    } else {
        Box::new(file)
    };
    let mut reader = BufReader::new(reader).take(MAX_BYTES + 1);
    let export = serde_json::from_reader(&mut reader);
    ensure!(
        reader.limit() > 0,
        "profile exceeds 256 MiB after decompression, capture a shorter window"
    );
    export.context("read RSX Profiler JSON")
}

fn count(v: &Value) -> Option<u128> {
    match v {
        Value::String(s) if s.bytes().all(|c| c.is_ascii_digit()) => s.parse().ok(),
        _ => v.as_u64().map(u128::from),
    }
}

fn decimal(n: Option<u128>) -> Option<String> {
    n.map(|n| n.to_string())
}

// These are sorted, non-overlapping half-open page ranges, not page IDs.
fn pages(ranges: &Value) -> Option<u128> {
    let mut last = 0;
    let mut total = 0;
    for pair in ranges.as_array()? {
        let [lo, hi] = pair.as_array()?.as_slice() else {
            return None;
        };
        let (lo, hi) = (count(lo)?, count(hi)?);
        if lo < last || hi <= lo {
            return None;
        }
        total += hi - lo;
        last = hi;
    }
    Some(total)
}

fn label(value: &Value) -> String {
    let Some(s) = value
        .as_str()
        .filter(|s| !s.is_empty() && !s.contains(['/', '\\']) && !s.chars().any(char::is_control))
    else {
        return "Unnamed function".into();
    };
    // Keep the method at the end of long generic Rust names.
    let length = s.chars().count();
    if length <= 96 {
        return s.into();
    }
    let mut name = s.chars().take(47).collect::<String>();
    name.push('…');
    name.extend(s.chars().skip(length - 48));
    name
}

// The seven ledger debits are disjoint. Rule totals, stacks, pages and
// attributed functions are overlapping explanations of these same debits.
fn charges(ledger: &Value, total: Option<u128>) -> Option<Vec<Value>> {
    let total = total?;
    if ledger["reconciled"] != true
        || count(&ledger["unexplained_instructions"]) != Some(0)
        || count(&ledger["adjustment"]) != Some(0)
        || count(&ledger["raw_instructions"]) != Some(total)
        || count(&ledger["reported_instructions"]) != Some(total)
    {
        return None;
    }
    let mut rows = vec![];
    let mut sum = 0u128;
    for (field, name) in [
        ("static_instructions", "Static Wasm"),
        ("dynamic_instructions", "Dynamic Wasm"),
        ("api_instructions", "System API"),
        ("stable_api_instructions", "Stable API"),
        ("heap_page_instructions", "Heap pages"),
        ("stable_page_instructions", "Stable pages"),
        ("other_known_instructions", "Other known"),
    ] {
        let value = count(&ledger[field])?;
        sum = sum.checked_add(value)?;
        if value > 0 {
            rows.push(json!({"name": name, "instructions": value.to_string()}));
        }
    }
    (sum == total).then_some(rows)
}

fn available(row: &Value, field: &str) -> bool {
    row["attempt"].is_null() || row["attempt"][field] == true
}

fn instructions(row: &Value) -> Option<u128> {
    available(row, "instructions_available").then(|| count(&row["instructions"]))?
}

fn capture(row: &Value, kind: &str, warnings: &mut Warnings) -> Value {
    let total = instructions(row);
    let memory = row["detail_truncated"] == false && available(row, "memory_details_available");
    let stable = kind == "trace" && memory && row["stable_pages_tracked"] == true;
    let (accessed, dirty) = if kind == "summary" {
        (count(&row["accessed_pages"]), count(&row["written_pages"]))
    } else {
        (
            memory.then(|| pages(&row["accessed_pages"])).flatten(),
            (memory && row["dirty_pages_tracked"] == true)
                .then(|| pages(&row["dirty_pages"]))
                .flatten(),
        )
    };
    let ledger = match kind {
        "symbolized" => &row["ledger"],
        "trace" => &row["instruction_profile"]["ledger"],
        _ => &Value::Null,
    };
    let charges = charges(ledger, total).unwrap_or_else(|| {
        if !ledger.is_null() {
            warnings.insert("A charge breakdown was omitted because it could not be reconciled with the reported total.");
        }
        vec![]
    });
    let outcome = match row["outcome"].as_str() {
        Some(s @ ("reply" | "reject" | "no_response" | "error" | "aborted")) => s,
        _ => "unknown",
    };
    json!({
        "name": label(&row["function"]), "instructions": decimal(total), "outcome": outcome,
        "accessed": decimal(accessed), "dirty": decimal(dirty),
        "stableAccessed": decimal(stable.then(|| pages(&row["stable_accessed_pages"])).flatten()),
        "stableDirty": decimal(stable.then(|| pages(&row["stable_dirty_pages"])).flatten()),
        "charges": charges,
    })
}

fn project(export: Export) -> Result<Value> {
    let mut warnings = Warnings::new();
    let symbolized = export.format == "cdk-rsx-symbolized-charge-blocks-v1";
    if symbolized {
        warnings.insert("Only profiled attempts are included. Function costs cover attributed static and dynamic charges.");
    } else {
        ensure!(
            export.format.is_empty() && export.format_version == 2,
            "expected an RSX Profiler v2 trace or summary, or a symbolized report"
        );
        if count(&export.dropped_executions) != Some(0)
            || count(&export.dropped_instructions) != Some(0)
            || export.dropped_instructions_incomplete
        {
            warnings.insert("Dropped executions or incomplete drop counts may hide work.");
        }
        if export.tracing {
            warnings.insert("The capture was still recording at export.");
        }
    }
    let truncated = if symbolized {
        export.trace_truncated
    } else {
        export.truncated
    };
    if truncated != Some(false) {
        warnings.insert("Trace completeness is unknown or the recording was truncated.");
    }

    let (kind, title, rows, executions, total) = if let Some(rows) = export.executions.as_array() {
        ensure!(
            !rows.is_empty()
                && rows
                    .iter()
                    .all(|r| r["function"].is_string() && r["outcome"].is_string()),
            "expected one or more profiler execution records"
        );
        let total = rows
            .iter()
            .try_fold(0u128, |sum, row| sum.checked_add(instructions(row)?));
        if rows.iter().any(|r| {
            r["detail_truncated"] == true
                || r["profile_truncated"] == true
                || r["instruction_profile"]["truncated"] == true
                || r["attempt"]["slice_details_truncated"] == true
                || r["instruction_profile"]["page_details_truncated"] == true
                || r["instruction_profile"]["stack_details_truncated"] == true
        }) {
            warnings.insert("Some execution, page, stack or charge details were truncated.");
        }
        if rows.len() > CAPTURES {
            warnings.insert(
                "Showing the first 64 attempts. Totals include all retained attempts in this file.",
            );
        }
        let (kind, title) = if symbolized {
            ("symbolized", "Symbolized profile")
        } else {
            ("trace", "RSX Profiler trace")
        };
        (kind, title, rows, rows.len() as u128, total)
    } else {
        let executions = count(&export.executions).context("missing execution count")?;
        let rows = &export.most_expensive_executions;
        ensure!(
            !symbolized
                && executions > 0
                && !rows.is_empty()
                && rows.len() as u128 <= executions
                && export.instructions.is_object(),
            "expected a profiler summary with ranked executions"
        );
        let total = (export.instructions["detail_complete"] == true
            && count(&export.instructions["available_executions"]) == Some(executions))
        .then(|| count(&export.instructions["total"]))
        .flatten();
        if (rows.len().min(CAPTURES) as u128) < executions {
            warnings.insert("Showing only the most expensive executions in the summary.");
        }
        ("summary", "RSX Profiler summary", rows, executions, total)
    };
    if total.is_none() {
        warnings.insert("An instruction count is unavailable. The total is unknown.");
    }
    let captures: Vec<_> = rows
        .iter()
        .take(CAPTURES)
        .map(|row| capture(row, kind, &mut warnings))
        .collect();
    let mut functions = vec![];
    if kind != "trace" {
        if export.functions.len() > FUNCTIONS
            || count(&export.function_count).is_some_and(|n| n > export.functions.len() as u128)
        {
            warnings.insert("Only the leading functions are shown.");
        }
        for row in export.functions.iter().take(FUNCTIONS) {
            let (name, amount) = if symbolized {
                (
                    label(if row["physical_name"].is_string() {
                        &row["physical_name"]
                    } else {
                        &row["names"][0]
                    }),
                    count(&row["attributed_instructions"]),
                )
            } else {
                (
                    label(&row["function"]),
                    (row["instructions"]["detail_complete"] == true)
                        .then(|| count(&row["instructions"]["total"]))
                        .flatten(),
                )
            };
            let name = match (symbolized, count(&row["function_index"])) {
                (true, Some(index)) => format!("#{index} {name}"),
                _ => name,
            };
            functions.push(json!({"name": name, "instructions": decimal(amount)}));
        }
    }
    Ok(json!({
        "label": title, "kind": kind, "warnings": warnings, "instructions": decimal(total),
        "executions": executions.to_string(), "captures": captures, "functions": functions
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{Compression, write::GzEncoder};

    fn view(v: Value) -> Value {
        project(serde_json::from_value(v).unwrap()).unwrap()
    }

    #[test]
    fn long_symbols_preserve_the_method_and_function_identity() {
        let symbol = format!("Store<{}>::value_in", "α".repeat(145));
        let report = view(json!({
            "format":"cdk-rsx-symbolized-charge-blocks-v1",
            "executions":[{"function":"feed","outcome":"reply","instructions":"9"}],
            "functions":[{"function_index":31,"physical_name":symbol,"attributed_instructions":"5"}]
        }));
        let name = report["functions"][0]["name"].as_str().unwrap();
        assert!(name.starts_with("#31 Store<") && name.ends_with(">::value_in"));
        assert_eq!(name.chars().count(), 100);
    }

    #[test]
    fn gzip_preserves_large_totals_and_tracked_pages_only() {
        let trace = json!({
            "format_version": 2, "truncated": false, "dropped_instructions": "0", "dropped_executions": 0,
            "canister_id": "private", "charge_rules": {"source":"private"},
            "executions": [{
                "function":"canister_query feed", "outcome":"reply", "message":"private",
                "instructions":"9007199254740993", "detail_truncated":false,
                "accessed_pages":[[16,17],[257,259]], "dirty_pages_tracked":false, "dirty_pages":[],
                "stable_pages_tracked":true, "stable_accessed_pages":[["17","18"]], "stable_dirty_pages":[],
                "instruction_profile":{"ledger":{
                    "reconciled":true, "adjustment":"0", "unexplained_instructions":0,
                    "raw_instructions":"9007199254740993", "reported_instructions":"9007199254740993",
                    "static_instructions":"9007199254740992", "heap_page_instructions":1, "stable_page_instructions":0,
                    "dynamic_instructions":0,"api_instructions":0,"stable_api_instructions":0,"other_known_instructions":0
                }}
            }]
        });
        let f = tempfile::NamedTempFile::new().unwrap();
        let mut gz = GzEncoder::new(f.as_file(), Compression::fast());
        serde_json::to_writer(&mut gz, &trace).unwrap();
        gz.finish().unwrap();
        let result = data(f.path()).unwrap();
        assert_eq!(view(trace), result);
        assert!(!result.to_string().contains("private"));
        assert_eq!(result["instructions"], "9007199254740993");
        let row = &result["captures"][0];
        assert_eq!(row["accessed"], "3");
        assert_eq!(row["dirty"], Value::Null);
        assert_eq!(row["stableAccessed"], "1");
        assert_eq!(row["stableDirty"], "0");
        assert_eq!(row["charges"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn attempts_and_omissions_are_not_counted_as_zero() {
        let mut rows =
            vec![json!({"function":"buy","outcome":"reply","instructions":2}); CAPTURES + 1];
        let mut trace = json!({"format_version":2, "executions":rows,"truncated":true,"dropped_executions":"2"});
        let full = view(trace.clone());
        assert_eq!(full["captures"].as_array().unwrap().len(), CAPTURES);
        assert_eq!(full["instructions"], ((CAPTURES + 1) * 2).to_string());
        assert_eq!(full["executions"], (CAPTURES + 1).to_string());
        rows[0] = json!({"function":"buy", "outcome":"aborted", "instructions":0,
            "attempt":{"memory_details_available":false,"instructions_available":false},
            "detail_truncated":false, "accessed_pages":[]});
        trace["executions"] = json!(rows);
        let partial = view(trace);
        assert!(partial["instructions"].is_null());
        assert!(partial["captures"][0]["accessed"].is_null());
        assert!(partial["captures"][0]["instructions"].is_null());
        assert!(!partial["warnings"].as_array().unwrap().is_empty());
        assert_eq!(pages(&json!([[1, 4], [3, 8]])), None);
    }

    #[test]
    fn summary_and_symbolized_costs_keep_their_own_scope() {
        let summary = view(json!({
            "format_version":2, "executions":"4", "function_count":2,
            "instructions":{"total":"34","detail_complete":true,"available_executions":"4"},
            "most_expensive_executions":[{"function":"buy","instructions":"17","outcome":"reply","accessed_pages":"5","written_pages":null}],
            "functions":[{"function":"buy","instructions":{"total":"30","detail_complete":true}}]
        }));
        assert_eq!(summary["instructions"], "34");
        assert_eq!(summary["functions"][0]["instructions"], "30");
        assert_eq!(summary["captures"][0]["instructions"], "17");
        assert_eq!(summary["captures"][0]["accessed"], "5");
        assert!(summary["captures"][0]["dirty"].is_null());
        let source = view(json!({
            "format":"cdk-rsx-symbolized-charge-blocks-v1", "trace_truncated":false,
            "blocks":[{"source_points":[{"source":"private"}]}],
            "executions":[{"function":"feed","outcome":"error","instructions":"7",
                "ledger":{"raw_instructions":"15","reported_instructions":"7","adjustment":"-8","reconciled":true}}],
            "functions":[{"physical_name":"load","attributed_instructions":"15"}]
        }));
        assert_eq!(
            source["functions"][0],
            json!({"name":"load","instructions":"15"})
        );
        assert_eq!(source["instructions"], "7");
        assert_eq!(source["captures"][0]["charges"], json!([]));
        assert!(!source.to_string().contains("private"));
        assert!(project(Export::default()).is_err());
    }
}
