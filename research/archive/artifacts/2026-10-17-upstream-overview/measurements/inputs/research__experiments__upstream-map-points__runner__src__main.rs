//! Focused ordinary-ABI Map qualification against one restored 100k population.
//! Usage: map-points ARTIFACT LABEL {retained|stable} OUTPUT.json
//! BENCH_TRIALS defaults to 3; TMPDIR must be a short repository-local directory.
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
            let middle=values.len()/2;
            let median=if values.len().is_multiple_of(2) {(values[middle-1] as f64+values[middle] as f64)/2.0} else {values[middle] as f64};
            json!({"min":values[0],"median":median,"max":values[values.len()-1]})
        };
        let operations=rows[0]["operations"].as_u64().unwrap();
        let returned=rows[0]["returned_rows"].as_u64().unwrap();
        let examined=rows[0]["examined_rows"].as_u64().unwrap();
        let body=metric("instructions");
        let inner=metric("loop_instructions");
        json!({"implementation":implementation,"case":case,"trials":rows.len(),"operations":operations,"instructions":body,"loop_instructions":inner,
            "returned_rows":returned,"examined_rows":examined,
            "instructions_per_operation":body["median"].as_f64().unwrap()/operations as f64,
            "loop_instructions_per_operation":inner["median"].as_f64().unwrap()/operations as f64,
            "instructions_per_returned_row":if returned>0 {Some(body["median"].as_f64().unwrap()/returned as f64)}else{None},
            "instructions_per_examined_row":if examined>0 {Some(body["median"].as_f64().unwrap()/examined as f64)}else{None}})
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
            let mut medians: Vec<f64> = rows.iter().map(|row| row[metric]["median"].as_f64().unwrap()).collect();
            medians.sort_unstable_by(f64::total_cmp);
            let middle = medians.len()/2;
            let median = if medians.len().is_multiple_of(2) {(medians[middle-1] + medians[middle])/2.0} else {medians[middle]};
            json!({"minimum_probe_median":medians[0], "median_across_probe_medians":median, "maximum_probe_median":medians[medians.len()-1],
                "max_trial_spread_for_one_probe":rows.iter().map(|row|row[metric]["max"].as_u64().unwrap()-row[metric]["min"].as_u64().unwrap()).max().unwrap()})
        };
        json!({"implementation":implementation,"operation":operation,"distinct_probe_keys":rows.len(),"instructions":distribution("instructions"),"loop_instructions":distribution("loop_instructions")})
    }).collect::<Vec<_>>())
}

fn neighbor_keys(inserted: &[u64], sorted: &[u64]) -> Vec<u64> {
    let mut keys = std::collections::BTreeSet::new();
    for key in inserted {
        let rank = sorted.partition_point(|existing| existing < key);
        if rank > 0 {
            keys.insert(sorted[rank - 1]);
        }
        if let Some(&next) = sorted.get(rank) {
            keys.insert(next);
        }
    }
    for rank in HIT_RANKS {
        keys.insert(sorted[rank]);
    }
    keys.into_iter().collect()
}

fn point_cases(sorted: &[u64]) -> Vec<(String, Operation, Vec<u64>)> {
    let mut cases: Vec<_> = HIT_RANKS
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
        )
        .map(|(operation, rank, key)| {
            (
                format!("{}-rank-{rank}", operation.name()),
                operation,
                vec![key],
            )
        })
        .collect();
    // Historical profiling selected this key because its destination leaf was
    // full. Keep it separate from the eight-position distribution: a changed
    // layout need not reproduce that shape, so report allocation deltas only.
    cases.push((
        "insert-new-split-candidate-rank-325".into(),
        Operation::InsertNew,
        vec![sorted[325] + 1],
    ));
    for (label, keys) in [
        (
            "neighbor",
            (25_000..25_032).map(|rank| sorted[rank] + 1).collect(),
        ),
        (
            "scatter",
            (0..32)
                .map(|i| sorted[i * (SIZE as usize - 1) / 31] + 1)
                .collect(),
        ),
        (
            "append",
            (1..=32)
                .map(|i| sorted[SIZE as usize - 1] + 2 * i)
                .collect(),
        ),
    ] {
        cases.push((
            format!("insert-new-batch32-{label}"),
            Operation::InsertNew,
            keys,
        ));
    }
    for (_, operation, keys) in &cases {
        let unique: std::collections::BTreeSet<_> = keys.iter().collect();
        assert_eq!(unique.len(), keys.len());
        for key in keys {
            assert_eq!(
                sorted.binary_search(key).is_ok(),
                matches!(operation, Operation::LookupHit)
            );
        }
    }
    cases
}

fn main() {
    let started = unix_ms();
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    assert_eq!(
        args.len(),
        4,
        "usage: map-points ARTIFACT LABEL retained|stable OUTPUT.json"
    );
    let artifact = PathBuf::from(&args[0]).canonicalize().unwrap();
    let implementation = args[1].to_str().unwrap();
    let placement = args[2].to_str().unwrap();
    assert!(matches!(placement, "retained" | "stable"));
    let output = PathBuf::from(&args[3]);
    let bench = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors().nth(4).unwrap().join("bench").canonicalize().unwrap();
    let repo = bench.parent().unwrap();
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    assert!(
        output
            .parent()
            .unwrap()
            .canonicalize()
            .unwrap()
            .starts_with(repo)
    );
    assert!(
        !output.exists(),
        "refusing to overwrite completed or partial evidence"
    );
    let temporary =
        PathBuf::from(std::env::var_os("TMPDIR").expect("set a short repository-local TMPDIR"))
            .canonicalize()
            .unwrap();
    assert!(temporary.starts_with(repo));
    assert!(
        temporary.as_os_str().len() <= 65,
        "TMPDIR too long for PocketIC Unix sockets"
    );
    let trials: u32 = std::env::var("BENCH_TRIALS")
        .unwrap_or_else(|_| "3".into())
        .parse()
        .unwrap();
    assert!((1..=10).contains(&trials));
    let server = repo
        .join("ver1/tmp/pocketic16/pocket-ic")
        .canonicalize()
        .unwrap();
    let version = std::process::Command::new(&server)
        .arg("--version")
        .output()
        .unwrap();
    assert!(version.status.success());
    let version = String::from_utf8(version.stdout).unwrap();
    assert_eq!(version.trim(), "pocket-ic-server 16.0.0");
    let wasm = std::fs::read(&artifact).unwrap();
    let wasm_hash = hash(&wasm);
    let runner = std::env::current_exe().unwrap();
    let sources = [
        "runner/src/bin/map-points.rs",
        "protocol/src/lib.rs",
        "protocol/src/search.rs",
        "../research/experiments/upstream-map-points/Cargo.lock",
        "../research/experiments/upstream-map-points/runner/src/main.rs",
        "../research/experiments/upstream-map-points/runner/Cargo.toml",
        "../research/experiments/upstream-map-points/common/endpoints.rs",
        "../research/experiments/upstream-map-points/common/search.rs",
    ];
    let source_hashes: BTreeMap<_, _> = sources
        .into_iter()
        .map(|path| (path, hash(&std::fs::read(bench.join(path)).unwrap())))
        .collect();
    let artifact_provenance = std::env::var_os("MAP_POINTS_PROVENANCE").map(|path| {
        let bytes = std::fs::read(&path).unwrap();
        json!({"path":path,"sha256":hash(&bytes),"content":serde_json::from_slice::<Value>(&bytes).unwrap()})
    });
    let keys = population();
    let mut sorted = keys.clone();
    sorted.sort_unstable();
    assert_eq!(sorted.len(), SIZE as usize);
    assert!(sorted.windows(2).all(|pair| pair[0] < pair[1]));
    let trace_hash = hash(
        &keys
            .iter()
            .flat_map(|key| key.to_le_bytes())
            .collect::<Vec<_>>(),
    );
    let points = point_cases(&sorted);
    let searches = search_cases(&sorted);
    let mut report = json!({
        "status":"running", "started_unix_ms":started, "implementation":implementation,
        "placement":placement, "size":SIZE, "trials":trials,
        "metric":"performance_counter(0) deltas. Body includes thread-local map access; inner includes upstream public BTreeMap calls. Candid decode/reply, host snapshot operations and verification are outside both intervals.",
        "workload":{
            "keys":"shared shuffled(100000), then low k -> 2*k; high k -> HIGH + 2*(k-HIGH)",
            "values":"ordinal(key)", "trace_sha256":trace_hash, "fill_message_rows":MESSAGE_BATCH,
            "snapshot":"Fully populated, all rows verified, then snapshot restored before EVERY individual measured point/search/batch call. No timed construction or warmups; first access in a message is not a claim about cold host caches.",
            "points":"8 hit keys, 4 missing keys, 8 independent one-key inserts, plus a separately labeled split candidate at rank325/key651 selected by historical profiling. The candidate does not assert a current leaf shape; committed allocation deltas are reported. Each point insert restores the same population.",
            "batches":"32 inserts in one thread-local map borrow: neighbor ranks25000..25031, scatter ranks floor(i*99999/31), append32 after the last key. The whole batch is timed; no claim about the first versus subsequent operation cost.",
            "searches":"Entries/keys inclusive seek, limits32/128, six bounds each; ascending predicate find first/middle/last/miss. Returned payload and checksum independently verified.",
            "verification":"All baseline rows after population. Every inserted key/value, adjacent baseline neighbors and distributed sentinels, exact postinsert length. No full-map postinsert rescan. Search output, examined count and unchanged length verified.",
            "memory":"Committed IC capacities and upstream map-region capacity before/after each call. Does not measure dirty pages, peak allocation traffic or cycles. Query validation is discarded by IC."
        },
        "provenance":{
            "artifact":{"path":artifact,"sha256":wasm_hash,"bytes":wasm.len(),"target":"wasm32"},
            "artifact_build":artifact_provenance,
            "runner_sha256":hash(&std::fs::read(&runner).unwrap()),
            "runner_sources":source_hashes,
            "pocketic_version":version.trim(), "pocketic_sha256":hash(&std::fs::read(&server).unwrap())
        },
        "expected_calls_per_trial":{"point_and_batch":points.len(),"search":searches.len(),"population":keys.len().div_ceil(MESSAGE_BATCH)},
        "populations":[], "samples":[]
    });
    save(&output, &report);
    let pic = PocketIcBuilder::new()
        .with_application_subnet()
        .with_server_binary(server)
        .build();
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
        let mut fill_samples = vec![];
        for batch in keys.chunks(MESSAGE_BATCH) {
            let sample: Sample = update(&pic, cid, "fill", (batch.to_vec(),));
            assert_eq!(sample.operations, batch.len() as u64);
            fill_samples.push(sample);
        }
        let populated = memory(&pic, cid);
        assert_eq!(populated["state"]["entries"], SIZE);
        let state: State = query(&pic, cid, "state", ());
        assert_eq!(
            state
                .counters
                .iter()
                .find(|(key, _)| key == "map_placement_stable")
                .unwrap()
                .1,
            u64::from(placement == "stable")
        );
        for batch in keys.chunks(MESSAGE_BATCH) {
            assert_eq!(
                query::<u64, _>(&pic, cid, "verify", (batch.to_vec(), Some(0u64))),
                batch.len() as u64
            );
        }
        report["populations"].as_array_mut().unwrap().push(json!({
            "implementation":implementation,"trial":trial,"empty_memory":empty,"memory":populated,
            "baseline_verified_rows":SIZE,"trace_sha256":trace_hash,"fill_samples":fill_samples
        }));
        save(&output, &report);
        println!("{implementation} trial {trial}: populated and verified {SIZE} rows");
        pic.stop_canister(cid, None).unwrap();
        let snapshot = pic.take_canister_snapshot(cid, None, None).unwrap();
        for (case, operation, keys) in &points {
            pic.load_canister_snapshot(cid, None, snapshot.id.clone())
                .unwrap();
            pic.start_canister(cid, None).unwrap();
            let sample: Sample = update(&pic, cid, "measure", (*operation, keys.clone()));
            assert_eq!(sample.operations, keys.len() as u64);
            assert_eq!(
                sample.checked_reads,
                if operation.is_read() {
                    keys.len() as u64
                } else {
                    0
                }
            );
            let present = if matches!(operation, Operation::LookupMiss) {
                None
            } else {
                Some(0u64)
            };
            assert_eq!(
                query::<u64, _>(&pic, cid, "verify", (keys.clone(), present)),
                keys.len() as u64
            );
            let inserted = matches!(operation, Operation::InsertNew);
            let neighbors = if inserted {
                neighbor_keys(keys, &sorted)
            } else {
                vec![]
            };
            if inserted {
                assert_eq!(
                    query::<u64, _>(&pic, cid, "verify", (neighbors.clone(), Some(0u64))),
                    neighbors.len() as u64
                );
            }
            let after = memory(&pic, cid);
            assert_eq!(
                after["state"]["entries"],
                SIZE + if inserted { keys.len() as u64 } else { 0 }
            );
            report["samples"].as_array_mut().unwrap().push(json!({
                "implementation":implementation,"trial":trial,"case":case,"operation":operation.name(),
                "population_before":SIZE,"keys":keys,"operations":sample.operations,
                "instructions":sample.instructions,"loop_instructions":sample.loop_instructions,
                "returned_rows":if matches!(operation,Operation::LookupHit) {keys.len()} else {0}, "examined_rows":0,
                "memory_before":populated,"memory_after":after,"memory_delta":memory_delta(&populated,&after),
                "verified":true,"unchanged_baseline_keys_verified":neighbors
            }));
            pic.stop_canister(cid, None).unwrap();
            save(&output, &report);
        }
        for (case, request) in &searches {
            let expect = expected(request, &sorted);
            pic.load_canister_snapshot(cid, None, snapshot.id.clone())
                .unwrap();
            pic.start_canister(cid, None).unwrap();
            let sample: SearchSample = update(&pic, cid, "search", (request.clone(),));
            assert_eq!(sample.output, expect, "{implementation}: {case}");
            let after = memory(&pic, cid);
            assert_eq!(after["state"]["entries"], SIZE);
            report["samples"].as_array_mut().unwrap().push(json!({
                "implementation":implementation,"trial":trial,"case":case,"operation":"search",
                "population_before":SIZE,"request":request,"operations":1,
                "instructions":sample.instructions,"loop_instructions":sample.loop_instructions,
                "returned_rows":sample.output.entries.len()+sample.output.keys.len()+usize::from(sample.output.found.is_some()),
                "examined_rows":sample.output.examined,"output":sample.output,
                "memory_before":populated,"memory_after":after,"memory_delta":memory_delta(&populated,&after),"verified":true
            }));
            pic.stop_canister(cid, None).unwrap();
            save(&output, &report);
        }
        pic.delete_canister_snapshot(cid, None, snapshot.id)
            .unwrap();
        pic.delete_canister(cid, None).unwrap();
        println!(
            "{implementation} trial {trial}: all {} independent calls verified",
            points.len() + searches.len()
        );
    }
    assert_eq!(
        wasm_hash,
        hash(&std::fs::read(&artifact).unwrap()),
        "artifact changed during measurement"
    );
    for (path, digest) in source_hashes {
        assert_eq!(
            digest,
            hash(&std::fs::read(bench.join(path)).unwrap()),
            "runner/protocol source changed: {path}"
        );
    }
    assert_eq!(
        report["samples"].as_array().unwrap().len(),
        trials as usize * (points.len() + searches.len())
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
