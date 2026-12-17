//! Test whether the ordered observations of a fresh installation can occur
//! on one path. The app supplies the mapping, never a pass/fail verdict.
use super::{Case, annotate_trace, array, field, identifier, inputs, installed, tlc};
use crate::{compat, receipt};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{collections::BTreeSet, fs, path::Path, time::Duration};

fn samples<'a>(data: &'a Value, workflow: &Value) -> Result<&'a [Value]> {
    let execution = field(data, "execution")?;
    ensure!(
        data["workflow"] == workflow["workflow"]["id"]
            && data["version"] == workflow["workflow"]["version"]
            && execution
                .parse::<u64>()
                .is_ok_and(|id| id.to_string() == execution),
        "expected the registered workflow id, version and a decimal execution id"
    );
    let rows = array(data, "checkpoints")?;
    ensure!(rows.len() >= 2, "observe at least two workflow checkpoints");
    let mut names = BTreeSet::new();
    for row in rows {
        let step = field(row, "step")?;
        ensure!(
            field(row, "execution")? == execution,
            "checkpoint {step} belongs to another execution"
        );
        ensure!(
            !step.is_empty() && names.insert(step),
            "use distinct, nonempty checkpoint names"
        );
        let fields = row.as_object().context("expected a checkpoint object")?;
        ensure!(
            fields.len() > 2
                && fields.values().all(|v| v.is_boolean()
                    || v.is_string()
                    || v.as_u64().is_some_and(|x| x <= i32::MAX as u64)),
            "checkpoint {step} needs flat observations (strings, booleans or nonnegative TLC integers)"
        );
    }
    Ok(rows)
}

pub(super) fn verify_previous(prior: &Path, path: &Value) -> Result<()> {
    ensure!(
        inputs::hashes(&prior.join("trace-model"))? == path["generated"]
            && compat::load_document(&prior.join("observations.json"))? == path["observations"],
        "stale proof inputs: workflow trace model or observations changed"
    );
    Ok(())
}

fn module(app: &Value, rows: &[Value]) -> Result<String> {
    let name = field(app, "module")?;
    ensure!(
        identifier(name) && name != "WorkflowTrace",
        "invalid trace property module"
    );
    let (init, next, vars) = match field(app, "base")? {
        "Operations" => ("OperationInit", "OperationNext", "<<vars, owner>>"),
        "Parallel" => ("Init", r#"Next("None")"#, "vars"),
        "Lifecycle" | "Composed" => ("Init", "Next", "vars"),
        _ => bail!("expected a generated Takt workflow"),
    };
    // Insert the quoted literals last. An observed string is never a template.
    let values = installed::law::literal(&json!(rows))?;
    let composed = app["graph"] == "Composed" || app["base"] == "Composed";
    Ok(include_str!("trace.tla")
        .replace("@ACTORS@", if composed { "Executions" } else { "{1}" })
        .replace(
            "@SAME@",
            if composed {
                "Observation.execution = traceActor"
            } else {
                "TRUE"
            },
        )
        .replace("@MODULE@", name)
        .replace("@INIT@", init)
        .replace("@NEXT@", next)
        .replace("@VARS@", vars)
        .replace("@SAMPLES@", &values))
}

pub(super) fn generate(model: &Path, app: &Value, rows: &[Value]) -> Result<Case> {
    let generated = model.join("WorkflowTrace.tla");
    ensure!(!generated.exists(), "reserved WorkflowTrace module");
    fs::write(generated, module(app, rows)?)?;
    fs::write(
        model.join("WorkflowTrace.cfg"),
        "SPECIFICATION TraceSpec\nINVARIANT TraceIncomplete\n",
    )?;
    let case = Case {
        kind: "observation".into(),
        expected_violation: Some("TraceIncomplete".into()),
        ..Case::safety("WorkflowTrace", "WorkflowTrace")
    };

    Ok(case)
}

fn matches(result: &Value, rows: &[Value]) -> Result<Vec<Value>> {
    let mut hits = Vec::new();
    for step in array(result, "trace")? {
        let index = step["state"]["traceIndex"]
            .as_u64()
            .context("missing trace position")? as usize;
        if index == hits.len() {
            continue;
        }
        ensure!(
            index == hits.len() + 1 && index <= rows.len(),
            "invalid trace position"
        );
        hits.push(
            json!({"step":rows[index-1]["step"],"modelStep":step["step"],
            "pointer":step["source"]["pointer"]}),
        );
    }
    ensure!(
        hits.len() == rows.len(),
        "incomplete workflow observation path"
    );
    Ok(hits)
}

pub(super) fn run(
    build: &inputs::Build,
    out: &Path,
    jar: &Path,
    inputs: &Value,
    workflow: &Value,
    timeout: u64,
) -> Result<Value> {
    let selection = &inputs["traceScenario"];
    let app = &inputs["application"];
    let source: receipt::FileRecord = serde_json::from_value(selection["scenario"].clone())?;
    let data = installed::test(
        build,
        &source,
        &serde_json::from_value(selection["pocketIc"].clone())?,
        out,
        timeout,
    )?;
    let rows = samples(&data, workflow)?;
    let model = out.join("trace-model");
    fs::create_dir(&model)?;
    for item in fs::read_dir(out.join("model"))? {
        let item = item?;
        if item.path().extension().is_some_and(|x| x == "tla") {
            fs::copy(item.path(), model.join(item.file_name()))?;
        }
    }
    let case = generate(&model, app, rows)?;
    let before = inputs::hashes(&model)?;
    let mut result = tlc::check(jar, &model, out, &case, Duration::from_secs(timeout))
        .context("check TraceSteps and Matches(sample) in WorkflowTrace.log")?;
    ensure!(
        inputs::hashes(&model)? == before
            && compat::load_document(&out.join("observations.json"))? == data
            && installed::host(source.path.parent().context("missing scenario parent")?)?
                == selection["host"],
        "workflow trace inputs changed during execution"
    );
    let (status, reason, hits) = match result["status"].as_str() {
        Some("bounded") if result["violation"] == "TraceIncomplete" => {
            annotate_trace(&mut result, workflow, array(inputs, "participants")?, true)?;
            (
                "matched",
                "All installed checkpoints occur in order on one modeled execution.",
                matches(&result, rows)?,
            )
        }
        Some("refuted") => (
            "refuted",
            "The completed finite search found no path matching all checkpoints in order.",
            vec![],
        ),
        _ => bail!("incomplete workflow path check"),
    };
    Ok(
        json!({"status":status,"reason":reason,"observations":data,"matches":hits,"actor":result["trace"][0]["state"]["traceActor"],"check":result,
        "log":"WorkflowTrace.log","generated":before,
        "scope":"Existence of one finite path. The scenario maps actual Wire observations and the application defines Matches. Neither hidden effects nor general Wasm refinement are established."}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prove::pinned_test_jar;

    #[test]
    fn reject_empty_duplicate_or_wrong_execution_observations() {
        let workflow = json!({"workflow":{"id":"trade","version":2}});
        let data = json!({"workflow":"trade","version":2,"execution":"0",
                        "checkpoints":[{"execution":"0","step":"First","a":1},{"execution":"0","step":"Second","a":2}]});
        assert!(samples(&data, &workflow).is_ok());
        for (key, bad) in [
            ("workflow", json!("other")),
            ("version", json!(1)),
            ("execution", json!("")),
            ("checkpoints", json!([data["checkpoints"][0]])),
        ] {
            let mut altered = data.clone();
            altered[key] = bad;
            assert!(samples(&altered, &workflow).is_err());
        }
        for bad in [
            json!({"execution":"1","step":"Second","a":2}),
            json!({"step":"Second","a":2}),
            json!({"execution":"0","step":"Second"}),
            json!({"execution":"0","step":"First","a":2}),
            json!({"execution":"0","step":"Second","a":null}),
            json!({"execution":"0","step":"Second","a":2147483648u64}),
        ] {
            let mut altered = data.clone();
            altered["checkpoints"][1] = bad;
            assert!(samples(&altered, &workflow).is_err());
        }
    }

    #[test]
    #[ignore = "downstream:workflow-ops runs pinned TLC"]
    fn separate_witnesses_cannot_be_spliced_into_one_execution() -> Result<()> {
        let work = tempfile::tempdir()?;
        let root = work.path();
        let model = root.join("model");
        fs::create_dir(&model)?;
        let jar = pinned_test_jar();
        fs::write(
            model.join("Desk.tla"),
            r#"---- MODULE Desk ----
EXTENDS Naturals
VARIABLE node
vars == <<node>>
Init == node = 0
Next == node' \in CASE node = 0 -> {1,2} [] node = 1 -> {3} [] OTHER -> {node}
TraceSteps == <<"start","finish">>
Matches(o) == node = o.value
===="#,
        )?;
        let test = |second: &str, target: usize| -> Result<Value> {
            let rows = [
                json!({"step":"start","value":1}),
                json!({"step":second,"value":target}),
            ];
            let generated = model.join("WorkflowTrace.tla");
            if generated.exists() {
                fs::remove_file(generated)?;
            }
            let case = generate(&model, &json!({"base":"Lifecycle","module":"Desk"}), &rows)?;
            tlc::check(&jar, &model, root, &case, Duration::from_secs(20))
        };
        let success = test("finish", 3)
            .with_context(|| fs::read_to_string(root.join("WorkflowTrace.log")).unwrap())?;
        assert_eq!(success["status"], "bounded");
        assert_eq!(success["trace"][2]["state"]["traceIndex"], 2);
        // Both 1 and 2 are reachable from admission. No path visits both.
        assert_eq!(test("finish", 2)?["status"], "refuted");
        assert!(test("wrong", 3).is_err());
        assert!(
            fs::read_to_string(root.join("WorkflowTrace.log"))?.contains("unexpected checkpoints")
        );
        Ok(())
    }
}
