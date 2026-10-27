//! Source-qualified interpretation policy. Hashing runs only on the build host.
use sha2::{Digest, Sha256};
use std::{env, fs, path::PathBuf};
fn main() {
    let mut hash = Sha256::new();
    hash.update(b"cdk-rsx-collections-source-policy-v1\0");
    for path in [
        "Cargo.toml",
        "build.rs",
        "src/lib.rs",
        "src/nyxus/mod.rs",
        "src/nyxus/collections.rs",
        "src/nyxus/string.rs",
        "src/nyxus/shared.rs",
        "src/hylix/mod.rs",
        "src/hylix/ownership.rs",
        "src/hylix/map.rs",
        "src/hylix/map_build.rs",
        "src/hylix/sequence.rs",
        "src/hylix/shared.rs",
        "src/hylix/shared_cell.rs",
        "src/hylix/string.rs",
        "src/hylix/transform.rs",
        "../cdk-rsx-collections-derive/Cargo.toml",
        "../cdk-rsx-collections-derive/src/lib.rs",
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
        format!("/// Exact build-host source policy; compose it into the closed ABI catalog.\npub const COLLECTIONS_POLICY: [u8; 32] = {digest:?};\n")).unwrap();
}
