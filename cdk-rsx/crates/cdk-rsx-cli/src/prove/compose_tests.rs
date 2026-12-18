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
fn blocked_remote_needs_exact_evidence_to_settle() -> Result<()> {
    let jar = pinned_test_jar();
    let dir = tempfile::tempdir()?;
    let model = dir.path().join("model");
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cdk-rsx-takt-generator/tests/fixtures/handler.takt.json");
    ensure!(
        Command::new(std::env::var("TAKT_GEN")?)
            .arg("proof")
            .arg(source)
            .arg(&model)
            .args(["--scope", "crate::send"])
            .status()?
            .success(),
        "generate Send graph"
    );
    let workflow = serde_json::from_slice(&fs::read(model.join("workflow.json"))?)?;
    // Fixture declaration. A build-bound proof uses the compiled participant.
    let modes = [json!({"node":0,"pointer":"/States/Send","safety":"Reconcile"})];
    let graph = composed::generate_bounded(&model, &workflow, &modes, 1, None, None)?;
    assert_eq!(graph["unsupported"], json!([]));
    let mut cases: Vec<Case> = serde_json::from_value(graph["checks"].clone())?;
    inputs::export(dir.path())?;
    inputs::shared_models(&dir.path().join("verification"), &model, &mut cases)?;
    let ops = include_str!("../../tests/fixtures/recovery/SettlementOps.tla");
    operation_model(&model, "SettlementOps", ops.as_bytes(), true, &mut cases)?;
    let property = include_str!("../../tests/fixtures/recovery/Settlement.tla");
    let config = include_str!("../../tests/fixtures/recovery/Settlement.cfg");
    assert_eq!(
        property_config(property, config)?,
        ("Operations", vec!["ExactSettlement"])
    );
    fs::write(model.join("Settlement.tla"), property)?;
    fs::write(model.join("Settlement.cfg"), config)?;
    let result = check(&jar, &model, &Case::safety("Settlement", "Settlement"))?;
    assert_eq!(result["status"], "bounded");
    for goal in ["NeverCharged", "NeverFenced", "NeverLate", "NeverUntrusted"] {
        fs::write(
            model.join(format!("{goal}.cfg")),
            format!(
                "SPECIFICATION OperationSpec\nINVARIANTS {} {goal}\n",
                composed::SAFETY
            ),
        )?;
        let case = Case {
            kind: "witness".into(),
            expected_violation: Some(goal.into()),
            ..Case::safety(goal, "Settlement")
        };
        let result = check(&jar, &model, &case)?;
        assert_eq!(result["status"], "bounded");
        assert_eq!(result["violation"], goal);
    }
    // Perturb only the application guard. Leave the peer and oracle intact.
    for (name, guard, mutant) in [
        ("TrustBody", "p.source,p.answer", "a.saved.peer,p.answer"),
        ("TrustKey", "a.saved,p.source", "p.answer.request,p.source"),
        (
            "EmptyMeansFinal",
            "p.source,p.answer",
            r#"p.source,IF p.answer.kind = "Unseen" THEN R!Decision(a.saved,"Fenced") ELSE p.answer"#,
        ),
        (
            "IgnoreOutcome",
            "decision.kind = expected",
            r#"decision.kind # "Open""#,
        ),
    ] {
        assert_eq!(ops.matches(guard).count(), 1);
        fs::write(model.join("SettlementOps.tla"), ops.replace(guard, mutant))?;
        fs::write(model.join(format!("{name}.cfg")), config)?;
        let result = check(&jar, &model, &Case::safety(name, "Settlement"))?;
        assert_eq!(result["status"], "refuted", "{name}");
        assert_eq!(result["violation"], "ExactSettlement");
    }
    Ok(())
}

#[test]
#[ignore = "requires TAKT_GEN and the pinned TLC_JAR"]
fn local_resolution_preserves_writes_and_refusal_can_retry() -> Result<()> {
    let jar = pinned_test_jar();
    let generator = Path::new(&std::env::var("TAKT_GEN")?).canonicalize()?;
    let rrt = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../benches/rrt/canister");
    for (window, fault_limit) in [(Some(1), None), (None, Some(1)), (Some(1), Some(2))] {
        let dir = tempfile::tempdir()?;
        let model = dir.path().join("model");
        ensure!(
            Command::new(&generator)
                .current_dir(&rrt)
                .args(["proof", "src/workflows/local/local.takt.json"])
                .arg(&model)
                .status()?
                .success(),
            "generate local recovery graph"
        );
        let workflow = serde_json::from_slice(&fs::read(model.join("workflow.json"))?)?;
        let graph = composed::generate_bounded(&model, &workflow, &[], 1, window, fault_limit)?;
        assert_eq!(graph["bounds"]["unsettledSiblingsPerFork"], json!(window));
        assert_eq!(
            graph["bounds"]["faultOutcomesPerExecution"],
            json!(fault_limit)
        );
        let mut cases: Vec<Case> = serde_json::from_value(graph["checks"].clone())?;
        // This deliberately non-idempotent example writes once per actual
        // invocation, even when the local return value does not fit.
        operation_model(
            &model,
            "Effects",
            br#"---- MODULE Effects ----
EXTENDS Naturals
Initial(v) == {[writes |-> 0, result |-> "Initial"]}
Advance(a,b,c) ==
    IF c.name # "Open" THEN {a}
    ELSE CASE c.event = "StorageLimit" /\ c.attempt = 1 ->
                  {[writes |-> 1, result |-> "Oversize"]}
           [] c.event \in {"Accept","Refuse","StorageLimit"} ->
                  {[a EXCEPT !.writes = @ + 1]}
           [] a.result = "Oversize" /\ c.event \in {"Resolve","ResolvedRefuse"} ->
                  {[a EXCEPT !.result = c.event]}
           [] OTHER -> {a}
===="#,
            false,
            &mut cases,
        )?;
        fs::write(
            model.join("Recovery.tla"),
            r#"---- MODULE Recovery ----
EXTENDS WorkflowOperations
ResolvedOnce == owner.result = "Resolve" => owner.writes = 1
NeverRecovered == ~(owner.result = "Resolve" /\ Phase(1) = "Succeeded" /\ Committed(1,"Audit"))
NeverRefused == owner.result # "ResolvedRefuse"
NeverRetried == ~(owner.result = "ResolvedRefuse" /\ owner.writes = 2)
===="#,
        )?;
        for invariant in [
            "ResolvedOnce",
            "NeverRecovered",
            "NeverRefused",
            "NeverRetried",
        ] {
            fs::write(
                model.join(format!("{invariant}.cfg")),
                format!(
                    "SPECIFICATION OperationSpec\nINVARIANTS {} {invariant}\n",
                    composed::SAFETY
                ),
            )?;
            let mut case = Case::safety(invariant, "Recovery");
            let refusal =
                matches!(invariant, "NeverRefused" | "NeverRetried") && fault_limit != Some(1);
            if refusal || invariant == "NeverRecovered" {
                case.kind = "witness".into();
                case.expected_violation = Some(invariant.into());
            }
            let result = check(&jar, &model, &case)?;
            assert_eq!(result["status"], "bounded");
            assert_eq!(result["violation"], json!(case.expected_violation));
            if refusal {
                assert_eq!(result["trace"][1]["state"]["event"], "StorageLimit");
                assert_eq!(result["trace"][2]["state"]["event"], "ResolvedRefuse");
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TAKT_BUILD_DIR, TAKT_GEN and the pinned TLC_JAR"]
fn composed_rrt_graphs() -> Result<()> {
    let jar = Path::new(&std::env::var("TLC_JAR")?).canonicalize()?;
    let generator = Path::new(&std::env::var("TAKT_GEN")?).canonicalize()?;
    // Bind each Remote to the constants rustc evaluated for the benchmark.
    // Generate from the same frozen inputs as the verified raw Wasm.
    let manifest = Path::new(&std::env::var("TAKT_BUILD_DIR")?).join("reactor_cell.manifest.json");
    let built = crate::preflight::artifact(&manifest, true)?.completed;
    assert_eq!(built.manifest["package"], "rrt-fourcans-canister");
    let raw = crate::preflight::verified_bytes(built.output("raw.wasm")?)?;
    let sources: Vec<receipt::FileRecord> =
        serde_json::from_value(built.manifest["sources"].clone())?;
    let rrt = Path::new(field(&built.manifest["canonicalBuild"], "manifest_path")?)
        .parent()
        .context("missing RRT canister directory")?;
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
            sources.contains(&receipt::record(&rrt.join(&source))?),
            "RRT build did not include {source}"
        );
        ensure!(
            Command::new(&generator)
                .current_dir(rrt)
                .args(["proof", &source])
                .arg(&model)
                .status()?
                .success(),
            "generate {name}"
        );
        let workflow: Value = serde_json::from_slice(&fs::read(model.join("workflow.json"))?)?;
        let modes = participant::participants(&raw, &workflow)?;
        let graph = composed::generate_bounded(
            &model,
            &workflow,
            &modes,
            if name == "local" { 2 } else { 1 },
            Some(1),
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
FollowAudit == \A e \in Executions : Phase(e) = "Succeeded" => Committed(e,"Audit")
NeverResumed == ~(execution = 1 /\ event = "Resolve" /\ Observation.name = "Open"
                  /\ State(runs[1].lanes[0].pc).name = "Audit" /\ attempt = 1)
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
                model.join("CheckAudit.cfg"),
                "SPECIFICATION Spec\nINVARIANT FollowAudit\n",
            )?;
            let safety = check(&jar, &model, &Case::safety("CheckAudit", "Reach"))?;
            assert_eq!(safety["status"], "bounded");
            fs::write(
                model.join("LocalRecovery.cfg"),
                "SPECIFICATION Spec\nINVARIANT NeverResumed\n",
            )?;
            let resumed = check(
                &jar,
                &model,
                &Case {
                    kind: "witness".into(),
                    expected_violation: Some("NeverResumed".into()),
                    ..Case::safety("LocalRecovery", "Reach")
                },
            )?;
            assert_eq!(resumed["trace"][1]["state"]["event"], "StorageLimit");
            assert_eq!(resumed["trace"][2]["state"]["event"], "Resolve");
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
NeverSavedHold == ~(execution = 1 /\ event = "Resolve" /\ Observation.name = "Open"
                    /\ owner.memory.held = {1} /\ Len(owner.history) = 1)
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
                "NeverSavedHold",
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
