//! TLC is a subprocess. Keep generated traces and state databases out of its inputs.
use super::{Case, identifier};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    fs::{self, File},
    path::Path,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

pub(super) fn check(
    jar: &Path,
    inputs: &Path,
    output: &Path,
    case: &Case,
    timeout: Duration,
) -> Result<Value> {
    let scratch = tempfile::tempdir_in(output)?;
    let dir = scratch.path();
    for entry in fs::read_dir(inputs)? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "tla") {
            fs::copy(&path, dir.join(path.file_name().unwrap()))?;
        }
    }
    fs::copy(inputs.join(&case.config), dir.join("Check.cfg"))?;
    let log = File::create(output.join(format!("{}.log", case.name)))?;
    let mut child = Command::new("java")
        .current_dir(dir)
        .arg(format!("-Djava.io.tmpdir={}", dir.display()))
        .args(["-XX:+UseParallelGC", "-Xmx512m", "-cp"])
        .arg(jar)
        .args([
            "tlc2.TLC",
            "-workers",
            "1",
            "-fp",
            "0",
            "-seed",
            "1",
            "-metadir",
            "states",
            "-config",
            "Check.cfg",
        ])
        .arg(format!("{}.tla", case.module))
        .stdin(Stdio::null())
        .stderr(log.try_clone()?)
        .stdout(log)
        .spawn()
        .context("start TLC with java")?;
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            let text = fs::read_to_string(output.join(format!("{}.log", case.name)))?;
            return classify(case, status.code(), &text).map_err(|error| {
                if let Some(message) = diagnostic(&text) {
                    error.context(format!(
                        "TLC could not check {}. See {}.log. {message}",
                        case.module, case.name
                    ))
                } else {
                    error
                }
            });
        }
        if start.elapsed() >= timeout {
            let _ = child.kill();
            child.wait()?;
            anyhow::bail!("TLC exceeded {} seconds", timeout.as_secs());
        }
        thread::sleep(Duration::from_millis(40));
    }
}

// Report the source location before the generic missing-census error. Leave
// long traces, nested values and Java backtraces in the individual log.
fn diagnostic(text: &str) -> Option<String> {
    let mut file = None;
    let mut lines = text
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .peekable();
    while let Some(line) = lines.next() {
        if let Some(path) = line.strip_prefix("Parsing file ") {
            file = Path::new(path).file_name().and_then(|s| s.to_str());
            continue;
        }
        let detail = if line.starts_with("***Parse Error") {
            format!(
                "{} {}",
                file.unwrap_or("TLA+"),
                lines.next().unwrap_or(line)
            )
        } else if line.starts_with("*** Errors:") {
            let first = lines.next().unwrap_or(line);
            if first.starts_with("line ") {
                format!("{first} {}", lines.next().unwrap_or_default())
            } else {
                first.into()
            }
        } else if line.starts_with("Error: ") || line.starts_with("Lexical error") {
            match lines.peek() {
                Some(next) if next.starts_with("line ") => format!("{line} {next}"),
                _ => line.to_string(),
            }
        } else {
            continue;
        };
        return Some(
            detail
                .chars()
                .take(500)
                .map(|c| if c.is_control() { ' ' } else { c })
                .collect(),
        );
    }
    None
}

// Read the projection fields and small sets of generated node ids. Preserve the
// complete, potentially nested original state in the named TLC log.
fn observe(block: &str, step: &mut Value) {
    let mut lines = block.lines().peekable();
    while let Some(line) = lines.next() {
        if let Some((key, value)) = line.strip_prefix("/\\ ").and_then(|s| s.split_once(" = "))
            && matches!(
                key,
                "node"
                    | "phase"
                    | "safety"
                    | "effects"
                    | "issuedAt"
                    | "now"
                    | "offer"
                    | "pending"
                    | "hasExpiry"
                    | "retryAvailable"
                    | "visit"
                    | "priorEffects"
                    | "attempt"
                    | "used"
                    | "transport"
                    | "saved"
                    | "issued"
                    | "retained"
                    | "handlerRace"
                    | "raceOpen"
                    | "traceIndex"
                    | "traceActor"
                    | "execution"
                    | "event"
                    | "slot"
                    | "detail"
                    | "physical"
                    | "uncertain"
                    | "late"
                    | "resolvedThrough"
                    | "lateCatch"
                    | "expired"
                    | "retry"
                    | "result"
                    | "interleaved"
                    | "route"
                    | "committed"
                    | "waited"
                    | "owner"
                    | "remaining"
                    | "joined"
                    | "rejected"
                    | "cursor"
                    | "progress"
            )
        {
            // TLC indents wrapped record and sequence values on following lines.
            let mut field = value.trim().to_owned();
            while let Some(line) = lines.next_if(|s| s.starts_with(' ') && !s.trim().is_empty()) {
                if !field.is_empty() {
                    field.push(' ');
                }
                field.push_str(line.trim());
            }
            let value = field.as_str();
            step["state"][key] = match value {
                "TRUE" => json!(true),
                "FALSE" => json!(false),
                _ => serde_json::from_str(value).unwrap_or_else(|_| json!(value)),
            };
        }
    }
}

// A parser error, an unrelated counterexample and an unreachable witness
// must all fail the check, even when the expected outcome is a violation.
fn classify(case: &Case, code: Option<i32>, output: &str) -> Result<Value> {
    // TLC can finish successfully after ignoring a misspelled field update.
    let mut lines = output.lines();
    if let Some(warning) = lines
        .find(|line| line.starts_with("Warning: The EXCEPT was applied to non-existing fields"))
    {
        anyhow::bail!("{warning} {}", lines.next().unwrap_or_default());
    }
    let errors: Vec<_> = output
        .lines()
        .filter_map(|line| line.strip_prefix("Error: "))
        .collect();
    // TLC terminates during initialization before printing its usual state
    // census. This is a genuine refutation, but never a reachability witness.
    if let [error] = errors.as_slice()
        && let Some(name) = error
            .strip_prefix("Invariant ")
            .and_then(|s| s.strip_suffix(" is violated by the initial state:"))
        && identifier(name)
        && code == Some(12)
        && output.contains("Finished in ")
        && output.lines().any(|line| line.starts_with("/\\ "))
    {
        ensure!(
            case.expected_violation.is_none(),
            "required non-initial witness"
        );
        let mut initial = json!({"step":1,"action":"Init"});
        observe(output, &mut initial);
        return Ok(json!({"status":"refuted","violation":name,"trace":[initial]}));
    }
    let mut counts = output.lines().filter_map(|line| {
        let (generated, tail) = line.split_once(" states generated, ")?;
        let (distinct, queue) = tail.split_once(" distinct states found, ")?;
        Some((
            generated.parse::<u64>().ok()?,
            distinct.parse::<u64>().ok()?,
            queue
                .strip_suffix(" states left on queue.")?
                .parse::<u64>()
                .ok()?,
        ))
    });
    let (generated, distinct, queue) = counts.next().context("missing TLC state counts")?;
    ensure!(
        counts.next().is_none() && generated >= distinct && distinct > 0,
        "invalid state counts"
    );
    let violation = errors
        .first()
        .and_then(|line| line.strip_prefix("Invariant "))
        .and_then(|s| s.strip_suffix(" is violated."))
        .filter(|s| identifier(s));
    let mut trace = Vec::new();
    let mut cycle = None;
    for block in output.split("\nState ").skip(1) {
        if case.kind == "temporal"
            && block.lines().next() == Some(&format!("{}: Stuttering", trace.len() + 1))
        {
            ensure!(!trace.is_empty() && cycle.is_none(), "invalid stutter");
            cycle = Some(trace.len());
            continue;
        }
        ensure!(cycle.is_none(), "states after stutter");
        let (n, action) = block.split_once(": <").context("invalid TLC trace")?;
        let n = n.parse::<usize>()?;
        ensure!(n == trace.len() + 1, "incomplete TLC trace");
        let mut step = json!({"step":n,"action":action.split([' ','>']).next()});
        observe(block, &mut step);
        if let Some(fields) = step["state"].as_object() {
            let previous: Option<&Value> = trace.last();
            let changed: Vec<_> = fields
                .iter()
                .filter(|(k, v)| previous.is_none_or(|p| p["state"][*k] != **v))
                .map(|(k, _)| k)
                .collect();
            step["changed"] = json!(changed);
        }
        trace.push(step);
    }
    if case.kind == "temporal" {
        for line in output
            .lines()
            .filter_map(|s| s.strip_prefix("Back to state "))
        {
            let n = line
                .split([':', ' '])
                .next()
                .unwrap_or("")
                .parse::<usize>()?;
            ensure!(
                cycle.is_none() && (1..=trace.len()).contains(&n),
                "invalid cycle"
            );
            cycle = Some(n);
        }
    }
    let status = match (code, case.expected_violation.as_deref()) {
        (Some(0), None)
            if errors.is_empty()
                && distinct > 1
                && queue == 0
                && (case.kind != "temporal"
                    || output.contains("Finished checking temporal properties"))
                && output.contains("Model checking completed. No error has been found.") =>
        {
            "bounded"
        }
        (Some(13), None)
            if case.kind == "temporal"
                && errors
                    == [
                        "Temporal properties were violated.",
                        "The following behavior constitutes a counter-example:",
                    ]
                && output.contains("Finished in ")
                && cycle.is_some() =>
        {
            "refuted"
        }
        (Some(12), expected)
            if violation.is_some()
                && errors.len() == 2
                && errors[1] == "The behavior up to this point is:"
                && !trace.is_empty() =>
        {
            if expected.is_none() {
                "refuted"
            } else if expected == violation && trace.len() > 1 {
                "bounded"
            } else {
                anyhow::bail!("unexpected invariant or missing non-initial trace: {errors:?}");
            }
        }
        (Some(0), Some(_))
            if case.kind == "observation"
                && errors.is_empty()
                && distinct > 1
                && queue == 0
                && output.contains("Model checking completed. No error has been found.") =>
        {
            "refuted"
        }
        (Some(0), Some(name)) => {
            anyhow::bail!("required counterexample or witness was unreachable: {name}")
        }
        _ => anyhow::bail!("incomplete or unexpected TLC run (exit {code:?}): {errors:?}"),
    };
    Ok(
        json!({"status":status, "generated":generated, "distinct":distinct,"remaining":queue,
        "violation":violation,"trace":trace, "cycleStart":cycle}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn diagnostics_explain_malformed_dependencies() {
        let parse = "Parsing file /tmp/Rules.tla\n***Parse Error***\nEncountered a token at line 30, column 37\nResidual stack trace follows:\nError: Parsing or semantic analysis failed.";
        assert_eq!(
            diagnostic(parse).unwrap(),
            "Rules.tla Encountered a token at line 30, column 37"
        );
        let semantic =
            "*** Errors: 1\n\nline 3, col 4 of module Orders\n\nUnknown operator: amount\n";
        assert_eq!(
            diagnostic(semantic).unwrap(),
            "line 3, col 4 of module Orders Unknown operator: amount"
        );
        assert!(diagnostic("No error has been found.").is_none());
    }
    #[test]
    fn trace_keeps_wrapped_app_state() {
        let mut step = json!({});
        observe(
            "/\\ owner = \n   [held |-> TRUE,\n    paid |-> FALSE]\n/\\ physical = TRUE\n\nFinished in 01s",
            &mut step,
        );
        assert_eq!(step["state"]["owner"], "[held |-> TRUE, paid |-> FALSE]");
        assert_eq!(step["state"]["physical"], true);
    }
    const COUNTS: &str = "5 states generated, 3 distinct states found, 0 states left on queue.";
    #[test]
    fn false_initial_property_refutes_but_cannot_witness() {
        let text = "Error: Invariant Wrong is violated by the initial state:\n/\\ node = 2\nFinished in 01s";
        let mut case = Case::safety("Application", "Chat");
        let result = classify(&case, Some(12), text).unwrap();
        assert_eq!(result["status"], "refuted");
        assert_eq!(result["trace"][0]["state"]["node"], 2);
        case.expected_violation = Some("Wrong".into());
        assert!(classify(&case, Some(12), text).is_err());
    }

    #[test]
    fn checks_require_exhaustion_or_the_exact_witness() {
        let pass = format!("Model checking completed. No error has been found.\n{COUNTS}");
        let mut case = Case::safety("Example", "Example");
        assert_eq!(
            classify(&case, Some(0), &pass).unwrap()["status"],
            "bounded"
        );
        let ignored = format!(
            "Warning: The EXCEPT was applied to non-existing fields of the value at\nline 4, col 15 to line 4, col 15 of module Example\n{pass}"
        );
        let error = classify(&case, Some(0), &ignored).unwrap_err();
        assert!(error.to_string().contains("line 4, col 15"));
        assert!(classify(&case, Some(0), &pass.replace("0 states", "1 states")).is_err());
        let bad = format!(
            "Error: Invariant NeverSent is violated.\nError: The behavior up to this point is:\nState 1: <Initial predicate>\nState 2: <Send>\n{COUNTS}"
        );
        assert_eq!(
            classify(&case, Some(12), &bad).unwrap()["status"],
            "refuted"
        );
        case.expected_violation = Some("NeverSent".into());
        assert_eq!(
            classify(&case, Some(12), &bad).unwrap()["status"],
            "bounded"
        );
        assert!(classify(&case, Some(0), &pass).is_err());
        assert!(classify(&case, Some(12), &bad.replace("NeverSent", "Other")).is_err());
        assert!(classify(&case, Some(12), &bad.replace("State 2", "Skipped")).is_err());
        assert!(classify(&case, None, &bad).is_err());
    }
}
