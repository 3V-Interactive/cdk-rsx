//! Compare compiler SIMD on identical Store workloads, using actual IC metering.
use candid::Principal;
use pocket_ic::PocketIcBuilder;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fs, path::PathBuf};
fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn verify(root: &std::path::Path, manifest: &str) {
    assert!(
        !manifest.is_empty(),
        "qualification manifest must not be empty"
    );
    for line in manifest.lines() {
        let (hash, path) = line.split_once("  ").unwrap();
        assert_eq!(
            digest(&fs::read(root.join(path)).unwrap()),
            hash,
            "changed source/artifact {path}"
        );
    }
}
fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let dir = root.join("target/ic-simd");
    let source = fs::read_to_string(dir.join("source-after-build.sha256")).unwrap();
    assert_eq!(
        source,
        fs::read_to_string(dir.join("source-before-build.sha256")).unwrap()
    );
    let artifacts = fs::read_to_string(dir.join("SHA256SUMS")).unwrap();
    verify(&root, &source);
    verify(&root, &artifacts);
    let server = std::env::var_os("POCKET_IC_BIN")
        .map(PathBuf::from)
        .unwrap_or(root.join("tmp/pocketic16/pocket-ic"));
    let version = std::process::Command::new(&server)
        .arg("--version")
        .output()
        .unwrap();
    assert!(version.status.success());
    let version = String::from_utf8(version.stdout).unwrap();
    assert!(
        version.trim() == "pocket-ic-server 16.0.0",
        "PocketIC 16.0.0 is required"
    );
    let pic = PocketIcBuilder::new()
        .with_application_subnet()
        .with_server_binary(server)
        .build();
    let mut results = Vec::new();
    for variant in ["scalar", "simd"] {
        for placement in ["retained", "stable"] {
            let path = dir.join(format!("{variant}-{placement}.wasm"));
            let wasm = fs::read(path).unwrap();
            let inspection: Value = serde_json::from_slice(
                &fs::read(dir.join(format!("{variant}-{placement}.inspect.json"))).unwrap(),
            )
            .unwrap();
            let emitted = inspection["simd_operators"].as_u64().unwrap();
            if variant == "scalar" {
                assert_eq!(emitted, 0, "scalar control emitted SIMD");
            } else {
                assert!(emitted > 0, "SIMD build emitted no SIMD instructions");
            }
            let mut repeats = Vec::new();
            for _ in 0..3 {
                let canister = pic.create_canister();
                pic.add_cycles(canister, 100_000_000_000_000);
                pic.install_canister(canister, wasm.clone(), vec![], None);
                let mut samples = serde_json::Map::new();
                for method in [
                    "map_fill",
                    "bench_read_hot",
                    "bench_read_varied",
                    "bench_update_hot",
                    "bench_update_varied",
                ] {
                    let bytes = pic
                        .update_call(canister, Principal::anonymous(), method, vec![])
                        .unwrap();
                    let count = i64::from_le_bytes(bytes.try_into().unwrap());
                    samples.insert(method.to_owned(), json!(count));
                }
                // Correctness checks are outside every measured interval.
                for key in [0u64, 31, 32, 199, 255, 256] {
                    let bytes = pic
                        .query_call(
                            canister,
                            Principal::anonymous(),
                            "map_get",
                            key.to_le_bytes().to_vec(),
                        )
                        .unwrap();
                    assert_eq!(bytes.len(), 9);
                    assert_eq!(bytes[0], u8::from(key < 256));
                    if key < 256 {
                        assert_eq!(u64::from_le_bytes(bytes[1..].try_into().unwrap()), key * 3);
                    }
                }
                repeats.push(Value::Object(samples));
            }
            assert!(
                repeats.windows(2).all(|pair| pair[0] == pair[1]),
                "metering varied across identical fresh fixtures"
            );
            println!("{variant}/{placement}: {}", repeats[0]);
            results.push(json!({"variant":variant,"placement":placement,"sha256":digest(&wasm),"inspection":inspection,"fresh_canister_repetitions":3,"samples":repeats[0]}));
        }
    }
    verify(&root, &source);
    verify(&root, &artifacts);
    let report = json!({"schema":"icrustmem.compiler-simd.v1","server":version.trim(),
        "compiler":fs::read_to_string(dir.join("toolchain.txt")).unwrap(),"source_sha256":source,"artifact_sha256":artifacts,
        "flags":fs::read_to_string(dir.join("flags.txt")).unwrap(),"harness_sha256":digest(include_bytes!("simd.rs")),
        "metric":"IC instrumented instructions; map_fill includes Store opening and 256 inserts; other intervals contain 1000 map operations. Final reply and page-fault latency excluded.","results":results});
    let out = root.join("benchmarks/results/ic-modern-simd.json");
    fs::write(&out, serde_json::to_string_pretty(&report).unwrap() + "\n").unwrap();
    println!("PASS: wrote {}", out.display());
}
