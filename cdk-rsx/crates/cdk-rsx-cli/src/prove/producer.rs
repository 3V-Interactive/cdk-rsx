//! Compose one source-level Takt decision with the compiled-policy retry model.
//! The caller checks TLC's complete guard population before calling check.
use super::{array, bound, field, inputs};
use crate::{compat, receipt};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path, process::Command};

const GUARD: &str = "TaktManualGuard.tla";
const MANIFEST: &str = "tools/takt_retry.toml";
const TAKT: &str = "cdk-rsx/crates/cdk-rsx-takt";
// Both the input and the retained value in context.rs are fixed arrays.
// This is an exact width, not an upper bound or a prefix of a longer call.
pub(super) const ARGUMENT_BYTES: usize = 8;

// Compare the entire runner closure with embedded bytes *before* executing
// any checkout code. The returned source census must agree exactly, too.
const PROOF_FILES: &[&str] = &[
    "proofs/takt-retry/TaktManualGuard.tla",
    "proofs/takt-retry/cases.rs",
    "proofs/takt-retry/context.rs",
    "tools/buddy_fragments.py",
    "tools/cbmc-nested-offset.patch",
    "tools/checkpoint_seal.py",
    "tools/kani.py",
    "tools/kani.toml",
    "tools/kani_install.py",
    "tools/kani_install.toml",
    "tools/kani_obligations.py",
    "tools/kani_obligations.toml",
    "tools/proof_admission.py",
    "tools/proof_admission.toml",
    "tools/run_receipt.py",
    "tools/rust_source.py",
    "tools/takt_retry.py",
    MANIFEST,
];

fn manifest(sdk: &Path) -> Result<Value> {
    ensure!(
        sdk.file_name().is_some_and(|s| s == "verification"),
        "wrong verification directory"
    );
    inputs::verify_export(sdk.parent().context("missing proof directory")?)?;
    let text = fs::read_to_string(sdk.join(MANIFEST))?;
    Ok(serde_json::to_value(toml::from_str::<toml::Table>(&text)?)?)
}

fn guard_config(manifest: &Value) -> Result<String> {
    let mut config = String::from("SPECIFICATION ManualSpec\nCONSTANT Mode = \"Safety\"\n");
    for mode in ["ReadOnly", "Idempotent", "Reconcile"] {
        let slots = array(&manifest["manual"]["accept"], mode)?;
        ensure!(
            slots.iter().all(|i| i.as_u64().is_some_and(|s| s < 8)),
            "invalid manual slots"
        );
        let set = slots
            .iter()
            .map(Value::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        config.push_str(&format!("CONSTANT Accept{mode} = {{{set}}}\n"));
    }
    config.push_str("INVARIANTS TypeOK ManualRefinement NoBlindRetry PendingPreserved\n");
    Ok(config)
}

pub(super) fn model(sdk: &Path, model: &Path) -> Result<()> {
    let config = guard_config(&manifest(sdk)?)?;
    fs::copy(sdk.join("proofs/takt-retry").join(GUARD), model.join(GUARD))?;
    fs::write(model.join("TaktManualGuard.cfg"), config)?;
    Ok(())
}

fn digest(root: &Path, name: &str) -> Result<String> {
    let path = root.join(name);
    let record = receipt::record(&path)?;
    ensure!(record.path == path, "symlink in producer source {name}");
    Ok(record.sha256)
}

// Match the source inventory used by sdk_contracts.sources, including module
// wiring. Cargo rewrites Cargo.toml when packaging a crate.
fn crate_digest(root: &Path) -> Result<String> {
    let mut files = BTreeMap::new();
    for entry in walkdir::WalkDir::new(root.join("src")) {
        let entry = entry?;
        ensure!(!entry.path_is_symlink(), "symlink in Takt source");
        if entry.file_type().is_file() && entry.path().extension().is_none_or(|x| x != "md") {
            let name = entry
                .path()
                .strip_prefix(root)?
                .to_str()
                .context("invalid Takt source path")?;
            files.insert(name.to_owned(), digest(root, name)?);
        }
    }
    ensure!(
        !root.join("build.rs").try_exists()? && !root.join("c").try_exists()?,
        "unexpected Takt build source"
    );
    Ok(receipt::hash_bytes(&serde_json::to_vec(&files)?))
}

fn sources(checkout: &Path, takt: &Path, sdk: &Path, manifest: &Value) -> Result<Value> {
    let mut expected = BTreeMap::new();
    let inventory = fs::read_to_string(sdk.join("contracts/inputs.txt"))?;
    for &file in PROOF_FILES {
        ensure!(
            inventory.lines().any(|name| name == file),
            "missing embedded producer input {file}"
        );
        let name = format!("verification/{file}");
        let sha = digest(sdk, file)?;
        ensure!(
            digest(checkout, &name)? == sha,
            "producer differs from CLI at {file}"
        );
        expected.insert(name, sha);
    }
    let packages = compat::load_document(&sdk.join("contracts/sdk.json"))?;
    let reviewed = field(&packages["packages"]["cdk-rsx-takt"], "sourceSha256")?;
    for root in [&checkout.join(TAKT), takt] {
        ensure!(
            crate_digest(root)? == reviewed,
            "Takt source closure differs at {}",
            root.display()
        );
    }
    for file in [
        "src/engine.rs",
        "src/types.rs",
        "src/driver.rs",
        "src/memory/v1.rs",
    ] {
        let name = format!("{TAKT}/{file}");
        let sha = field(&manifest["products"], &name)?;
        ensure!(
            digest(takt, file)? == sha && digest(checkout, &name)? == sha,
            "unmatched Takt input {file}"
        );
        expected.insert(name, sha.to_owned());
    }
    Ok(json!(expected))
}

fn caller(workflow: &Value, remotes: &[Value]) -> Result<()> {
    ensure!(
        !remotes.is_empty() && array(workflow, "unsupported")?.is_empty(),
        "unsupported Takt caller"
    );
    let mut rows = remotes.iter();
    for (node, state) in array(workflow, "states")?.iter().enumerate() {
        if field(state, "kind")? != "Remote" {
            continue;
        }
        let row = rows.next().context("missing compiled remote")?;
        let pointer = field(state, "pointer")?;
        let evidence = field(row, "evidence")?;
        let safety = field(row, "safety")?;
        ensure!(
            state["id"] == node
                && row["id"] == node
                && row["node"] == node
                && row["pointer"] == pointer
                && row["contract"] == field(state, "contract")?
                && !field(row, "contractId")?.is_empty()
                && !field(row, "binding")?.is_empty()
                && matches!(safety, "ReadOnly" | "Idempotent" | "Reconcile")
                && matches!(evidence, "ReadOnly" | "Receipt" | "Reconcile")
                && (evidence != "ReadOnly" || safety == "ReadOnly"),
            "participant mismatch at {pointer}"
        );
        ensure!(
            matches!(
                field(state, "transport")?,
                "Reactor" | "Native" | "Operation"
            ) && array(&state["policy"], "retry")?.len() <= 16
                && state["policy"]["automatic"].is_boolean(),
            "manual proof needs a supported saved request and retry policy at {pointer}"
        );
    }
    ensure!(rows.next().is_none(), "unexpected compiled remote");
    Ok(())
}

fn correspondence(sdk: &Path, model: &Path, manifest: &Value, remotes: &[Value]) -> Result<()> {
    let workflow = compat::load_document(&model.join("workflow.json"))?;
    caller(&workflow, remotes)?;
    // Build::generate checked this suffix against the app's locked generator.
    // Pin the complete transition relation reviewed for this producer too.
    let generic = fs::read_to_string(model.join("WorkflowData.tla"))?;
    let (_, template) = generic
        .split_once("\n>>\n")
        .context("missing retry template")?;
    let safety = fs::read_to_string(model.join("Safety.cfg"))?;
    ensure!(
        receipt::hash_bytes(template.as_bytes()) == field(&manifest["manual"], "template_sha256")?
            && safety.starts_with("SPECIFICATION Spec\nCONSTANT Mode = \"Safety\"\n")
            && safety.lines().any(|line| line.trim() == "NoBlindRetry")
            && fs::read_to_string(model.join("BoundSafety.cfg"))? == safety
            && fs::read_to_string(model.join("BoundWorkflow.tla"))?
                == bound::specialize(&generic, remotes)?
            && fs::read(model.join(GUARD))? == fs::read(sdk.join("proofs/takt-retry").join(GUARD))?
            && fs::read_to_string(model.join("TaktManualGuard.cfg"))? == guard_config(manifest)?,
        "manual proof differs from the reviewed retry model or compiled policies"
    );
    Ok(())
}

pub(super) fn check(
    checkout: &Path,
    takt: &Path,
    sdk: &Path,
    model: &Path,
    remotes: &[Value],
    scratch: &Path,
) -> Result<Value> {
    let checkout = checkout.canonicalize()?;
    let takt = takt.canonicalize()?;
    let pinned = manifest(sdk)?;
    let expected = sources(&checkout, &takt, sdk, &pinned)?;
    correspondence(sdk, model, &pinned, remotes)?;
    fs::create_dir(scratch).context("manual proof requires fresh scratch")?;
    // Only the freshly invoked, authenticated runner's stdout crosses this
    // boundary. A seal or old report supplied by a caller is never consumed.
    let output = Command::new("python3")
        .current_dir(&checkout)
        .env_clear()
        .env("PATH", std::env::var_os("PATH").context("missing PATH")?)
        .env("RUSTUP_AUTO_INSTALL", "0")
        .args(["-I", "-S", "-B", "-X"])
        .arg(format!(
            "pycache_prefix={}",
            scratch.canonicalize()?.display()
        ))
        .args(["verification/tools/takt_retry.py", "compose"])
        .output()
        .context("start isolated Takt producer")?;
    fs::write(scratch.join("runner.log"), &output.stderr)?;
    ensure!(
        output.status.success(),
        "Takt producer failed ({}): {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
            .lines()
            .last()
            .unwrap_or("see runner.log")
    );
    let mut producer = compat::parse_document(&output.stdout)?;
    let runs = &producer["runs"];
    ensure!(
        runs["manual-refinement"]["status"] == "PASS"
            && runs["manual-negative"]["status"] == "EXPECTED_COUNTEREXAMPLE"
            && producer["tools"]["target"] == "x86_64-unknown-linux-gnu"
            && producer["sources"] == expected
            && manifest(sdk)? == pinned
            && sources(&checkout, &takt, sdk, &pinned)? == expected,
        "Takt producer did not revalidate the expected source and target"
    );
    correspondence(sdk, model, &pinned, remotes)?;
    // A recheck must invoke the producer again. Keep the unique run paths
    // and checkpoint digests in a sidecar, away from the repeatable result.
    receipt::write_json(&scratch.join("runs.json"), &producer)?;
    for run in producer["runs"]
        .as_object_mut()
        .context("missing producer runs")?
        .values_mut()
    {
        let fields = run.as_object_mut().context("invalid producer run")?;
        fields.remove("output");
        fields.remove("sealSha256");
        fields
            .get_mut("summary")
            .and_then(Value::as_object_mut)
            .context("missing verifier summary")?
            .remove("duration_ms");
    }
    Ok(json!({
        "name":"TaktManualNoBlindRetry", "status":"bounded", "version":1,
        "guarantee":"In the native fixture after an unknown outcome, resume publishes ready work exactly when the bound Manual guard allows it. A live address or unresolved Reconcile attempt prevents publication.",
        "caller":{"participants":remotes, "takt":takt, "checks":["BoundSafety","TaktManualGuard"],
                  "acceptedSlots":pinned["manual"]["accept"]},
        "producer":producer,
        "bounds":{"target":"x86_64-unknown-linux-gnu","tasks":1,"attempt":1,"argumentBytes":ARGUMENT_BYTES,
                  "retrySlots":16,"readySlots":1,"physicalSlots":1,"unwind":6,
                  "precondition":"Running execution and matching key. First request at time zero with absent or positive deadline. Live address at timeout or unknown reply or timeout with no enabled retry. An unaddressed read needs an exhausted rule and Pause."},
        "trust":["Pinned verifier and native compiler", "One-row storage and capacity fixture", "Compiler-emitted participant metadata"],
        "unmet":[{"owner":"application","status":"unresolved","reason":"Show that this app reaches the blocked state with the modeled key, saved request, time and resource bounds."},
                 {"owner":"SDK","status":"unresolved","reason":"Establish that the Rust bindings and compiled Wasm implement this projection."}],
        "exclusions":["Physical dispatch", "Peer effects and receipt retention", "Automatic retry", "IC execution and unbounded histories"]
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (Value, Value) {
        (
            json!({"unsupported":[], "states":[{"kind":"Choice"},
            {"id":1, "kind":"Remote", "pointer":"/States/Pay", "transport":"Operation",
             "contract":"R.pay", "policy":{"retry":[], "automatic":false}}]}),
            json!({"id":1,"node":1,"pointer":"/States/Pay","contract":"R.pay",
            "contractId":"pay.v1","binding":"crate::rules::pay","safety":"Reconcile","evidence":"Reconcile"}),
        )
    }

    #[test]
    fn safety_alone_cannot_discharge_a_caller() {
        let (mut graph, row) = fixture();
        let rows = std::slice::from_ref(&row);
        caller(&graph, rows).unwrap();
        assert!(caller(&graph, &[]).is_err());
        assert!(caller(&graph, &[json!({"safety":"Reconcile"})]).is_err());
        assert!(caller(&graph, &[row.clone(), row.clone()]).is_err());
        for (key, value) in [
            ("id", json!(0)),
            ("node", json!(2)),
            ("contractId", json!("")),
            ("pointer", json!("/States/Other")),
            ("contract", json!("R.other")),
            ("evidence", json!("ReadOnly")),
        ] {
            let mut bad = row.clone();
            bad[key] = value;
            assert!(caller(&graph, &[bad]).is_err());
        }
        graph["states"][1]["policy"]["retry"] = json!(vec![0; 17]);
        assert!(caller(&graph, rows).is_err());
        graph["states"][1]["policy"]["retry"] = json!([]);
        graph["states"][1]["transport"] = json!("Handler");
        assert!(caller(&graph, rows).is_err());
    }

    #[test]
    fn guard_is_bound_to_embedded_table_and_compiled_modes() -> Result<()> {
        let out = tempfile::tempdir()?;
        inputs::export(out.path())?;
        let sdk = out.path().join("verification");
        let context = fs::read_to_string(sdk.join("proofs/takt-retry/context.rs"))?;
        assert!(context.contains(&format!("type Value = [u8; {ARGUMENT_BYTES}];")));
        assert!(context.contains(&format!(
            "struct SharedSlice<T>(pub [T; {ARGUMENT_BYTES}]);"
        )));
        let dir = out.path().join("model");
        fs::create_dir(&dir)?;
        model(&sdk, &dir)?;
        let cfg = fs::read_to_string(dir.join("TaktManualGuard.cfg"))?;
        assert!(cfg.contains("AcceptReadOnly = {0, 1, 2, 3}"));
        assert!(cfg.contains("AcceptIdempotent = {0, 1}"));
        assert!(cfg.contains("AcceptReconcile = {}"));
        let (workflow, row) = fixture();
        let rows = &[row];
        let template = "AllowedModes(i) == Modes\n";
        let generic = format!("---- MODULE WorkflowData ----\nStateData == <<\n>>\n{template}");
        fs::write(dir.join("workflow.json"), serde_json::to_vec(&workflow)?)?;
        fs::write(dir.join("WorkflowData.tla"), &generic)?;
        fs::write(
            dir.join("BoundWorkflow.tla"),
            bound::specialize(&generic, rows)?,
        )?;
        for name in ["Safety.cfg", "BoundSafety.cfg"] {
            fs::write(
                dir.join(name),
                "SPECIFICATION Spec\nCONSTANT Mode = \"Safety\"\nINVARIANTS TypeOK\n    NoBlindRetry\n",
            )?;
        }
        let mut pinned = manifest(&sdk)?;
        // This synthetic module cannot pass with the real projection pin.
        assert!(correspondence(&sdk, &dir, &pinned, rows).is_err());
        pinned["manual"]["template_sha256"] = json!(receipt::hash_bytes(template.as_bytes()));
        correspondence(&sdk, &dir, &pinned, rows)?;
        let mut changed = rows.clone();
        changed[0]["safety"] = json!("Idempotent");
        assert!(correspondence(&sdk, &dir, &pinned, &changed).is_err());
        for name in [
            "BoundSafety.cfg",
            "BoundWorkflow.tla",
            GUARD,
            "TaktManualGuard.cfg",
        ] {
            let path = dir.join(name);
            let original = fs::read(&path)?;
            fs::write(&path, "edited")?;
            assert!(correspondence(&sdk, &dir, &pinned, rows).is_err());
            fs::write(path, original)?;
        }
        Ok(())
    }

    #[test]
    fn reject_changed_runner_before_launch_even_with_a_passing_report() -> Result<()> {
        let out = tempfile::tempdir()?;
        let checkout = out.path().join("checkout");
        inputs::export(out.path())?;
        inputs::export(&checkout)?;
        let sdk = out.path().join("verification");
        let pinned = manifest(&sdk)?;
        fs::write(
            checkout.join("verification/tools/takt_retry.py"),
            "print('PASS')",
        )?;
        fs::write(checkout.join("report.json"), r#"{"status":"bounded"}"#)?;
        let error = sources(&checkout, &checkout.join(TAKT), &sdk, &pinned).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("producer differs from CLI at tools/takt_retry.py")
        );
        Ok(())
    }
}
