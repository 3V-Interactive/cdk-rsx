//! Rebuild a registered workflow projection and check it in an isolated TLC run.
//! No receipt, Rust declaration or successful model check discharges a peer promise.
mod inputs;
mod tlc;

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
    /// Completed .manifest.json from cdk-rsx build.
    #[arg(long)]
    build_manifest: PathBuf,
    /// Registered .takt.json in the selected canister.
    #[arg(long)]
    workflow: PathBuf,
    /// Fresh directory for the model, proof inputs, logs and report.json.
    #[arg(long)]
    out_dir: PathBuf,
    /// Pinned TLA+ tools 1.7.4 jar.
    #[arg(long)]
    tlc_jar: PathBuf,
    /// Application .tla module with adjacent .cfg in the build's sources.
    #[arg(long, requires = "witness")]
    invariants: Option<PathBuf>,
    /// Negated reachability operator in the app module, e.g. NeverShipped.
    #[arg(long, requires = "invariants")]
    witness: Option<String>,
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
        "EXTENDS WorkflowData" => ("Safety", r#"SPECIFICATION Spec CONSTANT Mode = "Safety""#),
        "EXTENDS DeliveryCluster" => (
            "DeliveryCluster",
            r#"SPECIFICATION Spec CONSTANTS Capacity = 4 Bug = "None""#,
        ),
        "EXTENDS CallTurns" => ("CallTurns", r#"SPECIFICATION Spec CONSTANT Bug = "None""#),
        "EXTENDS AsyncDelivery" => (
            "AsyncDelivery",
            r#"SPECIFICATION Spec CONSTANTS Bug = "None" CleanupCanTrap = TRUE"#,
        ),
        _ => anyhow::bail!("extend WorkflowData, DeliveryCluster, CallTurns or AsyncDelivery"),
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

fn app_cases(
    options: &Options,
    build: &inputs::Build,
    model: &Path,
    cases: &mut Vec<Case>,
) -> Result<Value> {
    let (Some(path), Some(witness)) = (&options.invariants, &options.witness) else {
        return Ok(Value::Null);
    };
    let module = path
        .file_stem()
        .and_then(|s| s.to_str())
        .context("expected a TLA+ module name")?;
    let dest = model.join(format!("{module}.tla"));
    ensure!(
        path.extension().is_some_and(|e| e == "tla")
            && identifier(module)
            && identifier(witness)
            && !dest.exists(),
        "invalid or reserved application module or witness"
    );
    let source = build.source(path)?;
    let config = build.source(&path.with_extension("cfg"))?;
    let contents = crate::preflight::verified_bytes(config)?;
    let text = std::str::from_utf8(&contents)?;
    let bytes = crate::preflight::verified_bytes(source)?;
    let (base, claims) = property_config(std::str::from_utf8(&bytes)?, text, witness)?;
    fs::write(dest, bytes)?;
    fs::write(model.join("Application.cfg"), &contents)?;
    fs::write(
        model.join("Coverage.cfg"),
        format!("{text}\nINVARIANT {witness}\n"),
    )?;
    cases.push(Case::safety("Application", module));
    cases.push(Case {
        kind: "witness".into(),
        expected_violation: Some(witness.clone()),
        ..Case::safety("Coverage", module)
    });
    Ok(json!({"source":source,"config":config,"base":base,"invariants":claims,"witness":witness}))
}

fn annotate_trace(row: &mut Value, workflow: &Value) -> Result<()> {
    let Some(steps) = row["trace"].as_array_mut() else {
        return Ok(());
    };
    for step in steps {
        let id = step["state"]["node"]
            .as_u64()
            .context("missing generated node in trace")?;
        let state = array(workflow, "states")?
            .iter()
            .find(|state| state["id"] == id && state["kind"] == "Remote")
            .context("trace refers to an unknown remote operation")?;
        let bindings: Vec<_> = array(workflow, "obligations")?
            .iter()
            .filter(|o| {
                o["state"] == state["name"]
                    && matches!(
                        o["kind"].as_str(),
                        Some("participant" | "operation" | "handler")
                    )
            })
            .map(|o| &o["binding"])
            .collect();
        step["source"] = json!({"document":workflow["document"],"workflow":workflow["workflow"]["id"],
           "pointer":state["pointer"], "line":state["line"], "operation":state["operation"], "bindings":bindings});
    }
    Ok(())
}

fn assumptions(workflow: &Value) -> Result<Vec<Value>> {
    let mut rows = vec![
        json!({"owner":"SDK","justification":"The models abstract the pinned IC rules and SDK. A refinement proof from this Wasm is outstanding.",
            "claims":["implementation"],"status":"unresolved"}),
        json!({"owner":"operator","justification":"Reconciliation requires truthful evidence about the exact operation key.",
            "claims":["AsyncDelivery","implementation"],"status":"conditional"}),
        json!({"owner":"application","justification":"Remote tasks start at an unknown outcome. Establish actual graph reachability and correspondence with any application module.",
            "claims":["implementation"],"status":"unresolved"}),
    ];
    for obligation in array(workflow, "obligations")? {
        let (owner, why) = match field(obligation, "kind")? {
            "receipt-retention" => (
                "peer",
                "For Idempotent, retain the receipt and result for this key across all admitted retries, late deliveries and upgrades. A finite cache alone is insufficient.",
            ),
            "participant" => (
                "peer",
                "Show that the participant implements the declared safety mode and authenticates operation keys.",
            ),
            "expiry" => (
                "application",
                "Establish the saved deadline against peer retention and the latest possible delivery.",
            ),
            _ => (
                "application",
                "Prove the handwritten binding implements this transition under its caller preconditions.",
            ),
        };
        rows.push(
            json!({"owner":owner,"justification":why,"obligation":obligation,
            "claims":if owner=="peer"{vec!["Safety","implementation"]}else{vec!["implementation"]},
            "status":"unresolved"}),
        );
    }
    Ok(rows)
}

pub(crate) fn run(options: Options) -> Result<ExitCode> {
    let previous = options
        .check
        .as_deref()
        .map(compat::load_document)
        .transpose()?;
    let jar = receipt::record(&options.tlc_jar)?;
    let build = inputs::Build::load(&options)?;
    fs::create_dir(&options.out_dir)
        .context("use a fresh --out-dir under an existing directory")?;
    let out = options.out_dir.canonicalize()?;
    let assets = inputs::export(&out)?;
    let sdk = out.join("verification");
    let pin: toml::Table =
        toml::from_str(&fs::read_to_string(sdk.join("tools/async_delivery.toml"))?)?;
    ensure!(
        pin["jar_sha256"].as_str() == Some(&jar.sha256),
        "wrong TLA+ tools jar"
    );
    let (identity, workflow) = build.generate(&options, &out)?;
    let model = out.join("model");
    let mut cases = generated_cases(&workflow)?;
    let has_remote = !cases.is_empty();
    inputs::shared_models(&sdk, &model, &mut cases)?;
    let app = app_cases(&options, &build, &model, &mut cases)?;
    let java = std::process::Command::new("java")
        .arg("-version")
        .output()
        .context("run java -version")?;
    ensure!(java.status.success(), "java -version failed");
    let files = inputs::hashes(&model)?;
    let inputs = json!({"build":identity,"application":app,"generated":files,"sdkProofInputs":assets,
        "tlcSha256":jar.sha256,"java":String::from_utf8_lossy(&java.stderr), "checks":cases});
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
    }
    let mut results = Vec::new();
    let mut names = BTreeSet::new();
    for case in &cases {
        ensure!(names.insert(&case.name), "duplicate check name");
        let mut row = tlc::check(
            &jar.path,
            &model,
            &out,
            case,
            Duration::from_secs(options.timeout),
        )
        .unwrap_or_else(|error| json!({"status":"unresolved","reason":format!("{error:#}")}));
        if case.module == "WorkflowData"
            || (matches!(case.name.as_str(), "Application" | "Coverage") && app["base"] == "Safety")
        {
            annotate_trace(&mut row, &workflow)?;
        }
        row["name"] = json!(case.name);
        row["kind"] = json!(case.kind);
        row["log"] = json!(format!("{}.log", case.name));

        results.push(row);
    }
    build.verify()?;
    inputs::verify_export(&out)?;
    ensure!(
        jar == receipt::record(&jar.path)? && files == inputs::hashes(&model)?,
        "inputs changed while checking"
    );
    // A passing extension must traverse exactly the same state graph as its
    // SDK base. A false property may legitimately terminate exploration early.
    if let Some(base) = app["base"].as_str() {
        let reference = results
            .iter()
            .find(|r| r["name"] == base)
            .context("missing application base")?
            .clone();
        for row in results
            .iter_mut()
            .filter(|r| r["name"] == "Application" && r["status"] == "bounded")
        {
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
    for row in &results {
        let detail = row["reason"]
            .as_str()
            .or_else(|| row["violation"].as_str())
            .unwrap_or_default();
        println!(
            "{}  {}  {}  {}",
            field(row, "name")?,
            field(row, "kind")?,
            field(row, "status")?,
            detail
        );
        if options.explain
            && let Some(trace) = row["trace"].as_array()
        {
            for step in trace {
                println!(
                    "  {}  {}  {}  {}",
                    step["step"],
                    step["action"].as_str().unwrap_or(""),
                    step["source"]["pointer"].as_str().unwrap_or(""),
                    step["state"]["phase"].as_str().unwrap_or("")
                );
            }
        }
    }
    let open = assumptions(&workflow)?;
    let unsupported = array(&workflow, "unsupported")?;
    let checked =
        has_remote && unsupported.is_empty() && results.iter().all(|r| r["status"] == "bounded");
    let status = if results.iter().any(|r| r["status"] == "refuted") {
        "refuted"
    } else if checked {
        "conditional"
    } else {
        "unresolved"
    };
    let locations: Vec<_> = array(&workflow, "states")?
        .iter()
        .filter(|s| s["kind"] == "Remote")
        .collect();
    let contracts = compat::load_document(&sdk.join("contracts/sdk.json"))?;
    let sdk_requirements:Vec<_>=contracts["contracts"].as_object().context("missing SDK contract families")?
        .iter().map(|(family,spec)|json!({"family":family,"version":spec["version"],
        "target":contracts["target"],"status":"unresolved","imported":false,"requires":spec["preconditions"],
        "owner":"SDK producer and application caller","claims":["implementation"],
        "justification":"Native scenario evidence requires fresh producer and caller checks and cannot establish a Wasm guarantee."})).collect();
    let report = json!({"schema":"cdk-rsx-app-proof-v1","sdkContracts":sdk_requirements,"inputs":inputs,"workflow":workflow["workflow"],
        "locations":locations,"checks":results,"assumptions":open,"unsupported":unsupported,
        "status":status,"implementation":"unresolved","unconditional":false});
    let path = out.join("report.json");
    receipt::write_json(&path, &report)?;
    if options.explain {
        for location in locations {
            println!(
                "{}  {}  line {}",
                workflow["document"], location["pointer"], location["line"]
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
        for item in unsupported {
            println!("unsupported  {item}");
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
mod tests {
    use super::*;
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
