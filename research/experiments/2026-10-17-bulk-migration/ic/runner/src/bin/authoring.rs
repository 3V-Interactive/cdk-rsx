use candid::{Principal,encode_args};
use pocket_ic::{PocketIc,PocketIcBuilder,query_candid,update_candid,common::rest::{IcpConfig,IcpConfigFlag}};
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{collections::BTreeSet,path::PathBuf,process::{Child,Command},time::Duration};
struct Server(Child);impl Drop for Server {fn drop(&mut self){let _=self.0.kill();let _=self.0.wait();}}
fn hash(b:&[u8])->String {format!("{:x}",Sha256::digest(b))}
fn stats(p:&PocketIc,c:Principal)->Vec<u64>{query_candid::<_,(Vec<u64>,)>(p,c,"stats",()).unwrap().0}
fn info(p:&PocketIc,c:Principal,op:u8)->(u64,Vec<u8>){query_candid(p,c,"info",(op,)).unwrap()}
fn dump(p:&PocketIc,c:Principal,op:u8)->Vec<u64>{query_candid::<_,(Vec<u64>,)>(p,c,"dump",(op,)).unwrap().0}
fn read(p:&PocketIc,c:Principal,op:u8,key:u64)->Vec<u64>{query_candid::<_,(Vec<u64>,)>(p,c,"read",(op,key)).unwrap().0}
fn keys(n:u64,op:u8)->Vec<u64>{let a:BTreeSet<_>=(0..n).map(|i|i*4).collect();let b:BTreeSet<_>=(0..n).map(|i|i*6).collect();match op {0..=2=>a.into_iter().collect(),3=>a.union(&b).copied().collect(),4=>a.intersection(&b).copied().collect(),5=>a.difference(&b).copied().collect(),_=>unreachable!()}}
fn expected(op:u8,key:u64,large:bool)->[u64;3]{match op {0=>{let value=key*3+7+if large {1_000_003}else{0};[1,value,value]},1=>{
 let len=if large {4096}else{[8,17,513,2048,3001][(key/4%5)as usize]};let bytes=key.to_le_bytes();let sum=(0..len).map(|j|u64::from(if j<8 {bytes[j]} else {key.wrapping_mul(17).wrapping_add(j as u64*29)as u8})).sum();[1,len as u64,sum]},_=>[1,1,key]}}
fn verify(p:&PocketIc,c:Principal,op:u8,want:&[u64])->Vec<u64>{assert_eq!(dump(p,c,op),want);let v=query_candid::<_,(Vec<u64>,)>(p,c,"verify",(op,)).unwrap().0;
 let mut e=vec![want.len()as u64,want.iter().sum(),0,0];if op&127<2 {for &k in want {let x=expected(op&127,k,false);if op&127==1 {e[2]+=x[1];}e[3]+=x[2];}}assert_eq!(v,e);v}
fn after_operations(p:&PocketIc,c:Principal,op:u8,want:&[u64])->Value {
 let base=p.take_canister_snapshot(c,None,None).unwrap();let mut rows=Vec::new();
 for repeat in 0..3u8 {
  p.load_canister_snapshot(c,None,base.id.clone()).unwrap();
  let miss=read(p,c,op,1);assert_eq!(&miss[1..],&[0,0,0]);rows.push(json!({"operation":"get_miss","repeat":repeat,"instructions":miss[0],"stats":stats(p,c)}));
  if let Some(&hit)=want.get(want.len()/2) {let v=read(p,c,op,hit);assert_eq!(&v[1..],&expected(op,hit,false));rows.push(json!({"operation":"get_hit","repeat":repeat,"instructions":v[0],"stats":stats(p,c)}));}
  let scan=query_candid::<_,(Vec<u64>,)>(p,c,"scan",(op,)).unwrap().0;assert_eq!(&scan[1..],&[want.len()as u64,want.iter().sum()]);rows.push(json!({"operation":"scan_all_keys","repeat":repeat,"instructions":scan[0],"stats":stats(p,c)}));
  let max=want.last().map_or(1,|k|k+12);let mut operations=vec![("insert_gap",false,1),("insert_maximum",false,max)];
  if let Some(&key)=want.get(want.len()/2) {operations.push(("overwrite",false,key));operations.push(("remove",true,key));}
  for (name,remove,key) in operations {
   p.load_canister_snapshot(c,None,base.id.clone()).unwrap();let (instructions,):(u64,)=update_candid(p,c,"edit",(op,remove,key,true)).unwrap();
   let value=read(p,c,op,key);let expected_value=if remove {[0,0,0]} else {expected(op,key,true)};assert_eq!(&value[1..],&expected_value);
   let mut changed:BTreeSet<_>=want.iter().copied().collect();if remove {assert!(changed.remove(&key));}else{changed.insert(key);}
   assert_eq!(dump(p,c,op),changed.into_iter().collect::<Vec<_>>());rows.push(json!({"operation":name,"repeat":repeat,"instructions":instructions,"stats":stats(p,c)}));
  }
  if op==1 && want.len()>=100 {
   p.load_canister_snapshot(c,None,base.id.clone()).unwrap();let mut total=0u64;
   for key in (0..16u64).map(|i|i*2+1){let (n,):(u64,)=update_candid(p,c,"edit",(op,false,key,true)).unwrap();total+=n;assert_eq!(&read(p,c,op,key)[1..],&expected(op,key,true));}
   rows.push(json!({"operation":"fill16_separate_scopes_total","repeat":repeat,"instructions":total,"stats":stats(p,c)}));
   p.load_canister_snapshot(c,None,base.id.clone()).unwrap();for key in (0..15u64).map(|i|i*2+1){let _: (u64,)=update_candid(p,c,"edit",(op,false,key,true)).unwrap();}
   let (n,):(u64,)=update_candid(p,c,"edit",(op,false,31u64,true)).unwrap();rows.push(json!({"operation":"entry31_to32","repeat":repeat,"instructions":n,"stats":stats(p,c)}));
   let (n,):(u64,)=update_candid(p,c,"edit",(op,false,33u64,true)).unwrap();assert_eq!(&read(p,c,op,33)[1..],&expected(op,33,true));rows.push(json!({"operation":"split32_to33","repeat":repeat,"instructions":n,"stats":stats(p,c)}));
  }
 }
 p.load_canister_snapshot(c,None,base.id.clone()).unwrap();p.delete_canister_snapshot(c,None,base.id).unwrap();json!(rows)
}
fn main(){let lane=PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();let binary=PathBuf::from(std::env::var_os("POCKET_IC_BIN").unwrap());let port=lane.join("authoring-pocketic.port");let _=std::fs::remove_file(&port);
 let server=Server(Command::new(&binary).args(["--ttl","120","--hard-ttl","3600","--port-file"]).arg(&port).stdout(std::fs::File::create(lane.join("artifacts/authoring-server.log")).unwrap()).stderr(std::fs::File::create(lane.join("artifacts/authoring-server.err.log")).unwrap()).spawn().unwrap());
 let url=(0..500).find_map(|_|{if let Ok(s)=std::fs::read_to_string(&port){if let Ok(p)=s.trim().parse::<u16>(){return Some(format!("http://127.0.0.1:{p}/"));}}std::thread::sleep(Duration::from_millis(20));None}).expect("server port");
 let p=PocketIcBuilder::new().with_application_subnet().with_server_url(url.parse().unwrap()).with_icp_config(IcpConfig {canister_execution_rate_limiting:Some(IcpConfigFlag::Disabled),..Default::default()}).build();
 let mut rows=Vec::new();let mut artifacts=Vec::new();
 for placement in ["retained","stable"] {let mut wasm=Vec::new();for mode in ["authoring-timed-baseline","authoring-timed-candidate"] {let path=lane.join(format!("artifacts/{mode}/{placement}-v1.wasm"));let b=std::fs::read(&path).unwrap();artifacts.push(json!({"path":path,"sha256":hash(&b)}));wasm.push(b);}
  for n in [0u64,1,4096] {let c=p.create_canister();p.add_cycles(c,1_000_000_000_000_000);p.install_canister(c,wasm[0].clone(),encode_args(()).unwrap(),None);
   for start in (0..n).step_by(512){let ():()=update_candid(&p,c,"seed",(start,(n-start).min(512))).unwrap();}
   let original_ids:Vec<_>=[128u8,129,130,134].into_iter().map(|op|info(&p,c,op)).collect();
   let a=keys(n,0);let b:Vec<_>=(0..n).map(|i|i*6).collect();for op in [128u8,129,130,134]{verify(&p,c,op,if op==134 {&b}else{&a});}
   let source=p.take_canister_snapshot(c,None,None).unwrap();
   for (variant,bytes) in wasm.iter().enumerate() {p.load_canister_snapshot(c,None,source.id.clone()).unwrap();p.upgrade_eop_canister(c,bytes.clone(),encode_args(()).unwrap(),None).unwrap();
    assert_eq!([128u8,129,130,134].into_iter().map(|op|info(&p,c,op)).collect::<Vec<_>>(),original_ids);
    let clean=p.take_canister_snapshot(c,None,None).unwrap();
    for op in 0..6u8 {let want=keys(n,op);let mut constructed=Vec::new();let mut constructed_stats=Vec::new();let mut result_id=Vec::new();
     for _ in 0..3 {p.load_canister_snapshot(c,None,clean.id.clone()).unwrap();let (count,):(u64,)=update_candid(&p,c,"construct",(op,)).unwrap();constructed.push(count);constructed_stats.push(stats(&p,c));let info=info(&p,c,op);assert_eq!(info.0,want.len()as u64);assert_ne!(info.1,original_ids[usize::from(op.min(2))].1);result_id=info.1;}
     let checked=verify(&p,c,op,&want);let built=p.take_canister_snapshot(c,None,None).unwrap();let mut reconstructed=Vec::new();let mut reconstructed_stats=Vec::new();
     for _ in 0..3 {p.load_canister_snapshot(c,None,built.id.clone()).unwrap();let (count,):(u64,)=update_candid(&p,c,"construct",(op,)).unwrap();reconstructed.push(count);reconstructed_stats.push(stats(&p,c));assert_ne!(info(&p,c,op).1,result_id);verify(&p,c,op,&want);}
     p.load_canister_snapshot(c,None,built.id.clone()).unwrap();let operations=after_operations(&p,c,op,&want);
     assert_eq!([128u8,129,130,134].into_iter().map(|op|info(&p,c,op)).collect::<Vec<_>>(),original_ids);for source_op in [128u8,129,130,134]{verify(&p,c,source_op,if source_op==134 {&b}else{&a});}
     rows.push(json!({"variant":if variant==0 {"baseline"}else{"candidate"},"placement":placement,"population":n,"operation":op,"construction_samples":constructed,"construction_stats_samples":constructed_stats,"reconstruction_samples":reconstructed,"reconstruction_stats_samples":reconstructed_stats,"verification":checked,"result_handle":result_id,"later_operations":operations,"source_identities_and_values_unchanged":true}));
     let report=json!({"client":"pocket-ic=16.0.0 typed Candid helpers","runner_source_sha256":hash(include_bytes!("authoring.rs")),"runner_binary_sha256":hash(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),"server_pid":server.0.id(),"server_binary_sha256":hash(&std::fs::read(&binary).unwrap()),"instruction_page_limits":"production defaults","canister_execution_rate_limiting":"Disabled scheduling exception","methodology":"one populated source perplacement/population, samecontractsnapshotupgrades to eachSDK;3restoredstatesperconstruction/operation, not3independentpopulations","artifacts":artifacts,"rows":rows});std::fs::write(lane.join("authoring-results.json"),serde_json::to_vec_pretty(&report).unwrap()).unwrap();
     eprintln!("authoring {placement} n={n} variant={variant} op={op} construct={} reconstruct={}",constructed[0],reconstructed[0]);p.delete_canister_snapshot(c,None,built.id).unwrap();
    }
    p.delete_canister_snapshot(c,None,clean.id).unwrap();
   }
   p.delete_canister_snapshot(c,None,source.id).unwrap();p.stop_canister(c,None).unwrap();p.delete_canister(c,None).unwrap();
  }
 }
 drop(p);drop(server);let _=std::fs::remove_file(port);
}
