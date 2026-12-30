//! Generate one control model over the locked Takt table, with a separate
//! execution ordinal for each admitted instance and a shared scheduler.
use super::{array, projection, state_table};
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use std::{fs, path::Path};

pub(super) const SAFETY: &str = "CompositionOK SignalBound JoinOrder LocalContinuation";

pub(super) fn generate_bounded(
    model: &Path,
    workflow: &Value,
    participants: &[Value],
    executions: usize,
    window: Option<usize>,
    fault_limit: Option<usize>,
) -> Result<Value> {
    ensure!(
        (1..i32::MAX as usize).contains(&executions)
            && window.is_none_or(|w| (1..i32::MAX as usize).contains(&w))
            && fault_limit.is_none_or(|f| (1..i32::MAX as usize).contains(&f)),
        "use positive composition bounds below 2147483647"
    );
    let states = array(workflow, "states")?;
    let bounds = json!({
        "executions":executions,
        "visitsPerExecution":states.len(),
        "attemptsPerVisit":2,
        "unsettledSiblingsPerFork":window,
        "faultOutcomesPerExecution":fault_limit,
        "cutoff":"Limit suspends a lane before starting an excess visit or retry",
        "scope":"One registered graph, symbolic Rust decisions and time, external notices and peer outcomes"
    });
    let mut modes = Vec::new();
    let mut next = Vec::new();
    let mut unsupported = Vec::new();
    for (id, state) in states.iter().enumerate() {
        let projection::State {
            pointer,
            kind,
            definition,
            mode,
        } = projection::decode(id, state, participants, &mut unsupported)?;
        match kind {
            "Remote" => {
                if !matches!(
                    state["transport"].as_str(),
                    Some("Handler" | "Operation" | "Native" | "Reactor")
                ) {
                    unsupported
                        .push(json!({"pointer":pointer, "reason":"Unknown Remote transport"}));
                }
            }
            "Local" | "ScheduleWorkflow" | "AwaitEvent" | "Parallel" | "Choice" | "Read"
            | "Transform" | "Wait" | "Succeed" | "Fail" => {}
            _ => unsupported.push(json!({"pointer":pointer,
                "reason":format!("Composition does not support {kind}")})),
        }
        if matches!(kind, "Local" | "Remote" | "ScheduleWorkflow") {
            let policy = projection::policy(state)?;
            if policy.opaque_defaults {
                unsupported.push(json!({"pointer":pointer,"reason":"Composition requires concrete task defaults"}));
            }
            for pointer in policy.nonliteral {
                unsupported.push(json!({"pointer":pointer,
                    "reason":"Composition requires a literal retry budget"}));
            }
        }
        modes.push(format!("\"{mode}\""));
        if definition["Next"].is_string() {
            next.push(id.to_string());
        }
    }
    if !unsupported.is_empty() {
        return Ok(json!({"unsupported":unsupported, "checks":[], "bounds":bounds}));
    }
    let table = state_table(model)?;
    fs::write(
        model.join("WorkflowComposed.tla"),
        format!(
            "---- MODULE WorkflowComposed ----\n{table}\n>>\nSafetyByNode == <<{}>>\nHasNext == {{{}}}\nExecutionCount == {executions}\nExecutions == 1..ExecutionCount\nWindow == {}\nFaultLimit == {}\n{}",
            modes.join(", "),
            next.join(", "),
            window.unwrap_or(0),
            fault_limit.unwrap_or(0),
            include_str!("composed.tla")
        ),
    )?;
    let mut checks = vec![];
    for (name, kind, witness) in [
        ("Composed", "positive", None),
        ("ComposedProgress", "witness", Some("NeverComposedProgress")),
    ] {
        let config = format!("{name}.cfg");
        let extra = witness.map(|w| format!(" {w}")).unwrap_or_default();
        fs::write(
            model.join(&config),
            format!("SPECIFICATION Spec\nINVARIANTS {SAFETY}{extra}\n"),
        )?;
        checks.push(json!({"name":name,"module":"WorkflowComposed","kind":kind,
            "config":config,"expectedViolation":witness}));
    }
    Ok(json!({"unsupported":unsupported,"checks":checks, "bounds":bounds}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prove::{Case, pinned_test_jar, tlc};
    use std::{process::Command, time::Duration};

    #[test]
    fn missing_safety_and_unknown_states_are_unresolved() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let source = json!({"states":[
            {"id":0,"kind":"Remote","pointer":"/States/Call","transport":"Handler",
             "definition":{"Type":"Remote"},"policy":{"retry":[]}},
            {"id":1,"kind":"NewKind","pointer":"/States/New","definition":{"Type":"NewKind"}}
        ]});
        let generate = |n, w, f| generate_bounded(dir.path(), &source, &[], n, w, f);
        assert!(generate(0, None, None).is_err());
        assert!(generate(1, Some(0), None).is_err());
        assert!(generate(1, None, Some(0)).is_err());
        let graph = generate(2, Some(2), Some(1))?;
        assert_eq!(graph["bounds"]["visitsPerExecution"], 2);
        assert_eq!(graph["bounds"]["unsettledSiblingsPerFork"], 2);
        assert_eq!(graph["bounds"]["faultOutcomesPerExecution"], 1);
        assert_eq!(array(&graph, "unsupported")?.len(), 2);
        assert!(array(&graph, "checks")?.is_empty());
        assert!(!dir.path().join("WorkflowComposed.tla").exists());
        Ok(())
    }

    fn check_all(
        model: &Path,
        graph: &Value,
        module: &str,
        witnesses: &[&str],
        mutants: &[(&str, &str, &str, &str)],
    ) -> Result<()> {
        let jar = pinned_test_jar();
        let mut cases: Vec<Case> = serde_json::from_value(graph["checks"].clone())?;
        for &invariant in witnesses {
            fs::write(
                model.join(format!("{invariant}.cfg")),
                format!("SPECIFICATION Spec\nINVARIANTS {SAFETY} {invariant}\n"),
            )?;
            cases.push(Case {
                kind: "witness".into(),
                expected_violation: Some(invariant.into()),
                ..Case::safety(invariant, module)
            });
        }
        let generated = fs::read_to_string(model.join("WorkflowComposed.tla"))?;
        for &(name, guard, mutant, violation) in mutants {
            let code = generated.replace("MODULE WorkflowComposed", &format!("MODULE {name}"));
            assert!(code.contains(guard));
            fs::write(
                model.join(format!("{name}.tla")),
                code.replace(guard, mutant),
            )?;
            fs::write(
                model.join(format!("{name}.cfg")),
                format!("SPECIFICATION Spec\nINVARIANT {violation}\n"),
            )?;
            cases.push(Case {
                kind: "negative".into(),
                expected_violation: Some(violation.into()),
                ..Case::safety(name, name)
            });
        }
        for case in cases {
            let result = tlc::check(
                &jar,
                model,
                model.parent().unwrap(),
                &case,
                Duration::from_secs(60),
            )
            .map_err(|error| anyhow::anyhow!("{}: {error:#}", case.name))?;
            assert_eq!(result["status"], "bounded", "{}", case.name);
            assert_eq!(result["violation"], json!(case.expected_violation));
        }
        Ok(())
    }

    fn send(model: &Path, fixture: &str, mode: &str, n: usize) -> Result<Value> {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../cdk-rsx-takt-generator/tests/fixtures")
            .join(fixture);
        let status = Command::new(std::env::var("TAKT_GEN")?)
            .arg("proof")
            .arg(fixture)
            .arg(model)
            .args(["--scope", "crate::send"])
            .status()?;
        ensure!(status.success(), "generate graph");
        let workflow = serde_json::from_slice(&fs::read(model.join("workflow.json"))?)?;
        let declarations = [json!({"node":0,"pointer":"/States/Send","safety":mode})];
        let graph = generate_bounded(model, &workflow, &declarations, n, None, None)?;
        assert_eq!(graph["unsupported"], json!([]));
        Ok(graph)
    }

    #[test]
    #[ignore = "requires TAKT_GEN and the pinned TLC_JAR"]
    fn manual_retry_before_the_deadline_when_backoff_would_cross_it() -> Result<()> {
        use crate::prove::{inputs, lifecycle};
        let dir = tempfile::tempdir()?;
        let model = dir.path().join("model");
        send(&model, "remote.takt.json", "Idempotent", 1)?;
        let workflow = serde_json::from_slice(&fs::read(model.join("workflow.json"))?)?;
        let modes = [json!({"node":0,"pointer":"/States/Send","safety":"Idempotent"})];
        lifecycle::generate(&model, &workflow, &modes)?;
        fs::write(
            model.join("ICRules.tla"),
            inputs::asset("proofs/ic-protocol/ICRules.tla")?,
        )?;
        fs::write(
            model.join("Manual.tla"),
            r#"---- MODULE Manual ----
EXTENDS WorkflowLifecycle
NeverEarly == ~(phase = "Queued" /\ transport = "Native" /\ attempt = 1
                /\ result = "Timeout" /\ retry = "Manual" /\ ~expired)
===="#,
        )?;
        fs::write(
            model.join("Manual.cfg"),
            format!("{}INVARIANT NeverEarly\n", lifecycle::SAFETY),
        )?;
        let case = Case {
            kind: "witness".into(),
            expected_violation: Some("NeverEarly".into()),
            ..Case::safety("Manual", "Manual")
        };
        let row = tlc::check(
            &pinned_test_jar(),
            &model,
            dir.path(),
            &case,
            Duration::from_secs(30),
        )?;
        assert_eq!(row["violation"], "NeverEarly");
        Ok(())
    }

    #[test]
    #[ignore = "requires TAKT_GEN and the pinned TLC_JAR"]
    fn overlapping_handler_attempts_in_independent_executions() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let model = dir.path().join("model");
        let graph = send(&model, "handler.takt.json", "ReadOnly", 2)?;
        fs::write(
            model.join("Wins.tla"),
            r#"---- MODULE Wins ----
EXTENDS WorkflowComposed
NeverOverlap == ~(LogicalCalls = 2 /\ PhysicalCalls = 4)
NeverOlder == ~(event = "Accept" /\ attempt = 2 /\ detail = 1
                /\ <<slot,node,visit,2>> \in runs[execution].held)
===="#,
        )?;
        check_all(&model, &graph, "Wins", &["NeverOverlap", "NeverOlder"], &[])
    }

    #[test]
    #[ignore = "requires TAKT_GEN and the pinned TLC_JAR"]
    fn callback_refusal_resolution_and_fencing() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let model = dir.path().join("model");
        let graph = send(&model, "remote.takt.json", "Idempotent", 1)?;
        fs::write(
            model.join("Replies.tla"),
            r#"---- MODULE Replies ----
EXTENDS WorkflowComposed
Lane == runs[1].lanes[0]
NeverPlain == ~(event = "UnconfirmedRefuse" /\ Lane.uncertain)
NeverFenced == ~(event = "ResolvedRefuse" /\ Lane.fenced = 2 /\ runs[1].held # {})
NeverOversize == ~(event = "StorageLimit" /\ detail = 1 /\ Lane.uncertain /\ Lane.closed)
NeverUnsent == ~(event = "Capacity" /\ Lane.state = "Failed"
                 /\ LogicalCalls = 0 /\ PhysicalCalls = 0 /\ Lane.via = "")
NeverPrepared == ~(event = "StorageLimit" /\ Lane.via = "Immediate" /\ Lane.attempt = 1
                   /\ Lane.closed /\ Lane.uncertain /\ LogicalCalls = 0 /\ PhysicalCalls = 0)
NeverTooLate == ~(event = "Expired" /\ Lane.state = "Failed" /\ Lane.via = ""
                  /\ LogicalCalls = 0 /\ PhysicalCalls = 0)
NeverExpiredFailure == ~(event = "Expired" /\ Lane.state = "Failed" /\ Lane.via = "Refused")
NeverExpiredRetry == ~(event = "Expired" /\ Lane.state = "Blocked" /\ Lane.uncertain)
NeverDeadline == ~(event = "Unknown" /\ attempt = 1 /\ Phase(1) = "Blocked")
NeverResolvedWhileHeld == ~(event = "Resolve" /\ attempt = 1 /\ PhysicalCalls = 1)
NeverLateRefusal == ~(event = "ResolvedRefuse" /\ attempt = 2
                      /\ Lane.fenced = 1 /\ Lane.state = "RetryWait" /\ Lane.ruled[1] = 2)
NeverCached == ~(event = "ResolvedRefuse" /\ Lane.via = "Refused" /\ Lane.state = "RetryWait")
===="#,
        )?;
        check_all(
            &model,
            &graph,
            "Replies",
            &[
                "NeverPlain",
                "NeverFenced",
                "NeverOversize",
                "NeverUnsent",
                "NeverPrepared",
                "NeverTooLate",
                "NeverExpiredRetry",
                "NeverExpiredFailure",
                "NeverDeadline",
                "NeverResolvedWhileHeld",
                "NeverLateRefusal",
                "NeverCached",
            ],
            &[
                (
                    "LostUnknown",
                    "IF l.uncertain THEN Unknown",
                    "IF FALSE THEN Unknown",
                    "CompositionOK",
                ),
                ("Unfenced", "a > l.fenced", "TRUE", "CompositionOK"),
                (
                    "UnsentSlotLeak",
                    r#"Fault(e,i,"Capacity",0,Move(r,i,"Failed"))"#,
                    r#"Fault(e,i,"Capacity",0,Close(r,i))"#,
                    "CompositionOK",
                ),
                (
                    "LostImmediateContinuation",
                    r#"SaveResult(r,i,l,"Immediate")"#,
                    r#"cached("Immediate")"#,
                    "LocalContinuation",
                ),
                (
                    "ExpiredSlotLeak",
                    r#"Fault(e,i,"Expired",0,Move(r,i,"Failed"))"#,
                    r#"Fault(e,i,"Expired",0,Close(r,i))"#,
                    "CompositionOK",
                ),
            ],
        )
    }

    #[test]
    #[ignore = "requires TAKT_GEN and the pinned TLC_JAR"]
    fn child_event_then_nested_forks() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let model = dir.path().join("model");
        let file = "src/workflows/nested/nested.takt.json";
        fs::create_dir_all(dir.path().join("src/workflows/nested"))?;
        let source = json!({
            "FormatVersion":1, "Workflow":{"Id":"nested","Version":1},
            "Modules":{"M":"./memory/v1","R":"./Rules","O":"./Operations"},
            "Types":{"Data":"M.Progress","Error":"M.Error","Memory":"M.Memory","Operations":"O.Operations"},
            "Progress":["Book"],"StartAt":"Schedule","Coordination":{"Reactor":"ops.coordinator"},
            "States":{
                "Schedule":{"Type":"ScheduleWorkflow","Input":"Book","Child":"ops.schedule","Next":"AwaitBook"},
                "AwaitBook":{"Type":"AwaitEvent","Input":"Book","Event":"R.completed","Next":"Outer"},
                "Outer":{"Type":"Parallel","Input":"Book","Next":"Done","Branches":[
                    {"StartAt":"Inner","Result":"Book","Merge":"R.merge"},
                    {"StartAt":"Inspect","Result":"Book","Merge":"R.merge"}]},
                "Inspect":{"Type":"Read","Input":"Book","Output":"Book","Handler":"R.inspect","Capabilities":["Read"],"Next":"B"},
                "Inner":{"Type":"Parallel","Input":"Book","Next":"A","Branches":[
                    {"StartAt":"Pause","Result":"Book","Merge":"R.merge"},
                    {"StartAt":"Convert","Result":"Book","Merge":"R.merge"}]},
                "Pause":{"Type":"Wait","Input":"Book","Delay":"R.delay","Next":"C"},
                "Convert":{"Type":"Transform","Handler":"R.convert","Input":"Book","Output":"Book","Next":"D"},
                "A":{"Type":"Succeed","Input":"Book"},
                "B":{"Type":"Succeed","Input":"Book"},
                "C":{"Type":"Succeed","Input":"Book"},
                "D":{"Type":"Succeed","Input":"Book"},
                "Done":{"Type":"Succeed","Input":"Book"}
            }
        });
        fs::write(dir.path().join(file), source.to_string())?;
        let status = Command::new(Path::new(&std::env::var("TAKT_GEN")?).canonicalize()?)
            .current_dir(dir.path())
            .args(["proof", file, "model"])
            .status()?;
        ensure!(status.success(), "generate nested graph");
        let workflow = serde_json::from_slice(&fs::read(model.join("workflow.json"))?)?;
        let graph = generate_bounded(&model, &workflow, &[], 1, None, None)?;
        assert_eq!(graph["unsupported"], json!([]));
        fs::write(
            model.join("Nested.tla"),
            r#"---- MODULE Nested ----
EXTENDS WorkflowComposed
NeverDone == ~(Phase(1) = "Succeeded" /\ event = "Succeed" /\ Observation.name = "Done")
NeverOversizedMerge == ~(event = "Capacity" /\ joined # <<>>)
NeverOversizedWait == ~(event = "Capacity" /\ Observation.kind = "Wait"
                        /\ runs[1].lanes[slot].state = "Failed")
NeverPublished == ~(event = "NoticeReady" /\ ChildBindings = 1)
NeverRead == ~(event = "Advance" /\ Observation.kind = "Read")
RecoveredSchedule == event = "Resolve" /\ Observation.name = "Schedule"
                     /\ State(runs[1].lanes[0].pc).name = "AwaitBook"
NeverUnbound == ~(RecoveredSchedule /\ ChildBindings = 0)
NeverRetained == ~(RecoveredSchedule /\ ChildBindings = 1)
===="#,
        )?;
        check_all(
            &model,
            &graph,
            "Nested",
            &[
                "NeverDone",
                "NeverOversizedMerge",
                "NeverOversizedWait",
                "NeverPublished",
                "NeverRead",
                "NeverUnbound",
                "NeverRetained",
            ],
            &[
                (
                    "SkipNext",
                    "Oversize(saved,i)",
                    "Oversize([saved EXCEPT !.lanes[i].savedNext = Len(StateData)],i)",
                    "LocalContinuation",
                ),
                (
                    "InventBinding",
                    "[after EXCEPT !.lanes[i].child = l.child]",
                    "Accept(r,i)",
                    "CompositionOK",
                ),
                ("Stale", "seen = l.visit", "seen = 0", "SignalBound"),
                (
                    "BeforeAwait",
                    r#"IF l.state = "Awaiting" /\ l.child"#,
                    "IF l.child",
                    "SignalBound",
                ),
                ("Premature", "Unfinished(r,ids) = {}", "TRUE", "JoinOrder"),
                (
                    "Reversed",
                    "LET j == ids[k]",
                    "LET j == ids[Len(ids)+1-k]",
                    "JoinOrder",
                ),
            ],
        )
    }
}
