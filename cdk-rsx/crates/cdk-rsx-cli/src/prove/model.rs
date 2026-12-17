//! Model-only and finite native comparisons do not need a build manifest.
//! Always run the tools shipped in this CLI with the corresponding libraries.
use super::{
    inputs::{self, ModelKit},
    installed,
};
use crate::{compat, project, receipt};
use anyhow::{Context, Result, ensure};
use clap::{Args, Subcommand};
use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process,
};

#[derive(Args)]
pub(crate) struct Run {
    /// Proof environment. See 'cdk-rsx model targets' for capabilities.
    #[arg(long, default_value = inputs::DEFAULT_TARGET, value_parser = inputs::target_names())]
    target: String,
    /// Pinned TLA+ tools 1.7.4 jar.
    #[arg(long)]
    tlc_jar: PathBuf,
    /// Fresh directory for results and counterexamples.
    #[arg(long)]
    out_dir: PathBuf,
}

#[derive(Subcommand)]
pub(crate) enum Command {
    /// List proof environments, starter models, standards and installed support.
    Targets {
        /// Emit the default and target metadata as JSON.
        #[arg(long)]
        json: bool,
    },
    /// Create the selected target's editable starter in a new directory.
    Init {
        path: PathBuf,
        #[arg(long, default_value = inputs::DEFAULT_TARGET, value_parser = inputs::target_names())]
        target: String,
    },
    /// Write one target's verification library for IDEs and standalone tools.
    Export {
        path: PathBuf,
        #[arg(long, default_value = inputs::DEFAULT_TARGET, value_parser = inputs::target_names())]
        target: String,
        /// Include an optional token standard family and its examples. Repeatable.
        #[arg(long, value_parser = inputs::standard_names())]
        standard: Vec<String>,
    },
    /// Explore a finite design with TLC. Without --model, check the selected starter.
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
        /// Compare an installed IC path as well. Use the same CLI that built the image.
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

fn execute(run: Run, tool: &str, kit: &ModelKit<'_>, args: Vec<OsString>) -> Result<()> {
    let dir = tempfile::tempdir()?;
    kit.export(dir.path())?;
    let status = process::Command::new("python3")
        .args(["-B", "-E", "-s"])
        .arg(dir.path().join("verification/tools").join(tool))
        .args(["--target", kit.target.id])
        .arg("--jar")
        .arg(&run.tlc_jar)
        .arg("--output")
        .arg(&run.out_dir)
        .args(
            kit.standards
                .iter()
                .flat_map(|id| ["--standard", id.as_str()]),
        )
        .args(args)
        .status()
        .context("start packaged model runner with Python 3.11 or newer")?;
    kit.verify(dir.path())?;
    ensure!(
        status.success(),
        "model runner failed ({status}). See {}",
        run.out_dir.display()
    );
    Ok(())
}

pub(crate) fn notice_example(app: &Path) -> Result<()> {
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

fn starter_name(file: &str) -> &str {
    // The catalog uses slash-separated paths and checks basename collisions.
    file.rsplit_once('/').map_or(file, |(_, name)| name)
}

fn list_targets(json: bool) -> Result<()> {
    if json {
        let catalog =
            serde_json::json!({"default": inputs::DEFAULT_TARGET, "targets": inputs::TARGETS});
        println!("{}", serde_json::to_string_pretty(&catalog)?);
    } else {
        for target in inputs::TARGETS {
            let default = if target.id == inputs::DEFAULT_TARGET {
                " (default)"
            } else {
                ""
            };
            println!("{}{default}  {}", target.id, target.description);
            println!(
                "  starter {}  witness {}  standards {}  installed {}",
                starter_name(target.starter[0]),
                target.witness,
                if target.standards.is_empty() {
                    "none".into()
                } else {
                    target.standards.join(", ")
                },
                if target.installed { "yes" } else { "no" }
            );
        }
    }
    Ok(())
}

pub(crate) fn run(command: Command) -> Result<()> {
    match command {
        Command::Targets { json } => list_targets(json),
        Command::Init { path, target } => {
            let target = ModelKit::select(&target, &[], false)?.target;
            project::populate_directory(&path, |stage| {
                for file in target.starter {
                    fs::write(stage.join(starter_name(file)), inputs::asset(file)?)?;
                }
                Ok(())
            })?;
            println!(
                "Created {}. Check with --target {} --model {} --witness {}",
                path.display(),
                target.id,
                path.join(starter_name(target.starter[0])).display(),
                target.witness
            );
            Ok(())
        }
        Command::Export {
            path,
            target,
            standard,
        } => {
            let kit = ModelKit::select(&target, &standard, false)?;
            project::populate_directory(&path, |stage| kit.export(stage))
        }
        Command::Check {
            run,
            model,
            standard,
            module,
            config,
            witness,
        } => {
            let kit = ModelKit::select(&run.target, &standard, false)?;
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
            execute(run, "app_kit.py", &kit, args)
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
            let kit = ModelKit::select(&run.target, &standard, build_manifest.is_some())?;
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
            let status = execute(run, "reducer_graph.py", &kit, args);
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
                        result["target"] == kit.target.id,
                        "wrong target in installed comparison"
                    );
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
        for target in inputs::TARGETS {
            let path = root.path().join(target.id);
            let init = || {
                run(Command::Init {
                    path: path.clone(),
                    target: target.id.into(),
                })
            };
            init()?;
            let sdk = root.path().join(format!("{}-sdk", target.id));
            run(Command::Export {
                path: sdk.clone(),
                target: target.id.into(),
                standard: vec![],
            })?;
            let library = sdk.join("verification");
            assert!(!library.join("standards").exists());
            assert!(library.join("proofs/app-kit/Rechain.tla").is_file());
            assert!(library.join("contracts/targets.toml").is_file());
            let marker = library.join("contracts/selected-target.txt");
            assert_eq!(fs::read_to_string(&marker)?, format!("{}\n", target.id));
            assert_eq!(fs::read_dir(&path)?.count(), target.starter.len());
            for file in target.starter {
                assert_eq!(
                    fs::read(path.join(Path::new(file).file_name().unwrap()))?,
                    fs::read(library.join(file))?
                );
            }
            let model = path.join(starter_name(target.starter[0]));
            fs::write(&model, "my changes")?;
            assert!(init().is_err());
            assert_eq!(fs::read_to_string(model)?, "my changes");
            let kit = ModelKit::select(target.id, &[], false)?;
            fs::write(library.join("tools/extra.py"), "unexpected")?;
            assert!(kit.verify(&sdk).is_err());
            fs::remove_file(library.join("tools/extra.py"))?;
            fs::write(&marker, "other\n")?;
            assert!(kit.verify(&sdk).is_err());
        }
        Ok(())
    }

    #[test]
    fn portable_kit_excludes_ic_and_rejects_installed_comparison_before_loading_build() -> Result<()>
    {
        let root = tempfile::tempdir()?;
        let kit = ModelKit::select("portable", &[], false)?;
        kit.export(root.path())?;
        let library = root.path().join("verification");
        for path in [
            "targets/ic",
            "proofs/ic-protocol",
            "tools/ic_protocol.py",
            "proofs/async-delivery/ICCall.tla",
            "contracts/sdk.json",
            "standards",
        ] {
            assert!(!library.join(path).exists(), "unexpected {path}");
        }
        let path = root.path().join("result");
        let invalid = run(Command::Export {
            path: path.clone(),
            target: "portable".into(),
            standard: vec!["icrc".into()],
        });
        assert!(
            invalid
                .unwrap_err()
                .to_string()
                .contains("does not support model standard")
        );
        let cli = crate::Cli::try_parse_from([
            "cdk-rsx",
            "model",
            "compare",
            "--target",
            "portable",
            "--tlc-jar",
            "tools.jar",
            "--out-dir",
            path.to_str().unwrap(),
            "--model",
            "App.tla",
            "--input",
            "driver.rs",
            "--build-manifest",
            "missing.json",
            "--installed-scenario",
            "test.mjs",
            "--",
            "test",
        ])?;
        let crate::Operation::Model { command } = cli.command else {
            unreachable!()
        };
        assert!(
            run(command)
                .unwrap_err()
                .to_string()
                .contains("does not support installed")
        );
        assert!(!path.exists());
        Ok(())
    }

    #[test]
    fn target_selection_defaults_to_ic_and_keeps_prove_ic_only() -> Result<()> {
        let cli = crate::Cli::try_parse_from(["cdk-rsx", "model", "init", "proof"])?;
        let crate::Operation::Model {
            command: Command::Init { target, .. },
        } = cli.command
        else {
            unreachable!()
        };
        assert_eq!(target, "ic");
        assert!(crate::Cli::try_parse_from(["cdk-rsx", "model", "targets", "--json"]).is_ok());
        assert!(
            crate::Cli::try_parse_from([
                "cdk-rsx", "model", "export", "dir", "--target", "missing"
            ])
            .is_err()
        );
        let args = [
            "cdk-rsx",
            "prove",
            "--build-manifest",
            "app.json",
            "--installed-scenario",
            "scenario.mjs",
            "--out-dir",
            "result",
        ];
        let parse = |extra: &[&str]| crate::Cli::try_parse_from(args.iter().chain(extra));
        assert!(parse(&[]).is_ok());
        assert!(parse(&["--target", "ic"]).is_ok());
        assert!(parse(&["--target", "portable"]).is_err());
        Ok(())
    }

    #[test]
    fn optional_standards_are_separate_and_require_a_model() -> Result<()> {
        let root = tempfile::tempdir()?;
        let path = root.path().join("kit");
        let export = |names| {
            run(Command::Export {
                path: path.clone(),
                target: "ic".into(),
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
        assert!(
            ModelKit::select("ic", &["icrc".into()], false)?
                .verify(&path)
                .is_err()
        );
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
