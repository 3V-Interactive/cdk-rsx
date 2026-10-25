//! Diagnostic attribution on copied current fixtures; not a production benchmark.
mod api_cases;

use candid::{CandidType, Deserialize, Principal, utils::ArgumentEncoder};
use map_bench_protocol::{State, api, collections as population, ordinal, shuffled};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Clone)]
struct Args {
    artifacts: PathBuf,
    out: PathBuf,
    server: PathBuf,
    trials: u64,
    cohort: Option<String>,
}
fn args() -> Args {
    let mut arguments = std::env::args().skip(1);
    let mut result = Args {
        artifacts: PathBuf::new(),
        out: PathBuf::new(),
        server: PathBuf::new(),
        trials: 3,
        cohort: None,
    };
    while let Some(name) = arguments.next() {
        let value = arguments
            .next()
            .unwrap_or_else(|| panic!("missing value for {name}"));
        match name.as_str() {
            "--artifacts" => result.artifacts = value.into(),
            "--out" => result.out = value.into(),
            "--server" => result.server = value.into(),
            "--trials" => result.trials = value.parse().expect("invalid trials"),
            "--cohort" => result.cohort = Some(value),
            _ => panic!("unknown argument {name}"),
        }
    }
    assert!(
        !result.artifacts.as_os_str().is_empty(),
        "--artifacts required"
    );
    assert!(!result.out.as_os_str().is_empty(), "--out required");
    assert!(!result.server.as_os_str().is_empty(), "--server required");
    assert!(result.trials > 0);
    result
}
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn call_bytes<A: ArgumentEncoder>(
    pic: &PocketIc,
    cid: Principal,
    method: &str,
    args: A,
    query: bool,
) -> Vec<u8> {
    let encoded = candid::encode_args(args).unwrap();
    let result = if query {
        pic.query_call(cid, Principal::anonymous(), method, encoded)
    } else {
        pic.update_call(cid, Principal::anonymous(), method, encoded)
    };
    result.unwrap_or_else(|e| panic!("{method}: {e:?}"))
}
fn call<R: CandidType + for<'de> Deserialize<'de>, A: ArgumentEncoder>(
    pic: &PocketIc,
    cid: Principal,
    method: &str,
    args: A,
    query: bool,
) -> R {
    let reply = call_bytes(pic, cid, method, args, query);
    candid::decode_one(&reply).unwrap_or_else(|e| panic!("decode {method}: {e}"))
}
fn profile_call(
    pic: &PocketIc,
    cid: Principal,
    request: api::Request,
    read: bool,
    trace: bool,
) -> (api::Measurement, String) {
    let reply = call_bytes(pic, cid, "profile_measure", (request, read, trace), false);
    // The SDK flattens a Rust tuple return into multiple Candid return arguments.
    candid::decode_args(&reply).expect("decode profile_measure tuple return")
}
fn memory(pic: &PocketIc, cid: Principal) -> Value {
    let metrics = pic.canister_status(cid, None).unwrap().memory_metrics;
    let wasm: u64 = metrics.wasm_memory_size.0.to_string().parse().unwrap();
    let stable: u64 = metrics.stable_memory_size.0.to_string().parse().unwrap();
    let state: State = call(pic, cid, "state", (), true);
    json!({"wasm_capacity_bytes":wasm,"stable_capacity_bytes":stable,"state":state})
}
fn save(path: &Path, report: &Value) {
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, serde_json::to_vec(report).unwrap()).unwrap();
    std::fs::rename(temporary, path).unwrap();
}
fn verify_node_ids(pic: &PocketIc, cid: Principal, output: &api::Output) {
    if output.ids.is_empty() {
        return;
    }
    let mut request = api::Request::new("get");
    request.ids = output.ids.clone();
    let actual: api::Output = call(pic, cid, "api_check", (request,), true);
    assert_eq!(
        actual.values, output.values,
        "returned IDs must address returned values"
    );
    assert_eq!(
        actual.checksum,
        output
            .values
            .iter()
            .fold(0, |sum, value| api::checksum_step(
                sum,
                value.unwrap_or(u64::MAX)
            ))
    );
}
fn populate(pic: &PocketIc, cid: Principal, kind: &str, size: u64) -> Vec<Vec<u8>> {
    let mut ids = vec![];
    let construction: Vec<_> = if kind == "rtree" {
        shuffled(size).into_iter().map(ordinal).collect()
    } else {
        (0..size).collect()
    };
    for keys in construction.chunks(512) {
        let request = population::Request::new(population::Action::Build, keys.to_vec());
        let measured: population::Measurement = call(pic, cid, "measure", (request,), false);
        ids.extend(measured.output.ids);
    }
    assert_eq!(
        ids.len(),
        if kind == "node-store" {
            size as usize
        } else {
            0
        }
    );
    for start in (0..size).step_by(512) {
        let keys: Vec<_> = (start..size.min(start + 512)).collect();
        let mut request = population::Request::new(population::Action::Read, keys.clone());
        if kind == "node-store" {
            request.ids = keys.iter().map(|&i| ids[i as usize].clone()).collect();
        }
        let output: population::Output = call(pic, cid, "check", (request,), true);
        assert_eq!(
            output.values,
            keys.iter().copied().map(Some).collect::<Vec<_>>(),
            "{kind} baseline population"
        );
    }
    let state: State = call(pic, cid, "state", (), true);
    assert_eq!(state.entries, size);
    ids
}
fn validate_profile(profile: &Value, enabled: bool, trace: bool, measurement: &api::Measurement) {
    assert_eq!(
        profile["overflow"].as_bool(),
        Some(false),
        "profile stack overflow"
    );
    assert_eq!(
        profile["unfinished_depth"].as_u64(),
        Some(0),
        "unfinished spans"
    );
    assert_eq!(
        profile["trace"]["dropped"].as_u64(),
        Some(0),
        "trace overflow"
    );
    assert!(profile["buffer_bytes"].as_u64().unwrap() > 0);
    assert!(profile["trace"]["buffer_bytes"].as_u64().unwrap() > 0);
    for name in ["phases", "operation_phases"] {
        let mut names = std::collections::BTreeSet::new();
        for phase in profile[name].as_array().expect("phase ledger") {
            assert!(
                names.insert(phase["name"].as_str().unwrap()),
                "duplicate phase name"
            );
            assert!(phase["exclusive"].as_u64().unwrap() <= phase["inclusive"].as_u64().unwrap());
        }
    }
    let events = profile["trace"]["events"].as_array().expect("trace events");
    if enabled && trace {
        assert!(
            !events.is_empty(),
            "requested memory trace must have events"
        );
    } else {
        assert!(events.is_empty(), "trace disabled");
    }
    let operation = profile["operation_phases"]
        .as_array()
        .expect("operation phases");
    if enabled {
        let root = operation
            .iter()
            .find(|p| p["name"] == "Operation")
            .expect("Operation root");
        assert_eq!(root["calls"].as_u64(), Some(1));
        assert!(root["inclusive"].as_u64().unwrap() <= measurement.loop_instructions);
        let total: u64 = operation
            .iter()
            .map(|p| p["exclusive"].as_u64().unwrap())
            .sum();
        assert_eq!(
            total,
            root["inclusive"].as_u64().unwrap(),
            "exclusive attribution must reconcile"
        );
        assert!(profile["spans"].as_u64().unwrap() > 0);
        let phases = profile["phases"].as_array().expect("body phases");
        let body = phases
            .iter()
            .find(|p| p["name"] == "EndpointBody")
            .expect("EndpointBody root");
        assert_eq!(body["calls"].as_u64(), Some(1));
        assert!(body["inclusive"].as_u64().unwrap() <= measurement.instructions);
        assert_eq!(
            phases
                .iter()
                .map(|p| p["exclusive"].as_u64().unwrap())
                .sum::<u64>(),
            body["inclusive"].as_u64().unwrap(),
            "body attribution must reconcile"
        );
    } else {
        assert!(operation.is_empty());
        assert!(profile["phases"].as_array().unwrap().is_empty());
        assert_eq!(profile["spans"].as_u64(), Some(0));
        assert!(profile["trace"]["events"].as_array().unwrap().is_empty());
    }
}
fn run_cohort(args: &Args, kind: &str, placement: &str, sender: std::sync::mpsc::Sender<Value>) {
    let pic = PocketIcBuilder::new()
        .with_application_subnet()
        .with_server_binary(args.server.clone())
        .build();
    for artifact_mode in ["control", "profile"] {
        let implementation = format!("{kind}-{placement}-{artifact_mode}");
        let artifact = args.artifacts.join(format!("{implementation}.wasm"));
        let wasm =
            std::fs::read(&artifact).unwrap_or_else(|e| panic!("{}: {e}", artifact.display()));
        sender
            .send(json!({"record":"artifact","implementation":implementation,
            "path":artifact,"sha256":hash(&wasm),"bytes":wasm.len()}))
            .unwrap();
        for size in [100_000u64] {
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
            let counters = empty["state"]["counters"].as_array().unwrap();
            let actual = counters
                .iter()
                .find(|p| p[0] == "declared_placement_stable")
                .unwrap();
            assert_eq!(actual[1].as_u64(), Some(u64::from(placement == "stable")));
            let ids = populate(&pic, cid, kind, size);
            let baseline = memory(&pic, cid);
            sender
                .send(
                    json!({"record":"population","implementation":implementation,"size":size,
                "empty_memory":empty,"memory":baseline,"verified_rows":size,
                "ids_count":ids.len(),"ids_sha256":hash(&serde_json::to_vec(&ids).unwrap())}),
                )
                .unwrap();
            let selected: &[&str] = match kind {
                "rtree" => &[
                    "search-point-hit",
                    "search-pages-result-256",
                    "search-page-node-budget",
                ],
                "node-store" => &["insert-single", "remove-batch", "remove-single"],
                "deque" => &["get_hit_batch32"],
                _ => unreachable!(),
            };
            let cases: Vec<_> = api_cases::cases(kind, size, &ids)
                .into_iter()
                .filter(|case| selected.contains(&case.name))
                .collect();
            assert_eq!(cases.len(), selected.len());
            pic.stop_canister(cid, None).unwrap();
            let snapshot = pic.take_canister_snapshot(cid, None, None).unwrap();
            for trial in 1..=args.trials {
                for case in &cases {
                    assert_eq!(case.steps.len(), 1);
                    assert!(case.prepare.is_empty() && case.finalize.is_empty());
                    let modes: &[&str] = if artifact_mode == "profile" {
                        &["profile"]
                    } else {
                        &["ordinary", "control"]
                    };
                    let trace = !matches!(case.name, "search-pages-result-256" | "remove-batch");
                    for &mode in modes {
                        pic.load_canister_snapshot(cid, None, snapshot.id.clone())
                            .unwrap();
                        pic.start_canister(cid, None).unwrap();
                        let before = memory(&pic, cid);
                        let step = &case.steps[0];
                        let (measured, profile) = if mode == "ordinary" {
                            let measured: api::Measurement = call(
                                &pic,
                                cid,
                                "api_measure",
                                (step.request.clone(), case.read),
                                false,
                            );
                            (measured, Value::Null)
                        } else {
                            let (measured, text) =
                                profile_call(&pic, cid, step.request.clone(), case.read, trace);
                            let profile: Value = serde_json::from_str(&text).expect("profile JSON");
                            validate_profile(&profile, mode == "profile", trace, &measured);
                            (measured, profile)
                        };
                        let context =
                            format!("{implementation}/{size}/{}/{mode}/{trial}", case.name);
                        step.expected.check(&measured.output, &context);
                        assert!(
                            measured.instructions > 0
                                && measured.loop_instructions > 0
                                && measured.instructions >= measured.loop_instructions,
                            "invalid counters"
                        );
                        let after = memory(&pic, cid);
                        assert_eq!(
                            after["state"]["entries"].as_u64(),
                            Some(case.expected_len),
                            "{context}"
                        );
                        if kind == "node-store" {
                            verify_node_ids(&pic, cid, &measured.output);
                        }
                        for check in &case.checks {
                            let output: api::Output =
                                call(&pic, cid, "api_check", (check.request.clone(),), true);
                            check.expected.check(&output, &context);
                            if kind == "node-store" {
                                verify_node_ids(&pic, cid, &output);
                            }
                        }
                        // Batch removal includes both ends. Skip exact removed identities;
                        // check the remaining sentinels through the ordinary read endpoint
                        // because RTree's public API has no get-by-index operation.
                        let sentinels: Vec<_> =
                            [0, size / 4, size / 2, 3 * size / 4, size - 1, 1, size - 2]
                                .into_iter()
                                .filter(|&index| {
                                    kind != "node-store"
                                        || step.request.operation != "remove"
                                        || !step.request.ids.contains(&ids[index as usize])
                                })
                                .take(3)
                                .collect();
                        assert_eq!(sentinels.len(), 3);
                        let mut request =
                            population::Request::new(population::Action::Read, sentinels.clone());
                        if kind == "node-store" {
                            request.ids =
                                sentinels.iter().map(|&i| ids[i as usize].clone()).collect();
                        }
                        let output: population::Output = call(&pic, cid, "check", (request,), true);
                        assert_eq!(
                            output.values,
                            sentinels.into_iter().map(Some).collect::<Vec<_>>(),
                            "sentinels: {context}"
                        );
                        println!(
                            "{context}: {} body / {} operation instructions, verified",
                            measured.instructions, measured.loop_instructions
                        );
                        sender.send(json!({"record":"sample","implementation":implementation,
                            "kind":kind,"placement":placement,"artifact_mode":artifact_mode,"mode":mode,
                            "size":size,"trial":trial,"case":case.name,"read":case.read,
                            "operations":case.operations,"unit":case.unit,"methods":case.methods,
                            "request":step.request,"trace_requested":trace,"trace_enabled":mode == "profile" && trace,"measurement":measured,"profile":profile,
                            "memory_before":before,"memory_after":after,"verified":true})).unwrap();
                        pic.stop_canister(cid, None).unwrap();
                    }
                }
            }
            pic.delete_canister_snapshot(cid, None, snapshot.id)
                .unwrap();
            pic.delete_canister(cid, None).unwrap();
        }
    }
}
fn main() {
    let args = args();
    assert!(
        !args.out.exists() && !args.out.with_extension("jsonl").exists(),
        "refuse overwriting evidence"
    );
    std::fs::create_dir_all(args.out.parent().unwrap()).unwrap();
    let version = std::process::Command::new(&args.server)
        .arg("--version")
        .output()
        .unwrap();
    assert!(version.status.success());
    let version = String::from_utf8(version.stdout).unwrap();
    assert_eq!(version.trim(), "pocket-ic-server 16.0.0");
    let cohorts: Vec<_> = [
        ("rtree", "retained"),
        ("rtree", "stable"),
        ("node-store", "retained"),
        ("node-store", "stable"),
        ("deque", "stable"),
    ]
    .into_iter()
    .filter(|(kind, placement)| {
        args.cohort
            .as_ref()
            .is_none_or(|name| *name == format!("{kind}-{placement}"))
    })
    .collect();
    assert!(!cohorts.is_empty(), "unknown cohort");
    let expected_samples: usize = cohorts
        .iter()
        .map(|(kind, _)| if *kind == "deque" { 3 } else { 9 })
        .sum::<usize>()
        * args.trials as usize;
    let mut report = json!({"schema_version":1,"status":"running","baseline":"d8635bf",
        "purpose":"Isolated current RTree/NodeStore/Deque attribution; gross instrumented costs, not production performance.",
        "metric":"performance_counter(0) body and inner intervals. Read workloads are updates with immutable scope. Paired instrumentation prewarms identical fixed profile/trace buffers before timed body. Ordinary controls omit diagnostic preparation. Candid, population, snapshot operations, verification and JSON rendering excluded.",
        "interpretation":"Exclusive operation ledger reconciles to Operation inclusive. Instrumentation perturbs inlining, layout and first-access charges; control/profile differences quantify whole-operation perturbation, not a per-span correction. Stable/retained trace events are observed accesses, not independently attributable IC charged pages.",
        "snapshot":"One fully verified population per artifact/size; restore identical snapshot before every measured call and trial. Three trials are deterministic repetitions, not independent host cold-cache samples.",
        "trials":args.trials,"workers":cohorts.len(),"expected_samples":expected_samples,
        "trace_policy":"Disabled only for the full RTree scan and NodeStore32 removal; enabled for all other diagnostic operations. All phase spans remain active in profiled artifacts. Fixed buffers prewarmed in all diagnostic calls.",
        "provenance":{"runner_sha256":hash(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),
            "pocketic_version":version.trim(),"pocketic_sha256":hash(&std::fs::read(&args.server).unwrap())},
        "artifacts":[],"populations":[],"samples":[]});
    save(&args.out, &report);
    let mut journal = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(args.out.with_extension("jsonl"))
        .unwrap();
    let (sender, receiver) = std::sync::mpsc::channel();
    let mut workers = vec![];
    for (kind, placement) in cohorts {
        let args = args.clone();
        let sender = sender.clone();
        workers.push(std::thread::spawn(move || {
            run_cohort(&args, kind, placement, sender)
        }));
    }
    drop(sender);
    for record in receiver {
        serde_json::to_writer(&mut journal, &record).unwrap();
        journal.write_all(b"\n").unwrap();
        journal.flush().unwrap();
        let destination = match record["record"].as_str().unwrap() {
            "artifact" => "artifacts",
            "population" => "populations",
            "sample" => "samples",
            _ => unreachable!(),
        };
        report[destination].as_array_mut().unwrap().push(record);
    }
    let succeeded = workers
        .into_iter()
        .map(|worker| worker.join().is_ok())
        .fold(true, |ok, next| ok && next);
    if !succeeded {
        report["status"] = json!("failed");
        save(&args.out, &report);
        panic!("one or more cohorts failed; journal preserved");
    }
    assert_eq!(
        report["samples"].as_array().unwrap().len(),
        expected_samples
    );
    report["status"] = json!("complete");
    save(&args.out, &report);
    std::fs::remove_file(args.out.with_extension("jsonl")).unwrap();
    println!(
        "complete: {expected_samples} samples -> {}",
        args.out.display()
    );
}
