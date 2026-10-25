//! Complete scoped API workload runner. Only correctness-checked samples survive.
#[path = "../api_cases/mod.rs"]
mod api_cases;

use candid::{CandidType, Deserialize, Principal, utils::ArgumentEncoder};
use map_bench_protocol::{State, api, collections as old, ordinal, shuffled};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::io::Write;
use std::path::{Path, PathBuf};

const KINDS: &[&str] = &[
    "map",
    "set",
    "deque",
    "history-ring",
    "append-log",
    "node-store",
    "rtree",
    "cell",
    "blob",
    "radix-map",
    "hash-map",
    "hash-set",
    "bloom-filter",
];
static RUN_STARTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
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
        .unwrap_or_else(|e| panic!("query {method}: {e:?}"));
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
        .unwrap_or_else(|e| panic!("update {method}: {e:?}"));
    candid::decode_one(&reply).unwrap()
}
fn memory(pic: &PocketIc, cid: Principal) -> Value {
    let metrics = pic.canister_status(cid, None).unwrap().memory_metrics;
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
    json!({"wasm_capacity_bytes":wasm,"stable_capacity_bytes":stable,"total_capacity_bytes":wasm+stable,"state":state})
}
fn save(path: &Path, report: &Value) {
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, serde_json::to_vec(report).unwrap()).unwrap();
    std::fs::rename(temporary, path).unwrap();
}
fn sample_checkpoint(path: &Path, report: &Value) {
    let samples = report["samples"].as_array().unwrap();
    let mut journal = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path.with_extension("jsonl"))
        .unwrap();
    serde_json::to_writer(&mut journal, samples.last().unwrap()).unwrap();
    journal.write_all(b"\n").unwrap();
    if samples.len().is_multiple_of(50) {
        save(path, report);
    }
}
fn source_manifest(root: &Path) -> Value {
    let manifest: Value = serde_json::from_slice(
        &std::fs::read(root.join("artifacts/source-manifest.json"))
            .expect("run fingerprint.py first"),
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
fn pattern(size: u64) -> Vec<u8> {
    (0..size)
        .map(|i| (i.wrapping_mul(37) as u8).wrapping_add(11))
        .collect()
}
fn verify_node_ids(pic: &PocketIc, cid: Principal, output: &api::Output) {
    if output.ids.is_empty() {
        return;
    }
    let mut request = api::Request::new("get");
    request.ids = output.ids.clone();
    let actual: api::Output = query(pic, cid, "api_check", (request,));
    assert_eq!(
        actual.values, output.values,
        "returned NodeIds must address their returned values"
    );
    assert_eq!(
        actual.checksum,
        output
            .values
            .iter()
            .fold(0, |sum, value| api::checksum_step(
                sum,
                value.unwrap_or(u64::MAX)
            )),
        "returned NodeId checksum"
    );
}
fn take_step(
    pic: &PocketIc,
    cid: Principal,
    request: &api::Request,
    read: bool,
    expected: &api_cases::Expected,
    context: &str,
) -> Value {
    let before = memory(pic, cid);
    let measured: api::Measurement = update(pic, cid, "api_measure", (request.clone(), read));
    expected.check(&measured.output, context);
    if context.starts_with("node-store-") {
        verify_node_ids(pic, cid, &measured.output);
    }
    assert!(
        measured.instructions > 0
            && measured.loop_instructions > 0
            && measured.loop_instructions <= measured.instructions,
        "invalid counters: {context}"
    );
    json!({"request":request,"instructions":measured.instructions,"loop_instructions":measured.loop_instructions,"output":measured.output,"verified":true,"memory_before":before,"memory_after":memory(pic,cid)})
}
fn initial_requests(kind: &str, size: u64) -> Vec<old::Request> {
    if kind == "cell" {
        let mut r = old::Request::new(old::Action::Build, vec![size]);
        r.bytes = vec![0];
        return vec![r];
    }
    if kind == "blob" {
        return pattern(size)
            .chunks(16000)
            .map(|chunk| {
                let mut r = old::Request::new(old::Action::Build, vec![0]);
                r.bytes = chunk.to_vec();
                r
            })
            .collect();
    }
    let keys: Vec<u64> = if matches!(
        kind,
        "set" | "rtree" | "radix-map" | "hash-map" | "hash-set" | "bloom-filter"
    ) {
        shuffled(size).into_iter().map(ordinal).collect()
    } else {
        (0..size).collect()
    };
    keys.chunks(512)
        .map(|keys| old::Request::new(old::Action::Build, keys.to_vec()))
        .collect()
}
fn emit_catalog() {
    let mut catalog = vec![];
    for kind in KINDS {
        for size in [100u64, 10_000, 100_000] {
            let ids: Vec<Vec<u8>> = if *kind == "node-store" {
                (0..size)
                    .map(|id| {
                        let mut bytes = vec![0; 32];
                        bytes[..8].copy_from_slice(&id.to_le_bytes());
                        bytes
                    })
                    .collect()
            } else {
                vec![]
            };
            for case in api_cases::cases(kind, size, &ids) {
                assert!(case.operations > 0 && !case.steps.is_empty());
                catalog.push(json!({"kind":kind,"size":size,"operation":case.name,"methods":case.methods,"operations":case.operations,"unit":case.unit,"messages":case.steps.len(),"prepare_messages":case.prepare.len(),"finalize_messages":case.finalize.len(),"verification_queries":case.checks.len()}));
            }
        }
    }
    println!(
        "{}",
        serde_json::to_string_pretty(
            &json!({"kinds":KINDS,"sizes":[100,10000,100000],"cases":catalog})
        )
        .unwrap()
    );
}
fn verify_population(pic: &PocketIc, cid: Principal, kind: &str, size: u64, ids: &[Vec<u8>]) {
    if kind == "map" {
        for keys in shuffled(size).chunks(512) {
            let checked: u64 = query(pic, cid, "verify", (keys.to_vec(), Some(0u64)));
            assert_eq!(checked, keys.len() as u64);
        }
    } else if kind == "cell" {
        let out: old::Output = query(
            pic,
            cid,
            "check",
            (old::Request::new(old::Action::Read, vec![0]),),
        );
        assert_eq!(out.bytes, pattern(size));
    } else if kind == "blob" {
        // Baseline remains an unfinished builder. Verify its exact bytes on a
        // temporary sealed snapshot, then restore before API measurements.
        pic.stop_canister(cid, None).unwrap();
        let snap = pic.take_canister_snapshot(cid, None, None).unwrap();
        pic.start_canister(cid, None).unwrap();
        let _: old::Measurement = update(
            pic,
            cid,
            "measure",
            (old::Request::new(old::Action::Seal, vec![0]),),
        );
        let expected = pattern(size);
        for start in (0..size).step_by(16000) {
            let len = (size - start).min(16000);
            let out: old::Output = query(
                pic,
                cid,
                "check",
                (old::Request::new(old::Action::Read, vec![start, len]),),
            );
            assert_eq!(out.bytes, expected[start as usize..(start + len) as usize]);
        }
        pic.stop_canister(cid, None).unwrap();
        pic.load_canister_snapshot(cid, None, snap.id.clone())
            .unwrap();
        pic.delete_canister_snapshot(cid, None, snap.id).unwrap();
        pic.start_canister(cid, None).unwrap();
    } else {
        for start in (0..size).step_by(512) {
            let keys: Vec<_> = (start..size.min(start + 512)).collect();
            let mut req = old::Request::new(old::Action::Read, keys.clone());
            if kind == "node-store" {
                req.ids = keys.iter().map(|i| ids[*i as usize].clone()).collect();
            }
            let out: old::Output = query(pic, cid, "check", (req,));
            assert_eq!(
                out.values,
                keys.iter().map(|v| Some(*v)).collect::<Vec<_>>(),
                "{kind} baseline"
            );
        }
    }
}
fn run() {
    if std::env::var_os("BENCH_CATALOG_ONLY").is_some() {
        emit_catalog();
        return;
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf();
    let output = root.join(
        std::env::var("BENCH_OUT")
            .expect("run bench/run.sh; BENCH_OUT must name a timestamped run"),
    );
    assert!(
        !output.exists() && !output.with_extension("jsonl").exists(),
        "refuse overwriting benchmark evidence"
    );
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    assert!(
        output
            .parent()
            .unwrap()
            .canonicalize()
            .unwrap()
            .starts_with(root.canonicalize().unwrap())
    );
    let sizes: Vec<u64> = std::env::var("BENCH_SIZES")
        .unwrap_or_else(|_| "100,10000,100000".into())
        .split(',')
        .map(|s| s.parse().expect("invalid BENCH_SIZES"))
        .collect();
    assert!(!sizes.is_empty() && sizes.iter().all(|n| (64..=100000).contains(n)));
    let trials: u64 = std::env::var("BENCH_TRIALS")
        .unwrap_or_else(|_| "3".into())
        .parse()
        .unwrap();
    assert!((1..=10).contains(&trials));
    let kinds: Vec<String> = std::env::var("BENCH_KINDS")
        .unwrap_or_else(|_| KINDS.join(","))
        .split(',')
        .map(str::to_owned)
        .collect();
    assert!(!kinds.is_empty() && kinds.iter().all(|kind| KINDS.contains(&kind.as_str())));
    let placements: Vec<String> = std::env::var("BENCH_PLACEMENTS")
        .unwrap_or_else(|_| "retained,stable".into())
        .split(',')
        .map(str::to_owned)
        .collect();
    assert!(
        !placements.is_empty()
            && placements
                .iter()
                .all(|p| ["retained", "stable"].contains(&p.as_str()))
    );
    let manifest = source_manifest(&root);
    let server = root
        .join("../ver1/tmp/pocketic16/pocket-ic")
        .canonicalize()
        .unwrap();
    let version = String::from_utf8(
        std::process::Command::new(&server)
            .arg("--version")
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    assert_eq!(version.trim(), "pocket-ic-server 16.0.0");
    let pic = PocketIcBuilder::new()
        .with_application_subnet()
        .with_server_binary(server.clone())
        .build();
    let mut report = json!({"schema_version":1,"status":"running","started_unix_ms":unix_ms(),"sizes":sizes,"trials":trials,"kinds":kinds,"placements":placements,"expected_cases":[],"coverage":{"methods":{},"classifications":{}},"samples":[],"artifacts":{},
        "metric":"performance_counter(0). Body includes root scope admission/finalization; inner includes module field access, collection operation, output allocation/checksum. Candid decoding/encoding, request construction, snapshot control, preparation, verification and memory queries excluded. Read workloads execute as updates with immutable scoped access.",
        "memory_metric":"Committed before/after snapshots, including each bounded step. Net change is not allocation traffic. Max observed snapshot is not intra-call peak. Allocation traffic and intra-call peak unavailable.",
        "fixture":"All canonical workloads use module-owned persistent memory and ordinary scoped field access. Fixture composition changed from historical direct collection bindings; body deltas are not isolated algorithm changes.",
        "workload":{"populate_message_items":512,"blob_chunk_bytes":16000,"baseline":"identical populated snapshot restored for every case; optional untimed preparation before counters","warmups":0,"cell_blob_size_unit":"bytes","other_size_unit":"entries","bloom_size_unit":"configured capacity; State.entries is unavailable, not inferred cardinality","new_collection_trace":"hash-map/hash-set/radix-map/bloom-filter use shuffled integer ordinals 0..size; map values equal keys, radix keys are BE8; differs from BTreeMap full-width alternating-key trace","radix_auxiliary_trace":"corpus32_* uses a fixed separate 32-key long-prefix/branching/binary-key corpus; size remains the main numeric population, not the auxiliary corpus size","hash_split_probe":"insert_partition_boundary_probe inserts key100123 at every size; independently selected to split a local hash leaf only at100000 in this fixture"},
        "provenance":{"source_manifest":manifest,"runner_sha256":hash(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),"pocketic_version":version.trim(),"pocketic_sha256":hash(&std::fs::read(&server).unwrap()),"toolchain":std::fs::read_to_string(root.join("artifacts/toolchain.txt")).unwrap()}});
    save(&output, &report);
    RUN_STARTED.store(true, std::sync::atomic::Ordering::Relaxed);
    for kind in &kinds {
        for placement in &placements {
            let implementation = format!("{kind}-{placement}");
            let source = root.join(format!("artifacts/api/{implementation}.wasm"));
            let wasm = std::fs::read(&source).unwrap();
            let artifact_dir = output.parent().unwrap().join("artifacts");
            std::fs::create_dir_all(&artifact_dir).unwrap();
            let artifact = artifact_dir.join(format!("{implementation}.wasm"));
            assert!(!artifact.exists(), "refuse overwriting benchmark artifact");
            std::fs::write(&artifact, &wasm).unwrap();
            report["artifacts"][&implementation] = json!({"path":format!("artifacts/{implementation}.wasm"),"sha256":hash(&wasm),"bytes":wasm.len(),"target":"wasm64"});
            for &size in &sizes {
                for trial in 1..=trials {
                    let cid = pic.create_canister();
                    pic.add_cycles(cid, 100_000_000_000_000);
                    let init = if kind == "map" {
                        candid::encode_args(()).unwrap()
                    } else {
                        candid::encode_args((size,)).unwrap()
                    };
                    pic.install_canister(cid, wasm.clone(), init, None);
                    assert_eq!(
                        pic.canister_status(cid, None).unwrap().module_hash,
                        Some(Sha256::digest(&wasm).to_vec())
                    );
                    let before = memory(&pic, cid);
                    assert_eq!(
                        before["state"]["entries"],
                        if kind == "bloom-filter" {
                            Value::Null
                        } else {
                            json!(0)
                        }
                    );
                    let placement_key = if kind == "map" {
                        "map_placement_stable"
                    } else {
                        "declared_placement_stable"
                    };
                    let actual_placement = before["state"]["counters"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|v| v[0] == placement_key)
                        .unwrap_or_else(|| panic!("missing placement metric {placement_key}"));
                    assert_eq!(
                        actual_placement[1],
                        u64::from(placement == "stable"),
                        "actual placement differs from cohort"
                    );
                    let mut ids = vec![];
                    let mut steps = vec![];
                    if kind == "map" {
                        for keys in shuffled(size).chunks(512) {
                            let before = memory(&pic, cid);
                            let m: map_bench_protocol::Sample =
                                update(&pic, cid, "fill", (keys.to_vec(),));
                            steps.push(json!({"instructions":m.instructions,"loop_instructions":m.loop_instructions,"output":{"inserted":keys.len()},"verified":true,"memory_before":before,"memory_after":memory(&pic,cid)}));
                        }
                    } else {
                        let mut bloom_model = (kind == "bloom-filter")
                            .then(|| api_cases::bloom_model::Model::empty(size));
                        for req in initial_requests(kind, size) {
                            let expected_population = match kind.as_str() {
                                "bloom-filter" => Some(
                                    req.keys
                                        .iter()
                                        .map(|key| {
                                            Some(u64::from(
                                                bloom_model.as_mut().unwrap().insert(*key),
                                            ))
                                        })
                                        .collect::<Vec<_>>(),
                                ),
                                "hash-set" => Some(vec![Some(1); req.keys.len()]),
                                "hash-map" | "radix-map" => Some(vec![]),
                                _ => None,
                            };
                            let before = memory(&pic, cid);
                            let m: old::Measurement = update(&pic, cid, "measure", (req,));
                            if let Some(expected) = expected_population {
                                assert_eq!(m.output.values, expected, "{kind} population result");
                                assert!(
                                    m.output.ids.is_empty()
                                        && m.output.bytes.is_empty()
                                        && m.output.visited == 0,
                                    "{kind} unexpected population output"
                                );
                            }
                            ids.extend(m.output.ids.clone());
                            // Keep full identities locally for exact get/scan oracles.
                            // A digest preserves construction evidence without repeating
                            // millions of opaque ID bytes in the result files.
                            let output = if m.output.ids.is_empty() {
                                serde_json::to_value(&m.output).unwrap()
                            } else {
                                json!({"values":m.output.values,"bytes":m.output.bytes,"visited":m.output.visited,"ids_count":m.output.ids.len(),"ids_sha256":hash(&serde_json::to_vec(&m.output.ids).unwrap())})
                            };
                            steps.push(json!({"instructions":m.instructions,"loop_instructions":m.loop_instructions,"output":output,"verified":true,"memory_before":before,"memory_after":memory(&pic,cid)}));
                        }
                    }
                    verify_population(&pic, cid, kind, size, &ids);
                    let after = memory(&pic, cid);
                    assert_eq!(
                        after["state"]["entries"],
                        if kind == "bloom-filter" {
                            Value::Null
                        } else {
                            json!(size)
                        }
                    );
                    let operations = if kind == "cell" { 1 } else { size };
                    let unit = if kind == "cell" {
                        "set"
                    } else if kind == "blob" {
                        "byte"
                    } else if kind == "bloom-filter" {
                        "insertion"
                    } else {
                        "entry"
                    };
                    let body: u64 = steps
                        .iter()
                        .map(|s| s["instructions"].as_u64().unwrap())
                        .sum();
                    let inner: u64 = steps
                        .iter()
                        .map(|s| s["loop_instructions"].as_u64().unwrap())
                        .sum();
                    if trial == 1 {
                        report["expected_cases"].as_array_mut().unwrap().push(json!({"kind":kind,"placement":placement,"size":size,"operation":"populate","methods":[],"operations":operations,"unit":unit}));
                    }
                    report["samples"].as_array_mut().unwrap().push(json!({"implementation":implementation,"kind":kind,"placement":placement,"size":size,"trial":trial,"operation":"populate","methods":[],"operations":operations,"unit":unit,"instructions":body,"loop_instructions":inner,"messages":steps.len(),"steps":steps,"memory_before":before,"memory_after":after,"verified":true}));
                    sample_checkpoint(&output, &report);
                    pic.stop_canister(cid, None).unwrap();
                    let snapshot = pic.take_canister_snapshot(cid, None, None).unwrap();
                    let cases = api_cases::cases(kind, size, &ids);
                    assert!(!cases.is_empty(), "no cases: {kind}");
                    let mut names = std::collections::BTreeSet::new();
                    for case in cases {
                        assert!(
                            names.insert(case.name),
                            "duplicate case: {kind}/{}",
                            case.name
                        );
                        assert!(
                            !case.steps.is_empty()
                                && case.operations > 0
                                && !case.methods.is_empty(),
                            "invalid case: {kind}/{}",
                            case.name
                        );
                        pic.load_canister_snapshot(cid, None, snapshot.id.clone())
                            .unwrap();
                        pic.start_canister(cid, None).unwrap();
                        for step in &case.prepare {
                            let m: api::Measurement =
                                update(&pic, cid, "api_measure", (step.request.clone(), false));
                            step.expected
                                .check(&m.output, &format!("{kind}/{}/prepare", case.name));
                        }
                        let before = memory(&pic, cid);
                        let mut steps = vec![];
                        for (index, step) in case.steps.iter().enumerate() {
                            steps.push(take_step(
                                &pic,
                                cid,
                                &step.request,
                                case.read,
                                &step.expected,
                                &format!("{implementation}/{size}/{}/step{index}", case.name),
                            ));
                        }
                        let after = memory(&pic, cid);
                        assert_eq!(
                            after["state"]["entries"],
                            if kind == "bloom-filter" {
                                Value::Null
                            } else {
                                json!(case.expected_len)
                            },
                            "{kind}/{}/length",
                            case.name
                        );
                        if kind == "bloom-filter" && case.name == "clear" {
                            for counter in [
                                "allocated_block_bytes",
                                "allocated_blocks",
                                "private_slots",
                                "private_slot_bytes",
                                "pool_reserved_bytes",
                            ] {
                                let value = |snapshot: &Value| {
                                    snapshot["state"]["counters"]
                                        .as_array()
                                        .unwrap()
                                        .iter()
                                        .find(|entry| entry[0] == counter)
                                        .unwrap_or_else(|| {
                                            panic!("missing Bloom clear counter {counter}")
                                        })[1]
                                        .as_u64()
                                        .unwrap()
                                };
                                assert_eq!(
                                    value(&before),
                                    value(&after),
                                    "Bloom clear must retain {counter}"
                                );
                            }
                        }
                        for step in &case.finalize {
                            let m: api::Measurement =
                                update(&pic, cid, "api_measure", (step.request.clone(), false));
                            step.expected
                                .check(&m.output, &format!("{kind}/{}/finalize", case.name));
                        }
                        let mut check_verifier = case.check_verifier();
                        for step in &case.checks {
                            let out: api::Output =
                                query(&pic, cid, "api_check", (step.request.clone(),));
                            check_verifier.check(&out, &format!("{kind}/{}/postcheck", case.name));
                            if kind == "node-store" {
                                verify_node_ids(&pic, cid, &out);
                            }
                        }
                        check_verifier.finish(&format!("{kind}/{}/postcheck", case.name));
                        let body: u64 = steps
                            .iter()
                            .map(|s| s["instructions"].as_u64().unwrap())
                            .sum();
                        let inner: u64 = steps
                            .iter()
                            .map(|s| s["loop_instructions"].as_u64().unwrap())
                            .sum();
                        if trial == 1 {
                            report["expected_cases"].as_array_mut().unwrap().push(json!({"kind":kind,"placement":placement,"size":size,"operation":case.name,"methods":case.methods,"operations":case.operations,"unit":case.unit}));
                        }
                        for method in case.methods {
                            let label = format!("{kind}/{}", case.name);
                            let mappings = report["coverage"]["methods"]
                                .as_object_mut()
                                .unwrap()
                                .entry(method.to_string())
                                .or_insert_with(|| json!([]))
                                .as_array_mut()
                                .unwrap();
                            if !mappings.contains(&json!(label)) {
                                mappings.push(json!(label));
                            }
                        }
                        report["samples"].as_array_mut().unwrap().push(json!({"implementation":implementation,"kind":kind,"placement":placement,"size":size,"trial":trial,"operation":case.name,"methods":case.methods,"operations":case.operations,"unit":case.unit,"read":case.read,"instructions":body,"loop_instructions":inner,"messages":steps.len(),"steps":steps,"prepare":case.prepare.iter().map(|s|&s.request).collect::<Vec<_>>(),"finalize":case.finalize.iter().map(|s|&s.request).collect::<Vec<_>>(),"checks":case.checks.iter().map(|s|&s.request).collect::<Vec<_>>(),"memory_before":before,"memory_after":after,"verified":true}));
                        println!(
                            "{implementation} n={size} trial={trial} {}: {body} body / {inner} inner, verified",
                            case.name
                        );
                        sample_checkpoint(&output, &report);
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
            hash(
                &std::fs::read(output.parent().unwrap().join(a["path"].as_str().unwrap())).unwrap()
            )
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
fn main() {
    if let Err(failure) = std::panic::catch_unwind(run) {
        if let Ok(output) = std::env::var("BENCH_OUT")
            && RUN_STARTED.load(std::sync::atomic::Ordering::Relaxed)
        {
            let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .to_path_buf();
            let path = root.join(output);
            if let Ok(bytes) = std::fs::read(&path) {
                if let Ok(mut report) = serde_json::from_slice::<Value>(&bytes) {
                    report["status"] = json!("failed");
                    report["finished_unix_ms"] = json!(unix_ms());
                    report["failure"] = json!(
                        failure
                            .downcast_ref::<String>()
                            .cloned()
                            .or_else(|| failure.downcast_ref::<&str>().map(|s| s.to_string()))
                            .unwrap_or_else(|| "non-string panic; see run.log".into())
                    );
                    if let Ok(lines) = std::fs::read_to_string(path.with_extension("jsonl")) {
                        report["samples"] = json!(
                            lines
                                .lines()
                                .map(|line| serde_json::from_str::<Value>(line).unwrap())
                                .collect::<Vec<_>>()
                        );
                    }
                    save(&path, &report);
                }
            }
        }
        std::panic::resume_unwind(failure);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn bounded_survivor_checks_fit_transport_envelopes() {
        // The SDK accepts 128 KiB arguments/replies. Keep each actual encoded
        // verification message below 8 KiB, without changing that SDK limit.
        for kind in ["hash-map", "hash-set"] {
            let case = super::api_cases::cases(kind, 100_000, &[])
                .into_iter()
                .find(|case| case.name == "clear_step32")
                .unwrap();
            for step in &case.checks {
                assert_eq!(step.request.operation, "get");
                assert!(!step.request.keys.is_empty() && step.request.keys.len() <= 512);
                let reply = super::api::Output {
                    values: step.request.keys.iter().copied().map(Some).collect(),
                    ..Default::default()
                };
                assert!(candid::encode_args((step.request.clone(),)).unwrap().len() < 8 * 1024);
                assert!(candid::encode_args((reply,)).unwrap().len() < 8 * 1024);
            }
        }
    }
}
