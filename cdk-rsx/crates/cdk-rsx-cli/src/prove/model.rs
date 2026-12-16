//! Model-only and finite native comparisons do not need a build manifest.
//! Always run the tools shipped in this CLI with the corresponding libraries.
use super::inputs;
use crate::project;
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
    Export { path: PathBuf },
    /// Explore a finite design with TLC. Without --model, run the kit's controls.
    Check {
        #[command(flatten)]
        run: Run,
        /// Top-level .tla file with sibling application modules.
        #[arg(long)]
        model: Option<PathBuf>,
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
        #[arg(long, conflicts_with_all = ["model", "native", "module"])]
        example: bool,
        /// TLA+ module defining GraphInitial, GraphStep and the other graph operators.
        #[arg(long, required_unless_present = "example", requires = "native")]
        model: Option<PathBuf>,
        /// Additional app module to stage beside the graph. Repeatable.
        #[arg(long)]
        module: Vec<PathBuf>,
        /// Hash this app source or other input before and after the run. Repeatable.
        #[arg(long, requires = "model")]
        input: Vec<PathBuf>,
        /// Require a reachable outcome such as a business refusal. Repeatable.
        #[arg(long, value_parser = ["commit", "refusal", "busy", "trap"])]
        require_outcome: Vec<String>,
        /// Minimum reachable states. Use 1 for intentionally unchanged state.
        #[arg(long, default_value_t = 2, value_parser = clap::value_parser!(u32).range(1..))]
        min_states: u32,
        /// Native command and arguments, executed in the caller's working directory.
        #[arg(last = true, num_args = 1..)]
        native: Vec<OsString>,
    },
}

fn execute(run: Run, tool: &str, args: Vec<OsString>) -> Result<()> {
    let dir = tempfile::tempdir()?;
    inputs::export(dir.path())?;
    let status = process::Command::new("python3")
        .args(["-B", "-E", "-s"])
        .arg(dir.path().join("verification/tools").join(tool))
        .arg("--jar")
        .arg(&run.tlc_jar)
        .arg("--output")
        .arg(&run.out_dir)
        .args(args)
        .status()
        .context("start packaged model runner with Python 3.11 or newer")?;
    inputs::verify_export(dir.path())?;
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
        Command::Export { path } => project::populate_directory(&path, |stage| {
            inputs::export(stage)?;
            inputs::verify_export(stage)
        }),
        Command::Check {
            run,
            model,
            config,
            witness,
        } => {
            let mut args = vec![];
            if let Some(model) = model {
                args.extend(["--model".into(), model.into_os_string()]);
            }
            if let Some(config) = config {
                args.extend(["--config".into(), config.into_os_string()]);
            }
            for name in witness {
                args.extend(["--witness".into(), name.into()]);
            }
            execute(run, "app_kit.py", args)
        }
        Command::Compare {
            run,
            model,
            module,
            input,
            require_outcome,
            min_states,
            native,
            example,
        } => {
            let mut args = vec!["--min-states".into(), min_states.to_string().into()];
            for kind in require_outcome {
                args.extend(["--require-outcome".into(), kind.into()]);
            }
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
            execute(run, "reducer_graph.py", args)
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
        run(Command::Export { path: sdk.clone() })?;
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
        assert!(parse(&["--example", "--", "test"]).is_err());
        assert!(parse(&["--model", "App.tla"]).is_err());
        assert!(parse(&["--model", "App.tla", "--min-states", "0", "--", "test"]).is_err());
        assert!(parse(&["--model", "App.tla", "--min-states", "1", "--", "test"]).is_ok());
        assert!(parse(&["--model", "App.tla", "--", "cargo", "test", "--offline"]).is_ok());
    }
}
