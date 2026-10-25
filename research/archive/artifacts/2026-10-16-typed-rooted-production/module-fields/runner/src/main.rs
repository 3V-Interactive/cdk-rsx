#[path = "../../baseline-app/src/protocol.rs"]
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
fn query<R: CandidType + for<'de> Deserialize<'de>>(pic: &PocketIc, cid: Principal) -> R {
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
    args: A,
) -> R {
    let bytes = pic
        .update_call(
            cid,
            Principal::anonymous(),
            "measure",
            candid::encode_args(args).unwrap(),
        )
        .unwrap();
    candid::decode_one(&bytes).unwrap()
}
fn save(path: &Path, value: &Value) {
    std::fs::write(path, serde_json::to_vec_pretty(value).unwrap()).unwrap();
}
fn verify(state: &State, placement: &str, work: Option<Work>, pairs: u64) {
    assert_eq!(state.neighbor, 97);
    assert_eq!(state.label, "sentinel label");
    assert_eq!(state.cell, 11);
    assert_eq!(state.placement_stable, placement == "stable");
    assert_eq!(
        state.counter,
        if matches!(work, Some(Work::ScalarWrite)) {
            1000 + 2 * pairs
        } else {
            7
        }
    );
    let mut expected = vec![13];
    if matches!(work, Some(Work::DequePush)) {
        expected.extend(1001..=1000 + 2 * pairs);
    }
    assert_eq!(state.sequence, expected);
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
    let mut report = json!({"status":"running", "label":label,"trials":3,
        "metric":"performance_counter(0); body includes root::read/root::with acquisition and finalization; inner includes two startup-injected client services per pair; Candid, input validation and post-call verification excluded",
        "workload":{"pairs":[1,32,1024],"field_operations_per_pair":2,"snapshot":"restore fresh populated installed snapshot before each measured call","warmups":0},
        "provenance":{"pocketic_version":version.trim(),"pocketic_sha256":hash(&std::fs::read(&server).unwrap()),"runner_sha256":hash(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),"toolchain":std::fs::read_to_string(artifacts.join("toolchain.txt")).unwrap()},"artifacts":{},"samples":[]});
    for placement in ["retained", "stable"] {
        let path = artifacts.join(format!("module-fields-{placement}.wasm"));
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
            let initial: State = query(&pic, cid);
            verify(&initial, placement, None, 0);
            pic.stop_canister(cid, None).unwrap();
            let snapshot = pic.take_canister_snapshot(cid, None, None).unwrap();
            for work in [
                Work::ScalarRead,
                Work::ScalarWrite,
                Work::CellRead,
                Work::DequeRead,
                Work::DequePush,
            ] {
                for pairs in [1, 32, 1024] {
                    pic.load_canister_snapshot(cid, None, snapshot.id.clone())
                        .unwrap();
                    pic.start_canister(cid, None).unwrap();
                    let measured: Measurement = update(&pic, cid, (work, pairs));
                    let after: State = query(&pic, cid);
                    verify(&after, placement, Some(work), pairs);
                    let expected_checksum = match work {
                        Work::ScalarRead => 14 * pairs,
                        Work::CellRead => 22 * pairs,
                        Work::DequeRead => 26 * pairs,
                        _ => 0,
                    };
                    assert_eq!(measured.checksum, expected_checksum);
                    let metrics = pic.canister_status(cid, None).unwrap().memory_metrics;
                    let wasm_bytes = metrics
                        .wasm_memory_size
                        .0
                        .to_string()
                        .parse::<u64>()
                        .unwrap();
                    let stable_bytes = metrics
                        .stable_memory_size
                        .0
                        .to_string()
                        .parse::<u64>()
                        .unwrap();
                    report["samples"].as_array_mut().unwrap().push(json!({"placement":placement,"trial":trial,"work":work,"pairs":pairs,"operations":pairs*2,"instructions":measured.instructions,"loop_instructions":measured.loop_instructions,"checksum":measured.checksum,"state":after,"wasm_capacity_bytes":wasm_bytes,"stable_capacity_bytes":stable_bytes,"verified":true}));
                    save(&output, &report);
                    println!(
                        "{label}/{placement}/{work:?}/{pairs} trial {trial}: {} body, {} loop",
                        measured.instructions, measured.loop_instructions
                    );
                    pic.stop_canister(cid, None).unwrap();
                }
            }
            pic.delete_canister_snapshot(cid, None, snapshot.id)
                .unwrap();
            pic.delete_canister(cid, None).unwrap();
        }
    }
    report["status"] = json!("complete");
    save(&output, &report);
    assert_eq!(report["samples"].as_array().unwrap().len(), 90);
    println!(
        "PASS: 90 verified complete-rooted module samples: {}",
        output.display()
    );
}
