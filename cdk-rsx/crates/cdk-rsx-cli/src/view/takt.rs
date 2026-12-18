//! Project declared routes and, optionally, just the named installed checkpoints.
//! Graph validation and Rust binding checks remain with the app's locked generator.
use crate::{compat, receipt};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

fn text<'a>(value: &'a Value, key: &str) -> Result<&'a str> {
    value[key]
        .as_str()
        .filter(|s| !s.is_empty())
        .with_context(|| format!("missing {key}"))
}

fn rows<'a>(value: &'a Value, key: &str) -> Result<&'a [Value]> {
    value[key]
        .as_array()
        .map(Vec::as_slice)
        .with_context(|| format!("expected {key} array"))
}

// Use a positive list. Workflow files may include application metadata, and the
// full proof report can contain identities, paths and arbitrary business data.
fn details(node: &Value, doc: &Value, entry: bool) -> Vec<[String; 2]> {
    let mut out = vec![];
    for (fields, keys) in [
        (
            node,
            "Input Output Operation Handler Contract SafeUntil Delay Child Event Error",
        ),
        (
            &node["Call"],
            "Interface Method MethodKind Reactor Endpoint RequestType ReplyType Request Reply",
        ),
        (&node["Dispatch"], "ActionType Plan Submit Error"),
    ] {
        for key in keys.split_ascii_whitespace() {
            if let Some(value) = fields[key].as_str() {
                out.push([key.into(), value.into()]);
            }
        }
    }
    if let Some(capabilities) = node["Capabilities"].as_array() {
        let names = capabilities
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>();
        out.push(["Capabilities".into(), names.join(", ")]);
    }
    if entry && let Some(topic) = doc["Receive"]["Topic"].as_str() {
        out.push(["Receive topic".into(), topic.into()]);
    }
    if matches!(
        node["Type"].as_str(),
        Some("ScheduleWorkflow" | "AwaitEvent")
    ) && let Some(reactor) = doc["Coordination"]["Reactor"].as_str()
    {
        out.push(["Coordinator".into(), reactor.into()]);
    }
    if let Some(branches) = node["Branches"].as_array() {
        for (i, branch) in branches.iter().enumerate() {
            if let Some(merge) = branch["Merge"].as_str() {
                out.push([format!("Merge branch {}", i + 1), merge.into()]);
            }
        }
    }
    if matches!(
        node["Type"].as_str(),
        Some("Local" | "Remote" | "ScheduleWorkflow")
    ) {
        let defaults = &doc["Defaults"];
        if let Some(reference) = defaults.as_str() {
            out.push(["Policy".into(), reference.into()]);
        }
        let policy = |key: &str| node.get(key).unwrap_or(&defaults[key]);
        if let Some(ms) = policy("TimeoutMillis").as_u64() {
            out.push(["Task timeout".into(), format!("{ms} ms")]);
        }
        // A Reactor batch has no physical per-operation timeout. An adapter
        // may choose its transport in Rust, which this source cannot reveal.
        if node["Type"] == "Remote"
            && (node["Handler"].is_string() || node["Call"]["Interface"].is_string())
            && let Some(ms) = policy("CallTimeoutMillis").as_u64()
        {
            out.push(["Call timeout".into(), format!("{ms} ms")]);
        }
        if let Some(exhausted) = policy("OnExhausted").as_str() {
            out.push(["On exhaustion".into(), exhausted.into()]);
        }
        for rule in policy("Retry").as_array().into_iter().flatten() {
            if let Some(when) = rule["When"].as_str() {
                let backoff = &rule["Backoff"];
                let budget = backoff.as_str().map(str::to_owned).unwrap_or_else(|| {
                    format!(
                        "up to {} retries",
                        backoff["MaxRetries"].as_u64().unwrap_or(3)
                    )
                });
                out.push([format!("Retry on {when}"), budget]);
            }
        }
    }
    out
}

// A structural Join points back to the enclosing fork even on failure. Only
// a successful return can lead to the fork's normal continuation.
pub(super) fn branch_return(kind: &str, terminal: bool, parent: &str) -> Value {
    let (outcome, label) = match kind {
        "Fail" => ("failure", "Branch failure"),
        "Succeed" => ("success", "Join"),
        _ if terminal => ("success", "Join"),
        _ => ("possibleFailure", "Possible failure"),
    };
    json!({"target":parent, "label":label,"kind":"Join", "returnKind":outcome})
}

fn graph(doc: &Value) -> Result<Value> {
    let id = text(&doc["Workflow"], "Id")?;
    let version = doc["Workflow"]["Version"]
        .as_u64()
        .context("missing workflow version")?;
    let start = text(doc, "StartAt")?;
    let states = doc["States"].as_object().context("missing Takt states")?;
    ensure!(
        doc["FormatVersion"] == 1
            && (1..=9_007_199_254_740_991).contains(&version)
            && (1..=128).contains(&states.len()),
        "expected a format-1 Takt workflow"
    );
    // The branch owner follows ordinary successors, including Catch and Choice.
    // An inner fork owns its own branches. Its continuation stays in the outer lane.
    let mut pending = vec![(start, None)];
    let mut owners = BTreeMap::new();
    let mut nodes = vec![];
    let mut count = 0;
    while let Some((name, owner)) = pending.pop() {
        if let Some(previous) = owners.insert(name, owner) {
            ensure!(owner == previous, "multiple branch owners for {name}");
            continue;
        }
        let node = states
            .get(name)
            .with_context(|| format!("unknown state {name}"))?;
        let kind = text(node, "Type")?;
        let mut edges = vec![];
        let before = pending.len();
        for (key, destination) in [
            ("Branches", "StartAt"),
            ("Routes", "Next"),
            ("Catch", "Next"),
        ] {
            if !node[key].is_null() {
                for (i, route) in rows(node, key)?.iter().enumerate() {
                    let target = text(route, destination)?;
                    let (edge, label, lane) = match key {
                        "Branches" => ("Branch", format!("Branch {}", i + 1), Some((name, i))),
                        "Routes" => (
                            "Route",
                            route["Label"]
                                .as_str()
                                .unwrap_or(text(route, "Select")?)
                                .to_owned(),
                            owner,
                        ),
                        _ => {
                            let edge = if route["Recovery"] == true {
                                "Recovery"
                            } else {
                                "Catch"
                            };
                            let predicate = route["Label"].as_str().unwrap_or(text(route, "When")?);
                            (edge, format!("{edge} · {predicate}"), owner)
                        }
                    };
                    edges.push(json!({"target":target,"label":label,"kind":edge}));
                    pending.push((target, lane));
                }
            }
        }
        if node.get("Next").is_some() {
            let target = text(node, "Next")?;
            let label = if kind == "Parallel" {
                "After join"
            } else {
                "Next"
            };
            edges.push(json!({"target":target,"label":label,"kind":"Next"}));
            pending.push((target, owner));
        }
        pending[before..].reverse();
        // Mirror the inspector's structural returns, including possible error
        // exits. No connection is evidence that a specific run traversed it.
        let terminal = node["End"] == true;
        if let Some((parent, _)) = owner
            && (terminal
                || matches!(
                    kind,
                    "Local" | "Remote" | "ScheduleWorkflow" | "Parallel" | "Succeed" | "Fail"
                ))
        {
            edges.push(branch_return(kind, terminal, parent));
        }
        count += edges.len();
        ensure!(count <= 512, "too many Takt connections");
        nodes.push(
            json!({"name":name,"label":node["Label"].as_str().unwrap_or(name),
            "kind":kind,"edges":edges,"details":details(node, doc, name == start)}),
        );
    }
    ensure!(
        nodes.len() == states.len(),
        "unreachable Takt state, run takt check"
    );
    Ok(json!({"id":id,"version":version,"start":start,"nodes":nodes}))
}

fn checkpoints(report: &Value, graph: &Value, bytes: &[u8]) -> Result<Vec<Value>> {
    receipt::verify_bytes(
        &serde_json::from_value(report["inputs"]["build"]["workflow"].clone())?,
        bytes,
    )?;
    let path = &report["workflowTrace"];
    let observed = &path["observations"];
    let check = &path["check"];
    ensure!(
        report["schema"] == "cdk-rsx-app-proof-v2"
            && report["status"] == "conditional"
            && path["status"] == "matched"
            && check["status"] == "bounded"
            && check["violation"] == "TraceIncomplete"
            && observed["workflow"] == graph["id"]
            && observed["version"] == graph["version"],
        "expected a successful --trace-scenario report for this workflow"
    );
    let signature = text(&report["workflow"], "signature")?;
    let execution = text(observed, "execution")?;
    let samples = rows(observed, "checkpoints")?;
    let hits = rows(path, "matches")?;
    ensure!(
        hits.len() >= 2 && hits.len() == samples.len(),
        "incomplete installed observations"
    );
    let pointers: BTreeMap<_, _> = rows(graph, "nodes")?
        .iter()
        .map(|node| {
            let name = text(node, "name")?;
            Ok((
                format!("/States/{}", name.replace('~', "~0").replace('/', "~1")),
                name,
            ))
        })
        .collect::<Result<_>>()?;
    let mut names = BTreeSet::new();
    let mut out = vec![];
    for (index, state) in rows(check, "trace")?.iter().enumerate() {
        let i = out.len();
        ensure!(
            !path["actor"].is_null()
                && state["state"]["traceActor"] == path["actor"]
                && state["step"] == index + 1,
            "inconsistent model actor or step"
        );
        if state["state"]["traceIndex"] == i {
            continue;
        }
        let hit = hits.get(i).context("unexpected trace checkpoint")?;
        let step = text(hit, "step")?;
        let source = &state["source"];
        let pointer = text(hit, "pointer")?;
        let name = pointers.get(pointer).context("unknown checkpoint state")?;
        ensure!(
            names.insert(step)
                && samples[i]["execution"] == execution
                && samples[i]["step"] == step
                && state["state"]["traceIndex"] == i + 1
                && hit["modelStep"] == state["step"]
                && source["pointer"] == pointer
                && source["workflow"] == graph["id"]
                && source["signature"] == signature,
            "mismatched installed checkpoint {step}"
        );
        out.push(
            json!({"workflow":graph["id"],"name":name,"step":step,"modelStep":hit["modelStep"]}),
        );
    }
    ensure!(out.len() == hits.len(), "incomplete matched path");
    Ok(out)
}

pub(super) fn data(paths: &[PathBuf], report: Option<&Path>) -> Result<Value> {
    ensure!(!paths.is_empty(), "provide a .takt.json source");
    let report = report.map(compat::load_document).transpose()?;
    let mut workflows = vec![];
    let mut matched = vec![];
    let mut ids = BTreeSet::new();
    for file in paths {
        let bytes = compat::read_document_bytes(file)?;
        let graph = graph(&compat::parse_document(&bytes)?)
            .with_context(|| format!("read {}", file.display()))?;
        let id = text(&graph, "id")?;
        ensure!(ids.insert(id.to_owned()), "duplicate workflow ID {id}");
        if let Some(report) = &report
            && report["workflow"]["id"] == id
            && report["workflow"]["version"] == graph["version"]
        {
            matched = checkpoints(report, &graph, &bytes)?;
        }
        workflows.push(graph);
    }
    ensure!(
        report.is_none() || !matched.is_empty(),
        "no workflow matches the report ID and version"
    );
    Ok(json!({"workflows":workflows,"checkpoints":matched}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn downstream_design_uses_the_shipped_workflows_without_a_build() -> Result<()> {
        let templates = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");
        let payment = templates.join("settlement/src/workflows/payout/payout.takt.json");
        let permit = templates.join("takt/src/workflows/permit/permit.takt.json");
        let view = data(&[payment, permit], None)?;
        let workflows = rows(&view, "workflows")?;
        assert_eq!(workflows[0]["id"], "escrow.payout");
        let nodes = rows(&workflows[0], "nodes")?;
        assert_eq!(
            nodes.iter().map(|n| &n["name"]).collect::<Vec<_>>(),
            ["Credit", "Settle", "Done"]
        );
        assert!(rows(&nodes[0], "details")?.contains(&json!(["Method", "credit"])));
        assert_eq!(workflows[1]["start"], "Review");
        assert_eq!(view["checkpoints"], json!([]));
        Ok(())
    }

    #[test]
    fn nested_returns_follow_their_branch_and_choices_keep_order() -> Result<()> {
        let mut doc = json!({
            "FormatVersion":1, "Workflow":{"Id":"levels","Version":1}, "StartAt":"Outer",
            "States":{
                "Outer":{"Type":"Parallel","Branches":[{"StartAt":"Inner"},{"StartAt":"B"}],"Next":"Exit"},
                "Inner":{"Type":"Parallel","Branches":[{"StartAt":"A"},{"StartAt":"C"}],"Next":"Joined"},
                "A":{"Type":"Choice","Routes":[{"Select":"R.yes","Next":"Yes"},
                    {"Select":"R.wait","Next":"Again"},{"Select":"R.no","Next":"No"}]},
                "Again":{"Type":"Wait","Delay":"R.deadline","Next":"A"},
                "Yes":{"Type":"Succeed"}, "No":{"Type":"Fail"}, "C":{"Type":"Succeed"},
                "Joined":{"Type":"Succeed"}, "B":{"Type":"Succeed"}, "Exit":{"Type":"Succeed"}
            }
        });
        let view = graph(&doc)?;
        let nodes = rows(&view, "nodes")?;
        let node = |name: &str| nodes.iter().find(|n| n["name"] == name).unwrap();
        assert_eq!(node("A")["edges"][0]["label"], "R.yes");
        assert_eq!(node("Again")["edges"][0]["target"], "A");
        assert_eq!(node("Yes")["edges"][0]["target"], "Inner");
        assert_eq!(node("Yes")["edges"][0]["returnKind"], "success");
        assert_eq!(node("No")["edges"][0]["returnKind"], "failure");
        assert_eq!(node("Inner")["edges"][3]["returnKind"], "possibleFailure");
        assert_eq!(node("Joined")["edges"][0]["target"], "Outer");
        assert_eq!(node("Outer")["edges"][2]["label"], "After join");
        doc["States"]["Inner"]["Next"] = json!("B");
        assert!(graph(&doc).is_err());
        doc["States"]["Inner"]["Next"] = json!("Missing");
        assert!(graph(&doc).is_err());
        Ok(())
    }

    #[test]
    fn expose_only_consistent_checkpoints_for_the_exact_document() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let paths = [tmp.path().join("app.takt.json")];
        let report = tmp.path().join("report.json");
        let doc = json!({
            "FormatVersion":1,"Workflow":{"Id":"app","Version":7},"StartAt":"A/~",
            "States":{"A/~":{"Type":"Remote","Call":{"Method":"buy","payload":"secret"},
                "Catch":[{"Recovery":true,"When":"R.denied","Next":"Done"}],"Next":"Done"},
                "Done":{"Type":"Succeed"}}
        });
        receipt::write_json(&paths[0], &doc)?;
        let source = receipt::record(&paths[0])?;
        let first = "/States/A~1~0";
        let last = "/States/Done";
        let at = |step: u32, trace_index: u32, pointer: &str| {
            json!({
                "step":step,"state":{"traceIndex":trace_index,"traceActor":1},
                "source":{"workflow":"app","signature":"sig","pointer":pointer}
            })
        };
        let proof = json!({
            "schema":"cdk-rsx-app-proof-v2", "status":"conditional",
            "inputs":{"build":{"workflow":source}}, "workflow":{"id":"app","version":7,"signature":"sig"},
            "workflowTrace":{"status":"matched","actor":1,
                "observations":{"workflow":"app","version":7,"execution":"3","checkpoints":[
                    {"step":"seen","execution":"3","account":"secret"},
                    {"step":"paid","execution":"3","account":"secret"}]},
                "matches":[{"pointer":first,"step":"seen","modelStep":2},{"pointer":last,"step":"paid","modelStep":4}],
                "check":{"status":"bounded","violation":"TraceIncomplete",
                    "trace":[at(1,0,first),at(2,1,first),at(3,1,first),at(4,2,last)]}}
        });
        receipt::write_json(&report, &proof)?;
        let show = || data(&paths, Some(&report));
        let view = show()?;
        assert_eq!(
            view["workflows"][0]["nodes"][0]["edges"][0]["kind"],
            "Recovery"
        );
        assert_eq!(view["checkpoints"][0]["name"], "A/~");
        assert_eq!(view["checkpoints"][1]["modelStep"], 4);
        assert!(!view.to_string().contains("secret"));
        for (path, value) in [
            ("/workflow/version", json!(6)),
            ("/workflowTrace/status", json!("refuted")),
            ("/workflowTrace/check/trace/2/state/traceActor", json!(2)),
            ("/workflowTrace/matches/0/pointer", json!(last)),
            (
                "/workflowTrace/observations/checkpoints/1/execution",
                json!("4"),
            ),
            (
                "/workflowTrace/check/trace/1/source/signature",
                json!("old"),
            ),
        ] {
            let mut changed = proof.clone();
            *changed.pointer_mut(path).unwrap() = value;
            receipt::write_json(&report, &changed)?;
            assert!(show().is_err(), "accepted change to {path}");
        }
        receipt::write_json(&report, &proof)?;
        std::fs::write(&paths[0], doc.to_string())?;
        assert!(show().is_err());
        assert_eq!(data(&paths, None)?["checkpoints"], json!([]));
        Ok(())
    }
}
