use cdk_rsx_takt_generator::{
    RustBindings, Workflow, check, diagnostics, generate, generated_name,
};
use std::{
    env, fs,
    io::{self, BufRead, BufReader},
    path::Path,
    process::{Command, ExitCode, Stdio},
};

const USAGE: &str = "usage: takt-gen check DOCUMENT.takt.json | takt-gen generate DOCUMENT.takt.json RUST-BINDINGS.json OUTPUT.rs | takt-gen proof DOCUMENT.takt.json OUTPUT-DIR [--scope crate::workflows::name] [--bindings RUST-BINDINGS.json] | takt-gen scaffold DOCUMENT.takt.json [--scope crate::workflows::name] | takt-gen check-project --manifest-path Cargo.toml [-- CARGO-CHECK-ARGS...]";

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
}

fn proof(args: &[String]) -> Result<(), String> {
    let [document, output, options @ ..] = args else {
        return Err(USAGE.into());
    };
    let document = Path::new(document);
    let source = read(document)?;
    let mut workflow = Workflow::new(document, &source);
    let mut scope = None;
    let mut bindings = None;
    for option in options.chunks(2) {
        match option {
            [flag, path] if flag == "--scope" && scope.is_none() => scope = Some(path),
            [flag, path] if flag == "--bindings" && bindings.is_none() => bindings = Some(path),
            _ => return Err(USAGE.into()),
        }
    }
    if let Some(scope) = scope {
        workflow = workflow.scope(scope);
    }
    if let Some(path) = bindings {
        let bindings: RustBindings = serde_json::from_str(&read(Path::new(path))?)
            .map_err(|error| format!("{path}: {error}"))?;
        for (alias, target) in bindings.modules {
            workflow = workflow.module(alias, target);
        }
    }
    let proof = workflow.proof().map_err(|error| error.to_string())?;
    cdk_rsx_takt_generator::write_proof(Path::new(output), &proof)
        .map_err(|error| format!("{output}: {error}"))?;
    Ok(())
}

fn scaffold(args: &[String]) -> Result<(), String> {
    let (document, scope) = match args {
        [document] => (document, None),
        [document, flag, scope] if flag == "--scope" => (document, Some(scope)),
        _ => return Err(USAGE.into()),
    };
    let document = Path::new(document);
    let source = read(document)?;
    let mut workflow = Workflow::new(document, &source);
    if let Some(scope) = scope {
        workflow = workflow.scope(scope);
    }
    let planned = workflow.scaffold().map_err(|error| error.to_string())?;
    let directory = document
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let report = planned
        .write_to(directory)
        .map_err(|error| format!("{}: {error}", directory.display()))?;
    for path in report.created {
        println!("created {}", path.display());
    }
    for path in report.existing {
        println!("kept existing {}", path.display());
    }
    Ok(())
}

fn check_project(args: &[String]) -> Result<(), String> {
    let [flag, manifest, rest @ ..] = args else {
        return Err(USAGE.into());
    };
    if flag != "--manifest-path" {
        return Err(USAGE.into());
    }
    let rest = match rest {
        [] => rest,
        [separator, rest @ ..] if separator == "--" => rest,
        _ => return Err(USAGE.into()),
    };
    if rest
        .iter()
        .any(|arg| arg == "--message-format" || arg.starts_with("--message-format="))
    {
        return Err("check-project sets Cargo's JSON message format for source remapping".into());
    }
    let base = env::current_dir().map_err(|error| error.to_string())?;
    let mut child = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .args([
            "check",
            "--manifest-path",
            manifest,
            "--message-format=json",
        ])
        .args(rest)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|error| format!("cannot run cargo check: {error}"))?;
    let stdout = child.stdout.take().expect("piped Cargo stdout");
    cargo_diagnostics(BufReader::new(stdout), &base, |message| {
        eprint!("{message}")
    })?;
    let status = child
        .wait()
        .map_err(|error| format!("waiting for cargo check: {error}"))?;
    if !status.success() {
        return Err(format!("cargo check failed ({status})"));
    }
    println!("{manifest}: generated workflows and Rust bindings checked");
    Ok(())
}

fn cargo_diagnostics(input: impl BufRead, base: &Path, emit: impl Fn(&str)) -> Result<(), String> {
    for line in input.lines() {
        let line = line.map_err(|error| format!("reading Cargo diagnostics: {error}"))?;
        match serde_json::from_str::<serde_json::Value>(&line) {
            Ok(value) if value["reason"] == "compiler-message" => {
                emit(&diagnostics::format_cargo_message(&value, base));
            }
            Ok(_) => (),
            Err(_) => emit(&format!("{line}\n")),
        }
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [command, document] if command == "check" => {
            let document = Path::new(document);
            let source = read(document)?;
            generated_name(document)
                .map_err(|error| diagnostics::format_error(document, &source, &error))?;
            check(&source).map_err(|error| diagnostics::format_error(document, &source, &error))?;
            println!("{}: valid Takt format-1 graph", document.display());
        }
        [command, document, bindings, output] if command == "generate" => {
            let document = Path::new(document);
            let source = read(document)?;
            generated_name(document)
                .map_err(|error| diagnostics::format_error(document, &source, &error))?;
            let bindings_path = Path::new(bindings);
            let bindings: RustBindings =
                serde_json::from_str(&read(bindings_path)?).map_err(|error| {
                    format!(
                        "{}:{}:{}: {error}",
                        bindings_path.display(),
                        error.line(),
                        error.column()
                    )
                })?;
            let generated = generate(&source, &bindings)
                .map_err(|error| diagnostics::format_error(document, &source, &error))?;
            let output = Path::new(output);
            cdk_rsx_takt_generator::write_generated(output, &generated)
                .map_err(|error| format!("{}: {error}", output.display()))?;
            diagnostics::write_source(output, document, &source)
                .map_err(|error| format!("{}: {error}", output.display()))?;
            println!(
                "{}: generated {}; use check-project to verify Rust bindings",
                document.display(),
                output.display()
            );
        }
        [command, rest @ ..] if command == "proof" => proof(rest)?,
        [command, rest @ ..] if command == "check-project" => check_project(rest)?,
        [command, rest @ ..] if command == "scaffold" => scaffold(rest)?,
        // Machine interface used by the SDK CLI on failed Cargo builds.
        [command, base] if command == "format-diagnostics" => {
            cargo_diagnostics(io::stdin().lock(), Path::new(base), |message| {
                print!("{message}")
            })?;
        }
        _ => return Err(USAGE.into()),
    }
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
