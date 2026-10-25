use candid::{CandidType, Deserialize, Principal, utils::ArgumentEncoder};
use map_bench_protocol::{Operation, Sample, State, key_of, shuffled, collections::{Action, Measurement, Output, Request}};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

fn hash(b: &[u8]) -> String { format!("{:x}", Sha256::digest(b)) }
fn call<R: CandidType + for<'de> Deserialize<'de>, A: ArgumentEncoder>(pic:&PocketIc,cid:Principal,method:&str,args:A,query:bool)->R {
    let args=candid::encode_args(args).unwrap();
    let b=if query {pic.query_call(cid,Principal::anonymous(),method,args)} else {pic.update_call(cid,Principal::anonymous(),method,args)}.unwrap_or_else(|e|panic!("{method}: {e:?}"));
    candid::decode_one(&b).unwrap()
}
fn save(path:&Path, r:&Value) { let tmp=path.with_extension("json.tmp"); std::fs::write(&tmp,serde_json::to_vec_pretty(r).unwrap()).unwrap();std::fs::rename(tmp,path).unwrap(); }
fn state(pic:&PocketIc,cid:Principal)->State {call(pic,cid,"state",(),true)}
fn memory(pic:&PocketIc,cid:Principal)->Value {let s=pic.canister_status(cid,None).unwrap();json!({"wasm_capacity_bytes":s.memory_metrics.wasm_memory_size.0.to_string(),"stable_capacity_bytes":s.memory_metrics.stable_memory_size.0.to_string(),"state":state(pic,cid)})}
fn main() {
    let root=std::env::var_os("MATCHED_ROOT").map(PathBuf::from).unwrap_or_else(||PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf());
    let output=root.join(std::env::var("MATCHED_OUT").unwrap_or("results.json".into()));
    assert!(!output.exists(),"refusing to overwrite completed or partial evidence");
    let sizes:Vec<u64>=std::env::var("MATCHED_SIZES").unwrap_or("100,10000,100000".into()).split(',').map(|x|x.parse().unwrap()).collect();
    let trials:u64=std::env::var("MATCHED_TRIALS").unwrap_or("3".into()).parse().unwrap();
    let server=PathBuf::from("/srv/shared/code/icrustmem/ver1/tmp/pocketic16/pocket-ic");
    let sh=hash(&std::fs::read(&server).unwrap());assert_eq!(sh,"69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792");
    let version=std::process::Command::new(&server).arg("--version").output().unwrap();assert_eq!(String::from_utf8_lossy(&version.stdout).trim(),"pocket-ic-server 16.0.0");
    let pic=PocketIcBuilder::new().with_application_subnet().with_server_binary(server).build();
    let mut report=json!({"status":"running","sizes":sizes,"trials":trials,"provenance":{"pocketic_sha256":sh,"pocketic_version":"16.0.0","runner_sha256":hash(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),"runner_source_sha256":hash(&std::fs::read(root.join("runner/src/main.rs")).unwrap()),"build":serde_json::from_slice::<Value>(&std::fs::read(root.join("build.json")).unwrap()).unwrap()},"metric":"performance_counter(0) endpoint body and inner loop; Candid and post-endpoint GC/final accounting excluded","methodology":{"persistent_roots":true,"setup":"separate update messages, Map 1024 items/message and counters every64; Queue 512 items/message","points":"restore identical populated snapshot before every point message; one or 32/64 operations within message","repeated_key_batch":"includes first lookup plus 63 same-key lookups; does not isolate a separately timed warmed pass","warmups":0,"subnet":"application; server defaults"},"samples":[]});
    for kind in ["map","queue"] {
      let variants=if kind=="map" {vec![("mofast","mofast-map.wasm"),("rsx-retained","rsx-retained.wasm"),("rsx-stable","rsx-stable.wasm")]} else {vec![("mofast","mofast-queue.wasm"),("rsx-retained","deque-retained.wasm"),("rsx-stable","deque-stable.wasm")]};
      for (implementation,artifact) in variants {let wasm=std::fs::read(root.join("artifacts").join(artifact)).unwrap();
        for &size in &sizes {for trial in 1..=trials {
          let cid=pic.create_canister();pic.add_cycles(cid,100_000_000_000_000);
          let args=if kind=="map"{candid::encode_args(()).unwrap()}else{candid::encode_args((size,)).unwrap()};
          pic.install_canister(cid,wasm.clone(),args,None);assert_eq!(pic.canister_status(cid,None).unwrap().module_hash,Some(Sha256::digest(&wasm).to_vec()));
          assert_eq!(state(&pic,cid).entries,0);
          let empty=memory(&pic,cid);
          let keys:Vec<u64>=if kind=="map"{shuffled(size)}else{(0..size).collect()};
          let mut body=0;let mut inner=0;let mut chunks=vec![];
          for b in keys.chunks(if kind=="map"{1024}else{512}) {
            let (i,l)=if kind=="map" {let s:Sample=call(&pic,cid,"fill",(b.to_vec(),),false);assert_eq!(s.operations,b.len()as u64);(s.instructions,s.loop_instructions)}else{let s:Measurement=call(&pic,cid,"measure",(Request::new(Action::Build,b.to_vec()),),false);assert!(s.output.values.is_empty());(s.instructions,s.loop_instructions)};
            body+=i;inner+=l;chunks.push(json!({"operations":b.len(),"instructions":i,"loop_instructions":l}));
          }
          assert_eq!(state(&pic,cid).entries,size);
          if kind=="map" {for b in keys.chunks(1024) {let n:u64=call(&pic,cid,"verify",(b.to_vec(),Some(0u64)),true);assert_eq!(n,b.len()as u64)}}
          let populated=memory(&pic,cid);
          report["samples"].as_array_mut().unwrap().push(json!({"kind":kind,"implementation":implementation,"size":size,"trial":trial,"operation":"build","operations":size,"instructions":body,"loop_instructions":inner,"chunks":chunks,"empty_memory":empty,"memory":populated,"artifact_sha256":hash(&wasm),"trace_sha256":hash(&keys.iter().flat_map(|k|k.to_le_bytes()).collect::<Vec<_>>())}));
          save(&output,&report);println!("{kind}/{implementation} n={size} trial={trial} build={body}");
          pic.stop_canister(cid,None).unwrap();let snapshot=pic.take_canister_snapshot(cid,None,None).unwrap();
          if kind=="map" {
            for (label,op,n,repeated) in [("get-single",Operation::LookupHit,1,false),("get-distinct32",Operation::LookupHit,32,false),("get-distinct64",Operation::LookupHit,64,false),("get-repeated64",Operation::LookupHit,64,true),("miss32",Operation::LookupMiss,32,false),("append32",Operation::InsertNew,32,false),("replace32",Operation::Replace,32,false),("remove32",Operation::Delete,32,false)] {
              pic.load_canister_snapshot(cid,None,snapshot.id.clone()).unwrap();pic.start_canister(cid,None).unwrap();
              let probes=if matches!(op,Operation::LookupMiss|Operation::InsertNew){(size..size+n as u64).map(key_of).collect::<Vec<_>>()}else if repeated {vec![keys[0];n]}else {keys[..n].to_vec()};
              let s:Sample=call(&pic,cid,"measure",(op,probes.clone()),false);assert_eq!(s.operations,n as u64);if op.is_read(){assert_eq!(s.checked_reads,n as u64)}
              let offset=match op{Operation::Delete|Operation::LookupMiss=>None,Operation::Replace=>Some(1u64),_=>Some(0u64)};
              let verified:u64=call(&pic,cid,"verify",(probes,offset),true);assert_eq!(verified,n as u64);
              let expected=match op{Operation::InsertNew=>size+n as u64,Operation::Delete=>size-n as u64,_=>size};assert_eq!(state(&pic,cid).entries,expected);
              report["samples"].as_array_mut().unwrap().push(json!({"kind":kind,"implementation":implementation,"size":size,"trial":trial,"operation":label,"operations":s.operations,"instructions":s.instructions,"loop_instructions":s.loop_instructions,"verified":true}));
              pic.stop_canister(cid,None).unwrap();
            }
          } else {
            // Popping every item verifies exact persisted order. Restore it before points.
            pic.load_canister_snapshot(cid,None,snapshot.id.clone()).unwrap();pic.start_canister(cid,None).unwrap();
            for b in keys.chunks(512) {let s:Measurement=call(&pic,cid,"measure",(Request::new(Action::Remove,vec![0;b.len()]),),false);assert_eq!(s.output.values,b.iter().map(|x|Some(*x)).collect::<Vec<_>>())}
            assert_eq!(state(&pic,cid).entries,0);pic.stop_canister(cid,None).unwrap();
            for (label,action,n) in [("push-single",Action::Append,1),("push32",Action::Append,32),("push64",Action::Append,64),("pop-single",Action::Remove,1),("pop32",Action::Remove,32),("pop64",Action::Remove,64)] {
              pic.load_canister_snapshot(cid,None,snapshot.id.clone()).unwrap();pic.start_canister(cid,None).unwrap();
              let s:Measurement=call(&pic,cid,"measure",(Request::new(action,(size..size+n).collect()),),false);
              if action==Action::Remove {assert_eq!(s.output.values,(0..n).map(Some).collect::<Vec<_>>());assert_eq!(state(&pic,cid).entries,size-n)}else{assert!(s.output.values.is_empty());assert_eq!(state(&pic,cid).entries,size+n)}
              report["samples"].as_array_mut().unwrap().push(json!({"kind":kind,"implementation":implementation,"size":size,"trial":trial,"operation":label,"operations":n,"instructions":s.instructions,"loop_instructions":s.loop_instructions,"verified":true}));
              // Verify every appended payload outside the counter and restore again for the next case.
              if action==Action::Append {let keys:Vec<u64>=(size..size+n).collect();let z:Output=call(&pic,cid,"check",(Request::new(Action::Read,keys.clone()),),true);assert_eq!(z.values,keys.into_iter().map(Some).collect::<Vec<_>>())}
              pic.stop_canister(cid,None).unwrap();
            }
          }
          pic.delete_canister_snapshot(cid,None,snapshot.id).unwrap();pic.delete_canister(cid,None).unwrap();save(&output,&report);
        }}
      }
    }
    report["status"]=json!("complete");save(&output,&report);println!("PASS {} samples",report["samples"].as_array().unwrap().len());
}
