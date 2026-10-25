//! Source-qualified interpretation policy. Hashing runs only on the build host.
use sha2::{Digest, Sha256};
use std::{env, fs, path::PathBuf};
fn main() {
    let mut hash = Sha256::new();
    hash.update(b"cdk-rsx-module-source-policy-v1\0");
    for path in [
        "Cargo.toml",
        "build.rs",
        "src/lib.rs",
        "src/backend.rs",
        "src/scope.rs",
        "src/children.rs",
        "src/catalog.rs",
        "src/binding.rs",
        "src/hylix.rs",
        "../cdk-rsx-store-derive/Cargo.toml",
        "../cdk-rsx-store-derive/src/lib.rs",
        "../cdk-rsx-executor/src/root_control.rs",
        "../cdk-rsx-executor/src/hot_control.rs",
        "../cdk-rsx-executor/src/lifecycle.rs",
        "../cdk-rsx-platform/src/profile.rs",
        "../cdk-rsx-macros/src/root.rs",
        "../cdk-rsx/src/transient.rs",
    ] {
        println!("cargo:rerun-if-changed={path}");
        let bytes = fs::read(path).unwrap_or_else(|error| panic!("policy source {path}: {error}"));
        hash.update((path.len() as u64).to_le_bytes());
        hash.update(path.as_bytes());
        hash.update((bytes.len() as u64).to_le_bytes());
        hash.update(bytes);
    }
    let digest: [u8; 32] = hash.finalize().into();
    fs::write(PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("source_policy.rs"),
        format!("/// Exact build-host source policy; compose it into the closed ABI catalog.\npub const MODULE_POLICY: [u8; 32] = {digest:?};\n")).unwrap();
}
