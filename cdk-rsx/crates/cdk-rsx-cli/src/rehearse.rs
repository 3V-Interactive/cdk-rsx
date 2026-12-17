use crate::{preflight, receipt};
use anyhow::{Context, Result, ensure};
use clap::Args;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, btree_map::Entry},
    env, fs,
    path::PathBuf,
    process::{Command, Stdio},
};

#[derive(Args)]
pub(crate) struct TestOptions {
    /// Completed build manifest for the fresh install.
    #[arg(long)]
    artifact: PathBuf,
    #[command(flatten)]
    local: LocalOptions,
}

#[derive(Args)]
pub(crate) struct UpgradeOptions {
    /// Completed build manifest for the installed source.
    #[arg(long)]
    baseline: PathBuf,
    /// Completed build manifest for each successor, in upgrade order.
    #[arg(long, required = true)]
    candidate: Vec<PathBuf>,
    #[command(flatten)]
    local: LocalOptions,
    /// Required error text for a single deliberately rejected KEEP.
    #[arg(long, value_parser = clap::builder::NonEmptyStringValueParser::new())]
    expect_rejection: Option<String>,
}

#[derive(Args)]
struct LocalOptions {
    /// App-owned .mjs scenario exporting seed and, for KEEP, verify or rollback.
    #[arg(long)]
    scenario: PathBuf,
    /// Fresh JSON report, including on failure after the runner starts.
    #[arg(long)]
    output: PathBuf,
    /// Local PocketIC executable. Defaults to POCKET_IC_BIN.
    #[arg(long)]
    pocket_ic: Option<PathBuf>,
}

fn image(completed: &preflight::CompletedOutputs) -> Result<Value> {
    let mut files = serde_json::Map::new();
    for suffix in [
        "wasm",
        "wire.json",
        "wire.ts",
        "wire.runtime.mjs",
        "wire.codec.mjs",
    ] {
        files.insert(suffix.to_owned(), json!(completed.output(suffix)?));
    }
    Ok(json!({"manifest": completed.manifest_record, "files": files}))
}

pub(crate) fn test(options: TestOptions) -> Result<()> {
    let runner = Runner::new(options.local)?;
    let artifact =
        preflight::artifact(&options.artifact, false).context("invalid test artifact")?;
    runner.run(image(&artifact.completed)?, None, None)
}

pub(crate) fn upgrade(options: UpgradeOptions) -> Result<()> {
    ensure!(
        options.expect_rejection.is_none() || options.candidate.len() == 1,
        "--expect-rejection requires exactly one --candidate"
    );
    let runner = Runner::new(options.local)?;
    let baseline_path = options
        .baseline
        .canonicalize()
        .context("invalid KEEP baseline")?;
    let baseline = preflight::artifact(&baseline_path, false).context("invalid KEEP baseline")?;
    let mut artifacts = BTreeMap::from([(baseline_path.clone(), baseline)]);
    let mut previous = baseline_path.clone();
    let mut steps = Vec::new();
    for candidate in &options.candidate {
        let path = candidate.canonicalize().context("invalid KEEP candidate")?;
        if let Entry::Vacant(slot) = artifacts.entry(path.clone()) {
            slot.insert(preflight::artifact(&path, false).context("invalid KEEP candidate")?);
        }
        let candidate = &artifacts[&path];
        steps.push(json!({
            "preflight": preflight::compare(&artifacts[&previous], candidate),
            "image": image(&candidate.completed)?,
        }));
        previous = path;
    }
    runner.run(
        image(&artifacts[&baseline_path].completed)?,
        Some(steps),
        options.expect_rejection,
    )
}

struct Runner {
    scenario: receipt::FileRecord,
    binary: receipt::FileRecord,
    output: PathBuf,
}

impl Runner {
    fn new(options: LocalOptions) -> Result<Self> {
        let scenario = options
            .scenario
            .canonicalize()
            .context("resolve scenario")?;
        ensure!(
            scenario.is_file() && scenario.extension().is_some_and(|ext| ext == "mjs"),
            "--scenario must name a .mjs module"
        );
        let binary = options
            .pocket_ic
            .or_else(|| env::var_os("POCKET_IC_BIN").map(PathBuf::from))
            .context("set POCKET_IC_BIN or pass --pocket-ic with a local PocketIC executable")?;
        Ok(Self {
            scenario: receipt::record(&scenario)?,
            binary: receipt::record(&binary)?,
            output: std::path::absolute(options.output)?,
        })
    }

    fn run(
        self,
        baseline: Value,
        steps: Option<Vec<Value>>,
        expected_rejection: Option<String>,
    ) -> Result<()> {
        let action = if steps.is_some() {
            "KEEP rehearsal"
        } else {
            "fresh-install test"
        };
        let inputs = json!({
            "baseline": baseline, "steps": steps, "scenario": self.scenario,
            "binary": self.binary, "output": self.output, "expectedRejection": expected_rejection,
        });
        let input = tempfile::NamedTempFile::new()?;
        fs::write(input.path(), serde_json::to_vec(&inputs)?)?;
        // Resolve Node in the scenario directory. The runner reports an
        // unsupported version after opening its structured result.
        let status = Command::new("node")
            .args([
                "--input-type=module",
                "--eval",
                concat!(
                    include_str!(env!("CDK_RSX_STRICT_TICK")),
                    "\n",
                    include_str!("../assets/graph.mjs"),
                    "\n",
                    include_str!("../assets/rehearse.mjs"),
                ),
                "--",
            ])
            .arg(input.path())
            .current_dir(
                self.scenario
                    .path
                    .parent()
                    .context("scenario has no parent directory")?,
            )
            .stdin(Stdio::null())
            .status()
            .with_context(|| {
                format!("start the local {action} (Node.js 24 or newer is required)")
            })?;
        ensure!(status.success(), "local {action} exited with {status}");
        Ok(())
    }
}
