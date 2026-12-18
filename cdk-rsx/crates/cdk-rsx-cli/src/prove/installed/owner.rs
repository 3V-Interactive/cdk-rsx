//! Check a finite, application-supplied transition table against an installed
//! owner. The oracle advances independently of the replies and physical state.
//! This inventories exported updates, not internal writers or callback bodies.
use super::{actor, array, field};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha224};
use std::collections::{BTreeMap, BTreeSet};
use wasmparser::{Parser, Payload};

type Object = Map<String, Value>;

fn object(value: &Value) -> Result<&Object> {
    value
        .as_object()
        .context("expected an object in owner scenario")
}

fn only(value: &Value, keys: &[&str]) -> Result<()> {
    for name in object(value)?.keys() {
        ensure!(keys.contains(&name.as_str()), "unknown owner field {name}");
    }
    Ok(())
}

fn principal(role: &str) -> Result<Value> {
    let seed: u8 = match role {
        "controller" => 1,
        "primary" => 11,
        "alternate" => 22,
        "guest" => return Ok(json!([4])),
        _ => bail!("unknown owner actor {role}"),
    };
    let mut bytes = Sha224::digest([seed]).to_vec();
    bytes.push(2);
    Ok(json!(bytes))
}

// Keep the JSON representation injective across JS BigInt, integer, text
// and principal bytes. All expected results come from the pinned scenario.
fn expand(value: &Value, role: Option<&str>) -> Result<Value> {
    Ok(match value {
        Value::String(s) if s.starts_with("$int:") => {
            let n = &s[5..];
            ensure!(
                n.parse::<i128>().is_ok_and(|v| v.to_string() == n)
                    || n.parse::<u128>().is_ok_and(|v| v.to_string() == n),
                "invalid integer {s}"
            );
            value.clone()
        }
        Value::String(s) if s == "$actor" => principal(role.context("missing actor")?)?,
        Value::String(s) if s.starts_with('$') && !s.starts_with("$$") => principal(&s[1..])?,
        Value::Array(values) => Value::Array(
            values
                .iter()
                .map(|v| expand(v, role))
                .collect::<Result<_>>()?,
        ),
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(k, v)| Ok((k.clone(), expand(v, role)?)))
                .collect::<Result<_>>()?,
        ),
        Value::Number(n) => {
            ensure!(
                n.as_i64().is_some_and(|v| v.unsigned_abs() < (1 << 53)),
                "use $int: for large Wire integers"
            );
            value.clone()
        }
        _ => value.clone(),
    })
}

pub(super) fn inventory(wasm: &[u8]) -> Result<Value> {
    let mut updates = BTreeSet::new();
    let mut lifecycle = BTreeSet::new();
    for payload in Parser::new(0).parse_all(wasm) {
        if let Payload::ExportSection(section) = payload? {
            for item in section {
                let name = item?.name;
                if let Some(method) = name.strip_prefix("canister_update ") {
                    ensure!(updates.insert(method), "duplicate update {method}");
                } else if name.starts_with("canister_") && !name.contains(' ') {
                    lifecycle.insert(name);
                }
            }
        }
    }
    ensure!(!updates.is_empty(), "installed image exports no updates");
    Ok(json!({"updates":updates,"lifecycle":lifecycle}))
}

pub(super) fn validate(spec: &Value, writers: &mut Value) -> Result<Vec<&'static str>> {
    only(
        spec,
        &[
            "kind",
            "args",
            "projection",
            "initial",
            "steps",
            "excludedUpdates",
            "history",
            "conserve",
        ],
    )?;
    if spec.get("args").is_some() {
        array(spec, "args")?;
        expand(&spec["args"], None)?;
    }
    let projection = object(&spec["projection"])?;
    let mut model = expand(&spec["initial"], None)?;
    ensure!(
        !projection.is_empty()
            && projection.len() <= 64
            && projection.keys().eq(object(&model)?.keys()),
        "supply the initial value for each of 1..64 owner queries"
    );
    for (name, query) in projection {
        only(query, &["actor", "method", "args"])?;
        ensure!(
            !name.trim().is_empty() && !field(query, "method")?.is_empty(),
            "missing projection name or method"
        );
        let role = query
            .get("actor")
            .map(|_| field(query, "actor"))
            .transpose()?
            .unwrap_or("guest");
        principal(role)?;
        array(query, "args")?;
        expand(&query["args"], Some(role))?;
    }
    let history = spec.get("history");
    if let Some(h) = history {
        only(h, &["method", "eventType", "chain", "fixedPage"])?;
        ensure!(
            h["chain"].as_u64().is_some_and(|id| id <= 255)
                && h.get("fixedPage").is_none_or(Value::is_boolean),
            "expected u8 history chain and optional boolean fixedPage"
        );
        ensure!(
            !field(h, "method")?.is_empty() && !field(h, "eventType")?.is_empty(),
            "missing history binding"
        );
    }
    let steps = array(spec, "steps")?;
    ensure!(
        (2..=256).contains(&steps.len()),
        "expected 2..256 owner steps"
    );
    let mut exercised: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut actors = BTreeSet::new();
    let mut claims = vec![
        "OwnerDecision",
        "OwnerProjection",
        "CommitMatchesPlan",
        "RefusalUnchanged",
    ];
    if let Some(groups) = spec.get("conserve") {
        totals(groups, &model)?;
        claims.push("ConservedTotals");
    }
    let (mut commits, mut refused, mut frame) = (0, false, false);
    let mut accepted = Vec::new();
    let mut elapsed = 0;
    for step in steps {
        let role = field(step, "actor")?;
        principal(role)?;
        actors.insert(role);
        let method = field(step, "method")?;
        let outcome = field(step, "outcome")?;
        exercised.entry(method).or_default().insert(outcome);
        array(step, "args")?;
        expand(&step["args"], Some(role))?;
        let mut keys = vec!["actor", "method", "args", "outcome"];
        if let Some(duration) = step.get("advanceMs") {
            keys.push("advanceMs");
            let ms = duration.as_u64().context("expected integer advanceMs")?;
            ensure!((1..=86400000).contains(&ms), "invalid time advance");
            elapsed += ms;
        }
        match outcome {
            "replay" => {
                keys.push("reply");
                let reply = expand(
                    step.get("reply").context("missing replay reply")?,
                    Some(role),
                )?;
                ensure!(
                    accepted.contains(&(role, method, expand(&step["args"], Some(role))?, reply)),
                    "replay must repeat a prior commit with identical actor, method, arguments and reply"
                );
                if !claims.contains(&"ReplayUnchanged") {
                    claims.push("ReplayUnchanged");
                }
            }
            "commit" | "refuse" => {
                keys.push("reply");
                let commit = outcome == "commit";
                let reply = expand(
                    step.get("reply").context("missing owner reply")?,
                    Some(role),
                )?;
                let tag = if commit { "ok" } else { "err" };
                ensure!(
                    reply == commit
                        || reply.is_null()
                        || reply.as_object().is_some_and(|r| r.len() == 1
                            && (r.contains_key(tag) || (commit && r.contains_key("some")))),
                    "expected a matching Result, Option, unit or boolean reply for {method}"
                );
                if commit {
                    accepted.push((role, method, expand(&step["args"], Some(role))?, reply));
                    commits += 1;
                    keys.push("patch");
                    let patch = expand(&step["patch"], Some(role))?;
                    let changes = object(&patch)?;
                    ensure!(!changes.is_empty(), "commit needs a nonempty owner patch");
                    frame |= changes.len() < projection.len();
                    for (key, value) in changes {
                        ensure!(
                            projection.contains_key(key) && model[key] != *value,
                            "unknown or unchanged patch key {key}"
                        );
                        model[key] = value.clone();
                    }
                    if history.is_some() {
                        keys.push("event");
                        expand(
                            step.get("event").context("missing recorded event")?,
                            Some(role),
                        )?;
                    }
                } else {
                    refused = true;
                }
            }
            "trap" | "reject" => {
                keys.push(outcome);
                ensure!(
                    !field(step, outcome)?.trim().is_empty(),
                    "missing expected {outcome} text"
                );
                let claim = unchanged(outcome);
                if !claims.contains(&claim) {
                    claims.push(claim);
                }
            }
            _ => bail!("unsupported owner outcome {outcome}"),
        }
        only(step, &keys)?;
    }
    ensure!(
        commits > 0 && refused && actors.len() >= 2,
        "exercise a commit, a business refusal and at least two actors"
    );
    ensure!(
        projection.len() == 1 || frame,
        "include an unchanged neighbor on at least one commit"
    );
    ensure!(elapsed <= 86400000, "advance at most one day");
    if elapsed > 0 {
        claims.push("TickUnchanged");
    }
    if frame {
        claims.push("UntouchedRows");
    }
    if history.is_some() {
        ensure!(commits <= 64, "at most 64 public records");
        claims.push("MatchingHistory");
    }
    let mut names: BTreeSet<_> = exercised
        .iter()
        .filter_map(|(&k, v)| v.contains("commit").then_some(k))
        .collect();
    if let Some(excluded) = spec.get("excludedUpdates") {
        for (name, reason) in object(excluded)? {
            ensure!(
                names.insert(name) && reason.as_str().is_some_and(|s| !s.trim().is_empty()),
                "duplicate update or missing exclusion reason for {name}"
            );
        }
    }
    let exported: BTreeSet<_> = array(writers, "updates")?
        .iter()
        .map(|v| v.as_str().context("invalid update"))
        .collect::<Result<_>>()?;
    for method in exercised.keys() {
        ensure!(
            exported.contains(method),
            "unknown scheduled update {method}"
        );
        ensure!(
            names.contains(method),
            "update {method} requires a commit or an explicit exclusion"
        );
    }
    let missing: Vec<_> = exported.difference(&names).copied().collect();
    let extra: Vec<_> = names.difference(&exported).copied().collect();
    ensure!(
        names == exported,
        "owner update inventory mismatch, missing {missing:?}, unknown {extra:?}"
    );
    writers["scheduledOutcomes"] = json!(exercised);
    writers["excludedUpdates"] = spec.get("excludedUpdates").cloned().unwrap_or(json!({}));
    Ok(claims)
}

fn unchanged(outcome: &str) -> &'static str {
    match outcome {
        "trap" => "TrapUnchanged",
        "replay" => "ReplayUnchanged",
        "reject" => "RejectUnchanged",
        "refuse" => "RefusalUnchanged",
        _ => unreachable!(),
    }
}

// Use checked mathematical sums over the declared nonnegative balances.
// The reference is the initial state, never the application's expected patch.
fn totals(groups: &Value, rows: &Value) -> Result<Value> {
    let groups = object(groups)?;
    ensure!(!groups.is_empty(), "missing conservation groups");
    let mut totals = Object::new();
    for (name, group) in groups {
        let paths = group.as_array().context("expected conservation pointers")?;
        ensure!(
            !name.trim().is_empty() && paths.len() >= 2,
            "a total needs a name and at least two balances"
        );
        let mut seen = BTreeSet::new();
        let mut total = 0u128;
        for path in paths {
            let path = path.as_str().context("expected JSON pointer")?;
            ensure!(
                path.starts_with('/')
                    && path.split('~').skip(1).all(|s| s.starts_with(['0', '1']))
                    && seen.insert(path),
                "invalid or repeated balance pointer {path}"
            );
            let value = rows
                .pointer(path)
                .with_context(|| format!("missing balance {path}"))?;
            let balance = value
                .as_u64()
                .map(u128::from)
                .or_else(|| value.as_str()?.strip_prefix("$int:")?.parse::<u128>().ok())
                .with_context(|| format!("expected unsigned balance at {path}"))?;
            total = total
                .checked_add(balance)
                .context("conserved sum exceeds u128")?;
        }
        totals.insert(name.clone(), json!(total.to_string()));
    }
    Ok(Value::Object(totals))
}

pub(super) fn evaluate(
    spec: &Value,
    claims: &[&str],
    trace: &Value,
    wasm: &str,
) -> Result<Vec<Value>> {
    let steps = array(trace, "steps")?;
    let schedule = array(spec, "steps")?;
    ensure!(
        trace["wasmSha256"] == wasm
            && !field(trace, "canister")?.is_empty()
            && steps.len() == schedule.len(),
        "unexpected installed image or incomplete owner schedule"
    );
    let mut model = expand(&spec["initial"], None)?;
    let conserved = spec
        .get("conserve")
        .map(|g| totals(g, &model))
        .transpose()?;
    let mut previous = &trace["initial"];
    let mut results = super::Comparisons::default();
    let history = spec.get("history").is_some();
    // A scheduled success alone is never evidence for a later replay.
    let mut confirmed = Vec::new();
    let mut missing_commit = None;
    let mut length = 0;
    let snapshot = |s: &Value| json!({"rows":s["rows"],"blocks":s["blocks"]});
    let check_rows = |state: &Value, n, results: &mut super::Comparisons| -> Result<()> {
        if let Some(total) = &conserved {
            results.compare(
                n,
                "ConservedTotals",
                total,
                &totals(&spec["conserve"], &state["rows"])?,
            );
        }
        ensure!(
            object(&state["rows"])?
                .keys()
                .eq(object(&spec["projection"])?.keys()),
            "incomplete owner projection"
        );
        for block in array(state, "blocks")? {
            ensure!(
                field(block, "digest")?.len() == 64 && field(block, "payload")?.len() % 2 == 0,
                "missing block data"
            );
        }
        Ok(())
    };
    check_rows(previous, 0, &mut results)?;
    results.compare(0, "OwnerProjection", &model, &previous["rows"]);
    if history {
        results.compare(0, "MatchingHistory", &json!([]), &previous["blocks"]);
    }
    for (i, (action, actual)) in schedule.iter().zip(steps).enumerate() {
        let n = i + 1;
        let role = field(action, "actor")?;
        let expected = |name: &str| expand(&action[name], Some(role));
        ensure!(
            actual["action"] == json!([role, action["method"], i])
                && actual["actor"] == actor(role)
                && actual["args"] == expected("args")?,
            "wrong owner request or actor at checkpoint {n}"
        );
        if let Some(ms) = action.get("advanceMs") {
            let after_tick = &actual["afterTick"];
            check_rows(after_tick, n, &mut results)?;
            ensure!(
                actual["elapsedMs"].as_u64() >= ms.as_u64(),
                "clock did not advance"
            );
            results.compare(
                n,
                "TickUnchanged",
                &snapshot(previous),
                &snapshot(after_tick),
            );
            if history {
                results.compare(
                    n,
                    "MatchingHistory",
                    &previous["blocks"],
                    &after_tick["blocks"],
                );
            }
            previous = after_tick;
        }
        check_rows(actual, n, &mut results)?;
        let responses: Vec<_> = ["trap", "reject", "reply"]
            .into_iter()
            .filter(|k| actual.get(k).is_some())
            .collect();
        let [kind] = responses.as_slice() else {
            bail!("missing or ambiguous owner reply")
        };
        let outcome = field(action, "outcome")?;
        let observed = &actual[*kind];
        if matches!(outcome, "trap" | "reject") {
            let marker = field(action, outcome)?;
            let matches = *kind == outcome && observed.as_str().is_some_and(|s| s.contains(marker));
            if matches {
                results.compare(n, "OwnerDecision", &json!(outcome), &json!(kind));
            } else {
                results.compare(
                    n,
                    "OwnerDecision",
                    &json!({outcome:marker}),
                    &json!({*kind:observed}),
                );
            }
        } else {
            results.compare(
                n,
                "OwnerDecision",
                &json!({"reply":expected("reply")?}),
                &json!({*kind:observed}),
            );
        }
        let request = || json!([role, action["method"], actual["args"], action["reply"]]);
        if outcome == "commit" {
            let patch = expected("patch")?;
            for key in object(&model)?.keys().cloned().collect::<Vec<_>>() {
                if let Some(value) = patch.get(&key) {
                    results.compare(
                        n,
                        "CommitMatchesPlan",
                        &json!({&key:value}),
                        &json!({&key:actual["rows"][&key]}),
                    );
                    model[&key] = value.clone();
                } else {
                    results.compare(
                        n,
                        "UntouchedRows",
                        &json!({&key:previous["rows"][&key]}),
                        &json!({&key:actual["rows"][&key]}),
                    );
                }
            }
            if history {
                let blocks = array(actual, "blocks")?;
                let event = field(actual, "eventHex")?;
                results.compare(
                    n,
                    "MatchingHistory",
                    &json!([length + 1, previous["blocks"], event]),
                    &json!([
                        blocks.len(),
                        &blocks[..blocks.len().min(length)],
                        blocks.get(length).map(|b| &b["payload"])
                    ]),
                );
            }
            length += 1;
        } else {
            let name = unchanged(outcome);
            let expected_response = if matches!(outcome, "reject" | "trap") {
                json!(outcome)
            } else {
                json!({"reply":expected("reply")?})
            };
            let actual_response = if *kind == "reply" {
                json!({"reply":observed})
            } else {
                json!(kind)
            };
            if outcome == "replay" && !confirmed.contains(&request()) {
                missing_commit.get_or_insert(n);
            } else {
                results.compare(
                    n,
                    name,
                    &json!([expected_response, snapshot(previous)]),
                    &json!([actual_response, snapshot(actual)]),
                );
            }
            if history {
                results.compare(n, "MatchingHistory", &previous["blocks"], &actual["blocks"]);
            }
        }
        results.compare(n, "OwnerProjection", &model, &actual["rows"]);
        if outcome == "commit" && results.failures.is_empty() {
            confirmed.push(request());
        }
        previous = actual;
    }
    let mut claims = results.claims(claims);
    if let Some(step) = missing_commit {
        let replay = claims
            .iter_mut()
            .find(|c| c["name"] == "ReplayUnchanged")
            .context("missing replay claim")?;
        if replay["status"] != "refuted" {
            replay["status"] = json!("unresolved");
            replay["observationStatus"] = json!("unresolved");
            replay["firstFailure"] = json!({"step":step,"expected":"a confirmed matching earlier commit","actual":"no matching commit in a passing prefix"});
        }
    }
    Ok(claims)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec() -> Value {
        json!({
            "kind":"owner", "projection":{"from":{"method":"balance","args":[0]},
                "to":{"method":"balance","args":[1]},"third":{"method":"balance","args":[2]}},
            "initial":{"from":7,"to":0,"third":0},
            "conserve":{"supply":["/from","/to","/third"]},
            "history":{"method":"blocks","eventType":"Transfer","chain":0},
            "excludedUpdates":{"pause":"controller maintenance"},
            "steps":[
                {"method":"send","args":[2],"actor":"primary","outcome":"commit",
                    "reply":{"ok":"$int:0"},"patch":{"from":5,"to":2},"event":{"amount":2}},
                {"method":"send","args":[2],"actor":"guest","outcome":"refuse","reply":{"err":"Unauthorized"}},
                {"method":"send","args":[3],"actor":"alternate","outcome":"trap","trap":"rollback"},
                {"method":"send","args":[2],"actor":"guest","outcome":"reject","reject":"guard","advanceMs":2}
            ]
        })
    }

    fn trace() -> Value {
        let model = spec();
        let initial = json!({"rows":model["initial"],"blocks":[]});
        let after = json!({"rows":{"from":5,"to":2,"third":0},"blocks":[{"digest":"ab".repeat(32),"payload":"02"}]});
        let steps: Vec<_> = array(&model, "steps")
            .unwrap()
            .iter()
            .enumerate()
            .map(|(i, step)| {
                let role = field(step, "actor").unwrap();
                let mut row = after.clone();
                row["actor"] = json!(actor(role));
                row["args"] = step["args"].clone();
                row["action"] = json!([role, "send", i]);
                for k in ["reply", "trap", "reject"] {
                    if let Some(value) = step.get(k) {
                        row[k] = value.clone();
                    }
                }
                if i == 0 {
                    row["eventHex"] = json!("02");
                }
                if i == 3 {
                    row["afterTick"] = after.clone();
                    row["elapsedMs"] = json!(2);
                }
                row
            })
            .collect();
        json!({"canister":"id","wasmSha256":"image","initial":initial,"steps":steps})
    }

    fn check(model: &Value, observations: &Value) -> Result<Vec<Value>> {
        let claims = validate(model, &mut json!({"updates":["send","pause"]}))?;
        evaluate(model, &claims, observations, "image")
    }

    #[test]
    fn loaded_updates_need_commits_or_reasons() {
        let mut writers = json!({"updates":["send","pause","refund"]});
        let mut model = spec();
        assert!(validate(&model, &mut writers).is_err());
        model["steps"][3]["method"] = json!("refund");
        assert!(
            validate(&model, &mut writers).is_err(),
            "guard-only call did not execute a write"
        );
        model["excludedUpdates"]["refund"] = json!("separate controller test");
        assert!(validate(&model, &mut writers).is_ok());
        model["excludedUpdates"]["send"] = json!("also exercised");
        assert!(validate(&model, &mut writers).is_err());
    }

    #[test]
    fn separate_decision_patch_history_frame_and_rollback_failures() {
        let all = check(&spec(), &trace()).unwrap();
        assert_eq!(all.len(), 10);
        assert!(
            all.iter()
                .all(|c| c["observationStatus"] == "bounded" && c["status"] == "conditional")
        );
        for (path, value, claim, first) in [
            ("/initial/rows/third", json!(1), "OwnerProjection", 0),
            ("/steps/0/rows/to", json!(3), "CommitMatchesPlan", 1),
            ("/steps/0/rows/third", json!(1), "UntouchedRows", 1),
            (
                "/steps/0/blocks/0/payload",
                json!("03"),
                "MatchingHistory",
                1,
            ),
            ("/steps/1/rows/from", json!(3), "RefusalUnchanged", 2),
            (
                "/steps/1/blocks/0/digest",
                json!("ef".repeat(32)),
                "MatchingHistory",
                2,
            ),
            ("/steps/2/rows/to", json!(3), "TrapUnchanged", 3),
            ("/steps/3/afterTick/rows/to", json!(4), "TickUnchanged", 4),
            ("/steps/3/rows/to", json!(4), "RejectUnchanged", 4),
        ] {
            let mut changed = trace();
            *changed.pointer_mut(path).unwrap() = value;
            let results = check(&spec(), &changed).unwrap();
            let found = results.iter().find(|c| c["id"] == claim).unwrap();
            assert_eq!(found["status"], "refuted", "{path}");
            assert_eq!(found["firstFailure"]["step"], first);
        }
        let mut wrong = trace();
        let last = wrong["steps"][3].as_object_mut().unwrap();
        last.remove("reject");
        last.insert("trap".into(), json!("guard"));
        let claims = check(&spec(), &wrong).unwrap();
        assert_eq!(claims[0]["status"], "refuted");
        assert!(
            claims
                .iter()
                .any(|c| c["name"] == "RejectUnchanged" && c["status"] == "refuted")
        );
        let mut tick = trace();
        tick["steps"][3]["afterTick"]["blocks"][0]["digest"] = json!("ef".repeat(32));
        tick["steps"][3]["blocks"] = tick["steps"][3]["afterTick"]["blocks"].clone();
        assert!(
            check(&spec(), &tick)
                .unwrap()
                .iter()
                .any(|c| c["name"] == "MatchingHistory" && c["status"] == "refuted")
        );
        assert!(totals(&json!({"x":["/k~","/k~0"]}), &json!({"k~":1})).is_err());
    }

    #[test]
    fn exact_replay_cannot_append_change_state_or_switch_actor() {
        let mut model = spec();
        let mut observation = trace();
        let mut replay = model["steps"][0].clone();
        replay["outcome"] = json!("replay");
        for key in ["patch", "event"] {
            replay.as_object_mut().unwrap().remove(key);
        }
        model["steps"].as_array_mut().unwrap().push(replay);
        let mut row = observation["steps"][0].clone();
        row["action"][2] = json!(4);
        row.as_object_mut().unwrap().remove("eventHex");
        observation["steps"].as_array_mut().unwrap().push(row);
        let status = |r: &Value| {
            check(&model, r)
                .unwrap()
                .into_iter()
                .find(|c| c["name"] == "ReplayUnchanged")
                .unwrap()["status"]
                .clone()
        };
        assert_eq!(status(&observation), "conditional");
        for (field, value) in [
            ("reply", json!({"ok":"$int:1"})),
            ("blocks", json!([])),
            ("rows", observation["initial"]["rows"].clone()),
        ] {
            let mut bad = observation.clone();
            bad["steps"][4][field] = value;
            assert_eq!(status(&bad), "refuted");
        }
        for (field, value) in [
            ("reply", json!({"err":"Unauthorized"})),
            ("blocks", json!([])),
            ("rows", observation["initial"]["rows"].clone()),
        ] {
            let mut bad = observation.clone();
            bad["steps"][0][field] = value;
            assert_eq!(status(&bad), "unresolved");
        }
        model["steps"][4]["actor"] = json!("guest");
        assert!(check(&model, &observation).is_err());
    }

    #[test]
    fn even_a_matching_bad_patch_cannot_mint_credits() {
        let mut bad = spec();
        bad["steps"][0]["patch"]["to"] = json!(3);
        let mut actual = trace();
        for row in actual["steps"].as_array_mut().unwrap() {
            row["rows"]["to"] = json!(3);
        }
        actual["steps"][3]["afterTick"]["rows"]["to"] = json!(3);
        let results = check(&bad, &actual).unwrap();
        let refuted: Vec<_> = results
            .iter()
            .filter(|c| c["status"] == "refuted")
            .map(|c| &c["id"])
            .collect();
        assert_eq!(refuted, [&json!("ConservedTotals")]);
    }

    #[test]
    fn incomplete_or_ambiguous_evidence_is_never_a_pass() {
        for path in [
            "/steps/0/args",
            "/steps/0/actor",
            "/steps/0/eventHex",
            "/steps/2/rows",
            "/steps/3/afterTick",
        ] {
            let mut bad = trace();
            *bad.pointer_mut(path).unwrap() = Value::Null;
            assert!(check(&spec(), &bad).is_err(), "{path}");
        }
        for (path, value) in [
            ("/steps/0/patch", json!({})),
            ("/steps/0/patch/to", json!(0)),
            ("/steps/1/outcome", json!("commit")),
            ("/steps/2/trap", json!("")),
            ("/steps/3/advanceMs", json!(0)),
            ("/steps/1/args", json!(["$int:01"])),
            ("/conserve/supply", json!(["/to", "/to"])),
            ("/history/chain", json!(256)),
        ] {
            let mut bad = spec();
            *bad.pointer_mut(path).unwrap() = value;
            assert!(check(&bad, &trace()).is_err(), "{path}");
        }
    }
}
