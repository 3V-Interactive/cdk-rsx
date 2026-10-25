use candid::Principal;
use pocket_ic::{PocketIc, PocketIcBuilder, call_candid_as};
use pocket_ic::common::rest::RawEffectivePrincipal;
use ic_management_canister_types::{CanisterInstallMode, InstallCodeArgs, UpgradeFlags, WasmMemoryPersistence};
use serde_json::{json, Value};
use sha2::{Digest,Sha256};
use std::path::{Path,PathBuf};
use std::fmt::Write;
const SERVER: &str="/srv/shared/code/icrustmem/ver1/tmp/pocketic16/pocket-ic";
const SERVER_HASH: &str="69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792";
fn hash(b:&[u8])->String { format!("{:x}",Sha256::digest(b)) }
fn args(words:&[u64])->Vec<u8>{words.iter().flat_map(|v|v.to_le_bytes()).collect()}
fn words(b:Vec<u8>)->Vec<u64>{assert_eq!(b.len()%8,0);b.chunks_exact(8).map(|v|u64::from_le_bytes(v.try_into().unwrap())).collect()}
fn verify(pic:&PocketIc,id:Principal) { assert_eq!(words(pic.query_call(id,Principal::anonymous(),"verify",vec![]).unwrap()),vec![42,42,123,123,10000,10000]); }
fn save(path:&Path,report:&Value) {std::fs::write(path,serde_json::to_vec_pretty(report).unwrap()).unwrap()}
fn main(){
 let root=PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().canonicalize().unwrap();
 let artifacts=root.join("artifacts"); let wasm=std::fs::read(artifacts.join("probe.wasm")).unwrap();
 assert_eq!(hash(&std::fs::read(SERVER).unwrap()),SERVER_HASH);
 let mut report=json!({"status":"running","trials":3,"pocketic_sha256":SERVER_HASH,"pocketic_version":"16.0.0","wasm_sha256":hash(&wasm),"runner_source_sha256":hash(&std::fs::read(root.join("runner/src/main.rs")).unwrap()),"wasm_bytes":wasm.len(),"rows":[],"qualification":[],"subnet":"application; server defaults","operations":{"0":"acquire_only","1":"empty_read_scope","2":"cell_get","3":"map_get_10k","4":"cell_set","5":"map_replace_10k"},"counter_note":"body includes host access and release plus Store frame; inner excludes host access but includes Store frame; endpoint interval includes parsing, two passes and checks, ends before reply. No Candid or generated endpoint wrapper; not complete message accounting."});
 let mut csv=String::from("trial,cached,operation,backing,repetitions,scopes,first_body,first_inner,second_body,second_inner,endpoint_interval,checksum\n");
 let pic=PocketIcBuilder::new().with_application_subnet().with_server_binary(PathBuf::from(SERVER)).build();
 for trial in 1..=3 {for cached in [false,true] {
  let id=pic.create_canister(); pic.add_cycles(id,200_000_000_000_000);
  pic.install_canister(id,wasm.clone(),args(&[u64::from(cached)]),None);
  assert_eq!(pic.canister_status(id,None).unwrap().module_hash,Some(Sha256::digest(&wasm).to_vec()));
  for begin in (0..10000).step_by(1000) {pic.update_call(id,Principal::anonymous(),"fill",args(&[begin,1000])).unwrap();}
  verify(&pic,id);
  let original_stats=words(pic.query_call(id,Principal::anonymous(),"stats",vec![]).unwrap());
  for op in 0..=5 {for backing in 0..=1 {for repetitions in [1,32] {for scopes in [1,8] {
   if op<=1 && (backing!=0 || repetitions!=1) {continue;}
   let response=words(pic.update_call(id,Principal::anonymous(),"probe",args(&[op,backing,repetitions,scopes])).unwrap());
   assert_eq!(response.len(),7);
   let expected=match op {0=>0,1=>repetitions,2|4=>42*repetitions,3|5=>(0..repetitions).map(|i|i*7919%10000+123).sum(),_=>unreachable!()}*scopes;
   assert_eq!(response[4],expected);assert_eq!(response[5],expected);
   report["rows"].as_array_mut().unwrap().push(json!({"trial":trial,"cached":cached,"operation":op,"backing":backing,"repetitions":repetitions,"scopes":scopes,"first_body":response[0],"first_inner":response[1],"second_body":response[2],"second_inner":response[3],"checksum":expected,"endpoint_interval":response[6]}));
   writeln!(csv,"{trial},{cached},{op},{backing},{repetitions},{scopes},{},{},{},{},{},{expected}",response[0],response[1],response[2],response[3],response[6]).unwrap();
  }}}}
  save(&artifacts.join("results.json"),&report);std::fs::write(artifacts.join("results.csv"),&csv).unwrap();
  verify(&pic,id);
  let trap=pic.update_call(id,Principal::anonymous(),"trap_write",vec![]).unwrap_err();assert!(format!("{trap:?}").contains("expected rollback")); verify(&pic,id);
  let nested=pic.update_call(id,Principal::anonymous(),"nested",vec![]).unwrap_err();assert!(format!("{nested:?}").contains("nested access"),"{nested:?}"); verify(&pic,id);
  // Repeated query executions must leave the update snapshot and cache usable.
  for _ in 0..5 {verify(&pic,id);}
  let growth_trap=pic.update_call(id,Principal::anonymous(),"grow",args(&[1])).unwrap_err();
  assert!(format!("{growth_trap:?}").contains("expected growth rollback"));
  let rolled_stats=words(pic.query_call(id,Principal::anonymous(),"stats",vec![]).unwrap());
  assert_eq!(rolled_stats,original_stats);
  pic.update_call(id,Principal::anonymous(),"grow",args(&[0])).unwrap();
  let grown_stats=words(pic.query_call(id,Principal::anonymous(),"stats",vec![]).unwrap());
  assert!(grown_stats[0]>original_stats[0] && grown_stats[1]>original_stats[1]);
  assert_eq!(&grown_stats[5..7],&[2097152,2097152]);
  for _ in 0..64 {pic.tick();}
  call_candid_as::<_,()>(&pic,Principal::management_canister(),RawEffectivePrincipal::CanisterId(id.as_slice().to_vec()),Principal::anonymous(),"install_code",(InstallCodeArgs {mode:CanisterInstallMode::Upgrade(Some(UpgradeFlags{wasm_memory_persistence:Some(WasmMemoryPersistence::Keep),skip_pre_upgrade:None})),canister_id:id,wasm_module:wasm.clone(),arg:vec![],sender_canister_version:None},)).unwrap();
  verify(&pic,id);
  // A write after startup rebuilding confirms no references into reset heap survive.
  let after=words(pic.update_call(id,Principal::anonymous(),"probe",args(&[5,1,32,1])).unwrap());assert_eq!(after[4],(0..32).map(|i|i*7919%10000+123).sum::<u64>());verify(&pic,id);
  report["qualification"].as_array_mut().unwrap().push(json!({"trial":trial,"cached":cached,"query_snapshot":true,"trap_rollback_both_backends":true,"nested_access_rejected":true,"keep_upgrade_rebuilt_cache":true,"post_upgrade_write":true,"growth_rollback_and_retry":true,"original_stats":original_stats,"grown_stats":grown_stats}));
  println!("Completed trial {trial}, cached={cached}");
  save(&artifacts.join("results.json"),&report);std::fs::write(artifacts.join("results.csv"),&csv).unwrap();
  pic.stop_canister(id,None).unwrap();pic.delete_canister(id,None).unwrap();
 }}
 report["status"]=json!("complete");save(&artifacts.join("results.json"),&report);std::fs::write(artifacts.join("results.csv"),csv).unwrap();
}
