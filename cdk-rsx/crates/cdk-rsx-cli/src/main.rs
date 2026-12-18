use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use std::{env, path::PathBuf, process::ExitCode};

mod ashroot;
mod build;
mod cargo;
mod compat;
mod compat_registry;
mod preflight;
mod profile;
mod project;
mod prove;
mod receipt;
mod rehearse;
mod skills;
mod takt;
mod view;
mod wire;

const TOOLCHAIN: &str = "nightly-2026-10-15";

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Operation,
}

#[derive(Subcommand)]
enum Operation {
    /// Create a standalone application from a packaged example.
    New {
        path: PathBuf,
        #[arg(long, default_value = "quickstart")]
        example: project::Example,
        /// Install the matching SDK skills for this agent after creating the app.
        #[arg(long, value_enum)]
        agent: Option<project::Agent>,
    },
    /// Prepare installable Wasm, matching IC Wire clients, and build receipts.
    Build(build::Options),
    /// Design an app before building and compare it with native Rust.
    Model {
        #[command(subcommand)]
        command: prove::model::Command,
    },
    /// Create or rerun an app-owned verification plan.
    Proof {
        #[command(subcommand)]
        command: prove::workspace::Command,
    },
    /// Check a built Takt workflow or an installed application and its owner rules.
    Prove(prove::Options),
    /// Test a fresh local PocketIC install through the generated IC Wire client.
    Test(rehearse::TestOptions),
    /// Refresh Cargo.lock after editing dependencies, using the SDK's pinned Cargo.
    Lock {
        #[arg(long, default_value = "Cargo.toml")]
        manifest_path: PathBuf,
        #[arg(long)]
        offline: bool,
    },
    /// Print the path to a guide or example in the application's resolved package.
    Docs {
        package: String,
        /// File relative to the package root, e.g. docs/verify-history.mjs (default README.md).
        guide: Option<PathBuf>,
        #[command(flatten)]
        features: cargo::Features,
        #[arg(long, default_value = "Cargo.toml")]
        manifest_path: PathBuf,
        #[arg(long)]
        offline: bool,
    },
    /// Install agent skills from the application's resolved SDK package.
    Skills {
        #[command(subcommand)]
        command: SkillOperation,
    },
    /// Check inputs to a retained-memory upgrade.
    Upgrade {
        #[command(subcommand)]
        command: UpgradeOperation,
    },
    /// Verify the outputs and compiler policy of a completed build.
    Verify { manifest: PathBuf },
    /// View Takt workflows or check and scaffold with the app's locked generator.
    Takt(takt::Options),
    /// Inspect the installed IC Wire contract.
    Wire {
        #[command(subcommand)]
        command: WireOperation,
    },
    /// View a local profile or symbolize it against the exact built artifact.
    Profile {
        #[command(subcommand)]
        command: profile::ProfileCommand,
    },
    /// Run low-level Wasm inspection or client-generation commands.
    #[command(trailing_var_arg = true, after_help = cdk_rsx_wasm::COMMAND_HELP)]
    Tool {
        #[arg(required = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
}

#[derive(Subcommand)]
enum SkillOperation {
    Install {
        name: String,
        #[command(flatten)]
        features: cargo::Features,
        #[arg(long, value_enum)]
        agent: project::Agent,
        #[arg(long, default_value = "Cargo.toml")]
        manifest_path: PathBuf,
        #[arg(long)]
        offline: bool,
    },
    /// Synchronize SDK skills for the selected canister and feature set.
    Sync {
        #[arg(long, value_enum)]
        agent: project::Agent,
        #[arg(long, default_value = "Cargo.toml")]
        manifest_path: PathBuf,
        #[arg(short, long)]
        package: Option<String>,
        #[command(flatten)]
        features: cargo::Features,
        #[arg(long, default_value = build::WASM64, value_parser = [build::WASM64, build::WASM32])]
        wasm_target: String,
        #[arg(long)]
        offline: bool,
    },
}

#[derive(Subcommand)]
enum UpgradeOperation {
    /// Compare completed build receipts before a populated KEEP rehearsal.
    Preflight {
        #[arg(long)]
        baseline: PathBuf,
        #[arg(long)]
        candidate: PathBuf,
    },
    /// Run a populated KEEP rehearsal on local PocketIC.
    Rehearse(rehearse::UpgradeOptions),
}

#[derive(Subcommand)]
enum WireOperation {
    /// Export a deterministic IC Wire manifest from a verified build.
    Manifest { build_manifest: PathBuf },
}

fn run(operation: Operation) -> Result<ExitCode> {
    match operation {
        Operation::New {
            path,
            example,
            agent,
        } => {
            project::new(&path, TOOLCHAIN, example)?;
            if let Some(agent) = agent {
                skills::sync(
                    &path.join("Cargo.toml"),
                    None,
                    &[],
                    build::WASM64,
                    agent,
                    false,
                )
                .context("project created. To retry, run `cdk-rsx skills sync` there with the same `--agent` value")?;
            }
        }
        Operation::Model { command } => prove::model::run(command)?,
        Operation::Proof { command } => prove::workspace::run(command)?,
        Operation::Prove(options) => return prove::run(options),
        Operation::Build(options) => build::build(options)?,
        Operation::Test(options) => rehearse::test(options)?,
        Operation::Lock {
            manifest_path,
            offline,
        } => cargo::refresh_lock(&manifest_path, offline)?,
        Operation::Docs {
            package,
            guide,
            features,
            manifest_path,
            offline,
        } => {
            let metadata = cargo::project_metadata(&manifest_path, features, offline)?;
            let path = project::docs(&metadata, &package, guide.as_deref())?;
            println!("{}", path.display());
        }
        Operation::Skills {
            command:
                SkillOperation::Install {
                    name,
                    features,
                    agent,
                    manifest_path,
                    offline,
                },
        } => {
            let manifest = manifest_path.canonicalize()?;
            let metadata = cargo::project_metadata(&manifest, features, offline)?;
            let root = manifest.parent().unwrap();
            let path = project::install_skill(&metadata, root, &name, agent)?;
            println!("{}", path.display());
        }
        Operation::Upgrade {
            command:
                UpgradeOperation::Preflight {
                    baseline,
                    candidate,
                },
        } => {
            let result = match preflight::preflight(&baseline, &candidate) {
                Ok(result) => result,
                Err(error) => {
                    eprintln!("cdk-rsx: {error:#}");
                    return Ok(ExitCode::from(2));
                }
            };
            println!("{}", serde_json::to_string_pretty(&result)?);
            return Ok(if result["status"] == "compiler-policy-match" {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            });
        }
        Operation::Upgrade {
            command: UpgradeOperation::Rehearse(options),
        } => rehearse::upgrade(options)?,
        Operation::Skills {
            command:
                SkillOperation::Sync {
                    agent,
                    manifest_path,
                    package,
                    features,
                    wasm_target,
                    offline,
                },
        } => {
            skills::sync(
                &manifest_path,
                package.as_deref(),
                &features.flags(),
                &wasm_target,
                agent,
                offline,
            )?;
        }
        Operation::Verify { manifest } => {
            println!(
                "{}",
                serde_json::to_string_pretty(&preflight::verify(&manifest)?)?
            );
        }
        Operation::Tool { args } => cdk_rsx_wasm::command(&args)?,
        Operation::Takt(options) => takt::run(options)?,
        Operation::Wire {
            command: WireOperation::Manifest { build_manifest },
        } => {
            println!(
                "{}",
                serde_json::to_string_pretty(&wire::manifest(&build_manifest)?)?
            );
        }
        Operation::Profile { command } => command.run()?,
    }
    Ok(ExitCode::SUCCESS)
}

fn entrypoint() -> Result<ExitCode> {
    // The executable recorded with each artifact also implements the low-level
    // Wasm commands used by existing receipt readers and profiling tools.
    let executable = env::current_exe()?;
    if executable
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.ends_with(".wasm-tool"))
    {
        cdk_rsx_wasm::command(&env::args().skip(1).collect::<Vec<_>>())?;
        return Ok(ExitCode::SUCCESS);
    }
    if !cfg!(unix) {
        bail!("CDK RSX canister builds require a Linux or macOS host");
    }
    run(Cli::parse().command)
}

fn main() -> ExitCode {
    match entrypoint() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("cdk-rsx: {error:#}");
            ExitCode::FAILURE
        }
    }
}
