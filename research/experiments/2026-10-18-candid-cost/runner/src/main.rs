//! Historical-artifact diagnostic. No RSX target/build support is added.
#![allow(dead_code)]
include!("frozen_helpers.rs");

#[derive(Clone, Copy, Debug)]
enum Mode {
    Plain,
    Whole,
    Phases,
}
impl Mode {
    fn name(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Whole => "whole",
            Self::Phases => "phases",
        }
    }
}
fn phase_totals(pic: &PocketIc, cid: Principal) -> [u64; 15] {
    let bytes = pic
        .query_call(
            cid,
            Principal::anonymous(),
            "candid_cost_totals",
            candid::encode_args(()).unwrap(),
        )
        .unwrap();
    let (a, b, c, d, e, f, g, h, i, j, k, l, m, n, o): (
        u64,
        u64,
        u64,
        u64,
        u64,
        u64,
        u64,
        u64,
        u64,
        u64,
        u64,
        u64,
        u64,
        u64,
        u64,
    ) = candid::decode_args(&bytes).unwrap();
    [a, b, c, d, e, f, g, h, i, j, k, l, m, n, o]
}
fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn save(path: &Path, value: &Value) {
    std::fs::write(path, serde_json::to_vec_pretty(value).unwrap()).unwrap();
}
fn one_mode(server: &Path, c: &Control, phase_dir: &Path, n: u64, mode: Mode) -> Value {
    let path = match mode {
        Mode::Plain => PathBuf::from(&c.original),
        Mode::Whole => PathBuf::from(&c.wasm),
        Mode::Phases => phase_dir.join(format!("{}.wasm", c.name)),
    };
    let wasm = std::fs::read(&path).unwrap();
    let original = std::fs::read(&c.original).unwrap();
    let receipt: Value = serde_json::from_slice(&std::fs::read(&c.receipt).unwrap()).unwrap();
    assert!(!c.memory64); // These exact historical controls all use memory32.
    assert_eq!(receipt["input_sha256"], sha(&original));
    assert_eq!(
        receipt["output_sha256"],
        sha(&std::fs::read(&c.wasm).unwrap())
    );
    let phase_receipt = if matches!(mode, Mode::Phases) {
        let r: Value = serde_json::from_slice(
            &std::fs::read(phase_dir.join(format!("{}.instructions.json", c.name))).unwrap(),
        )
        .unwrap();
        assert_eq!(r["input_sha256"], sha(&original));
        assert_eq!(r["output_sha256"], sha(&wasm));
        r
    } else {
        Value::Null
    };
    let pic = PocketIcBuilder::new()
        .with_application_subnet()
        .with_server_binary(server.to_owned())
        .build();
    assert!(!pic.auto_progress_enabled());
    let cid = pic.create_canister();
    pic.add_cycles(cid, 1_000_000_000_000_000);
    pic.install_canister(cid, wasm.clone(), candid::encode_args(()).unwrap(), None);
    assert_eq!(
        pic.canister_status(cid, None).unwrap().module_hash,
        Some(Sha256::digest(&wasm).to_vec())
    );
    let empty_memory = memory(&pic, cid);
    let population = populate(&pic, cid, n);
    let populated_memory = memory(&pic, cid);
    pic.stop_canister(cid, None).unwrap();
    let snapshot = pic.take_canister_snapshot(cid, None, None).unwrap();
    let original_model = Model::new(n);
    let mut samples = Vec::new();
    for (name, setup, actions) in cases(n)
        .into_iter()
        .filter(|(name, _, _)| name.ends_with("distributed32"))
    {
        assert!(setup.is_empty());
        assert_eq!(actions.len(), 32);
        let (keys, receipt_ids) = inspection_keys(n, &setup, &actions);
        pic.load_canister_snapshot(cid, None, snapshot.id.clone())
            .unwrap();
        pic.start_canister(cid, None).unwrap();
        let mut model = original_model.clone();
        let before = inspect(&pic, cid, &keys, &receipt_ids, &model);
        let memory_before = memory(&pic, cid);
        let observer_before = match mode {
            Mode::Plain => vec![],
            Mode::Whole => totals(&pic, cid).to_vec(),
            Mode::Phases => phase_totals(&pic, cid).to_vec(),
        };
        let before_noop = pic.cycle_balance(cid);
        update::<(), _>(&pic, cid, "benchmark_warmup", ());
        let before_cycles = pic.cycle_balance(cid);
        let mut outcomes = Vec::new();
        // No diagnostic canister calls or warmups between these 32 real updates.
        for action in &actions {
            let got = execute(&pic, cid, action);
            assert_eq!(got, model.apply(action));
            outcomes.push(got);
        }
        let after_cycles = pic.cycle_balance(cid);
        let observer_after = match mode {
            Mode::Plain => vec![],
            Mode::Whole => totals(&pic, cid).to_vec(),
            Mode::Phases => phase_totals(&pic, cid).to_vec(),
        };
        let mut phases = serde_json::Map::new();
        let whole = match mode {
            Mode::Plain => Value::Null,
            Mode::Whole => {
                assert_eq!(observer_after[1] - observer_before[1], 32);
                assert_eq!(observer_after[4] - observer_before[4], 1);
                assert_eq!(observer_after[3] - observer_before[3], observer_after[5]);
                json!(observer_after[0].checked_sub(observer_before[0]).unwrap())
            }
            Mode::Phases => {
                for (i, label) in ["whole", "input", "decode", "encode", "reply"]
                    .into_iter()
                    .enumerate()
                {
                    let sum = observer_after[3 * i]
                        .checked_sub(observer_before[3 * i])
                        .unwrap();
                    let count = observer_after[3 * i + 1]
                        .checked_sub(observer_before[3 * i + 1])
                        .unwrap();
                    assert_eq!(count, 32, "{label} count");
                    assert!(sum > 0);
                    phases.insert(label.into(),json!({"instructions":sum,"calls":count,"mean_per_call":sum as f64/count as f64,"last":observer_after[3*i+2]}));
                }
                let classified = ["input", "decode", "encode", "reply"]
                    .into_iter()
                    .map(|label| phases[label]["instructions"].as_u64().unwrap())
                    .try_fold(0u64, |sum, value| sum.checked_add(value))
                    .unwrap();
                assert!(classified <= phases["whole"]["instructions"].as_u64().unwrap());
                phases["whole"]["instructions"].clone()
            }
        };
        let after = inspect(&pic, cid, &keys, &receipt_ids, &model);
        let memory_after = memory(&pic, cid);
        if name.starts_with("preview") {
            assert_eq!(before, after);
        }
        samples.push(json!({"case":name,"trial":1,"operations":actions.len(),"actions":actions,"outcomes":outcomes,"inspection_before":before,"inspection_after":after,"memory_before":memory_before,"memory_after":memory_after,"observer_before":observer_before,"observer_after":observer_after,"whole_instructions":whole,"phases":phases,"total_cycles":before_cycles.checked_sub(after_cycles).filter(|v| *v>0).unwrap().to_string(),"noop_cycles":before_noop.checked_sub(before_cycles).filter(|v| *v>0).unwrap().to_string()}));
        pic.stop_canister(cid, None).unwrap();
    }
    assert_eq!(samples.len(), 3);
    pic.delete_canister_snapshot(cid, None, snapshot.id)
        .unwrap();
    pic.delete_canister(cid, None).unwrap();
    json!({"control":c.name,"mode":mode.name(),"size":n,"population_counts":[n,n,app::receipt_count(n)],"wasm_path":path,"wasm_sha256":sha(&wasm),"wasm_bytes":wasm.len(),"phase_receipt":phase_receipt,"empty_memory":empty_memory,"populated_memory":populated_memory,"population":population,"samples":samples})
}
fn main() {
    let args: Vec<_> = std::env::args_os().collect();
    assert_eq!(
        args.len(),
        4,
        "original archive, phase artifact directory, output directory"
    );
    let old = PathBuf::from(&args[1]);
    let phases = PathBuf::from(&args[2]);
    let out = PathBuf::from(&args[3]);
    std::fs::create_dir_all(&out).unwrap();
    assert!(!out.join("results.json").exists());
    let server = PathBuf::from(std::env::var_os("POCKET_IC_BIN").unwrap());
    let version = std::process::Command::new(&server)
        .arg("--version")
        .output()
        .unwrap();
    assert!(version.status.success());
    assert_eq!(
        String::from_utf8(version.stdout).unwrap().trim(),
        "pocket-ic-server 16.0.0"
    );
    let controls: Vec<Control> =
        serde_json::from_slice(&std::fs::read(old.join("controls.json")).unwrap()).unwrap();
    assert_eq!(controls.len(), 4);
    let n = 100000;
    let queue = Arc::new(Mutex::new(VecDeque::from(controls)));
    let mut workers = Vec::new();
    for _ in 0..4 {
        let (queue, server, phases, out) =
            (queue.clone(), server.clone(), phases.clone(), out.clone());
        workers.push(std::thread::spawn(move||{
            let mut results=Vec::new();
            loop {
                let Some(c)=queue.lock().unwrap().pop_front() else {break};
                let mut modes=Vec::new();
                for mode in [Mode::Plain,Mode::Whole,Mode::Phases] {
                    let result=one_mode(&server,&c,&phases,n,mode);
                    save(&out.join(format!("{}-{}.json",c.name,mode.name())),&result);
                    eprintln!("passed {} {}",c.name,mode.name());modes.push(result);
                }
                for mode in &modes[1..] {
                    for field in ["empty_memory","populated_memory"] {assert_eq!(modes[0][field],mode[field],"mode changed {field}");}
                    for (a,b) in modes[0]["samples"].as_array().unwrap().iter().zip(mode["samples"].as_array().unwrap()) {
                        for field in ["case","operations","actions","outcomes","inspection_before","inspection_after","memory_before","memory_after"] { assert_eq!(a[field],b[field],"mode changed {field}"); }
                    }
                }
                results.push(json!({"control":c.name,"plain_whole_phase_outcome_and_memory_identity":true,"modes":modes}));
            }
            results
        }));
    }
    let mut cohorts = Vec::new();
    for worker in workers {
        cohorts.extend(worker.join().unwrap());
    }
    cohorts.sort_by_key(|c| c["control"].as_str().unwrap().to_owned());
    save(
        &out.join("results.json"),
        &json!({"status":"passed","size":n,"trials":1,"cohorts":cohorts,"original_sdk_fixture_revision":"2f1a09e","pocketic_version":"16.0.0","pocketic_sha256":sha(&std::fs::read(server).unwrap()),"runner_sha256":sha(&std::fs::read(std::env::current_exe().unwrap()).unwrap())}),
    );
}
