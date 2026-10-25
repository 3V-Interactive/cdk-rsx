use candid::{CandidType, Deserialize, Principal, utils::ArgumentEncoder};
use pocket_ic::{
    PocketIc, PocketIcBuilder,
    common::rest::{IcpConfig, IcpConfigFlag},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn call<R: CandidType + for<'de> Deserialize<'de>, A: ArgumentEncoder>(
    p: &PocketIc,
    c: Principal,
    q: bool,
    m: &str,
    a: A,
) -> R {
    let a = candid::encode_args(a).unwrap();
    let b = if q {
        p.query_call(c, Principal::anonymous(), m, a)
    } else {
        p.update_call(c, Principal::anonymous(), m, a)
    }
    .unwrap();
    candid::decode_one(&b).unwrap()
}
fn memory(p: &PocketIc, c: Principal) -> Value {
    let s = p.canister_status(c, None).unwrap();
    let stats: Vec<u64> = call(p, c, true, "stats", ());
    json!({"wasm_capacity_bytes":s.memory_metrics.wasm_memory_size.to_string(),"stable_capacity_bytes":s.memory_metrics.stable_memory_size.to_string(),"store":stats})
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    assert_eq!(a.len(), 3);
    let paths = [PathBuf::from(&a[0]), PathBuf::from(&a[1])];
    let out = PathBuf::from(&a[2]);
    let wasm = paths.map(|p| std::fs::read(p).unwrap());
    let server = PathBuf::from(std::env::var_os("POCKET_IC_BIN").unwrap())
        .canonicalize()
        .unwrap();
    let p = PocketIcBuilder::new()
        .with_application_subnet()
        .with_icp_config(IcpConfig {
            canister_execution_rate_limiting: Some(IcpConfigFlag::Disabled),
            ..IcpConfig::default()
        })
        .with_server_binary(server.clone())
        .build();
    let mut rows = Vec::new();
    for stable in [false, true] {
        for trial in 0..3 {
            for (variant, w) in ["successive", "batch"].into_iter().zip(&wasm) {
                let c = p.create_canister();
                p.add_cycles(c, 1_000_000_000_000_000);
                p.install_canister(c, w.clone(), candid::encode_args((stable,)).unwrap(), None);
                assert_eq!(
                    p.canister_status(c, None).unwrap().module_hash,
                    Some(Sha256::digest(w).to_vec())
                );
                let before = memory(&p, c);
                let rejection = p
                    .update_call(
                        c,
                        Principal::anonymous(),
                        "fill_then_trap",
                        candid::encode_args(()).unwrap(),
                    )
                    .expect_err("intentional trap must roll back all64 allocations");
                assert!(
                    rejection
                        .reject_message
                        .contains("intentional wide batch trap")
                );
                let len: u64 = call(&p, c, true, "len", ());
                assert_eq!(len, 0);
                assert_eq!(memory(&p, c), before);
                let first: Vec<u64> = call(&p, c, false, "fill", ());
                assert_eq!(first[1], 64);
                let answer: Vec<u64> = call(&p, c, true, "verify", ());
                assert_eq!(answer, vec![64, 64 * 512, 64 * 4096]);
                let populated = memory(&p, c);
                let duplicate: Vec<u64> = call(&p, c, false, "fill", ());
                assert_eq!(duplicate[1], 0);
                let answer: Vec<u64> = call(&p, c, true, "verify", ());
                assert_eq!(answer, vec![64, 64 * 512, 64 * 4096]);
                let set_first: Vec<u64> = call(&p, c, false, "fill_set", ());
                assert_eq!(set_first[1], 64);
                let verified: u64 = call(&p, c, true, "verify_set", ());
                assert_eq!(verified, 64);
                let set_duplicate: Vec<u64> = call(&p, c, false, "fill_set", ());
                assert_eq!(set_duplicate[1], 0);
                let verified: u64 = call(&p, c, true, "verify_set", ());
                assert_eq!(verified, 64);
                rows.push(json!({"variant":variant,"placement":if stable{"stable"}else{"retained"},"trial":trial,"first_body_instructions":first[0],"duplicate_body_instructions":duplicate[0],"external_hashset_first_body_instructions":set_first[0],"external_hashset_duplicate_body_instructions":set_duplicate[0],"all_key_value_bytes_verified":true,"whole_message_rollback":true,"memory_before":before,"memory_after":populated}));
                p.stop_canister(c, None).unwrap();
                p.delete_canister(c, None).unwrap();
            }
        }
    }
    let j = json!({"status":"complete","sdk":"final selected Hash runtime; bothAPIcontrols sameSDK","input_rust_bytes":64*(512+4096),"input":"owned[([u8;512],[u8;4096]);64] through boundmodule getter andscopedmethod","client":"pocket-ic=16.0.0 typedCandid","runner_source_sha256":hash(include_bytes!("wide.rs")),"runner_binary_sha256":hash(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),"server_sha256":hash(&std::fs::read(server).unwrap()),"artifacts":wasm.iter().map(|w|json!({"bytes":w.len(),"sha256":hash(w)})).collect::<Vec<_>>(),"rows":rows});
    std::fs::write(out, serde_json::to_vec_pretty(&j).unwrap()).unwrap();
}
