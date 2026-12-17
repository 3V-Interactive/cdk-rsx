//! Compose the locked generator's ordered state table with the compiled
//! participant declarations. No application selector or handler is executed.
use super::{array, field};
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use std::{fmt::Write as _, fs, path::Path};

const MODEL: &str = "WorkflowLifecycle";
pub(super) const SAFETY: &str =
    "SPECIFICATION Spec\nINVARIANTS TypeOK PendingPreserved ReplaySafe HandlerAccounting\n";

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
                if transport == Some("Handler") {
                    ensure!(
                        definition["Handler"].is_string() && state["operation"] == definition["Handler"],
                        "missing generated handler at {pointer}"
                    );
                    for (label, goal) in [
                        ("Return", "HandlerReturned"),
                        ("Timeout", "HandlerTimedOut"),
                        ("Detached", "HandlerDetached"),
                        ("Cleanup", "HandlerCleaned"),
                        ("Stranded", "HandlerStranded"),
                    ] {
                        witnesses.push((format!("Handler{label}{id}"),format!("{goal}({id})")));
                    }
                    if mode == "Reconcile" {
                        witnesses.push((format!("HandlerDenied{id}"),format!("HandlerDenied({id})")));
                    }
                    // The generator resolves rule zero for a timeout, including defaults.
                    if mode == "ReadOnly" && state["policy"]["automatic"] == true {
                        for (label, attempt) in [("Older", 1), ("Newer", 2)] {
                            witnesses.push((
                                format!("Handler{label}Wins{id}"),
                                format!("HandlerRaceReceived({id}, {attempt})"),
                            ));
                        }
                    }
                } else if matches!(transport, Some("Operation" | "Reactor" | "Native")) {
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
                } else {
                    unsupported.push(json!({"pointer":pointer,
                        "reason":"Unknown Remote transport in compiled workflow"}));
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

    let data = super::state_table(model)?;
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

#[cfg(test)]
mod handler_tests {
    use super::super::{Case, inputs, operation_model, pinned_test_jar, run_cases, tlc};
    use super::*;
    use std::{process::Command, time::Duration};

    #[test]
    fn only_a_bound_handler_can_generate_handler_checks() {
        let path = tempfile::tempdir().unwrap();
        let mut workflow = json!({"states":[{"id":0,"kind":"Remote","pointer":"/States/Pay",
          "transport":"Handler","operation":"ops.pay","definition":{"Type":"Remote","Handler":"ops.pay","End":true},
          "policy":{"retry":[]}}]});
        let rows = [json!({"node":0,"safety":"ReadOnly","pointer":"/States/Pay"})];
        assert!(
            generate(path.path(), &workflow, &[]).unwrap()["checks"]
                .as_array()
                .unwrap()
                .is_empty()
        );
        workflow["states"][0]["operation"] = json!("ops.other");
        assert!(generate(path.path(), &workflow, &rows).is_err());
        workflow["states"][0]["transport"] = json!("Other");
        assert_eq!(
            generate(path.path(), &workflow, &rows).unwrap()["unsupported"][0]["pointer"],
            "/States/Pay"
        );
    }

    fn handler_workflow(model: &Path) -> Value {
        let generator = std::env::var_os("TAKT_GEN").unwrap();
        assert!(
            Command::new(generator)
                .args([
                    "proof",
                    "../cdk-rsx-takt-generator/tests/fixtures/handler.takt.json"
                ])
                .arg(model)
                .args(["--scope", "crate::handler"])
                .status()
                .unwrap()
                .success()
        );
        let workflow: Value =
            serde_json::from_slice(&fs::read(model.join("workflow.json")).unwrap()).unwrap();
        fs::write(
            model.join("ICRules.tla"),
            inputs::asset("proofs/ic-protocol/ICRules.tla").unwrap(),
        )
        .unwrap();
        workflow
    }

    #[test]
    #[ignore = "downstream:workflow-ops uses pinned TLC and the locked generator"]
    fn generated_read_only_handler_races() {
        let out = tempfile::tempdir().unwrap();
        let model = out.path().join("model");
        let jar = pinned_test_jar();
        let workflow = handler_workflow(&model);
        let reader = [json!({"node":0,"safety":"ReadOnly","pointer":"/States/Send"})];
        let graph = generate(&model, &workflow, &reader).unwrap();
        let cases: Vec<Case> = serde_json::from_value(graph["checks"].clone()).unwrap();
        let check = |case: &Case| {
            tlc::check(&jar, &model, out.path(), case, Duration::from_secs(30)).unwrap_or_else(
                |e| {
                    let log = out.path().join(format!("{}.log", case.name));
                    panic!("{e}: {}", fs::read_to_string(log).unwrap())
                },
            )
        };
        let generated = |name: &str| cases.iter().find(|c| c.name == name).unwrap();
        assert_eq!(check(generated("Lifecycle"))["status"], "bounded");
        for (name, action) in [
            ("HandlerOlderWins0", "LateHandlerSuccess"),
            ("HandlerNewerWins0", "Receive"),
        ] {
            let result = check(generated(name));
            let trace = result["trace"].as_array().unwrap();
            let last = trace.last().unwrap();
            assert_eq!(last["action"], action);
            assert_eq!(last["state"]["attempt"], 2);
            assert_eq!(last["state"]["physical"], false);
            assert!(trace.iter().any(|s| s["action"] == "DetachHandler"));
            assert!(trace.iter().any(|s| s["action"] == "Retry"));
        }

        fs::write(
            model.join("Race.tla"),
            r#"---- MODULE Race ----
EXTENDS WorkflowLifecycle
NeverFenced == ~(HandlerRaceReceived(0, 1) /\ resolvedThrough = 2)
NeverHeld == ~(phase = "Succeeded" /\ HandlerWon(0, 2) /\ HandlerLoserHeld(0))
NeverDrained == ~(phase = "Succeeded" /\ HandlerWon(0, 1) /\ PhysicalSlots = 0)
===="#,
        )
        .unwrap();
        for name in ["NeverFenced", "NeverHeld", "NeverDrained"] {
            fs::write(
                model.join(format!("{name}.cfg")),
                format!("{SAFETY}INVARIANT {name}\n"),
            )
            .unwrap();
            check(&Case {
                kind: "witness".into(),
                expected_violation: Some(name.into()),
                ..Case::safety(name, "Race")
            });
        }

        // Keep the correct slot count but release the retry's ticket instead
        // of the winner's. Identity accounting must catch the wrong owner.
        let path = model.join("WorkflowLifecycle.tla");
        let module = fs::read_to_string(&path).unwrap();
        let mutant = module.replace(
            r"retained' = (retained \ {<<visit, 1>>}) \cup {<<visit, attempt>>}",
            "retained' = retained",
        );
        assert_ne!(module, mutant);
        fs::write(path, mutant).unwrap();
        let fault = check(generated("Lifecycle"));
        assert_eq!(fault["status"], "refuted");
        assert_eq!(fault["violation"], "HandlerAccounting");
        let trace = fault["trace"].as_array().unwrap();
        assert_eq!(trace.last().unwrap()["action"], "LateHandlerSuccess");
    }

    #[test]
    #[ignore = "downstream:workflow-ops uses pinned TLC and the locked generator"]
    fn generated_handler_and_application_projection() {
        let out = tempfile::tempdir().unwrap();
        let model = out.path().join("model");
        let jar = pinned_test_jar();
        let workflow = handler_workflow(&model);
        let rows = [json!({"node":0,"safety":"Reconcile","pointer":"/States/Send"})];
        let graph = generate(&model, &workflow, &rows).unwrap();
        assert_eq!(graph["unsupported"], json!([]));
        let mut checks: Vec<Case> = serde_json::from_value(graph["checks"].clone()).unwrap();
        assert!(checks.iter().any(|c| c.name == "HandlerDenied0"));
        assert!(!checks.iter().any(|c| c.name == "ReachRemote0"));
        let observer = r#"---- MODULE Owner ----
EXTENDS Naturals
Initial(first) == {0}
Advance(n, b, c) ==
    IF b.phase = "Suspended" /\ c.phase = "Resuming" /\ n < 2 THEN {n+1}
    ELSE {n}
===="#;
        operation_model(&model, "Owner", observer.as_bytes(), false, &mut checks).unwrap();
        fs::write(
            model.join("App.tla"),
            r#"---- MODULE App ----
EXTENDS WorkflowOperations
AtMostTwo == owner <= 2
FirstFenced == ~HandlerWon(0, 1)
NeverFencedRetry == ~(phase = "Suspended" /\ attempt = 2 /\ resolvedThrough = 1
                     /\ <<visit, 1>> \in retained /\ PhysicalSlots = 2)
NeverResumed == ~(phase = "Succeeded" /\ owner = 2 /\ attempt = 0 /\ interleaved)
===="#,
        )
        .unwrap();
        fs::write(
            model.join("Application.cfg"),
            "SPECIFICATION OperationSpec\nINVARIANTS AtMostTwo FirstFenced\n",
        )
        .unwrap();
        // A Reconcile task needs an explicit resolution before retry. The
        // original future can still run, but its result is now fenced.
        fs::write(
            model.join("Fence.cfg"),
            "SPECIFICATION OperationSpec\nINVARIANT NeverFencedRetry\n",
        )
        .unwrap();
        fs::write(
            model.join("Coverage.cfg"),
            "SPECIFICATION OperationSpec\nINVARIANT NeverResumed\n",
        )
        .unwrap();
        checks.push(Case::safety("Application", "App"));
        checks.push(Case {
            kind: "witness".into(),
            expected_violation: Some("NeverFencedRetry".into()),
            ..Case::safety("Fence", "App")
        });
        checks.push(Case {
            kind: "witness".into(),
            expected_violation: Some("NeverResumed".into()),
            ..Case::safety("Coverage", "App")
        });
        let results = run_cases(
            &checks,
            &jar,
            out.path(),
            60,
            &json!({"base":"Operations"}),
            &workflow,
            &rows,
        )
        .unwrap();
        for r in &results {
            assert_eq!(
                r["status"],
                "bounded",
                "{}",
                fs::read_to_string(out.path().join(r["log"].as_str().unwrap())).unwrap()
            );
        }
        let detached = results
            .iter()
            .find(|r| r["name"] == "HandlerDetached0")
            .unwrap();
        let steps = detached["trace"].as_array().unwrap();
        assert_eq!(steps.last().unwrap()["action"], "DetachHandler");
        assert!(steps.iter().any(|s| s["action"] == "Timeout"));
        let trace = results.last().unwrap()["trace"].as_array().unwrap();
        assert!(
            trace
                .iter()
                .filter(
                    |s| s["state"]["phase"] == "Resuming" && s["source"]["operation"] == "ops.send"
                )
                .count()
                >= 2
        );
        // An empty successor set must never become a way to filter bad traces.
        fs::write(
            model.join("Owner.tla"),
            observer.replace("THEN {n+1}", "THEN {}"),
        )
        .unwrap();
        let case = Case::safety("Operations", "WorkflowOperations");
        assert!(tlc::check(&jar, &model, out.path(), &case, Duration::from_secs(30)).is_err());
        let log = fs::read_to_string(out.path().join("Operations.log")).unwrap();
        assert!(log.contains("omitted a reachable transition"), "{log}");

        // A read-only retry can start while the old future is still running.
        // Retiring that old ticket must leave the new attempt live.
        let reader = [json!({"node":0,"safety":"ReadOnly","pointer":"/States/Send"})];
        generate(&model, &workflow, &reader).unwrap();
        fs::write(
            model.join("Overlap.tla"),
            r#"---- MODULE Overlap ----
EXTENDS WorkflowOperations
NeverReleased == ~(owner /\ attempt = 2 /\ physical /\ Logical /\ PhysicalSlots = 1)
===="#,
        )
        .unwrap();
        fs::write(
            model.join("Owner.tla"),
            r#"---- MODULE Owner ----
EXTENDS Naturals
Initial(first) == {FALSE}
Advance(seen, b, c) ==
    {seen \/ (b.physicalSlots = 2 /\ c.physicalSlots = 1 /\ c.physical /\ c.logical)}
===="#,
        )
        .unwrap();
        fs::write(
            model.join("Overlap.cfg"),
            "SPECIFICATION OperationSpec\nINVARIANTS HandlerAccounting NeverReleased\n",
        )
        .unwrap();
        let overlap = Case {
            kind: "witness".into(),
            expected_violation: Some("NeverReleased".into()),
            ..Case::safety("Overlap", "Overlap")
        };
        let result = tlc::check(&jar, &model, out.path(), &overlap, Duration::from_secs(30));
        assert!(
            result.is_ok(),
            "{}",
            fs::read_to_string(out.path().join("Overlap.log")).unwrap()
        );
    }
}
