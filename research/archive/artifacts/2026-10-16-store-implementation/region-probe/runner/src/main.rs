use candid::Principal;
use pocket_ic::PocketIcBuilder;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const SERVER: &str = "/srv/shared/code/icrustmem/ver1/tmp/pocketic16/pocket-ic";
const SERVER_VERSION: &str = "pocket-ic-server 16.0.0";
const SERVER_SHA256: &str =
    "69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792";
const TRIALS: u64 = 3;
const STRIDES: [u64; 3] = [0, 4096, 65536];
const COUNTS: [u64; 7] = [1, 2, 4, 8, 16, 32, 64];

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn unix_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis()
}

fn save_json(path: &Path, report: &Value) {
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, serde_json::to_vec_pretty(report).unwrap()).unwrap();
    std::fs::rename(temporary, path).unwrap();
}

fn main() {
    let started_unix_ms = unix_ms();
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = manifest_dir.parent().unwrap().canonicalize().unwrap();
    let repository = root.ancestors().nth(3).unwrap().canonicalize().unwrap();
    let temporary = PathBuf::from(
        std::env::var_os("TMPDIR").expect("parent must set TMPDIR to a directory in the repository"),
    )
    .canonicalize()
    .expect("TMPDIR must already exist");
    assert!(
        temporary.starts_with(&repository),
        "TMPDIR must resolve inside {}",
        repository.display()
    );
    assert_eq!(std::env::temp_dir().canonicalize().unwrap(), temporary);

    let artifacts = root.join("artifacts");
    let wasm_path = artifacts.join("probe.wasm");
    let wasm = std::fs::read(&wasm_path).expect("build artifacts/probe.wasm before running");
    let wasm_hash = hash(&wasm);
    let server = PathBuf::from(SERVER).canonicalize().unwrap();
    let server_hash = hash(&std::fs::read(&server).unwrap());
    assert_eq!(server_hash, SERVER_SHA256, "unexpected PocketIC executable");
    let version_output = std::process::Command::new(&server)
        .arg("--version")
        .output()
        .unwrap();
    assert!(version_output.status.success(), "PocketIC --version failed");
    let version = String::from_utf8(version_output.stdout).unwrap();
    assert_eq!(version.trim(), SERVER_VERSION);

    let mut report = json!({
        "status": "running",
        "started_unix_ms": started_unix_ms,
        "provenance": {
            "pocketic_path": server,
            "pocketic_version": version.trim(),
            "pocketic_sha256": server_hash,
            "runner_sha256": hash(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),
            "runner_source_sha256": hash(&std::fs::read(manifest_dir.join("src/main.rs")).unwrap()),
            "runner_manifest_sha256": hash(&std::fs::read(manifest_dir.join("Cargo.toml")).unwrap()),
            "runner_lock_sha256": hash(&std::fs::read(manifest_dir.join("Cargo.lock")).unwrap()),
            "wasm_path": wasm_path,
            "wasm_sha256": wasm_hash,
            "wasm_bytes": wasm.len()
        },
        "settings": {
            "subnet": "PocketIcBuilder::new().with_application_subnet(); server defaults otherwise",
            "effective_tracker_configuration": "not independently inspected",
            "tmpdir": temporary,
            "trials": TRIALS,
            "canister_setup": "one freshly installed canister per trial; no snapshot restoration between cases",
            "execution": "one independent update message per row; first and second pass occur within that message",
            "method": "probe",
            "request": "four raw little-endian u64: backend, mode, stride_bytes, operations",
            "reply": "six raw little-endian u64: first_instructions, second_instructions, first_checksum, second_checksum, operations, verified",
            "backends": {"0": "heap", "1": "stable"},
            "modes": {"0": "read/read", "1": "write/write", "2": "read/write"},
            "strides_bytes": STRIDES,
            "operations": COUNTS,
            "case_order": "trial, backend, mode, stride, operations; ascending numeric order",
            "warmups": 0,
            "expected_checksum": "sum(i * stride_bytes / 4096 + 1 for i in 0..operations)",
            "counter_scope": "canister-returned first/second pass instruction deltas; excludes complete endpoint and final message accounting"
        },
        "rows": []
    });
    let results_json = artifacts.join("results.json");
    let results_csv = artifacts.join("results.csv");
    save_json(&results_json, &report);

    let pic = PocketIcBuilder::new()
        .with_application_subnet()
        .with_server_binary(server.clone())
        .build();
    let mut csv = String::from(
        "trial,backend,backend_id,mode,mode_id,stride_bytes,operations,first_instructions,second_instructions,first_checksum,second_checksum,expected_checksum,verified\n",
    );
    for trial in 1..=TRIALS {
        let canister = pic.create_canister();
        pic.add_cycles(canister, 100_000_000_000_000);
        pic.install_canister(canister, wasm.clone(), Vec::new(), None);
        assert_eq!(
            pic.canister_status(canister, None).unwrap().module_hash,
            Some(Sha256::digest(&wasm).to_vec()),
            "installed module differs from probe.wasm"
        );
        for (backend, backend_name) in [(0u64, "heap"), (1, "stable")] {
            for (mode, mode_name) in [(0u64, "read/read"), (1, "write/write"), (2, "read/write")] {
                for stride in STRIDES {
                    for operations in COUNTS {
                        let request: Vec<u8> = [backend, mode, stride, operations]
                            .into_iter()
                            .flat_map(u64::to_le_bytes)
                            .collect();
                        let context = format!(
                            "trial={trial} backend={backend_name} mode={mode_name} stride={stride} operations={operations}"
                        );
                        let response = pic
                            .update_call(canister, Principal::anonymous(), "probe", request)
                            .unwrap_or_else(|error| panic!("{context}: {error:?}"));
                        assert_eq!(response.len(), 48, "{context}: invalid reply length");
                        let words: Vec<u64> = response
                            .chunks_exact(8)
                            .map(|word| u64::from_le_bytes(word.try_into().unwrap()))
                            .collect();
                        let expected: u64 = (0..operations).map(|i| i * stride / 4096 + 1).sum();
                        assert_eq!(words[2], expected, "{context}: first checksum");
                        assert_eq!(words[3], expected, "{context}: second checksum");
                        assert_eq!(words[4], operations, "{context}: operation count");
                        assert_eq!(words[5], 1, "{context}: canister verification failed");
                        report["rows"].as_array_mut().unwrap().push(json!({
                            "trial": trial,
                            "backend": backend_name,
                            "backend_id": backend,
                            "mode": mode_name,
                            "mode_id": mode,
                            "stride_bytes": stride,
                            "operations": operations,
                            "first_instructions": words[0],
                            "second_instructions": words[1],
                            "first_checksum": words[2],
                            "second_checksum": words[3],
                            "expected_checksum": expected,
                            "verified": words[5]
                        }));
                        writeln!(
                            csv,
                            "{trial},{backend_name},{backend},{mode_name},{mode},{stride},{operations},{},{},{},{},{expected},{}",
                            words[0], words[1], words[2], words[3], words[5]
                        )
                        .unwrap();
                    }
                }
            }
        }
        save_json(&results_json, &report);
        std::fs::write(&results_csv, &csv).unwrap();
        pic.stop_canister(canister, None).unwrap();
        pic.delete_canister(canister, None).unwrap();
        println!("Completed trial {trial}/{TRIALS}: 126 verified probe messages");
    }
    assert_eq!(report["rows"].as_array().unwrap().len(), 378);
    assert_eq!(hash(&std::fs::read(&server).unwrap()), SERVER_SHA256);
    assert_eq!(hash(&std::fs::read(&wasm_path).unwrap()), wasm_hash);
    report["status"] = json!("complete");
    report["finished_unix_ms"] = json!(unix_ms());
    save_json(&results_json, &report);
    std::fs::write(&results_csv, csv).unwrap();
    println!("Wrote {} and {}", results_json.display(), results_csv.display());
}
