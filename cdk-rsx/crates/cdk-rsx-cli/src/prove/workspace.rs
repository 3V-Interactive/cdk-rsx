//! Run trusted application plans out of process. Only embedded SDK code
//! supplies the runner. The app owns the plan and all business predicates.
use super::inputs;
use anyhow::{Context, Result, bail, ensure};
use clap::{Args, Subcommand};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process,
};

#[derive(Args)]
pub(crate) struct Selection {
    /// Select only the model and its deliberate faults, before building Rust.
    #[arg(long)]
    design_only: bool,
    /// Path to the pinned TLA+ tools JAR. Defaults to TLC_JAR.
    #[arg(long)]
    tlc_jar: Option<PathBuf>,
    /// Local server. Defaults to POCKET_IC_BIN.
    #[arg(long)]
    pocket_ic: Option<PathBuf>,
}

impl Selection {
    fn runner(self, dir: &Path, script: &str) -> Result<process::Command> {
        fs::write(
            dir.join("proof_workspace.py"),
            inputs::asset("tools/proof_workspace.py")?,
        )?;
        let mut runner = process::Command::new("python3");
        runner.args(["-B", "-I"]).arg(dir.join(script));
        if self.design_only {
            runner.arg("--design-only");
        }
        if let Some(jar) = self.tlc_jar {
            runner.arg("--tlc-jar").arg(jar);
        }
        if let Some(binary) = self.pocket_ic {
            runner.arg("--pocket-ic").arg(binary);
        }
        Ok(runner)
    }
}

#[derive(Subcommand)]
pub(crate) enum Command {
    /// Rerun versioned, native SDK scenarios against the app's selected dependencies.
    Contracts {
        #[arg(long)]
        build_manifest: PathBuf,
        /// Required SDK scenario family. Repeat for multiple prerequisites.
        #[arg(long, required = true)]
        require: Vec<String>,
        /// New directory for this check.
        #[arg(long)]
        out_dir: PathBuf,
    },
    /// Add an editable example in proof/, without overwriting existing files.
    Init {
        /// Proof environment for the example.
        #[arg(long, default_value = inputs::DEFAULT_TARGET, value_parser = inputs::target_names(), conflicts_with = "manifest_only")]
        target: String,
        /// Add only the plan skeleton to an existing design.
        #[arg(long)]
        manifest_only: bool,
    },
    /// Check SDK tool prerequisites for this plan without running application commands.
    Doctor {
        #[command(flatten)]
        selection: Selection,
        /// Print tool readiness and fixes as JSON.
        #[arg(long)]
        json: bool,
    },
    /// Rerun a trusted app's proof/verification.toml commands from its root.
    Check {
        #[command(flatten)]
        selection: Selection,
        /// Require workflow trace or installed step evidence for every claim.
        #[arg(long, conflicts_with = "design_only")]
        qualify: bool,
        /// Must be fresh. Defaults to a unique path under target/rsx-proof.
        #[arg(long)]
        out_dir: Option<PathBuf>,
        /// Pass --offline to SDK builds and workflow checks.
        #[arg(long)]
        offline: bool,
        /// Supply source archives for a staged registry build.
        #[arg(long)]
        compatibility_package_archives: Option<PathBuf>,
    },
}

pub(crate) fn run(command: Command) -> Result<()> {
    match command {
        Command::Contracts {
            build_manifest,
            require,
            out_dir,
        } => {
            let report = super::contracts::check(&build_manifest, &require, &out_dir)?;
            ensure!(
                report["status"] == "scenarios-checked",
                "SDK scenarios unresolved"
            );
            println!(
                "Native SDK scenarios checked. See {}",
                out_dir.join("report.json").display()
            );
            Ok(())
        }
        Command::Init {
            target,
            manifest_only,
        } => {
            let path = PathBuf::from("proof");
            let plan = path.join("verification.toml");
            if manifest_only {
                use std::io::Write;
                ensure!(!path.is_symlink(), "proof must be an app directory");
                fs::create_dir_all(&path)?;
                let mut file = fs::File::create_new(&plan)?;
                file.write_all(b"version = 1\ninputs = [\"proof\"]\n\n# Add [[claim]] and [[check]] entries for your existing design.\n")?;
            } else {
                let (folder, model, config) = match target.as_str() {
                    "ic" => ("contracts/workspace/ic", "Pickup.tla", "Pickup.cfg"),
                    "portable" => ("contracts/workspace", "Vault.tla", "Vault.cfg"),
                    _ => bail!("no proof starter for {target}, use --manifest-only"),
                };
                crate::project::populate_directory(&path, |stage| {
                    for name in ["verification.toml", model, config, "Broken.cfg"] {
                        fs::write(
                            stage.join(name),
                            inputs::asset(&format!("{folder}/{name}"))?,
                        )?;
                    }
                    Ok(())
                })?;
            }
            println!(
                "Edit {} for your app. Run cdk-rsx proof doctor --design-only and cdk-rsx proof check --design-only before implementation.",
                plan.display()
            );
            Ok(())
        }
        Command::Doctor { selection, json } => {
            let dir = tempfile::tempdir()?;
            for name in ["proof_doctor.py", "app_kit.toml", "kani.toml"] {
                fs::write(
                    dir.path().join(name),
                    inputs::asset(&format!("tools/{name}"))?,
                )?;
            }
            let mut runner = selection.runner(dir.path(), "proof_doctor.py")?;
            runner.arg("--toolchain").arg(crate::TOOLCHAIN);
            if json {
                runner.arg("--json");
            }
            let status = runner
                .status()
                .context("install Python 3.11+ as python3 on PATH")?;
            ensure!(status.success(), "proof prerequisites unresolved");
            Ok(())
        }
        Command::Check {
            selection,
            qualify,
            out_dir,
            offline,
            compatibility_package_archives,
        } => {
            let dir = tempfile::tempdir()?;
            let mut runner = selection.runner(dir.path(), "proof_workspace.py")?;
            runner.arg("--cli").arg(env::current_exe()?);
            if qualify {
                runner.arg("--qualify");
            }
            if offline {
                runner.arg("--offline");
            }
            for (name, value) in [
                ("--out-dir", out_dir),
                (
                    "--compatibility-package-archives",
                    compatibility_package_archives,
                ),
            ] {
                if let Some(value) = value {
                    runner.arg(name).arg(value);
                }
            }
            let status = runner
                .status()
                .context("start proof workspace (requires Python 3.11+)")?;
            ensure!(
                status.success(),
                "application checks did not pass ({status})"
            );
            Ok(())
        }
    }
}
