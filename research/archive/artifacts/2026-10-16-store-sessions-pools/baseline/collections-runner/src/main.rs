use candid::{CandidType, Deserialize, Principal, utils::ArgumentEncoder};
use map_bench_protocol::{
    State,
    collections::{Action, Measurement, Output, Request},
    ordinal, shuffled,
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
fn pattern(size: u64, shift: u8) -> Vec<u8> {
    (0..size)
        .map(|i| {
            (i.wrapping_mul(37) as u8)
                .wrapping_add(11)
                .wrapping_add(shift)
        })
        .collect()
}
fn read_request(kind: &str, keys: Vec<u64>, ids: &[Vec<u8>]) -> Request {
    let mut r = Request::new(Action::Read, keys);
    if kind == "node-store" {
        r.ids = r.keys.iter().map(|k| ids[*k as usize].clone()).collect();
    }
    r
}
fn check_values(
    pic: &PocketIc,
    cid: Principal,
    kind: &str,
    keys: &[u64],
    ids: &[Vec<u8>],
    offset: Option<u64>,
) {
    let out: Output = query(pic, cid, "check", (read_request(kind, keys.to_vec(), ids),));
    assert_eq!(
        out.values,
        keys.iter()
            .map(|k| offset.map(|o| k + o))
            .collect::<Vec<_>>(),
        "{kind}: read verification"
    );
}
fn main() {
    let root = PathBuf::from("/srv/shared/code/icrustmem/research/artifacts/2026-10-16-store-sessions-pools/baseline/source/bench");
    let manifest = source_manifest(&root);
    let sizes: Vec<u64> = std::env::var("BENCH_SIZES")
        .unwrap_or_else(|_| "100,10000,100000".into())
        .split(',')
        .map(|v| v.parse().unwrap())
        .collect();
    assert!(sizes.iter().all(|n| (64..=100000).contains(n)));
    let trials: u64 = std::env::var("BENCH_TRIALS")
        .unwrap_or_else(|_| "3".into())
        .parse()
        .unwrap();
    assert!((1..=10).contains(&trials));
    let kinds: Vec<String> = std::env::var("BENCH_KINDS")
        .unwrap_or_else(|_| "set,deque,history-ring,append-log,node-store,rtree,cell,blob".into())
        .split(',')
        .map(str::to_owned)
        .collect();
    let output =
        root.join(std::env::var("BENCH_OUT").unwrap_or_else(|_| "results/collections.json".into()));
    assert!(!output.exists(), "refusing to overwrite evidence");
    assert!(
        output
            .parent()
            .unwrap()
            .canonicalize()
            .unwrap()
            .starts_with(root.canonicalize().unwrap())
    );
    let server = PathBuf::from("/srv/shared/code/icrustmem/ver1/tmp/pocketic16/pocket-ic");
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
    let mut report = json!({"status":"running","started_unix_ms":unix_ms(),"sizes":sizes,"trials":trials,
        "metric":"performance_counter(0); body includes scoped access and finalization, excludes request preparation and Candid; loop includes collection work and output Vec allocation, including NodeId encoding. Cell replacement values prepared before timing.",
        "workload":{"build_message_items":512,"point_batch":32,"point_state":"restore identical populated snapshot","blob_chunk_bytes":16000,"cell_blob_size_unit":"bytes","other_size_unit":"entries","warmups":0},
        "provenance":{"source_manifest":manifest,"runner_sha256":hash(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),"pocketic_version":version.trim(),"pocketic_sha256":hash(&std::fs::read(server).unwrap()),"toolchain":std::fs::read_to_string(root.join("artifacts/toolchain.txt")).unwrap()},"artifacts":{},"samples":[]});
    for kind in kinds {
        for placement in ["retained", "stable"] {
            let implementation = format!("{kind}-{placement}");
            let artifact = format!("artifacts/collections/{implementation}.wasm");
            let wasm = std::fs::read(root.join(&artifact)).unwrap();
            report["artifacts"][&implementation] =
                json!({"path":artifact,"sha256":hash(&wasm),"bytes":wasm.len(),"target":"wasm64"});
            for &size in &sizes {
                for trial in 1..=trials {
                    let cid = pic.create_canister();
                    pic.add_cycles(cid, 100_000_000_000_000);
                    pic.install_canister(
                        cid,
                        wasm.clone(),
                        candid::encode_args((size,)).unwrap(),
                        None,
                    );
                    assert_eq!(
                        pic.canister_status(cid, None).unwrap().module_hash,
                        Some(Sha256::digest(&wasm).to_vec())
                    );
                    let empty = memory(&pic, cid);
                    assert_eq!(empty["state"]["entries"], 0);
                    let keys: Vec<u64> = if kind == "set" || kind == "rtree" {
                        shuffled(size).into_iter().map(ordinal).collect()
                    } else {
                        (0..size).collect()
                    };
                    let mut build = vec![];
                    if kind == "cell" {
                        let mut r = Request::new(Action::Build, vec![size]);
                        r.bytes = vec![0];
                        build.push(r);
                    } else if kind == "blob" {
                        for b in pattern(size, 0).chunks(16000) {
                            let mut r = Request::new(Action::Build, vec![0]);
                            r.bytes = b.to_vec();
                            build.push(r);
                        }
                        build.push(Request::new(Action::Seal, vec![0]));
                    } else {
                        for b in keys.chunks(512) {
                            build.push(Request::new(Action::Build, b.to_vec()));
                        }
                    }
                    let mut body = 0u64;
                    let mut inner = 0u64;
                    let mut ids = vec![];
                    let messages = build.len();
                    for r in build {
                        let m: Measurement = update(&pic, cid, "measure", (r,));
                        body += m.instructions;
                        inner += m.loop_instructions;
                        ids.extend(m.output.ids);
                    }
                    let populated = memory(&pic, cid);
                    assert_eq!(populated["state"]["entries"], size);
                    let state: State = query(&pic, cid, "state", ());
                    assert_eq!(
                        state
                            .counters
                            .iter()
                            .find(|(k, _)| k == "declared_placement_stable")
                            .unwrap()
                            .1,
                        u64::from(placement == "stable")
                    );
                    if kind == "cell" {
                        let o: Output =
                            query(&pic, cid, "check", (Request::new(Action::Read, vec![0]),));
                        assert_eq!(o.bytes, pattern(size, 0));
                    } else if kind == "blob" {
                        for start in (0..size).step_by(16000) {
                            let len = (size - start).min(16000);
                            let o: Output = query(
                                &pic,
                                cid,
                                "check",
                                (Request::new(Action::Read, vec![start, len]),),
                            );
                            assert_eq!(
                                o.bytes,
                                pattern(size, 0)[start as usize..(start + len) as usize]
                            );
                        }
                    } else {
                        for b in keys.chunks(512) {
                            check_values(&pic, cid, &kind, b, &ids, Some(0));
                        }
                    }
                    let unit = if kind == "cell" {
                        "set"
                    } else if kind == "blob" {
                        "byte"
                    } else {
                        "entry"
                    };
                    report["samples"].as_array_mut().unwrap().push(json!({"implementation":implementation,"kind":kind,"placement":placement,"size":size,"trial":trial,"operation":"build","operations":if kind=="cell"{1}else{size},"unit":unit,"instructions":body,"loop_instructions":inner,"messages":messages,"memory":populated,"empty_memory":empty,"verified":true}));
                    save(&output, &report);
                    println!(
                        "{implementation} n={size} trial={trial}: build {body}; complete contents verified"
                    );
                    pic.stop_canister(cid, None).unwrap();
                    let snapshot = pic.take_canister_snapshot(cid, None, None).unwrap();
                    let probes: Vec<u64> = (0..32).map(|i| i * (size - 1) / 31).collect();
                    let mut work: Vec<(&str, Request, u64, &str)> = vec![];
                    if kind == "cell" {
                        work.push(("read", Request::new(Action::Read, vec![0; 32]), 32, "get"));
                        for (label, n) in
                            [("replace", size), ("grow", size * 2), ("shrink", size / 2)]
                        {
                            let count = if label == "replace" { 32 } else { 1 };
                            let mut r = Request::new(Action::Replace, vec![n; count]);
                            r.bytes = vec![1];
                            work.push((label, r, count as u64, "set"));
                        }
                    } else if kind == "blob" {
                        let width = size.min(256);
                        let mut ranges = vec![];
                        for i in 0..32 {
                            ranges.extend([i * (size - width) / 31, width]);
                        }
                        work.push((
                            "read-range",
                            Request::new(Action::Read, ranges),
                            32,
                            "range",
                        ));
                        work.push((
                            "read-prefix",
                            Request::new(Action::Read, vec![0, size.min(16000)]),
                            size.min(16000),
                            "byte",
                        ));
                    } else {
                        work.push(("read", read_request(&kind, probes.clone(), &ids), 32, "get"));
                        work.push((
                            "read-single",
                            read_request(&kind, vec![size / 2], &ids),
                            1,
                            "get",
                        ));
                        if kind != "node-store" {
                            work.push((
                                "miss",
                                Request::new(Action::Read, (size..size + 32).collect()),
                                32,
                                "get",
                            ));
                        }
                        work.push((
                            if kind == "history-ring" {
                                "overwrite"
                            } else {
                                "append"
                            },
                            Request::new(Action::Append, (size..size + 32).collect()),
                            32,
                            "insert",
                        ));
                        if kind == "node-store" {
                            let mut r = read_request(&kind, probes.clone(), &ids);
                            r.action = Action::Replace;
                            work.push(("replace", r, 32, "edit"));
                        }
                        if kind != "history-ring" {
                            let mut r = read_request(
                                &kind,
                                if kind == "deque" {
                                    (0..32).collect()
                                } else {
                                    probes.clone()
                                },
                                &ids,
                            );
                            r.action = Action::Remove;
                            if kind == "append-log" {
                                r.keys = vec![32, 32];
                            }
                            work.push(("remove", r, 32, "remove"));
                        }
                        if ["deque", "history-ring", "append-log", "node-store"]
                            .contains(&kind.as_str())
                        {
                            work.push((
                                "scan",
                                Request::new(
                                    Action::Scan,
                                    if kind == "node-store" {
                                        vec![32]
                                    } else {
                                        vec![0, 32]
                                    },
                                ),
                                32,
                                "entry",
                            ));
                        }
                    }
                    for (label, r, operations, unit) in work {
                        pic.load_canister_snapshot(cid, None, snapshot.id.clone())
                            .unwrap();
                        pic.start_canister(cid, None).unwrap();
                        let m: Measurement = update(&pic, cid, "measure", (r.clone(),));
                        let mut expected_len = size;
                        if kind == "cell" {
                            expected_len = if r.action.is_read() { size } else { r.keys[0] };
                            let shift = if r.action.is_read() { 0 } else { r.bytes[0] };
                            let mut verify = Request::new(Action::Scan, vec![expected_len]);
                            verify.bytes = vec![shift];
                            let o: Output = query(&pic, cid, "check", (verify,));
                            assert_eq!(o.values, vec![Some(expected_len)]);
                            if r.action.is_read() {
                                assert_eq!(m.output.bytes, pattern(size, 0));
                                assert_eq!(m.output.values, vec![Some(size); 32]);
                            }
                        } else if kind == "blob" {
                            let bytes = pattern(size, 0);
                            let expected: Vec<u8> = r
                                .keys
                                .chunks_exact(2)
                                .flat_map(|p| {
                                    bytes[p[0] as usize..(p[0] + p[1]) as usize].iter().copied()
                                })
                                .collect();
                            assert_eq!(m.output.bytes, expected);
                        } else if r.action.is_read() {
                            let expected: Vec<Option<u64>> = if label == "scan" {
                                (0..32).map(Some).collect()
                            } else {
                                r.keys.iter().map(|k| (*k < size).then_some(*k)).collect()
                            };
                            assert_eq!(m.output.values, expected, "{implementation}/{label}");
                        } else if r.action == Action::Append {
                            if kind == "history-ring" {
                                check_values(
                                    &pic,
                                    cid,
                                    &kind,
                                    &(0..32).collect::<Vec<_>>(),
                                    &ids,
                                    None,
                                );
                            } else {
                                expected_len += 32;
                            }
                            ids.extend(m.output.ids.clone());
                            check_values(&pic, cid, &kind, &r.keys, &ids, Some(0));
                        } else if r.action == Action::Replace {
                            check_values(&pic, cid, &kind, &r.keys, &ids, Some(1));
                        } else if r.action == Action::Remove {
                            expected_len -= 32;
                            if kind == "deque" {
                                let o: Output = query(
                                    &pic,
                                    cid,
                                    "check",
                                    (Request::new(Action::Read, (0..32).collect()),),
                                );
                                assert_eq!(o.values, (32..64).map(Some).collect::<Vec<_>>());
                                assert_eq!(m.output.values, (0..32).map(Some).collect::<Vec<_>>());
                            } else if kind == "append-log" {
                                assert_eq!(m.output.values, vec![Some(32)]);
                                check_values(
                                    &pic,
                                    cid,
                                    &kind,
                                    &(32..64).collect::<Vec<_>>(),
                                    &ids,
                                    Some(0),
                                );
                            } else {
                                assert_eq!(
                                    m.output.values,
                                    r.keys.iter().map(|k| Some(*k)).collect::<Vec<_>>()
                                );
                                check_values(&pic, cid, &kind, &r.keys, &ids, None);
                            }
                        }
                        let after = memory(&pic, cid);
                        assert_eq!(
                            after["state"]["entries"], expected_len,
                            "{implementation}/{label}: length"
                        );
                        report["samples"].as_array_mut().unwrap().push(json!({"implementation":implementation,"kind":kind,"placement":placement,"size":size,"trial":trial,"operation":label,"operations":operations,"unit":unit,"instructions":m.instructions,"loop_instructions":m.loop_instructions,"visited_nodes":m.output.visited,"memory":after,"verified":true}));
                        pic.stop_canister(cid, None).unwrap();
                    }
                    pic.delete_canister_snapshot(cid, None, snapshot.id)
                        .unwrap();
                    pic.delete_canister(cid, None).unwrap();
                    save(&output, &report);
                }
            }
        }
    }
    assert_eq!(
        report["provenance"]["source_manifest"],
        source_manifest(&root)
    );
    for (_, a) in report["artifacts"].as_object().unwrap() {
        assert_eq!(
            a["sha256"],
            hash(&std::fs::read(root.join(a["path"].as_str().unwrap())).unwrap())
        );
    }
    report["status"] = json!("complete");
    report["finished_unix_ms"] = json!(unix_ms());
    save(&output, &report);
    println!(
        "PASS: {} verified samples; {}",
        report["samples"].as_array().unwrap().len(),
        output.display()
    );
}
