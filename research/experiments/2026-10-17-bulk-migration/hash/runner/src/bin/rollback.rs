use candid::{CandidType, Deserialize, Principal, utils::ArgumentEncoder};
use pocket_ic::{
    PocketIc, PocketIcBuilder,
    common::rest::{IcpConfig, IcpConfigFlag},
};
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize, Serialize)]
struct Info {
    revision: u32,
    kind: u8,
    population: u64,
    len: u64,
    map_id: Vec<u8>,
    shared_id: Vec<u8>,
    startup_instructions: u64,
}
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
    json!({"module_sha256":s.module_hash,"wasm_capacity_bytes":s.memory_metrics.wasm_memory_size.to_string(),"stable_capacity_bytes":s.memory_metrics.stable_memory_size.to_string(),"store":stats})
}
fn verify(p: &PocketIc, c: Principal, n: u64) {
    for from in (0..n).step_by(1024) {
        let count = (n - from).min(1024);
        let got: u64 = call(p, c, true, "verify", (from, count));
        assert_eq!(got, count);
    }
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
        for kind in [0u8, 1, 3] {
            for n in [100u64, 10_000] {
                let c = p.create_canister();
                p.add_cycles(c, 1_000_000_000_000_000);
                p.install_canister(
                    c,
                    wasm[0].clone(),
                    candid::encode_args((stable, kind)).unwrap(),
                    None,
                );
                for from in (0..n).step_by(1024) {
                    let count = (n - from).min(1024);
                    let got: Vec<u64> = call(&p, c, false, "build", (from, count));
                    assert_eq!(got[1], count);
                }
                verify(&p, c, n);
                let before: Info = call(&p, c, true, "info", ());
                let old_memory = memory(&p, c);
                let cycles = p.cycle_balance(c);
                let rejected = p
                    .upgrade_eop_canister(
                        c,
                        wasm[1].clone(),
                        candid::encode_args(()).unwrap(),
                        None,
                    )
                    .expect_err("post-conversion startup trap must reject");
                let charged = cycles - p.cycle_balance(c);
                assert!(
                    rejected
                        .reject_message
                        .contains("intentional hash failure after complete conversion and cleanup")
                );
                let after: Info = call(&p, c, true, "info", ());
                assert_eq!(after, before);
                assert_eq!(memory(&p, c), old_memory);
                verify(&p, c, n);
                let inserted: Vec<u64> = call(&p, c, false, "seed", (n, 1u8));
                assert_eq!(inserted[1], 1);
                verify(&p, c, n + 1);
                rows.push(json!({"placement":if stable{"stable"}else{"retained"},"kind":kind,"population":n,"charged_cycles":charged.to_string(),"rejection":rejected,"before":before,"memory":old_memory,"exact_root_resources_backing_and_v1_executable_restored":true,"v1_followup_insert_and_all_values_verified":true}));
                p.stop_canister(c, None).unwrap();
                p.delete_canister(c, None).unwrap();
            }
        }
    }
    let j = json!({"status":"complete","failure_boundary":"root bind immediately after complete conversion/activation/source cleanup; native encoder failure covers in-flight batch rejection separately","runner_source_sha256":hash(include_bytes!("rollback.rs")),"runner_binary_sha256":hash(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),"server_sha256":hash(&std::fs::read(server).unwrap()),"artifacts":wasm.iter().map(|w|json!({"bytes":w.len(),"sha256":hash(w)})).collect::<Vec<_>>(),"rows":rows});
    std::fs::write(out, serde_json::to_vec_pretty(&j).unwrap()).unwrap();
}
