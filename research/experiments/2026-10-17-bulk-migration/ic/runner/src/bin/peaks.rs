use candid::{Principal, encode_args};
use ic_management_canister_types::{CanisterInstallMode, InstallCodeArgs, UpgradeFlags, WasmMemoryPersistence};
use pocket_ic::{CanisterStatusResult, PocketIc, PocketIcBuilder, common::rest::{IcpConfig, IcpConfigFlag, RawEffectivePrincipal}, query_candid, update_candid};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{path::{Path, PathBuf}, process::{Child, Command}, time::{Duration, Instant}};
use bulk_migration_ic_probe::{Info, Verified};

struct Server(Child);
impl Drop for Server { fn drop(&mut self) { let _ = self.0.kill(); let _ = self.0.wait(); } }
fn hash(bytes: &[u8]) -> String { format!("{:x}", Sha256::digest(bytes)) }
fn info(p: &PocketIc, c: Principal) -> Info { let (v,): (Info,) = query_candid(p,c,"info",()).unwrap(); v }
fn stats(p: &PocketIc, c: Principal) -> Vec<u64> { let (v,): (Vec<u64>,) = query_candid(p,c,"stats",()).unwrap(); v }
fn status_metrics(s: &CanisterStatusResult) -> Value {
    json!({"version":s.version,"module_hash":s.module_hash.as_ref().map(|h|h.iter().map(|b|format!("{b:02x}")).collect::<String>()),
        "memory_size":s.memory_size.to_string(),"wasm_memory_size":s.memory_metrics.wasm_memory_size.to_string(),
        "stable_memory_size":s.memory_metrics.stable_memory_size.to_string(),"wasm_binary_size":s.memory_metrics.wasm_binary_size.to_string(),
        "cycles":s.cycles.to_string(),"reserved_cycles":s.reserved_cycles.to_string()})
}
fn seed(p: &PocketIc, c: Principal, kind: u8, n: u64) {
    for start in (0..n).step_by(256) {
        let count = (n-start).min(256);
        let (): () = update_candid(p,c,"seed",(kind,start,count)).unwrap();
        if start % 8192 == 0 { eprintln!("seed kind={kind} {start}/{n}"); }
    }
}
fn verify(p: &PocketIc, c: Principal, kind: u8, n: u64) -> Value {
    let mut totals = Verified { entries: 0, payload_bytes: 0, value_sum: 0, byte_sum: 0 };
    for start in (0..n).step_by(256) {
        let (v,): (Verified,) = query_candid(p,c,"verify",(kind,start,(n-start).min(256))).unwrap();
        totals.entries += v.entries; totals.payload_bytes += v.payload_bytes;
        totals.value_sum += v.value_sum; totals.byte_sum += v.byte_sum;
    }
    assert_eq!(totals.entries,n);
    assert_eq!(totals.value_sum, if kind == 0 { n*(n.saturating_sub(1))*3+n*7 } else { n*(n.saturating_sub(1))/2 });
    json!(totals)
}
fn operations(p: &PocketIc, c: Principal, n: u64) -> Value {
    let midpoint = (n/2)*2;
    let (read,): (Vec<u64>,) = query_candid(p,c,"scalar_read",(midpoint,)).unwrap();
    assert_eq!(&read[1..], &[1,midpoint*3+7]);
    let (miss,): (Vec<u64>,) = query_candid(p,c,"scalar_read",(midpoint+1,)).unwrap();
    assert_eq!(&miss[1..], &[0,0]);
    let (scan,): (Vec<u64>,) = query_candid(p,c,"scalar_scan",(0u64,256u64)).unwrap();
    let scanned=n.min(256);
    assert_eq!(&scan[1..], &[scanned, scanned*(scanned-1)*3+scanned*7]);
    let snapshot=p.take_canister_snapshot(c,None,None).unwrap();
    let mut mutations=serde_json::Map::new();
    for (name,remove,key,value) in [("overwrite",false,midpoint,123u64),("insert_maximum",false,n*2,123),("insert_gap",false,midpoint+1,123),("remove",true,midpoint,0)] {
        p.load_canister_snapshot(c,None,snapshot.id.clone()).unwrap();
        let (instructions,): (u64,) = update_candid(p,c,"scalar_write",(remove,key,value)).unwrap();
        let (actual,): (Vec<u64>,) = query_candid(p,c,"scalar_read",(key,)).unwrap();
        assert_eq!(&actual[1..], if remove {&[0,0]} else {&[1,123]});
        assert_eq!(info(p,c).scalar_len, if remove {n-1} else if name.starts_with("insert") {n+1} else {n});
        mutations.insert(name.to_string(),json!(instructions));
    }
    p.load_canister_snapshot(c,None,snapshot.id.clone()).unwrap();
    p.delete_canister_snapshot(c,None,snapshot.id).unwrap();
    json!({"get_hit":read[0],"get_miss":miss[0],"scan_256":scan[0],"mutations_from_independent_snapshot":mutations})
}
fn upgrade(p: &PocketIc, c: Principal, wasm: Vec<u8>, should_fail: bool, observe: bool, allow_rejection: bool) -> Value {
    let old_info = info(p,c);
    let old_stats = stats(p,c);
    let old_status = p.canister_status(c,None).unwrap();
    let old_cycles = p.cycle_balance(c);
    let args = InstallCodeArgs { mode: CanisterInstallMode::Upgrade(Some(UpgradeFlags {
        skip_pre_upgrade: None, wasm_memory_persistence: Some(WasmMemoryPersistence::Keep),
    })), canister_id:c, wasm_module:wasm, arg:encode_args(()).unwrap(), sender_canister_version:None };
    let started = Instant::now();
    let message = p.submit_call_with_effective_principal(Principal::management_canister(),
        RawEffectivePrincipal::CanisterId(c.as_slice().to_vec()),Principal::anonymous(),"install_code",encode_args((&args,)).unwrap()).unwrap();
    let mut pending_observer = None;
    let mut observations = Vec::new();
    let mut result = None;
    let mut ticks = 0;
    for tick in 1..=256 {
        p.advance_time(Duration::from_secs(1)); p.tick(); ticks=tick;
        let progress = p.ingress_status(message.clone());
        if progress.is_none() && observe {
            let query = query_candid::<_,(Info,)>(p,c,"info",());
            observations.push(match query { Ok((v,)) => json!({"tick":tick,"query_revision":v.revision,"scalar_len":v.scalar_len,"changed_len":v.changed_len}), Err(e) => json!({"tick":tick,"query_rejection":e.reject_message}) });
            if pending_observer.is_none() {
                pending_observer = Some(p.submit_call(c,Principal::anonymous(),"observe",encode_args(()).unwrap()).unwrap());
            }
        }
        if let Some(r) = progress { result=Some(r); break; }
    }
    let wall_ms = started.elapsed().as_millis();
    let result = result.expect("upgrade did not finish within 256 explicit ticks");
    let (succeeded,rejection,rejection_details) = match result {
        Ok(reply) => {
            assert!(!should_fail,"deliberate startup failure must reject");
            candid::decode_args::<()>(&reply).unwrap(); (true,None,None)
        }
        Err(e) => {
            assert!(should_fail || allow_rejection,"unexpected upgrade rejection: {e:?}");
            if should_fail {
                assert!(e.reject_message.contains("intentional failure after complete migration and cleanup"),"{e:?}");
            }
            let details=json!(&e); (false,Some(e.reject_message),Some(details))
        }
    };
    let observer = pending_observer.map(|m| {
        let b=p.await_call(m).unwrap(); let (v,): (Info,)=candid::decode_args(&b).unwrap();
        assert_eq!(v.revision,if succeeded {2} else {1}); json!(v)
    });
    let includes_observer=observer.is_some();
    // The large case's interval also includes the explicitly submitted observer.
    let charged_cycles = old_cycles - p.cycle_balance(c);
    let new_info = info(p,c);
    let new_status = p.canister_status(c,None).unwrap();
    let new_stats = stats(p,c);
    if !succeeded {
        assert_eq!(new_info,old_info);
        assert_eq!(new_stats,old_stats);
        assert_eq!(new_status.module_hash,old_status.module_hash);
        assert_eq!(new_status.memory_metrics.wasm_memory_size,old_status.memory_metrics.wasm_memory_size);
        assert_eq!(new_status.memory_metrics.stable_memory_size,old_status.memory_metrics.stable_memory_size);
    } else {
        assert_eq!(new_info.revision,2);
        assert_eq!((new_info.scalar_len,new_info.changed_len,new_info.kept_len),(old_info.scalar_len,old_info.changed_len,old_info.kept_len));
        assert_eq!(new_info.kept_id,old_info.kept_id,"adopted map identity must survive");
        assert_ne!(new_info.changed_id,old_info.changed_id,"rebuilt map must receive a new identity");
        assert_eq!(new_stats[1],0,"actor install must drain source cleanup");
    }
    json!({"should_fail":should_fail,"succeeded":succeeded,"charged_cycles":charged_cycles.to_string(),"charged_interval_includes_observer":includes_observer,"explicit_ticks_until_upgrade_reply":ticks,"wall_ms":wall_ms,"info_before":old_info,"info_after":new_info,"store_stats_before":old_stats,"store_stats_after":new_stats,"status_before":status_metrics(&old_status),"status_after":status_metrics(&new_status),"query_observations_while_upgrade_pending":observations,"queued_update_result":observer,"rejection":rejection,"rejection_details":rejection_details})
}
fn wasm(path: &Path, rows: &mut Vec<Value>) -> Vec<u8> {
    let bytes=std::fs::read(path).unwrap(); rows.push(json!({"path":path,"bytes":bytes.len(),"sha256":hash(&bytes)})); bytes
}
fn stack_cases(p: &PocketIc, lane: &Path, mode: &str, should_fail: bool, placements: &[&str], artifacts: &mut Vec<Value>) -> Vec<Value> {
    let mut rows=Vec::new();
    for &placement in placements {
        let v1=wasm(&lane.join(format!("artifacts/{mode}/{placement}-v1.wasm")),artifacts);
        let v2=wasm(&lane.join(format!("artifacts/{mode}/{placement}-v2.wasm")),artifacts);
        for length in [1u32,40_000] {
            let c=p.create_canister();p.add_cycles(c,100_000_000_000_000);
            p.install_canister(c,v1.clone(),encode_args(()).unwrap(),None);
            let (): ()=update_candid(p,c,"seed",(length,)).unwrap();
            let (before,): (Vec<u64>,)=query_candid(p,c,"info",()).unwrap();
            let old_stats=stats(p,c);let old_status=p.canister_status(c,None).unwrap();
            let old_cycles=p.cycle_balance(c);let start=Instant::now();
            // This existing client helper selects UpgradeFlags::Keep.
            let result=p.upgrade_eop_canister(c,v2.clone(),encode_args(()).unwrap(),None);
            let charged_cycles=old_cycles-p.cycle_balance(c);let wall_ms=start.elapsed().as_millis();
            let (after,): (Vec<u64>,)=query_candid(p,c,"info",()).unwrap();
            let new_stats=stats(p,c);let new_status=p.canister_status(c,None).unwrap();
            let rejection=if should_fail {
                let e=result.expect_err("baseline static 80052-byte item must reject");
                assert!(e.reject_message.to_lowercase().contains("budget"),"{e:?}");
                assert_eq!(after,before);assert_eq!(new_stats,old_stats);
                assert_eq!(new_status.module_hash,old_status.module_hash);
                assert_eq!(new_status.memory_metrics.wasm_memory_size,old_status.memory_metrics.wasm_memory_size);
                assert_eq!(new_status.memory_metrics.stable_memory_size,old_status.memory_metrics.stable_memory_size);
                Some(e.reject_message)
            } else {
                result.unwrap();assert_eq!(&after[..4],&[2,3,u64::from(length),77]);assert_eq!(new_stats[1],0);None
            };
            let (values,): (Vec<(u64,String)>,)=update_candid(p,c,"drain",()).unwrap();
            assert_eq!(values.len(),3);
            for ((tag,value),character) in values.iter().zip(['c','b','a']) {
                assert_eq!(*tag,if should_fail {0} else {77});
                assert_eq!(value,&character.to_string().repeat(length as usize));
            }
            rows.push(json!({"mode":mode,"placement":placement,"actual_string_length":length,"item_count":3,"static_item_charge":80_052,"expected_failure":should_fail,"info_before":before,"info_after":after,"store_stats_before":old_stats,"store_stats_after":new_stats,"status_before":status_metrics(&old_status),"status_after":status_metrics(&new_status),"all_values_verified":true,"charged_cycles":charged_cycles.to_string(),"wall_ms":wall_ms,"rejection":rejection}));
            p.stop_canister(c,None).unwrap();p.delete_canister(c,None).unwrap();
        }
    }
    rows
}
fn verify_payload(p:&PocketIc,c:Principal,n:u64) -> Value {
    let mut totals=Verified {entries:0,payload_bytes:0,value_sum:0,byte_sum:0};
    for start in (0..n).step_by(256) {
        let (v,):(Verified,)=query_candid(p,c,"payload_verify",(start,(n-start).min(256))).unwrap();
        totals.entries+=v.entries;totals.payload_bytes+=v.payload_bytes;totals.value_sum+=v.value_sum;totals.byte_sum+=v.byte_sum;
    }
    assert_eq!(totals.entries,n);assert_eq!(totals.value_sum,n*(n-1)*2);json!(totals)
}
fn payload_operations(p:&PocketIc,c:Principal,n:u64) -> (Value,Value) {
    let midpoint=(n/2)*4;
    let (hit,):(Vec<u64>,)=query_candid(p,c,"payload_read",(midpoint,false)).unwrap();assert_eq!(&hit[1..],&[1,1]);
    let (miss,):(Vec<u64>,)=query_candid(p,c,"payload_read",(midpoint+1,false)).unwrap();assert_eq!(&miss[1..],&[0,0]);
    let (scan,):(Vec<u64>,)=query_candid(p,c,"payload_scan",(256u64,)).unwrap();let count=n.min(256);assert_eq!(&scan[1..],&[count,count*(count-1)*2]);
    let base=p.take_canister_snapshot(c,None,None).unwrap();
    let mut measurements=serde_json::Map::new();let mut memory=serde_json::Map::new();
    measurements.insert("get_hit_checked".into(),json!(hit[0]));measurements.insert("get_miss".into(),json!(miss[0]));measurements.insert("scan_256_checked".into(),json!(scan[0]));
    memory.insert("base".into(),json!(stats(p,c)));
    for (name,remove,key) in [("overwrite_changed",false,midpoint),("insert_maximum",false,n*4),("insert_gap",false,midpoint+1),("remove",true,midpoint)] {
        p.load_canister_snapshot(c,None,base.id.clone()).unwrap();
        let (instructions,):(u64,)=update_candid(p,c,"payload_write",(remove,key,true)).unwrap();
        let (actual,):(Vec<u64>,)=query_candid(p,c,"payload_read",(key,true)).unwrap();assert_eq!(&actual[1..],if remove {&[0,0]} else {&[1,1]});
        assert_eq!(info(p,c).changed_len,if remove {n-1} else if name.starts_with("insert") {n+1} else {n});
        measurements.insert(name.into(),json!(instructions));memory.insert(name.into(),json!(stats(p,c)));
    }
    p.load_canister_snapshot(c,None,base.id.clone()).unwrap();
    let (fill,):(u64,)=update_candid(p,c,"payload_fill",(16u64,)).unwrap();assert_eq!(info(p,c).changed_len,n+16);
    for index in 0u64..16 {let (v,):(Vec<u64>,)=query_candid(p,c,"payload_read",(index*2+1,false)).unwrap();assert_eq!(&v[1..],&[1,1]);}
    measurements.insert("fill_16_gaps_one_scope".into(),json!(fill));memory.insert("fill_16_gaps_one_scope".into(),json!(stats(p,c)));
    // The first completed leaf contains keys 0,4,...,60: 16 entries. Fifteen
    // unmeasured odd inserts prepare 31 entries; key31 then tests slab growth,
    // and key33 tests the following 33-entry split, each from its stated base.
    p.load_canister_snapshot(c,None,base.id.clone()).unwrap();
    let (_prepare,):(u64,)=update_candid(p,c,"payload_fill",(15u64,)).unwrap();assert_eq!(info(p,c).changed_len,n+15);
    let prepared=p.take_canister_snapshot(c,None,None).unwrap();memory.insert("prepared_31".into(),json!(stats(p,c)));
    let (growth,):(u64,)=update_candid(p,c,"payload_write",(false,31u64,true)).unwrap();assert_eq!(info(p,c).changed_len,n+16);
    measurements.insert("growth_31_to_32".into(),json!(growth));memory.insert("growth_31_to_32".into(),json!(stats(p,c)));
    p.load_canister_snapshot(c,None,prepared.id.clone()).unwrap();
    let (_prepare32,):(u64,)=update_candid(p,c,"payload_write",(false,31u64,true)).unwrap();
    let (split,):(u64,)=update_candid(p,c,"payload_write",(false,33u64,true)).unwrap();assert_eq!(info(p,c).changed_len,n+17);
    let (actual,):(Vec<u64>,)=query_candid(p,c,"payload_read",(33u64,true)).unwrap();assert_eq!(&actual[1..],&[1,1]);
    measurements.insert("split_32_to_33".into(),json!(split));memory.insert("split_32_to_33".into(),json!(stats(p,c)));
    p.load_canister_snapshot(c,None,base.id.clone()).unwrap();
    p.delete_canister_snapshot(c,None,prepared.id).unwrap();p.delete_canister_snapshot(c,None,base.id).unwrap();
    (json!(measurements),json!(memory))
}
fn payload_cases(p:&PocketIc,lane:&Path,mode:&str,placements:&[&str],smoke:bool,repeats:u32,artifacts:&mut Vec<Value>) -> Vec<Value> {
    let mut rows=Vec::new();
    for &placement in placements {
        let v1=wasm(&lane.join(format!("artifacts/{mode}/{placement}-v1.wasm")),artifacts);
        let v2=wasm(&lane.join(format!("artifacts/{mode}/{placement}-v2.wasm")),artifacts);
        for n in if smoke {vec![100u64]} else {vec![100,4096,49152]} {
            let c=p.create_canister();p.add_cycles(c,1_000_000_000_000_000);p.install_canister(c,v1.clone(),encode_args(()).unwrap(),None);
            seed(p,c,0,100);
            for start in (0..n).step_by(256) {let ():()=update_candid(p,c,"payload_seed",(start,(n-start).min(256))).unwrap();}
            let kept=if n==49152 {16384} else {0};seed(p,c,2,kept);
            let pre=verify_payload(p,c,n);let adopted=verify(p,c,2,kept);
            eprintln!("{mode}/{placement} payload upgrade n={n}");
            let migrated=upgrade(p,c,v2.clone(),false,n==49152,false);
            let post=verify_payload(p,c,n);assert_eq!(verify(p,c,2,kept),adopted);
            let (peak,):(Vec<u64>,)=query_candid(p,c,"peak",()).unwrap();
            assert!(peak.len()>=10);assert_eq!(peak[0],migrated["store_stats_before"][3].as_u64().unwrap());
            assert_eq!(peak[2],migrated["store_stats_after"][3].as_u64().unwrap());
            assert_eq!(peak[3],migrated["store_stats_before"][9].as_u64().unwrap());
            assert_eq!(peak[5],migrated["store_stats_after"][9].as_u64().unwrap());
            assert!(peak[1]>=peak[0].max(peak[2]));assert!(peak[4]>=peak[3].max(peak[5]));

            let repeat_base=p.take_canister_snapshot(c,None,None).unwrap();
            let mut samples=Vec::new();let mut memory_samples=Vec::new();
            for _ in 0..repeats {
                p.load_canister_snapshot(c,None,repeat_base.id.clone()).unwrap();
                let (operations,memory)=payload_operations(p,c,n);assert_eq!(verify_payload(p,c,n),post);
                samples.push(operations);memory_samples.push(memory);
            }
            p.load_canister_snapshot(c,None,repeat_base.id.clone()).unwrap();p.delete_canister_snapshot(c,None,repeat_base.id).unwrap();
            let identical=samples.iter().all(|v|v==&samples[0]);let memory_identical=memory_samples.iter().all(|v|v==&memory_samples[0]);
            rows.push(json!({"mode":mode,"placement":placement,"payload_population":n,"research_peak":peak,"source_payload_bytes":n*2048,"adopted_payload_bytes":kept*2048,"key_step":4,"verification_before":pre,"verification_after":post,"adopted_verification":adopted,"ordinary_after":samples[0],"operation_store_stats":memory_samples[0],"ordinary_after_samples":samples,"operation_store_stats_samples":memory_samples,"instruction_samples_identical":identical,"memory_samples_identical":memory_identical,"repetition":"same population restored from snapshot before each repeat; not fresh independent populations","upgrade":migrated}));
            p.stop_canister(c,None).unwrap();p.delete_canister(c,None).unwrap();
            std::fs::write(lane.join(format!("{mode}-{}-results.json",if repeats==3 {"payload-repeat3"} else {"payload"})),serde_json::to_vec_pretty(&json!({"client":"pocket-ic=16.0.0 typed candid helpers","research_only_instrumented":true,"instruction_cycle_usage":"not a performance comparison","runner_source_sha256":hash(include_bytes!("peaks.rs")),"runner_binary_sha256":hash(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),"production_instruction_config":true,"canister_execution_rate_limiting":"Disabled; instruction/page limits unchanged","scope":"typed root operation; read/scan also validate all returned payload bytes; excludes ingress/reply encoding","artifacts":artifacts,"rows":rows})).unwrap()).unwrap();
        }
    }
    rows
}
fn main() {
    let lane=PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let args: Vec<_>=std::env::args().collect();
    let mode=args.get(1).expect("runner MODE [--large] [--smoke] [--fresh-control]");
    let fresh_control=args.iter().any(|s|s=="--fresh-control");
    let large_mib=args.iter().find_map(|s|s.strip_prefix("--large-mib=").map(|n|n.parse::<u64>().expect("logical payload MiB"))).unwrap_or(128);
    assert!(matches!(large_mib,128|256),"bounded cohorts are128/256MiB");
    let large=fresh_control || args.iter().any(|s|s=="--large" || s.starts_with("--large-mib="));
    let smoke=args.iter().any(|s|s=="--smoke");
    let stack=args.iter().any(|s|s=="--stack");
    let payload=args.iter().any(|s|s=="--payload");
    let repeats=if args.iter().any(|s|s=="--repeat3") {3} else {1};
    let placements=if args.iter().any(|s|s=="--retained") {vec!["retained"]} else if fresh_control || args.iter().any(|s|s=="--stable") {vec!["stable"]} else {vec!["retained","stable"]};
    assert!(!(fresh_control && (stack || payload)),"fresh control uses the large Map fixture");
    let rate_config=if fresh_control {"Default; no scheduling exception"} else {"Disabled; instruction/page limits unchanged"};
    let binary=PathBuf::from(std::env::var("POCKET_IC_BIN").expect("POCKET_IC_BIN"));
    let port=lane.join("peaks-pocketic.port"); let _=std::fs::remove_file(&port);
    let server=Server(Command::new(&binary).args(["--ttl","120","--hard-ttl","3600","--port-file"]).arg(&port)
        .stdout(std::fs::File::create(lane.join(format!("{mode}-server.log"))).unwrap())
        .stderr(std::fs::File::create(lane.join(format!("{mode}-server.err.log"))).unwrap()).spawn().unwrap());
    let pid=server.0.id();
    let url=(0..500).find_map(|_|{ if let Ok(s)=std::fs::read_to_string(&port) {if let Ok(p)=s.trim().parse::<u16>() {return Some(format!("http://127.0.0.1:{p}/"));}} std::thread::sleep(Duration::from_millis(20));None }).expect("server port");
    let mut rows=Vec::new(); let mut artifacts=Vec::new();
    {
        let builder=PocketIcBuilder::new().with_application_subnet().with_server_url(url.parse().unwrap());
        let p=if fresh_control {builder.build()} else {builder.with_icp_config(IcpConfig { canister_execution_rate_limiting:Some(IcpConfigFlag::Disabled), ..IcpConfig::default() }).build()};
        if payload {
            payload_cases(&p,&lane,mode,&placements,smoke,repeats,&mut artifacts);
            // Add the owned server provenance after the final completed cohort.
            let path=lane.join(format!("{mode}-{}-results.json",if repeats==3 {"payload-repeat3"} else {"payload"}));let mut result:Value=serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            result["server_pid"]=json!(pid);result["server_binary_sha256"]=json!(hash(&std::fs::read(&binary).unwrap()));std::fs::write(path,serde_json::to_vec_pretty(&result).unwrap()).unwrap();
        } else if stack {
            rows=stack_cases(&p,&lane,mode,args.iter().any(|s|s=="--expect-failure"),&placements,&mut artifacts);
            std::fs::write(lane.join(format!("{mode}-stack-results.json")),serde_json::to_vec_pretty(&json!({"client":"pocket-ic=16.0.0 typed candid helpers","research_only_instrumented":true,"instruction_cycle_usage":"not a performance comparison","runner_source_sha256":hash(include_bytes!("peaks.rs")),"runner_binary_sha256":hash(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),"server_pid":pid,"server_binary_sha256":hash(&std::fs::read(&binary).unwrap()),"production_instruction_config":true,"canister_execution_rate_limiting":"Disabled; instruction/page limits unchanged","artifacts":artifacts,"rows":rows})).unwrap()).unwrap();
        } else {
        for placement in placements {
            let v1=wasm(&lane.join(format!("artifacts/{mode}/{placement}-v1.wasm")),&mut artifacts);
            let v2=wasm(&lane.join(format!("artifacts/{mode}/{placement}-v2.wasm")),&mut artifacts);
            let fail=if large && !fresh_control {Some(wasm(&lane.join(format!("artifacts/{mode}/{placement}-fail.wasm")),&mut artifacts))} else {None};
            for n in if large {vec![100]} else if smoke {vec![100]} else {vec![100,10_000,100_000]} {
                let c=p.create_canister();p.add_cycles(c,1_000_000_000_000_000);
                p.install_canister(c,v1.clone(),encode_args(()).unwrap(),None);
                seed(&p,c,0,n);
                // The fresh/default control makes no snapshots or previous upgrade attempt.
                let before_operations=if fresh_control {Value::Null} else {operations(&p,c,n)};
                let changed=if large {49_152*(large_mib/128)} else {0};let kept=if large {16_384*(large_mib/128)} else {0};
                seed(&p,c,1,changed);seed(&p,c,2,kept);
                let pre=vec![verify(&p,c,0,n),verify(&p,c,1,changed),verify(&p,c,2,kept)];
                let rollback=fail.as_ref().map(|b| {
                    eprintln!("{mode}/{placement} rollback {changed} changed records");
                    let r=upgrade(&p,c,b.clone(),true,large,false);
                    assert_eq!(verify(&p,c,0,n),pre[0]);assert_eq!(verify(&p,c,1,changed),pre[1]);assert_eq!(verify(&p,c,2,kept),pre[2]);r
                });
                eprintln!("{mode}/{placement} upgrade n={n}, changed={changed}, kept={kept}");
                let migrated=upgrade(&p,c,v2.clone(),false,large,fresh_control);
                let post=vec![verify(&p,c,0,n),verify(&p,c,1,changed),verify(&p,c,2,kept)];
                if migrated["succeeded"] == true {
                    assert_eq!(pre[0],post[0]);assert_eq!(pre[2],post[2]);
                    if large {assert_ne!(pre[1]["byte_sum"],post[1]["byte_sum"],"all payload bytes must actually transform");}
                } else {assert_eq!(pre,post,"a rejected fresh/default upgrade must preserve every source value");}
                let after_operations=if fresh_control {Value::Null} else {operations(&p,c,n)};
                rows.push(json!({"mode":mode,"placement":placement,"scalar_population":n,"source_payload_bytes":(changed+kept)*2048,"changed_payload_bytes":changed*2048,"adopted_payload_bytes":kept*2048,"verification_before":pre,"verification_after":post,"ordinary_before":before_operations,"ordinary_after":after_operations,"rollback":rollback,"upgrade":migrated}));
                p.stop_canister(c,None).unwrap();p.delete_canister(c,None).unwrap();
                let file_kind=if fresh_control {if large_mib==256 {"default-control256"} else {"default-control"}} else if large {if large_mib==256 {"large256"} else {"large"}} else if smoke {"smoke"} else {"scalar"};
                std::fs::write(lane.join(format!("{mode}-{file_kind}-results.json")),serde_json::to_vec_pretty(&json!({"client":"pocket-ic=16.0.0 typed candid helpers","research_only_instrumented":true,"instruction_cycle_usage":"not a performance comparison","runner_source_sha256":hash(include_bytes!("peaks.rs")),"runner_binary_sha256":hash(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),"server_pid":pid,"server_binary_sha256":hash(&std::fs::read(&binary).unwrap()),"production_instruction_config":true,"canister_execution_rate_limiting":rate_config,"fresh_default_control":fresh_control,"stats_order":["live_resources","retired_resources","allocated_blocks","allocated_bytes","retained_physical_bytes","retained_logical_bytes","stable_physical_bytes","stable_logical_bytes","descriptor_pages","group_reserved_bytes","private_slots","private_slot_bytes","pool_reserved_bytes"],"artifacts":artifacts,"rows":rows})).unwrap()).unwrap();
            }
        }
        }
    }
    drop(server);let _=std::fs::remove_file(port);
    eprintln!("server {pid} stopped and reaped");
}
