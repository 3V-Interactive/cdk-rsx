use candid::{CandidType, Deserialize, Principal, utils::ArgumentEncoder};
use pocket_ic::{PocketIc, PocketIcBuilder};
use rsx_mutation_gates_protocol::{Kind, Operation, Probe, Sample, State, value};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
const MAP_BASE: u64 = 100_000;
const SEQ_BASE: u64 = 256;
const PROBES: u64 = 512;
const PROBE_BATCH: u64 = 128;
const MAX_PUSH_PROBES: u64 = 2048;
const TRIALS: u64 = 3;
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn call<R: CandidType + for<'de> Deserialize<'de>, A: ArgumentEncoder>(
    pic: &PocketIc,
    cid: Principal,
    method: &str,
    args: A,
    read: bool,
) -> R {
    let payload = candid::encode_args(args).unwrap();
    let reply = if read {
        pic.query_call(cid, Principal::anonymous(), method, payload)
    } else {
        pic.update_call(cid, Principal::anonymous(), method, payload)
    };
    candid::decode_one(&reply.unwrap_or_else(|e| panic!("{method}: {e:?}"))).unwrap()
}
fn fill(pic: &PocketIc, cid: Principal, kind: Kind, from: u64, count: u64) {
    for start in (from..from + count).step_by(512) {
        let _: () = call(
            pic,
            cid,
            "fill",
            (kind, start, (from + count - start).min(512)),
            false,
        );
    }
}
fn state(pic: &PocketIc, cid: Principal, kind: Kind) -> State {
    call(pic, cid, "state", (kind,), true)
}
fn memory(pic: &PocketIc, cid: Principal, kind: Kind) -> Value {
    let metrics = pic.canister_status(cid, None).unwrap().memory_metrics;
    let wasm: u64 = metrics.wasm_memory_size.0.to_string().parse().unwrap();
    let stable: u64 = metrics.stable_memory_size.0.to_string().parse().unwrap();
    json!({"wasm_capacity_bytes":wasm,"stable_capacity_bytes":stable,"total_capacity_bytes":wasm+stable,"state":state(pic,cid,kind)})
}
fn counter(state: &State, key: &str) -> u64 {
    state.counters.iter().find(|x| x.0 == key).unwrap().1
}
fn save(path: &Path, report: &Value) {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(report).unwrap()).unwrap();
    std::fs::rename(tmp, path).unwrap();
}
fn restore(pic: &PocketIc, cid: Principal, id: &[u8]) {
    pic.stop_canister(cid, None).unwrap();
    pic.load_canister_snapshot(cid, None, id.to_vec()).unwrap();
    pic.start_canister(cid, None).unwrap();
}
#[derive(Clone, Debug)]
struct Case {
    name: String,
    kind: Kind,
    extra: u64,
    removed: u64,
    operation: Operation,
}
fn add(
    cases: &mut BTreeMap<String, Case>,
    origins: &mut Value,
    variant: &str,
    category: &str,
    case: Case,
) {
    origins
        .as_array_mut()
        .unwrap()
        .push(json!({"variant":variant,"category":category,"case":case.name}));
    cases.insert(case.name.clone(), case);
}
fn verify_sequence(pic: &PocketIc, cid: Principal, expected: &[u64]) {
    assert_eq!(state(pic, cid, Kind::QueueDeque).len, expected.len() as u64);
    for (chunk, values) in expected.chunks(512).enumerate() {
        let indices: Vec<_> =
            (chunk as u64 * 512..chunk as u64 * 512 + values.len() as u64).collect();
        let actual: Vec<Option<u64>> = call(pic, cid, "read", (Kind::QueueDeque, indices), true);
        assert_eq!(actual, values.iter().copied().map(Some).collect::<Vec<_>>());
    }
    let end: Vec<Option<u64>> = call(
        pic,
        cid,
        "read",
        (Kind::QueueDeque, vec![expected.len() as u64]),
        true,
    );
    assert_eq!(end, vec![None]);
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(
        args.len(),
        4,
        "usage: runner INPUTS.json POCKET_IC_SERVER OUTPUT.json"
    );
    let config_bytes = std::fs::read(&args[1]).unwrap();
    let config: Value = serde_json::from_slice(&config_bytes).unwrap();
    let server = &args[2];
    let output = Path::new(&args[3]);
    assert!(!output.exists(), "refusing to overwrite previous result");
    assert_eq!(
        hash(&std::fs::read(server).unwrap()),
        "69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792"
    );
    let version = std::process::Command::new(server)
        .arg("--version")
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8(version.stdout).unwrap().trim(),
        "pocket-ic-server 16.0.0"
    );
    let pic = PocketIcBuilder::new()
        .with_application_subnet()
        .with_server_binary(server.into())
        .build();
    let mut report = json!({"status":"running","trials":TRIALS,"map_base":MAP_BASE,"sequence_base":SEQ_BASE,"minimum_insert_discovery_horizon":PROBES,"max_sequence_push_discovery_horizon":MAX_PUSH_PROBES,"discovery_message_limit":PROBE_BATCH,
        "methodology":{"setup":"Same root-bound opaque module fixture and sequential trace for baseline/current-final/affinity. All 100000 Map rows and 256 sequence rows verified once per binary. Union of discovered logical states replayed on every binary; unchanged counter delta is not proof of no allocations.","measurement":"Body includes normal root::with and finalization; inner includes scoped service method. Candid decoding/reply, statistics and verification excluded. Each measured single operation or 32-rotation call restores an identical prepared snapshot.","map_verification":"Each sampled insert checks resulting cardinality, new key/value and eight spread baseline keys; does not re-read every existing Map row after every mutation.","sequence_verification":"Every sequence value and an out-of-bounds index checked after each measured operation.","capacity":"IC status gives committed post-call capacities, not transient execution peaks. Both arenas remain attached for all cases.","classification":"Live allocation totals and high water are observed. A grow label is not private structural evidence of a B-tree split; unchanged net delta does not rule out allocator work. Queue<T> aliases Deque<T>; FIFO methods measured once."},
        "config_sha256":hash(&config_bytes),"runner_sha256":hash(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),"pocketic_sha256":hash(&std::fs::read(server).unwrap()),"inputs":config,"discovery":[],"origins":[],"samples":[],"summary":[]});
    let mut instances = vec![];
    let mut cases = BTreeMap::new();
    for input in config.as_array().unwrap() {
        let label = input["label"].as_str().unwrap().to_owned();
        let path = input["wasm"].as_str().unwrap();
        let bytes = std::fs::read(path).unwrap();
        assert_eq!(hash(&bytes), input["sha256"].as_str().unwrap());
        let cid = pic.create_canister();
        pic.add_cycles(cid, 100_000_000_000_000);
        let module_hash = Sha256::digest(&bytes).to_vec();
        pic.install_canister(cid, bytes, candid::encode_args(()).unwrap(), None);
        assert_eq!(
            pic.canister_status(cid, None).unwrap().module_hash,
            Some(module_hash)
        );
        fill(&pic, cid, Kind::Map, 0, MAP_BASE);
        fill(&pic, cid, Kind::QueueDeque, 0, SEQ_BASE);
        assert_eq!(state(&pic, cid, Kind::Map).len, MAP_BASE);
        for start in (0..MAP_BASE).step_by(512) {
            let keys: Vec<_> = (start..(start + 512).min(MAP_BASE)).collect();
            let actual: Vec<Option<u64>> = call(&pic, cid, "read", (Kind::Map, keys.clone()), true);
            assert_eq!(
                actual,
                keys.iter().map(|&key| Some(value(key))).collect::<Vec<_>>()
            );
        }
        verify_sequence(&pic, cid, &(0..SEQ_BASE).collect::<Vec<_>>());
        pic.stop_canister(cid, None).unwrap();
        let base = pic.take_canister_snapshot(cid, None, None).unwrap();
        pic.start_canister(cid, None).unwrap();
        for (kind, pop) in [
            (Kind::Map, false),
            (Kind::QueueDeque, false),
            (Kind::QueueDeque, true),
        ] {
            restore(&pic, cid, &base.id);
            let start = if kind == Kind::Map {
                MAP_BASE
            } else {
                SEQ_BASE
            };
            let horizon = if pop { PROBE_BATCH } else { PROBES };
            let mut probes: Vec<Probe> = vec![];
            loop {
                let offset = probes.len() as u64;
                let batch: Vec<Probe> = call(
                    &pic,
                    cid,
                    "probe",
                    (kind, start + offset, PROBE_BATCH, pop),
                    false,
                );
                assert_eq!(batch.len(), PROBE_BATCH as usize);
                probes.extend(batch);
                let positive = probes.iter().any(|p| {
                    counter(&p.after, "allocated_block_bytes")
                        > counter(&p.before, "allocated_block_bytes")
                });
                if probes.len() as u64 >= horizon && (pop || kind == Kind::Map || positive) {
                    break;
                }
                assert!(
                    (probes.len() as u64) < MAX_PUSH_PROBES,
                    "no positive sequence backing-growth gate within bounded discovery"
                );
            }
            if !pop && kind == Kind::QueueDeque {
                assert!(
                    probes
                        .iter()
                        .any(|p| counter(&p.after, "allocated_block_bytes")
                            > counter(&p.before, "allocated_block_bytes")),
                    "required sequence positive backing-growth gate missing"
                );
            }
            for (index, probe) in probes.iter().enumerate() {
                let expected_before = if pop {
                    SEQ_BASE - index as u64
                } else {
                    start + index as u64
                };
                assert_eq!(probe.before.len, expected_before);
                assert_eq!(
                    probe.after.len,
                    if pop {
                        expected_before - 1
                    } else {
                        expected_before + 1
                    }
                );
            }
            let mut found = BTreeSet::new();
            for (index, probe) in probes.iter().enumerate() {
                let delta = counter(&probe.after, "allocated_block_bytes") as i128
                    - counter(&probe.before, "allocated_block_bytes") as i128;
                let category = if delta > 0 {
                    "live-grows"
                } else if delta < 0 {
                    "live-shrinks"
                } else {
                    "live-unchanged"
                };
                let kind_name = if kind == Kind::Map {
                    "map-insert"
                } else if pop {
                    "sequence-pop"
                } else {
                    "sequence-push"
                };
                let mut categories = vec![category];
                if counter(&probe.after, "logical_high_water_bytes")
                    > counter(&probe.before, "logical_high_water_bytes")
                {
                    categories.push("high-water-grows");
                }
                for category in categories {
                    if !found.insert(category) {
                        continue;
                    }
                    let case = Case {
                        name: format!("{kind_name}-offset-{index}"),
                        kind,
                        extra: if pop { 0 } else { index as u64 },
                        removed: if pop { index as u64 } else { 0 },
                        operation: probe.operation,
                    };
                    add(&mut cases, &mut report["origins"], &label, category, case);
                }
            }
            report["discovery"].as_array_mut().unwrap().push(json!({"label":label,"kind":kind,"pop":pop,"probes":probes,"categories_found":found}));
        }
        println!("{label}: populated, verified and discovered gate prefixes");
        instances.push((label, cid, base.id));
        save(output, &report);
    }
    cases.insert(
        "sequence-rotate32".into(),
        Case {
            name: "sequence-rotate32".into(),
            kind: Kind::QueueDeque,
            extra: 0,
            removed: 0,
            operation: Operation::Rotate(32),
        },
    );
    cases.insert(
        "sequence-drained-reuse".into(),
        Case {
            name: "sequence-drained-reuse".into(),
            kind: Kind::QueueDeque,
            extra: 0,
            removed: SEQ_BASE,
            operation: Operation::Insert(SEQ_BASE),
        },
    );
    report["cases"]=json!(cases.values().map(|c|json!({"name":c.name,"kind":c.kind,"extra":c.extra,"removed":c.removed,"operation":c.operation})).collect::<Vec<_>>());
    save(output, &report);
    for (label, cid, base) in &instances {
        for case in cases.values() {
            restore(&pic, *cid, base);
            let initial = if case.kind == Kind::Map {
                MAP_BASE
            } else {
                SEQ_BASE
            };
            fill(&pic, *cid, case.kind, initial, case.extra);
            if case.removed > 0 {
                let removed: Vec<u64> = call(&pic, *cid, "drain", (case.removed,), false);
                assert_eq!(removed, (0..case.removed).collect::<Vec<_>>());
            }
            let before = memory(&pic, *cid, case.kind);
            pic.stop_canister(*cid, None).unwrap();
            let prepared = pic.take_canister_snapshot(*cid, None, None).unwrap();
            for trial in 1..=TRIALS {
                restore(&pic, *cid, &prepared.id);
                let sample: Sample =
                    call(&pic, *cid, "measure", (case.kind, case.operation), false);
                let after = memory(&pic, *cid, case.kind);
                if case.kind == Kind::Map {
                    let Operation::Insert(key) = case.operation else {
                        unreachable!()
                    };
                    assert!(sample.values.is_empty());
                    assert_eq!(state(&pic, *cid, Kind::Map).len, MAP_BASE + case.extra + 1);
                    let keys = vec![0, 1, 12499, 24999, 49999, 50000, 74999, 99999, key];
                    let actual: Vec<Option<u64>> =
                        call(&pic, *cid, "read", (Kind::Map, keys.clone()), true);
                    assert_eq!(
                        actual,
                        keys.into_iter()
                            .map(|key| Some(value(key)))
                            .collect::<Vec<_>>()
                    );
                } else {
                    let mut expected: std::collections::VecDeque<u64> =
                        (case.removed..SEQ_BASE + case.extra).collect();
                    let returns = match case.operation {
                        Operation::Insert(key) => {
                            expected.push_back(key);
                            vec![]
                        }
                        Operation::Pop => expected.pop_front().into_iter().collect(),
                        Operation::Rotate(count) => {
                            let mut out = vec![];
                            for _ in 0..count {
                                let v = expected.pop_front().unwrap();
                                expected.push_back(v);
                                out.push(v)
                            }
                            out
                        }
                    };
                    assert_eq!(sample.values, returns);
                    verify_sequence(&pic, *cid, &expected.into_iter().collect::<Vec<_>>());
                }
                let old: State = serde_json::from_value(before["state"].clone()).unwrap();
                let new: State = serde_json::from_value(after["state"].clone()).unwrap();
                let deltas: BTreeMap<_, _> = new
                    .counters
                    .iter()
                    .map(|(name, value)| {
                        (name.clone(), *value as i128 - counter(&old, name) as i128)
                    })
                    .collect();
                let net = deltas["allocated_block_bytes"];
                let observed = if net > 0 {
                    "live-grows"
                } else if net < 0 {
                    "live-shrinks"
                } else {
                    "live-unchanged"
                };
                report["samples"].as_array_mut().unwrap().push(json!({"label":label,"case":case.name,"trial":trial,"before":before,"after":after,"sample":sample,"counter_deltas":deltas,"observed_live_allocation":observed,"committed_capacity_delta_bytes":{"wasm":after["wasm_capacity_bytes"].as_u64().unwrap() as i128-before["wasm_capacity_bytes"].as_u64().unwrap() as i128,"stable":after["stable_capacity_bytes"].as_u64().unwrap() as i128-before["stable_capacity_bytes"].as_u64().unwrap() as i128}}));
                save(output, &report);
            }
            pic.delete_canister_snapshot(*cid, None, prepared.id)
                .unwrap();
            println!("{label}: {} verified, 3 restored trials", case.name);
        }
    }
    for input in config.as_array().unwrap() {
        let label = input["label"].as_str().unwrap();
        assert!(
            report["samples"]
                .as_array()
                .unwrap()
                .iter()
                .any(|row| row["label"] == label
                    && row["case"].as_str().unwrap().starts_with("sequence-push-")
                    && row["counter_deltas"]["allocated_block_bytes"]
                        .as_i64()
                        .unwrap()
                        > 0),
            "required measured positive sequence backing growth missing for {label}"
        );
    }
    let mut groups: BTreeMap<(String, String), Vec<&Value>> = BTreeMap::new();
    for row in report["samples"].as_array().unwrap() {
        groups
            .entry((
                row["label"].as_str().unwrap().into(),
                row["case"].as_str().unwrap().into(),
            ))
            .or_default()
            .push(row);
    }
    let mut summary = vec![];
    for ((label, case), rows) in groups {
        let mut body: Vec<_> = rows
            .iter()
            .map(|r| r["sample"]["body"].as_u64().unwrap())
            .collect();
        body.sort();
        let mut inner: Vec<_> = rows
            .iter()
            .map(|r| r["sample"]["inner"].as_u64().unwrap())
            .collect();
        inner.sort();
        summary.push(json!({"label":label,"case":case,"trials":rows.len(),"body":{"min":body[0],"median":body[1],"max":body[2]},"inner":{"min":inner[0],"median":inner[1],"max":inner[2]}}));
    }
    assert_eq!(
        std::fs::read(&args[1]).unwrap(),
        config_bytes,
        "configuration changed during run"
    );
    for input in config.as_array().unwrap() {
        assert_eq!(
            hash(&std::fs::read(input["wasm"].as_str().unwrap()).unwrap()),
            input["sha256"].as_str().unwrap(),
            "input Wasm changed during run"
        );
    }
    assert_eq!(
        hash(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),
        report["runner_sha256"].as_str().unwrap(),
        "runner changed during run"
    );
    report["inputs_reverified_after_run"] = json!(true);
    report["summary"] = json!(summary);
    report["status"] = json!("complete");
    save(output, &report);
    println!(
        "{} measured calls complete",
        report["samples"].as_array().unwrap().len()
    );
}
