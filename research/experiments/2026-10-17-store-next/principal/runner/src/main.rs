//! Narrow workload on the existing official PocketIC 16 Rust client.
use candid::{CandidType, Deserialize, Principal, utils::ArgumentEncoder};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn call<R: CandidType + for<'de> Deserialize<'de>, A: ArgumentEncoder>(
    pic: &PocketIc,
    cid: Principal,
    caller: Principal,
    query: bool,
    method: &str,
    args: A,
) -> R {
    let args = candid::encode_args(args).unwrap();
    let bytes = if query {
        pic.query_call(cid, caller, method, args)
    } else {
        pic.update_call(cid, caller, method, args)
    }
    .unwrap_or_else(|error| panic!("{method}: {error:?}"));
    candid::decode_one(&bytes).unwrap()
}
fn snapshot(pic: &PocketIc, cid: Principal) -> (Principal, Vec<u64>) {
    let bytes = pic
        .query_call(
            cid,
            Principal::anonymous(),
            "snapshot",
            candid::encode_args(()).unwrap(),
        )
        .unwrap();
    candid::decode_args(&bytes).unwrap()
}
fn memory(pic: &PocketIc, cid: Principal) -> Value {
    let status = pic.canister_status(cid, None).unwrap();
    let metrics = status.memory_metrics;
    let stats: Vec<u64> = call(pic, cid, Principal::anonymous(), true, "stats", ());
    json!({"wasm_capacity_bytes": metrics.wasm_memory_size.0.to_string(),
        "stable_capacity_bytes": metrics.stable_memory_size.0.to_string(), "store_stats": stats})
}
fn main() {
    let mut args = std::env::args_os().skip(1);
    let wasm_path = PathBuf::from(args.next().unwrap());
    let output = PathBuf::from(args.next().unwrap());
    assert!(args.next().is_none());
    let wasm = std::fs::read(&wasm_path).unwrap();
    let server = PathBuf::from(std::env::var_os("POCKET_IC_BIN").unwrap())
        .canonicalize()
        .unwrap();
    let version = std::process::Command::new(&server)
        .arg("--version")
        .output()
        .unwrap();
    assert!(version.status.success());
    assert_eq!(
        String::from_utf8_lossy(&version.stdout).trim(),
        "pocket-ic-server 16.0.0"
    );
    let pic = PocketIcBuilder::new()
        .with_application_subnet()
        .with_server_binary(server.clone())
        .build();
    let mut cases = Vec::new();
    let anonymous = Principal::anonymous();
    for stable in [false, true] {
        for population in [40u64, 1024] {
            for trial in 0..3 {
                let cid = pic.create_canister();
                pic.add_cycles(cid, 100_000_000_000_000);
                pic.install_canister(
                    cid,
                    wasm.clone(),
                    candid::encode_args((stable,)).unwrap(),
                    None,
                );
                assert_eq!(
                    pic.canister_status(cid, None).unwrap().module_hash,
                    Some(Sha256::digest(&wasm).to_vec())
                );
                let prepare = pic
                    .update_call(
                        cid,
                        anonymous,
                        "prepare",
                        candid::encode_args((population,)).unwrap(),
                    )
                    .unwrap();
                candid::decode_args::<()>(&prepare).unwrap();
                let sum = population * (population - 1) / 2 * 3;
                assert_eq!(
                    snapshot(&pic, cid),
                    (
                        Principal::management_canister(),
                        vec![7, population, population, sum, sum, 4096, 123]
                    )
                );
                let before = memory(&pic, cid);
                let mut samples = Vec::new();
                for query in [true, false] {
                    let mode = if query { "query" } else { "update_read" };
                    for (name, caller, expected) in [
                        ("owner_auth", Principal::management_canister(), 1u64),
                        ("writer_auth", anonymous, 1),
                        ("denied_auth", Principal::from_slice(&[99]), 0),
                    ] {
                        let method = if query {
                            "authorize_query"
                        } else {
                            "authorize_update"
                        };
                        let result: Vec<u64> = call(&pic, cid, caller, query, method, ());
                        assert_eq!(result[1], expected);
                        samples.push(json!({"mode": mode, "operation": name, "count": 1,
                            "caller_bytes": caller.as_slice(), "body_instructions": result[0]}));
                    }
                    for count in [1u64, 32] {
                        for (name, kind, index, expected) in [
                            ("principal_hit", 3u8, population / 2, population / 2 * 3),
                            ("principal_miss", 3, population + 10, u64::MAX),
                            ("u64_hit", 4, population / 2, population / 2 * 3),
                            ("u64_miss", 4, population + 10, u64::MAX),
                            ("scalar_get", 5, 0, 7),
                            ("summary_get", 6, 0, 4096),
                        ] {
                            let method = if query { "read_query" } else { "read_update" };
                            let result: Vec<u64> =
                                call(&pic, cid, anonymous, query, method, (kind, index, count));
                            assert_eq!(result[1], expected.wrapping_mul(count));
                            samples.push(json!({"mode": mode, "operation": name, "count": count, "body_instructions": result[0]}));
                        }
                    }
                }
                let saved = snapshot(&pic, cid);
                assert!(
                    pic.update_call(
                        cid,
                        anonymous,
                        "mutate_trap",
                        candid::encode_args(()).unwrap()
                    )
                    .is_err()
                );
                assert_eq!(snapshot(&pic, cid), saved);
                assert_eq!(
                    memory(&pic, cid),
                    before,
                    "trap must preserve both physical capacities and logical allocations"
                );
                for (name, kind, index, value) in [
                    ("principal_replace", 1u8, population / 2, 2000u64),
                    ("u64_replace", 2, population / 2, 2000),
                    ("principal_insert", 1, population + 1, 3000),
                    ("u64_insert", 2, population + 1, 3000),
                    ("principal_remove", 4, population + 1, 0),
                    ("u64_remove", 5, population + 1, 0),
                    ("owner_set", 0, 0, 1234),
                    ("scalar_set", 3, 0, 8),
                ] {
                    let instructions: u64 = call(
                        &pic,
                        cid,
                        anonymous,
                        false,
                        "write_sample",
                        (kind, index, value),
                    );
                    samples.push(json!({"mode": "update", "operation": name, "count": 1, "body_instructions": instructions}));
                }
                let new_sum = sum - (population / 2 * 3) + 2000;
                assert_eq!(
                    snapshot(&pic, cid),
                    (
                        Principal::from_slice(&1234u64.to_be_bytes()),
                        vec![8, population, population, new_sum, new_sum, 4096, 123]
                    )
                );
                let after = memory(&pic, cid);
                cases.push(
                    json!({"placement": if stable { "stable" } else { "retained" },
                    "population": population, "trial": trial, "before": before, "after": after,
                    "fixed_field_and_map_trap_rollback": true, "samples": samples}),
                );
                pic.stop_canister(cid, None).unwrap();
                pic.delete_canister(cid, None).unwrap();
            }
        }
    }
    let result = json!({"status": "complete", "wasm": wasm_path, "wasm_sha256": hash(&wasm),
        "pocket_ic_version": String::from_utf8_lossy(&version.stdout).trim(),
        "pocket_ic_sha256": hash(&std::fs::read(&server).unwrap()),
        "measure": "performance_counter(0) delta around the root read/write scope; excludes ingress decoding and reply serialization",
        "store_stats_fields": ["logical_bytes", "allocated_blocks", "allocated_bytes", "live_resources", "retired_resources", "retained_logical_bytes", "stable_logical_bytes", "private_slots", "private_slot_bytes", "pool_reserved_bytes"],
        "cases": cases});
    std::fs::write(output, serde_json::to_vec_pretty(&result).unwrap()).unwrap();
}
