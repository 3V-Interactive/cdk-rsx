//! Identical ordinary-record workloads on fresh baseline and candidate canisters.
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
fn restore(pic: &PocketIc, cid: Principal, kind: u8, width: u8, key: u64, id: &[u8]) {
    let reply = pic
        .update_call(
            cid,
            Principal::anonymous(),
            "restore",
            candid::encode_args((kind, width, key, id)).unwrap(),
        )
        .unwrap();
    candid::decode_args::<()>(&reply).unwrap();
}
fn memory(pic: &PocketIc, cid: Principal) -> Value {
    let status = pic.canister_status(cid, None).unwrap();
    let store: Vec<(String, u64)> = query(pic, cid, "state", ());
    json!({"wasm_bytes":status.memory_metrics.wasm_memory_size.0.to_string().parse::<u64>().unwrap(),
        "stable_bytes":status.memory_metrics.stable_memory_size.0.to_string().parse::<u64>().unwrap(),
        "store":store.into_iter().collect::<std::collections::BTreeMap<_,_>>()})
}
fn value(width: u8, key: u64) -> u64 {
    if width == 8 {
        key * 3 + 7
    } else {
        key * 8 + 18
    }
}
fn sum(width: u8, count: u64) -> u64 {
    if width == 8 {
        3 * count * (count - 1) / 2 + 7 * count
    } else {
        8 * count * (count - 1) / 2 + 18 * count
    }
}

fn main() {
    let root = PathBuf::from(std::env::var_os("RSX_REPOSITORY").unwrap())
        .canonicalize()
        .unwrap();
    let out = PathBuf::from(std::env::var_os("RSX_RECORD_COMPANION_OUT").unwrap())
        .canonicalize()
        .unwrap();
    assert!(out.starts_with(root.join("research/artifacts/2026-10-17-round8")));
    let args: Vec<_> = std::env::args().skip(1).collect();
    assert_eq!(args.len(), 2);
    let (variant, placement) = (&args[0], &args[1]);
    assert!(["control", "selected"].contains(&variant.as_str()));
    assert!(["retained", "stable"].contains(&placement.as_str()));
    let sources = verify(&root, &out.join("sources.json"));
    let artifacts = verify(&root, &out.join("artifacts.json"));
    let control_sources = verify(&root, &out.join("control/archived-sources.json"));
    let control_artifacts = verify(&root, &out.join("control/artifacts.json"));
    let directory = if variant == "control" {
        out.join("control")
    } else {
        out.clone()
    };
    let wasm = std::fs::read(directory.join(format!("wasm/record-{placement}.wasm"))).unwrap();
    let profile: Value = serde_json::from_slice(
        &std::fs::read(directory.join(format!("wasm/record-{placement}.memory.json"))).unwrap(),
    )
    .unwrap();
    assert_eq!(profile["memory64"], true);
    assert_eq!(profile["pointer_width"], 64);
    let server = PathBuf::from(std::env::var_os("POCKET_IC_BIN").unwrap())
        .canonicalize()
        .unwrap();
    let version = std::process::Command::new(&server)
        .arg("--version")
        .output()
        .unwrap();
    assert!(version.status.success());
    assert_eq!(
        String::from_utf8(version.stdout).unwrap().trim(),
        "pocket-ic-server 16.0.0"
    );
    let server_hash = digest(&std::fs::read(&server).unwrap());
    let pic = PocketIcBuilder::new()
        .with_application_subnet()
        .with_server_binary(server)
        .build();
    let mut observations = Vec::new();
    let mut populations = Vec::new();
    for kind in [0u8, 1] {
        for width in [8u8, 16] {
            for size in [100u64, 100_000] {
                let cid = pic.create_canister();
                pic.add_cycles(cid, 100_000_000_000_000);
                pic.install_canister(cid, wasm.clone(), candid::encode_args(()).unwrap(), None);
                assert_eq!(
                    pic.canister_status(cid, None).unwrap().module_hash,
                    Some(Sha256::digest(&wasm).to_vec())
                );
                let empty = memory(&pic, cid);
                let key = size / 2;
                let mut selected_id = Vec::new();
                for start in (0..size).step_by(512) {
                    let id: Vec<u8> = update(
                        &pic,
                        cid,
                        "populate",
                        (kind, width, start, (start + 512).min(size), key),
                    );
                    if !id.is_empty() {
                        assert!(selected_id.is_empty());
                        selected_id = id;
                    }
                }
                assert_eq!(selected_id.is_empty(), kind == 0);
                assert_eq!(
                    query::<u64, _>(&pic, cid, "check", (kind, width, key, &selected_id)),
                    value(width, key)
                );
                let populated = memory(&pic, cid);
                populations.push(json!({"kind":kind,"width":width,"size":size,"empty":empty,"populated":populated,"canister_id":cid.to_text()}));
                for (name, op, limit) in [
                    ("get", 0u8, 0u64),
                    ("edit", 1, 0),
                    ("replace", 2, 0),
                    ("prefix32", 3, 32),
                    ("iterate", 3, size),
                ] {
                    if kind == 1 && op == 2 {
                        continue;
                    }
                    for repetition in 0..3u64 {
                        assert_eq!(
                            query::<u64, _>(&pic, cid, "check", (kind, width, key, &selected_id)),
                            value(width, key)
                        );
                        let before = memory(&pic, cid);
                        let measured: Vec<u64> = update(
                            &pic,
                            cid,
                            "measure",
                            (kind, width, op, key, limit, &selected_id),
                        );
                        assert_eq!(measured.len(), 4);
                        assert!(measured[0] > measured[1] && measured[1] > 0);
                        let expected = if op == 3 {
                            (limit, sum(width, limit))
                        } else {
                            (1, value(width, key))
                        };
                        assert_eq!((measured[2], measured[3]), expected);
                        let after = memory(&pic, cid);
                        let expected_saved = match op {
                            1 => value(width, key) + 1,
                            2 => value(width, key + 100_000),
                            _ => value(width, key),
                        };
                        assert_eq!(
                            query::<u64, _>(&pic, cid, "check", (kind, width, key, &selected_id)),
                            expected_saved
                        );
                        observations.push(json!({"kind":kind,"width":width,"size":size,"operation":name,"repetition":repetition,
                            "body_instructions":measured[0],"inner_instructions":measured[1],"count":measured[2],"checksum":measured[3],
                            "before":before,"after":after,"canister_id":cid.to_text()}));
                        if op == 1 || op == 2 {
                            restore(&pic, cid, kind, width, key, &selected_id);
                        }
                    }
                }
                pic.stop_canister(cid, None).unwrap();
                pic.delete_canister(cid, None).unwrap();
            }
        }
    }
    assert_eq!(observations.len(), 108);
    assert_eq!(verify(&root, &out.join("sources.json")), sources);
    assert_eq!(verify(&root, &out.join("artifacts.json")), artifacts);
    assert_eq!(
        verify(&root, &out.join("control/archived-sources.json")),
        control_sources
    );
    assert_eq!(
        verify(&root, &out.join("control/artifacts.json")),
        control_artifacts
    );
    let report = json!({"status":"complete","provenance_checked_before_execution_and_report":true,
        "variant":variant,"placement":placement,"pocket_ic_sha256":server_hash,"wasm_sha256":digest(&wasm),
        "observations":observations,"populations":populations});
    std::fs::write(
        out.join(format!("{variant}-{placement}.json")),
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .unwrap();
}
