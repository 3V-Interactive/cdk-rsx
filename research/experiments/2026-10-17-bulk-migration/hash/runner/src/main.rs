//! Matched artifacts over the official PocketIC16 typed client.
use candid::{CandidType, Deserialize, Principal, utils::ArgumentEncoder};
use pocket_ic::{
    PocketIc, PocketIcBuilder,
    common::rest::{IcpConfig, IcpConfigFlag},
};
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    path::{Path, PathBuf},
    time::Instant,
};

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
    query: bool,
    m: &str,
    a: A,
) -> R {
    let bytes = if query {
        p.query_call(
            c,
            Principal::anonymous(),
            m,
            candid::encode_args(a).unwrap(),
        )
    } else {
        p.update_call(
            c,
            Principal::anonymous(),
            m,
            candid::encode_args(a).unwrap(),
        )
    }
    .unwrap_or_else(|e| panic!("{m}: {e:?}"));
    candid::decode_one(&bytes).unwrap_or_else(|e| panic!("decode {m}: {e:?}"))
}
fn info(p: &PocketIc, c: Principal) -> Info {
    call(p, c, true, "info", ())
}
fn memory(p: &PocketIc, c: Principal) -> Value {
    let s = p.canister_status(c, None).unwrap();
    let v: Vec<u64> = call(p, c, true, "stats", ());
    json!({"wasm_capacity_bytes":s.memory_metrics.wasm_memory_size.to_string(),"stable_capacity_bytes":s.memory_metrics.stable_memory_size.to_string(),"store":v})
}
fn verify(p: &PocketIc, c: Principal, n: u64) {
    for i in (0..n).step_by(1024) {
        let v: u64 = call(p, c, true, "verify", (i, (n - i).min(1024)));
        assert_eq!(v, (n - i).min(1024));
    }
    assert_eq!(info(p, c).len, n);
}
fn build(p: &PocketIc, c: Principal, n: u64) -> Value {
    let mut samples = Vec::new();
    let mut instructions = 0u64;
    for i in (0..n).step_by(1024) {
        let count = (n - i).min(1024);
        let v: Vec<u64> = call(p, c, false, "build", (i, count));
        assert_eq!(v[1], count);
        instructions += v[0];
        samples.push(json!({"from":i,"count":count,"body_instructions":v[0]}));
    }
    json!({"body_instruction_sum":instructions,"messages":samples})
}
fn expected(kind: u8, index: u64, revision: u32) -> Vec<u64> {
    match kind {
        0 | 2 | 4 => vec![1, index * 3 + u64::from(revision == 2)],
        1 => {
            let len = [0, 1, 63, 64, 255, 512, 1024, 2048][index as usize % 8];
            vec![
                1,
                len + u64::from(revision == 2),
                len * (index % 251) + u64::from(revision == 2),
            ]
        }
        3 => vec![1, 1, 64],
        5 => vec![1, index * 2],
        _ => unreachable!(),
    }
}
fn missing(kind: u8) -> Vec<u64> {
    vec![0; if kind == 1 || kind == 3 { 3 } else { 2 }]
}
fn expected_written(kind: u8, key: u64, value: u64) -> Vec<u64> {
    match kind {
        0 | 2 | 4 => vec![1, value],
        1 => vec![1, value, value * 0xab],
        3 => vec![1, 1, 64],
        5 => vec![1, key],
        _ => unreachable!(),
    }
}
fn ordinary(p: &PocketIc, c: Principal, n: u64, kind: u8, repeats: u64) -> Value {
    let snap = p.take_canister_snapshot(c, None, None).unwrap();
    let mut rows = Vec::new();
    for repeat in 0..repeats {
        p.load_canister_snapshot(c, None, snap.id.clone()).unwrap();
        let mut reads = Vec::new();
        for query in [true, false] {
            for count in [1u64, 32] {
                for hit in [true, false] {
                    if hit && n == 0 {
                        continue;
                    }
                    let index = n / 2;
                    let key = if hit { index * 2 } else { index * 2 + 1 };
                    let method = if query { "read" } else { "read_update" };
                    let v: Vec<u64> = call(p, c, query, method, (key, count));
                    assert_eq!(
                        &v[1..],
                        if hit {
                            expected(kind, index, 2)
                        } else {
                            missing(kind)
                        }
                    );
                    reads.push(json!({"mode":if query{"query"}else{"update_read"},"operation":if hit{"get_hit"}else{"get_miss"},"count":count,"body_instructions":v[0],"answer":&v[1..]}));
                }
            }
        }
        for count in [256u64, n] {
            let v: Vec<u64> = call(p, c, true, "scan", (count,));
            assert_eq!(v[1], n.min(count));
            if count >= n {
                assert_eq!(v[2], n * n.saturating_sub(1));
            }
            reads.push(json!({"mode":"query","operation":if count==256{"scan_256"}else{"scan_full"},"count":count,"body_instructions":v[0],"answer":&v[1..]}));
        }
        let mut mutations = Vec::new();
        for (name, remove, key, value, new_len) in [
            ("insert_gap", false, (n / 2) * 2 + 1, 513, n + 1),
            ("insert_max", false, n * 2 + 2, 513, n + 1),
            ("replace", false, (n / 2) * 2, 513, n.max(1)),
            ("replace_shrink", false, (n / 2) * 2, 1, n.max(1)),
            ("replace_grow", false, (n / 2) * 2, 2049, n.max(1)),
            ("remove", true, (n / 2) * 2, 0, n.saturating_sub(1)),
        ] {
            p.load_canister_snapshot(c, None, snap.id.clone()).unwrap();
            let instructions: u64 = call(p, c, false, "write", (remove, key, value));
            let v: Vec<u64> = call(p, c, true, "read", (key, 1u64));
            assert_eq!(
                &v[1..],
                if remove {
                    missing(kind)
                } else {
                    expected_written(kind, key, value)
                }
            );
            assert_eq!(info(p, c).len, new_len);
            mutations.push(
                json!({"operation":name,"body_instructions":instructions,"memory":memory(p,c)}),
            );
        }
        let mut batches = Vec::new();
        for count in [1u8, 4, 16, 32, 64] {
            for duplicates in [false, true] {
                p.load_canister_snapshot(c, None, snap.id.clone()).unwrap();
                let from = if duplicates { 0 } else { n };
                let v: Vec<u64> = call(p, c, false, "seed", (from, count));
                let added = if duplicates {
                    u64::from(count).saturating_sub(n)
                } else {
                    u64::from(count)
                };
                assert_eq!(v[1], added);
                assert_eq!(info(p, c).len, n + added);
                let checked: u64 = call(p, c, true, "verify", (from, u64::from(count)));
                assert_eq!(checked, u64::from(count));
                batches.push(json!({"count":count,"operation":if duplicates{if n>=u64::from(count){"batch_duplicates"}else{"batch_mixed_tiny"}}else{"batch_new"},"body_instructions":v[0],"added":added,"memory":memory(p,c)}));
            }
        }
        rows.push(json!({"repeat":repeat,"reads":reads,"mutations":mutations,"batches":batches}));
    }
    p.load_canister_snapshot(c, None, snap.id.clone()).unwrap();
    p.delete_canister_snapshot(c, None, snap.id).unwrap();
    json!(rows)
}
fn destroy(p: &PocketIc, c: Principal) {
    p.stop_canister(c, None).unwrap();
    p.delete_canister(c, None).unwrap();
}
fn install(p: &PocketIc, w: &[u8], stable: bool, kind: u8) -> Principal {
    let c = p.create_canister();
    p.add_cycles(c, 1_000_000_000_000_000);
    p.install_canister(
        c,
        w.to_vec(),
        candid::encode_args((stable, kind)).unwrap(),
        None,
    );
    assert_eq!(
        p.canister_status(c, None).unwrap().module_hash,
        Some(Sha256::digest(w).to_vec())
    );
    c
}
fn upgrade(p: &PocketIc, c: Principal, w: &[u8], default_control: bool) -> Value {
    if default_control {
        // Actual replicated messages advance rounds and drain prior install
        // debit. They leave the logical source unchanged and are outside timing.
        for _ in 0..256 {
            let _: Vec<u64> = call(p, c, false, "read_update", (0u64, 1u64));
        }
    }
    let before = info(p, c);
    let old_memory = memory(p, c);
    let old_cycles = p.cycle_balance(c);
    let now = Instant::now();
    p.upgrade_eop_canister(c, w.to_vec(), candid::encode_args(()).unwrap(), None)
        .unwrap();
    let charged = old_cycles - p.cycle_balance(c);
    let wall_ms = now.elapsed().as_millis();
    let after = info(p, c);
    assert_eq!(after.revision, 2);
    assert_eq!(
        (after.kind, after.len, after.population),
        (before.kind, before.len, before.population)
    );
    assert_eq!(after.shared_id, before.shared_id);
    if before.kind == 5 {
        assert_eq!(after.map_id, before.map_id)
    } else {
        assert_ne!(after.map_id, before.map_id)
    }
    let after_memory = memory(p, c);
    assert_eq!(after_memory["store"][4], 0);
    assert_eq!(
        p.canister_status(c, None).unwrap().module_hash,
        Some(Sha256::digest(w).to_vec())
    );
    json!({"charged_cycles":charged.to_string(),"charged_interval":"cycle_balance immediately before and after synchronous upgrade_eop_canister; no observer calls between","bind_instruction_prefix":after.startup_instructions,"wall_ms_diagnostic":wall_ms,"info_before":before,"info_after":after,"memory_before":old_memory,"memory_after":after_memory})
}
fn save(path: &Path, v: &Value) {
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(v).unwrap()).unwrap();
    std::fs::rename(tmp, path).unwrap();
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    assert!(
        a.len() == 3 || a.len() == 5,
        "artifact-dir output suite [shard-index shard-count]"
    );
    let shard = if a.len() == 5 {
        (
            a[3].parse::<usize>().unwrap(),
            a[4].parse::<usize>().unwrap(),
        )
    } else {
        (0, 1)
    };
    assert!(shard.1 > 0 && shard.0 < shard.1);
    let artifacts = PathBuf::from(&a[0]);
    let output = PathBuf::from(&a[1]);
    let suite = &a[2];
    assert!(suite == "smoke" || suite == "full" || suite == "default" || suite == "cold");
    let server = PathBuf::from(std::env::var_os("POCKET_IC_BIN").unwrap())
        .canonicalize()
        .unwrap();
    let version = std::process::Command::new(&server)
        .arg("--version")
        .output()
        .unwrap();
    assert!(version.status.success());
    assert_eq!(
        String::from_utf8_lossy(&version.stdout).trim(),
        "pocket-ic-server 16.0.0"
    );
    let builder = PocketIcBuilder::new()
        .with_application_subnet()
        .with_server_binary(server.clone());
    let pic = if suite == "default" {
        builder.build()
    } else {
        builder
            .with_icp_config(IcpConfig {
                canister_execution_rate_limiting: Some(IcpConfigFlag::Disabled),
                ..IcpConfig::default()
            })
            .build()
    };
    let names = ["v1", "baseline", "candidate"];
    let wasm = names.map(|n| std::fs::read(artifacts.join(n).join("hash.wasm")).unwrap());
    let artifact_rows = names
        .iter()
        .zip(&wasm)
        .map(|(n, w)| json!({"name":n,"bytes":w.len(),"sha256":hash(w)}))
        .collect::<Vec<_>>();
    let mut report = json!({"status":"running","suite":suite,"artifacts":artifact_rows,"pocket_ic_version":String::from_utf8_lossy(&version.stdout).trim(),"pocket_ic_sha256":hash(&std::fs::read(&server).unwrap()),"runner_source_sha256":hash(include_bytes!("main.rs")),"runner_binary_sha256":hash(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),"canister_execution_rate_limiting":if suite=="default" {"Default; 256 read-only update messages advance real rounds before each upgrade, outside measured interval"}else{"Disabled; instruction, page and memory limits unchanged"},"measurement":"performance_counter(0) delta around complete root read/write body; excludes Candid decode/reply. Bind prefix starts at post_upgrade entry and stops after conversion, activation, cleanup before ordinary binding; excludes pre_upgrade, compilation, lifecycle tail. Charged cycles are not converted to instructions.","store_fields":["logical_bytes","allocated_blocks","allocated_bytes","live_resources","retired_resources","retained_logical_bytes","stable_logical_bytes","private_slots","private_slot_bytes","pool_reserved_bytes"],"cases":[]});
    if suite == "cold" {
        // One fresh process/server handles exactly one first V2 upgrade. No
        // restore or previous V2 install can warm its replicated module set.
        assert_eq!(shard, (0, 1));
        let variant_name = std::env::var("HASH_BULK_COLD_VARIANT").unwrap();
        let variant = names.iter().position(|name| *name == variant_name).unwrap();
        assert!(variant == 1 || variant == 2);
        let kind = std::env::var("HASH_BULK_COLD_KIND")
            .unwrap()
            .parse::<u8>()
            .unwrap();
        let n = std::env::var("HASH_BULK_COLD_POPULATION")
            .unwrap()
            .parse::<u64>()
            .unwrap();
        let trial = std::env::var("HASH_BULK_COLD_TRIAL")
            .unwrap()
            .parse::<u32>()
            .unwrap();
        let stable = std::env::var("HASH_BULK_COLD_STABLE").unwrap() == "1";
        report["cold_control"] = json!({"variant":variant_name,"stable":stable,"kind":kind,"population":n,"trial":trial,"fresh_process_server":true,"previous_v2_installations":0,"snapshot_restores_before_upgrade":0});
        let c = install(&pic, &wasm[0], stable, kind);
        let source_build = build(&pic, c, n);
        verify(&pic, c, n);
        let conversion = upgrade(&pic, c, &wasm[variant], false);
        verify(&pic, c, n);
        let operations = ordinary(&pic, c, n, kind, 1);
        report["cases"].as_array_mut().unwrap().push(json!({"path":"migration","variant":variant_name,"placement":if stable{"stable"}else{"retained"},"kind":kind,"population":n,"trial":trial,"source_build":source_build,"upgrade":conversion,"operations":operations,"verification_all_entries":true}));
        destroy(&pic, c);
        report["status"] = json!("complete");
        save(&output, &report);
        return;
    }
    let mut matrix = Vec::new();
    if suite == "default" {
        for stable in [false, true] {
            for kind in [0u8, 1] {
                matrix.push((stable, kind, 100u64, 0));
            }
        }
    } else if suite == "smoke" {
        for stable in [false, true] {
            for kind in [0u8, 1, 5] {
                for n in [0u64, 1, 100] {
                    matrix.push((stable, kind, n, 0));
                }
            }
        }
    } else {
        for stable in [false, true] {
            for kind in 0u8..6 {
                let ns: &[u64] = if kind == 4 {
                    &[100, 1000]
                } else {
                    &[100, 10_000, 100_000]
                };
                for &n in ns {
                    for trial in 0..3 {
                        matrix.push((stable, kind, n, trial));
                    }
                }
            }
            for kind in [0u8, 1, 5] {
                for n in [0u64, 1, 32] {
                    matrix.push((stable, kind, n, 0));
                }
            }
        }
    }
    report["matrix_cohorts_total"] = json!(matrix.len());
    report["shard"] = json!({"index":shard.0,"count":shard.1});
    report["selected_cohorts"] = json!(
        matrix
            .iter()
            .enumerate()
            .filter(|(i, _)| i % shard.1 == shard.0)
            .map(|(_, row)| row)
            .collect::<Vec<_>>()
    );
    for (_, (stable, kind, n, trial)) in matrix
        .into_iter()
        .enumerate()
        .filter(|(i, _)| i % shard.1 == shard.0)
    {
        eprintln!("cohort stable={stable} kind={kind} n={n} trial={trial}");
        let c = install(&pic, &wasm[0], stable, kind);
        let source_build = build(&pic, c, n);
        verify(&pic, c, n);
        let source = pic.take_canister_snapshot(c, None, None).unwrap();
        for variant in 1..=2 {
            pic.load_canister_snapshot(c, None, source.id.clone())
                .unwrap();
            let conversion = upgrade(&pic, c, &wasm[variant], suite == "default");
            verify(&pic, c, n);
            let operations = ordinary(&pic, c, n, kind, 1);
            let row = json!({"path":"migration","variant":names[variant],"placement":if stable{"stable"}else{"retained"},"kind":kind,"population":n,"trial":trial,"source_build":source_build,"upgrade":conversion,"operations":operations,"verification_all_entries":true});
            report["cases"].as_array_mut().unwrap().push(row);
            save(&output, &report);
        }
        pic.delete_canister_snapshot(c, None, source.id).unwrap();
        destroy(&pic, c);
        for variant in 1..=2 {
            let c = install(&pic, &wasm[variant], stable, kind);
            let construction = build(&pic, c, n);
            verify(&pic, c, n);
            let before = memory(&pic, c);
            let operations = ordinary(&pic, c, n, kind, 1);
            report["cases"].as_array_mut().unwrap().push(json!({"path":"fresh","variant":names[variant],"placement":if stable{"stable"}else{"retained"},"kind":kind,"population":n,"trial":trial,"build":construction,"memory_after_build":before,"operations":operations,"verification_all_entries":true}));
            save(&output, &report);
            destroy(&pic, c);
        }
    }
    report["status"] = json!("complete");
    save(&output, &report);
}
