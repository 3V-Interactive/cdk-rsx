//! Sequence consumer screen using the same pinned client and call pattern.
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
    query: bool,
    method: &str,
    args: A,
) -> R {
    let args = candid::encode_args(args).unwrap();
    let bytes = if query {
        pic.query_call(cid, Principal::anonymous(), method, args)
    } else {
        pic.update_call(cid, Principal::anonymous(), method, args)
    }
    .unwrap_or_else(|error| panic!("{method}: {error:?}"));
    candid::decode_one(&bytes).unwrap()
}
fn memory(pic: &PocketIc, cid: Principal) -> Value {
    let status = pic.canister_status(cid, None).unwrap();
    let stats: Vec<u64> = call(pic, cid, true, "stats", ());
    json!({"wasm_capacity_bytes": status.memory_metrics.wasm_memory_size.0.to_string(),
        "stable_capacity_bytes": status.memory_metrics.stable_memory_size.0.to_string(), "store_stats": stats})
}
fn sum(from: u64, count: u64) -> u64 {
    count * (2 * from + count - 1) / 2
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
    for stable in [false, true] {
        for population in [100u64, 10_000] {
            for trial in 0..3 {
                let cid = pic.create_canister();
                pic.add_cycles(cid, 100_000_000_000_000);
                pic.install_canister(
                    cid,
                    wasm.clone(),
                    candid::encode_args((stable, population)).unwrap(),
                    None,
                );
                assert_eq!(
                    pic.canister_status(cid, None).unwrap().module_hash,
                    Some(Sha256::digest(&wasm).to_vec())
                );
                for from in (0..population).step_by(256) {
                    let reply = pic
                        .update_call(
                            cid,
                            Principal::anonymous(),
                            "prepare",
                            candid::encode_args((from, (population - from).min(256))).unwrap(),
                        )
                        .unwrap();
                    candid::decode_args::<()>(&reply).unwrap();
                }
                let snapshot: Vec<u64> = call(&pic, cid, true, "snapshot", ());
                assert_eq!(
                    snapshot,
                    [
                        population, population, 0, population, population, population
                    ]
                    .repeat(2)
                );
                let before = memory(&pic, cid);
                let mut samples = Vec::new();
                for query in [true, false] {
                    let mode = if query { "query" } else { "update_read" };
                    let method = if query { "read_query" } else { "read_update" };
                    for (kind, name) in [
                        (0u8, "principal_deque_get"),
                        (1, "principal_ring_get"),
                        (2, "principal_log_get"),
                        (6, "u64_deque_get"),
                        (7, "u64_ring_get"),
                        (8, "u64_log_get"),
                    ] {
                        for count in [1u64, 32] {
                            let result: Vec<u64> =
                                call(&pic, cid, query, method, (kind, population / 2, count));
                            assert_eq!(result[1], population / 2 * count);
                            samples.push(json!({"mode":mode,"operation":name,"count":count,"body_instructions":result[0]}));
                        }
                    }
                    for (kind, name) in [
                        (3u8, "principal_deque_scan"),
                        (4, "principal_ring_scan"),
                        (5, "principal_log_scan"),
                        (9, "u64_deque_scan"),
                        (10, "u64_ring_scan"),
                        (11, "u64_log_scan"),
                    ] {
                        for (index, count) in [(31u64, 32u64), (0, population)] {
                            let result: Vec<u64> =
                                call(&pic, cid, query, method, (kind, index, count));
                            assert_eq!(result[1], sum(index, count));
                            samples.push(json!({"mode":mode,"operation":name,"count":count,"body_instructions":result[0]}));
                        }
                    }
                    for count in [1u64, 32] {
                        let result: Vec<u64> = call(&pic, cid, query, method, (12u8, 0u64, count));
                        assert_eq!(result[1], 7 * count);
                        samples.push(json!({"mode":mode,"operation":"scalar_get","count":count,"body_instructions":result[0]}));
                    }
                }
                for count in [1u64, 32] {
                    let value = population + if count == 32 { 1 } else { 0 };
                    for (kind, name) in [
                        (0u8, "principal_deque_push_back"),
                        (1, "principal_deque_pop_back"),
                        (2, "principal_deque_push_front"),
                        (3, "principal_deque_pop_front"),
                        (4, "principal_ring_push"),
                        (5, "principal_log_append"),
                        (6, "u64_deque_push_back"),
                        (7, "u64_deque_pop_back"),
                        (8, "u64_deque_push_front"),
                        (9, "u64_deque_pop_front"),
                        (10, "u64_ring_push"),
                        (11, "u64_log_append"),
                    ] {
                        let result: Vec<u64> =
                            call(&pic, cid, false, "write_sample", (kind, value, count));
                        assert_eq!(result[1], sum(value, count));
                        samples.push(json!({"mode":"update","operation":name,"count":count,"body_instructions":result[0]}));
                    }
                }
                let snapshot: Vec<u64> = call(&pic, cid, true, "snapshot", ());
                assert_eq!(
                    snapshot,
                    [
                        population,
                        population,
                        33,
                        population + 33,
                        population + 33,
                        population + 33
                    ]
                    .repeat(2)
                );
                for kind in [4u8, 10] {
                    let result: Vec<u64> =
                        call(&pic, cid, true, "read_query", (kind, 33u64, population));
                    assert_eq!(result[1], sum(33, population));
                }
                let after = memory(&pic, cid);
                cases.push(json!({"placement":if stable {"stable"} else {"retained"},"population":population,"trial":trial,
                    "before":before,"after":after,"values_and_population_verified":true,"samples":samples}));
                pic.stop_canister(cid, None).unwrap();
                pic.delete_canister(cid, None).unwrap();
            }
        }
    }
    let result = json!({"status":"complete","wasm":wasm_path,"wasm_sha256":hash(&wasm),
        "pocket_ic_version":String::from_utf8_lossy(&version.stdout).trim(),"pocket_ic_sha256":hash(&std::fs::read(&server).unwrap()),
        "measure":"performance_counter(0) delta around the root read/write scope; excludes ingress decoding and reply serialization",
        "store_stats_fields":["logical_bytes","allocated_blocks","allocated_bytes","live_resources","retired_resources","retained_logical_bytes","stable_logical_bytes","private_slots","private_slot_bytes","pool_reserved_bytes"],"cases":cases});
    std::fs::write(output, serde_json::to_vec_pretty(&result).unwrap()).unwrap();
}
