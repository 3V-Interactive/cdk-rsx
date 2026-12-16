//! Translate a shortest TLC counterexample into observable manual-retry
//! checkpoints. An application adapter supplies Wire calls and observations,
//! never a verdict. A model-internal step need not be a separate IC turn.
use super::{array, field, inputs, installed, producer};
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
    ensure!(
        (3..=4).contains(&rows.len()),
        "unsupported checkpoint count"
    );
    let reconcile = participant["safety"] == "Reconcile";
    let accepted = match field(&rows[2], "reply")? {
        "Ok" => true,
        "UnsafeRetry" => false,
        _ => anyhow::bail!("missing manual retry decision"),
    };
    ensure!(
        accepted || rows.len() == 3,
        "unexpected delivery after refusal"
    );
    let blind = reconcile && accepted;
    let mut comparison = Vec::new();
    let mut duplicate = false;
    for (i, (row, step)) in rows.iter().zip(steps).enumerate() {
        let complete = i == 3;
        let issued = i >= 2 && accepted;
        let expected = match i {
            0 | 1 => "Blocked(Unknown)",
            2 if !accepted => "Blocked(Unknown)",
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
                && (i == 2 || row["reply"].is_null()),
            "incorrect operation, request, attempt or decision at checkpoint {}",
            i + 1
        );
        let effects = row["effects"]
            .as_u64()
            .context("missing observed effect count")?;
        ensure!(
            effects == 1 || complete && effects == 2,
            "unexpected peer effects"
        );
        let matches = match i {
            2 => (step["phase"] == "Issued") == issued,
            _ => step["effects"] == effects,
        };
        // A denied blind retry or a retained receipt distinguishes the real
        // execution from the faulty model. Reproducing two effects on one key
        // refutes the receipt assumption even when the mutant predicts them.
        duplicate |= effects > 1;
        comparison.push(json!({"modelStep":step["modelStep"],"matchesCounterexample":matches}));
    }
    let (status, reason, failed) = if blind {
        (
            "refuted",
            "Unresolved Reconcile task admitted a second attempt",
            Some("NoBlindRetry"),
        )
    } else if duplicate {
        (
            "refuted",
            "Two peer effects for the original operation and saved request",
            Some("SingleEffect"),
        )
    } else if !reconcile && !accepted {
        ("unresolved", "Could not exercise the requested retry", None)
    } else if !accepted {
        (
            "observed",
            "Manual retry refused with the original request retained",
            None,
        )
    } else if rows.len() == 3 {
        (
            "observed",
            "The original request was admitted for its second attempt",
            None,
        )
    } else {
        ("observed", "One peer effect in the observed schedule", None)
    };
    // The adapter exposes the original saved arguments, even if the terminal
    // task released its copy. Compare only after validating every live copy.
    let bytes = field(op, "requestHex")?.len() / 2;
    let width = producer::ARGUMENT_BYTES;
    let request = json!({
        "claim":"TaktManualNoBlindRetry", "observedBytes":bytes, "fixtureBytes":width,
        "status":if bytes == width { "length-matched-only" } else { "outside-fixture" },
        "reason":if bytes == width {
            "The saved argument length matches. Key, timing, resources and Wasm correspondence remain open."
        } else {
            "The native fixture uses an exact array length. Its result cannot cover this saved request."
        }
    });
    Ok(
        json!({"status":status,"reason":reason,"failedProperty":failed,"nativeRequest":request,
        "case":plan["case"],"violation":plan["violation"],"operation":op,"source":source,
        "observations":rows,"comparison":comparison,"retention":observed["retention"],
        "limits":"The application adapter maps Wire observations. The selected no-deadline policy is an adapter precondition. Saved policy expiry is not exposed by the snapshot. No general retention or intra-turn ordering guarantee follows from this sample."}),
    )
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

#[cfg(test)]
mod tests {
    use super::*;

    fn example(mode: &str, accept: bool, duplicate: bool) -> (Value, Value, Value) {
        let workflow = json!({"workflow":{"version":1}});
        let key = ["1", "2", "3", "4", "1"];
        let plan = json!({"case":"BoundBlindRetry","violation":"NoBlindRetry",
            "source":{"workflow":"send","signature":"abc","pointer":"/States/Send",
            "participant":{"contractId":"deliver","node":2,"safety":mode}},
            "steps":[{"modelStep":2,"effects":1},{"modelStep":3,"effects":1},{"modelStep":4,"effects":1,"phase":"Issued"}]});
        let mut plan = plan;
        let mut observations = Vec::new();
        for n in 2..=4 {
            let issued = n == 4 && accept;
            observations.push(json!({"execution":"2","modelStep":n,"key":key,"requestHex":"aabb","phase":if issued{"Calling"}else{"Blocked(Unknown)"},
                "attempt":if issued{2}else{1},"pending":issued,"effects":1,
                "reply":if n!=4{None}else if issued{Some("Ok")}else{Some("UnsafeRetry")}}));
        }
        if duplicate {
            plan["steps"]
                .as_array_mut()
                .unwrap()
                .push(json!({"modelStep":5,"effects":2}));
            observations.push(
                json!({"modelStep":5,"execution":"2","key":null,"requestHex":null,
                "phase":"Done","attempt":2,"pending":false,"effects":2,"reply":null}),
            );
        }
        let observed = json!({"operation":{"key":key,"execution":"2","canister":"A","peer":"B",
            "workflow":"send","signatureHex":"abc","step":2,"pointer":"/States/Send","contract":"deliver","requestHex":"aabb"},
            "observations":observations});
        (plan, observed, workflow)
    }

    #[test]
    fn replay_distinguishes_refusal_from_a_real_second_attempt() {
        for (safety, accept, duplicate, outcome, failed) in [
            ("Reconcile", false, false, "observed", None),
            ("Reconcile", true, false, "refuted", Some("NoBlindRetry")),
            ("Idempotent", true, true, "refuted", Some("SingleEffect")),
            ("Idempotent", true, false, "observed", None),
            ("Idempotent", false, false, "unresolved", None),
        ] {
            let (plan, data, workflow) = example(safety, accept, duplicate);
            let result = validate(&plan, &data, &workflow).unwrap();
            assert_eq!(result["status"], outcome);
            assert_eq!(result["failedProperty"], json!(failed));
        }
    }

    #[test]
    fn replay_needs_each_checkpoint_and_the_original_request() {
        let (plan, mut data, workflow) = example("Idempotent", true, true);
        for (field, wrong) in [
            ("key", json!(["1", "8", "3", "4", "1"])),
            ("requestHex", json!("cc")),
            ("pending", json!(false)),
            ("attempt", json!(1)),
            ("reply", json!("UnsafeRetry")),
            ("execution", json!("other")),
            ("modelStep", json!(3)),
        ] {
            let mut changed = data.clone();
            changed["observations"][2][field] = wrong;
            assert!(validate(&plan, &changed, &workflow).is_err(), "{field}");
        }
        data["observations"].as_array_mut().unwrap().pop();
        assert!(validate(&plan, &data, &workflow).is_err());
    }

    #[test]
    fn compare_the_entire_saved_request_even_after_retirement() {
        for bytes in [7, 8, 37] {
            let (plan, mut data, workflow) = example("Idempotent", true, true);
            let args = json!("01".repeat(bytes));
            data["operation"]["requestHex"] = args.clone();
            for row in &mut data["observations"].as_array_mut().unwrap()[..3] {
                row["requestHex"] = args.clone();
            }
            let result = validate(&plan, &data, &workflow).unwrap();
            assert_eq!(result["status"], "refuted");
            let request = &result["nativeRequest"];
            assert_eq!(request["observedBytes"], bytes);
            assert_eq!(request["fixtureBytes"], 8);
            assert_eq!(
                request["status"],
                if bytes == 8 {
                    "length-matched-only"
                } else {
                    "outside-fixture"
                }
            );
        }
    }
}
