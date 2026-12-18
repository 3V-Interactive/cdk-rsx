//! Run trusted application plans out of process. Only embedded SDK code
//! supplies the runner. The app owns the plan and all business predicates.
use super::inputs;
use anyhow::{Context, Result, ensure};
use clap::Subcommand;
use std::{env, fs, path::PathBuf, process};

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
        /// Add only the plan skeleton to an existing design.
        #[arg(long)]
        manifest_only: bool,
    },
    /// Rerun a trusted app's proof/verification.toml commands from its root.
    Check {
        /// Run only the model and its deliberate faults, before building Rust.
        #[arg(long)]
        design_only: bool,
        /// Must be fresh. Defaults to a unique path under target/rsx-proof.
        #[arg(long)]
        out_dir: Option<PathBuf>,
        /// Path to the pinned TLA+ tools JAR. Defaults to TLC_JAR.
        #[arg(long)]
        tlc_jar: Option<PathBuf>,
        /// Local server. Defaults to POCKET_IC_BIN.
        #[arg(long)]
        pocket_ic: Option<PathBuf>,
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
        Command::Init { manifest_only } => {
            let path = PathBuf::from("proof");
            let plan = path.join("verification.toml");
            if manifest_only {
                use std::io::Write;
                ensure!(!path.is_symlink(), "proof must be an app directory");
                fs::create_dir_all(&path)?;
                let mut file = fs::File::create_new(&plan)?;
                file.write_all(b"version = 1\ninputs = [\"proof\"]\n\n# Add [[claim]] and [[check]] entries for your existing design.\n")?;
            } else {
                crate::project::populate_directory(&path, |stage| {
                    for name in ["verification.toml", "Vault.tla", "Vault.cfg", "Broken.cfg"] {
                        fs::write(
                            stage.join(name),
                            inputs::asset(&format!("contracts/workspace/{name}"))?,
                        )?;
                    }
                    Ok(())
                })?;
            }
            println!(
                "Edit {} for your app. Run cdk-rsx proof check --design-only before implementation.",
                plan.display()
            );
            Ok(())
        }
        Command::Check {
            design_only,
            out_dir,
            tlc_jar,
            pocket_ic,
            offline,
            compatibility_package_archives,
        } => {
            let dir = tempfile::tempdir()?;
            let script = dir.path().join("proof_workspace.py");
            fs::write(&script, inputs::asset("tools/proof_workspace.py")?)?;
            let mut runner = process::Command::new("python3");
            runner
                .args(["-B", "-I"])
                .arg(script)
                .arg("--cli")
                .arg(env::current_exe()?);
            if design_only {
                runner.arg("--design-only");
            }
            if offline {
                runner.arg("--offline");
            }
            for (name, value) in [
                ("--out-dir", out_dir),
                ("--tlc-jar", tlc_jar),
                ("--pocket-ic", pocket_ic),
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
