//! Compose the locked generator's ordered state table with the compiled
//! participant declarations. No application selector or handler is executed.
use super::{array, field};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{fmt::Write as _, fs, path::Path};

const MODEL: &str = "WorkflowLifecycle";
const SAFETY: &str = "SPECIFICATION Spec\nINVARIANTS TypeOK PendingPreserved ReplaySafe\n";

pub(super) fn generate(model: &Path, workflow: &Value, participants: &[Value]) -> Result<Value> {
    let states = array(workflow, "states")?;
    let mut modes = Vec::new();
    let mut next = Vec::new();
    let mut unsupported = Vec::new();
    let mut witnesses = Vec::new();
    let mut success = false;
    let mut failure = false;
    let mut opaque_defaults = false;

    for (id, state) in states.iter().enumerate() {
        let pointer = field(state, "pointer")?;
        let kind = field(state, "kind")?;
        let definition = &state["definition"];
        ensure!(
            state["id"] == id && definition["Type"] == kind,
            "inconsistent generator state at {pointer}"
        );
        let mut mode = "";
        match kind {
            "Remote" => {
                let mut found = participants.iter().filter(|p| p["node"] == id);
                if let Some(p) = found.next()
                    && found.next().is_none()
                    && p["pointer"] == pointer
                    && let Some(s @ ("Reconcile" | "ReadOnly" | "Idempotent")) = p["safety"].as_str()
                {
                    mode = s;
                } else {
                    unsupported.push(json!({"pointer":pointer,
                        "reason":"Expected one matching compiled participant safety declaration"}));
                }
                let transport = state["transport"].as_str();
                if !matches!(transport, Some("Operation" | "Reactor" | "Native")) {
                    unsupported.push(json!({"pointer":pointer,
                        "reason":"Lifecycle requires a saved Takt request. Async handlers and unknown transports are unsupported"}));
                }
                witnesses.push((format!("ReachRemote{id}"), format!("UnknownAfterDispatch({id})")));
                match mode {
                    "ReadOnly" if matches!(transport, Some("Operation" | "Reactor")) => {
                        witnesses.push((format!("LifecyclePending{id}"), format!("PendingRead({id})")));
                    }
                    "Reconcile" => witnesses.push((format!("LifecycleRecovery{id}"), format!("Recovered({id})"))),
                    "Idempotent" => witnesses.push((format!("LifecycleRepeat{id}"), format!("Repeated({id})"))),
                    _ => {}
                }
                if matches!(mode, "Reconcile" | "Idempotent") {
                    witnesses.push((
                        format!("LifecycleLateReject{id}"),
                        format!("LateRejected({id})"),
                    ));
                }
            }
            "Choice" => {
                for (i, _) in array(definition, "Routes")?.iter().enumerate() {
                    witnesses.push((format!("LifecycleRoute{id}_{i}"),
                        format!("route = <<{id}, {i}>>")));
                }
            }
            "Wait" => witnesses.push((format!("LifecycleWait{id}"), format!("{id} \\in waited"))),
            "Local" | "Transform" | "Read" | "Succeed" | "Fail" => {}
            "Parallel" => {
                for (i, _) in array(definition, "Branches")?.iter().enumerate() {
                    unsupported.push(json!({"pointer":format!("{pointer}/Branches/{i}/StartAt"),
                        "reason":"Lifecycle cannot witness parallel branches and their join"}));
                }
            }
            _ => unsupported.push(json!({"pointer":pointer,
                "reason":format!("Lifecycle cannot model {kind} in a single sequential execution")})),
        }
        if matches!(kind, "Remote" | "Local") {
            let policy = &state["policy"];
            opaque_defaults |= policy["defaults"].is_string();
            for rule in array(policy, "retry")? {
                if rule["backoff"]["MaxRetries"].as_u64().is_none() {
                    unsupported.push(
                        json!({"pointer":format!("{}/Backoff", field(rule,"pointer")?),
                        "reason":"Lifecycle requires a literal retry budget"}),
                    );
                }
            }
        }
        modes.push(format!("\"{mode}\""));
        if definition["Next"].is_string() {
            next.push(id.to_string());
        }
        success |= kind == "Succeed" || definition["End"] == true;
        failure |= matches!(kind, "Fail" | "Local" | "Remote");
    }
    if opaque_defaults {
        unsupported.push(json!({"pointer":"/Defaults",
            "reason":"Lifecycle requires concrete timeout and retry defaults"}));
    }
    if !unsupported.is_empty() {
        return Ok(json!({"unsupported":unsupported, "checks":[]}));
    }
    if success {
        witnesses.push(("LifecycleSuccess".into(), "phase = \"Succeeded\"".into()));
    }
    if failure {
        witnesses.push(("LifecycleFailure".into(), "phase = \"Failed\"".into()));
    }

    // Reuse the generated escaping, names, pointers, edges and retry policies.
    // StateData ends on its own line. No variables or actions from the generic
    // policy experiment may participate in this graph's state space.
    let generated = fs::read_to_string(model.join("WorkflowData.tla"))?;
    let data = generated
        .strip_prefix("---- MODULE WorkflowData ----\n")
        .and_then(|s| s.split_once("\n>>\n"))
        .map(|(header, _)| header)
        .filter(|s| s.contains("\nStateData == <<\n"))
        .context("missing generated workflow table")?;
    let mut module = format!(
        "---- MODULE {MODEL} ----\n{data}\n>>\nSafetyByNode == <<{}>>\nHasNext == {{{}}}\n",
        modes.join(", "),
        next.join(", ")
    );
    module.push_str(include_str!("lifecycle.tla"));
    let mut checks = Vec::new();
    let mut check = |name: &str, violation: Option<&str>| -> Result<()> {
        let config = format!("{name}.cfg");
        let mut text = SAFETY.to_owned();
        if let Some(property) = violation {
            writeln!(text, "INVARIANT {property}")?;
        }
        fs::write(model.join(&config), text)?;
        checks.push(json!({"name":name, "module":MODEL, "config":config,
            "kind":if violation.is_some() {"witness"} else {"positive"},
            "expectedViolation":violation}));
        Ok(())
    };
    check("Lifecycle", None)?;
    for (name, goal) in witnesses {
        let violation = format!("Never{name}");
        writeln!(module, "{violation} == ~({goal})")?;
        check(&name, Some(&violation))?;
    }
    module.push_str("====\n");
    fs::write(model.join("WorkflowLifecycle.tla"), module)?;
    Ok(json!({"unsupported":[], "checks":checks}))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bundle() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        // Exercise the data boundary without a Java dependency in CLI tests.
        fs::write(
            dir.path().join("WorkflowData.tla"),
            "---- MODULE WorkflowData ----\nEXTENDS Naturals, Sequences\nStartAt == \"First\"\nStateData == <<\n  [id |-> 0]\n>>\nCONSTANT Mode\n====\n",
        )
        .unwrap();
        dir
    }

    fn names(graph: &Value) -> Vec<&str> {
        array(graph, "checks")
            .unwrap()
            .iter()
            .map(|case| {
                assert_eq!(case["module"], MODEL);
                let name = field(case, "name").unwrap();
                assert_eq!(case["config"], format!("{name}.cfg"));
                if name != "Lifecycle" {
                    assert_eq!(case["expectedViolation"], format!("Never{name}"));
                }
                name
            })
            .collect()
    }

    #[test]
    fn local_workflow_has_a_base_and_noninitial_goals() {
        let dir = bundle();
        let workflow = json!({"states":[
            {"id":0,"kind":"Wait","pointer":"/States/First","definition":{"Type":"Wait","Next":"Route"}},
            {"id":1,"kind":"Choice","pointer":"/States/Route","definition":{"Type":"Choice","Routes":[{"Next":"Save"},{"Next":"Refuse"}]}},
            {"id":2,"kind":"Local","pointer":"/States/Save","definition":{"Type":"Local","End":true},"policy":{"retry":[]}},
            {"id":3,"kind":"Fail","pointer":"/States/Refuse","definition":{"Type":"Fail"}}
        ]});
        let graph = generate(dir.path(), &workflow, &[]).unwrap();
        assert_eq!(
            names(&graph),
            [
                "Lifecycle",
                "LifecycleWait0",
                "LifecycleRoute1_0",
                "LifecycleRoute1_1",
                "LifecycleSuccess",
                "LifecycleFailure"
            ]
        );
        let module = fs::read_to_string(dir.path().join("WorkflowLifecycle.tla")).unwrap();
        assert!(module.contains("StartAt == \"First\""));
        assert!(!module.contains("CONSTANT Mode"));
        assert_eq!(
            fs::read_to_string(dir.path().join("Lifecycle.cfg")).unwrap(),
            SAFETY
        );
    }

    #[test]
    fn witnesses_follow_compiled_mode_and_possible_transport() {
        let mut workflow = json!({"states":[
            {"id":0,"kind":"Remote","pointer":"/States/First","transport":"Operation",
             "definition":{"Type":"Remote","End":true},"policy":{"retry":[]}}
        ]});
        for (safety, goal) in [
            ("Reconcile", "LifecycleRecovery0"),
            ("ReadOnly", "LifecyclePending0"),
            ("Idempotent", "LifecycleRepeat0"),
        ] {
            let dir = bundle();
            let participant = json!({"node":0,"pointer":"/States/First","safety":safety});
            let graph =
                generate(dir.path(), &workflow, std::slice::from_ref(&participant)).unwrap();
            let mut expected = vec!["Lifecycle", "ReachRemote0", goal];
            if safety != "ReadOnly" {
                expected.push("LifecycleLateReject0");
            }
            expected.extend(["LifecycleSuccess", "LifecycleFailure"]);
            assert_eq!(names(&graph), expected);
            let text = fs::read_to_string(dir.path().join("WorkflowLifecycle.tla")).unwrap();
            assert!(text.contains(&format!("SafetyByNode == <<\"{safety}\">>")));
        }
        let dir = bundle();
        workflow["states"][0]["transport"] = json!("Native");
        let read = json!({"node":0,"pointer":"/States/First","safety":"ReadOnly"});
        let graph = generate(dir.path(), &workflow, &[read]).unwrap();
        assert!(!names(&graph).contains(&"LifecyclePending0"));
    }

    #[test]
    fn unsupported_branches_and_modes_cannot_disappear_from_a_search() {
        let dir = bundle();
        let workflow = json!({"states":[
            {"id":0,"kind":"Parallel","pointer":"/States/First","definition":{"Type":"Parallel","Branches":[{"StartAt":"A"},{"StartAt":"B"}]}},
            {"id":1,"kind":"Remote","pointer":"/States/A","transport":"Operation","definition":{"Type":"Remote"},"policy":{"retry":[]}},
            {"id":2,"kind":"Local","pointer":"/States/B","definition":{"Type":"Local"},"policy":{"retry":[{"pointer":"/States/B/Retry/0","backoff":"R.policy"}]}}
        ]});
        let wrong = json!({"node":1,"pointer":"/States/B","safety":"Reconcile"});
        let graph = generate(dir.path(), &workflow, &[wrong]).unwrap();
        assert!(names(&graph).is_empty());
        let pointers: Vec<_> = array(&graph, "unsupported")
            .unwrap()
            .iter()
            .map(|row| field(row, "pointer").unwrap())
            .collect();
        assert_eq!(
            pointers,
            [
                "/States/First/Branches/0/StartAt",
                "/States/First/Branches/1/StartAt",
                "/States/A",
                "/States/B/Retry/0/Backoff"
            ]
        );
        assert!(!dir.path().join("WorkflowLifecycle.tla").exists());
    }
}
