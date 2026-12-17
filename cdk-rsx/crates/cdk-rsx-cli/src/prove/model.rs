//! Model-only and finite native comparisons do not need a build manifest.
//! Always run the tools shipped in this CLI with the corresponding libraries.
use super::{inputs, installed};
use crate::{compat, project, receipt};
use anyhow::{Context, Result, ensure};
use clap::{Args, Subcommand};
use std::{ffi::OsString, fs, path::PathBuf, process};

#[derive(Args)]
pub(crate) struct Run {
    /// Pinned TLA+ tools 1.7.4 jar.
    #[arg(long)]
    tlc_jar: PathBuf,
    /// Fresh directory for results and counterexamples.
    #[arg(long)]
    out_dir: PathBuf,
}

#[derive(Subcommand)]
pub(crate) enum Command {
    /// Create an editable marketplace design in a new directory.
    Init { path: PathBuf },
    /// Write the packaged verification library for IDEs and standalone tools.
    Export {
        path: PathBuf,
        /// Include an optional token standard family and its examples. Repeatable.
        #[arg(long, value_parser = inputs::standard_names())]
        standard: Vec<String>,
    },
    /// Explore a finite design with TLC. Without --model, run the kit's controls.
    Check {
        #[command(flatten)]
        run: Run,
        /// Top-level .tla file with sibling application modules.
        #[arg(long)]
        model: Option<PathBuf>,
        /// Make an optional token standard family available to the model. Repeatable.
        #[arg(long, requires = "model", value_parser = inputs::standard_names())]
        standard: Vec<String>,
        /// Also stage this app module from outside the model directory. Repeatable.
        #[arg(long, requires = "model")]
        module: Vec<PathBuf>,
        /// Defaults to the .cfg beside the selected model.
        #[arg(long, requires = "model")]
        config: Option<PathBuf>,
        /// Require a reachable state by refuting this Never… invariant. Repeatable.
        #[arg(long, requires = "model")]
        witness: Vec<String>,
    },
    /// Compare a finite model with a trusted native command after --.
    Compare {
        #[command(flatten)]
        run: Run,
        /// Run the shipped bank example and its faulty variants.
        #[arg(long, conflicts_with_all = ["model", "native", "module", "standard"])]
        example: bool,
        /// TLA+ module defining GraphInitial, GraphStep and the other graph operators.
        #[arg(long, required_unless_present = "example", requires = "native")]
        model: Option<PathBuf>,
        /// Make an optional token standard family available to the model. Repeatable.
        #[arg(long, requires = "model", value_parser = inputs::standard_names())]
        standard: Vec<String>,
        /// Additional app module to stage beside the graph. Repeatable.
        #[arg(long)]
        module: Vec<PathBuf>,
        /// Hash this app source or other input before and after the run. Repeatable.
        #[arg(long, requires = "model")]
        input: Vec<PathBuf>,
        /// Require this outcome in the graph and any installed path. Repeatable.
        #[arg(long, value_parser = ["commit", "refusal", "busy", "trap"])]
        require_outcome: Vec<String>,
        /// Minimum reachable model states. Use 1 for intentionally unchanged state.
        #[arg(long, default_value_t = 2, value_parser = clap::value_parser!(u32).range(1..))]
        min_states: u32,
        /// Compare an installed path as well. Use the same CLI that built the image.
        #[arg(long, requires_all = ["model", "input", "installed_scenario"])]
        build_manifest: Option<PathBuf>,
        /// Build-pinned .mjs calling observeGraph on a fresh install. Set POCKET_IC_BIN.
        #[arg(long, requires = "build_manifest")]
        installed_scenario: Option<PathBuf>,
        /// Keep build verification offline. Pass Cargo options separately after --.
        #[arg(long, requires = "build_manifest")]
        offline: bool,
        /// Native command and arguments, executed in the caller's working directory.
        #[arg(last = true, num_args = 1..)]
        native: Vec<OsString>,
    },
}

fn execute(run: Run, tool: &str, standards: &[String], args: Vec<OsString>) -> Result<()> {
    let dir = tempfile::tempdir()?;
    inputs::export_models(dir.path(), standards)?;
    let status = process::Command::new("python3")
        .args(["-B", "-E", "-s"])
        .arg(dir.path().join("verification/tools").join(tool))
        .arg("--jar")
        .arg(&run.tlc_jar)
        .arg("--output")
        .arg(&run.out_dir)
        .args(standards.iter().flat_map(|id| ["--standard", id.as_str()]))
        .args(args)
        .status()
        .context("start packaged model runner with Python 3.11 or newer")?;
    inputs::verify_models(dir.path(), standards)?;
    ensure!(
        status.success(),
        "model runner failed ({status}). See {}",
        run.out_dir.display()
    );
    Ok(())
}

pub(crate) fn notice_example(app: &std::path::Path) -> Result<()> {
    let dir = app.join("proof");
    fs::create_dir(&dir)?;
    for file in [
        "NoticeRules.tla",
        "Notices.tla",
        "Notices.cfg",
        "notices.rs",
        "reducer_graph.rs",
    ] {
        fs::write(
            dir.join(file),
            inputs::asset(&format!("proofs/reducer-graph/{file}"))?,
        )?;
    }
    Ok(())
}

pub(crate) fn run(command: Command) -> Result<()> {
    match &command {
        Command::Check { standard, .. }
        | Command::Compare { standard, .. }
        | Command::Export { standard, .. } => inputs::validate_standards(standard)?,
        Command::Init { .. } => {}
    }
    match command {
        Command::Init { path } => {
            project::populate_directory(&path, |stage| {
                for file in ["Market.tla", "MarketReducers.tla", "Market.cfg"] {
                    fs::write(
                        stage.join(file),
                        inputs::asset(&format!("proofs/app-kit/{file}"))?,
                    )?;
                }
                Ok(())
            })?;
            println!(
                "Created {}. Check with --model {} --witness NeverSettled",
                path.display(),
                path.join("Market.tla").display()
            );
            Ok(())
        }
        Command::Export { path, standard } => project::populate_directory(&path, |stage| {
            inputs::export_models(stage, &standard)?;
            inputs::verify_models(stage, &standard)
        }),
        Command::Check {
            run,
            model,
            standard,
            module,
            config,
            witness,
        } => {
            let mut args = vec![];
            if let Some(model) = model {
                args.extend(["--model".into(), model.into_os_string()]);
            }
            for path in module {
                args.extend(["--module".into(), path.into_os_string()]);
            }
            if let Some(config) = config {
                args.extend(["--config".into(), config.into_os_string()]);
            }
            for name in witness {
                args.extend(["--witness".into(), name.into()]);
            }
            execute(run, "app_kit.py", &standard, args)
        }
        Command::Compare {
            mut run,
            mut model,
            standard,
            mut module,
            mut input,
            require_outcome,
            min_states,
            native,
            example,
            build_manifest,
            installed_scenario,
            offline,
        } => {
            let mut args = vec!["--min-states".into(), min_states.to_string().into()];
            for kind in require_outcome {
                args.extend(["--require-outcome".into(), kind.into()]);
            }
            let installation = if let Some(path) = build_manifest {
                let build = inputs::Build::from_manifest(&path, offline)?;
                for file in model.iter_mut().chain(&mut module).chain(&mut input) {
                    *file = build.source(file)?.path.clone();
                }
                let scenario = build.source(&installed_scenario.context("missing scenario")?)?;
                let binary = installed::binary()?;
                fs::create_dir_all(run.out_dir.parent().context("invalid result path")?)?;
                fs::create_dir(&run.out_dir).context("use a fresh --out-dir")?;
                let out = run.out_dir.canonicalize()?;
                let result = installed::run_test(&build, scenario, &binary, &out, 300)?;
                ensure!(
                    result["graph"].is_object(),
                    "scenario must await observeGraph"
                );
                build.verify()?;
                let test = receipt::record(&out.join("installed-test.json"))?;
                args.extend([
                    "--installed-report".into(),
                    test.path.clone().into_os_string(),
                ]);
                run.out_dir = out.join("comparison");
                Some((out, build, binary, test))
            } else {
                None
            };
            if example {
                args.push("--example".into());
            } else {
                let model = model.context("select --model or --example")?;
                args.extend(["--model".into(), model.into_os_string()]);
                for path in module {
                    args.extend(["--module".into(), path.into_os_string()]);
                }
                for path in input {
                    args.extend(["--input".into(), path.into_os_string()]);
                }
                args.push("--".into());
                args.extend(native);
            }
            let status = execute(run, "reducer_graph.py", &standard, args);
            if let Some((out, build, binary, test)) = installation {
                // A native driver is trusted code. Still detect changed inputs
                // and keep partial results out of the combined report.
                build.verify()?;
                ensure!(
                    receipt::record(&test.path)? == test
                        && receipt::record(&binary.path)? == binary,
                    "installed evidence changed during comparison"
                );
                let path = out.join("comparison/pending.json");
                if path.is_file() {
                    let mut result = compat::load_document(&path)?;
                    ensure!(
                        (status.is_ok()
                            && result["status"] == "pending"
                            && result["installed"]["status"] == "matched")
                            || (status.is_err()
                                && matches!(
                                    result["status"].as_str(),
                                    Some("refuted" | "unresolved")
                                )),
                        "incomplete installed comparison"
                    );
                    if status.is_ok() {
                        result["status"] = "bounded".into();
                    }
                    result["installation"] = serde_json::json!({
                        "manifest": build.completed.manifest_record,
                        "wasmSha256": build.completed.output("wasm")?.sha256,
                        "scenario": compat::load_document(&test.path)?["scenario"],
                        "pocketIc": binary,
                        "receipt": test,
                    });
                    receipt::write_json(&out.join("report.json"), &result)?;
                    if status.is_ok() {
                        println!(
                            "Matched {} installed steps on {} distinct transitions. See {}",
                            result["installed"]["steps"],
                            result["installed"]["distinctTransitions"],
                            out.join("report.json").display()
                        );
                    }
                } else {
                    ensure!(status.is_err(), "missing comparison report");
                }
            }
            status
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn design_and_export_use_the_same_packaged_inputs() -> Result<()> {
        let root = tempfile::tempdir()?;
        let path = root.path().join("proof");
        run(Command::Init { path: path.clone() })?;
        let sdk = root.path().join("sdk");
        run(Command::Export {
            path: sdk.clone(),
            standard: vec![],
        })?;
        assert!(!sdk.join("verification/standards").exists());
        for file in ["Market.tla", "MarketReducers.tla", "Market.cfg"] {
            assert_eq!(
                fs::read(path.join(file))?,
                fs::read(sdk.join("verification/proofs/app-kit").join(file))?
            );
        }
        fs::write(path.join("Market.tla"), "my changes")?;
        assert!(run(Command::Init { path: path.clone() }).is_err());
        assert_eq!(fs::read_to_string(path.join("Market.tla"))?, "my changes");
        Ok(())
    }

    #[test]
    fn optional_standards_are_separate_and_require_a_model() -> Result<()> {
        let root = tempfile::tempdir()?;
        let path = root.path().join("kit");
        let export = |names| {
            run(Command::Export {
                path: path.clone(),
                standard: names,
            })
        };
        assert!(export(vec!["icrc".into(), "icrc".into()]).is_err());
        assert!(!path.exists());
        export(vec!["icrc".into()])?;
        let group = path.join("verification/standards/icrc");
        assert!(group.join("examples/LedgerDesk.cfg").is_file());
        assert!(group.join("modules.toml").is_file());
        fs::write(group.join("ICRCLedger.tla"), "changed")?;
        assert!(inputs::verify_models(&path, &["icrc".into()]).is_err());
        let args = [
            "cdk-rsx",
            "model",
            "check",
            "--tlc-jar",
            "tools.jar",
            "--out-dir",
            "result",
        ];
        let parse = |extra: &[&str]| crate::Cli::try_parse_from(args.iter().chain(extra));
        assert!(parse(&["--standard", "icrc"]).is_err());
        assert!(parse(&["--model", "App.tla", "--standard", "unknown"]).is_err());
        assert!(
            parse(&[
                "--model",
                "App.tla",
                "--standard",
                "icrc",
                "--module",
                "Peer.tla"
            ])
            .is_ok()
        );
        Ok(())
    }

    #[test]
    fn compare_requires_an_explicit_native_command_or_the_example() {
        let args = [
            "cdk-rsx",
            "model",
            "compare",
            "--tlc-jar",
            "tools.jar",
            "--out-dir",
            "result",
        ];
        let parse = |extra: &[&str]| crate::Cli::try_parse_from(args.iter().chain(extra));
        assert!(parse(&["--example"]).is_ok());
        assert!(parse(&["--example", "--standard", "icrc"]).is_err());
        assert!(parse(&["--model", "App.tla", "--standard", "icrc", "--", "test"]).is_ok());
        assert!(parse(&["--example", "--", "test"]).is_err());
        assert!(parse(&["--model", "App.tla"]).is_err());
        assert!(parse(&["--model", "App.tla", "--min-states", "0", "--", "test"]).is_err());
        assert!(parse(&["--model", "App.tla", "--min-states", "1", "--", "test"]).is_ok());
        assert!(parse(&["--model", "App.tla", "--", "cargo", "test", "--offline"]).is_ok());
        let graph = ["--model", "App.tla", "--input", "driver.rs"];
        for half in [
            ["--build-manifest", "app.json"],
            ["--installed-scenario", "test.mjs"],
        ] {
            assert!(parse(&[&graph[..], &half, &["--", "test"]].concat()).is_err());
        }
        let installed = [
            "--build-manifest",
            "app.json",
            "--installed-scenario",
            "test.mjs",
            "--offline",
            "--",
            "test",
        ];
        assert!(parse(&[&graph[..], &installed].concat()).is_ok());
        assert!(parse(&[&graph[..2], &installed].concat()).is_err());
    }
}
