//! Read a single exported Inspector snapshot. Only graph metadata, recorded
//! measurements and fixed Inspector categories belong in a shareable view.
//! Never forward the source document, status payload, details or error text.
use crate::compat;
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub(super) fn data(path: &Path) -> Result<Value> {
    project(&compat::load_document(path)?)
        .with_context(|| format!("read Takt Inspector recording {}", path.display()))
}

fn rows<'a>(row: &'a Value, key: &str) -> Result<&'a [Value]> {
    row[key]
        .as_array()
        .map(Vec::as_slice)
        .with_context(|| format!("expected {key} array"))
}

fn text<'a>(row: &'a Value, key: &str) -> Result<&'a str> {
    row[key]
        .as_str()
        .filter(|s| !s.is_empty() && s.len() <= 1024)
        .with_context(|| format!("invalid Inspector {key}"))
}

fn label(row: &Value) -> Result<&str> {
    text(
        row,
        if row.get("label_").is_some() {
            "label_"
        } else {
            "label"
        },
    )
}

// Motoko captures use decimal strings. Rust Wire Nat serializes as minimal
// little-endian bytes (including [] for zero), Int as (negative, magnitude).
fn nat(v: &Value) -> Result<u64> {
    if let Some(bytes) = v.as_array() {
        ensure!(bytes.len() <= 8, "oversized Wire Nat");
        let mut out = [0; 8];
        for (byte, item) in out.iter_mut().zip(bytes) {
            *byte = item.as_u64().context("invalid Wire byte")?.try_into()?;
        }
        ensure!(
            bytes.is_empty() || out[bytes.len() - 1] != 0,
            "noncanonical Wire Nat"
        );
        Ok(u64::from_le_bytes(out))
    } else if let Some(decimal) = v.as_str() {
        Ok(decimal.parse()?)
    } else {
        v.as_u64().context("expected Inspector integer")
    }
}

fn nanos(v: &Value) -> Result<i128> {
    if let Some(parts) = v.as_array() {
        ensure!(parts.len() == 2, "invalid Wire Int");
        let n = i128::from(nat(&parts[1])?);
        return Ok(if parts[0].as_bool().context("invalid Wire sign")? {
            ensure!(n != 0, "negative zero in Wire Int");
            -n
        } else {
            n
        });
    }
    if let Some(decimal) = v.as_str() {
        let n = decimal.parse::<i128>()?;
        ensure!(
            n.unsigned_abs() <= u128::from(u64::MAX),
            "oversized timestamp"
        );
        return Ok(n);
    }
    if let Some(signed) = v.as_i64() {
        return Ok(signed.into());
    }
    Ok(nat(v)?.into())
}

// Keep large IDs and counters distinct in JavaScript.
fn number(v: &Value) -> Result<Value> {
    let n = nat(v)?;
    Ok(if n <= 9_007_199_254_740_991 {
        json!(n)
    } else {
        json!(n.to_string())
    })
}

fn tag<'a>(v: &'a Value, allowed: &str) -> Result<&'a str> {
    let name = v.as_str().or_else(|| {
        v.as_object()
            .filter(|m| m.len() == 1)?
            .keys()
            .next()
            .map(String::as_str)
    });
    name.filter(|s| {
        allowed
            .split_ascii_whitespace()
            .any(|allowed| allowed == *s)
    })
    .context("invalid Inspector variant")
}

const EDGE: &str = "Success Catch Recovery Choice Branch Join";
const CERTAINTY: &str =
    "NotStarted Pending Unknown ConfirmedSuccess ConfirmedRejection ReportedFailure";

struct Capture<'a> {
    // Older Candid exports wrap every optional value in a zero/one array.
    candid: bool,
    origin: i128,
    names: BTreeMap<u64, &'a str>,
    execution: u64,
    version: u64,
}

impl<'a> Capture<'a> {
    fn opt<'v>(&self, v: &'v Value) -> Result<Option<&'v Value>> {
        if v.is_null() || !self.candid {
            return Ok((!v.is_null()).then_some(v));
        }
        let items = v.as_array().context("invalid Candid option")?;
        ensure!(items.len() <= 1, "invalid Candid option");
        Ok(items.first())
    }

    fn count(&self, v: &Value) -> Result<Option<Value>> {
        self.opt(v)?.map(number).transpose()
    }

    fn at(&self, v: &Value) -> Result<f64> {
        // Subtract before converting to floating point. Simulated rounds
        // can differ by a single nanosecond even at modern epoch times.
        Ok((nanos(v)? - self.origin) as f64 / 1_000_000.0)
    }

    fn when(&self, v: &Value) -> Result<Option<f64>> {
        self.opt(v)?.map(|t| self.at(t)).transpose()
    }

    fn name(&self, id: &Value) -> Result<&'a str> {
        self.names
            .get(&nat(id)?)
            .copied()
            .context("unknown Inspector state")
    }

    fn error<'v>(&self, row: &'v Value) -> Result<Option<&'v str>> {
        self.opt(&row["error"])?
            .map(|e| tag(&e["category"], "App Unknown Timeout Capacity"))
            .transpose()
    }

    fn check_key(&self, key: &Value) -> Result<()> {
        ensure!(
            nat(&key["execution"])? == self.execution && nat(&key["version"])? == self.version,
            "Inspector key belongs to a different execution or version"
        );
        Ok(())
    }

    fn attempt(&self, row: &Value) -> Result<Value> {
        let mut out = json!({
            "attempt":number(&row["attempt"])?,
            "startedAt":self.at(&row["startedAt"])?,
            "finishedAt":self.when(&row["finishedAt"])?,
            "certainty":tag(&row["certainty"],CERTAINTY)?,
            "error":self.error(row)?,
        });
        if let Some(metrics) = self.opt(&row["metrics"])? {
            out["scope"] = tag(&metrics["scope"], "Handler Message")?.into();
            out["instructions"] = number(&metrics["instructions"])?;
            out["handlerStartedAt"] = self.at(&metrics["startedAt"])?.into();
            out["handlerFinishedAt"] = json!(self.when(&metrics["finishedAt"])?);
            if let Some(remote) = self.opt(&metrics["remote"])? {
                out["remoteInstructions"] = number(&remote["instructions"])?;
                out["remoteElapsedNanos"] = number(&remote["elapsedNanos"])?;
            }
        }
        Ok(out)
    }

    fn step(&self, row: &Value, visit: bool) -> Result<Value> {
        self.check_key(&row["key"])?;
        let status = tag(
            &row["status"],
            "Ready Queued Running Received Retrying Waiting Joining Blocked Completed Failed",
        )?;
        let mut out = json!({
            "name":self.opt(&row["nodeId"])?.map(|id| self.name(id)).transpose()?,
            "status":status, "error":self.error(row)?,
            "certainty":tag(&row["certainty"],CERTAINTY)?,
            "attemptCount":number(&row["attemptCount"])?,
            "retryAt":self.when(&row["retryAt"])?,
            "wakeAt":self.when(&row["wakeAt"])?,
        });
        if status == "Blocked" {
            out["blockReason"] = tag(
                &row["status"]["Blocked"],
                "Unknown Timeout RetryExhausted StorageLimit",
            )?
            .into();
        }
        if let Some(key) = self.opt(&row["operationKey"])? {
            self.check_key(key)?;
            let parts = ["namespace", "execution", "node", "visit", "version"]
                .iter()
                .map(|k| nat(&key[*k]).map(|n| n.to_string()))
                .collect::<Result<Vec<_>>>()?;
            out["operation"] = parts.join(":").into();
        }
        if let Some(parent) = self.opt(&row["parent"])? {
            out["branch"] = number(&parent["branch"])?;
            if visit {
                out["parent"] = number(&parent["visit"])?;
            } else {
                out["parentNode"] = number(&parent["node"])?;
            }
        }
        if let Some(progress) = self.opt(&row["branchProgress"])? {
            out["branchProgress"] = json!({"completed":number(&progress["completed"])?,"total":number(&progress["total"])?});
        }
        if visit {
            out["id"] = number(&row["id"])?;
            out["enteredAt"] = self.at(&row["enteredAt"])?.into();
            out["updatedAt"] = self.at(&row["updatedAt"])?.into();
            out["finishedAt"] = json!(self.when(&row["finishedAt"])?);
            out["instructions"] = json!(self.count(&row["instructions"])?);
            out["attemptsTruncated"] = json!(row["attemptsTruncated"] == true);
            out["attempts"] = Value::Array(
                rows(row, "attempts")?
                    .iter()
                    .map(|a| self.attempt(a))
                    .collect::<Result<_>>()?,
            );
        }
        Ok(out)
    }
}

// Match edges by endpoints, category and order. The same pair can be
// connected by several routes. Visit adjacency never proves a transition.
type Selections<'a> = BTreeSet<(&'a str, &'a str, &'a str, u64)>;

fn history_events<'a>(
    capture: &Capture<'a>,
    history: &'a Value,
    trace: &Value,
    selected: &mut Selections<'a>,
) -> Result<Vec<Value>> {
    let mut events = vec![];
    if !history.is_null() {
        if let Some(session) = capture.opt(&history["session"])? {
            ensure!(
                nat(session)? == nat(&trace["session"])?,
                "different Inspector history session"
            );
        }
        for row in rows(history, "events")? {
            if let Some(key) = capture.opt(&row["key"])? {
                capture.check_key(key)?;
            }
            let kind = tag(
                &row["kind"],
                "Entered Observed AttemptStarted AttemptFinished HandlerStarted HandlerFinished RetryScheduled Waiting Blocked Resumed Restored Completed Transition Fork Join ExecutionFinished DefinitionChanged",
            )?;
            let payload = &row["kind"][kind];
            let mut event = json!({
                "kind":kind, "sequence":number(&row["sequence"])?,
                "at":capture.at(&row["at"])?,
                "name":capture.opt(&row["nodeId"])?.map(|i| capture.name(i)).transpose()?,
                "visit":capture.count(&row["visit"])?,
                "error":capture.error(row)?,
            });
            if let Some(context) = capture.opt(&row["context"])? {
                event["context"] = json!({
                    "id":number(&context["id"])?,
                    "epoch":number(&context["epoch"])?,
                    "kind":tag(&context["kind"],"Update Run Remote Reply Recovery Upgrade")?,
                });
            }
            if matches!(
                kind,
                "AttemptStarted"
                    | "AttemptFinished"
                    | "HandlerStarted"
                    | "HandlerFinished"
                    | "RetryScheduled"
            ) {
                event["attempt"] = number(&payload["attempt"])?;
            }
            if kind == "AttemptFinished" {
                event["certainty"] = tag(&payload["certainty"], CERTAINTY)?.into();
            }
            if kind == "Waiting" {
                event["wakeAt"] = capture.at(&payload["until"])?.into();
            }
            if kind == "RetryScheduled" {
                event["retryAt"] = capture.at(&payload["at"])?.into();
            }
            if kind == "Transition"
                && let (Some(from), Some(to)) =
                    (capture.opt(&payload["from"])?, capture.opt(&payload["to"])?)
            {
                let target = capture.name(to)?;
                let route = tag(&payload["kind"], EDGE)?;
                selected.insert((capture.name(from)?, target, route, nat(&payload["order"])?));
                event["target"] = target.into();
                event["route"] = route.into();
            }
            events.push(event);
        }
    }

    Ok(events)
}

fn graph_nodes<'a>(
    capture: &Capture<'a>,
    states: &[Value],
    edges: &'a [Value],
    start: &str,
    mut selected: Selections<'a>,
) -> Result<Vec<Value>> {
    let mut routes = BTreeMap::<_, Vec<_>>::new();
    for edge in edges {
        let name = capture.name(&edge["from"])?;
        let target = capture.name(&edge["to"])?;
        let kind = tag(&edge["kind"], EDGE)?;
        let recorded = selected.remove(&(name, target, kind, nat(&edge["order"])?));
        let kind = match kind {
            "Success" => "Next",
            "Choice" => "Route",
            other => other,
        };
        routes
            .entry(name)
            .or_default()
            .push(json!({"target":target, "kind":kind, "label":label(edge)?, "selected":recorded}));
    }
    let mut nodes = vec![];
    for state in states {
        let name = capture.name(&state["id"])?;
        let mut routes = routes.remove(name).unwrap_or_default();
        let mut details = vec![];
        let declared = tag(
            &state["kind"],
            "Task Pass Wait Parallel Select Choice Succeed Fail",
        )?;
        // The Inspector calls both success and failure edges "Join". Never
        // infer successful completion from that label or a missing successor.
        for edge in routes.iter_mut().filter(|e| e["kind"] == "Join") {
            let terminal = state["kind"][declared]
                .get("next")
                .map(|next| tag(next, "Next End"))
                .transpose()?
                == Some("End");
            let mut projected =
                super::takt::branch_return(declared, terminal, text(edge, "target")?);
            projected["selected"] = edge["selected"].take();
            *edge = projected;
        }
        let kind = match declared {
            "Task" => {
                let task = &state["kind"]["Task"];
                details.push(json!([
                    "Safety",
                    tag(&task["safety"], "ReadOnly Idempotent Reconcile")?
                ]));
                details.push(json!([
                    "Task timeout",
                    format!("{} ms", nat(&task["timeoutMillis"])?)
                ]));
                details.push(json!([
                    "On exhaustion",
                    tag(&task["onExhausted"], "Fail Pause")?
                ]));
                if let Some(ms) = capture.opt(&state["callTimeoutMillis"])? {
                    details.push(json!(["Call timeout", format!("{} ms", nat(ms)?)]));
                }
                for rule in rows(task, "retry")? {
                    details.push(json!([
                        "Retry policy",
                        format!(
                            "{} retries · {} ms interval",
                            nat(&rule["maxRetries"])?,
                            nat(&rule["intervalMillis"])?
                        )
                    ]));
                }
                capture
                    .opt(&state["execution"])?
                    .map(|v| tag(v, "Remote Local"))
                    .transpose()?
                    .unwrap_or("Task")
            }
            "Select" => "Choice",
            other => other,
        };
        nodes.push(
            json!({"name":name,"label":label(state)?,"kind":kind,"details":details,"edges":routes}),
        );
    }
    ensure!(
        selected.is_empty(),
        "recorded transition missing from graph"
    );
    nodes.sort_by_key(|n| n["name"] != start);

    Ok(nodes)
}

fn project(input: &Value) -> Result<Value> {
    let bundle = input.get("Snapshot").unwrap_or(input);
    let snapshot = bundle.get("snapshot").unwrap_or(bundle);
    let execution = &snapshot["execution"];
    let mut capture = Capture {
        candid: snapshot["graph"].is_array(),
        origin: nanos(&execution["createdAt"])?,
        execution: nat(&execution["id"])?,
        version: nat(&execution["version"])?,
        names: BTreeMap::new(),
    };
    let graph = capture
        .opt(&snapshot["graph"])?
        .context("recording has no matching graph")?;
    let id = text(graph, "workflowId")?;
    ensure!(
        execution["workflowId"] == id && nat(&graph["version"])? == capture.version,
        "Inspector graph does not match execution"
    );
    let states = rows(graph, "states")?;
    let edges = rows(graph, "edges")?;
    ensure!(
        (1..=128).contains(&states.len()) && edges.len() <= 512,
        "unsupported Inspector graph size"
    );
    let mut unique = BTreeSet::new();
    for state in states {
        let name = text(state, "stableId")?;
        ensure!(
            unique.insert(name) && capture.names.insert(nat(&state["id"])?, name).is_none(),
            "duplicate Inspector state"
        );
    }
    let trace = &execution["tracing"]["On"];
    let history = &bundle["history"];
    let mut selected = BTreeSet::new();
    let events = history_events(&capture, history, trace, &mut selected)?;
    let start = capture.name(&graph["start"])?;
    let nodes = graph_nodes(&capture, states, edges, start, selected)?;
    let mut ids = BTreeSet::new();
    let mut visits = vec![];
    for row in rows(execution, "visits")? {
        ensure!(ids.insert(nat(&row["id"])?), "duplicate Inspector visit");
        visits.push(capture.step(row, true)?);
    }
    let mut current = vec![];
    if execution.get("current").is_some() {
        for row in rows(execution, "current")? {
            current.push(capture.step(row, false)?);
        }
    }
    let active = rows(execution, "activeVisitIds")?
        .iter()
        .map(number)
        .collect::<Result<Vec<_>>>()?;
    let truncated = execution["visitsTruncated"] == true
        || execution["history"]["truncated"] == true
        || history["truncated"] == true
        || capture.opt(&history["nextFrom"])?.is_some();
    let recording = json!({
        "id":number(&execution["id"])?,
        "status":tag(&execution["status"],"Running Blocked DefinitionChanged Succeeded Failed")?,
        "error":capture.error(execution)?,
        "originNanos":capture.origin.to_string(),
        "createdAt":0, "updatedAt":capture.at(&execution["updatedAt"])?,
        "finishedAt":capture.when(&execution["finishedAt"])?,
        "tracing":execution.get("tracing").map(|v| tag(v,"On Off")).transpose()?,
        "partial":trace["partial"] == true,
        "truncated":truncated,
        "visits":visits, "activeVisitIds":active, "current":current, "events":events,
    });
    Ok(json!({
        "workflows":[{"id":id,"version":number(&graph["version"])?,"start":start,"nodes":nodes}],
        "checkpoints":[], "recording":recording,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_recorded_costs_and_only_explicit_transitions() -> Result<()> {
        let start = "1710000000000000000";
        let end = "1710000000000000007";
        let key = json!({"namespace":"1","execution":"5","version":"2","node":"0","visit":"8"});
        let attempt = json!({
            "attempt":"1","startedAt":start,"finishedAt":[end],
            "certainty":{"ConfirmedRejection":null},
            "error":[{"category":{"App":null},"text":"private"}],
            "metrics":[{"scope":{"Handler":null},"startedAt":start,"finishedAt":[end],
                "instructions":"77","remote":[{"instructions":"81","elapsedNanos":"5"}]}]
        });
        let visit = json!({
            "id":"6","nodeId":["1"],"key":key,"operationKey":[key],
            "enteredAt":start,"updatedAt":end,"finishedAt":[end],
            "status":{"Failed":null},"certainty":{"ConfirmedRejection":null},
            "instructions":[],"attemptCount":"1","attempts":[attempt]
        });
        let mut input = json!({
            "source":"private", "graph":[{
                "workflowId":"example","version":"2","start":"1",
                "states":[
                    {"id":"0","stableId":"Done","label":"Done","kind":{"Succeed":null}},
                    {"id":"1","stableId":"Send","label":"Send request","execution":[{"Remote":null}],
                     "kind":{"Task":{"safety":{"ReadOnly":null},"timeoutMillis":"75","onExhausted":{"Pause":null},"retry":[]}}}
                ],
                "edges":[
                    {"from":"1","to":"0","kind":{"Success":null},"label":"Success","order":"0"},
                    {"from":"1","to":"0","kind":{"Catch":null},"label":"Catch","order":"0"}
                ]
            }],
            "execution":{
                "id":"5","workflowId":"example","version":"2","status":{"Succeeded":null},
                "createdAt":start,"updatedAt":end,"finishedAt":[end],
                "tracing":{"On":{"session":"3","partial":false}},
                "activeVisitIds":[],
                "details":[{"name":"account","text":"private"}],
                "visits":[visit]
            },
            "history":{"session":["3"],"events":[{
                "key":[key],"nodeId":["1"],"visit":["6"],"sequence":"12","at":end,
                "context":[{"id":"7","epoch":"4","kind":{"Run":null},"payload":"private"}],
                "kind":{"Transition":{"from":["1"],"to":["0"],"kind":{"Catch":null},"order":"0"}}
            }]}
        });
        let result = project(&input)?;
        assert!(!result.to_string().contains("private"));
        let start = &result["workflows"][0]["nodes"][0];
        assert_eq!(start["kind"], "Remote");
        assert_eq!(start["edges"][0]["selected"], false);
        assert_eq!(start["edges"][1]["selected"], true);
        assert_eq!(
            result["recording"]["events"][0]["context"],
            json!({"id":7,"epoch":4,"kind":"Run"})
        );
        let visit = &result["recording"]["visits"][0];
        assert_eq!(visit["operation"], "1:5:0:8:2");
        assert_eq!(visit["finishedAt"], 0.000007);
        assert!(visit["instructions"].is_null());
        let attempt = &visit["attempts"][0];
        assert_eq!(attempt["instructions"], 77);
        assert_eq!(attempt["remoteInstructions"], 81);
        assert_eq!(attempt["remoteElapsedNanos"], 5);
        assert_eq!(attempt["error"], "App");
        for (pointer, replacement) in [
            ("/execution/version", json!("1")),
            ("/execution/visits/0/key/execution", json!("3")),
            ("/history/session", json!(["4"])),
            ("/history/events/0/kind/Transition/order", json!("1")),
        ] {
            let previous = input.pointer_mut(pointer).unwrap().take();
            *input.pointer_mut(pointer).unwrap() = replacement;
            assert!(project(&input).is_err(), "accepted {pointer}");
            *input.pointer_mut(pointer).unwrap() = previous;
        }
        Ok(())
    }

    #[test]
    fn rust_snapshot_keeps_current_state_separate_and_unmapped_visits_unmapped() -> Result<()> {
        // [] is Nat(0), including in a Some(0). Only null means None.
        let key = json!({"namespace":[],"execution":[0,1],"version":[2],"node":[],"visit":[]});
        let visit = json!({"id":[],"key":key,"nodeId":null,"status":"Completed",
                    "certainty":"Unknown","attemptCount":[],"attempts":[],
                    "enteredAt":[false,[]],"updatedAt":[false,[1]],"finishedAt":[false,[1]]});
        let snapshot = json!({
            "graph":{"workflowId":"example","version":[2],"start":[],
                "states":[{"id":[],"stableId":"Hold","label_":"Hold","kind":{"Wait":{"next":"End"}}}],
                "edges":[]},
            "execution":{"workflowId":"example","version":[2],"id":[0,1],"status":"Running",
                "createdAt":[false,[]],"updatedAt":[false,[64,66,15]],"finishedAt":null,
                "tracing":{"On":{"session":[],"partial":true}},
                "activeVisitIds":[],
                "current":[{"key":key,"nodeId":[],"status":"Waiting","certainty":"NotStarted",
                            "attemptCount":[],"wakeAt":[false,[128,132,30]]}],
                "visits":[visit]
            }
        });
        let bare = project(&snapshot)?;
        let bundle =
            project(&json!({"Snapshot":{"snapshot":snapshot,"history":null,"status":"private"}}))?;
        assert_eq!(bare, bundle);
        let run = &bare["recording"];
        assert_eq!(run["id"], 256);
        assert_eq!(run["updatedAt"], 1.0);
        assert_eq!(run["partial"], true);
        assert_eq!(run["visits"].as_array().unwrap().len(), 1);
        assert!(run["visits"][0]["name"].is_null());
        assert_eq!(run["current"][0]["name"], "Hold");
        assert_eq!(run["current"][0]["wakeAt"], 2.0);
        assert!(run["current"][0].get("enteredAt").is_none());
        assert_eq!(run["events"], json!([]));
        Ok(())
    }
}
