//! Independent host oracle and restored-state instruction-profile matrix.
use candid::{CandidType, Deserialize, Principal, utils::ArgumentEncoder};
use map_insert_profile_protocol::{FILL_BATCH, Operation, Request, Sample, State, SIZE, checksum, ordinal, population};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

fn hash(bytes: &[u8]) -> String { format!("{:x}", Sha256::digest(bytes)) }
fn query<R: CandidType + for<'de> Deserialize<'de>, A: ArgumentEncoder>(pic: &PocketIc, cid: Principal, method: &str, args: A) -> R {
    let bytes = pic.query_call(cid, Principal::anonymous(), method, candid::encode_args(args).unwrap()).unwrap_or_else(|e| panic!("{method}: {e:?}"));
    candid::decode_one(&bytes).unwrap()
}
fn update<R: CandidType + for<'de> Deserialize<'de>, A: ArgumentEncoder>(pic: &PocketIc, cid: Principal, method: &str, args: A) -> R {
    let bytes = pic.update_call(cid, Principal::anonymous(), method, candid::encode_args(args).unwrap()).unwrap_or_else(|e| panic!("{method}: {e:?}"));
    candid::decode_one(&bytes).unwrap()
}
fn memory(pic: &PocketIc, cid: Principal) -> Value {
    let metrics = pic.canister_status(cid, None).unwrap().memory_metrics;
    let wasm: u64 = metrics.wasm_memory_size.0.to_string().parse().unwrap();
    let stable: u64 = metrics.stable_memory_size.0.to_string().parse().unwrap();
    let state: State = query(pic, cid, "state", ());
    json!({"wasm_capacity_bytes":wasm,"stable_capacity_bytes":stable,"state":state})
}
fn save(path: &Path, report: &Value) {
    let temp = path.with_extension("json.tmp");
    std::fs::write(&temp, serde_json::to_vec_pretty(report).unwrap()).unwrap();
    std::fs::rename(temp, path).unwrap();
}
fn unix_ms() -> u128 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() }

fn cases(sorted: &[u64]) -> Vec<(String, Request)> {
    let mut cases = vec![];
    for (name, operation) in [("empty-scope",Operation::Empty),("field-only",Operation::FieldOnly),("map-len",Operation::Len)] {
        cases.push((name.to_owned(), Request{operation,keys:vec![],warm_read:false}));
    }
    let ranks = [0,6249,24999,49999,50000,74999,93749,99999];
    for rank in ranks {
        for (name, operation, key, warm_read) in [
            ("get-hit",Operation::Get,sorted[rank],false),
            ("get-hit-read-warm",Operation::Get,sorted[rank],true),
            ("get-miss",Operation::Get,sorted[rank]+1,false),
            ("insert",Operation::Insert,sorted[rank]+1,false),
            ("insert-read-warm",Operation::Insert,sorted[rank]+1,true),
        ] {
            cases.push((format!("{name}-rank-{rank}"),Request{operation,keys:vec![key],warm_read}));
        }
    }
    for warm_read in [false,true] {
        for (name,keys) in [
            ("scattered",(0..32).map(|i| sorted[i*3125]+1).collect::<Vec<_>>()),
            ("neighbors",(0..32).map(|i| sorted[50000+i]+1).collect()),
            ("append",(0..32).map(|i| sorted[99999]+1+i).collect()),
        ] {
            cases.push((format!("insert-batch32-{name}-{}",if warm_read{"read-warm"}else{"direct"}),Request{operation:Operation::Insert,keys,warm_read}));
        }
    }
    // Enough adjacent new keys to exercise leaf-split paths; counts are observed
    // in the profile, never inferred from instruction totals.
    cases.push(("insert-batch128-append".into(),Request{operation:Operation::Insert,keys:(1..=128).map(|i| sorted[99999]+i).collect(),warm_read:false}));
    cases
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(args.len(),6,"runner ARTIFACT OUTPUT MODE PLACEMENT TRIALS");
    let artifact = PathBuf::from(&args[1]).canonicalize().unwrap();
    let output = PathBuf::from(&args[2]);
    let mode = &args[3]; let placement = &args[4]; let trials: u32 = args[5].parse().unwrap();
    assert!(["control","profile","trace"].contains(&mode.as_str()));
    assert!(["retained","stable"].contains(&placement.as_str()));
    assert!((1..=5).contains(&trials));
    assert!(!output.exists(),"refusing to overwrite evidence");
    let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().canonicalize().unwrap();
    let repo = workspace.ancestors().nth(3).unwrap();
    assert!(output.parent().unwrap().canonicalize().unwrap().starts_with(repo));
    let server = repo.join("ver1/tmp/pocketic16/pocket-ic").canonicalize().unwrap();
    let version = String::from_utf8(std::process::Command::new(&server).arg("--version").output().unwrap().stdout).unwrap();
    assert_eq!(version.trim(),"pocket-ic-server 16.0.0");
    let started = unix_ms();
    let pic = PocketIcBuilder::new().with_application_subnet().with_server_binary(server.clone()).build();
    let wasm = std::fs::read(&artifact).unwrap();
    let cid = pic.create_canister();
    pic.add_cycles(cid,100_000_000_000_000);
    pic.install_canister(cid,wasm.clone(),candid::encode_args(()).unwrap(),None);
    assert_eq!(pic.canister_status(cid,None).unwrap().module_hash,Some(Sha256::digest(&wasm).to_vec()));
    let keys = population(); let mut sorted = keys.clone(); sorted.sort_unstable();
    assert!(sorted.windows(2).all(|p|p[0]<p[1]));
    let trace_hash = hash(&keys.iter().flat_map(|k|k.to_le_bytes()).collect::<Vec<_>>());
    let empty = memory(&pic,cid);
    assert_eq!(empty["state"]["entries"],0);
    let mut report = json!({"status":"running","mode":mode,"placement":placement,"size":SIZE,"trials":trials,"started_unix_ms":started,
        "provenance":{"runner_sha256":hash(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),"wasm_sha256":hash(&wasm),"wasm_bytes":wasm.len(),"pocketic_sha256":hash(&std::fs::read(server).unwrap()),"pocketic_version":version.trim(),"population_trace_sha256":trace_hash},
        "empty_memory":empty,"samples":[]});
    save(&output,&report);
    for batch in keys.chunks(FILL_BATCH) {
        assert_eq!(update::<u64,_>(&pic,cid,"fill",(batch.to_vec(),)),batch.len() as u64);
    }
    let populated = memory(&pic,cid);
    assert_eq!(populated["state"]["entries"],SIZE);
    assert_eq!(populated["state"]["placement"].as_str().unwrap().to_lowercase(),*placement);
    for batch in keys.chunks(FILL_BATCH) {
        let values:Vec<Option<u64>> = query(&pic,cid,"verify",(batch.to_vec(),));
        assert_eq!(values,batch.iter().map(|k|Some(ordinal(*k))).collect::<Vec<_>>());
    }
    report["population_memory"] = populated.clone();
    report["baseline_verified_entries"] = json!(SIZE);
    report["populated_unix_ms"] = json!(unix_ms());
    save(&output,&report);
    println!("{mode}-{placement}: populated and verified {SIZE} entries");
    pic.stop_canister(cid,None).unwrap();
    let snapshot = pic.take_canister_snapshot(cid,None,None).unwrap();
    // Read-only diagnostics select actual full/non-full leaves, independent of
    // instruction cost; every measurement still restores the original snapshot.
    pic.start_canister(cid,None).unwrap();
    let mut selected = vec![];
    let mut split_key = None;
    let mut non_split_key = None;
    for ranks in (0..SIZE as usize).step_by(25).collect::<Vec<_>>().chunks(128) {
        let probes:Vec<u64> = ranks.iter().map(|i|sorted[*i]+1).collect();
        let shapes:Vec<(u64,u64,u64)> = query(&pic,cid,"shape",(probes.clone(),));
        for ((rank,key),shape) in ranks.iter().zip(probes).zip(shapes) {
            if shape.1==shape.2 && split_key.is_none() { split_key=Some(key);selected.push(json!({"kind":"full-leaf","rank":rank,"key":key,"shape":shape})); }
            if shape.1<shape.2 && non_split_key.is_none() { non_split_key=Some(key);selected.push(json!({"kind":"non-full-leaf","rank":rank,"key":key,"shape":shape})); }
        }
        if split_key.is_some() && non_split_key.is_some() {break;}
    }
    let split_key=split_key.expect("100k baseline must contain a full leaf; add explicit preconditioning if absent");
    let non_split_key=non_split_key.unwrap();
    report["selected_shapes"] = json!(selected);
    pic.stop_canister(cid,None).unwrap();
    let mut cases = cases(&sorted);
    for (name,key) in [("full-leaf",split_key),("non-full-leaf",non_split_key)] {
        for warm_read in [false,true] {
            cases.push((format!("insert-selected-{name}-{}",if warm_read{"read-warm"}else{"direct"}),Request{operation:Operation::Insert,keys:vec![key],warm_read}));
        }
    }
    // Detailed traces are diagnostic single-operation records. Large batches
    // remain measured in both paired builds; their event vectors can exceed the
    // SDK's reply envelope and are deliberately outside the trace matrix.
    if mode=="trace" {cases.retain(|(_,request)|request.keys.len()<=1);}
    for trial in 1..=trials {
        for (label,request) in &cases {
            pic.load_canister_snapshot(cid,None,snapshot.id.clone()).unwrap();
            pic.start_canister(cid,None).unwrap();
            let sample: Sample = update(&pic,cid,"measure",(request.clone(),));
            assert_eq!(sample.operations,request.keys.len() as u64);
            assert!(!sample.profile_overflow,"phase stack overflow");
            assert_eq!(sample.profile_unfinished_depth,0,"unfinished phase stack");
            if mode!="control" {
                let operation=sample.operation_phases.iter().find(|p|p.name=="Operation").expect("operation span");
                assert_eq!(sample.operation_phases.iter().map(|p|p.exclusive).sum::<u64>(),operation.inclusive,"operation attribution does not reconcile");
                assert!(operation.inclusive<=sample.operation,"operation timer excludes attributed work");
            }
            if mode!="control" && label.starts_with("insert-selected-full-leaf-") {
                assert!(sample.phases.iter().any(|p|p.name=="MapLeafSplit"&&p.calls>0),"selected full leaf did not split");
            }
            if mode!="control" && label.starts_with("insert-selected-non-full-leaf-") {
                assert!(!sample.phases.iter().any(|p|p.name=="MapLeafSplit"&&p.calls>0),"selected nonfull leaf split");
            }
            if let Some(trace) = &sample.trace { assert_eq!(trace.dropped,0,"backend trace overflow"); }
            let inserted = request.operation == Operation::Insert;
            let mut expected_checksum = if request.operation==Operation::Len { SIZE } else {0};
            let mut expected_hits = 0;
            for key in &request.keys {
                if request.operation==Operation::Get {
                    let present = sorted.binary_search(key).is_ok();
                    expected_hits += u64::from(present);
                    expected_checksum=checksum(expected_checksum,if present{ordinal(*key)}else{0});
                } else if inserted { assert!(sorted.binary_search(key).is_err()); expected_checksum=checksum(expected_checksum,*key); }
            }
            assert_eq!(sample.hits,expected_hits,"{label}");
            assert_eq!(sample.checksum,expected_checksum,"{label}");
            let mut sentinels:Vec<u64> = [0,1,12345,24999,49999,50000,67890,74999,99998,99999].into_iter().map(|i|sorted[i]).collect();
            for key in &request.keys {
                let at=sorted.partition_point(|saved|saved<key);
                if at>0 {sentinels.push(sorted[at-1]);}
                if at<sorted.len() {sentinels.push(sorted[at]);}
            }
            sentinels.extend(request.keys.iter().copied()); sentinels.sort_unstable();sentinels.dedup();
            let observed:Vec<Option<u64>> = query(&pic,cid,"verify",(sentinels.clone(),));
            let expected:Vec<_> = sentinels.iter().map(|key|if sorted.binary_search(key).is_ok() || inserted && request.keys.contains(key){Some(ordinal(*key))}else{None}).collect();
            assert_eq!(observed,expected,"{label}: saved values");
            let after = memory(&pic,cid);
            assert_eq!(after["state"]["entries"],SIZE+if inserted{request.keys.len() as u64}else{0},"{label}: saved length");
            report["samples"].as_array_mut().unwrap().push(json!({"trial":trial,"case":label,"request":request,"sample":sample,"memory_after":after,"verified_keys":sentinels,"verified":true}));
            pic.stop_canister(cid,None).unwrap();
        }
        save(&output,&report);
        println!("{mode}-{placement}: trial {trial} passed {} measured cases",cases.len());
    }
    pic.delete_canister_snapshot(cid,None,snapshot.id).unwrap();
    pic.delete_canister(cid,None).unwrap();
    report["status"] = json!("complete"); report["finished_unix_ms"] = json!(unix_ms());
    save(&output,&report);
}
