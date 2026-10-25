use candid::Principal;
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::path::PathBuf;
fn hash(bytes: &[u8]) -> String { format!("{:x}",Sha256::digest(bytes)) }
fn decode(bytes: Vec<u8>) -> Vec<u64> { assert_eq!(bytes.len()%8,0); bytes.chunks_exact(8).map(|b|u64::from_le_bytes(b.try_into().unwrap())).collect() }
fn call(pic:&PocketIc,id:Principal,name:&str,words:&[u64]) -> Vec<u64> { decode(pic.update_call(id,Principal::anonymous(),name,words.iter().flat_map(|n|n.to_le_bytes()).collect()).unwrap()) }
fn save(root:&std::path::Path,report:&Value) { std::fs::write(root.join("artifacts/results.json"),serde_json::to_vec_pretty(report).unwrap()).unwrap(); }
fn main() {
    let root=PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let wasm=std::fs::read(root.join("artifacts/probe.wasm")).unwrap();
    let server=PathBuf::from("/srv/shared/code/icrustmem/ver1/tmp/pocketic16/pocket-ic");
    let server_hash=hash(&std::fs::read(&server).unwrap());
    assert_eq!(server_hash,"69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792");
    let mut report=json!({"status":"running","wasm_sha256":hash(&wasm),"server_sha256":server_hash,"trials":3,
        "settings":"PocketIC16 application subnet defaults. Fresh canister per backend/trial, setup separate messages of512. Identical populated snapshot restored for every case. State/engine access before timing; counter0 includes scope/admission+loop and excludes transport/reply. Already-open current Store. Two consecutive timed passes in one update. Typed scalar accesses volatile. Typed sequence has32 slots/chunk but omits current Deque radix indexed access and encoded lengths; this is NOT an algorithm-matched sequence comparison.",
        "rows":[],"build_rows":[],"stats":[]});
    let pic=PocketIcBuilder::new().with_application_subnet().with_server_binary(server.clone()).build();
    let n=10017u64;
    for trial in 1..=3 { for backend in [0u64,1] {
        let id=pic.create_canister(); pic.add_cycles(id,100_000_000_000_000); pic.install_canister(id,wasm.clone(),backend.to_le_bytes().to_vec(),None);
        assert_eq!(pic.canister_status(id,None).unwrap().module_hash,Some(Sha256::digest(&wasm).to_vec()));
        for from in (0..n).step_by(512) { let count=(n-from).min(512); let r=call(&pic,id,"build",&[from,count]); assert_eq!(r.len(),3); assert_eq!(r[1],count); assert_eq!(r[2],1); report["build_rows"].as_array_mut().unwrap().push(json!({"trial":trial,"backend":backend,"from":from,"operations":count,"instructions":r[0]})); }
        assert_eq!(decode(pic.query_call(id,Principal::anonymous(),"verify",vec![]).unwrap()),[n,1]);
        pic.stop_canister(id,None).unwrap(); let snapshot=pic.take_canister_snapshot(id,None,None).unwrap();
        for (which,name) in [(0,"cell_read"),(1,"cell_overwrite"),(2,"sequence_back"),(3,"sequence_append"),(4,"sequence_pop_restore")] {
            for count in [1u64,32,1024] {
                let modes=if backend==1 && which<2 { vec![0u64,1] } else { vec![0u64] };
                for admission in modes {
                    pic.load_canister_snapshot(id,None,snapshot.id.clone()).unwrap(); pic.start_canister(id,None).unwrap();
                    let r=call(&pic,id,"probe",&[which,count,admission]); assert_eq!(r.len(),6); assert_eq!(r[4],count); assert_eq!(r[5],1);
                    let expected=match which { 0|1=>[7*count,7*count], 2=>[(n-1)*count,(n-1)*count], 3=>[(n..n+count).sum::<u64>(),(n+count..n+2*count).sum::<u64>()], 4=>[(n-count..n).sum::<u64>(),(n-count..n).sum::<u64>()], _=>unreachable!() };
                    assert_eq!(r[1],expected[0]); assert_eq!(r[3],expected[1]);
                    let length=if which==3 { n+2*count } else { n };
                    assert_eq!(decode(pic.query_call(id,Principal::anonymous(),"verify",vec![]).unwrap()),[length,1]);
                    let stats=decode(pic.query_call(id,Principal::anonymous(),"stats",vec![]).unwrap());
                    report["rows"].as_array_mut().unwrap().push(json!({"trial":trial,"backend":backend,"case":name,"operations":count,"admission":if admission==0{"once_per_scope"}else{"per_operation"},"first":r[0],"second":r[2],"checksum_first":r[1],"checksum_second":r[3],"verified":true,"stats":stats}));
                    pic.stop_canister(id,None).unwrap(); save(&root,&report);
                }
            }
        }
        pic.delete_canister_snapshot(id,None,snapshot.id).unwrap(); pic.delete_canister(id,None).unwrap();
        println!("trial {trial} backend {backend}: all cases verified");
    }}
    assert_eq!(report["rows"].as_array().unwrap().len(),108);
    assert_eq!(hash(&std::fs::read(root.join("artifacts/probe.wasm")).unwrap()),report["wasm_sha256"].as_str().unwrap());
    assert_eq!(hash(&std::fs::read(server).unwrap()),server_hash);
    report["status"]=json!("complete"); save(&root,&report);
}
