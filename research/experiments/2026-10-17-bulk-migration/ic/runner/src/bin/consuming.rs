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
                assert!(["intentional consumed leaf trap", "consuming source", "consuming target retains", "intentional failure after complete migration and cleanup"].iter().any(|text|e.reject_message.contains(text)),"{e:?}");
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

fn main() {
    let lane=PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let args:Vec<_>=std::env::args().collect();let prefix=args.get(1).expect("candidate prefix");
    let large=args.iter().any(|s|s=="--large");let changed=if large {49152} else {100};let kept=if large {16384} else {32};
    let binary=PathBuf::from(std::env::var_os("POCKET_IC_BIN").unwrap());let port=lane.join("consuming-controls-pocketic.port");let _=std::fs::remove_file(&port);
    let server=Server(Command::new(&binary).args(["--ttl","120","--hard-ttl","3600","--port-file"]).arg(&port).stdout(std::fs::File::create(lane.join(format!("artifacts/{prefix}-controls-server.log"))).unwrap()).stderr(std::fs::File::create(lane.join(format!("artifacts/{prefix}-controls-server.err.log"))).unwrap()).spawn().unwrap());
    let url=(0..500).find_map(|_|{if let Ok(s)=std::fs::read_to_string(&port){if let Ok(p)=s.trim().parse::<u16>() {return Some(format!("http://127.0.0.1:{p}/"));}}std::thread::sleep(Duration::from_millis(20));None}).expect("server port");
    let p=PocketIcBuilder::new().with_application_subnet().with_server_url(url.parse().unwrap()).with_icp_config(IcpConfig {canister_execution_rate_limiting:Some(IcpConfigFlag::Disabled),..Default::default()}).build();
    let mut rows=Vec::new();let mut artifacts=Vec::new();
    for placement in ["retained","stable"] {
        let v1=wasm(&lane.join(format!("artifacts/consuming-baseline/{placement}-v1.wasm")),&mut artifacts);
        let v2=wasm(&lane.join(format!("artifacts/{prefix}/{placement}-v2.wasm")),&mut artifacts);
        let c=p.create_canister();p.add_cycles(c,1_000_000_000_000_000);p.install_canister(c,v1.clone(),encode_args(()).unwrap(),None);
        seed(&p,c,0,100);seed(&p,c,1,changed);seed(&p,c,2,kept);
        let source=verify(&p,c,1,changed);let adopted=verify(&p,c,2,kept);
        let (initial,):(Vec<u64>,)=query_candid(&p,c,"control",()).unwrap();assert_eq!(&initial[..2],&[1,2]);
        let mut failures=Vec::new();
        for stage in ["first","middle","last","adopt"] {
            let bytes=wasm(&lane.join(format!("artifacts/{prefix}-{stage}/{placement}-v2.wasm")),&mut artifacts);
            let result=upgrade(&p,c,bytes,true,large,false);
            let rejected=result["rejection"].as_str().unwrap();
            if stage=="adopt" {assert!(rejected.contains("consuming target retains consumed source"));}
            else {assert!(rejected.contains("intentional consumed leaf trap"));}
            assert_eq!(verify(&p,c,1,changed),source);assert_eq!(verify(&p,c,2,kept),adopted);
            let (after,):(Vec<u64>,)=query_candid(&p,c,"control",()).unwrap();assert_eq!(after,initial);
            failures.push(json!({"stage":stage,"result":result}));
        }
        let ():()=update_candid(&p,c,"alias_source",()).unwrap();
        let (aliased,):(Vec<u64>,)=query_candid(&p,c,"control",()).unwrap();assert_eq!(&aliased[..2],&[2,2]);
        let alias_result=upgrade(&p,c,v2.clone(),true,false,false);
        assert!(alias_result["rejection"].as_str().unwrap().contains("consuming source must occur once directly"));
        assert_eq!(verify(&p,c,1,changed),source);assert_eq!(verify(&p,c,2,kept),adopted);
        let (after,):(Vec<u64>,)=query_candid(&p,c,"control",()).unwrap();assert_eq!(after,aliased);
        let success=p.create_canister();p.add_cycles(success,1_000_000_000_000_000);p.install_canister(success,v1.clone(),encode_args(()).unwrap(),None);
        seed(&p,success,0,100);seed(&p,success,1,100);seed(&p,success,2,32);
        let success_adopted=verify(&p,success,2,32);
        let success_upgrade=upgrade(&p,success,v2.clone(),false,false,false);
        verify(&p,success,0,100);verify(&p,success,1,100);assert_eq!(verify(&p,success,2,32),success_adopted);
        let (success_control,):(Vec<u64>,)=query_candid(&p,success,"control",()).unwrap();assert_eq!(success_control,vec![1,2,100,0,50,99]);
        p.stop_canister(success,None).unwrap();p.delete_canister(success,None).unwrap();
        rows.push(json!({"placement":placement,"changed_population":changed,"kept_population":kept,"source_payload_bytes":(changed+kept)*2048,"source_verification":source,"adopted_verification":adopted,"release_traps_and_adoption_rejection":failures,"source_alias_rejection":alias_result,"initial_control":initial,"aliased_control":aliased,"success_upgrade":success_upgrade,"success_control":success_control}));
        std::fs::write(lane.join(format!("{prefix}-controls{}-results.json",if large {"-large"} else {""})),serde_json::to_vec_pretty(&json!({"client":"pocket-ic=16.0.0 typed Candid helpers","runner_source_sha256":hash(include_bytes!("consuming.rs")),"runner_binary_sha256":hash(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),"server_pid":server.0.id(),"server_binary_sha256":hash(&std::fs::read(&binary).unwrap()),"instruction_page_limits":"production defaults","canister_execution_rate_limiting":"Disabled scheduling exception","artifacts":artifacts,"rows":rows})).unwrap()).unwrap();
        p.stop_canister(c,None).unwrap();p.delete_canister(c,None).unwrap();
    }
    drop(p);drop(server);let _=std::fs::remove_file(port);
}
