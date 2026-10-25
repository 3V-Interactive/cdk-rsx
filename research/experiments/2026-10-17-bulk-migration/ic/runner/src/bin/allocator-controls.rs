use candid::{Principal,encode_args};
use pocket_ic::{PocketIc,PocketIcBuilder,query_candid,update_candid,common::rest::{IcpConfig,IcpConfigFlag}};
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{path::PathBuf,process::{Child,Command},time::Duration};
struct Server(Child);
impl Drop for Server {fn drop(&mut self){let _=self.0.kill();let _=self.0.wait();}}
fn hash(b:&[u8])->String {format!("{:x}",Sha256::digest(b))}
fn state(p:&PocketIc,c:Principal)->Vec<u64> {query_candid::<_,(Vec<u64>,)>(p,c,"state",()).unwrap().0}
fn stats(p:&PocketIc,c:Principal)->Vec<u64> {query_candid::<_,(Vec<u64>,)>(p,c,"stats",()).unwrap().0}
fn main() {
    let lane=PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let mode=std::env::args().nth(1).expect("artifact mode");
    let binary=PathBuf::from(std::env::var_os("POCKET_IC_BIN").expect("PocketIC16 binary"));
    let port=lane.join("allocator-controls-pocketic.port");let _=std::fs::remove_file(&port);
    let server=Server(Command::new(&binary).args(["--ttl","120","--hard-ttl","3600","--port-file"]).arg(&port)
        .stdout(std::fs::File::create(lane.join(format!("artifacts/{mode}-allocator-controls-server.log"))).unwrap())
        .stderr(std::fs::File::create(lane.join(format!("artifacts/{mode}-allocator-controls-server.err.log"))).unwrap()).spawn().unwrap());
    let url=(0..500).find_map(|_|{if let Ok(s)=std::fs::read_to_string(&port){if let Ok(p)=s.trim().parse::<u16>(){return Some(format!("http://127.0.0.1:{p}/"));}}std::thread::sleep(Duration::from_millis(20));None}).expect("server port");
    let p=PocketIcBuilder::new().with_application_subnet().with_server_url(url.parse().unwrap()).with_icp_config(IcpConfig {canister_execution_rate_limiting:Some(IcpConfigFlag::Disabled),..Default::default()}).build();
    let mut rows=Vec::new();let mut artifacts=Vec::new();
    for placement in ["retained","stable"] {
        let path=lane.join(format!("artifacts/{mode}/{placement}-v1.wasm"));let wasm=std::fs::read(&path).unwrap();
        artifacts.push(json!({"path":path,"bytes":wasm.len(),"sha256":hash(&wasm)}));
        for trial in 0..3 {for case in 0..2u8 {
            let c=p.create_canister();p.add_cycles(c,100_000_000_000_000);p.install_canister(c,wasm.clone(),encode_args(()).unwrap(),None);
            let ():()=update_candid(&p,c,"setup",(10u8,)).unwrap();
            let before=stats(&p,c);let initial=state(&p,c);let old_status=p.canister_status(c,None).unwrap();
            let traps:Vec<Value>=Vec::new();
            let measured:Vec<u64>;
            measured=update_candid::<_,(Vec<u64>,)>(&p,c,"ordinary_control",(case==1,)).unwrap().0;
            assert_eq!(measured[1],u64::from(case));
            let actual=state(&p,c);assert_eq!(actual[1],1);assert_eq!(actual[5],77);
            assert_eq!(actual[7],if case==0 {1} else {0});assert_eq!(actual[8],1);
            if case==1 {assert_eq!(stats(&p,c)[1],0,"retirement must drain reclamation");}
            let after=stats(&p,c);let final_state=state(&p,c);
            rows.push(json!({"placement":placement,"trial":trial,"case":case,"instructions":measured[0],"result":&measured[1..],"stats_before":before,"stats_after":after,"source_state":initial,"final_state":final_state,"rollback_traps":traps,"scope":if case==0 {"free_last_group_member"} else {"retire_and_reclaim"}}));
            let report=json!({"mode":mode,"client":"pocket-ic=16.0.0 typed Candid helpers","runner_source_sha256":hash(include_bytes!("allocator-controls.rs")),"runner_binary_sha256":hash(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),"server_pid":server.0.id(),"server_binary_sha256":hash(&std::fs::read(&binary).unwrap()),"instruction_page_limits":"Production defaults","canister_execution_rate_limiting":"Disabled scheduling exception","stats_order":["live_resources","retired_resources","allocated_blocks","allocated_bytes","retained_physical_bytes","retained_logical_bytes","stable_physical_bytes","stable_logical_bytes","descriptor_pages","group_reserved_bytes","private_slots","private_slot_bytes","pool_reserved_bytes"],"artifacts":artifacts,"rows":rows});
            std::fs::write(lane.join(format!("{mode}-allocator-controls-results.json")),serde_json::to_vec_pretty(&report).unwrap()).unwrap();
            eprintln!("{mode} {placement} trial={trial} case={case} instructions={}",measured[0]);
            p.stop_canister(c,None).unwrap();p.delete_canister(c,None).unwrap();
        }}
    }
    drop(p);drop(server);let _=std::fs::remove_file(port);
}
