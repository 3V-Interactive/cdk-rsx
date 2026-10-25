use candid::{CandidType, Deserialize, Principal, utils::ArgumentEncoder};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::Path, process::{Child, Command, Stdio}, time::{Duration, Instant}};
use store_next_metadata_probe::{Sample, Setup};
struct Server(Child);
impl Drop for Server { fn drop(&mut self) { let _=self.0.kill(); let _=self.0.wait(); } }
fn server(dir:&Path)->(Server,String) {
    std::fs::create_dir_all(dir).unwrap();
    let port=dir.join("server.port"); let _=std::fs::remove_file(&port);
    let log=std::fs::File::create(dir.join("server.txt")).unwrap();
    let child=Command::new(std::env::var("POCKET_IC_BIN").unwrap()).args(["--ttl","600","--port-file"]).arg(&port)
        .stdout(Stdio::from(log.try_clone().unwrap())).stderr(Stdio::from(log)).spawn().unwrap();
    let mut owned=Server(child); let start=Instant::now();
    loop { if let Ok(p)=std::fs::read_to_string(&port) { if let Ok(n)=p.trim().parse::<u16>() {if n!=0{return(owned,format!("http://127.0.0.1:{n}/"));}} }
        assert!(owned.0.try_wait().unwrap().is_none()); assert!(start.elapsed()<Duration::from_secs(30)); std::thread::sleep(Duration::from_millis(50)); }
}
fn call<R:CandidType+for<'de>Deserialize<'de>,A:ArgumentEncoder>(pic:&PocketIc,id:Principal,method:&str,args:A,query:bool)->R {
    let input=candid::encode_args(args).unwrap();
    let result=if query {pic.query_call(id,Principal::anonymous(),method,input)} else {pic.update_call(id,Principal::anonymous(),method,input)};
    candid::decode_one(&result.unwrap_or_else(|e|panic!("{method}: {e:?}"))).unwrap()
}
fn install(pic:&PocketIc,wasm:&[u8])->Principal {let id=pic.create_canister();pic.add_cycles(id,1_000_000_000_000_000);pic.install_canister(id,wasm.to_vec(),candid::encode_args(()).unwrap(),None);id}
fn snapshot(pic:&PocketIc,id:Principal)->Value {
    let mut values:BTreeMap<String,u64>=call::<Vec<(String,u64)>,_>(pic,id,"memory_snapshot",(),true).into_iter().collect();
    let status=pic.canister_status(id,None).unwrap();
    values.insert("ic_wasm_capacity_bytes".into(),u64::try_from(status.memory_metrics.wasm_memory_size.0).unwrap());
    values.insert("ic_stable_capacity_bytes".into(),u64::try_from(status.memory_metrics.stable_memory_size.0).unwrap());json!(values)
}
fn sample(s:Sample)->Value {json!({"instructions":s.instructions,"parts":s.parts,"value":s.value})}
fn main() {
    let args=std::env::args().collect::<Vec<_>>();
    let artifact=Path::new(&args[1]);let output=Path::new(&args[2]);let mode=args.get(3).map(String::as_str).unwrap_or("both");
    std::fs::create_dir_all(output).unwrap();
    let wasm=std::fs::read(artifact).unwrap();let wasm_hash=format!("{:x}",Sha256::digest(&wasm));
    let (_server,url)=server(&output.join("tmp"));
    let pic=PocketIcBuilder::new().with_server_url(url.parse().unwrap()).with_application_subnet().build();
    let large=mode=="large";
    let tier=mode=="tier";
    let mut metadata=Vec::new();let mut constructors=Vec::new();let mut maps=Vec::new();
    if mode!="maps" && !large && !tier {
        for boundary in [false,true] {for trial in 0..3 {
            let id=install(&pic,&wasm);let setup:Setup=call(&pic,id,"metadata_setup",(boundary,),false);
            let before=snapshot(&pic,id);
            let ordinary:Sample=call(&pic,id,"metadata_scope",(setup.ids.clone(),false),false);
            let crossed:Sample=call(&pic,id,"metadata_scope",(setup.ids.clone(),true),false);
            let after=snapshot(&pic,id);
            let next:Sample=call(&pic,id,"metadata_scope",(setup.ids,false),false);
            assert_eq!(ordinary.value,crossed.value);assert_eq!(ordinary.value,next.value);
            metadata.push(json!({"boundary":boundary,"trial":trial,"setup":sample(setup.sample),"ordinary":sample(ordinary),"create":sample(crossed),"next_scope":sample(next),"before":before,"after":after}));
            pic.stop_canister(id,None).unwrap();pic.delete_canister(id,None).unwrap();
        }}
        for trial in 0..3 {
            let id=install(&pic,&wasm);
            let first:Setup=call(&pic,id,"metadata_setup",(true,),false);
            let before=snapshot(&pic,id);
            let second:Setup=call(&pic,id,"metadata_setup",(true,),false);
            let after=snapshot(&pic,id);
            assert_eq!(before["descriptor_pages"].as_u64().unwrap()+1,after["descriptor_pages"]);
            constructors.push(json!({"trial":trial,"first_page_fill":sample(first.sample),"next_page_construct":sample(second.sample),"before":before,"after":after}));
            pic.stop_canister(id,None).unwrap();pic.delete_canister(id,None).unwrap();
        }
    }
    if mode!="metadata" {
        let profiles=if tier {vec![16u32,17,30,32,33,64]}else if large {vec![112u32,128,200]}else{vec![8,64,110,111,112,128,200,512,1112,1512]};
        for tag in profiles {for wide in [false,true] {
            if large && wide {continue;}
            if wide && !(if tier {tag==32}else{[64,111,112,200,1112].contains(&tag)}) {continue;}
            let populations=if tier {vec![1u64,9,32,256,600,1024,4096]}else if large {vec![100_000u64]}else{vec![1,9,32,256,4096]};
            for stable in [false,true] {for &count in &populations {
                let id=install(&pic,&wasm);let map:Vec<u8>=call(&pic,id,"map_new",(tag,wide,stable),false);
                let mut fills=Vec::new();
                let batch=if large {1000}else{256};
                for start in (0..count).step_by(batch) {let n=(count-start).min(batch as u64);let s:Sample=call(&pic,id,"map_fill",(map.clone(),tag,wide,start,n),false);assert_eq!(s.value,start+n);fills.push(sample(s));}
                let before=snapshot(&pic,id);let mut operations=Vec::new();
                for trial in 0..3 {for (name,op,rank,query) in [("get_hit_query",0u32,count/2,true),("get_miss_query",1,count+1000,true),("scan32_query",2,0,true),("keys64_query",3,0,true),
                    ("get_hit_update",0,count/2,false),("get_miss_update",1,count+1000,false),("scan32_update",2,0,false),("keys64_update",3,0,false),
                    ("insert",4,count+100,false),("overwrite",5,count/2,false),("remove_inserted",7,count+100,false)] {
                    let method=if query {"map_query"}else{"map_operation"};
                    let s:Sample=call(&pic,id,method,(map.clone(),tag,wide,op,rank),query);
                    let expected=match op {0=>count/2+100,1=>0,2=>(0..count.min(32)).map(|n|n+100).sum(),3=>count.min(64),4|5=>count+1,7=>1,_=>unreachable!()};assert_eq!(s.value,expected,"{name} {tag} {wide} {stable} {count}");
                    operations.push(json!({"name":name,"trial":trial,"sample":sample(s)}));
                }}
                let after_mutations=snapshot(&pic,id);
                for trial in 0..3 {
                    let s:Sample=call(&pic,id,"map_operation",(map.clone(),tag,wide,6u32,0u64),false);assert_eq!(s.value,count.min(32));
                    operations.push(json!({"name":"clear32","trial":trial,"sample":sample(s)}));
                    let s:Sample=call(&pic,id,"map_fill",(map.clone(),tag,wide,0u64,count.min(32)),false);assert_eq!(s.value,count);
                    operations.push(json!({"name":"refill32","trial":trial,"sample":sample(s)}));
                }
                maps.push(json!({"tag":tag,"wide_value":wide,"stable":stable,"count":count,"fills":fills,"before":before,"after_mutations":after_mutations,"after":snapshot(&pic,id),"operations":operations}));
                pic.stop_canister(id,None).unwrap();pic.delete_canister(id,None).unwrap();
                eprintln!("map tag={tag} wide={wide} stable={stable} count={count} ok");
            }}
        }}
    }
    let result=json!({"artifact":artifact,"sha256":wasm_hash,"server":"pocket-ic-server 16.0.0","subnet":"application","mode":mode,"metadata":metadata,"constructors":constructors,"maps":maps});
    std::fs::write(output.join("results.json"),serde_json::to_vec_pretty(&result).unwrap()).unwrap();
    drop(pic);drop(_server);println!("saved {}",output.join("results.json").display());
}
