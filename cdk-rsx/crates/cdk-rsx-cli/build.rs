//! Bind the CLI's tool recipe independently of its reviewed alias payload.

mod ashroot_assets;
mod proof_assets;

use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};
use toml::Value;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result<()> {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").ok_or("missing package directory")?);
    ashroot_assets::generate(&root)?;
    let own_lock = root.join("Cargo.lock");
    let workspace = if own_lock.is_file() {
        None
    } else {
        Some(root.join("../..").canonicalize()?)
    };
    let workspace_manifest = workspace.as_ref().map(|dir| manifest(dir)).transpose()?;
    let lock = workspace
        .as_ref()
        .map_or(own_lock, |dir| dir.join("Cargo.lock"));
    let mut hash = Sha256::new();
    word(&mut hash, b"cdk-rsx-cli-tool-recipe-v1");
    proof_assets::generate(&root, &mut hash)?;
    record(&mut hash, "Cargo.lock", &lock)?;
    // The release tool stages the same tick adapter that the repository's
    // PocketIC sessions use. In a checkout it lives outside this crate's tree.
    let mut tick = root.join("assets/strict-tick.mjs");
    if !tick.is_file() {
        tick = root.join("../../../tests/pocketic/strict-tick.mjs");
        record(&mut hash, "assets/strict-tick.mjs", &tick)?;
    }
    println!(
        "cargo:rustc-env=CDK_RSX_STRICT_TICK={}",
        tick.canonicalize()?.display()
    );
    for key in [
        "HOST",
        "TARGET",
        "PROFILE",
        "OPT_LEVEL",
        "DEBUG",
        "CARGO_ENCODED_RUSTFLAGS",
    ] {
        println!("cargo:rerun-if-env-changed={key}");
        word(&mut hash, key.as_bytes());
        word(&mut hash, env::var(key).unwrap_or_default().as_bytes());
    }
    let rustc = env::var_os("RUSTC").ok_or("missing Cargo RUSTC")?;
    println!("cargo:rerun-if-env-changed=RUSTC");
    let version = Command::new(rustc).arg("-vV").output()?;
    if !version.status.success() {
        return Err("Rust compiler identity query failed".into());
    }
    word(&mut hash, &version.stdout);

    let root = root.canonicalize()?;
    let approval_payload = root.join("compat/approved-aliases.json");
    let mut pending = BTreeSet::from([root]);
    let mut visited = BTreeSet::new();
    while let Some(dir) = pending.pop_first() {
        if !visited.insert(dir.clone()) {
            continue;
        }
        let local = manifest(&dir)?;
        let package = local
            .get("package")
            .and_then(|p| p.get("name"))
            .and_then(Value::as_str)
            .ok_or("missing local CLI dependency package name")?;
        word(&mut hash, package.as_bytes());
        source_files(&mut hash, &dir, &dir, &approval_payload)?;
        for table in dependency_tables(&local)
            .into_iter()
            .chain(
                local
                    .get("target")
                    .and_then(Value::as_table)
                    .into_iter()
                    .flat_map(|targets| targets.values().flat_map(dependency_tables)),
            )
            .flatten()
        {
            for (name, value) in table
                .as_table()
                .ok_or("invalid local CLI dependency table")?
            {
                let mut dependency = value;
                let mut parent = dir.as_path();
                if value.get("workspace").and_then(Value::as_bool) == Some(true) {
                    parent = workspace
                        .as_deref()
                        .ok_or("workspace dependency in packaged CLI")?;
                    dependency = workspace_manifest
                        .as_ref()
                        .and_then(|value| value.get("workspace"))
                        .and_then(|value| value.get("dependencies"))
                        .and_then(|value| value.get(name))
                        .ok_or("missing inherited CLI dependency")?;
                }
                if let Some(path) = dependency.get("path").and_then(Value::as_str) {
                    pending.insert(parent.join(path).canonicalize()?);
                }
            }
        }
    }
    // Workspace patches that affect the installed tool are part of the checkout
    // recipe. Cargo normalizes them away when packaging the CLI for crates.io.
    if let (Some(dir), Some(value)) = (&workspace, &workspace_manifest)
        && let Some(registries) = value.get("patch").and_then(Value::as_table)
    {
        for patches in registries.values().filter_map(Value::as_table) {
            for (name, patch) in patches {
                if let Some(path) = patch.get("path").and_then(Value::as_str) {
                    let source = dir.join(path).canonicalize()?;
                    word(&mut hash, name.as_bytes());
                    source_files(&mut hash, &source, &source, &approval_payload)?;
                }
            }
        }
    }
    println!("cargo:rustc-env=CDK_RSX_CLI_RECIPE={:x}", hash.finalize());
    Ok(())
}

fn dependency_tables(document: &Value) -> [Option<&Value>; 2] {
    [
        document.get("dependencies"),
        document.get("build-dependencies"),
    ]
}

fn manifest(dir: &Path) -> Result<Value> {
    let path = dir.join("Cargo.toml");
    println!("cargo:rerun-if-changed={}", path.display());
    Ok(toml::from_str(&fs::read_to_string(path)?)?)
}

fn source_files(hash: &mut Sha256, root: &Path, dir: &Path, approval_payload: &Path) -> Result<()> {
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut entries = fs::read_dir(dir)?.collect::<std::io::Result<Vec<_>>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        let relative = path.strip_prefix(root)?;
        if path == approval_payload
            || matches!(
                entry.file_name().to_str(),
                Some(
                    ".git"
                        | "target"
                        | "tmp"
                        | ".cargo-home"
                        | ".rustup"
                        | "node_modules"
                        | "Cargo.lock"
                        | ".cargo_vcs_info.json"
                        | ".cargo-ok"
                        | ".cargo-checksum.json"
                )
            )
        {
            continue;
        }
        let kind = entry.file_type()?;
        if kind.is_dir() {
            source_files(hash, root, &path, approval_payload)?;
        } else if kind.is_file() {
            let label = relative.to_str().ok_or("CLI source path is not UTF-8")?;
            record(hash, label, &path)?;
        } else {
            return Err(format!("non-regular CLI tool source {}", path.display()).into());
        }
    }
    Ok(())
}

fn record(hash: &mut Sha256, label: &str, path: &Path) -> Result<()> {
    println!("cargo:rerun-if-changed={}", path.display());
    word(hash, label.as_bytes());
    word(hash, &fs::read(path)?);
    Ok(())
}

fn word(hash: &mut Sha256, bytes: &[u8]) {
    hash.update((bytes.len() as u64).to_le_bytes());
    hash.update(bytes);
}
