//! Source-qualified Wire interpretation. All filesystem work runs on the build host.
use cdk_rsx_compat as compatibility;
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
    for name in [
        compatibility::CONTEXT_ENV,
        compatibility::ALIASES_ENV,
        compatibility::PACKAGE_ROOTS_ENV,
    ] {
        println!("cargo:rerun-if-env-changed={name}");
    }
    let context = env::var(compatibility::CONTEXT_ENV).ok();
    let aliases = env::var_os(compatibility::ALIASES_ENV).map(PathBuf::from);
    if let Some(path) = &aliases {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    let resolver = compatibility::Resolver::load(context.as_deref(), aliases.as_deref())
        .unwrap_or_else(|error| panic!("Wire compatibility: {error}"));
    let roots = compatibility::PackageRoots::parse(
        env::var(compatibility::PACKAGE_ROOTS_ENV).ok().as_deref(),
    )
    .unwrap_or_else(|error| panic!("Wire compatibility: {error}"));
    let mut hash = Sha256::new();
    hash.update(b"cdk-rsx-wire-source-policy-v2\0");
    // The manifest pins the published codec exactly. The canonical builder's
    // tooling contract also includes resolved registry checksums/features and
    // dependency edges; no vendored codec sources belong to this package.
    let mut paths = vec![PathBuf::from("Cargo.toml"), PathBuf::from("build.rs")];
    for directory in ["src"] {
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
    let (digest, record) = compatibility::package_recipe(
        &resolver,
        &roots,
        Path::new(env!("CARGO_MANIFEST_DIR")),
        env!("CARGO_PKG_NAME"),
        include_str!("Cargo.toml"),
        hash.finalize().into(),
    );
    let record = compatibility::wasm_record(&record);
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("source_policy.rs"),
        format!(
            r#"#[doc(hidden)]
#[macro_export]
macro_rules! __wire_policy_recipe {{
    () => {{{{
        {record}
        {digest:?}
    }}}};
}}
/// Standalone Wire source, selected target and dependency interpretation policy.
pub const WIRE_POLICY: [u8; 32] = __wire_policy_recipe!();
"#
        ),
    )
    .unwrap();
}
