//! Source-qualified interpretation policy. Hashing runs only on the build host.
use sha2::{Digest, Sha256};
use std::{env, fs, path::PathBuf};
fn main() {
    let mut hash = Sha256::new();
    hash.update(b"cdk-rsx-engine-nyxus-source-policy-v1\0");
    for path in [
        "Cargo.toml",
        "build.rs",
        "src/lib.rs",
        "src/allocator.rs",
        "src/data.rs",
        "../cdk-rsx-engine-nyxus-derive/Cargo.toml",
        "../cdk-rsx-engine-nyxus-derive/src/lib.rs",
        "../cdk-rsx-platform/Cargo.toml",
        "../cdk-rsx-platform/src/lib.rs",
        "../cdk-rsx-platform/src/profile.rs",
        "../cdk-rsx-platform/src/page_reservation.rs",
        "../cdk-rsx-platform/src/transient.rs",
        "../cdk-rsx-platform/src/wasm.rs",
        "../cdk-rsx-platform/src/runtime_heap.rs",
        "../cdk-rsx-platform/src/allocation.rs",
        "../cdk-rsx-platform/src/stable_capacity.rs",
        "../cdk-rsx-platform/src/memory.rs",
        "../cdk-rsx-platform/src/memory/error.rs",
        "../cdk-rsx-platform/src/memory/region.rs",
        "../cdk-rsx-platform/src/memory/page_pool.rs",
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
        format!("/// Exact build-host source policy; compose it into the closed ABI catalog.\npub const ALLOCATOR_POLICY: [u8; 32] = {digest:?};\n")).unwrap();
}
