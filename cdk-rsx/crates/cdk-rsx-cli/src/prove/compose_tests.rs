use super::*;
use std::process::Command;

fn check(jar: &Path, model: &Path, case: &Case) -> Result<Value> {
    let output = model.parent().unwrap();
    let row = tlc::check(jar, model, output, case, Duration::from_secs(90)).with_context(|| {
        fs::read_to_string(output.join(format!("{}.log", case.name))).unwrap_or_default()
    })?;
    eprintln!("{} {} {}", case.name, row["status"], row["distinct"]);
    Ok(row)
}

#[test]
#[ignore = "requires TAKT_GEN and the pinned TLC_JAR"]
fn composed_rrt_graphs() -> Result<()> {
    let jar = Path::new(&std::env::var("TLC_JAR")?).canonicalize()?;
    let generator = Path::new(&std::env::var("TAKT_GEN")?).canonicalize()?;
    let rrt = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../benches/rrt/canister");
    for name in [
        "local",
        "relay",
        "child",
        "parallel",
        "fanout",
        "scheduled",
        "sequence",
    ] {
        eprintln!("RRT {name}");
        let dir = tempfile::tempdir()?;
        let model = dir.path().join("model");
        let source = format!("src/workflows/{name}/{name}.takt.json");
        ensure!(
            Command::new(&generator)
                .current_dir(&rrt)
                .args(["proof", &source])
                .arg(&model)
                .status()?
                .success(),
            "generate {name}"
        );
        let workflow: Value = serde_json::from_slice(&fs::read(model.join("workflow.json"))?)?;
        // This generator regression supplies fixture declarations. The build-bound
        // CLI reads the compiled participant section from the caller's raw Wasm.
        let safety = if name == "fanout" {
            "ReadOnly"
        } else {
            "Idempotent"
        };
        let modes: Vec<_> = array(&workflow, "states")?
            .iter()
            .filter(|s| s["kind"] == "Remote")
            .map(|s| json!({"node":s["id"],"pointer":s["pointer"],"safety":safety}))
            .collect();
        if !modes.is_empty() {
            assert!(
                fs::read_to_string(rrt.join(format!("src/workflows/{name}/operations.rs")))?
                    .contains(&format!(
                        "const SAFETY: flow::Safety = flow::Safety::{safety};"
                    ))
            );
        }
        let graph = composed::generate_bounded(
            &model,
            &workflow,
            &modes,
            if name == "local" { 2 } else { 1 },
            Some(1),
        )?;
        assert_eq!(graph["unsupported"], json!([]));
        let mut cases: Vec<Case> = serde_json::from_value(graph["checks"].clone())?;
        let result = check(&jar, &model, &cases[0])?;
        assert_eq!(result["status"], "bounded");
        fs::write(
            model.join("Reach.tla"),
            r#"---- MODULE Reach ----
EXTENDS WorkflowComposed
NeverComplete == ~(execution = 1 /\ event = "Succeed" /\ Phase(1) = "Succeeded")
NeverShort == ~(execution = 1 /\ event = "ResolveNoNext" /\ Observation.name = "Open"
                /\ Phase(1) = "Succeeded" /\ ~Committed(1,"Audit"))
===="#,
        )?;
        fs::write(
            model.join("Complete.cfg"),
            "SPECIFICATION Spec\nINVARIANT NeverComplete\n",
        )?;
        let mut complete = check(
            &jar,
            &model,
            &Case {
                kind: "witness".into(),
                expected_violation: Some("NeverComplete".into()),
                ..Case::safety("Complete", "Reach")
            },
        )?;
        annotate_trace(&mut complete, &workflow, &modes, true)?;
        assert_eq!(complete["violation"], "NeverComplete");
        if name == "child" {
            // An app-controlled producer makes progress independent of Takt.
            operation_model(
                &model,
                "Publisher",
                br#"---- MODULE Publisher ----
Initial(v) == {"Idle"}
Advance(a,b,c) == IF c.kind = "ScheduleWorkflow" /\ c.event = "Accept"
                   THEN {"Queued"} ELSE {a}
Interleave(a,v) == IF a = "Queued" THEN {"Published"} ELSE {}
===="#,
                true,
                &mut cases,
            )?;
            fs::write(
                model.join("CheckNotice.tla"),
                r#"---- MODULE CheckNotice ----
EXTENDS WorkflowOperations
NeverPosted == owner # "Published"
===="#,
            )?;
            fs::write(
                model.join("Publish.cfg"),
                "SPECIFICATION OperationSpec\nINVARIANT NeverPosted\n",
            )?;
            let result = check(
                &jar,
                &model,
                &Case {
                    kind: "witness".into(),
                    expected_violation: Some("NeverPosted".into()),
                    ..Case::safety("Publish", "CheckNotice")
                },
            )?;
            assert_eq!(result["violation"], "NeverPosted");
        }
        if name == "local" {
            fs::write(
                model.join("LocalRecovery.cfg"),
                "SPECIFICATION Spec\nINVARIANT NeverShort\n",
            )?;
            let short = check(
                &jar,
                &model,
                &Case {
                    kind: "witness".into(),
                    expected_violation: Some("NeverShort".into()),
                    ..Case::safety("LocalRecovery", "Reach")
                },
            )?;
            assert_eq!(short["trace"][1]["state"]["event"], "StorageLimit");
            assert_eq!(short["trace"][2]["state"]["event"], "ResolveNoNext");
            inputs::export(dir.path())?;
            inputs::shared_models(&dir.path().join("verification"), &model, &mut cases)?;
            operation_model(
                &model,
                "VaultOps",
                inputs::asset("proofs/owner-turns/VaultOps.tla")?,
                false,
                &mut cases,
            )?;
            fs::write(
                model.join("Holds.tla"),
                r#"---- MODULE Holds ----
EXTENDS WorkflowOperations
V == INSTANCE VaultOps
Conservation == V!Safe(owner)
NeverBoth == ~(owner.memory.held = {1,2})
NeverPartial == ~(owner.memory.held = {1} /\ owner.memory.notices = {})
FirstStep == <>(execution # 0)
StartOne == execution = 0 /\ OperationNext
FairStep == WF_<<vars,owner>>(StartOne) => FirstStep
FairRoots == (\A e \in Executions : FairLane(e,0)) =>
    <>(\A e \in Executions : Phase(e) \in {"Succeeded","Blocked","Failed"})
TraceSteps == <<"open","audit">>
Matches(sample) == event = "Accept" /\ Observation.name = sample.name /\ execution = sample.actor
===="#,
            )?;
            for goal in [
                "Conservation",
                "NeverBoth",
                "NeverPartial",
                "FirstStep",
                "FairStep",
                "FairRoots",
            ] {
                let temporal = goal.ends_with("Step") || goal == "FairRoots";
                let directive = if temporal { "PROPERTY" } else { "INVARIANT" };
                fs::write(
                    model.join(format!("{goal}.cfg")),
                    format!("SPECIFICATION OperationSpec\n{directive} {goal}\n"),
                )?;
                let mut case = Case::safety(goal, "Holds");
                if temporal {
                    case.kind = "temporal".into();
                }
                if goal.starts_with("Never") {
                    case.expected_violation = Some(goal.into());
                    case.kind = "witness".into();
                }
                let result = check(&jar, &model, &case)?;
                if goal == "FirstStep" {
                    assert_eq!(result["status"], "refuted");
                    assert_eq!(result["cycleStart"], 1);
                } else {
                    assert_eq!(result["status"], "bounded");
                }
            }
            let app = json!({"module":"Holds","graph":"Composed","base":"Operations"});
            for actor in [1, 2] {
                let rows = [
                    json!({"step":"open","name":"Open","actor":1}),
                    json!({"step":"audit","name":"Audit","actor":actor}),
                ];
                let case = trace::generate(&model, &app, &rows)?;
                let result = check(&jar, &model, &case)?;
                assert_eq!(
                    result["status"],
                    if actor == 1 { "bounded" } else { "refuted" }
                );
                fs::remove_file(model.join("WorkflowTrace.tla"))?;
            }
        }
    }
    Ok(())
}
