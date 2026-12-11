//! Portable, reviewed compatibility records produced by qualify-compat.py.

use crate::compat::{
    canonical_bytes, digest, parse_document, read_document_bytes, validate_aliases,
};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    path::{Component, Path, PathBuf},
};

const REGISTRY: &str = "cdk-rsx-compat-registry-v1";
const APPROVAL: &str = "cdk-rsx-compat-approval-v1";
const ALIASES: &str = "cdk-rsx-compat-aliases-v1";
const QUALIFICATION: &str = "cdk-rsx-compat-qualification-v1";
const REVIEW: &str = "cdk-rsx-compat-review-v1";
const MAX_ENTRIES: usize = 16_384;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Registry {
    format: String,
    qualifications: Vec<RegistryRow>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RegistryRow {
    aliases: String,
    sha256: String,
    approval: String,
    approval_sha256: String,
}

#[derive(Deserialize)]
struct FilePin {
    path: String,
    bytes: u64,
    sha256: String,
}

#[derive(Deserialize)]
struct Approval {
    format: String,
    status: String,
    aliases_sha256: String,
    qualification: FilePin,
    review: FilePin,
    artifacts: ArtifactPins,
    evidence: Vec<FilePin>,
}

#[derive(Deserialize)]
struct ArtifactPins {
    baseline_sha256: String,
    candidate_sha256: String,
    target: String,
}

#[derive(Deserialize)]
struct Qualification {
    format: String,
    status: String,
    aliases: FilePin,
    changes: Vec<Value>,
    artifacts: TestedArtifacts,
    candidate: Candidate,
}

#[derive(Deserialize)]
struct TestedArtifacts {
    baseline: FilePin,
    candidate: FilePin,
}

#[derive(Deserialize)]
struct Candidate {
    configuration: Configuration,
}

#[derive(Deserialize)]
struct Configuration {
    target: String,
}

#[derive(Deserialize)]
struct Review {
    format: String,
    reviewer: String,
    common_class_invariant: bool,
    scopes: Vec<Value>,
}

fn is_hash(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn referenced(
    base: &Path,
    name: &str,
    sha256: &str,
    bytes: Option<u64>,
    inputs: &mut BTreeSet<PathBuf>,
) -> Result<(PathBuf, Value)> {
    let relative = Path::new(name);
    ensure!(
        !name.is_empty()
            && relative
                .components()
                .all(|component| matches!(component, Component::Normal(_))),
        "registry record paths must be relative without traversal: {name}"
    );
    let path = base.join(relative);
    ensure!(
        path.canonicalize()
            .with_context(|| format!("resolve registry record {}", path.display()))?
            == path
            && path.is_file(),
        "registry record must be a regular file beneath its directory, without symlinks: {}",
        path.display()
    );
    let contents = read_document_bytes(&path)?;
    ensure!(
        is_hash(sha256)
            && sha256 == digest(&contents)
            && bytes.is_none_or(|len| len == contents.len() as u64),
        "compatibility evidence hash or size differs: {}",
        path.display()
    );
    let document = parse_document(&contents)
        .with_context(|| format!("invalid registry record {}", path.display()))?;
    inputs.insert(path.clone());
    Ok((path, document))
}

fn pinned(base: &Path, pin: &FilePin, inputs: &mut BTreeSet<PathBuf>) -> Result<Value> {
    Ok(referenced(base, &pin.path, &pin.sha256, Some(pin.bytes), inputs)?.1)
}

fn entries(aliases: &Value) -> Result<&Vec<Value>> {
    aliases["entries"]
        .as_array()
        .context("missing alias entries")
}

/// Read a locally trusted approval index and the exact records it pins. The
/// qualification verifier opens the historical test files before approval.
/// A normal build checks the portable attestation without those local files.
pub(crate) fn load(path: &Path) -> Result<(Value, Vec<PathBuf>)> {
    let root = path
        .canonicalize()
        .with_context(|| format!("resolve compatibility registry {}", path.display()))?;
    let base = root.parent().context("registry has no parent directory")?;
    ensure!(root.is_file(), "not a regular compatibility registry file");
    let registry = Registry::deserialize(parse_document(&read_document_bytes(&root)?)?)
        .context("invalid compatibility registry")?;
    ensure!(
        registry.format == REGISTRY,
        "invalid compatibility registry format"
    );
    ensure!(
        registry.qualifications.len() <= MAX_ENTRIES,
        "compatibility qualification bound exceeded"
    );
    let mut inputs = BTreeSet::from([root.clone()]);
    let mut merged = Vec::new();
    for row in registry.qualifications {
        let (_, payload) = referenced(base, &row.aliases, &row.sha256, None, &mut inputs)?;
        let aliases = validate_aliases(&payload)?;
        let (approval_path, document) =
            referenced(base, &row.approval, &row.approval_sha256, None, &mut inputs)?;
        let approval = Approval::deserialize(document).context("invalid compatibility approval")?;
        ensure!(
            approval.format == APPROVAL
                && approval.status == "approved"
                && approval.aliases_sha256 == row.sha256,
            "unapproved or mismatched compatibility qualification: {}",
            approval_path.display()
        );
        ensure!(
            !approval.evidence.is_empty()
                && approval
                    .evidence
                    .iter()
                    .all(|pin| !pin.path.is_empty() && is_hash(&pin.sha256)),
            "compatibility approval lacks valid evidence references"
        );
        let records = approval_path
            .parent()
            .context("approval has no parent directory")?;
        let report =
            Qualification::deserialize(pinned(records, &approval.qualification, &mut inputs)?)
                .context("invalid compatibility qualification")?;
        ensure!(
            report.format == QUALIFICATION
                && report.status == "passed"
                && report.aliases.sha256 == row.sha256,
            "compatibility qualification report did not pass or used different aliases"
        );
        let pins = &approval.artifacts;
        ensure!(
            matches!(
                pins.target.as_str(),
                "wasm32-unknown-unknown" | "wasm64-unknown-unknown"
            ) && is_hash(&pins.baseline_sha256)
                && is_hash(&pins.candidate_sha256)
                && report.artifacts.baseline.sha256 == pins.baseline_sha256
                && report.artifacts.candidate.sha256 == pins.candidate_sha256
                && report.candidate.configuration.target == pins.target,
            "qualification artifact pins differ from approval"
        );
        let changes = validate_aliases(&json!({"format": ALIASES, "entries": report.changes}))?;
        let changed = entries(&changes)?;
        let reviewed_payload: BTreeSet<_> =
            entries(&aliases)?.iter().map(canonical_bytes).collect();
        ensure!(
            !changed.is_empty()
                && changed.len() == report.changes.len()
                && changed
                    .iter()
                    .all(|entry| reviewed_payload.contains(&canonical_bytes(entry))),
            "qualification changes differ from approved aliases"
        );
        let review = Review::deserialize(pinned(records, &approval.review, &mut inputs)?)
            .context("invalid compatibility review")?;
        ensure!(
            review.format == REVIEW
                && !review.reviewer.trim().is_empty()
                && review.common_class_invariant
                && review.scopes.len() == report.changes.len(),
            "compatibility approval lacks explicit interpretation review"
        );
        for (reviewed, changed) in review.scopes.iter().zip(&report.changes) {
            let row = changed
                .as_object()
                .context("invalid changed compatibility row")?;
            ensure!(
                row.iter()
                    .all(|(key, value)| reviewed.get(key) == Some(value))
                    && [
                        "unchanged_read_interpretation",
                        "unchanged_write_interpretation"
                    ]
                    .iter()
                    .all(|key| reviewed[*key]
                        .as_str()
                        .is_some_and(|s| !s.trim().is_empty())),
                "compatibility interpretation review scope differs"
            );
        }
        let additions = entries(&aliases)?;
        ensure!(
            merged.len() + additions.len() <= MAX_ENTRIES,
            "compatibility entry bound exceeded"
        );
        merged.extend(additions.iter().cloned());
    }
    let aliases = validate_aliases(&json!({"format": ALIASES, "entries": merged}))?;
    Ok((aliases, inputs.into_iter().collect()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn write(base: &Path, name: &str, value: &Value) -> Result<Value> {
        let contents = canonical_bytes(value);
        fs::write(base.join(name), &contents)?;
        Ok(json!({"path": name, "bytes": contents.len(), "sha256": digest(&contents)}))
    }

    fn fixture(
        base: &Path,
        set_documents: impl FnOnce(&mut Value, &mut Value, &mut Value),
    ) -> Result<PathBuf> {
        let records = base.join("records");
        fs::create_dir(&records)?;
        let change = json!({
            "context": "1".repeat(64), "scope": "compiler/wasm64-unknown-unknown",
            "raw": "2".repeat(64), "identity": "3".repeat(64),
        });
        let aliases = write(
            &records,
            "aliases.json",
            &json!({"format": ALIASES, "entries": [change]}),
        )?;
        let baseline = "4".repeat(64);
        let candidate = "5".repeat(64);
        let target = "wasm64-unknown-unknown";
        let mut report = json!({
            "format": QUALIFICATION, "status": "passed", "aliases": aliases,
            "changes": [change],
            "artifacts": {
                "baseline": {"path": "/historical/baseline.wasm", "sha256": baseline, "bytes": 42},
                "candidate": {"path": "/historical/candidate.wasm", "sha256": candidate, "bytes": 43},
            },
            "candidate": {"configuration": {"target": target}, "compatibility_status": "candidate"},
        });
        let mut reviewed = change;
        reviewed["unchanged_read_interpretation"] = "Read the same retained contract".into();
        reviewed["unchanged_write_interpretation"] = "Write the same retained contract".into();
        let mut review = json!({
            "format": REVIEW, "reviewer": "test fixture", "common_class_invariant": true,
            "scopes": [reviewed],
        });
        let mut approval = json!({
            "format": APPROVAL, "status": "approved", "aliases_sha256": aliases["sha256"],
            "artifacts": {
                "baseline_sha256": baseline, "candidate_sha256": candidate, "target": target,
            },
            "evidence": [{"path": "/historical/run.log", "bytes": 1, "sha256": "6".repeat(64)}],
        });
        set_documents(&mut report, &mut review, &mut approval);
        approval["qualification"] = write(&records, "qualification.json", &report)?;
        approval["review"] = write(&records, "review.json", &review)?;
        let approval_pin = write(&records, "approval.json", &approval)?;
        write(
            base,
            "approved.json",
            &json!({
                "format": REGISTRY, "qualifications": [{
                    "aliases": "records/aliases.json", "sha256": aliases["sha256"],
                    "approval": "records/approval.json", "approval_sha256": approval_pin["sha256"],
                }],
            }),
        )?;
        Ok(base.join("approved.json"))
    }

    #[test]
    fn loads_portable_approval_and_snapshot_inputs() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let registry = fixture(dir.path(), |_, _, _| {})?;
        let (aliases, paths) = load(&registry)?;
        assert_eq!(entries(&aliases)?.len(), 1);
        assert_eq!(paths.len(), 5);
        assert!(
            paths
                .iter()
                .all(|path| path.starts_with(dir.path().canonicalize().unwrap()))
        );
        Ok(())
    }

    #[test]
    fn rejects_tampered_and_provisional_records() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let registry = fixture(dir.path(), |_, _, _| {})?;
        fs::write(dir.path().join("records/review.json"), "{}")?;
        assert!(
            load(&registry)
                .unwrap_err()
                .to_string()
                .contains("hash or size")
        );
        let dir = tempfile::tempdir()?;
        let registry = fixture(dir.path(), |_, _, approval| {
            approval["status"] = "candidate".into()
        })?;
        assert!(
            load(&registry)
                .unwrap_err()
                .to_string()
                .contains("unapproved")
        );
        let dir = tempfile::tempdir()?;
        let registry = fixture(dir.path(), |report, _, _| {
            report["status"] = "failed".into()
        })?;
        assert!(
            load(&registry)
                .unwrap_err()
                .to_string()
                .contains("did not pass")
        );
        Ok(())
    }

    #[test]
    fn rejects_unreviewed_or_unbound_changes() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let registry = fixture(dir.path(), |_, review, _| {
            review["scopes"][0]["unchanged_write_interpretation"] = " ".into();
        })?;
        assert!(
            load(&registry)
                .unwrap_err()
                .to_string()
                .contains("review scope")
        );
        let dir = tempfile::tempdir()?;
        let registry = fixture(dir.path(), |report, _, _| {
            report["changes"][0]["identity"] = "7".repeat(64).into();
        })?;
        assert!(
            load(&registry)
                .unwrap_err()
                .to_string()
                .contains("differ from approved aliases")
        );
        let dir = tempfile::tempdir()?;
        let registry = fixture(dir.path(), |_, _, approval| {
            approval["artifacts"]["candidate_sha256"] = "8".repeat(64).into();
        })?;
        assert!(
            load(&registry)
                .unwrap_err()
                .to_string()
                .contains("artifact pins differ")
        );
        Ok(())
    }

    #[test]
    fn rejects_path_traversal_and_duplicate_fields() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let registry = fixture(dir.path(), |_, _, _| {})?;
        let mut document = parse_document(&fs::read(&registry)?)?;
        document["qualifications"][0]["aliases"] = "records/../records/aliases.json".into();
        fs::write(&registry, canonical_bytes(&document))?;
        assert!(
            load(&registry)
                .unwrap_err()
                .to_string()
                .contains("without traversal")
        );
        fs::write(
            &registry,
            br#"{"format":"cdk-rsx-compat-registry-v1","qualifications":[],"qualifications":[]}"#,
        )?;
        assert!(
            load(&registry)
                .unwrap_err()
                .to_string()
                .contains("duplicate JSON field")
        );
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlink_escape_even_with_matching_hash() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let registry = fixture(dir.path(), |_, _, _| {})?;
        let external = tempfile::tempdir()?;
        let alias = dir.path().join("records/aliases.json");
        let target = external.path().join("aliases.json");
        fs::copy(&alias, &target)?;
        fs::remove_file(&alias)?;
        std::os::unix::fs::symlink(&target, &alias)?;
        assert!(
            load(&registry)
                .unwrap_err()
                .to_string()
                .contains("without symlinks")
        );
        Ok(())
    }
}
