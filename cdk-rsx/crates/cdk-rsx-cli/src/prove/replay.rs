//! Translate a shortest TLC counterexample into observable manual-retry
//! checkpoints. An application adapter supplies Wire calls and observations,
//! never a verdict. A model-internal step need not be a separate IC turn.
use super::{array, field, inputs, installed};
use crate::{compat, receipt};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::path::Path;

pub(super) fn inputs(path: &Path, build: &inputs::Build, case: Option<&str>) -> Result<Value> {
    let source = build.source(path)?;
    ensure!(
        source.path.extension().is_some_and(|s| s == "mjs"),
        "expected a replay .mjs scenario"
    );
    let dir = source
        .path
        .parent()
        .context("missing replay scenario parent")?;
    Ok(
        json!({"scenario":source,"pocketIc":installed::binary()?,"case":case,
        "packageLock":build.source(&dir.join("package-lock.json"))?,"host":installed::host(dir)?}),
    )
}

fn schedule(selection: &Value, results: &[Value]) -> Result<Value> {
    let choice = selection["case"].as_str();
    let mut candidates = results.iter().filter(|r| {
        let name = r["name"].as_str().unwrap_or_default();
        r["scope"] == "compiled-policy"
            && choice.is_none_or(|c| name == c)
            && ((name == "BoundBlindRetry"
                && r["violation"] == "NoBlindRetry"
                && r["status"] == "bounded")
                || (name == "BoundShortReceipt"
                    && r["violation"] == "SingleEffect"
                    && r["status"] == "bounded")
                || (choice.is_some()
                    && name.starts_with("Application")
                    && r["status"] == "refuted"))
    });
    let row = candidates
        .next()
        .context("no compiled manual retry counterexample for this selection")?;
    ensure!(
        candidates.next().is_none(),
        "select one counterexample with --replay-case"
    );
    let trace = array(row, "trace")?;
    ensure!(
        (4..=5).contains(&trace.len()),
        "this adapter requires a manual decision or delivery trace"
    );
    let init = &trace[0];
    let actor = &init["source"]["participant"];
    let mode = field(actor, "safety")?;
    let denied = trace[3]["state"]["phase"] == "Denied";
    let phases = [
        "Unknown",
        "Blocked",
        "Manual",
        if denied { "Denied" } else { "Issued" },
        "Delivered",
    ];
    let actions = ["Initial", "ResolveUnknown", "Wake", "Retry", "Deliver"];
    let mut steps = Vec::new();
    for (i, s) in trace.iter().enumerate() {
        let state = &s["state"];
        ensure!(
            s["action"] == actions[i]
                && state["phase"] == phases[i]
                && s["source"] == init["source"]
                && state["node"] == actor["node"]
                && state["safety"] == mode
                && matches!(mode, "Reconcile" | "Idempotent")
                && state["pending"] == false
                && state["hasExpiry"] == false
                && (i == 4 || state["effects"] == 1),
            "unsupported trace at step {}. Replay requires one mutating manual retry without an outstanding address or deadline",
            i + 1
        );
        // Unknown and Manual are model boundaries. Only the durable block,
        // the unchanged request before the retry, its decision and the peer
        // result can be observed through clients.
        if i > 0 {
            steps.push(json!({"modelStep":i+1,"action":actions[i],"phase":phases[i],"effects":state["effects"]}));
        }
    }
    ensure!(
        results
            .iter()
            .any(|r| r["name"] == format!("ReachRemote{}", actor["node"])
                && r["status"] == "bounded"),
        "workflow does not witness the selected remote route"
    );
    Ok(
        json!({"case":row["name"],"violation":row["violation"],"source":init["source"],"steps":steps,
        "projection":"Shortest TLC breadth-first trace. Unknown is observed together with the durable block. Manual denotes the checkpoint before retry.",
        "trace":trace}),
    )
}

fn hex(value: &Value) -> bool {
    value.as_str().is_some_and(|s| {
        !s.is_empty() && s.len() % 2 == 0 && s.bytes().all(|c| c.is_ascii_hexdigit())
    })
}

fn validate(plan: &Value, observed: &Value, workflow: &Value) -> Result<Value> {
    let op = &observed["operation"];
    let source = &plan["source"];
    let participant = &source["participant"];
    let key = array(op, "key")?;
    ensure!(
        key.len() == 5
            && key
                .iter()
                .all(|k| k.as_str().is_some_and(|s| s.parse::<u64>().is_ok()))
            && key[4] == workflow["workflow"]["version"].to_string()
            && op["execution"] == key[1]
            && !field(op, "canister")?.is_empty()
            && !field(op, "peer")?.is_empty()
            && op["canister"] != op["peer"]
            && op["workflow"] == source["workflow"]
            && op["signatureHex"] == source["signature"]
            && op["step"] == participant["node"]
            && op["pointer"] == source["pointer"]
            && op["contract"] == participant["contractId"]
            && hex(&op["requestHex"]),
        "installed operation does not match the compiled workflow, task and key"
    );
    let rows = array(observed, "observations")?;
    let steps = array(plan, "steps")?;
    ensure!(rows.len() == steps.len(), "incomplete replay");
    let reconcile = participant["safety"] == "Reconcile";
    let mut comparison = Vec::new();
    let mut refuted = false;
    for (i, (row, step)) in rows.iter().zip(steps).enumerate() {
        let complete = i == 3;
        let issued = i >= 2 && !reconcile;
        let expected = match i {
            0 | 1 => "Blocked(Unknown)",
            2 if reconcile => "Blocked(Unknown)",
            2 => "Calling",
            _ => "Done",
        };
        ensure!(
            row["modelStep"] == step["modelStep"]
                && row["execution"] == op["execution"]
                && row["phase"] == expected
                && row["attempt"] == if issued { 2 } else { 1 }
                && row["pending"] == (issued && !complete)
                && (if complete {
                    row["key"].is_null() && row["requestHex"].is_null()
                } else {
                    row["key"] == op["key"] && row["requestHex"] == op["requestHex"]
                })
                && (if i == 2 {
                    row["reply"] == if reconcile { "UnsafeRetry" } else { "Ok" }
                } else {
                    row["reply"].is_null()
                }),
            "incorrect operation, request, attempt or decision at checkpoint {}",
            i + 1
        );
        let effects = row["effects"]
            .as_u64()
            .context("missing observed effect count")?;
        ensure!(
            effects == 1 || complete && effects == 2 && !reconcile,
            "unexpected peer effects"
        );
        let matches = match i {
            2 => (step["phase"] == "Issued") == issued,
            _ => step["effects"] == effects,
        };
        // A denied blind retry or a retained receipt distinguishes the real
        // execution from the faulty model. Reproducing two effects on one key
        // refutes the receipt assumption even when the mutant predicts them.
        refuted |= effects > 1;
        comparison.push(json!({"modelStep":step["modelStep"],"matchesCounterexample":matches}));
    }
    ensure!(
        !reconcile || rows.len() == 3,
        "unexpected delivery after refusal"
    );
    Ok(json!({"status":if refuted{"refuted"}else{"observed"},
        "reason":if refuted{"Two peer effects for the original operation and saved request"}else if reconcile{"Manual retry refused with the original request retained"}else{"One peer effect in the observed schedule"},
        "case":plan["case"],"violation":plan["violation"],"operation":op,"source":source,
        "observations":rows,"comparison":comparison,"retention":observed["retention"],
        "limits":"The application adapter maps Wire observations. No general retention or intra-turn ordering guarantee follows from this sample."}))
}

pub(super) fn run(
    build: &inputs::Build,
    out: &Path,
    inputs: &Value,
    workflow: &Value,
    results: &[Value],
    timeout: u64,
) -> Result<Value> {
    let selection = &inputs["replay"];
    let plan = schedule(selection, results)?;
    let path = out.join("schedule.json");
    receipt::write_json(&path, &plan)?;
    let source: receipt::FileRecord = serde_json::from_value(selection["scenario"].clone())?;
    let observed = installed::test(
        build,
        &source,
        &serde_json::from_value(selection["pocketIc"].clone())?,
        out,
        timeout,
    )?;
    ensure!(
        compat::load_document(&path)? == plan
            && installed::host(
                source
                    .path
                    .parent()
                    .context("missing replay scenario parent")?
            )? == selection["host"],
        "replay schedule or host changed"
    );
    validate(&plan, &observed, workflow)
}
