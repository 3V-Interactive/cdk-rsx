//! Check observed calls against a second, build-pinned specification. The
//! application law receives actual values and no expected patches or outcomes.
use super::{Options, array, field, inputs};
use crate::{preflight, receipt};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{fs, path::Path, time::Duration};

pub(super) fn binding(options: &Options, build: &inputs::Build, out: &Path) -> Result<Value> {
    let source = build.source(options.owner_law.as_deref().context("missing owner law")?)?;
    let jar = receipt::record(options.tlc_jar.as_deref().context("missing TLC jar")?)?;
    let pin: toml::Table = toml::from_str(&fs::read_to_string(
        out.join("verification/tools/async_delivery.toml"),
    )?)?;
    ensure!(
        pin["jar_sha256"].as_str() == Some(&jar.sha256),
        "wrong TLA+ tools jar"
    );
    Ok(json!({"source":source,"jar":jar}))
}

// Do not splice identifiers or unquoted strings into TLA+. JSON objects
// become functions over string keys, arrays are one-based TLA+ sequences.
pub(in crate::prove) fn literal(v: &Value) -> Result<String> {
    Ok(match v {
        Value::Null => "Null".into(),
        Value::Bool(v) => v.to_string().to_uppercase(),
        Value::String(s) => {
            ensure!(
                s.bytes()
                    .all(|b| matches!(b, b' '..=b'~' | b'\n' | b'\t' | b'\r')),
                "owner law supports printable ASCII strings, newlines and tabs"
            );
            serde_json::to_string(s)?
        }
        Value::Number(n) => {
            ensure!(
                n.as_i64()
                    .is_some_and(|x| x.unsigned_abs() <= i32::MAX as u64),
                "owner law number exceeds TLC integer range"
            );
            n.to_string()
        }
        Value::Array(values) => format!(
            "<<{}>>",
            values
                .iter()
                .map(literal)
                .collect::<Result<Vec<_>>>()?
                .join(", ")
        ),
        Value::Object(map) => {
            ensure!(
                !map.is_empty(),
                "empty objects cannot be distinguished from empty sequences by TLC"
            );
            let entries = map
                .iter()
                .map(|(k, v)| Ok(format!("{} :> {}", literal(&json!(k))?, literal(v)?)))
                .collect::<Result<Vec<_>>>()?;
            format!("({})", entries.join(" @@ "))
        }
    })
}

fn observations(spec: &Value, trace: &Value) -> Result<String> {
    let steps = array(trace, "steps")?;
    let schedule = array(spec, "steps")?;
    ensure!(
        !steps.is_empty() && steps.len() == schedule.len(),
        "incomplete owner trace"
    );
    let mut commits = vec![];
    let mut calls = vec![];
    let mut prior = &trace["initial"]["rows"];
    for (i, s) in steps.iter().enumerate() {
        if let Some(tick) = s.get("afterTick") {
            ensure!(
                tick["rows"] == *prior,
                "owner law cannot skip a timer write before checkpoint {}",
                i + 1
            );
        }
        prior = &s["rows"];
        let kind = ["reply", "trap", "reject"]
            .into_iter()
            .find(|k| s.get(k).is_some())
            .context("missing response")?;
        if schedule[i]["outcome"] == "commit" {
            commits.push((i + 1).to_string());
        }
        calls.push(literal(
            &json!({"role":s["action"][0],"method":s["action"][1],"args":s["args"],
            "kind":kind,"answer":s[kind],"rows":s["rows"]}),
        )?);
    }
    ensure!(!commits.is_empty(), "no successful writes to check");
    Ok(format!(
        "---- MODULE OwnerObservations ----\nEXTENDS OwnerLaw, Naturals, Sequences, TLC\n\
        ObservedInitial == {}\nObservedSteps == <<\n{}\n>>\nCommitIndices == {{{}}}\n====\n",
        literal(&trace["initial"]["rows"])?,
        calls.join(",\n"),
        commits.join(", ")
    ))
}

pub(super) fn check(
    spec: &Value,
    trace: &Value,
    binding: &Value,
    out: &Path,
    timeout: u64,
) -> Result<(Value, Value)> {
    let model = out.join("owner-model");
    fs::create_dir(&model)?;
    let source = serde_json::from_value(binding["source"].clone())?;
    let jar: receipt::FileRecord = serde_json::from_value(binding["jar"].clone())?;
    fs::write(
        model.join("OwnerLaw.tla"),
        preflight::verified_bytes(&source)?,
    )?;
    fs::write(
        model.join("OwnerObservations.tla"),
        observations(spec, trace)?,
    )?;
    for name in ["OwnerTrace.cfg", "OwnerTrace.tla"] {
        fs::copy(
            out.join("verification/contracts/owner").join(name),
            model.join(name),
        )?;
    }
    let generated = inputs::hashes(&model)?;
    let case = super::super::Case::safety("OwnerTrace", "OwnerTrace");
    let result =
        super::super::tlc::check(&jar.path, &model, out, &case, Duration::from_secs(timeout))?;
    ensure!(
        inputs::hashes(&model)? == generated && receipt::record(&jar.path)? == jar,
        "owner model or TLC changed during execution"
    );
    let claim = classify(&result, 1 + array(trace, "steps")?.len())?;
    Ok((claim, json!({"generated":generated,"tlc":result})))
}

fn classify(result: &Value, expected: usize) -> Result<Value> {
    let (status, count, failure) = if result["status"] == "bounded" {
        ensure!(
            result["distinct"] == expected,
            "TLC did not check every owner checkpoint"
        );
        ("conditional", expected, Value::Null)
    } else {
        ensure!(
            result["status"] == "refuted",
            "unexpected TLC classification"
        );
        let count = array(result, "trace")?.len();
        ensure!(
            (1..=expected).contains(&count),
            "invalid owner counterexample"
        );
        let (status, message) = match field(result, "violation")? {
            "MatchesOwner" => (
                "refuted",
                "the installed projection contradicts the owner law",
            ),
            "RejectsLostWrite" => (
                "unresolved",
                "the owner law accepts a successful call with a missing write",
            ),
            _ => bail!("unexpected owner trace violation"),
        };
        (
            status,
            count,
            json!({"step":count-1,"expected":"a matching transition that rejects lost writes","actual":message}),
        )
    };
    let claim = json!({"name":"OwnerLaw","id":"OwnerLaw","scope":"installed","status":status,
        "observationStatus":if status=="conditional" {"bounded"} else {status},
        "assumptions":["adapter","installation","law"],"observations":count,"firstFailure":failure});
    Ok(claim)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_trace_is_independent_of_the_oracle() {
        let spec = json!({"steps":[{"outcome":"commit","patch":{"cell":99},"reply":"expected"}]});
        let trace = json!({"initial":{"rows":{"cell":0}}, "steps":[{"action":["primary","write",0],
            "args":[3],"reply":true,"rows":{"cell":3}}]});
        let source = observations(&spec, &trace).unwrap();
        assert!(source.contains("\"cell\" :> 3") && source.contains("\"answer\" :> TRUE"));
        assert!(!source.contains("expected") && !source.contains("99"));
        assert!(source.contains("CommitIndices == {1}"));
        assert!(observations(&spec, &json!({"steps":[]})).is_err());
        let mut changed = trace;
        changed["steps"][0]["afterTick"] = json!({"rows":{"cell":4}});
        assert!(observations(&spec, &changed).is_err());
    }
    #[test]
    fn lost_write_is_a_weak_rule_and_bad_observation_is_a_refutation() {
        let mut result = json!({"status":"refuted","violation":"RejectsLostWrite","trace":[{},{}]});
        assert_eq!(classify(&result, 3).unwrap()["status"], "unresolved");
        result["violation"] = json!("MatchesOwner");
        let claim = classify(&result, 3).unwrap();
        assert_eq!(claim["status"], "refuted");
        assert_eq!(claim["firstFailure"]["step"], 1);
        result["violation"] = json!("Other");
        assert!(classify(&result, 3).is_err());
        result = json!({"status":"bounded","distinct":2});
        assert!(classify(&result, 3).is_err());
        assert_eq!(classify(&result, 2).unwrap()["status"], "conditional");
    }
    #[test]
    fn fail_closed_on_unrepresentable_values_and_quote_text() {
        assert_eq!(
            literal(&json!([null, false, 1, "x\"\ny"])).unwrap(),
            "<<Null, FALSE, 1, \"x\\\"\\ny\">>"
        );
        for value in [json!({}), json!("λ"), json!(1u64 << 40), json!(1.5)] {
            assert!(literal(&value).is_err());
        }
    }
}
