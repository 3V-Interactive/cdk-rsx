#[path = "src/workflows/build.rs"]
mod workflows;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    source_policies();
    workflows::generate()
}

fn source_policies() {
    use std::{env, fs, path::PathBuf};
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest.join("../../..");
    let digest = |version: &str, names: &[&str]| -> [u8; 32] {
        let mut hash = blake3::Hasher::new();
        hash.update(b"cdk-rsx-semantic-source\0");
        hash.update(&(version.len() as u64).to_le_bytes());
        hash.update(version.as_bytes());
        hash.update(&(names.len() as u64).to_le_bytes());
        for name in names {
            let path = root.join(name);
            println!("cargo:rerun-if-changed={}", path.display());
            let bytes = fs::read(path).expect("frozen source policy");
            hash.update(&(bytes.len() as u64).to_le_bytes());
            hash.update(&bytes);
        }
        *hash.finalize().as_bytes()
    };
    let graphs = digest(
        "fourcans.closed-definition-graph.v1",
        &[
            "benches/rrt/canister/src/workflows/local/local.takt.json",
            "benches/rrt/canister/src/workflows/parallel/parallel.takt.json",
            "benches/rrt/canister/src/workflows/sequence/sequence.takt.json",
            "benches/rrt/canister/src/workflows/scheduled/scheduled.takt.json",
            "benches/rrt/canister/src/workflows/child/child.takt.json",
            "benches/rrt/canister/src/workflows/fanout/fanout.takt.json",
            "benches/rrt/canister/src/workflows/relay/relay.takt.json",
        ],
    );
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("source_policy.rs"),
        format!("const GRAPH_POLICY:[u8;32]={graphs:?};\n"),
    )
    .unwrap();
}
