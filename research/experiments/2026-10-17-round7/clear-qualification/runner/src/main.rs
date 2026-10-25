//! Actual IC qualification for selected collection allocation, inline values and bounded clear.
mod clear;
mod hash_inline;
mod packed;
mod radix_links;
use candid::{CandidType, Deserialize, Principal, utils::ArgumentEncoder};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn verify(root: &Path, path: &Path) -> Value {
    let manifest: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    assert!(!manifest.as_object().unwrap().is_empty());
    for (relative, expected) in manifest.as_object().unwrap() {
        assert_eq!(
            digest(&std::fs::read(root.join(relative)).unwrap()),
            expected.as_str().unwrap(),
            "changed qualification source or artifact: {relative}"
        );
    }
    manifest
}

fn query<R: CandidType + for<'de> Deserialize<'de>, A: ArgumentEncoder>(
    pic: &PocketIc,
    cid: Principal,
    method: &str,
    args: A,
) -> R {
    let reply = pic
        .query_call(
            cid,
            Principal::anonymous(),
            method,
            candid::encode_args(args).unwrap(),
        )
        .unwrap_or_else(|error| panic!("query {method}: {error:?}"));
    candid::decode_one(&reply).unwrap()
}

fn update<R: CandidType + for<'de> Deserialize<'de>, A: ArgumentEncoder>(
    pic: &PocketIc,
    cid: Principal,
    method: &str,
    args: A,
) -> R {
    let reply = pic
        .update_call(
            cid,
            Principal::anonymous(),
            method,
            candid::encode_args(args).unwrap(),
        )
        .unwrap_or_else(|error| panic!("update {method}: {error:?}"));
    candid::decode_one(&reply).unwrap()
}

fn update_unit<A: ArgumentEncoder>(pic: &PocketIc, cid: Principal, method: &str, args: A) {
    let reply = pic
        .update_call(
            cid,
            Principal::anonymous(),
            method,
            candid::encode_args(args).unwrap(),
        )
        .unwrap_or_else(|e| panic!("{method}: {e:?}"));
    candid::decode_args::<()>(&reply).unwrap();
}

fn memory(pic: &PocketIc, cid: Principal) -> Value {
    let status = pic.canister_status(cid, None).unwrap();
    let state: Vec<u64> = query(pic, cid, "verify", ());
    let stats: Vec<u64> = query(pic, cid, "stats", ());
    assert_eq!(stats.len(), 10);
    json!({
        "wasm_capacity_bytes": status.memory_metrics.wasm_memory_size.0.to_string().parse::<u64>().unwrap(),
        "stable_capacity_bytes": status.memory_metrics.stable_memory_size.0.to_string().parse::<u64>().unwrap(),
        "state": state, "stats": stats,
    })
}

fn reclaim(pic: &PocketIc, cid: Principal) {
    for _ in 0..1024 {
        let work: u64 = update(pic, cid, "reclaim", ());
        assert!(work <= 13);
        if work == 0 {
            let stats: Vec<u64> = query(pic, cid, "stats", ());
            assert_eq!(stats[7], 0, "retired resources remain");
            return;
        }
    }
    panic!("bounded fixture reclamation did not finish");
}

fn main() {
    let root = PathBuf::from(std::env::var_os("RSX_REPOSITORY").unwrap())
        .canonicalize()
        .unwrap();
    let out = PathBuf::from(std::env::var_os("RSX_COLLECTION_QUALIFICATION_OUT").unwrap())
        .canonicalize()
        .unwrap();
    assert!(out.starts_with(root.join("research/artifacts")));
    let args: Vec<_> = std::env::args().skip(1).collect();
    assert_eq!(args.len(), 2);
    let placement = &args[1];
    assert!(["retained", "stable"].contains(&placement.as_str()));
    assert_eq!(args[0], "pooling");
    let stable = u64::from(placement == "stable");
    let label = format!("pooling-{placement}");
    let sources = verify(&root, &out.join("sources.json"));
    let artifacts = verify(&root, &out.join("artifacts.json"));
    let server = PathBuf::from(std::env::var_os("POCKET_IC_BIN").unwrap())
        .canonicalize()
        .unwrap();
    let version = std::process::Command::new(&server)
        .arg("--version")
        .output()
        .unwrap();
    assert!(version.status.success());
    let version = String::from_utf8(version.stdout).unwrap();
    assert_eq!(version.trim(), "pocket-ic-server 16.0.0");
    let server_hash = digest(&std::fs::read(&server).unwrap());
    let wasm = std::fs::read(out.join(format!("wasm/{label}.wasm"))).unwrap();
    let profile: Value = serde_json::from_slice(
        &std::fs::read(out.join(format!("wasm/{label}.memory.json"))).unwrap(),
    )
    .unwrap();
    assert_eq!(profile["memory64"], true);
    assert_eq!(profile["pointer_width"], 64);
    assert_eq!(profile["address_limit"], 6u64 * 1024 * 1024 * 1024);
    let pic = PocketIcBuilder::new()
        .with_application_subnet()
        .with_server_binary(server)
        .build();
    let cid = pic.create_canister();
    pic.add_cycles(cid, 100_000_000_000_000);
    pic.install_canister(cid, wasm.clone(), candid::encode_args(()).unwrap(), None);
    assert_eq!(
        pic.canister_status(cid, None).unwrap().module_hash,
        Some(Sha256::digest(&wasm).to_vec())
    );
    let initial = memory(&pic, cid);
    update_unit(&pic, cid, "prepare", ());
    assert_eq!(
        query::<Vec<u64>, _>(&pic, cid, "verify", ()),
        [1, 1, 1025, 1, 2, 1, 11, 22, stable]
    );
    let ordinary_stats: Vec<u64> = query(&pic, cid, "stats", ());
    let mut transitions = Vec::new();
    for (size, revision) in [(1024u64, 2u8), (1025, 3), (256, 4), (2048, 5), (2049, 6)] {
        update_unit(&pic, cid, "replace", (size, revision));
        assert_eq!(
            query::<Vec<u64>, _>(&pic, cid, "verify", ()),
            [1, 1, size, u64::from(revision), 2, 1, 11, 22, stable]
        );
        let stats: Vec<u64> = query(&pic, cid, "stats", ());
        assert_eq!(stats[0], ordinary_stats[0] + u64::from(size <= 1024));
        assert_eq!(
            stats[1],
            ordinary_stats[1]
                + if size <= 1024 {
                    size.next_power_of_two().max(64)
                } else {
                    0
                }
        );
        transitions
            .push(json!({"encoded_bytes":size,"revision":revision,"memory":memory(&pic,cid)}));
    }
    let before_trap = memory(&pic, cid);
    let stable_before_trap = pic.get_stable_memory(cid);
    let reject = pic
        .update_call(
            cid,
            Principal::anonymous(),
            "transition_trap",
            candid::encode_args(()).unwrap(),
        )
        .expect_err("ownership replacement must trap");
    assert!(
        reject
            .reject_message
            .contains("intentional pooled-value transition rollback"),
        "{reject:?}"
    );
    assert_eq!(
        memory(&pic, cid),
        before_trap,
        "trap changed logical values, ownership, Store counters or capacities"
    );
    assert_eq!(
        pic.get_stable_memory(cid),
        stable_before_trap,
        "trap changed stable image"
    );
    update_unit(&pic, cid, "transition", ());
    let transitioned: Vec<u64> = query(&pic, cid, "verify", ());
    assert_eq!(transitioned, [2, 2, 256, 10, 0, 5, 0, 22, stable]);
    reclaim(&pic, cid);
    assert_eq!(query::<Vec<u64>, _>(&pic, cid, "verify", ()), transitioned);
    let before_reopen = memory(&pic, cid);
    let stable_before_reopen = pic.get_stable_memory(cid);
    for _ in 0..64 {
        pic.tick();
    }
    pic.upgrade_eop_canister(cid, wasm.clone(), candid::encode_args(()).unwrap(), None)
        .expect("same-contract KEEP upgrade");
    assert_eq!(
        pic.canister_status(cid, None).unwrap().module_hash,
        Some(Sha256::digest(&wasm).to_vec())
    );
    assert_eq!(query::<Vec<u64>, _>(&pic, cid, "verify", ()), transitioned);
    assert_eq!(memory(&pic, cid)["stats"], before_reopen["stats"]);
    assert_eq!(pic.get_stable_memory(cid), stable_before_reopen);
    assert_eq!(update::<u64, _>(&pic, cid, "clear", ()), 1);
    assert_eq!(
        query::<Vec<u64>, _>(&pic, cid, "verify", ()),
        [2, 1, 256, 10, 0, 3, 0, 22, stable]
    );
    assert_eq!(update::<u64, _>(&pic, cid, "clear", ()), 1);
    assert_eq!(
        query::<Vec<u64>, _>(&pic, cid, "verify", ()),
        [3, 0, 0, 0, 0, 1, 0, 22, stable]
    );
    reclaim(&pic, cid);
    let empty = memory(&pic, cid);
    assert_eq!(empty["stats"][0], initial["stats"][0]);
    assert_eq!(empty["stats"][1], initial["stats"][1]);
    let hash_geometry: Vec<u64> = update(&pic, cid, "hash_geometry", ());
    assert_eq!(hash_geometry, [191, 191, 191]);
    reclaim(&pic, cid);
    let final_memory = memory(&pic, cid);
    assert_eq!(final_memory["state"], empty["state"]);
    assert_eq!(final_memory["stats"][0], empty["stats"][0]);
    assert_eq!(final_memory["stats"][1], empty["stats"][1]);
    // Inline profiles use the same three keys, making structural slots equal.
    let mut inline_insertions = Vec::new();
    let mut slot_deltas = Vec::new();
    let mut counts = vec![0u64; 4];
    assert_eq!(query::<Vec<u64>, _>(&pic, cid, "inline_verify", ()), counts);
    for kind in 0..4u8 {
        let before: Vec<u64> = query(&pic, cid, "stats", ());
        let inserted: Vec<u64> = update(&pic, cid, "inline_insert", (kind,));
        assert_eq!(inserted, [u64::from(kind), 3]);
        counts[usize::from(kind)] = 3;
        assert_eq!(query::<Vec<u64>, _>(&pic, cid, "inline_verify", ()), counts);
        let after: Vec<u64> = query(&pic, cid, "stats", ());
        let slots = after[0].checked_sub(before[0]).unwrap();
        let bytes = after[1].checked_sub(before[1]).unwrap();
        slot_deltas.push(slots);
        inline_insertions
            .push(json!({"kind":kind,"private_slots":slots,"private_slot_bytes":bytes}));
    }
    assert!(slot_deltas[0] > 0);
    assert_eq!(slot_deltas[0], slot_deltas[1]);
    assert_eq!(slot_deltas[2], slot_deltas[0] + 3);
    assert_eq!(slot_deltas[3], slot_deltas[0] + 3);
    let inline_stats_before: Vec<u64> = query(&pic, cid, "stats", ());
    let inline_stable_before = pic.get_stable_memory(cid);
    for _ in 0..64 {
        pic.tick();
    }
    pic.upgrade_eop_canister(cid, wasm.clone(), candid::encode_args(()).unwrap(), None)
        .expect("inline-profile same-contract KEEP");
    assert_eq!(query::<Vec<u64>, _>(&pic, cid, "inline_verify", ()), counts);
    assert_eq!(
        query::<Vec<u64>, _>(&pic, cid, "stats", ()),
        inline_stats_before
    );
    assert_eq!(pic.get_stable_memory(cid), inline_stable_before);
    for kind in 0..4u8 {
        for remaining in (0..3u64).rev() {
            let cleared: Vec<u64> = update(&pic, cid, "inline_clear", (kind,));
            assert_eq!(cleared, [u64::from(kind), 1, remaining]);
            counts[usize::from(kind)] = remaining;
            assert_eq!(query::<Vec<u64>, _>(&pic, cid, "inline_verify", ()), counts);
        }
    }
    reclaim(&pic, cid);
    let after_inline = memory(&pic, cid);
    assert_eq!(after_inline["state"], final_memory["state"]);
    assert_eq!(after_inline["stats"][0], final_memory["stats"][0]);
    assert_eq!(after_inline["stats"][1], final_memory["stats"][1]);
    let bounded_clear = clear::run(&pic, cid, &wasm);
    let after_clear = memory(&pic, cid);
    assert_eq!(after_clear["state"], after_inline["state"]);
    assert_eq!(after_clear["stats"][0], after_inline["stats"][0]);
    assert_eq!(after_clear["stats"][1], after_inline["stats"][1]);
    let packed_leaf = packed::run(&pic, cid, &wasm);
    let radix_parent_links = radix_links::run(&pic, cid, &wasm);
    let hash_inline = hash_inline::run(&pic, cid, &wasm);
    let after_targeted = memory(&pic, cid);
    assert_eq!(after_targeted["state"], after_clear["state"]);
    assert_eq!(after_targeted["stats"][0], after_clear["stats"][0]);
    assert_eq!(after_targeted["stats"][1], after_clear["stats"][1]);
    verify(&root, &out.join("sources.json"));
    verify(&root, &out.join("artifacts.json"));
    let report = json!({
        "status":"complete", "kind":"pooling", "placement":placement, "canister_id":cid.to_text(),
        "provenance_checked_before_execution_and_report":true,
        "provenance":{"sources":sources,"artifacts":artifacts,"pocketic_version":version.trim(),
            "pocketic_sha256":server_hash,"runner_sha256":digest(&std::fs::read(std::env::current_exe().unwrap()).unwrap())},
        "initial":initial, "transitions":transitions,
        "trap":{"before":before_trap,"stable_image_bytes":stable_before_trap.len(),"stable_image_sha256":digest(&stable_before_trap),
            "expected_reject":reject.reject_message,"retry_state":transitioned},
        "upgrade":{"same_artifact_and_contract":true,"sdk_binding_reload":true,"persisted_edge_payloads":true,
            "before":before_reopen,"stable_image_sha256":digest(&stable_before_reopen)},
        "hash_geometry":{"inserted_cleared_refilled":hash_geometry,"temporary_resources_only":true,
            "directed_root_and_private_parent_growth_control":true,"selected_hash_geometry":"compiled Hash profile",
            "nonempty_physical_shrink_claimed":false},
        "inline_profiles":{"types":["unit","fixed16","fixed17","variable16"],
            "identical_keys":["","a","ab"],"insertions":inline_insertions,
            "same_contract_keep":true,"exact_payloads_and_zero_terminal_presence":true,
            "pre_keep_stats":inline_stats_before,"stable_image_sha256":digest(&inline_stable_before),
            "bounded_clear_budget":1,"final":after_inline},
        "before_inline":final_memory, "before_clear":after_inline,
        "bounded_clear":bounded_clear, "after_clear":after_clear,
        "packed_leaf":packed_leaf,"radix_parent_links":radix_parent_links,"hash_inline":hash_inline,
        "final":after_targeted, "qualification_not_performance_comparison":true,
        "retained_payload_evidence":"logical values, reference counts and Store counters; not a full Wasm image",
    });
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(out.join(format!("{label}.json")))
        .unwrap();
    file.write_all(&serde_json::to_vec_pretty(&report).unwrap())
        .unwrap();
    file.write_all(b"\n").unwrap();
    println!(
        "PASS {label}: ownership, inline/pool boundaries, full-batch clear, packed Map, Radix parent-link and inline Hash rollback/retry/KEEP"
    );
}
