//! Matched clear/delete/churn diagnostics for a populated native HashMap.
use candid::{CandidType, Deserialize, Principal, utils::ArgumentEncoder};
use pocket_ic::{PocketIc, PocketIcBuilder};
use retained_native_protocol::{Kind, Operation, Request, Sample, State, population, value};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::path::PathBuf;
fn call<T: CandidType + for<'de> Deserialize<'de>>(pic: &PocketIc, cid: Principal, method: &str, args: impl ArgumentEncoder, update: bool) -> T {
    let args = candid::encode_args(args).unwrap();
    let bytes = if update { pic.update_call(cid, Principal::anonymous(), method, args) } else { pic.query_call(cid, Principal::anonymous(), method, args) }.unwrap();
    candid::decode_one(&bytes).unwrap()
}
fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    assert_eq!(args.len(), 2, "v1 Wasm, output JSON");
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..").canonicalize().unwrap();
    let wasm = std::fs::read(&args[0]).unwrap();
    let pic = PocketIcBuilder::new().with_application_subnet().with_server_binary(repo.join("ver1/tmp/pocketic16/pocket-ic").canonicalize().unwrap()).build();
    let cid = pic.create_canister();
    pic.add_cycles(cid, 1_000_000_000_000_000);
    pic.install_canister(cid, wasm.clone(), candid::encode_args(()).unwrap(), None);
    call::<()>(&pic, cid, "benchmark_warmup", (), true);
    let population = population(100_000);
    for keys in population.chunks(1024) {
        let got: Sample = call(&pic, cid, "measure", (Request { kind: Kind::NativeHash, operation: Operation::Insert, keys: keys.to_vec(), repeat: 1 },), true);
        assert_eq!(got.outcome.found, keys.len() as u64);
    }
    let saved = pic.take_canister_snapshot(cid, None, None).unwrap();
    let mut rows = Vec::new();
    let cases: [(&str, u8, Vec<u64>); 4] = [("clear-100000", 0, vec![]), ("delete-one", 1, vec![100_000]), ("delete-far-128", 1, (0..128).map(|i| 2*(i*100_000/128)).collect()), ("churn-far-128", 2, (0..128).map(|i| 2*(i*100_000/128)).collect())];
    for trial in 1..=3 {
        for (name, operation, keys) in &cases {
            pic.load_canister_snapshot(cid, None, saved.id.clone()).unwrap();
            let before: State = call(&pic, cid, "state", (Kind::NativeHash,), false);
            let warm_before = pic.cycle_balance(cid);
            call::<()>(&pic, cid, "benchmark_warmup", (), true);
            let warm_after = pic.cycle_balance(cid);
            let response = pic.update_call(cid, Principal::anonymous(), "hash_mutation", candid::encode_args((*operation, keys.clone())).unwrap()).unwrap();
            let (body, hot, count): (u64,u64,u64) = candid::decode_args(&response).unwrap();
            let balance_after = pic.cycle_balance(cid);
            let after: State = call(&pic, cid, "state", (Kind::NativeHash,), false);
            let removed = if *operation == 0 { 100_000 } else { keys.len() as u64 };
            assert_eq!(count, removed);
            assert_eq!(after.length, if *operation == 2 { 100_000 } else { 100_000 - removed });
            // Verify every original key after the timed operation, including all
            // cleared tiles and untouched entries after backward-shift deletion.
            for chunk in population.chunks(1024) {
                let expected: Vec<_> = chunk.iter().map(|k| if *operation == 0 || (*operation == 1 && keys.contains(k)) { None } else { Some(value(*k)) }).collect();
                call::<()>(&pic, cid, "verify_exact", (Kind::NativeHash, chunk.to_vec(), expected), false);
            }
            assert_eq!(before.counters, after.counters, "mutations retain existing capacity");
            rows.push(json!({"case":name,"trial":trial,"body":body,"hot":hot,"count":count,"cycle_balance_before":warm_after.to_string(),"cycle_balance_after":balance_after.to_string(),"observed_cycle_debit":(warm_after-balance_after).to_string(),"execution_warmup":{"method":"benchmark_warmup","calls":1,"cycle_balance_before":warm_before.to_string(),"cycle_balance_after":warm_after.to_string(),"observed_cycle_debit":(warm_before-warm_after).to_string()},"before":before,"after":after,"all_entries_verified":true}));
        }
    }
    std::fs::write(&args[1], serde_json::to_vec_pretty(&json!({"status":"passed","wasm_sha256":format!("{:x}",Sha256::digest(&wasm)),"rows":rows})).unwrap()).unwrap();
}
