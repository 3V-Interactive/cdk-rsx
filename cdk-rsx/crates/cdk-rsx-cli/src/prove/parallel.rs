//! One fork with disjoint linear branches and a linear continuation. The
//! locked generator supplies ordered edges and resolved retry policies.
use super::{array, field, state_table};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{collections::BTreeSet, fs, path::Path};

const MODEL: &str = "WorkflowParallel";
pub(super) const SAFETY: &str =
    "TypeOK WaitForAll SuccessfulMerge SourceOrder FirstFailure PathOrder";

pub(super) fn generate(model: &Path, workflow: &Value, participants: &[Value]) -> Result<Value> {
    let states = array(workflow, "states")?;
    let start = field(workflow, "startAt")?;
    let root = states
        .iter()
        .find(|s| s["name"] == start)
        .context("missing StartAt state")?;
    let mut unsupported = Vec::new();
    let mut reject = |pointer: &str, reason: &str| {
        unsupported.push(json!({"pointer":pointer, "reason":reason}));
    };
    if root["kind"] != "Parallel" {
        reject(
            "/StartAt",
            "The parallel model requires a single Parallel at StartAt",
        );
    }

    let mut modes = Vec::new();
    let mut budgets = Vec::new();
    let mut retry = false;
    let mut mutating = false;
    for (id, state) in states.iter().enumerate() {
        let pointer = field(state, "pointer")?;
        let kind = field(state, "kind")?;
        let definition = &state["definition"];
        ensure!(
            state["id"] == id && definition["Type"] == kind,
            "inconsistent generator state at {pointer}"
        );
        if definition["Catch"]
            .as_array()
            .is_some_and(|c| !c.is_empty())
        {
            reject(
                &format!("{pointer}/Catch"),
                "Parallel checks require uncaught failures",
            );
        }
        let mut mode = "";
        let mut limits = Vec::new();
        match kind {
            "Parallel" if state["name"] == start => {
                let branches = array(definition, "Branches")?;
                if branches.len() < 2 {
                    reject(
                        &format!("{pointer}/Branches"),
                        "Parallel ordering and failure controls require at least two branches",
                    );
                }
            }
            "Succeed" => {}
            "Local" | "Remote" => {
                if !definition["Next"].is_string() {
                    reject(
                        &format!("{pointer}/End"),
                        "Parallel checks require Next and an explicit Succeed",
                    );
                }
                if kind == "Remote" {
                    if !matches!(
                        state["transport"].as_str(),
                        Some("Native" | "Reactor" | "Operation")
                    ) {
                        reject(pointer, "Parallel checks require a saved Remote request");
                    }
                    let mut rows = participants.iter().filter(|p| p["node"] == id);
                    if let Some(row) = rows.next()
                        && rows.next().is_none()
                        && row["pointer"] == pointer
                        && let Some(s @ ("ReadOnly" | "Idempotent" | "Reconcile")) =
                            row["safety"].as_str()
                    {
                        mode = s;
                        mutating |= mode != "ReadOnly";
                    } else {
                        reject(
                            pointer,
                            "Expected one matching compiled participant safety declaration",
                        );
                    }
                }
                let policy = &state["policy"];
                if policy["defaults"].is_string() {
                    reject(
                        "/Defaults",
                        "Parallel checks require concrete task defaults",
                    );
                }
                for rule in array(policy, "retry")? {
                    if let Some(max) = rule["backoff"]["MaxRetries"].as_u64() {
                        // TLC integers are signed. Keep the generator's full
                        // u32 range without rounding or clipping the budget.
                        ensure!(
                            max <= u64::from(u32::MAX),
                            "invalid retry budget at {pointer}"
                        );
                        limits.push(format!("<<{}, {}>>", max >> 16, max & 0xffff));
                        retry |= max > 0;
                    } else {
                        reject(
                            field(rule, "pointer")?,
                            "Parallel checks require a literal retry budget",
                        );
                    }
                }
            }
            _ => reject(
                pointer,
                &format!("Parallel checks cannot model {kind} below the initial fork"),
            ),
        }
        modes.push(format!("\"{mode}\""));
        budgets.push(format!("<<{}>>", limits.join(", ")));
    }
    if !unsupported.is_empty() {
        return Ok(json!({"unsupported":unsupported, "checks":[]}));
    }

    // Validate the actual edge layout consumed in TLA+, including the source
    // order of the branch slots. Never silently skip a branch or a tail loop.
    let target = |state: &Value, index: usize, name: &Value| -> Result<&Value> {
        let id = state["edges"][index]["target"]
            .as_u64()
            .context("missing generated edge")?;
        let next = states.get(id as usize).context("invalid generated edge")?;
        ensure!(
            next["name"] == *name,
            "inconsistent generated edge at {}",
            state["pointer"]
        );
        Ok(next)
    };
    let branches = array(&root["definition"], "Branches")?;
    ensure!(
        array(root, "edges")?.len() == branches.len() + 1,
        "unexpected generated edges at {}",
        root["pointer"]
    );
    let mut remote_branches = 0;
    let mut multi_step = false;
    let mut paths = Vec::new();
    let mut seen = BTreeSet::from([field(root, "name")?]);
    // TLA+ slots are in Branches order followed by the continuation.
    for edge in (1..=branches.len()).chain([0]) {
        let (entry, pointer) = if edge == 0 {
            (
                &root["definition"]["Next"],
                field(root, "pointer")?.to_owned(),
            )
        } else {
            (
                &branches[edge - 1]["StartAt"],
                format!("{}/Branches/{}/StartAt", field(root, "pointer")?, edge - 1),
            )
        };
        let mut state = target(root, edge, entry)?;
        let mut remote = false;
        let mut path = Vec::new();
        loop {
            if !seen.insert(field(state, "name")?) {
                unsupported.push(json!({"pointer":pointer,
                    "reason":format!("Parallel paths must be disjoint and acyclic. Revisited {}", state["pointer"])}));
                break;
            }
            path.push(state["id"].to_string());
            if state["kind"] == "Succeed" {
                if edge != 0 && path.len() == 1 {
                    unsupported.push(json!({"pointer":pointer,
                        "reason":"A parallel branch needs at least one Local or saved Remote before Succeed"}));
                }
                break;
            }
            remote |= state["kind"] == "Remote";
            ensure!(
                array(state, "edges")?.len() == 1,
                "unexpected generated edges at {}",
                state["pointer"]
            );
            state = target(state, 0, &state["definition"]["Next"])?;
        }
        remote_branches += usize::from(edge != 0 && remote);
        multi_step |= edge != 0 && path.len() > 2;
        paths.push(format!("<<{}>>", path.join(", ")));
    }
    if !unsupported.is_empty() {
        return Ok(json!({"unsupported":unsupported, "checks":[]}));
    }
    ensure!(
        seen.len() == states.len(),
        "unvisited state in generated Parallel graph"
    );

    let data = state_table(model)?;
    let module = format!(
        "---- MODULE {MODEL} ----\n{data}\n>>\nSafetyByNode == <<{}>>\nBudgets == <<{}>>\nPaths == <<{}>>\n{}",
        modes.join(", "),
        budgets.join(", "),
        paths.join(", "),
        include_str!("parallel.tla")
    );
    fs::write(model.join("WorkflowParallel.tla"), module)?;
    let mut checks = Vec::new();
    let mut check = |name: &str, kind: &str, spec: &str, violation: Option<&str>| -> Result<()> {
        let config = format!("{name}.cfg");
        let invariants = match (kind, violation) {
            ("mutant", Some(goal)) => goal.to_owned(),
            (_, Some(goal)) => format!("{SAFETY} {goal}"),
            _ => SAFETY.to_owned(),
        };
        fs::write(
            model.join(&config),
            format!("SPECIFICATION {spec}\nINVARIANTS {invariants}\n"),
        )?;
        checks.push(json!({"name":name, "module":MODEL, "config":config, "kind":kind, "expectedViolation":violation}));
        Ok(())
    };
    check("Parallel", "positive", "Spec", None)?;
    for (name, needed) in [
        ("ParallelSuccess", true),
        ("ParallelFailure", true),
        ("ParallelReordered", true),
        ("ParallelStepFailure", multi_step),
        ("ParallelOverlap", remote_branches >= 2),
        ("ParallelRetry", retry),
        ("ParallelBlocked", mutating),
    ] {
        if needed {
            check(name, "witness", "Spec", Some(&format!("Never{name}")))?;
        }
    }
    for (name, goal) in [
        ("EarlyJoin", "WaitForAll"),
        ("IgnoreFailure", "SuccessfulMerge"),
        ("ReverseMerge", "SourceOrder"),
        ("LastFailure", "FirstFailure"),
    ] {
        check(name, "mutant", &format!("{name}Spec"), Some(goal))?;
    }
    if multi_step {
        check("SkipTask", "mutant", "SkipTaskSpec", Some("PathOrder"))?;
    }
    Ok(json!({"unsupported":[], "checks":checks}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prove::{Case, pinned_test_jar, tlc};
    use std::{process::Command, time::Duration};

    fn graph() -> Value {
        json!({"startAt":"Fork","states":[
            {"id":0,"kind":"Parallel","name":"Fork","pointer":"/States/Fork",
             "edges":[{"target":5},{"target":3},{"target":1}],
             "definition":{"Type":"Parallel","Next":"Finish","Branches":[{"StartAt":"B"},{"StartAt":"A"}]}},
            {"id":1,"kind":"Remote","name":"A","pointer":"/States/A","transport":"Native",
             "edges":[{"target":2}],"definition":{"Type":"Remote","Next":"One"},"policy":{"retry":[]}},
            {"id":2,"kind":"Succeed","name":"One","pointer":"/States/One","definition":{"Type":"Succeed"}},
            {"id":3,"kind":"Local","name":"B","pointer":"/States/B",
             "edges":[{"target":4}],"definition":{"Type":"Local","Next":"Two"},"policy":{"retry":[]}},
            {"id":4,"kind":"Succeed","name":"Two","pointer":"/States/Two","definition":{"Type":"Succeed"}},
            {"id":5,"kind":"Succeed","name":"Finish","pointer":"/States/Finish","definition":{"Type":"Succeed"}}
        ]})
    }

    fn participant() -> Value {
        json!({"node":1,"pointer":"/States/A","safety":"ReadOnly"})
    }

    fn unsupported(workflow: &Value, modes: &[Value], pointer: &str) {
        let dir = tempfile::tempdir().unwrap();
        let result = generate(dir.path(), workflow, modes).unwrap();
        assert!(array(&result, "checks").unwrap().is_empty());
        assert!(
            array(&result, "unsupported")
                .unwrap()
                .iter()
                .any(|r| r["pointer"] == pointer),
            "{result}"
        );
        assert!(!dir.path().join("WorkflowParallel.tla").exists());
    }

    #[test]
    fn require_saved_requests_and_matching_compiled_modes() {
        let mut workflow = graph();
        let mut stale = participant();
        stale["pointer"] = json!("/States/B");
        for modes in [vec![], vec![stale], vec![participant(), participant()]] {
            unsupported(&workflow, &modes, "/States/A");
        }
        workflow["states"][1]["transport"] = json!("Handler");
        unsupported(&workflow, &[participant()], "/States/A");
    }

    #[test]
    fn reject_unsupported_paths_before_emitting_any_cases() {
        let mut workflow = graph();
        workflow["startAt"] = json!("B");
        unsupported(&workflow, &[participant()], "/StartAt");
        let mut workflow = graph();
        workflow["states"][0]["definition"]["Branches"] = json!([{"StartAt":"A"}]);
        unsupported(&workflow, &[participant()], "/States/Fork/Branches");
        let mut workflow = graph();
        workflow["states"][1]["definition"]["Catch"] = json!([{"Next":"One"}]);
        workflow["states"][3]["policy"]["retry"] =
            json!([{"pointer":"/States/B/Retry/0","backoff":"R.backoff"}]);
        unsupported(&workflow, &[participant()], "/States/A/Catch");
        unsupported(&workflow, &[participant()], "/States/B/Retry/0");
        let mut workflow = graph();
        workflow["states"][2]["kind"] = json!("Local");
        workflow["states"][2]["definition"] = json!({"Type":"Local","Next":"One"});
        workflow["states"][2]["policy"] = json!({"retry":[]});
        workflow["states"][2]["edges"] = json!([{"target":2}]);
        unsupported(
            &workflow,
            &[participant()],
            "/States/Fork/Branches/1/StartAt",
        );
        let mut workflow = graph();
        workflow["states"][0]["definition"]["Next"] = json!("Fork");
        workflow["states"][0]["edges"][0]["target"] = json!(0);
        unsupported(&workflow, &[participant()], "/States/Fork");
    }

    #[test]
    fn reject_shared_terminal_and_branch_entry_in_continuation() {
        let mut workflow = graph();
        workflow["states"][1]["definition"]["Next"] = json!("Two");
        workflow["states"][1]["edges"][0]["target"] = json!(4);
        unsupported(
            &workflow,
            &[participant()],
            "/States/Fork/Branches/1/StartAt",
        );
        let mut workflow = graph();
        workflow["states"][0]["definition"]["Next"] = json!("A");
        workflow["states"][0]["edges"][0]["target"] = json!(1);
        unsupported(&workflow, &[participant()], "/States/Fork");
    }

    #[test]
    fn preserve_branch_order_and_full_literal_retry_width() -> Result<()> {
        let mut workflow = graph();
        workflow["states"][3]["policy"]["retry"] = json!([
            {"backoff":{"MaxRetries":0}}, {"backoff":{"MaxRetries":u32::MAX}}
        ]);
        let dir = tempfile::tempdir()?;
        fs::write(
            dir.path().join("WorkflowData.tla"),
            "---- MODULE WorkflowData ----\nEXTENDS Naturals, Sequences\nStateData == <<\n  [id |-> 0]\n>>\n====\n",
        )?;
        let result = generate(dir.path(), &workflow, &[participant()])?;
        assert_eq!(result["unsupported"], json!([]));
        let cases = array(&result, "checks")?;
        assert!(cases.iter().any(|c| c["name"] == "ParallelRetry"));
        assert!(!cases.iter().any(|c| c["name"] == "SkipTask"));
        let module = fs::read_to_string(dir.path().join("WorkflowParallel.tla"))?;
        assert!(module.contains("Paths == <<<<3, 4>>, <<1, 2>>, <<5>>>>"));
        assert!(module.contains("<<<<0, 0>>, <<65535, 65535>>>>"));
        Ok(())
    }

    #[test]
    fn reject_reordered_generated_edges() {
        let mut workflow = graph();
        workflow["states"][0]["edges"]
            .as_array_mut()
            .unwrap()
            .swap(1, 2);
        let dir = tempfile::tempdir().unwrap();
        let error = generate(dir.path(), &workflow, &[participant()]).unwrap_err();
        assert!(error.to_string().contains("inconsistent generated edge"));
    }

    #[test]
    #[ignore = "requires TAKT_GEN and the pinned TLC_JAR"]
    fn generated_parallel_controls() -> Result<()> {
        let jar = pinned_test_jar();
        let dir = tempfile::tempdir()?;
        let model = dir.path().join("model");
        let file = "src/workflows/quotes/quotes.takt.json";
        fs::create_dir_all(dir.path().join("src/workflows/quotes"))?;
        // Declare B before A while A precedes B in the state table.
        let source = json!({
            "FormatVersion":1, "Workflow":{"Id":"quotes","Version":1},
            "Modules":{"M":"./memory/v1","R":"./Rules","O":"./Operations"},
            "Types":{"Data":"M.Progress","Error":"M.Error","Memory":"M.Memory","Operations":"O.Operations"},
            "Progress":["Book","Quote"],"StartAt":"Survey",
            "Defaults":{"Retry":[{"When":"R.retry","Backoff":{"IntervalMillis":1,"MaxDelayMillis":2,"MaxRetries":1}}]},
            "States":{
                "Survey":{"Type":"Parallel","Input":"Book","Next":"Select","Branches":[
                    {"StartAt":"B","Result":"Quote","Merge":"R.merge"},
                    {"StartAt":"A","Result":"Quote","Merge":"R.merge"}]},
                "A":{"Type":"Remote","Operation":"ops.left","Contract":"R.read","Input":"Book","Output":"Quote","Next":"Validate"},
                "Validate":{"Type":"Remote","Operation":"ops.validate","Contract":"R.check","Input":"Quote","Output":"Quote","Next":"One",
                    "Retry":[{"When":"R.transient","Backoff":{"IntervalMillis":1,"MaxDelayMillis":2,"MaxRetries":2}},
                             {"When":"R.slow","Backoff":{"IntervalMillis":2,"MaxDelayMillis":4,"MaxRetries":1}}]},
                "B":{"Type":"Remote","Operation":"ops.right","Contract":"R.read","Input":"Book","Output":"Quote","Next":"Two"},
                "One":{"Type":"Succeed","Input":"Quote"},"Two":{"Type":"Succeed","Input":"Quote"},
                "Select":{"Type":"Local","Handler":"ops.select","Capabilities":["Read"],"Input":"Book","Output":"Book","Next":"Award"},
                "Award":{"Type":"Remote","Operation":"ops.award","Contract":"R.issue","Input":"Book","Output":"Quote","Next":"Done"},
                "Done":{"Type":"Succeed","Input":"Quote"}
            }
        });
        fs::write(dir.path().join(file), source.to_string())?;
        let generator = Path::new(&std::env::var("TAKT_GEN")?).canonicalize()?;
        let status = Command::new(generator)
            .current_dir(dir.path())
            .args(["proof", file, "model"])
            .status()?;
        ensure!(status.success(), "generate quote workflow");
        let workflow: Value = serde_json::from_slice(&fs::read(model.join("workflow.json"))?)?;
        let modes: Vec<_> = array(&workflow, "states")?
            .iter()
            .filter(|s| s["kind"] == "Remote")
            .map(|s| {
                json!({"node":s["id"], "pointer":s["pointer"],
                "safety":if s["name"] == "Award" {"Idempotent"} else {"ReadOnly"}})
            })
            .collect();
        let projection = generate(&model, &workflow, &modes)?;
        assert_eq!(projection["unsupported"], json!([]));
        let mut cases: Vec<Case> = serde_json::from_value(projection["checks"].clone())?;
        assert_eq!(cases.len(), 13);
        assert!(
            cases
                .iter()
                .any(|c| c.name == "SkipTask"
                    && c.expected_violation.as_deref() == Some("PathOrder"))
        );
        fs::write(
            model.join("Quoting.tla"),
            r#"---- MODULE Quoting ----
EXTENDS WorkflowParallel
Ordered == Committed("Validate") => Committed("A")
NeverBoth == ~(\E i \in Branches : Task(i).name = "Validate" /\ used[i] = <<<<0, 2>>, <<0, 1>>>>)
===="#,
        )?;
        fs::write(
            model.join("Order.cfg"),
            "SPECIFICATION Spec\nINVARIANT Ordered\n",
        )?;
        cases.push(Case::safety("Order", "Quoting"));
        fs::write(
            model.join("Both.cfg"),
            "SPECIFICATION Spec\nINVARIANT NeverBoth\n",
        )?;
        cases.push(Case {
            kind: "witness".into(),
            expected_violation: Some("NeverBoth".into()),
            ..Case::safety("Both", "Quoting")
        });
        crate::prove::operation_model(
            &model,
            "Venue",
            br#"---- MODULE Venue ----
EXTENDS Naturals
Initial(v) == {0}
Advance(a,b,c) ==
    IF c.name = "Validate" /\ c.node \in c.committed \ b.committed
    THEN {a + 1} ELSE {a}
===="#,
            false,
            &mut cases,
        )?;
        fs::write(
            model.join("Trade.tla"),
            r#"---- MODULE Trade ----
EXTENDS WorkflowOperations
TraceSteps == <<"validated","posted">>
Matches(o) == owner = o.count /\ (IF o.step = "validated" THEN phase = "Joining" ELSE phase = "Succeeded")
===="#,
        )?;
        cases.push(crate::prove::trace::generate(
            &model,
            &json!({"base":"Operations","module":"Trade"}),
            &[
                json!({"step":"validated","count":1}),
                json!({"step":"posted","count":1}),
            ],
        )?);
        for case in cases {
            let result = tlc::check(&jar, &model, dir.path(), &case, Duration::from_secs(60))
                .with_context(|| case.name.clone())?;
            assert_eq!(result["status"], "bounded", "{}", case.name);
            assert_eq!(result["violation"], json!(case.expected_violation));
        }
        Ok(())
    }
}
