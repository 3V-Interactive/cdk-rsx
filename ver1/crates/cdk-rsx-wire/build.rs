//! Source-qualified Wire interpretation. All filesystem work runs on the build host.
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn rust_sources(directory: &Path, paths: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).expect("Wire policy source directory") {
        let path = entry.expect("Wire policy source entry").path();
        if path.is_dir() {
            rust_sources(&path, paths);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            paths.push(path);
        }
    }
}

fn field(hash: &mut Sha256, name: &str, bytes: &[u8]) {
    hash.update((name.len() as u64).to_le_bytes());
    hash.update(name.as_bytes());
    hash.update((bytes.len() as u64).to_le_bytes());
    hash.update(bytes);
}

fn main() {
    let mut hash = Sha256::new();
    hash.update(b"cdk-rsx-wire-source-policy-v1\0");
    // Serde pins its core exactly; the manifests fix derive explicitly too.
    // They also pin Principal, serde_bytes, Postcard and IC Wire derive.
    let mut paths = vec![
        PathBuf::from("Cargo.toml"),
        PathBuf::from("build.rs"),
        PathBuf::from("../cdk-rsx-ic-wire/Cargo.toml"),
        PathBuf::from("../cdk-rsx/Cargo.toml"),
        PathBuf::from("../cdk-rsx/src/wire.rs"),
    ];
    for directory in ["src", "../cdk-rsx-ic-wire/src"] {
        // Watching directories also catches newly added Rust implementation files.
        println!("cargo:rerun-if-changed={directory}");
        rust_sources(Path::new(directory), &mut paths);
    }
    paths.sort();
    for path in paths {
        let name = path.to_str().expect("Wire source path");
        println!("cargo:rerun-if-changed={name}");
        let bytes =
            fs::read(&path).unwrap_or_else(|error| panic!("Wire policy source {name}: {error}"));
        field(&mut hash, name, &bytes);
    }
    // Freeze selected cfg/feature branches as well as their source expressions.
    // No host paths, environment secrets or runtime filesystem inputs enter the
    // policy. Cargo supplies this configuration for the compiled Wire crate.
    let mut configuration: Vec<_> = env::vars()
        .filter(|(name, _)| name.starts_with("CARGO_CFG_") || name.starts_with("CARGO_FEATURE_"))
        .collect();
    configuration.sort();
    for (name, value) in configuration {
        field(&mut hash, &name, value.as_bytes());
    }
    let digest: [u8; 32] = hash.finalize().into();
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("source_policy.rs"),
        format!("/// Exact Wire source, selected target and dependency interpretation policy. Compose it into contracts for persisted Wire bytes.\npub const WIRE_POLICY: [u8; 32] = {digest:?};\n"),
    ).unwrap();
}
