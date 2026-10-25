//! Supplemental prefix probe using archived API Wasms, without canister changes.
//! Usage: sequences-prefix WASM KIND PLACEMENT OUTPUT.json
use candid::{CandidType, Deserialize, Principal, utils::ArgumentEncoder};
use map_bench_protocol::{State, api, collections as old};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

const SIZE: u64 = 100_000;
const TRIALS: u64 = 3;
const CASES: [(&str, u64, u64); 4] = [
    ("prefix1_first", 0, 1),
    ("prefix1_middle", 50_000, 1),
    ("prefix1_last", 99_999, 1),
    ("prefix32_cross_chunk", 50_031, 32),
];

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn query<R: CandidType + for<'de> Deserialize<'de>, A: ArgumentEncoder>(
    pic: &PocketIc, cid: Principal, method: &str, args: A,
) -> R {
    let reply = pic.query_call(cid, Principal::anonymous(), method,
        candid::encode_args(args).unwrap()).unwrap_or_else(|e| panic!("query {method}: {e:?}"));
    candid::decode_one(&reply).unwrap()
}
fn update<R: CandidType + for<'de> Deserialize<'de>, A: ArgumentEncoder>(
    pic: &PocketIc, cid: Principal, method: &str, args: A,
) -> R {
    let reply = pic.update_call(cid, Principal::anonymous(), method,
        candid::encode_args(args).unwrap()).unwrap_or_else(|e| panic!("update {method}: {e:?}"));
    candid::decode_one(&reply).unwrap()
}
fn memory(pic: &PocketIc, cid: Principal) -> Value {
    let metrics = pic.canister_status(cid, None).unwrap().memory_metrics;
    let wasm: u64 = metrics.wasm_memory_size.0.to_string().parse().unwrap();
    let stable: u64 = metrics.stable_memory_size.0.to_string().parse().unwrap();
    let state: State = query(pic, cid, "state", ());
    json!({"wasm_capacity_bytes":wasm,"stable_capacity_bytes":stable,
        "total_capacity_bytes":wasm+stable,"state":state})
}
fn save(path: &Path, report: &Value) {
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, serde_json::to_vec_pretty(report).unwrap()).unwrap();
    std::fs::rename(temporary, path).unwrap();
}
fn request(offset: u64, limit: u64) -> api::Request {
    let mut request = api::Request::new("iter_from");
    request.offset = offset;
    request.limit = limit;
    request
}
fn expected(offset: u64, limit: u64) -> api::Output {
    let mut output = api::Output::default();
    for value in offset..SIZE.min(offset + limit) {
        output.visited += 1;
        output.checksum = output.checksum.wrapping_mul(1_099_511_628_211) ^ value;
    }
    output
}
fn run() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    assert_eq!(args.len(), 4, "WASM KIND PLACEMENT OUTPUT.json");
    let artifact = PathBuf::from(&args[0]).canonicalize().unwrap();
    let kind = args[1].to_str().unwrap();
    let placement = args[2].to_str().unwrap();
    let output = PathBuf::from(&args[3]);
    assert!(["deque", "append-log", "history-ring"].contains(&kind));
    assert!(["retained", "stable"].contains(&placement));
    assert!(!output.exists(), "refuse overwriting evidence");
    let repository = PathBuf::from(std::env::var_os("PREFIX_REPOSITORY").unwrap())
        .canonicalize().unwrap();
    assert!(artifact.starts_with(repository.join("bench/results")));
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    assert!(output.parent().unwrap().canonicalize().unwrap().starts_with(&repository));
    let server = repository.join("ver1/tmp/pocketic16/pocket-ic");
    let version = std::process::Command::new(&server).arg("--version").output().unwrap();
    assert!(version.status.success());
    let version = String::from_utf8(version.stdout).unwrap();
    assert_eq!(version.trim(), "pocket-ic-server 16.0.0");
    let wasm = std::fs::read(&artifact).unwrap();
    let wasm_hash = hash(&wasm);
    let mut report = json!({"schema_version":1,"status":"running","kind":kind,
        "placement":placement,"size":SIZE,"trials":TRIALS,
        "artifact":{"path":artifact,"sha256":wasm_hash,"bytes":wasm.len()},
        "host_binary_sha256":hash(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),
        "pocketic":{"version":version.trim(),"sha256":hash(&std::fs::read(&server).unwrap())},
        "fixture":{"population":"ascending values 0..99999 via ordinary measure Build, 512 items per update",
            "population_messages_per_trial":196,"verification":"all100000 values via ordinary check Read,512 per query",
            "trial":"fresh canister and population; populated snapshot restored before every measured request",
            "read_endpoint":"api_measure(request,true), an update using immutable root::read",
            "warmups":0,"cross_chunk":"physical slot=(ordinal+16)%32; ordinal50031 starts at slot31"},
        "metric":"Body includes root scope; inner includes module field access, iterator and checksum sink. Candid transport, setup, snapshots, verification and memory queries excluded.",
        "memory_metric":"Committed before/after capacity and Store counters, not allocation traffic or intra-call peak.",
        "population":[],"samples":[]});
    save(&output, &report);
    let pic = PocketIcBuilder::new().with_application_subnet().with_server_binary(server).build();
    for trial in 1..=TRIALS {
        let cid = pic.create_canister();
        pic.add_cycles(cid, 100_000_000_000_000);
        pic.install_canister(cid, wasm.clone(), candid::encode_args((SIZE,)).unwrap(), None);
        assert_eq!(pic.canister_status(cid, None).unwrap().module_hash, Some(Sha256::digest(&wasm).to_vec()));
        let empty = memory(&pic, cid);
        assert_eq!(empty["state"]["entries"], json!(0));
        let declared = empty["state"]["counters"].as_array().unwrap().iter()
            .find(|p| p[0] == "declared_placement_stable").unwrap();
        assert_eq!(declared[1], json!(u64::from(placement == "stable")));
        for start in (0..SIZE).step_by(512) {
            let keys: Vec<_> = (start..SIZE.min(start + 512)).collect();
            let built: old::Measurement = update(&pic, cid, "measure",
                (old::Request::new(old::Action::Build, keys),));
            assert!(built.instructions > 0 && built.loop_instructions <= built.instructions);
        }
        for start in (0..SIZE).step_by(512) {
            let keys: Vec<_> = (start..SIZE.min(start + 512)).collect();
            let checked: old::Output = query(&pic, cid, "check",
                (old::Request::new(old::Action::Read, keys.clone()),));
            assert_eq!(checked.values, keys.into_iter().map(Some).collect::<Vec<_>>());
        }
        let populated = memory(&pic, cid);
        assert_eq!(populated["state"]["entries"], json!(SIZE));
        report["population"].as_array_mut().unwrap().push(json!({"trial":trial,
            "empty":empty,"populated":populated,"verified_values":SIZE}));
        pic.stop_canister(cid, None).unwrap();
        let snapshot = pic.take_canister_snapshot(cid, None, None).unwrap();
        for (name, offset, limit) in CASES {
            pic.load_canister_snapshot(cid, None, snapshot.id.clone()).unwrap();
            pic.start_canister(cid, None).unwrap();
            let before = memory(&pic, cid);
            let req = request(offset, limit);
            let oracle = expected(offset, limit);
            let measured: api::Measurement = update(&pic, cid, "api_measure", (req.clone(), true));
            assert_eq!(measured.output, oracle, "{kind}/{placement}/{trial}/{name}");
            assert!(measured.instructions > 0 && measured.loop_instructions > 0
                && measured.loop_instructions <= measured.instructions);
            let after = memory(&pic, cid);
            assert_eq!(after["state"]["entries"], json!(SIZE));
            let checked: api::Output = query(&pic, cid, "api_check", (req.clone(),));
            assert_eq!(checked, oracle);
            let keys: Vec<_> = (offset..SIZE.min(offset + limit)).collect();
            let values: old::Output = query(&pic, cid, "check",
                (old::Request::new(old::Action::Read, keys.clone()),));
            assert_eq!(values.values, keys.into_iter().map(Some).collect::<Vec<_>>());
            report["samples"].as_array_mut().unwrap().push(json!({"trial":trial,"case":name,
                "request":req,"instructions":measured.instructions,"loop_instructions":measured.loop_instructions,
                "output":measured.output,"expected":oracle,"checked_values":values.values,
                "memory_before":before,"memory_after":after,"verified":true}));
            save(&output, &report);
            pic.stop_canister(cid, None).unwrap();
        }
        pic.delete_canister_snapshot(cid, None, snapshot.id).unwrap();
        pic.delete_canister(cid, None).unwrap();
        eprintln!("PASS {kind}-{placement} trial {trial}");
    }
    assert_eq!(hash(&std::fs::read(&artifact).unwrap()), wasm_hash);
    assert_eq!(report["samples"].as_array().unwrap().len(), 12);
    report["status"] = json!("passed");
    save(&output, &report);
}
fn main() {
    if std::panic::catch_unwind(run).is_err() {
        eprintln!("sequence prefix probe failed; partial evidence retained");
        std::process::exit(1);
    }
}
