//! Actual-IC growth policy comparison; every timed mutation starts from its snapshot.
#[path = "../../canister/src/api.rs"]
mod api;
mod scenarios;
use api::{InitArgs, ReadSample, Sample, State, WriteSample};
use candid::{CandidType, Deserialize, Principal, utils::ArgumentEncoder};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    cell::Cell,
    io::Write,
    path::{Path, PathBuf},
};

const BASE: u64 = 0xffff_ffff;
const STRIDE: u64 = 1 << 32;
const SIZES: [u64; 3] = [100, 10_000, 100_000];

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
            "changed input: {relative}"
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
    let bytes = pic
        .query_call(
            cid,
            Principal::anonymous(),
            method,
            candid::encode_args(args).unwrap(),
        )
        .unwrap_or_else(|e| panic!("query {method}: {e:?}"));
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
        .unwrap_or_else(|e| panic!("update {method}: {e:?}"));
    candid::decode_one(&bytes).unwrap()
}
fn unit<A: ArgumentEncoder>(pic: &PocketIc, cid: Principal, method: &str, args: A) {
    let bytes = pic
        .update_call(
            cid,
            Principal::anonymous(),
            method,
            candid::encode_args(args).unwrap(),
        )
        .unwrap_or_else(|e| panic!("update {method}: {e:?}"));
    candid::decode_args::<()>(&bytes).unwrap();
}

struct Case {
    pic: PocketIc,
    wasm: Vec<u8>,
    hint: Option<u64>,
    stable: bool,
    nonce: Cell<u64>,
}
impl Case {
    fn next_nonce(&self) -> u64 {
        let next = self.nonce.get().checked_add(1).unwrap();
        self.nonce.set(next);
        next
    }
    fn install(&self) -> Principal {
        let cid = self.pic.create_canister();
        self.pic.add_cycles(cid, 100_000_000_000_000);
        self.pic.install_canister(
            cid,
            self.wasm.clone(),
            candid::encode_args((InitArgs {
                expected_len: self.hint,
            },))
            .unwrap(),
            None,
        );
        self.module_hash(cid);
        for kind in 0..10 {
            let state = self.state(cid, kind);
            assert_eq!(state.len, 0);
            assert_eq!(state.expected_len, self.hint.unwrap_or(0));
        }
        cid
    }
    fn module_hash(&self, cid: Principal) {
        assert_eq!(
            self.pic.canister_status(cid, None).unwrap().module_hash,
            Some(Sha256::digest(&self.wasm).to_vec())
        );
    }
    fn delete(&self, cid: Principal) {
        self.pic.stop_canister(cid, None).unwrap();
        self.pic.delete_canister(cid, None).unwrap();
    }
    fn state(&self, cid: Principal, kind: u8) -> State {
        let state: State = query(&self.pic, cid, "state", (kind,));
        assert_eq!(state.actual_stable, self.stable);
        state
    }
    fn memory(&self, cid: Principal, kind: u8) -> Value {
        let status = self.pic.canister_status(cid, None).unwrap();
        json!({"state":self.state(cid,kind),
            "wasm_capacity_bytes":status.memory_metrics.wasm_memory_size.0.to_string().parse::<u64>().unwrap(),
            "stable_capacity_bytes":status.memory_metrics.stable_memory_size.0.to_string().parse::<u64>().unwrap()})
    }
    fn snapshot(&self, cid: Principal) -> Vec<u8> {
        self.pic.stop_canister(cid, None).unwrap();
        let id = self.pic.take_canister_snapshot(cid, None, None).unwrap().id;
        self.pic.start_canister(cid, None).unwrap();
        id
    }
    fn restore(&self, cid: Principal, id: &[u8]) {
        self.pic.stop_canister(cid, None).unwrap();
        self.pic
            .load_canister_snapshot(cid, None, id.to_vec())
            .unwrap();
        self.pic.start_canister(cid, None).unwrap();
    }
    fn discard_snapshot(&self, cid: Principal, id: Vec<u8>) {
        self.pic.delete_canister_snapshot(cid, None, id).unwrap();
    }
    fn check(&self, cid: Principal, kind: u8, keys: &[u64], values: &[Option<u64>]) {
        assert_eq!(keys.len(), values.len());
        for (keys, values) in keys.chunks(512).zip(values.chunks(512)) {
            assert_eq!(
                query::<Vec<Option<u64>>, _>(&self.pic, cid, "check", (kind, keys.to_vec())),
                values
            );
        }
    }
    fn sequence(&self, cid: Principal, kind: u8, start: u64, stride: u64, count: u64) {
        for chunk in (0..count).step_by(512) {
            let keys: Vec<_> = (chunk..count.min(chunk + 512))
                .map(|i| start + i * stride)
                .collect();
            self.check(
                cid,
                kind,
                &keys,
                &keys.iter().copied().map(Some).collect::<Vec<_>>(),
            );
        }
    }
    fn fill(&self, cid: Principal, kind: u8, start: u64, stride: u64, count: u64) -> Vec<Value> {
        (0..count).step_by(4096).map(|offset| {
            let chunk = (count-offset).min(4096) as u32;
            let sample: Sample = update(&self.pic,cid,"fill",(kind,start+offset*stride,stride,chunk));
            assert_eq!(sample.count,u64::from(chunk));
            json!({"start":start+offset*stride,"stride":stride,"count":chunk,"instructions":sample.instructions})
        }).collect()
    }
    fn keep(&self, cid: Principal, kind: u8) -> Value {
        let before = self.state(cid, kind);
        let stable = self.pic.get_stable_memory(cid);
        for _ in 0..64 {
            self.pic.tick();
        }
        self.pic
            .upgrade_eop_canister(
                cid,
                self.wasm.clone(),
                candid::encode_args(()).unwrap(),
                None,
            )
            .unwrap();
        self.module_hash(cid);
        assert_eq!(self.state(cid, kind), before);
        assert_eq!(self.pic.get_stable_memory(cid), stable);
        json!({"state":before,"stable_image_sha256":digest(&stable),"same_artifact":true})
    }
    fn trap<A: ArgumentEncoder>(
        &self,
        cid: Principal,
        kind: u8,
        method: &str,
        args: A,
        sentinel: &str,
    ) -> Value {
        let before = self.memory(cid, kind);
        let stable = self.pic.get_stable_memory(cid);
        let reject = self
            .pic
            .update_call(
                cid,
                Principal::anonymous(),
                method,
                candid::encode_args(args).unwrap(),
            )
            .expect_err("expected late trap");
        assert!(reject.reject_message.contains(sentinel), "{reject:?}");
        assert_eq!(self.memory(cid, kind), before);
        assert_eq!(self.pic.get_stable_memory(cid), stable);
        json!({"before":before,"stable_image_sha256":digest(&stable),"expected_reject":reject.reject_message})
    }
}

fn ordinary_timings(case: &Case, cid: Principal, entries: u64, large: bool) -> Vec<Value> {
    let snapshot = case.snapshot(cid);
    let mut samples = Vec::new();
    let operations: &[&str] = if large {
        &["lookup_hit", "lookup_miss", "put_new"]
    } else {
        &[
            "lookup_hit",
            "lookup_miss",
            "put_new",
            "overwrite",
            "clear_step1024",
        ]
    };
    for trial in 1..=3 {
        for &operation in operations {
            case.restore(cid, &snapshot);
            let before = case.memory(cid, 0);
            let mut nonce = None;
            let response = match operation {
                "lookup_hit" | "lookup_miss" => {
                    let key = if operation == "lookup_hit" {
                        entries / 2
                    } else {
                        entries
                    };
                    nonce = Some(case.next_nonce());
                    let result: ReadSample =
                        query(&case.pic, cid, "lookup", (0u8, key, nonce.unwrap()));
                    assert_eq!(result.value, if key < entries { Some(key) } else { None });
                    json!(result)
                }
                "put_new" | "overwrite" => {
                    let key = if operation == "put_new" {
                        entries
                    } else {
                        entries / 2
                    };
                    let value = if operation == "put_new" {
                        key
                    } else {
                        entries + 7
                    };
                    let result: WriteSample = update(&case.pic, cid, "put", (0u8, key, value));
                    assert_eq!(result.inserted, operation == "put_new");
                    case.check(cid, 0, &[key], &[Some(value)]);
                    assert_eq!(case.state(cid, 0).len, entries + u64::from(result.inserted));
                    json!(result)
                }
                "clear_step1024" => {
                    let keys: Vec<u64> = query(&case.pic, cid, "first_keys", (0u8, 1024u32));
                    assert_eq!(keys.len() as u64, entries.min(1024));
                    assert_eq!(
                        keys.iter()
                            .copied()
                            .collect::<std::collections::BTreeSet<_>>()
                            .len(),
                        keys.len()
                    );
                    assert!(keys.iter().all(|key| *key < entries));
                    let result: Sample = update(&case.pic, cid, "clear", (0u8, 1024u32));
                    assert_eq!(result.count, keys.len() as u64);
                    case.check(cid, 0, &keys, &vec![None; keys.len()]);
                    assert_eq!(case.state(cid, 0).len, entries - result.count);
                    json!(result)
                }
                _ => unreachable!(),
            };
            if operation.starts_with("lookup") {
                assert_eq!(case.memory(cid, 0), before);
            }
            samples.push(json!({"operation":operation,"entries":entries,"trial":trial,"instructions":response["instructions"],"response":response,"nonce":nonce,"before":before,"after":case.memory(cid,0)}));
        }
    }
    case.restore(cid, &snapshot);
    case.discard_snapshot(cid, snapshot);
    samples
}

fn ordinary(case: &Case, large: bool) -> Value {
    let cid = case.install();
    let mut previous = 0;
    let mut population = Vec::new();
    let mut checkpoints = Vec::new();
    let mut timings = Vec::new();
    let points: &[u64] = if large {
        &[0, 1, 100, 257, 4097, 10_000, 100_000, 1_000_000]
    } else {
        &[0, 1, 100, 257, 4097, 10_000, 100_000]
    };
    for &entries in points {
        population.extend(case.fill(cid, 0, previous, 1, entries - previous));
        case.sequence(cid, 0, 0, 1, entries);
        assert_eq!(case.state(cid, 0).len, entries);
        let instructions: u64 = population
            .iter()
            .map(|s| s["instructions"].as_u64().unwrap())
            .sum();
        checkpoints.push(json!({"entries":entries,"population_instructions":instructions,"memory":case.memory(cid,0)}));
        if (!large && SIZES.contains(&entries)) || (large && entries == 1_000_000) {
            timings.extend(ordinary_timings(case, cid, entries, large));
        }
        previous = entries;
    }
    let (beyond, lifecycle) = if large {
        (Value::Null, Value::Null)
    } else {
        let mut tail = Vec::new();
        for next in [100_001, 101_024] {
            let steps = case.fill(cid, 0, previous, 1, next - previous);
            case.sequence(cid, 0, previous, 1, next - previous);
            assert_eq!(case.state(cid, 0).len, next);
            tail.push(json!({"entries":next,"steps":steps,"memory":case.memory(cid,0)}));
            previous = next;
        }
        (json!(tail), scenarios::hint_lifecycle(case, cid, previous))
    };
    case.delete(cid);
    json!({"checkpoints":checkpoints,"population":population,"timings":timings,"beyond_estimate":beyond,"lifecycle":lifecycle})
}

fn main() {
    let root = PathBuf::from(std::env::var_os("RSX_REPOSITORY").unwrap())
        .canonicalize()
        .unwrap();
    let out = PathBuf::from(std::env::var_os("RSX_GROWTH_QUALIFICATION_OUT").unwrap())
        .canonicalize()
        .unwrap();
    assert!(out.starts_with(root.join("research/artifacts")));
    let args: Vec<_> = std::env::args().skip(1).collect();
    assert_eq!(args.len(), 3);
    let (stage, config, placement) = (&args[0], &args[1], &args[2]);
    assert!(["core", "large"].contains(&stage.as_str()));
    assert!(["retained", "stable"].contains(&placement.as_str()));
    let hint = match config.as_str() {
        "none" => None,
        "100k" => Some(100_000),
        "1m" => Some(1_000_000),
        _ => panic!("unknown config"),
    };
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
    let label = format!("growth-{placement}");
    let wasm = std::fs::read(out.join(format!("wasm/{label}.wasm"))).unwrap();
    let profile: Value = serde_json::from_slice(
        &std::fs::read(out.join(format!("wasm/{label}.memory.json"))).unwrap(),
    )
    .unwrap();
    assert_eq!(profile["memory64"], true);
    assert_eq!(profile["pointer_width"], 64);
    assert_eq!(profile["address_limit"], 6u64 * 1024 * 1024 * 1024);
    let case = Case {
        pic: PocketIcBuilder::new()
            .with_application_subnet()
            .with_server_binary(server)
            .build(),
        wasm,
        hint,
        stable: placement == "stable",
        nonce: Cell::new(0),
    };
    let ordinary = ordinary(&case, stage == "large");
    let (directed, interleaved) = if stage == "core" {
        (scenarios::directed(&case), scenarios::interleaved(&case))
    } else {
        (Value::Null, Value::Null)
    };
    let timing_count = ordinary["timings"].as_array().unwrap().len()
        + directed["timings"].as_array().map_or(0, Vec::len);
    assert_eq!(timing_count, if stage == "core" { 54 } else { 9 });
    verify(&root, &out.join("sources.json"));
    verify(&root, &out.join("artifacts.json"));
    let report = json!({"status":"complete","stage":stage,"config":config,"placement":placement,"expected_len_init":hint,
        "instruction_scope":"performance_counter(0) around ordinary root access and finalization; excludes endpoint selection, Candid and host readback; get_many includes per-request map dispatch",
        "stats_scope":"global Store including ten initially empty attached maps; inactive map overhead is constant within each case",
        "core_timing_count":timing_count,"interleaved_observation_count":if stage=="core" {11} else {0},
        "unique_nonce_timed_queries":case.nonce.get(),"snapshot_isolated_timings":true,
        "provenance_checked_before_execution_and_report":true,
        "retained_rollback_scope":"logical values, Store counters and capacities; not a complete Wasm-memory image",
        "provenance":{"sources":sources,"artifacts":artifacts,"pocketic_version":version.trim(),"pocketic_sha256":server_hash,
            "runner_sha256":digest(&std::fs::read(std::env::current_exe().unwrap()).unwrap())},
        "ordinary":ordinary,"directed":directed,"interleaved":interleaved});
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(out.join(format!("{stage}-{config}-{placement}.json")))
        .unwrap();
    file.write_all(&serde_json::to_vec_pretty(&report).unwrap())
        .unwrap();
    file.write_all(b"\n").unwrap();
    println!(
        "PASS {stage}/{config}/{placement}: {timing_count} isolated timings and growth checks"
    );
}
