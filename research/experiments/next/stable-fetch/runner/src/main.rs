use candid::Principal;
use pocket_ic::PocketIcBuilder;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fmt::Write;
use std::path::PathBuf;
const SERVER: &str = "/srv/shared/code/icrustmem/ver1/tmp/pocketic16/pocket-ic";
const HASH: &str = "69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792";
fn hash(b: &[u8]) -> String { format!("{:x}", Sha256::digest(b)) }
fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let repo = PathBuf::from("/srv/shared/code/icrustmem").canonicalize().unwrap();
    assert!(std::env::temp_dir().canonicalize().unwrap().starts_with(&repo));
    let out = root.join("artifacts");
    let wasm = std::fs::read(out.join("probe.wasm")).unwrap();
    let server = std::fs::read(SERVER).unwrap(); assert_eq!(hash(&server), HASH);
    let version = std::process::Command::new(SERVER).arg("--version").output().unwrap();
    assert_eq!(String::from_utf8(version.stdout.clone()).unwrap().trim(), "pocket-ic-server 16.0.0");
    let pic = PocketIcBuilder::new().with_application_subnet().with_server_binary(PathBuf::from(SERVER)).build();
    let mut rows = Vec::<Value>::new();
    let mut csv = String::from("trial,call,backend,access,layout,count,scratch,prep,first,second,checksum,cache_items\n");
    for trial in 1..=3 {
        let canister = pic.create_canister(); pic.add_cycles(canister, 100_000_000_000_000);
        pic.install_canister(canister, wasm.clone(), vec![], None);
        assert_eq!(pic.canister_status(canister, None).unwrap().module_hash, Some(Sha256::digest(&wasm).to_vec()));
        for call in ["update", "query"] {
            for backend in 0u64..=1 { for layout in 0u64..=1 { for access in 0u64..=3 {
                if backend == 0 && access != 0 { continue; }
                for count in [1u64, 32] { for scratch in 0u64..=1 {
                    if backend == 0 && scratch != 0 { continue; }
                    let input = [backend, access, layout, count, scratch].into_iter().flat_map(u64::to_le_bytes).collect();
                    let response = if call == "update" {
                        pic.update_call(canister, Principal::anonymous(), "probe_update", input)
                    } else { pic.query_call(canister, Principal::anonymous(), "probe_query", input) }.unwrap();
                    assert_eq!(response.len(), 64);
                    let v: Vec<u64> = response.chunks_exact(8).map(|b|u64::from_le_bytes(b.try_into().unwrap())).collect();
                    let expected: u64 = (0..count).map(|i|((i*7919+12345)%32768)*7+11).sum();
                    assert_eq!(v[3], expected); assert_eq!(v[4], expected); assert_eq!(v[5], count); assert_eq!(v[7], 1);
                    rows.push(json!({"trial":trial,"call":call,"backend":backend,"access":access,"layout":layout,"count":count,"scratch":scratch,"prep":v[0],"first":v[1],"second":v[2],"checksum":v[3],"cache_items":v[6],"verified":true}));
                    writeln!(csv,"{trial},{call},{backend},{access},{layout},{count},{scratch},{},{},{},{},{}",v[0],v[1],v[2],v[3],v[6]).unwrap();
                }}
            }}}
        }
        println!("Completed trial {trial}: {} verified rows", rows.len());
        pic.stop_canister(canister,None).unwrap(); pic.delete_canister(canister,None).unwrap();
    }
    let paths = ["canister/src/lib.rs", "canister/Cargo.toml", "canister/Cargo.lock", "runner/src/main.rs", "runner/Cargo.toml", "runner/Cargo.lock", "artifacts/probe.wasm"];
    let mut hashes = serde_json::Map::new();
    for path in paths { hashes.insert(path.into(), json!(hash(&std::fs::read(root.join(path)).unwrap()))); }
    let report = json!({"status":"complete","server_path":SERVER,"server_version":"pocket-ic-server 16.0.0","server_sha256":HASH,"subnet":"application; server defaults","source_revision_and_effective_tracker_configuration":"not independently recovered","sha256":hashes,"runner_sha256":hash(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),"settings":{"trials":3,"backend":{"0":"retained direct borrowing","1":"stable"},"access":{"0":"split96B header then528B payload","1":"bounded624B extent","2":"bounded624B extent with endpoint-local validated-node cache","3":"endpoint-local4KiB page cache, bounded624B copyout with header validation"},"layout":{"0":"64KiB node stride","1":"640B node stride"},"scratch":{"0":"pre-touch workspace; cost reported separately","1":"first workspace touch inside first pass"},"tree":"3 levels; fanout32; 32768 u64 key/value pairs; 1057 nodes; same lower_bound search","counter":"performance_counter(0); prep and two passes; excludes request/reply and final message charges","lookup_keys":"(i*7919+12345)%32768","scope":"each case is one independent endpoint; cache reused across the two passes only"},"rows":rows});
    std::fs::write(out.join("results.json"),serde_json::to_vec_pretty(&report).unwrap()).unwrap();
    std::fs::write(out.join("results.csv"),csv).unwrap();
}
