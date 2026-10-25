use candid::Principal;
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde_json::json;
use sha2::{Sha256,Digest};
use std::{path::PathBuf, process::{Child,Command},time::Duration};
struct Server(Child);
impl Drop for Server { fn drop(&mut self) { let _=self.0.kill(); let _=self.0.wait(); } }
fn call(pic:&PocketIc,cid:Principal,method:&str,args:Vec<u8>,query:bool)->Vec<u64>{
    let bytes=if query {pic.query_call(cid,Principal::anonymous(),method,args)} else {pic.update_call(cid,Principal::anonymous(),method,args)}.unwrap_or_else(|e|panic!("{method}: {e:?}"));
    candid::decode_one(&bytes).unwrap()
}
fn stats(pic:&PocketIc,cid:Principal)->Vec<u64>{call(pic,cid,"stats",candid::encode_args(()).unwrap(),true)}
fn main(){
    let lane=PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let binary=PathBuf::from(std::env::var("POCKET_IC_BIN").unwrap());
    let port=lane.join("pocketic.port"); let _=std::fs::remove_file(&port);
    let mut server=Server(Command::new(&binary).args(["--ttl","120","--hard-ttl","900","--port-file"]).arg(&port)
        .stdout(std::fs::File::create(lane.join("pocketic-server.log")).unwrap())
        .stderr(std::fs::File::create(lane.join("pocketic-server.err.log")).unwrap()).spawn().unwrap());
    let pid=server.0.id();
    let url=(0..500).find_map(|_|{
        if let Ok(s)=std::fs::read_to_string(&port) { if let Ok(p)=s.trim().parse::<u16>(){return Some(format!("http://127.0.0.1:{p}/"));} }
        std::thread::sleep(Duration::from_millis(20)); None
    }).expect("nonempty numeric server port");
    let wasm=std::fs::read(lane.join("artifacts/trial-ic-runtime-probe.wasm")).unwrap();
    let mut samples=Vec::new();
    let mut baselines=Vec::new();
    {
        let pic=PocketIcBuilder::new().with_application_subnet().with_server_url(url.parse().unwrap()).build();
        for trial in 0..3u8 {
            let cid=pic.create_canister(); pic.add_cycles(cid,100_000_000_000_000);
            pic.install_canister(cid,wasm.clone(),candid::encode_args(()).unwrap(),None);
            let bytes=pic.update_call(cid,Principal::anonymous(),"seed",candid::encode_args(()).unwrap()).unwrap();
            candid::decode_args::<()>(&bytes).unwrap();
            let snapshot=pic.take_canister_snapshot(cid,None,None).unwrap();
            let baseline=stats(&pic,cid); assert_eq!(baseline[1],0);
            baselines.push(json!({"trial":trial,"stats":baseline}));
            for method in ["read_probe","read_as_update"] {
                for stable in [false,true] {
                    for repeats in [1u16,32] {
                        for case in 0..8u8 {
                            pic.load_canister_snapshot(cid,None,snapshot.id.clone()).unwrap();
                            let before=stats(&pic,cid);
                            let values=call(&pic,cid,method,candid::encode_args((case,stable,repeats)).unwrap(),method=="read_probe");
                            assert_eq!(values.len(),5); assert_eq!(values[0],values[1]+values[2]+values[3]);
                            let expected=match case {1|2|7=>7*u64::from(repeats),4|5=>107*u64::from(repeats),_=>0};
                            assert_eq!(values[4],expected,"{method} case{case}");
                            let after=stats(&pic,cid); assert_eq!(before,after);
                            samples.push(json!({"trial":trial,"method":method,"stable":stable,"case":case,"repeats":repeats,"counters":values,"stats_before":before,"stats_after":after}));
                        }
                    }
                }
            }
            for stable in [false,true] {
                for case in 0..9u8 {
                    pic.load_canister_snapshot(cid,None,snapshot.id.clone()).unwrap();
                    if case==6 || case==8 {
                        let prep=if case==6 {5u8} else {7u8};
                        let _=call(&pic,cid,"write_probe",candid::encode_args((prep,stable)).unwrap(),false);
                    }
                    let before=stats(&pic,cid);
                    let values=call(&pic,cid,"write_probe",candid::encode_args((case,stable)).unwrap(),false);
                    let expected=match case {1|2|3=>7,4=>107,5=>1,7=>8,_=>0};
                    assert_eq!(values[4],expected); assert_eq!(values[0],values[1]+values[2]+values[3]);
                    let after=stats(&pic,cid);
                    if case<=6 {assert_eq!(before,after,"write case{case}");}
                    if case==7 {assert_eq!(after[0],before[0]+1);assert_eq!(after[1],0);assert!(after[3]>before[3]);}
                    if case==8 {assert_eq!(after[1],before[1]+1);}
                    samples.push(json!({"trial":trial,"method":"write_probe","stable":stable,"case":case,"repeats":1,"counters":values,"stats_before":before,"stats_after":after}));
                }
            }
            pic.delete_canister_snapshot(cid,None,snapshot.id).unwrap();
        }
    }
    server.0.kill().unwrap(); let exit=server.0.wait().unwrap();
    let report=json!({"status":"passed","sdk":"976a31e317b35953af70900d293b7ef6d938d47f","pocket_ic":"16.0.0","server_sha256":format!("{:x}",Sha256::digest(std::fs::read(binary).unwrap())),"wasm_sha256":format!("{:x}",Sha256::digest(wasm)),"server_pid":pid,"server_reaped":true,"server_exit":format!("{exit}"),"stats_order":["live_resources","retired_resources","allocated_blocks","allocated_bytes","retained_exposed_bytes","stable_capacity_bytes"],"counter_order":["complete_root_scope","entry","inner","exit","checksum"],"sample_count":samples.len(),"baselines":baselines,"samples":samples});
    std::fs::write(lane.join("results.json"),serde_json::to_vec_pretty(&report).unwrap()).unwrap();
    println!("PASS {} samples; server {pid} reaped",report["sample_count"]);
}
