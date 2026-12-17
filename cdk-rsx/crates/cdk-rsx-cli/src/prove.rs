//! Rebuild a registered workflow projection and check it in an isolated TLC run.
//! No receipt, Rust declaration or successful model check discharges a peer promise.
mod bound;
mod claims;
#[cfg(test)]
mod compose_tests;
mod composed;
mod inputs;
mod installed;
mod lifecycle;
pub(crate) mod model;
mod parallel;
mod participant;
mod producer;
mod replay;
mod tlc;
mod trace;

use crate::{compat, receipt};
use anyhow::{Context, Result, ensure};
use clap::Args;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
    time::Duration,
};

#[derive(Args)]
pub(crate) struct Options {
    /// Proof environment for the built canister. Use 'model' for other targets.
    #[arg(long, default_value = "ic", value_parser = ["ic"])]
    target: String,
    /// Completed .manifest.json from cdk-rsx build.
    #[arg(long)]
    build_manifest: PathBuf,
    /// Registered .takt.json in the selected canister.
    #[arg(
        long,
        required_unless_present = "installed_scenario",
        requires = "tlc_jar"
    )]
    workflow: Option<PathBuf>,
    /// Run a build-pinned local PocketIC scenario without requiring a Takt workflow.
    #[arg(long, conflicts_with_all = ["workflow", "invariants", "witness", "replay_scenario", "takt_producer"])]
    installed_scenario: Option<PathBuf>,
    /// Check an installed owner trace against a build-pinned OwnerLaw.tla.
    #[arg(long, requires_all = ["installed_scenario", "tlc_jar"])]
    owner_law: Option<PathBuf>,
    /// Use a matching provisioned checkout to recheck the native Takt manual retry guarantee.
    #[arg(long, requires = "workflow")]
    takt_producer: Option<PathBuf>,
    /// Run a build-pinned .mjs scenario on PocketIC against a generated trace.
    #[arg(long, requires = "workflow")]
    replay_scenario: Option<PathBuf>,
    /// Match a fresh PocketIC execution to one path through the selected workflow.
    /// The property module supplies TraceSteps and Matches(sample).
    #[arg(long, requires_all = ["workflow", "invariants"], conflicts_with_all = ["replay_scenario", "takt_producer"])]
    trace_scenario: Option<PathBuf>,
    /// Select a named trace for --replay-scenario.
    #[arg(long, requires = "replay_scenario")]
    replay_case: Option<String>,
    /// Fresh directory for the model, proof inputs, logs and report.json.
    #[arg(long)]
    out_dir: PathBuf,
    /// Pinned TLA+ tools 1.7.4 jar.
    #[arg(long)]
    tlc_jar: Option<PathBuf>,
    /// Application .tla module with adjacent .cfg in the build's sources.
    #[arg(long, requires = "witness")]
    invariants: Option<PathBuf>,
    /// Build-pinned .tla with Initial(view) and Advance(owner, before, after) for WorkflowOperations.
    #[arg(long, requires = "invariants")]
    operations: Option<PathBuf>,
    /// Use the composable Takt graph with N concurrent executions and one shared owner.
    #[arg(long, requires="workflow", conflicts_with="takt_producer", value_name="N", value_parser=clap::value_parser!(u32).range(1..=2147483646))]
    compose: Option<u32>,
    /// Allow app-defined Interleave(owner, view) steps between workflow operations.
    #[arg(long, requires_all=["operations","compose"])]
    interleave: bool,
    /// Explore only the first W unsettled siblings of each fork. This can hide races.
    #[arg(long, requires="compose", value_name="W", value_parser=clap::value_parser!(u32).range(1..=2147483646))]
    compose_window: Option<u32>,
    /// Allow at most F exceptional outcomes per execution. This can hide recovery failures.
    #[arg(long, requires="compose", value_name="F", value_parser=clap::value_parser!(u32).range(1..=2147483646))]
    compose_fault_limit: Option<u32>,
    /// Additional build-pinned TLA+ dependency for application properties or operations. Repeatable.
    #[arg(long, requires = "invariants")]
    module: Vec<PathBuf>,
    /// Check a named temporal property separately on the same workflow. Repeatable.
    #[arg(long, requires = "invariants")]
    progress: Vec<String>,
    /// Negated reachability operator, e.g. NeverShipped. Repeat to require multiple paths.
    #[arg(long, requires = "invariants")]
    witness: Vec<String>,
    /// Regenerate and rerun before comparing to an earlier report.
    #[arg(long)]
    check: Option<PathBuf>,
    /// Print JSON locations, Rust bindings and open proof obligations.
    #[arg(long)]
    explain: bool,
    /// Accept checked finite models for CI even with open Rust and peer obligations.
    #[arg(long)]
    bounded: bool,
    #[arg(long)]
    offline: bool,
    /// Time limit in seconds for each TLC invocation.
    #[arg(long, default_value_t=120, value_parser=clap::value_parser!(u64).range(1..))]
    timeout: u64,
}

fn field<'a>(value: &'a Value, key: &str) -> Result<&'a str> {
    value[key]
        .as_str()
        .with_context(|| format!("missing string {key}"))
}

fn array<'a>(value: &'a Value, key: &str) -> Result<&'a [Value]> {
    value[key]
        .as_array()
        .map(Vec::as_slice)
        .with_context(|| format!("missing array {key}"))
}

// Reuse the locked generator's escaping, node order, edges and policies.
// The generic retry model after the table must not participate in this graph.
fn state_table(model: &Path) -> Result<String> {
    let generated = fs::read_to_string(model.join("WorkflowData.tla"))?;
    generated
        .strip_prefix("---- MODULE WorkflowData ----\n")
        .and_then(|s| s.split_once("\n>>\n"))
        .map(|(header, _)| header)
        .filter(|s| s.contains("\nStateData == <<\n"))
        .map(str::to_owned)
        .context("missing generated workflow table")
}

pub(crate) fn registrations(events: &[Value], package: &Value) -> Result<Vec<Value>> {
    let mut result = Vec::new();
    for event in events
        .iter()
        .filter(|e| e["reason"] == "build-script-executed" && e["package_id"] == *package)
    {
        for pair in array(event, "env")? {
            if pair[0]
                .as_str()
                .is_some_and(|s| s.starts_with("CDK_RSX_TAKT_REGISTRATION_"))
            {
                result.push(compat::parse_document(
                    pair[1]
                        .as_str()
                        .context("missing workflow registration")?
                        .as_bytes(),
                )?);
            }
        }
    }
    Ok(result)
}

fn identifier(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Case {
    name: String,
    module: String,
    config: String,
    kind: String,
    expected_violation: Option<String>,
}

impl Case {
    fn safety(name: &str, module: &str) -> Self {
        Self {
            name: name.into(),
            module: module.into(),
            config: format!("{name}.cfg"),
            kind: "positive".into(),
            expected_violation: None,
        }
    }
}

fn generated_cases(workflow: &Value) -> Result<Vec<Case>> {
    let cases: Vec<Case> = serde_json::from_value(workflow["checks"].clone())?;
    let remotes = array(workflow, "states")?
        .iter()
        .filter(|s| s["kind"] == "Remote");
    let expiry = |s: &Value| s["policy"]["safeUntil"].is_string();
    let automatic = |s: &Value| s["policy"]["automatic"] == true;
    let mut expected = Vec::new();
    if remotes.clone().next().is_some() {
        expected.extend([
            ("Safety", "positive", None),
            ("ReachBlocked", "witness", Some("NeverBlocked")),
            ("BlindRetry", "mutant", Some("NoBlindRetry")),
        ]);
        if remotes.clone().any(expiry) {
            expected.extend([
                ("ReachBeforeExpiry", "witness", Some("NeverBeforeExpiry")),
                ("ReachAtExpiry", "witness", Some("NeverAtExpiry")),
                ("ReachAfterExpiry", "witness", Some("NeverAfterExpiry")),
                ("ShortReceipt", "mutant", Some("SingleEffect")),
            ]);
        }
        if remotes.clone().any(automatic) {
            expected.push(("ReachAutomatic", "witness", Some("NeverAutomatic")));
        }
        if remotes.filter(|s| expiry(s)).any(automatic) {
            expected.push(("RetryAtExpiry", "mutant", Some("NoExpiredSchedule")));
        }
    }
    ensure!(
        cases.len() == expected.len()
            && cases
                .iter()
                .zip(expected)
                .all(|(c, (name, kind, goal))| c.name == name
                    && c.kind == kind
                    && c.expected_violation.as_deref() == goal
                    && c.module == "WorkflowData"
                    && c.config == format!("{name}.cfg")),
        "missing or unexpected generated checks"
    );
    Ok(cases)
}

// Named predicates are application-owned. The selected model owns all choices
// about initialization, transitions, constraints and safety constants.
fn property_name(name: &str) -> bool {
    identifier(name) && name.bytes().any(|b| b.is_ascii_lowercase())
}

fn property_config<'a>(
    source: &str,
    text: &'a str,
    witness: &str,
) -> Result<(&'static str, Vec<&'a str>)> {
    let code = |s: &str| {
        s.lines()
            .map(|line| line.split("\\*").next().unwrap().trim())
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let lines = code(source);
    let base = lines
        .get(1)
        .context("expected EXTENDS immediately after the module header")?;
    let (model, expected) = match base.as_str() {
        "EXTENDS WorkflowData" | "EXTENDS BoundWorkflow" => (
            "BoundSafety",
            r#"SPECIFICATION Spec CONSTANT Mode = "Safety""#,
        ),
        "EXTENDS WorkflowLifecycle" => ("Lifecycle", "SPECIFICATION Spec"),
        "EXTENDS WorkflowComposed" => ("Composed", "SPECIFICATION Spec"),
        "EXTENDS WorkflowParallel" => ("Parallel", "SPECIFICATION Spec"),
        "EXTENDS WorkflowOperations" => ("Operations", "SPECIFICATION OperationSpec"),
        "EXTENDS DeliveryCluster" => (
            "DeliveryCluster",
            r#"SPECIFICATION Spec CONSTANTS Capacity = 4 Bug = "None""#,
        ),
        "EXTENDS CallTurns" => ("CallTurns", r#"SPECIFICATION Spec CONSTANT Bug = "None""#),
        "EXTENDS AsyncDelivery" => (
            "AsyncDelivery",
            r#"SPECIFICATION Spec CONSTANTS Bug = "None" CleanupCanTrap = TRUE"#,
        ),
        _ => anyhow::bail!(
            "extend WorkflowLifecycle, WorkflowParallel, WorkflowComposed, WorkflowOperations, WorkflowData, BoundWorkflow, DeliveryCluster, CallTurns or AsyncDelivery"
        ),
    };
    let words: Vec<_> = text
        .lines()
        .flat_map(|line| line.split("\\*").next().unwrap().split_whitespace())
        .collect();
    let prefix: Vec<_> = expected.split_whitespace().collect();
    let rest = words
        .strip_prefix(prefix.as_slice())
        .with_context(|| format!("use the SDK safety config: {expected}"))?;
    let Some((&("INVARIANTS" | "INVARIANT"), claims)) = rest.split_first() else {
        anyhow::bail!("only named INVARIANTS are allowed after the SDK safety config");
    };
    ensure!(
        !claims.is_empty()
            && claims.iter().all(|w| property_name(w))
            && property_name(witness)
            && !claims.contains(&witness)
            && claims.iter().collect::<BTreeSet<_>>().len() == claims.len(),
        "use distinct named invariants and a negated witness, each containing a lowercase letter"
    );
    Ok((model, claims.to_vec()))
}

fn operation_model(
    model: &Path,
    module: &str,
    body: &[u8],
    interleave: bool,
    cases: &mut Vec<Case>,
) -> Result<()> {
    let path = model.join(format!("{module}.tla"));
    ensure!(
        identifier(module)
            && !matches!(
                module,
                "WorkflowOperations"
                    | "WorkflowTrace"
                    | "TLC"
                    | "Naturals"
                    | "Sequences"
                    | "FiniteSets"
            )
            && !path.exists(),
        "invalid or reserved operation module name"
    );
    let (parent, transition, observation, config) = if cases.iter().any(|c| c.name == "Composed") {
        (
            "WorkflowComposed",
            "Next",
            "",
            format!(
                "SPECIFICATION OperationSpec\nINVARIANTS {}\n",
                composed::SAFETY
            ),
        )
    } else if cases.iter().any(|c| c.name == "Parallel") {
        (
            "WorkflowParallel",
            r#"Next("None")"#,
            include_str!("prove/parallel-observation.tla"),
            format!(
                "SPECIFICATION OperationSpec\nINVARIANTS {}\n",
                parallel::SAFETY
            ),
        )
    } else {
        ensure!(
            cases.iter().any(|c| c.name == "Lifecycle"),
            "missing generated workflow"
        );
        (
            "WorkflowLifecycle",
            "Next",
            include_str!("prove/sequential-observation.tla"),
            lifecycle::SAFETY.replacen("SPECIFICATION Spec", "SPECIFICATION OperationSpec", 1),
        )
    };
    inputs::stage_app_module(model, &path, body)?;
    fs::write(
        model.join("WorkflowOperations.tla"),
        include_str!("prove/operations.tla")
            .replace("@MODULE@", module)
            .replace("@BASE@", parent)
            .replace("@EXTERNAL@", if interleave {
                r#"EnvironmentStep == UNCHANGED vars /\ owner' \in Ops!Interleave(owner, Observation)
OperationNext == TaskStep \/ EnvironmentStep"#
            } else {"OperationNext == TaskStep"})
            .replace("@NEXT@", transition)
            .replace("@OBSERVATION@", observation.trim_end()),
    )?;
    fs::write(model.join("Operations.cfg"), config)?;
    cases.push(Case::safety("Operations", "WorkflowOperations"));
    Ok(())
}

fn app_cases(
    options: &Options,
    build: &inputs::Build,
    model: &Path,
    cases: &mut Vec<Case>,
) -> Result<Value> {
    let Some(path) = &options.invariants else {
        return Ok(Value::Null);
    };
    let module = path
        .file_stem()
        .and_then(|s| s.to_str())
        .context("expected a TLA+ module name")?;
    let mut dependencies = Vec::new();
    for file in &options.module {
        let record = build.source(file)?;
        inputs::stage_app_module(
            model,
            &record.path,
            &crate::preflight::verified_bytes(record)?,
        )?;
        dependencies.push(record);
    }
    let dest = model.join(format!("{module}.tla"));
    ensure!(
        path.extension().is_some_and(|e| e == "tla") && identifier(module) && !dest.exists(),
        "invalid or reserved application module or witness"
    );
    let source = build.source(path)?;
    let config = build.source(&path.with_extension("cfg"))?;
    let contents = crate::preflight::verified_bytes(config)?;
    let text = std::str::from_utf8(&contents)?;
    let bytes = crate::preflight::verified_bytes(source)?;
    let src = std::str::from_utf8(&bytes)?;
    let witness = options
        .witness
        .first()
        .context("missing application witness")?;
    let (base, claims) = property_config(src, text, witness)?;
    ensure!(
        options
            .witness
            .iter()
            .all(|w| property_name(w) && !claims.contains(&w.as_str()))
            && options.witness.iter().collect::<BTreeSet<_>>().len() == options.witness.len(),
        "use distinct witness names separate from the safety invariants"
    );
    ensure!(
        (base == "Operations") == options.operations.is_some(),
        "use --operations with EXTENDS WorkflowOperations and SPECIFICATION OperationSpec"
    );
    let graph = cases
        .iter()
        .find(|c| matches!(c.name.as_str(), "Lifecycle" | "Parallel" | "Composed"))
        .map(|c| c.name.clone());
    if options.trace_scenario.is_some() {
        ensure!(
            matches!(base, "Operations" | "Parallel" | "Lifecycle" | "Composed")
                && module != "WorkflowTrace",
            "--trace-scenario needs a workflow property module with TraceSteps and Matches(sample)"
        );
    }
    ensure!(
        options.progress.is_empty()
            || matches!(base, "Operations" | "Parallel" | "Lifecycle" | "Composed"),
        "--progress requires a workflow property module"
    );
    let operations = if let Some(path) = &options.operations {
        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .context("expected operation module name")?;
        ensure!(
            path.extension().is_some_and(|s| s == "tla")
                && name != module
                && module != "WorkflowOperations",
            "expected separate operation and property .tla modules"
        );
        let file = build.source(path)?;
        if graph.is_some() {
            operation_model(
                model,
                name,
                &crate::preflight::verified_bytes(file)?,
                options.interleave,
                cases,
            )?;
        }
        Some(file)
    } else {
        None
    };
    // Keep the familiar authoring name, but never let a property or witness
    // range over modes that are hypothetical for the selected participant.
    let src = if base == "BoundSafety" {
        bind_extension(src)?
    } else {
        src.to_owned()
    };
    inputs::stage_app_module(model, &dest, src.as_bytes())?;
    let mut application_checks = Vec::new();
    let prefix = text
        .lines()
        .flat_map(|line| line.split("\\*").next().unwrap().split_whitespace())
        .take_while(|word| !matches!(*word, "INVARIANTS" | "INVARIANT"))
        .collect::<Vec<_>>()
        .join(" ");
    for (index, name) in claims.iter().enumerate() {
        let label = if index == 0 {
            "Application".to_string()
        } else {
            format!("Application{}", index + 1)
        };
        fs::write(
            model.join(format!("{label}.cfg")),
            format!("{prefix}\nINVARIANT {name}\n"),
        )?;
        application_checks.push(json!({"name":name, "check":label}));
        cases.push(Case::safety(&label, module));
    }
    for (i, name) in options.progress.iter().enumerate() {
        ensure!(
            property_name(name)
                && !options.progress[..i].contains(name)
                && !claims.contains(&name.as_str())
                && !options.witness.contains(name),
            "use separate named progress properties, invariants and witnesses"
        );
        let label = format!("Progress{}", i + 1);
        fs::write(
            model.join(format!("{label}.cfg")),
            format!("{prefix}\nPROPERTY {name}\n"),
        )?;
        application_checks.push(json!({"name":name,"check":label,"kind":"temporal"}));
        cases.push(Case {
            kind: "temporal".into(),
            ..Case::safety(&label, module)
        });
    }
    let mut witnesses = Vec::new();
    for (i, name) in options.witness.iter().enumerate() {
        let label = if i == 0 {
            "Coverage".to_string()
        } else {
            format!("Coverage{}", i + 1)
        };
        fs::write(
            model.join(format!("{label}.cfg")),
            format!("{prefix}\nINVARIANT {name}\n"),
        )?;
        cases.push(Case {
            kind: "witness".into(),
            expected_violation: Some(name.clone()),
            ..Case::safety(&label, module)
        });
        witnesses.push(json!({"name":name, "check":label}));
    }
    Ok(
        json!({"source":source,"config":config,"operations":operations,"base":base,"graph":graph,"module":module,
        "dependencies":dependencies,"interleave":options.interleave,"progress":options.progress,"invariants":claims,"claims":application_checks,"witnesses":witnesses}),
    )
}

fn bind_extension(source: &str) -> Result<String> {
    let mut replaced = false;
    let mut output = String::new();
    for line in source.split_inclusive('\n') {
        if matches!(
            line.split("\\*").next().unwrap().trim(),
            "EXTENDS WorkflowData" | "EXTENDS BoundWorkflow"
        ) {
            ensure!(!replaced, "ambiguous application model");
            output.push_str(&line.replacen("EXTENDS WorkflowData", "EXTENDS BoundWorkflow", 1));
            replaced = true;
        } else {
            output.push_str(line);
        }
    }
    ensure!(replaced, "missing retry model extension");
    Ok(output)
}

fn annotate_trace(
    row: &mut Value,
    workflow: &Value,
    participants: &[Value],
    lifecycle: bool,
) -> Result<()> {
    let Some(steps) = row["trace"].as_array_mut() else {
        return Ok(());
    };
    for step in steps {
        let id = step["state"]["node"]
            .as_u64()
            .context("missing generated node in trace")?;
        let state = array(workflow, "states")?
            .iter()
            .find(|state| state["id"] == id && (lifecycle || state["kind"] == "Remote"))
            .context("trace refers to an unknown operation")?;
        let bindings: Vec<_> = array(workflow, "obligations")?
            .iter()
            .filter(|o| o["state"] == state["name"])
            .filter_map(|o| o["binding"].as_str())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        step["source"] = json!({"document":workflow["document"],"workflow":workflow["workflow"]["id"],
           "signature":workflow["workflow"]["signature"], "pointer":state["pointer"], "line":state["line"],
           "operation":state["operation"], "bindings":bindings,"bindingKind":"declared",
           "participant":participants.iter().find(|r| r["node"] == id)});
    }
    Ok(())
}

fn limitation(reason: impl Into<String>) -> Value {
    json!({"pointer":"/States","reason":reason.into()})
}

// Keep traces readable for repeated polls, branches and application state.
// The complete modeled state is also in the named TLC log.
fn explain_changes(step: &Value) -> String {
    let mut detail = String::new();
    for field in [
        "effects",
        "physical",
        "retained",
        "handlerRace",
        "raceOpen",
        "traceIndex",
        "traceActor",
        "event",
        "execution",
        "pending",
        "remaining",
        "joined",
        "rejected",
        "owner",
    ] {
        if step["changed"]
            .as_array()
            .is_some_and(|keys| keys.iter().any(|k| k == field))
        {
            let value = &step["state"][field];
            detail.push_str(&format!("  {field}={value}"));
        }
    }
    detail
}

fn run_cases(
    cases: &[Case],
    jar: &Path,
    out: &Path,
    timeout: u64,
    app: &Value,
    workflow: &Value,
    participants: &[Value],
) -> Result<Vec<Value>> {
    let model = out.join("model");
    let mut results = Vec::new();
    let mut names = BTreeSet::new();
    for case in cases {
        ensure!(
            identifier(&case.name) && names.insert(&case.name),
            "invalid or duplicate check name"
        );
        let generic = case.module == "WorkflowData";
        let property = case.name.starts_with("Application")
            || case.name.starts_with("Coverage")
            || case.kind == "temporal";
        let retry = matches!(case.module.as_str(), "BoundWorkflow" | "ReceiptWindow")
            || (property && app["base"] == "BoundSafety");
        let lifecycle = matches!(
            case.module.as_str(),
            "WorkflowLifecycle" | "WorkflowParallel" | "WorkflowOperations" | "WorkflowComposed"
        ) || (property
            && matches!(
                app["base"].as_str(),
                Some("Lifecycle" | "Parallel" | "Operations" | "Composed")
            ));
        let scope = if generic {
            "generic-policy"
        } else if retry {
            "compiled-policy"
        } else if lifecycle {
            "workflow"
        } else if case.name == "TaktManualGuard" {
            "manual-admission"
        } else {
            "shared-model"
        };
        let mut row = tlc::check(jar, &model, out, case, Duration::from_secs(timeout))
            .unwrap_or_else(|e| json!({"status":"unresolved","reason":format!("{e:#}")}));
        if generic || retry || lifecycle {
            annotate_trace(&mut row, workflow, participants, lifecycle)?;
        }
        row["name"] = json!(case.name);
        row["kind"] = json!(case.kind);
        row["scope"] = json!(scope);
        row["log"] = json!(format!("{}.log", case.name));
        results.push(row);
    }
    // A passing extension must traverse exactly the same state graph as its
    // SDK base. A false property may legitimately terminate exploration early.
    if let Some(base) = app["base"].as_str() {
        let reference = results
            .iter()
            .find(|r| r["name"] == base)
            .cloned()
            .unwrap_or(Value::Null);
        for row in results.iter_mut().filter(|r| {
            r["name"]
                .as_str()
                .is_some_and(|s| s.starts_with("Application") || r["kind"] == "temporal")
                && r["status"] == "bounded"
        }) {
            if reference["status"] != "bounded"
                || ["distinct", "generated"]
                    .iter()
                    .any(|key| row[key] != reference[key])
            {
                row["status"] = json!("unresolved");
                row["reason"] = json!("property module changed the checked state graph");
            }
        }
    }
    Ok(results)
}

// A producer run is evidence about its own domain. A requested replay
// supplies additional caller facts, so an unmapped or out-of-domain request
// must prevent importing that result for the combined check.
fn native_admitted(proof: &Value, replay: &Value) -> bool {
    proof["status"] == "bounded"
        && (replay.is_null()
            || (replay["status"] == "observed"
                && replay["nativeRequest"]["status"] == "length-matched-only"))
}

fn qualify(
    checkout: &Path,
    build: &inputs::Build,
    out: &Path,
    participants: &[Value],
    results: &[Value],
    supported: bool,
) -> Result<Value> {
    let passed = |name: &str| {
        results
            .iter()
            .find(|r| r["name"] == name && r["status"] == "bounded")
    };
    ensure!(
        supported
            && results
                .iter()
                .filter(|r| matches!(
                    r["scope"].as_str(),
                    Some("workflow" | "compiled-policy" | "generic-policy")
                ))
                .filter(|r| !r["name"]
                    .as_str()
                    .is_some_and(|s| s.starts_with("Application") || s.starts_with("Coverage")))
                .all(|r| r["status"] == "bounded")
            && !participants.is_empty()
            && passed("BoundSafety").is_some()
            && passed("Lifecycle").is_some()
            && participants
                .iter()
                .all(|p| passed(&format!("ReachRemote{}", p["node"])).is_some())
            && passed("TaktManualGuard")
                .is_some_and(|r| r["distinct"].as_u64() == Some(48 * participants.len() as u64)),
        "manual admission requires a supported caller, successful bound safety and full guard coverage"
    );
    producer::check(
        checkout,
        &build.takt_source()?,
        &out.join("verification"),
        &out.join("model"),
        participants,
        &out.join("producer"),
    )
}

pub(crate) fn run(options: Options) -> Result<ExitCode> {
    let previous = options
        .check
        .as_deref()
        .map(compat::load_document)
        .transpose()?;
    let build = inputs::Build::load(&options)?;
    fs::create_dir(&options.out_dir)
        .context("use a fresh --out-dir under an existing directory")?;
    let out = options.out_dir.canonicalize()?;
    if let Some(scenario) = &options.installed_scenario {
        ensure!(
            options.tlc_jar.is_none() || options.owner_law.is_some(),
            "installed scenarios use --tlc-jar only with --owner-law"
        );
        return installed::run(&options, scenario, &build, &out, previous);
    }
    let jar = receipt::record(options.tlc_jar.as_deref().context("missing TLC jar")?)?;
    let assets = inputs::export(&out)?;
    let sdk = out.join("verification");
    let pin: toml::Table =
        toml::from_str(&fs::read_to_string(sdk.join("tools/async_delivery.toml"))?)?;
    ensure!(
        pin["jar_sha256"].as_str() == Some(&jar.sha256),
        "wrong TLA+ tools jar"
    );
    let selected = build.source(options.workflow.as_deref().context("missing workflow")?)?;
    let canonical = &build.completed.manifest["canonicalBuild"];
    if !array(canonical, "takt_workflows")?
        .iter()
        .any(|r| r["document"] == json!(selected.path))
    {
        let path = out.join("report.json");
        let reason = "No Takt registration for this source in the selected build. For an installed reducer or timer use --installed-scenario.";
        let report = json!({"schema":"cdk-rsx-app-proof-v2", "status":"unresolved",
            "implementation":"unresolved","unconditional":false,"claims":[],"checks":[],
            "inputs":{"proofTarget":options.target,"build":build.completed.manifest_record,"workflow":selected},
            "unsupported":[{"document":selected.path,"reason":reason}]});
        receipt::write_json(&path, &report)?;
        println!("unsupported  {reason}  {}", path.display());
        return Ok(ExitCode::FAILURE);
    }
    let (identity, workflow) = build.generate(&options, &out)?;
    let model = out.join("model");
    let mut cases = generated_cases(&workflow)?;
    let has_remote = !cases.is_empty();
    let mut unsupported: Vec<Value> = array(&workflow, "unsupported")?
        .iter()
        .filter(|s| s["reason"] != "No remote operation for the retry model")
        .cloned()
        .collect();
    let raw = crate::preflight::verified_bytes(build.completed.output("raw.wasm")?)?;
    let participants = match participant::participants(&raw, &workflow) {
        Ok(mut rows) => {
            rows.sort_by_key(|r| r["node"].as_u64());
            rows
        }
        Err(error) => {
            unsupported.push(limitation(format!("compiled participants: {error:#}")));
            vec![]
        }
    };
    if has_remote && participants.is_empty() {
        unsupported.push(limitation("no compiled participant for remote operations"));
    }
    bound::generate(&model, &workflow, &participants, &mut cases)?;
    inputs::shared_models(&sdk, &model, &mut cases)?;
    let parallel = array(&workflow, "states")?
        .iter()
        .any(|s| s["kind"] == "Parallel");
    let graph = if let Some(n) = options.compose {
        composed::generate_bounded(
            &model,
            &workflow,
            &participants,
            n as usize,
            options.compose_window.map(|w| w as usize),
            options.compose_fault_limit.map(|f| f as usize),
        )?
    } else if parallel {
        parallel::generate(&model, &workflow, &participants)?
    } else {
        lifecycle::generate(&model, &workflow, &participants)?
    };
    unsupported.extend(array(&graph, "unsupported")?.iter().cloned());
    cases.extend(serde_json::from_value::<Vec<Case>>(
        graph["checks"].clone(),
    )?);
    ensure!(
        !unsupported.is_empty()
            || cases.iter().any(|c| c.name
                == if options.compose.is_some() {
                    "Composed"
                } else if parallel {
                    "Parallel"
                } else {
                    "Lifecycle"
                }),
        "missing lifecycle checks"
    );
    let producer_root = options
        .takt_producer
        .as_ref()
        .map(|p| p.canonicalize())
        .transpose()?;
    if producer_root.is_some() {
        if parallel
            || participants.is_empty()
            || array(&workflow, "states")?
                .iter()
                .any(|s| s["transport"] == "Handler")
        {
            unsupported.push(limitation(
                "manual admission proof requires a sequential workflow with saved Remote requests and no async handlers",
            ));
        } else {
            producer::model(&sdk, &model)?;
            cases.push(Case::safety("TaktManualGuard", "TaktManualGuard"));
        }
    }
    let app = app_cases(&options, &build, &model, &mut cases)?;
    if let Some(base) = app["base"].as_str()
        && !cases.iter().any(|c| c.name == base)
    {
        // A rejected graph already has precise, source-located diagnostics.
        if !matches!(base, "Operations" | "Parallel" | "Lifecycle" | "Composed")
            || app["graph"].is_string()
        {
            let why = if base == "Composed" {
                "Use --compose N to select the composed workflow."
            } else if options.compose.is_some() {
                "Use EXTENDS WorkflowComposed with --compose or attach --operations using WorkflowOperations."
            } else if base == "BoundSafety" {
                "Retry properties need a compiled remote task. Use EXTENDS WorkflowLifecycle for local states."
            } else if parallel {
                "Use EXTENDS WorkflowParallel for a supported fork and join."
            } else {
                "Use EXTENDS WorkflowLifecycle for a sequential workflow."
            };
            unsupported.push(limitation(why));
        }
        cases.retain(|c| {
            !c.name.starts_with("Application")
                && !c.name.starts_with("Coverage")
                && c.kind != "temporal"
        });
    }
    let replay_inputs = options
        .replay_scenario
        .as_ref()
        .map(|p| replay::inputs(p, &build, options.replay_case.as_deref()))
        .transpose()?;
    let trace_inputs = options
        .trace_scenario
        .as_ref()
        .map(|path| replay::inputs(path, &build, None))
        .transpose()?;
    let java = std::process::Command::new("java")
        .arg("-version")
        .output()
        .context("run java -version")?;
    ensure!(java.status.success(), "java -version failed");
    let files = inputs::hashes(&model)?;
    let inputs = json!({"proofTarget":options.target,"build":identity,"application":app,"generated":files,"sdkProofInputs":assets,
        "tlcSha256":jar.sha256,"java":String::from_utf8_lossy(&java.stderr), "checks":cases,
        "composition":options.compose.map(|n| json!({"executions":n,"window":options.compose_window,
            "faultLimit":options.compose_fault_limit,"bounds":graph["bounds"]})),
        "participants":participants,"producerCheckout":producer_root,"replay":replay_inputs,"traceScenario":trace_inputs});
    if let Some(old) = &previous {
        let prior = options
            .check
            .as_ref()
            .unwrap()
            .parent()
            .context("missing proof directory")?;
        inputs::verify_export(prior)?;
        ensure!(
            inputs::hashes(&prior.join("model"))? == files,
            "stale proof inputs: model or properties changed"
        );
        ensure!(
            old["inputs"] == inputs,
            "stale proof inputs (build, workflow, application properties, SDK, target, tool or IC model)"
        );
        if trace_inputs.is_some() && !old["workflowTrace"]["generated"].is_null() {
            trace::verify_previous(prior, &old["workflowTrace"])?;
        }
    }
    let results = run_cases(
        &cases,
        &jar.path,
        &out,
        options.timeout,
        &app,
        &workflow,
        &participants,
    )?;
    let native = producer_root.as_deref().map(|root| {
        qualify(
            root,
            &build,
            &out,
            &participants,
            &results,
            unsupported.is_empty(),
        )
        .unwrap_or_else(|error| json!({"status":"unresolved","reason":format!("{error:#}")}))
    });
    let observed = if replay_inputs.is_some() {
        replay::run(&build, &out, &inputs, &workflow, &results, options.timeout)
            .unwrap_or_else(|error| json!({"status":"unresolved","reason":format!("{error:#}")}))
    } else {
        Value::Null
    };
    let path_check = if trace_inputs.is_some() {
        if unsupported.is_empty() && results.iter().all(|r| r["status"] == "bounded") {
            trace::run(&build, &out, &jar.path, &inputs, &workflow, options.timeout).unwrap_or_else(
                |error| json!({"status":"unresolved","reason":format!("{error:#}")}),
            )
        } else {
            json!({"status":"unresolved","reason":"complete the generated safety checks and witnesses first"})
        }
    } else {
        Value::Null
    };
    let path_ok = path_check.is_null() || path_check["status"] == "matched";
    build.verify()?;
    inputs::verify_export(&out)?;
    ensure!(
        jar == receipt::record(&jar.path)? && files == inputs::hashes(&model)?,
        "inputs changed while checking"
    );
    let mut open = claims::assumptions(&workflow, &participants, &app, &graph["bounds"])?;
    if trace_inputs.is_some() {
        open.push(json!({"id":"observation-mapping","owner":"application","status":"unresolved",
            "claims":["workflowTrace","implementation"],
            "justification":"Check that the scenario reads one execution from the intended canisters and Matches compares the observed fields, including winner provenance and peer effects. Path existence alone cannot establish that mapping."}));
    }
    if observed["status"] == "refuted" {
        for row in &mut open {
            let failed = match observed["failedProperty"].as_str() {
                Some("SingleEffect") => {
                    row["obligation"]["kind"] == "receipt-retention"
                        && row["participant"] == observed["source"]["participant"]
                }
                Some("NoBlindRetry") => row["id"] == "sdk",
                _ => false,
            };
            if failed {
                row["status"] = json!("refuted");
                row["counterexample"] = json!("replay");
            }
        }
    }
    let supported = path_ok
        && unsupported.is_empty()
        && results
            .iter()
            .filter(|r| {
                r["scope"] == "workflow"
                    && r["kind"] != "temporal"
                    && !r["name"]
                        .as_str()
                        .is_some_and(|s| s.starts_with("Application"))
            })
            .all(|r| r["status"] == "bounded");
    let claims = claims::application(&app, &results, &open, supported)?;
    let checked = path_ok
        && unsupported.is_empty()
        && results.iter().all(|r| r["status"] == "bounded")
        && native
            .as_ref()
            .is_none_or(|n| native_admitted(n, &observed))
        && (observed.is_null() || observed["status"] == "observed");
    let status = if results.iter().any(|r| r["status"] == "refuted")
        || observed["status"] == "refuted"
        || path_check["status"] == "refuted"
    {
        "refuted"
    } else if checked {
        "conditional"
    } else {
        "unresolved"
    };
    let locations = array(&workflow, "states")?;
    let contracts = compat::load_document(&sdk.join("contracts/sdk.json"))?;
    let mut sdk_requirements:Vec<_>=contracts["contracts"].as_object().context("missing SDK contract families")?
        .iter().map(|(family,spec)|json!({"family":family,"version":spec["version"],
        "target":contracts["target"],"status":"unresolved","imported":false,"requires":spec["preconditions"],
        "owner":"SDK producer and application caller","claims":["implementation"],
        "justification":"Native scenario evidence requires fresh producer and caller checks and cannot establish a Wasm guarantee."})).collect();
    if let Some(proof) = &native {
        let imported = native_admitted(proof, &observed);
        sdk_requirements.push(json!({"family":"takt-manual-admission","version":1,"target":"bounded native projection",
            "status":if imported {"bounded"} else {"unresolved"},"imported":imported,"appliedToImplementation":false,
            "scope":"native-manual-guard","claims":["TaktManualNoBlindRetry"],
            "owner":"Takt producer and compiled participant","evidence":proof}));
    }
    let report = json!({"schema":"cdk-rsx-app-proof-v2","sdkContracts":sdk_requirements,"inputs":inputs,"workflow":workflow["workflow"],
        "locations":locations,"checks":results,"assumptions":open,"unsupported":unsupported,"claims":claims,
        "status":status,"implementation":"unresolved","unconditional":false,"replay":observed,"workflowTrace":path_check});
    let path = out.join("report.json");
    receipt::write_json(&path, &report)?;
    if options.compose.is_some() {
        println!("Composed workflow bounds {}", graph["bounds"]);
        if let Some(warning) = open.iter().find(|row| row["id"] == "composed-fault-limit") {
            eprintln!("Warning: {}", field(warning, "justification")?);
        }
    }
    for row in &results {
        let detail = row["reason"]
            .as_str()
            .or_else(|| row["violation"].as_str())
            .unwrap_or_default();
        println!(
            "{}  {}  {}  {}  {}",
            field(row, "scope")?,
            field(row, "name")?,
            field(row, "kind")?,
            field(row, "status")?,
            detail
        );
        if options.explain
            && let Some(trace) = row["trace"].as_array()
        {
            if row["kind"] == "witness" && row["scope"] == "workflow" {
                if let Some(effects) = trace
                    .last()
                    .and_then(|step| step["state"]["effects"].as_u64())
                {
                    println!(
                        "  {effects} modeled peer writes on saved requests. Accepted results can have zero writes. Calls inside handlers are excluded."
                    );
                } else if parallel {
                    println!(
                        "  Join witnesses track accepted results. Peer writes and dispatch accounting remain open."
                    );
                }
            }
            for step in trace {
                println!(
                    "  {}  {}  {}  {}{}",
                    step["step"],
                    step["action"].as_str().unwrap_or(""),
                    step["source"]["pointer"].as_str().unwrap_or(""),
                    step["state"]["phase"].as_str().unwrap_or(""),
                    explain_changes(step)
                );
            }
        }
    }
    if !path_check.is_null() {
        println!(
            "installed workflow path  {}  {}",
            field(&path_check, "status")?,
            field(&path_check, "reason")?
        );
        if options.explain
            && let Some(matches) = path_check["matches"].as_array()
        {
            for step in matches {
                println!(
                    "  {}  model step {}  {}",
                    field(step, "step")?,
                    step["modelStep"],
                    field(step, "pointer")?
                );
            }
        }
    }
    for claim in &claims {
        println!("{}  {}", field(claim, "name")?, field(claim, "status")?);
    }
    if options.explain {
        for row in &participants {
            println!(
                "{}  {}  compiled {}  {}",
                workflow["document"], row["pointer"], row["safety"], row["evidence"]
            );
        }
        for item in &open {
            let o = &item["obligation"];
            println!(
                "{}  {}  {}  {}  {}",
                field(item, "owner")?,
                o["pointer"].as_str().unwrap_or(""),
                o["binding"].as_str().unwrap_or(""),
                field(item, "justification")?,
                item["claims"]
            );
        }
    }
    for item in &unsupported {
        println!("unsupported  {item}");
    }
    if let Some(evidence) = native {
        println!("native manual admission  {evidence}");
    }
    if !observed.is_null() {
        println!(
            "installed replay  {}  {}",
            observed["status"], observed["reason"]
        );
        let request = &observed["nativeRequest"];
        if !request.is_null() {
            println!(
                "saved arguments  {} bytes  native fixture  {} bytes  {}",
                request["observedBytes"],
                request["fixtureBytes"],
                field(request, "reason")?
            );
        }
    }
    println!(
        "{status}  {}  no unconditional implementation proof",
        path.display()
    );
    if let Some(old) = previous {
        ensure!(old == report, "claims or results differ from the fresh run");
    }
    Ok(if checked && options.bounded {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

#[cfg(test)]
fn pinned_test_jar() -> PathBuf {
    let path = PathBuf::from(std::env::var_os("TLC_JAR").expect("set TLC_JAR to pinned TLC"));
    let pins: toml::Table = toml::from_str(
        std::str::from_utf8(inputs::asset("tools/async_delivery.toml").unwrap()).unwrap(),
    )
    .unwrap();
    let jar = receipt::record(&path).unwrap();
    assert_eq!(pins["jar_sha256"].as_str(), Some(jar.sha256.as_str()));
    jar.path
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explain_includes_only_changed_workflow_observations() {
        let step = json!({"changed":["node","effects","physical","owner"],
            "state":{"node":2, "effects":1, "physical":false, "owner":"[paid |-> TRUE]", "pending":false}});
        assert_eq!(
            explain_changes(&step),
            r#"  effects=1  physical=false  owner="[paid |-> TRUE]""#
        );
        assert!(explain_changes(&json!({"state":{"effects":0}})).is_empty());
    }

    #[test]
    fn observed_request_can_exclude_a_successful_native_result() {
        let proof = json!({"status":"bounded"});
        assert!(native_admitted(&proof, &Value::Null));
        let mut replay = json!({"status":"observed"});
        assert!(!native_admitted(&proof, &replay));
        replay["nativeRequest"] = json!({"status":"outside-fixture"});
        assert!(!native_admitted(&proof, &replay));
        replay["nativeRequest"]["status"] = json!("length-matched-only");
        assert!(native_admitted(&proof, &replay));
        assert!(!native_admitted(&json!({"status":"unresolved"}), &replay));
        replay["status"] = json!("refuted");
        assert!(!native_admitted(&proof, &replay));
    }
    #[test]
    fn standalone_specs_and_constraints_cannot_narrow_the_property_search() {
        let src = "---- MODULE App ----\nEXTENDS WorkflowData\nOk == TRUE";
        let cfg = r#"SPECIFICATION Spec CONSTANT Mode = "Safety" INVARIANTS Ok"#;
        assert!(property_config(src, cfg, "NeverSent").is_ok());
        assert!(property_config(src, &cfg.replace("Spec", "Other"), "NeverSent").is_err());
        assert!(property_config(src, &format!("{cfg} CONSTRAINT Limit"), "NeverSent").is_err());
        assert!(property_config(src, cfg, "Ok").is_err());
        assert!(property_config("---- MODULE App ----", cfg, "NeverSent").is_err());
    }

    #[test]
    fn only_selected_package_registrations_count() {
        let event = json!({"package_id":"app","reason":"build-script-executed",
            "env":[["UNRELATED","bad"],["CDK_RSX_TAKT_REGISTRATION_send",r#"{"document":"send.takt.json"}"#]]});
        assert!(
            registrations(std::slice::from_ref(&event), &json!("dep"))
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            registrations(&[event], &json!("app")).unwrap(),
            [json!({"document":"send.takt.json"})]
        );
    }

    #[test]
    fn missing_required_counterexamples_are_not_optional() {
        let workflow = json!({"states":[{"kind":"Remote"}],"checks":[]});
        assert!(generated_cases(&workflow).is_err());
    }
}
