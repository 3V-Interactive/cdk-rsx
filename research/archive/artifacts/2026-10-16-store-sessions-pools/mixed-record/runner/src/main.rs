#[path = "../../app/src/protocol.rs"]
mod protocol;
use candid::{CandidType, Deserialize, Principal, utils::ArgumentEncoder};
use pocket_ic::{PocketIc, PocketIcBuilder};
use protocol::{Measurement, State, Work};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn verify_source(artifacts: &Path, manifest: &Value) {
    for (path, expected) in manifest.as_object().unwrap() {
        assert_eq!(
            hash(&std::fs::read(artifacts.join("source").join(path)).unwrap()),
            expected.as_str().unwrap(),
            "built source changed: {path}"
        );
    }
}
fn query(pic: &PocketIc, cid: Principal) -> State {
    let bytes = pic
        .query_call(
            cid,
            Principal::anonymous(),
            "state",
            candid::encode_args(()).unwrap(),
        )
        .unwrap();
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
        .unwrap();
    candid::decode_one(&bytes).unwrap()
}
fn empty_update(pic: &PocketIc, cid: Principal, method: &str) {
    let bytes = pic
        .update_call(
            cid,
            Principal::anonymous(),
            method,
            candid::encode_args(()).unwrap(),
        )
        .unwrap();
    candid::decode_args::<()>(&bytes).unwrap();
}
fn save(path: &Path, value: &Value) {
    std::fs::write(path, serde_json::to_vec_pretty(value).unwrap()).unwrap();
}
fn verify_shared(state: &State, placement: &str) {
    assert_eq!(state.neighbor, 97);
    assert_eq!(
        state.payload,
        (0..8192)
            .map(|i| ((i * 17 + 3) % 251) as u8)
            .collect::<Vec<_>>()
    );
    assert_eq!(state.second_marker, 23);
    assert_eq!(state.placement_stable, placement == "stable");
}
fn verify(
    state: &State,
    placement: &str,
    work: Option<Work>,
    operations: u64,
    initial_resources: u64,
) {
    verify_shared(state, placement);
    assert_eq!(
        state.counter,
        if matches!(work, Some(Work::ScalarWrite)) {
            999 + operations
        } else {
            7
        }
    );
    assert_eq!(state.primary_markers, vec![11, 11]);
    assert_eq!(state.first_marker, 11);
    assert_eq!(state.live_resources, initial_resources);
}
fn state_summary(state: &State) -> Value {
    let mut summary = serde_json::to_value(state).unwrap();
    summary.as_object_mut().unwrap().remove("payload");
    summary["payload_bytes"] = json!(state.payload.len());
    summary["payload_sha256"] = json!(hash(&state.payload));
    summary
}
fn capacities(pic: &PocketIc, cid: Principal) -> Value {
    let metrics = pic.canister_status(cid, None).unwrap().memory_metrics;
    json!({
        "wasm_capacity_bytes": metrics.wasm_memory_size.0.to_string().parse::<u64>().unwrap(),
        "stable_capacity_bytes": metrics.stable_memory_size.0.to_string().parse::<u64>().unwrap()
    })
}
fn main() {
    let args: Vec<_> = std::env::args_os().collect();
    assert_eq!(
        args.len(),
        5,
        "runner SOURCE_LABEL ARTIFACT_DIR OUTPUT_JSON POCKETIC_BINARY"
    );
    let label = args[1].to_str().unwrap();
    let artifacts = PathBuf::from(&args[2]);
    let output = PathBuf::from(&args[3]);
    let server = PathBuf::from(&args[4]);
    assert!(
        !output.exists(),
        "refusing to overwrite results: {}",
        output.display()
    );
    let server_hash = hash(&std::fs::read(&server).unwrap());
    assert_eq!(
        server_hash, "69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792",
        "PocketIC binary differs from the pinned cohort"
    );
    let source_manifest_bytes = std::fs::read(artifacts.join("source-manifest.json")).unwrap();
    let source_manifest: Value = serde_json::from_slice(&source_manifest_bytes).unwrap();
    verify_source(&artifacts, &source_manifest);
    let version = std::process::Command::new(&server)
        .arg("--version")
        .output()
        .unwrap();
    let version = String::from_utf8(version.stdout).unwrap();
    assert_eq!(version.trim(), "pocket-ic-server 16.0.0");
    let pic = PocketIcBuilder::new()
        .with_application_subnet()
        .with_server_binary(server.clone())
        .build();
    let mut report = json!({
        "status":"running", "label":label, "trials":3,
        "metric":"performance_counter(0); body includes root scope acquisition and finalization; inner includes normal service calls. DuplicateHandleWrite includes two initial field reads plus N set_primary(ChildPair { first: child, second: child }) calls, alternating two preexisting pinned children. Candid, argument validation, construction and verification excluded.",
        "workload":{"operations":[100,2048],"payload_bytes":8192,"snapshot":"restore installed populated state before every measured call","warmups":0},
        "provenance":{
            "pocketic_version":version.trim(),"pocketic_sha256":server_hash,
            "runner_sha256":hash(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),
            "runner_source_sha256":hash(include_bytes!("main.rs")),
            "runner_protocol_sha256":hash(include_bytes!("../../app/src/protocol.rs")),
            "runner_manifest_sha256":hash(include_bytes!("../Cargo.toml")),
            "app_source_manifest_sha256":hash(&source_manifest_bytes),"app_sources":source_manifest,
            "toolchain":std::fs::read_to_string(artifacts.join("toolchain.txt")).unwrap()
        },
        "artifacts":{}, "samples":[], "lifecycle_checks":[]
    });
    for placement in ["retained", "stable"] {
        let path = artifacts.join(format!("mixed-record-{placement}.wasm"));
        let wasm = std::fs::read(&path).unwrap();
        report["artifacts"][placement] =
            json!({"path":path,"sha256":hash(&wasm),"bytes":wasm.len()});
        for trial in 1..=3 {
            let cid = pic.create_canister();
            pic.add_cycles(cid, 100_000_000_000_000);
            pic.install_canister(cid, wasm.clone(), candid::encode_args(()).unwrap(), None);
            assert_eq!(
                pic.canister_status(cid, None).unwrap().module_hash,
                Some(Sha256::digest(&wasm).to_vec())
            );
            let initial = query(&pic, cid);
            assert!(initial.live_resources >= 4);
            verify(&initial, placement, None, 0, initial.live_resources);
            let initial_capacities = capacities(&pic, cid);
            pic.stop_canister(cid, None).unwrap();
            let snapshot = pic.take_canister_snapshot(cid, None, None).unwrap();
            for work in [
                Work::ScalarRead,
                Work::ScalarWrite,
                Work::DuplicateHandleWrite,
            ] {
                for operations in [100, 2048] {
                    pic.load_canister_snapshot(cid, None, snapshot.id.clone())
                        .unwrap();
                    pic.start_canister(cid, None).unwrap();
                    let measured: Measurement = update(&pic, cid, "measure", (work, operations));
                    let after = query(&pic, cid);
                    verify(
                        &after,
                        placement,
                        Some(work),
                        operations,
                        initial.live_resources,
                    );
                    assert_eq!(
                        measured.checksum,
                        if matches!(work, Work::ScalarRead) {
                            7 * operations
                        } else {
                            0
                        }
                    );
                    report["samples"].as_array_mut().unwrap().push(json!({
                        "placement":placement,"trial":trial,"work":work,"operations":operations,
                        "instructions":measured.instructions,"loop_instructions":measured.loop_instructions,"checksum":measured.checksum,
                        "before":state_summary(&initial),"after":state_summary(&after),
                        "before_capacity":initial_capacities,"after_capacity":capacities(&pic,cid),"verified":true
                    }));
                    save(&output, &report);
                    println!(
                        "{label}/{placement}/{work:?}/{operations} trial {trial}: {} body, {} inner",
                        measured.instructions, measured.loop_instructions
                    );
                    pic.stop_canister(cid, None).unwrap();
                }
            }
            // Deletion is a separate correctness qualification, never a timed sample.
            pic.load_canister_snapshot(cid, None, snapshot.id.clone())
                .unwrap();
            pic.start_canister(cid, None).unwrap();
            empty_update(&pic, cid, "remove_first_attachment");
            let still_duplicated = query(&pic, cid);
            verify_shared(&still_duplicated, placement);
            assert_eq!(still_duplicated.counter, 7);
            assert_eq!(still_duplicated.first_marker, 23);
            assert_eq!(still_duplicated.primary_markers, vec![11, 11]);
            assert_eq!(still_duplicated.live_resources, initial.live_resources);
            empty_update(&pic, cid, "remove_duplicate_attachments");
            let detached = query(&pic, cid);
            verify_shared(&detached, placement);
            assert_eq!(detached.counter, 7);
            assert_eq!(detached.first_marker, 23);
            assert_eq!(detached.primary_markers, vec![23, 23]);
            assert_eq!(detached.live_resources + 1, initial.live_resources);
            report["lifecycle_checks"]
                .as_array_mut()
                .unwrap()
                .push(json!({
                    "placement":placement,"trial":trial,"before":state_summary(&initial),
                    "after_removing_first_edge":state_summary(&still_duplicated),
                    "after_removing_last_duplicate_edges":state_summary(&detached),"verified":true
                }));
            save(&output, &report);
            pic.stop_canister(cid, None).unwrap();
            pic.delete_canister_snapshot(cid, None, snapshot.id)
                .unwrap();
            pic.delete_canister(cid, None).unwrap();
        }
    }
    assert_eq!(report["samples"].as_array().unwrap().len(), 36);
    assert_eq!(report["lifecycle_checks"].as_array().unwrap().len(), 6);
    for placement in ["retained", "stable"] {
        let path = artifacts.join(format!("mixed-record-{placement}.wasm"));
        assert_eq!(
            hash(&std::fs::read(path).unwrap()),
            report["artifacts"][placement]["sha256"].as_str().unwrap(),
            "Wasm changed during run"
        );
    }
    assert_eq!(
        hash(&std::fs::read(artifacts.join("source-manifest.json")).unwrap()),
        hash(&source_manifest_bytes)
    );
    verify_source(&artifacts, &source_manifest);
    report["source_and_wasm_rechecked_after_run"] = json!(true);
    report["status"] = json!("complete");
    save(&output, &report);
    println!(
        "PASS: 36 verified mixed-record samples and 6 duplicate-reference lifecycle checks: {}",
        output.display()
    );
}
