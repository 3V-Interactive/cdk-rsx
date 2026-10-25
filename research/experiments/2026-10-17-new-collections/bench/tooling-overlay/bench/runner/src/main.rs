use candid::{CandidType, Deserialize, Principal, utils::ArgumentEncoder};
use map_bench_protocol::{
    MESSAGE_BATCH, Operation, POINT_BATCH, Sample, State, TRANSACTION_BATCH, key_of, shuffled,
};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn query<R: CandidType + for<'de> Deserialize<'de>, A: ArgumentEncoder>(
    pic: &PocketIc,
    cid: Principal,
    method: &str,
    args: A,
) -> R {
    let bytes = pic
        .query_call(
            cid,
            Principal::anonymous(),
            method,
            candid::encode_args(args).unwrap(),
        )
        .unwrap_or_else(|e| panic!("{method}: {e:?}"));
    candid::decode_one(&bytes).unwrap()
}
fn update<R: CandidType + for<'de> Deserialize<'de>, A: ArgumentEncoder>(
    pic: &PocketIc,
    cid: Principal,
    method: &str,
    args: A,
) -> R {
    let bytes = pic
        .update_call(
            cid,
            Principal::anonymous(),
            method,
            candid::encode_args(args).unwrap(),
        )
        .unwrap_or_else(|e| panic!("{method}: {e:?}"));
    candid::decode_one(&bytes).unwrap()
}
fn memory(pic: &PocketIc, cid: Principal) -> Value {
    let status = pic.canister_status(cid, None).unwrap();
    let metrics = status.memory_metrics;
    let wasm = metrics
        .wasm_memory_size
        .0
        .to_string()
        .parse::<u64>()
        .unwrap();
    let stable = metrics
        .stable_memory_size
        .0
        .to_string()
        .parse::<u64>()
        .unwrap();
    let state: State = query(pic, cid, "state", ());
    json!({"wasm_capacity_bytes":wasm,"stable_capacity_bytes":stable,
        "total_capacity_bytes":wasm+stable,"state":state})
}
fn save(path: &Path, report: &Value) {
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, serde_json::to_vec_pretty(report).unwrap()).unwrap();
    std::fs::rename(temporary, path).unwrap();
}
fn source_manifest(root: &Path) -> Value {
    let path = root.join("artifacts/source-manifest.json");
    let manifest: Value = serde_json::from_slice(
        &std::fs::read(path).expect("run tools/fingerprint.py before benchmarking"),
    )
    .unwrap();
    for (relative, digest) in manifest.as_object().unwrap() {
        assert_eq!(
            digest.as_str().unwrap(),
            hash(&std::fs::read(root.join(relative)).unwrap()),
            "source changed: {relative}"
        );
    }
    manifest
}
fn unix_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis()
}
fn main() {
    let started_unix_ms = unix_ms();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf();
    let manifest = source_manifest(&root);
    let sizes: Vec<u64> = std::env::var("BENCH_SIZES")
        .unwrap_or_else(|_| "100,1000,10000,100000".to_owned())
        .split(',')
        .map(|v| v.parse().unwrap())
        .collect();
    assert!(sizes.iter().all(|n| (32..=100_000).contains(n)));
    let trials: u32 = std::env::var("BENCH_TRIALS")
        .unwrap_or_else(|_| "3".to_owned())
        .parse()
        .unwrap();
    assert!((1..=10).contains(&trials));
    let output =
        root.join(std::env::var("BENCH_OUT").unwrap_or_else(|_| "results/rust.json".to_owned()));
    assert!(
        output
            .parent()
            .unwrap()
            .canonicalize()
            .unwrap()
            .starts_with(root.canonicalize().unwrap())
    );
    let server = root
        .join("../ver1/tmp/pocketic16/pocket-ic")
        .canonicalize()
        .unwrap();
    let version = std::process::Command::new(&server)
        .arg("--version")
        .output()
        .unwrap();
    let version = String::from_utf8(version.stdout).unwrap();
    assert_eq!(version.trim(), "pocket-ic-server 16.0.0");
    assert_eq!(
        std::fs::read_to_string(root.join("artifacts/toolchain.txt")).unwrap(),
        std::fs::read_to_string(root.join("artifacts/upstream/toolchain.txt")).unwrap(),
        "both stacks must use the same compiler"
    );
    let pic = PocketIcBuilder::new()
        .with_application_subnet()
        .with_server_binary(server.clone())
        .build();
    let variants = [
        (
            "rsx-retained",
            "artifacts/rsx-retained.wasm",
            "wasm64",
            "cdk-rsx Store",
        ),
        (
            "rsx-stable",
            "artifacts/rsx-stable.wasm",
            "wasm64",
            "cdk-rsx Store",
        ),
        (
            "upstream-raw",
            "artifacts/upstream/stable-map.wasm",
            "wasm32",
            "ic-cdk 0.20.3 / ic-stable-structures 0.7.2",
        ),
        (
            "upstream-managed",
            "artifacts/upstream/managed-map.wasm",
            "wasm32",
            "ic-cdk 0.20.3 / ic-stable-structures 0.7.2; default 128-page buckets",
        ),
    ];
    let mut report = json!({"status":"running","started_unix_ms":started_unix_ms,"sizes":sizes,"trials":trials,
        "metric":"performance_counter(0) deltas: body excludes Candid decode/reply, loops exclude Store opening/write-scope boundaries but include map persistence work",
        "workload":{"keys":"Nat64-compatible u64; alternating unsigned halves; Fisher-Yates LCG 0x617368", "values":"ordinal(key) as u64", "message_batch":MESSAGE_BATCH,"rsx_write_scope_keys":MESSAGE_BATCH,"loop_measurement_chunk":TRANSACTION_BATCH,"point_batch":POINT_BATCH,"warmups":0,"point_state":"restore same populated snapshot before every point workload"},
        "provenance":{"source_manifest":manifest,"runner_sha256":hash(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),"pocketic_version":version.trim(),"pocketic_sha256":hash(&std::fs::read(server).unwrap()),"toolchain":std::fs::read_to_string(root.join("artifacts/toolchain.txt")).unwrap()},"artifacts":{},"samples":[]});
    for (implementation, artifact, target, stack) in variants {
        let wasm = std::fs::read(root.join(artifact)).unwrap();
        report["artifacts"][implementation] = json!({"path":artifact,"bytes":wasm.len(),"sha256":hash(&wasm),"target":target,"stack":stack});
        for &size in &sizes {
            let keys = shuffled(size);
            let trace_hash = hash(
                &keys
                    .iter()
                    .flat_map(|k| k.to_le_bytes())
                    .collect::<Vec<_>>(),
            );
            for trial in 1..=trials {
                let cid = pic.create_canister();
                pic.add_cycles(cid, 100_000_000_000_000);
                pic.install_canister(cid, wasm.clone(), candid::encode_args(()).unwrap(), None);
                assert_eq!(
                    pic.canister_status(cid, None).unwrap().module_hash,
                    Some(Sha256::digest(&wasm).to_vec())
                );
                let empty = memory(&pic, cid);
                assert_eq!(empty["state"]["entries"], 0);
                let mut instructions = 0;
                let mut inner = 0;
                let mut chunks = Vec::new();
                for batch in keys.chunks(MESSAGE_BATCH) {
                    let sample: Sample = update(&pic, cid, "fill", (batch.to_vec(),));
                    assert_eq!(sample.operations, batch.len() as u64);
                    instructions += sample.instructions;
                    inner += sample.loop_instructions;
                    chunks.push(sample);
                }
                let populated = memory(&pic, cid);
                assert_eq!(populated["state"]["entries"], size);
                if implementation.starts_with("rsx") {
                    let st: State = query(&pic, cid, "state", ());
                    let tier = st
                        .counters
                        .iter()
                        .find(|(k, _)| k == "map_placement_stable")
                        .unwrap()
                        .1;
                    assert_eq!(tier, u64::from(implementation == "rsx-stable"));
                }
                if implementation.starts_with("upstream") {
                    assert!(populated["stable_capacity_bytes"].as_u64().unwrap() > 0);
                }
                for batch in keys.chunks(MESSAGE_BATCH) {
                    let checked: u64 = query(&pic, cid, "verify", (batch.to_vec(), Some(0u64)));
                    assert_eq!(checked, batch.len() as u64);
                }
                report["samples"].as_array_mut().unwrap().push(json!({"implementation":implementation,"size":size,"trial":trial,"operation":"build","operations":size,"instructions":instructions,"loop_instructions":inner,"messages":chunks.len(),"chunks":chunks,"empty_memory":empty,"memory":populated,"trace_sha256":trace_hash,"full_contents_verified":true}));
                save(&output, &report);
                println!(
                    "{implementation} n={size} trial={trial}: build {instructions} instructions, verified all entries"
                );
                pic.stop_canister(cid, None).unwrap();
                let snapshot = pic.take_canister_snapshot(cid, None, None).unwrap();
                for (operation, count) in [
                    (Operation::LookupHit, POINT_BATCH),
                    (Operation::LookupHit, 1),
                    (Operation::LookupMiss, POINT_BATCH),
                    (Operation::InsertNew, POINT_BATCH),
                    (Operation::Replace, POINT_BATCH),
                    (Operation::Delete, POINT_BATCH),
                ] {
                    pic.load_canister_snapshot(cid, None, snapshot.id.clone())
                        .unwrap();
                    pic.start_canister(cid, None).unwrap();
                    assert_eq!(
                        query::<State, _>(&pic, cid, "state", ()).entries,
                        Some(size)
                    );
                    let probes: Vec<u64> =
                        if matches!(operation, Operation::LookupMiss | Operation::InsertNew) {
                            (size..size + count as u64).map(key_of).collect()
                        } else {
                            keys[..count].to_vec()
                        };
                    let sample: Sample = update(&pic, cid, "measure", (operation, probes.clone()));
                    assert_eq!(sample.operations, count as u64);
                    if operation.is_read() {
                        assert_eq!(sample.checked_reads, count as u64);
                    }
                    let offset = match operation {
                        Operation::Delete | Operation::LookupMiss => None,
                        Operation::Replace => Some(1u64),
                        _ => Some(0u64),
                    };
                    let checked: u64 = query(&pic, cid, "verify", (probes, offset));
                    assert_eq!(checked, count as u64);
                    let after = memory(&pic, cid);
                    let expected = match operation {
                        Operation::InsertNew => size + count as u64,
                        Operation::Delete => size - count as u64,
                        _ => size,
                    };
                    assert_eq!(after["state"]["entries"], expected);
                    report["samples"].as_array_mut().unwrap().push(json!({"implementation":implementation,"size":size,"trial":trial,"operation":operation.name(),"operations":sample.operations,"instructions":sample.instructions,"loop_instructions":sample.loop_instructions,"memory":after,"verified":true}));
                    pic.stop_canister(cid, None).unwrap();
                }
                pic.delete_canister_snapshot(cid, None, snapshot.id)
                    .unwrap();
                pic.delete_canister(cid, None).unwrap();
                save(&output, &report);
            }
        }
    }
    assert_eq!(
        report["provenance"]["source_manifest"],
        source_manifest(&root)
    );
    for (name, artifact) in report["artifacts"].as_object().unwrap() {
        assert_eq!(
            artifact["sha256"],
            hash(&std::fs::read(root.join(artifact["path"].as_str().unwrap())).unwrap()),
            "artifact changed: {name}"
        );
    }
    report["status"] = json!("complete");
    report["finished_unix_ms"] = json!(unix_ms());
    save(&output, &report);
    println!(
        "PASS: {} measured samples; {}",
        report["samples"].as_array().unwrap().len(),
        output.display()
    );
}
