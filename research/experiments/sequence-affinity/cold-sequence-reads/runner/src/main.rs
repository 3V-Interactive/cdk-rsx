use candid::{CandidType, Deserialize, Principal, utils::ArgumentEncoder};
use map_bench_protocol::{
    State,
    collections::{Action, Measurement, Output, Request},
};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};
const COMPILED_SOURCE: &str = include_str!("main.rs");
const COMPILED_MANIFEST: &str = include_str!("../Cargo.toml");
const SERVER_HASH: &str = "69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792";
const SIZES: [u64; 2] = [10_000, 100_000];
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
    let bytes = if read {
        pic.query_call(cid, Principal::anonymous(), method, payload)
    } else {
        pic.update_call(cid, Principal::anonymous(), method, payload)
    };
    candid::decode_one(&bytes.unwrap_or_else(|e| panic!("{method}: {e:?}"))).unwrap()
}
fn state(pic: &PocketIc, cid: Principal) -> State {
    call(pic, cid, "state", (), true)
}
fn memory(pic: &PocketIc, cid: Principal) -> Value {
    let s = pic.canister_status(cid, None).unwrap().memory_metrics;
    let wasm: u64 = s.wasm_memory_size.0.to_string().parse().unwrap();
    let stable: u64 = s.stable_memory_size.0.to_string().parse().unwrap();
    json!({"wasm_capacity_bytes":wasm,"stable_capacity_bytes":stable,"total_capacity_bytes":wasm+stable,"state":state(pic,cid)})
}
fn save(path: &Path, value: &Value) {
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, serde_json::to_vec_pretty(value).unwrap()).unwrap();
    std::fs::rename(temporary, path).unwrap();
}
fn ranks(size: u64) -> [u64; 16] {
    match size {
        100_000 => [
            0, 15, 16, 31, 32, 127, 1023, 4095, 10000, 25000, 50000, 75000, 90000, 99000, 99968,
            99999,
        ],
        10_000 => [
            0, 15, 16, 31, 32, 127, 1000, 1023, 2500, 4095, 5000, 7500, 9000, 9900, 9968, 9999,
        ],
        _ => unreachable!(),
    }
}
fn guard_file(guards: &mut BTreeMap<String, String>, path: &Path) {
    guards.insert(
        path.to_str().unwrap().into(),
        hash(&std::fs::read(path).unwrap()),
    );
}
fn collect_source(guards: &mut BTreeMap<String, String>, dir: &Path) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect_source(guards, &path)
        } else {
            guard_file(guards, &path)
        }
    }
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(
        args.len(),
        5,
        "usage: pool-affinity-cold-read-runner ARTIFACT_ROOT EXPERIMENT_ROOT POCKET_IC_SERVER OUTPUT.json"
    );
    let root = PathBuf::from(&args[1]).canonicalize().unwrap();
    let experiment = PathBuf::from(&args[2]).canonicalize().unwrap();
    let server = PathBuf::from(&args[3]).canonicalize().unwrap();
    let output = Path::new(&args[4]);
    assert!(!output.exists(), "refusing to overwrite prior results");
    let own = experiment.join("cold-sequence-reads/runner");
    assert_eq!(
        std::fs::read_to_string(own.join("src/main.rs")).unwrap(),
        COMPILED_SOURCE,
        "source does not match compiled runner"
    );
    assert_eq!(
        std::fs::read_to_string(own.join("Cargo.toml")).unwrap(),
        COMPILED_MANIFEST,
        "manifest does not match compiled runner"
    );
    let repo = root.ancestors().nth(3).unwrap();
    let mut guards = BTreeMap::new();
    for relative in ["Cargo.toml", "Cargo.lock", "src/main.rs"] {
        guard_file(&mut guards, &own.join(relative));
    }
    guard_file(&mut guards, &repo.join("bench/protocol/Cargo.toml"));
    collect_source(&mut guards, &repo.join("bench/protocol/src"));
    let exe = std::env::current_exe().unwrap();
    guard_file(&mut guards, &exe);
    assert_eq!(hash(&std::fs::read(&server).unwrap()), SERVER_HASH);
    guard_file(&mut guards, &server);
    let version = std::process::Command::new(&server)
        .arg("--version")
        .output()
        .unwrap();
    let version = String::from_utf8(version.stdout).unwrap();
    assert_eq!(version.trim(), "pocket-ic-server 16.0.0");
    let baseline = root.join("baseline/source/bench/artifacts");
    let pilot = root.join("collections-active-pilot-inputs");
    let affinity = experiment.join("source/bench/artifacts/collections");
    let pilot_hashes: Value =
        serde_json::from_slice(&std::fs::read(pilot.join("sha256.json")).unwrap()).unwrap();
    let base_manifest = baseline.join("source-manifest.json");
    let pilot_manifest = pilot.join("source-manifest.json");
    for path in [
        &base_manifest,
        &pilot_manifest,
        &pilot.join("source-before-build.json"),
        &pilot.join("sha256.json"),
    ] {
        guard_file(&mut guards, path);
    }
    assert_eq!(
        std::fs::read(&pilot_manifest).unwrap(),
        std::fs::read(pilot.join("source-before-build.json")).unwrap(),
        "pilot source changed during Wasm build"
    );
    let affinity_manifest = experiment.join("source/bench/artifacts/source-manifest.json");
    let affinity_before = experiment.join("source-before-build.json");
    assert_eq!(
        std::fs::read(&affinity_manifest).unwrap(),
        std::fs::read(&affinity_before).unwrap(),
        "affinity source changed during build"
    );
    guard_file(&mut guards, &affinity_manifest);
    guard_file(&mut guards, &affinity_before);
    let mut artifacts = vec![];
    for (phase, dir) in [
        ("baseline", baseline.join("collections")),
        ("current-final", pilot.clone()),
        ("affinity", affinity.clone()),
    ] {
        for placement in ["retained", "stable"] {
            let filename = format!("deque-{placement}.wasm");
            let path = dir.join(&filename);
            let bytes = std::fs::read(&path).unwrap();
            let sha = hash(&bytes);
            if phase == "current-final" {
                assert_eq!(sha, pilot_hashes[&filename].as_str().unwrap());
            }
            guard_file(&mut guards, &path);
            artifacts.push((phase, placement, path, sha, bytes));
        }
    }
    let pic = PocketIcBuilder::new()
        .with_application_subnet()
        .with_server_binary(server.clone())
        .build();
    let mut report = json!({"status":"running","exploratory":true,"trials":1,"fresh_installs":12,"expected_measured_calls":192,
        "sizes":SIZES,"ranks":{"10000":ranks(10_000),"100000":ranks(100_000)},
        "methodology":{"fixture":"Existing baseline/current-final/affinity normal-root-bound Deque benchmark canisters, unchanged Wasm. Queue shares Deque FIFO engine.","setup":"Ascending u64 values 0..n, 512-element update messages. All baseline contents verified once through untimed 512-element Scan query pages; no per-index warmup. Restore identical populated snapshot before each single-index Read update.","cold":"Cold means one get(index) per freshly restored populated snapshot and no preceding measured access; does not claim cold host CPU/OS cache or forced IC page eviction.","counter":"performance_counter(0) deltas from existing endpoint. Body includes root scope; inner includes collection work and output construction. Candid/request preparation and reply outside timing; not complete IC-call instructions or latency.","verification":"Every setup row verified, exact single returned value, empty auxiliary outputs and unchanged persisted len/live allocation checked on every measured call.","source":"Exact frozen build manifests identify baseline/pilot Store code. Archived manifests, exact Wasms, protocol and compiled runner source/binary are hashed before/after run. Current live production sources may differ from those frozen artifacts and are not used to rebuild them.","statistics":"One trial per index; medians across distinct positions are exploratory distributions, not repeat-trial stability evidence. Post-call capacity is not transient memory peak."},
        "provenance":{"guards_before":guards,"runner_sha256":hash(&std::fs::read(&exe).unwrap()),"pocketic_version":version.trim(),"pocketic_sha256":SERVER_HASH,"baseline_source_manifest":serde_json::from_slice::<Value>(&std::fs::read(&base_manifest).unwrap()).unwrap(),"affinity_source_manifest":serde_json::from_slice::<Value>(&std::fs::read(&affinity_manifest).unwrap()).unwrap(),"pilot_source_manifest":serde_json::from_slice::<Value>(&std::fs::read(&pilot_manifest).unwrap()).unwrap()},
        "artifacts":[],"populations":[],"samples":[],"summary":[]});
    for (phase, placement, path, sha, wasm) in artifacts {
        let label = format!("{phase}-{placement}");
        report["artifacts"].as_array_mut().unwrap().push(json!({"phase":phase,"placement":placement,"path":path,"sha256":sha,"bytes":wasm.len(),"target":"wasm64"}));
        for size in SIZES {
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
            for start in (0..size).step_by(512) {
                let keys = (start..(start + 512).min(size)).collect();
                let sample: Measurement = call(
                    &pic,
                    cid,
                    "measure",
                    (Request::new(Action::Build, keys),),
                    false,
                );
                assert!(
                    sample.output.values.is_empty()
                        && sample.output.bytes.is_empty()
                        && sample.output.ids.is_empty()
                );
            }
            let populated = memory(&pic, cid);
            assert_eq!(populated["state"]["entries"], size);
            let prior: State = serde_json::from_value(populated["state"].clone()).unwrap();
            assert_eq!(
                prior
                    .counters
                    .iter()
                    .find(|(k, _)| k == "declared_placement_stable")
                    .unwrap()
                    .1,
                u64::from(placement == "stable")
            );
            for start in (0..size).step_by(512) {
                let count = (size - start).min(512);
                let page: Output = call(
                    &pic,
                    cid,
                    "check",
                    (Request::new(Action::Scan, vec![start, count]),),
                    true,
                );
                assert_eq!(
                    page.values,
                    (start..start + count).map(Some).collect::<Vec<_>>()
                );
                assert!(page.bytes.is_empty() && page.ids.is_empty());
            }
            report["populations"].as_array_mut().unwrap().push(json!({"label":label,"size":size,"verified_rows":size,"empty":empty,"populated":populated}));
            save(output, &report);
            pic.stop_canister(cid, None).unwrap();
            let snapshot = pic.take_canister_snapshot(cid, None, None).unwrap();
            for rank in ranks(size) {
                pic.load_canister_snapshot(cid, None, snapshot.id.clone())
                    .unwrap();
                pic.start_canister(cid, None).unwrap();
                let request = Request::new(Action::Read, vec![rank]);
                let request_candid = candid::encode_args((request.clone(),)).unwrap();
                let sample: Measurement = call(&pic, cid, "measure", (request,), false);
                assert_eq!(sample.output.values, vec![Some(rank)]);
                assert!(sample.output.bytes.is_empty() && sample.output.ids.is_empty());
                assert_eq!(sample.output.visited, 0);
                let after = memory(&pic, cid);
                let after_state: State = serde_json::from_value(after["state"].clone()).unwrap();
                assert_eq!(after_state.entries, size);
                for field in [
                    "allocated_block_bytes",
                    "allocated_blocks",
                    "live_resources",
                    "retired_resources",
                ] {
                    assert_eq!(
                        prior.counters.iter().find(|(k, _)| k == field).unwrap().1,
                        after_state
                            .counters
                            .iter()
                            .find(|(k, _)| k == field)
                            .unwrap()
                            .1
                    );
                }
                report["samples"].as_array_mut().unwrap().push(json!({"label":label,"phase":phase,"placement":placement,"size":size,"index":rank,"trial":1,"operations":1,"request_candid_sha256":hash(&request_candid),"instructions":sample.instructions,"loop_instructions":sample.loop_instructions,"output":sample.output,"memory_after":after}));
                save(output, &report);
                pic.stop_canister(cid, None).unwrap();
            }
            pic.delete_canister_snapshot(cid, None, snapshot.id)
                .unwrap();
            pic.delete_canister(cid, None).unwrap();
            println!("{label} n={size}: full setup verified, 16 isolated single reads verified");
        }
    }
    assert_eq!(report["samples"].as_array().unwrap().len(), 192);
    let mut groups: BTreeMap<(String, u64), Vec<&Value>> = BTreeMap::new();
    for row in report["samples"].as_array().unwrap() {
        groups
            .entry((
                row["label"].as_str().unwrap().into(),
                row["size"].as_u64().unwrap(),
            ))
            .or_default()
            .push(row);
    }
    let summaries:Vec<_>=groups.into_iter().map(|((label,size),rows)| {
        let mut body:Vec<_>=rows.iter().map(|r|r["instructions"].as_u64().unwrap()).collect();body.sort();
        let mut inner:Vec<_>=rows.iter().map(|r|r["loop_instructions"].as_u64().unwrap()).collect();inner.sort();
        json!({"label":label,"size":size,"positions":rows.len(),"body":{"min":body[0],"median":(body[7]+body[8]) as f64/2.,"max":body[15]},"inner":{"min":inner[0],"median":(inner[7]+inner[8]) as f64/2.,"max":inner[15]}})
    }).collect();
    let mut verified = BTreeMap::new();
    for (path, expected) in guards {
        let actual = hash(&std::fs::read(&path).unwrap());
        assert_eq!(actual, expected, "guarded input changed: {path}");
        verified.insert(path, actual);
    }
    report["provenance"]["guards_after"] = json!(verified);
    report["summary"] = json!(summaries);
    report["status"] = json!("complete");
    save(output, &report);
    println!("192 single-read calls complete; all source/artifact guards unchanged");
}
