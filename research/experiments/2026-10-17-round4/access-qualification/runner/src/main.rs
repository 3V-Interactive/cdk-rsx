//! Actual-query control for transient bound-field caching, through the SDK.
use candid::{CandidType, Deserialize, Principal, utils::ArgumentEncoder};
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
            "changed frozen input: {relative}"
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

fn update_unit<A: ArgumentEncoder>(pic: &PocketIc, cid: Principal, method: &str, args: A) {
    let reply = pic
        .update_call(
            cid,
            Principal::anonymous(),
            method,
            candid::encode_args(args).unwrap(),
        )
        .unwrap_or_else(|error| panic!("update {method}: {error:?}"));
    candid::decode_args::<()>(&reply).unwrap();
}

fn repeated(values: [u64; 4]) -> Vec<u64> {
    values.into_iter().chain(values).collect()
}

fn check_measurement(result: &[u64], expected: [u64; 4]) {
    assert_eq!(result.len(), 9);
    assert!(result[0] > 0);
    assert_eq!(&result[1..], repeated(expected));
}

fn capacities(pic: &PocketIc, cid: Principal) -> Value {
    let status = pic.canister_status(cid, None).unwrap();
    json!({
        "wasm_bytes": status.memory_metrics.wasm_memory_size.0.to_string().parse::<u64>().unwrap(),
        "stable_bytes": status.memory_metrics.stable_memory_size.0.to_string().parse::<u64>().unwrap(),
    })
}

fn install(pic: &PocketIc, wasm: &[u8]) -> Principal {
    let cid = pic.create_canister();
    pic.add_cycles(cid, 100_000_000_000_000);
    pic.install_canister(cid, wasm.to_vec(), candid::encode_args(()).unwrap(), None);
    assert_eq!(
        pic.canister_status(cid, None).unwrap().module_hash,
        Some(Sha256::digest(wasm).to_vec())
    );
    cid
}

fn main() {
    let root = PathBuf::from(std::env::var_os("RSX_REPOSITORY").unwrap())
        .canonicalize()
        .unwrap();
    let out = PathBuf::from(std::env::var_os("RSX_ACCESS_QUALIFICATION_OUT").unwrap())
        .canonicalize()
        .unwrap();
    assert!(out.starts_with(root.join("research/artifacts/2026-10-17-round4")));
    let args: Vec<_> = std::env::args().skip(1).collect();
    assert_eq!(args.len(), 2);
    let (variant, placement) = (&args[0], &args[1]);
    assert!(["control", "selected"].contains(&variant.as_str()));
    assert!(["retained", "stable"].contains(&placement.as_str()));
    let sources = verify(&root, &out.join("sources.json"));
    let artifacts = verify(&root, &out.join("artifacts.json"));
    let control_sources = verify(&root, &out.join("control/archived-sources.json"));
    let control_artifacts = verify(&root, &out.join("control/artifacts.json"));
    let artifact_dir = if variant == "control" {
        out.join("control")
    } else {
        out.clone()
    };
    let wasm = std::fs::read(artifact_dir.join(format!("wasm/access-{placement}.wasm"))).unwrap();
    let profile: Value = serde_json::from_slice(
        &std::fs::read(artifact_dir.join(format!("wasm/access-{placement}.memory.json"))).unwrap(),
    )
    .unwrap();
    assert_eq!(profile["memory64"], true);
    assert_eq!(profile["pointer_width"], 64);
    assert_eq!(profile["address_limit"], 6u64 * 1024 * 1024 * 1024);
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
    let pic = PocketIcBuilder::new()
        .with_application_subnet()
        .with_server_binary(server)
        .build();

    let mut observations = Vec::new();
    let mut nonce = 0u64;
    for scenario in [
        "cold_queries",
        "warm_binding",
        "scalar_replacement",
        "handle_replacement",
        "cell_mutation",
        "dynamic_child",
        "cold_scalar",
        "cold_handle",
        "dynamic_scalar",
        "dynamic_handle",
    ] {
        // No initial field query: a fresh service binding must genuinely be cold.
        let cid = install(&pic, &wasm);
        let mut expected = [11, 22, 33, 44];
        if matches!(
            scenario,
            "warm_binding" | "scalar_replacement" | "handle_replacement" | "cell_mutation"
        ) {
            assert_eq!(
                update::<Vec<u64>, _>(&pic, cid, "warm", ()),
                repeated(expected)
            );
        }
        match scenario {
            "scalar_replacement" => {
                update_unit(&pic, cid, "replace_scalars", (100u64,));
                expected = [101, 102, 103, 44];
            }
            "handle_replacement" => {
                update_unit(&pic, cid, "replace_handle", (200u64,));
                expected = [11, 22, 33, 204];
            }
            "cell_mutation" => {
                update_unit(&pic, cid, "set_cell", (404u64,));
                expected = [11, 22, 33, 404];
            }
            "dynamic_child" | "dynamic_scalar" | "dynamic_handle" => {
                expected = [101, 102, 103, 104]
            }
            _ => {}
        }
        let before = capacities(&pic, cid);
        let stable_before = pic.get_stable_memory(cid);
        for repetition in 0..3u64 {
            nonce += 1;
            let measured: Vec<u64> = match scenario {
                "cold_scalar" | "dynamic_scalar" => query(
                    &pic,
                    cid,
                    "measure_scalar",
                    (nonce, scenario == "dynamic_scalar"),
                ),
                "cold_handle" | "dynamic_handle" => query(
                    &pic,
                    cid,
                    "measure_handle",
                    (nonce, scenario == "dynamic_handle"),
                ),
                "dynamic_child" => query(&pic, cid, "measure_dynamic", (nonce,)),
                _ => query(&pic, cid, "measure", (nonce,)),
            };
            assert!(measured[0] > 0);
            match scenario {
                "cold_scalar" | "dynamic_scalar" => assert_eq!(&measured[1..], [expected[0]]),
                "cold_handle" | "dynamic_handle" => {
                    assert_eq!(&measured[1..], [1]);
                }
                _ => check_measurement(&measured, expected),
            }
            let after = capacities(&pic, cid);
            assert_eq!(after, before, "query changed memory capacity");
            assert_eq!(
                pic.get_stable_memory(cid),
                stable_before,
                "query changed stable bytes"
            );
            observations.push(
                json!({"scenario":scenario,"repetition":repetition,"query_nonce":nonce,
                "query_body_instructions":measured[0],"values":&measured[1..],
                "before":before,"after":after,"canister_id":cid.to_text(),
                "stable_image_sha256":digest(&stable_before)}),
            );
        }
        if matches!(scenario, "cold_handle" | "dynamic_handle") {
            nonce += 1;
            let method = if scenario == "dynamic_handle" {
                "measure_dynamic"
            } else {
                "measure"
            };
            check_measurement(&query::<Vec<u64>, _>(&pic, cid, method, (nonce,)), expected);
        }
    }
    assert_eq!(observations.len(), 30);

    // A failed setter+getter fills revision N+1 before the whole execution traps.
    // The successful retry uses different bytes while reaching that same revision.
    let cid = install(&pic, &wasm);
    let original = [11, 22, 33, 44];
    assert_eq!(
        update::<Vec<u64>, _>(&pic, cid, "warm", ()),
        repeated(original)
    );
    let before_trap = capacities(&pic, cid);
    let stable_before_trap = pic.get_stable_memory(cid);
    let rejected = pic
        .update_call(
            cid,
            Principal::anonymous(),
            "replace_trap",
            candid::encode_args((1000u64,)).unwrap(),
        )
        .expect_err("setter/getter fixture must trap");
    assert!(
        rejected
            .reject_message
            .contains("intentional bound-field-cache rollback")
    );
    assert_eq!(capacities(&pic, cid), before_trap);
    assert_eq!(pic.get_stable_memory(cid), stable_before_trap);
    nonce += 1;
    check_measurement(
        &query::<Vec<u64>, _>(&pic, cid, "measure", (nonce,)),
        original,
    );
    let retried = [2001, 2002, 2003, 2004];
    assert_eq!(
        update::<Vec<u64>, _>(&pic, cid, "replace", (2000u64,)),
        repeated(retried)
    );
    nonce += 1;
    check_measurement(
        &query::<Vec<u64>, _>(&pic, cid, "measure", (nonce,)),
        retried,
    );
    for _ in 0..64 {
        pic.tick();
    }
    pic.upgrade_eop_canister(cid, wasm.clone(), candid::encode_args(()).unwrap(), None)
        .expect("same-contract KEEP reload");
    assert_eq!(
        pic.canister_status(cid, None).unwrap().module_hash,
        Some(Sha256::digest(&wasm).to_vec())
    );
    nonce += 1;
    check_measurement(
        &query::<Vec<u64>, _>(&pic, cid, "measure", (nonce,)),
        retried,
    );
    assert_eq!(
        update::<Vec<u64>, _>(&pic, cid, "replace", (3000u64,)),
        repeated([3001, 3002, 3003, 3004])
    );
    check_measurement(
        &query::<Vec<u64>, _>(&pic, cid, "measure", (nonce + 1,)),
        [3001, 3002, 3003, 3004],
    );
    verify(&root, &out.join("sources.json"));
    verify(&root, &out.join("artifacts.json"));
    verify(&root, &out.join("control/archived-sources.json"));
    verify(&root, &out.join("control/artifacts.json"));
    let report = json!({"status":"complete","variant":variant,"placement":placement,
        "provenance_checked_before_execution_and_report":true,
        "provenance":{"sources":sources,"artifacts":artifacts,"control_sources":control_sources,"control_artifacts":control_artifacts,
            "pocketic_version":version.trim(),"pocketic_sha256":server_hash,"runner_sha256":digest(&std::fs::read(std::env::current_exe().unwrap()).unwrap())},
        "interval":"counter0 around exactly one root::read in an actual query; separate scalar-only, handle-only and two-pass multi-field cases",
        "fresh_canister_per_scenario":true,"repeated_queries_per_scenario":3,
        "query_nonce_outside_counter_defeats_replica_response_cache":true,"repetitions_are_not_independent_installs":true,"control_commit":"c2ae4fa",
        "observations":observations,
        "lifecycle":{"trap_after_setter_and_getter":true,"retry_different_bytes_at_restored_revision":true,
            "stable_image_before_trap_sha256":digest(&stable_before_trap),"capacities_before_trap":before_trap,
            "expected_reject":rejected.reject_message,"same_contract_keep_rebinding":true,"post_upgrade_replacement":true},
        "scope":"body instruction control, not end-to-end query latency; retained logical values and capacities, not a full Wasm-memory image"});
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(out.join(format!("{variant}-{placement}.json")))
        .unwrap();
    file.write_all(&serde_json::to_vec_pretty(&report).unwrap())
        .unwrap();
    file.write_all(b"\n").unwrap();
    println!("PASS {variant}-{placement}: 30 actual query observations, trap/retry and KEEP");
}
