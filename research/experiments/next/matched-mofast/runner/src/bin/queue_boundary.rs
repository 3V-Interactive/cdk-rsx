use candid::{CandidType, Deserialize, Principal, utils::ArgumentEncoder};
use map_bench_protocol::{State, collections::{Request, Action, Measurement}};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde::Serialize;
use serde_json::json;
use sha2::{Digest,Sha256};
use std::path::PathBuf;
#[derive(CandidType,Deserialize,Serialize,Debug)]
struct Boundary {entry:u64,prepared:u64,end:u64,output:Vec<Option<u64>>}
fn hash(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn call<R:CandidType+for<'de>Deserialize<'de>,A:ArgumentEncoder>(pic:&PocketIc,cid:Principal,method:&str,args:A,query:bool)->R {let b=candid::encode_args(args).unwrap();let b=if query{pic.query_call(cid,Principal::anonymous(),method,b)}else{pic.update_call(cid,Principal::anonymous(),method,b)}.unwrap();candid::decode_one(&b).unwrap()}
fn main(){
 let root=PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
 let server=PathBuf::from("/srv/shared/code/icrustmem/ver1/tmp/pocketic16/pocket-ic");let serverhash=hash(&std::fs::read(&server).unwrap());assert_eq!(serverhash,"69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792");
 let pic=PocketIcBuilder::new().with_application_subnet().with_server_binary(server).build();
 let wasm=std::fs::read(root.join("boundary/queue.wasm")).unwrap();
 let mut report=json!({"status":"running","pocketic_sha256":serverhash,"wasm_sha256":hash(&wasm),"source_sha256":hash(&std::fs::read(root.join("boundary/queue.mo")).unwrap()),"runner_sha256":hash(&std::fs::read(root.join("runner/src/bin/queue_boundary.rs")).unwrap()),"description":"Motoko-only separate artifact; absolute counter(0) at source method entry, after count assertion, after push/pop loop; excludes final reply/GC; all sizes/trials snapshot-restored perpoint","rows":[]});
 for size in [100,10000,100000] {for trial in 1..=3 {
  let cid=pic.create_canister();pic.add_cycles(cid,100_000_000_000_000);pic.install_canister(cid,wasm.clone(),candid::encode_args((size,)).unwrap(),None);
  assert_eq!(pic.canister_status(cid,None).unwrap().module_hash,Some(Sha256::digest(&wasm).to_vec()));
  let keys:Vec<u64>=(0..size).collect();for b in keys.chunks(512){let _:Measurement=call(&pic,cid,"measure",(Request::new(Action::Build,b.to_vec()),),false);}
  assert_eq!(call::<State,_>(&pic,cid,"state",(),true).entries,size);
  
  pic.stop_canister(cid,None).unwrap();let sn=pic.take_canister_snapshot(cid,None,None).unwrap();
  for (name,pop,count) in [("push1",false,1u64),("push32",false,32),("pop1",true,1),("pop32",true,32)]{
   pic.load_canister_snapshot(cid,None,sn.id.clone()).unwrap();pic.start_canister(cid,None).unwrap();
   let b:Boundary=call(&pic,cid,"boundary",(pop,candid::Nat::from(count)),false);if pop {assert_eq!(b.output,(0..count).map(Some).collect::<Vec<_>>())} else {assert!(b.output.is_empty())};assert!(b.entry<=b.prepared&&b.prepared<=b.end);
   println!("size={size} trial={trial} {name}: {b:?}");report["rows"].as_array_mut().unwrap().push(json!({"size":size,"trial":trial,"operation":name,"counters":b}));
   pic.stop_canister(cid,None).unwrap();
  }
  pic.delete_canister_snapshot(cid,None,sn.id).unwrap();pic.delete_canister(cid,None).unwrap();
 }}
 report["status"]=json!("complete");std::fs::write(root.join("boundary/queue-results.json"),serde_json::to_vec_pretty(&report).unwrap()).unwrap();
}
