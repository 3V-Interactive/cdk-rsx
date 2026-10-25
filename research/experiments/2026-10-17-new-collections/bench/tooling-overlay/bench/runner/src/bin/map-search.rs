//! Matched point operations against one restored, already populated 100k Map.
use candid::{CandidType, Deserialize, Principal, utils::ArgumentEncoder};
use map_bench_protocol::{
    HIGH, MESSAGE_BATCH, Operation, Sample, State, ordinal,
    search::{Operation as SearchOperation, Output, Request, Sample as SearchSample},
    shuffled,
};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const SIZE: u64 = 100_000;
const HIT_RANKS: [usize; 8] = [0, 1, 12_499, 24_999, 49_999, 50_000, 74_999, 99_999];
const INSERT_RANKS: [usize; 8] = [0, 6_249, 24_999, 49_999, 50_000, 74_999, 93_749, 99_999];
const MISS_RANKS: [usize; 4] = [12_499, 49_999, 74_999, 99_999];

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
    let wasm: u64 = metrics.wasm_memory_size.0.to_string().parse().unwrap();
    let stable: u64 = metrics.stable_memory_size.0.to_string().parse().unwrap();
    let state: State = query(pic, cid, "state", ());
    json!({"wasm_capacity_bytes":wasm,"stable_capacity_bytes":stable,
        "total_capacity_bytes":wasm+stable,"state":state})
}
fn memory_delta(before: &Value, after: &Value) -> Value {
    let mut delta = serde_json::Map::new();
    for field in [
        "wasm_capacity_bytes",
        "stable_capacity_bytes",
        "total_capacity_bytes",
    ] {
        delta.insert(
            field.to_owned(),
            json!(after[field].as_u64().unwrap() as i128 - before[field].as_u64().unwrap() as i128),
        );
    }
    let counters = |memory: &Value| -> BTreeMap<String, u64> {
        memory["state"]["counters"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| (p[0].as_str().unwrap().to_owned(), p[1].as_u64().unwrap()))
            .collect()
    };
    let old = counters(before);
    let changes: BTreeMap<_, _> = counters(after)
        .into_iter()
        .filter_map(|(k, v)| old.get(&k).map(|was| (k.clone(), v as i128 - *was as i128)))
        .collect();
    delta.insert("counters".to_owned(), json!(changes));
    Value::Object(delta)
}
fn save(path: &Path, report: &Value) {
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, serde_json::to_vec_pretty(report).unwrap()).unwrap();
    std::fs::rename(temporary, path).unwrap();
}
fn input_manifest(root: &Path) -> Value {
    fn visit(root: &Path, at: &Path, entries: &mut BTreeMap<String, String>) {
        for entry in std::fs::read_dir(at).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                visit(root, &path, entries);
            } else {
                entries.insert(
                    path.strip_prefix(root)
                        .unwrap()
                        .to_string_lossy()
                        .into_owned(),
                    hash(&std::fs::read(path).unwrap()),
                );
            }
        }
    }
    let mut entries = BTreeMap::new();
    visit(root, root, &mut entries);
    json!(entries)
}

fn source_manifest(root: &Path) -> Value {
    let manifest: Value = serde_json::from_slice(
        &std::fs::read(root.join("artifacts/source-before-map-search-build.json")).unwrap(),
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
fn population() -> Vec<u64> {
    shuffled(SIZE)
        .into_iter()
        .map(|k| {
            if k < HIGH {
                2 * k
            } else {
                HIGH + 2 * (k - HIGH)
            }
        })
        .collect()
}
fn expected(request: &Request, sorted: &[u64]) -> Output {
    let mut output = match request.operation {
        SearchOperation::Entries | SearchOperation::Keys => {
            let rows: Vec<_> = sorted
                .iter()
                .copied()
                .filter(|k| *k >= request.lower)
                .take(request.limit as usize)
                .collect();
            let examined = rows.len() as u64;
            match request.operation {
                SearchOperation::Entries => Output {
                    checksum: 0,
                    examined,
                    entries: rows.into_iter().map(|k| (k, ordinal(k))).collect(),
                    keys: vec![],
                    found: None,
                },
                SearchOperation::Keys => Output {
                    checksum: 0,
                    examined,
                    entries: vec![],
                    keys: rows,
                    found: None,
                },
                _ => unreachable!(),
            }
        }
        SearchOperation::Find => {
            let position = request
                .target
                .and_then(|key| sorted.binary_search(&key).ok());
            Output {
                checksum: 0,
                examined: position.map_or(SIZE, |i| i as u64 + 1),
                entries: vec![],
                keys: vec![],
                found: position.map(|i| (sorted[i], ordinal(sorted[i]))),
            }
        }
    };
    // Independently consume expected payloads; the measured returned checksum
    // forces each implementation to read those fields inside its interval.
    let step = |digest: u64, value: u64| digest.wrapping_mul(1_099_511_628_211) ^ value;
    output.checksum = match request.operation {
        SearchOperation::Entries => output
            .entries
            .iter()
            .fold(0, |digest, &(key, value)| step(step(digest, key), value)),
        SearchOperation::Keys => output.keys.iter().fold(0, |digest, &key| step(digest, key)),
        SearchOperation::Find => output
            .found
            .map_or(0, |(key, value)| step(step(0, key), value)),
    };
    output
}

fn search_cases(sorted: &[u64]) -> Vec<(String, Request)> {
    let mut cases = vec![];
    for (kind, operation) in [
        ("entries", SearchOperation::Entries),
        ("keys", SearchOperation::Keys),
    ] {
        for limit in [32, 128] {
            for (label, lower) in [
                ("quarter", sorted[25_000]),
                ("three-quarter", sorted[75_000]),
                ("near-end", sorted[99_983]),
                ("interior-gap", sorted[25_000] + 1),
                ("between-halves", sorted[49_999] + 1),
                ("past-end", sorted[99_999] + 2),
            ] {
                cases.push((
                    format!("seek-{kind}-{limit}-{label}"),
                    Request {
                        operation,
                        lower,
                        limit,
                        target: None,
                    },
                ));
            }
        }
    }
    for (label, target) in [
        ("first", Some(sorted[0])),
        ("middle", Some(sorted[50_000])),
        ("last", Some(sorted[99_999])),
        ("miss", Some(sorted[0] + 1)),
    ] {
        cases.push((
            format!("predicate-find-{label}"),
            Request {
                operation: SearchOperation::Find,
                lower: 0,
                limit: 0,
                target,
            },
        ));
    }
    cases
}
fn summaries(report: &Value) -> Value {
    let mut groups: BTreeMap<(String, String), Vec<&Value>> = BTreeMap::new();
    for sample in report["samples"].as_array().unwrap() {
        groups
            .entry((
                sample["implementation"].as_str().unwrap().to_owned(),
                sample["case"].as_str().unwrap().to_owned(),
            ))
            .or_default()
            .push(sample);
    }
    json!(groups.into_iter().map(|((implementation,case),rows)| {
        let metric = |key:&str| {
            let mut values: Vec<u64> = rows.iter().map(|r| r[key].as_u64().unwrap()).collect();
            values.sort_unstable();
            json!({"min":values[0],"median":values[values.len()/2],"max":values[values.len()-1]})
        };
        let returned=rows[0]["returned_rows"].as_u64().unwrap();
        let examined=rows[0]["examined_rows"].as_u64().unwrap();
        let body=metric("instructions");
        let inner=metric("loop_instructions");
        json!({"implementation":implementation,"case":case,"trials":rows.len(),"instructions":body,"loop_instructions":inner,
            "returned_rows":returned,"examined_rows":examined,
            "instructions_per_returned_row":if returned>0 {Some(body["median"].as_u64().unwrap() as f64/returned as f64)}else{None},
            "instructions_per_examined_row":if examined>0 {Some(body["median"].as_u64().unwrap() as f64/examined as f64)}else{None}})
    }).collect::<Vec<_>>())
}
/// Across probe locations is different from repeated measurements of one location.
fn point_distributions(summary: &Value) -> Value {
    let mut groups: BTreeMap<(String, String), Vec<&Value>> = BTreeMap::new();
    for row in summary.as_array().unwrap() {
        let case = row["case"].as_str().unwrap();
        if let Some((operation, _)) = case.split_once("-rank-") {
            groups
                .entry((
                    row["implementation"].as_str().unwrap().to_owned(),
                    operation.to_owned(),
                ))
                .or_default()
                .push(row);
        }
    }
    json!(groups.into_iter().map(|((implementation, operation), rows)| {
        let distribution = |metric: &str| {
            let mut medians: Vec<u64> = rows.iter().map(|row| row[metric]["median"].as_u64().unwrap()).collect();
            medians.sort_unstable();
            let middle = medians.len()/2;
            let median = if medians.len().is_multiple_of(2) {(medians[middle-1] as f64 + medians[middle] as f64)/2.0} else {medians[middle] as f64};
            json!({"minimum_probe_median":medians[0], "median_across_probe_medians":median, "maximum_probe_median":medians[medians.len()-1],
                "max_trial_spread_for_one_probe":rows.iter().map(|row|row[metric]["max"].as_u64().unwrap()-row[metric]["min"].as_u64().unwrap()).max().unwrap()})
        };
        json!({"implementation":implementation,"operation":operation,"distinct_probe_keys":rows.len(),"instructions":distribution("instructions"),"loop_instructions":distribution("loop_instructions")})
    }).collect::<Vec<_>>())
}

fn main() {
    let started = unix_ms();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .canonicalize()
        .unwrap();
    let repo = root.parent().unwrap();
    let archive = PathBuf::from(
        std::env::var_os("MAP_SEARCH_ARCHIVE")
            .expect("MAP_SEARCH_ARCHIVE must name a newly prepared evidence directory"),
    )
    .canonicalize()
    .unwrap();
    assert!(archive.starts_with(repo), "archive must be inside this repository");
    let output = std::env::var_os("MAP_SEARCH_OUT")
        .map(PathBuf::from)
        .unwrap_or_else(|| archive.join("results.json"));
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    assert!(!output.exists(), "refusing to overwrite completed or partial evidence");
    assert!(
        output
            .parent()
            .unwrap()
            .canonicalize()
            .unwrap()
            .starts_with(repo)
    );
    let trials: u32 = std::env::var("BENCH_TRIALS")
        .unwrap_or_else(|_| "3".into())
        .parse()
        .unwrap();
    assert!((1..=10).contains(&trials));
    let manifest = source_manifest(&root);
    let server = repo
        .join("ver1/tmp/pocketic16/pocket-ic")
        .canonicalize()
        .unwrap();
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
    let variants = [
        ("rsx-retained", "rsx-retained.wasm", "wasm64", true),
        ("rsx-stable", "rsx-stable.wasm", "wasm64", true),
        ("mo-fast", "mofast-map-search.wasm", "wasm64", true),
        ("upstream-raw", "upstream-stable-map.wasm", "wasm32", false),
        (
            "upstream-managed",
            "upstream-managed-map.wasm",
            "wasm32",
            false,
        ),
    ];
    let keys = population();
    let mut sorted = keys.clone();
    sorted.sort_unstable();
    assert_eq!(sorted.len(), SIZE as usize);
    assert!(sorted.windows(2).all(|p| p[0] < p[1]));
    let trace_hash = hash(
        &keys
            .iter()
            .flat_map(|k| k.to_le_bytes())
            .collect::<Vec<_>>(),
    );
    let mut report = json!({"status":"running","started_unix_ms":started,"size":SIZE,"trials":trials,
        "metric":"performance_counter(0) deltas; body excludes Candid decode/reply and includes root scope; inner includes actual collection work/output allocation. Snapshot restored before EVERY individual point/search call. These are source-level measured intervals, not whole IC-call accounting.",
        "workload":{"keys":"shared Fisher-Yates LCG shuffled(100000), then low k -> 2*k; high k -> HIGH + 2*(k-HIGH). Full unsigned-width spaced keys.","values":"ordinal(key)","trace_sha256":trace_hash,"fill_message_rows":MESSAGE_BATCH,"snapshot":"fully populated and verified 100000-entry map; no timed construction; no warmups; restore identical snapshot for each measured update","point_operations_per_call":1,"search_consumption":"Every returned entry key and value, or returned key, is folded into an observable wrapping-u64 checksum inside timing. Find consumes only its matching result pair, while its predicate inspects visited keys.","postinsert_size":100001,"search_limit_counts":[32,128],"predicate_order":"ascending; first/middle/last/miss; examined includes matching row","upstream_search":"not exposed by archived comparator ABI; point lookup and insertion controls only; this is not a claim about stable-structures range API support","verification":"All 100000 baseline rows once per install. Search checks every returned key/value and exact examined count. Insert checks new key/value, length100001, and eight unchanged neighbor/sample keys; does not rescan every postinsert row."},
        "provenance":{"source_manifest":manifest,"runner_sha256":hash(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),"pocketic_version":version.trim(),"pocketic_sha256":hash(&std::fs::read(&server).unwrap()),"toolchain":std::fs::read_to_string(archive.join("inputs/toolchain.txt")).unwrap(),"input_manifest":input_manifest(&archive.join("inputs")),"mo_fast_build":serde_json::from_slice::<Value>(&std::fs::read(archive.join("inputs/mo-fast-source/build.json")).unwrap()).unwrap(),"upstream_build":serde_json::from_slice::<Value>(&std::fs::read(archive.join("inputs/upstream-provenance.json")).unwrap()).unwrap()},"artifacts":{},"populations":[],"samples":[]});
    for (implementation, filename, target, search_supported) in variants {
        let artifact = archive.join("inputs").join(filename);
        let wasm = std::fs::read(&artifact).unwrap();
        report["artifacts"][implementation] = json!({"path":artifact.strip_prefix(repo).unwrap(),"sha256":hash(&wasm),"bytes":wasm.len(),"target":target,"search_supported":search_supported});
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
            for batch in keys.chunks(MESSAGE_BATCH) {
                let sample: Sample = update(&pic, cid, "fill", (batch.to_vec(),));
                assert_eq!(sample.operations, batch.len() as u64);
            }
            let populated = memory(&pic, cid);
            assert_eq!(populated["state"]["entries"], SIZE);
            if implementation.starts_with("rsx") {
                let state: State = query(&pic, cid, "state", ());
                assert_eq!(
                    state
                        .counters
                        .iter()
                        .find(|(k, _)| k == "map_placement_stable")
                        .unwrap()
                        .1,
                    u64::from(implementation == "rsx-stable")
                );
            }
            for batch in keys.chunks(MESSAGE_BATCH) {
                assert_eq!(
                    query::<u64, _>(&pic, cid, "verify", (batch.to_vec(), Some(0u64))),
                    batch.len() as u64
                );
            }
            report["populations"].as_array_mut().unwrap().push(json!({"implementation":implementation,"trial":trial,"empty_memory":empty,"memory":populated,"baseline_verified_rows":SIZE,"trace_sha256":trace_hash}));
            save(&output, &report);
            println!("{implementation} trial {trial}: populated and verified {SIZE} entries");
            pic.stop_canister(cid, None).unwrap();
            let snapshot = pic.take_canister_snapshot(cid, None, None).unwrap();
            let point_cases = HIT_RANKS
                .into_iter()
                .map(|rank| (Operation::LookupHit, rank, sorted[rank]))
                .chain(
                    MISS_RANKS
                        .into_iter()
                        .map(|rank| (Operation::LookupMiss, rank, sorted[rank] + 1)),
                )
                .chain(
                    INSERT_RANKS
                        .into_iter()
                        .map(|rank| (Operation::InsertNew, rank, sorted[rank] + 1)),
                );
            for (operation, rank, key) in point_cases {
                pic.load_canister_snapshot(cid, None, snapshot.id.clone())
                    .unwrap();
                pic.start_canister(cid, None).unwrap();
                let sample: Sample = update(&pic, cid, "measure", (operation, vec![key]));
                assert_eq!(sample.operations, 1);
                if operation.is_read() {
                    assert_eq!(sample.checked_reads, 1);
                }
                let present = if matches!(operation, Operation::LookupMiss) {
                    None
                } else {
                    Some(0u64)
                };
                assert_eq!(
                    query::<u64, _>(&pic, cid, "verify", (vec![key], present)),
                    1
                );
                let inserted = matches!(operation, Operation::InsertNew);
                let mut neighbors = vec![];
                if inserted {
                    // Adjacent ranks plus distributed sentinels, all distinct baseline keys.
                    for at in [
                        rank.saturating_sub(1),
                        rank,
                        (rank + 1).min(SIZE as usize - 1),
                        (rank + 2).min(SIZE as usize - 1),
                        0,
                        25_000,
                        50_000,
                        75_000,
                        99_999,
                        12_345,
                        67_890,
                    ] {
                        if !neighbors.contains(&sorted[at]) {
                            neighbors.push(sorted[at]);
                        }
                        if neighbors.len() == 8 {
                            break;
                        }
                    }
                    assert_eq!(neighbors.len(), 8);
                    assert_eq!(
                        query::<u64, _>(&pic, cid, "verify", (neighbors.clone(), Some(0u64))),
                        8
                    );
                }
                let after = memory(&pic, cid);
                assert_eq!(after["state"]["entries"], SIZE + u64::from(inserted));
                report["samples"].as_array_mut().unwrap().push(json!({"implementation":implementation,"trial":trial,"case":format!("{}-rank-{rank}",operation.name()),"operation":operation.name(),"population_before":SIZE,"key":key,"rank":rank,"operations":1,"instructions":sample.instructions,"loop_instructions":sample.loop_instructions,"returned_rows":u64::from(matches!(operation,Operation::LookupHit)),"examined_rows":0,"memory_before":populated,"memory_after":after,"memory_delta":memory_delta(&populated,&after),"verified":true,"unchanged_baseline_keys_verified":neighbors}));
                pic.stop_canister(cid, None).unwrap();
            }
            if search_supported {
                for (case, request) in search_cases(&sorted) {
                    let expect = expected(&request, &sorted);
                    pic.load_canister_snapshot(cid, None, snapshot.id.clone())
                        .unwrap();
                    pic.start_canister(cid, None).unwrap();
                    let sample: SearchSample = update(&pic, cid, "search", (request.clone(),));
                    assert_eq!(
                        sample.output.examined, expect.examined,
                        "{implementation}: {case} examined"
                    );
                    assert_eq!(
                        sample.output.entries, expect.entries,
                        "{implementation}: {case} entries"
                    );
                    assert_eq!(
                        sample.output.keys, expect.keys,
                        "{implementation}: {case} keys"
                    );
                    assert_eq!(
                        sample.output.found, expect.found,
                        "{implementation}: {case} found"
                    );
                    assert_eq!(
                        sample.output.checksum, expect.checksum,
                        "{implementation}: {case} consumed-row checksum"
                    );
                    let returned = sample.output.entries.len()
                        + sample.output.keys.len()
                        + usize::from(sample.output.found.is_some());
                    assert_eq!(
                        query::<State, _>(&pic, cid, "state", ()).entries,
                        Some(SIZE)
                    );
                    report["samples"].as_array_mut().unwrap().push(json!({"implementation":implementation,"trial":trial,"case":case,"operation":"search","population_before":SIZE,"request":request,"instructions":sample.instructions,"loop_instructions":sample.loop_instructions,"returned_rows":returned,"examined_rows":sample.output.examined,"output":sample.output,"verified":true}));
                    pic.stop_canister(cid, None).unwrap();
                }
            }
            pic.delete_canister_snapshot(cid, None, snapshot.id)
                .unwrap();
            pic.delete_canister(cid, None).unwrap();
            save(&output, &report);
            println!(
                "{implementation} trial {trial}: all independent lookup/insert/search cases verified"
            );
        }
    }
    assert_eq!(
        report["provenance"]["source_manifest"],
        source_manifest(&root)
    );
    for (name, artifact) in report["artifacts"].as_object().unwrap() {
        assert_eq!(
            artifact["sha256"],
            hash(&std::fs::read(repo.join(artifact["path"].as_str().unwrap())).unwrap()),
            "artifact changed: {name}"
        );
    }
    assert_eq!(
        report["provenance"]["input_manifest"],
        input_manifest(&archive.join("inputs"))
    );
    report["summary"] = summaries(&report);
    report["point_distributions"] = point_distributions(&report["summary"]);
    report["status"] = json!("complete");
    report["finished_unix_ms"] = json!(unix_ms());
    save(&output, &report);
    println!(
        "PASS: {} measured calls; {}",
        report["samples"].as_array().unwrap().len(),
        output.display()
    );
}
