//! Real IC lifecycle qualification; never part of timed benchmark canisters.
mod conversion;
use candid::{CandidType, Deserialize, Principal, utils::ArgumentEncoder};
use map_bench_protocol::{
    State,
    api::{Measurement, Output, Request, checksum_step},
};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn verify(root: &Path, path: &Path) -> Value {
    let manifest: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    assert!(!manifest.as_object().unwrap().is_empty());
    for (relative, expected) in manifest.as_object().unwrap() {
        assert_eq!(
            digest(&std::fs::read(root.join(relative)).unwrap()),
            expected.as_str().unwrap(),
            "changed qualification source or artifact: {relative}"
        );
    }
    manifest
}

fn query<R: CandidType + for<'de> Deserialize<'de>, A: ArgumentEncoder>(
    pic: &PocketIc,
    cid: Principal,
    method: &str,
    args: A,
) -> R {
    let reply = pic
        .query_call(
            cid,
            Principal::anonymous(),
            method,
            candid::encode_args(args).unwrap(),
        )
        .unwrap_or_else(|error| panic!("query {method}: {error:?}"));
    candid::decode_one(&reply).unwrap()
}

fn update<R: CandidType + for<'de> Deserialize<'de>, A: ArgumentEncoder>(
    pic: &PocketIc,
    cid: Principal,
    method: &str,
    args: A,
) -> R {
    let reply = pic
        .update_call(
            cid,
            Principal::anonymous(),
            method,
            candid::encode_args(args).unwrap(),
        )
        .unwrap_or_else(|error| panic!("update {method}: {error:?}"));
    candid::decode_one(&reply).unwrap()
}

fn keys(seed: u64) -> Vec<u64> {
    ((1u64 << 60) + seed * 64..(1u64 << 60) + seed * 64 + 32).collect()
}

fn check(pic: &PocketIc, cid: Principal, keys: Vec<u64>) -> Output {
    query(
        pic,
        cid,
        "api_check",
        (Request {
            operation: "get".into(),
            keys,
            ..Request::default()
        },),
    )
}

fn check_present(pic: &PocketIc, cid: Principal, keys: Vec<u64>) -> Output {
    let expected: Vec<_> = keys.iter().copied().map(Some).collect();
    let output = check(pic, cid, keys);
    assert_eq!(output.values, expected);
    output
}

fn check_mutation(output: &Output, seed: u64) {
    let keys = keys(seed);
    assert_eq!(
        output.values,
        keys.iter().copied().map(Some).collect::<Vec<_>>()
    );
    assert_eq!(output.visited, 32);
    assert_eq!(output.checksum, keys.into_iter().fold(0, checksum_step));
}

fn memory(pic: &PocketIc, cid: Principal) -> Value {
    let status = pic.canister_status(cid, None).unwrap();
    let state: State = query(pic, cid, "state", ());
    json!({
        "wasm_capacity_bytes": status.memory_metrics.wasm_memory_size.0.to_string().parse::<u64>().unwrap(),
        "stable_capacity_bytes": status.memory_metrics.stable_memory_size.0.to_string().parse::<u64>().unwrap(),
        "state": state,
    })
}

fn stable_evidence(bytes: &[u8]) -> Value {
    json!({"bytes":bytes.len(), "sha256":digest(bytes)})
}

fn main() {
    let root = PathBuf::from(std::env::var_os("RSX_REPOSITORY").expect("RSX_REPOSITORY required"))
        .canonicalize()
        .unwrap();
    let out = std::env::var_os("RSX_NEW_COLLECTIONS_QUALIFICATION_OUT")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("research/artifacts/2026-10-17-new-collections/qualification"))
        .canonicalize()
        .unwrap();
    assert!(out.starts_with(root.join("research/artifacts")));
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    assert_eq!(arguments.len(), 2);
    let (kind, placement) = (&arguments[0], &arguments[1]);
    if kind == "conversion" {
        conversion::run(&root, &out, placement);
        return;
    }
    assert!(["radix-map", "hash-map", "hash-set", "bloom-filter"].contains(&kind.as_str()));
    assert!(["retained", "stable"].contains(&placement.as_str()));
    let label = format!("{kind}-{placement}");
    let sources = verify(&root, &out.join("sources.json"));
    let artifacts = verify(&root, &out.join("artifacts.json"));
    let server = PathBuf::from(std::env::var_os("POCKET_IC_BIN").unwrap())
        .canonicalize()
        .unwrap();
    let version = std::process::Command::new(&server)
        .arg("--version")
        .output()
        .unwrap();
    assert!(version.status.success());
    let version = String::from_utf8(version.stdout).unwrap();
    assert_eq!(version.trim(), "pocket-ic-server 16.0.0");
    let server_hash = digest(&std::fs::read(&server).unwrap());
    let wasm = std::fs::read(out.join(format!("wasm/{label}.wasm"))).unwrap();
    let profile: Value = serde_json::from_slice(
        &std::fs::read(out.join(format!("wasm/{label}.memory.json"))).unwrap(),
    )
    .unwrap();
    assert_eq!(profile["memory64"], true);
    assert_eq!(profile["pointer_width"], 64);
    assert_eq!(profile["address_limit"], 6u64 * 1024 * 1024 * 1024);
    let pic = PocketIcBuilder::new()
        .with_application_subnet()
        .with_server_binary(server)
        .build();
    let cid = pic.create_canister();
    pic.add_cycles(cid, 100_000_000_000_000);
    pic.install_canister(
        cid,
        wasm.clone(),
        candid::encode_args((4096u64,)).unwrap(),
        None,
    );
    assert_eq!(
        pic.canister_status(cid, None).unwrap().module_hash,
        Some(Sha256::digest(&wasm).to_vec())
    );
    let initial = memory(&pic, cid);
    let placement_counter = initial["state"]["counters"]
        .as_array()
        .unwrap()
        .iter()
        .find(|counter| counter[0] == "declared_placement_stable")
        .expect("fixture must report its compiled placement");
    assert_eq!(placement_counter[1], u64::from(placement == "stable"));
    assert_eq!(
        initial["state"]["entries"],
        if kind == "bloom-filter" {
            Value::Null
        } else {
            json!(0)
        }
    );
    let initial_keys: Vec<_> = (0..1024).collect();
    let population: Measurement = update(
        &pic,
        cid,
        "api_measure",
        (
            Request {
                operation: if kind == "hash-map" || kind == "radix-map" {
                    "put"
                } else {
                    "insert"
                }
                .into(),
                keys: initial_keys.clone(),
                ..Request::default()
            },
            false,
        ),
    );
    check_present(&pic, cid, initial_keys.clone());
    let committed: Output = update(&pic, cid, "qualification_mutate", (1u64,));
    check_mutation(&committed, 1);
    check_present(&pic, cid, keys(1));

    let mut discarded = Vec::new();
    for (operation, seed) in [("query", 2u64), ("trap", 3u64)] {
        let before_memory = memory(&pic, cid);
        let before_stable = pic.get_stable_memory(cid);
        // Bloom misses are approximate; compare the actual unchanged answers.
        let before_values = check(&pic, cid, keys(seed));
        let result = if operation == "query" {
            let output: Output = query(&pic, cid, "qualification_query_discard", (seed,));
            check_mutation(&output, seed);
            json!({"returned_after_mutation":output})
        } else {
            let error = pic
                .update_call(
                    cid,
                    Principal::anonymous(),
                    "qualification_trap",
                    candid::encode_args((seed,)).unwrap(),
                )
                .expect_err("mutation must trap");
            assert!(
                error
                    .reject_message
                    .contains("intentional collection qualification trap"),
                "{error:?}"
            );
            json!({"expected_reject":error.reject_message})
        };
        assert_eq!(
            memory(&pic, cid),
            before_memory,
            "discarded {operation} changed capacities or Store statistics"
        );
        assert_eq!(
            pic.get_stable_memory(cid),
            before_stable,
            "discarded {operation} changed IC stable bytes"
        );
        assert_eq!(
            check(&pic, cid, keys(seed)),
            before_values,
            "discarded {operation} changed logical answers"
        );
        check_present(&pic, cid, initial_keys.clone());
        check_present(&pic, cid, keys(1));
        let retry: Output = update(&pic, cid, "qualification_mutate", (seed,));
        check_mutation(&retry, seed);
        check_present(&pic, cid, keys(seed));
        discarded.push(
            json!({"operation":operation,"seed":seed,"before":before_memory,
            "stable_image":stable_evidence(&before_stable),"result":result,"retry_committed":true}),
        );
    }

    let before_upgrade = memory(&pic, cid);
    let stable_before_upgrade = pic.get_stable_memory(cid);
    // Same executable, exact same compiled root contract. The real IC invokes
    // the SDK lifecycle hooks and reconstructs transient service bindings.
    for _ in 0..64 {
        pic.tick();
    }
    pic.upgrade_eop_canister(cid, wasm.clone(), candid::encode_args(()).unwrap(), None)
        .expect("same-contract keep-memory upgrade");
    assert_eq!(
        pic.canister_status(cid, None).unwrap().module_hash,
        Some(Sha256::digest(&wasm).to_vec())
    );
    assert_eq!(pic.get_stable_memory(cid), stable_before_upgrade);
    assert_eq!(memory(&pic, cid)["state"], before_upgrade["state"]);
    check_present(&pic, cid, initial_keys.clone());
    for seed in 1..=3 {
        check_present(&pic, cid, keys(seed));
    }
    let after_upgrade: Output = update(&pic, cid, "qualification_mutate", (4u64,));
    check_mutation(&after_upgrade, 4);
    check_present(&pic, cid, keys(4));

    let before_boundaries = memory(&pic, cid);
    let boundaries: Vec<u64> = update(&pic, cid, "qualification_boundaries", ());
    match kind.as_str() {
        "hash-map" => assert_eq!(boundaries, [4080, 17, 128, 1]),
        "hash-set" => assert_eq!(boundaries, [64, 32, 32]),
        "radix-map" => assert_eq!(boundaries, [4097, 4096, 4095, 4096]),
        "bloom-filter" => {
            assert_eq!(boundaries.len(), 5);
            assert!(boundaries[0] > 0 && boundaries[1] > 0);
            assert!(boundaries[2] > 0 && boundaries[2] <= boundaries[1]);
            assert_eq!(&boundaries[3..], &[0, 256]);
        }
        _ => unreachable!(),
    }
    check_present(&pic, cid, initial_keys);
    for seed in 1..=4 {
        check_present(&pic, cid, keys(seed));
    }
    let final_memory = memory(&pic, cid);
    assert_eq!(
        final_memory["state"]["entries"],
        before_boundaries["state"]["entries"]
    );
    assert_eq!(
        final_memory["state"]["entries"],
        if kind == "bloom-filter" {
            Value::Null
        } else {
            json!(1152)
        }
    );
    verify(&root, &out.join("sources.json"));
    verify(&root, &out.join("artifacts.json"));
    let report = json!({
        "status":"complete", "kind":kind, "placement":placement, "canister_id":cid.to_text(),
        "provenance_checked_before_execution_and_report":true,
        "provenance":{"sources":sources,"artifacts":artifacts,"pocketic_version":version.trim(),
            "pocketic_sha256":server_hash,"runner_sha256":digest(&std::fs::read(std::env::current_exe().unwrap()).unwrap())},
        "initial":initial, "population_instructions":population.instructions, "discarded_mutations":discarded,
        "upgrade":{"mode":"keep","same_artifact_and_exact_compiled_root_contract":true,
            "sdk_lifecycle_and_transient_binding_reload":true,"stable_image":stable_evidence(&stable_before_upgrade),
            "post_upgrade_mutation_committed":true},
        "boundary_probe":{"values":boundaries,"temporary_resources_only":true,
            "edge_payloads_persisted_across_upgrade":false},
        "final":final_memory,
        "qualification_not_performance_comparison":true,
    });
    let path = out.join(format!("{label}.json"));
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .unwrap();
    file.write_all(&serde_json::to_vec_pretty(&report).unwrap())
        .unwrap();
    file.write_all(b"\n").unwrap();
    println!(
        "PASS {label}: actual IC lifecycle, query discard, trap rollback, retry, and boundaries"
    );
}
