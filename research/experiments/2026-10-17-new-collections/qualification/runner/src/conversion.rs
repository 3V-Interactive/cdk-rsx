//! Public typed root conversion through the SDK's actual IC upgrade hooks.
use super::{digest, query, stable_evidence, verify};
use candid::{Principal, utils::ArgumentEncoder};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

fn update_unit<A: ArgumentEncoder>(pic: &PocketIc, cid: Principal, method: &str, args: A) {
    let bytes = pic
        .update_call(
            cid,
            Principal::anonymous(),
            method,
            candid::encode_args(args).unwrap(),
        )
        .unwrap_or_else(|error| panic!("{method}: {error:?}"));
    candid::decode_args::<()>(&bytes).unwrap();
}

fn ordered(
    pic: &PocketIc,
    cid: Principal,
    revision: u64,
    seed: Option<u64>,
    stable: bool,
) -> Value {
    let mut expected: std::collections::BTreeMap<u64, u64> = (0..31)
        .map(|index| index * 2)
        .filter(|key| *key != 20)
        .map(|key| (key, key * 3 + 7))
        .collect();
    if let Some(seed) = seed {
        expected.insert(22, 9000 + seed);
        expected.insert(1, 8000 + seed);
    }
    let expected: Vec<_> = expected
        .into_iter()
        .map(|(key, value)| (key, value, if revision == 2 { value + 1000 } else { 0 }))
        .collect();
    let values: Vec<(u64, u64, u64)> = query(pic, cid, "ordered_values", ());
    assert_eq!(values, expected);
    let profile: Vec<u64> = query(pic, cid, "ordered_profile", ());
    let (object, wire) = if revision == 1 { (8, 28) } else { (16, 44) };
    assert_eq!(
        profile,
        [object, wire, expected.len() as u64, u64::from(stable)]
    );
    assert_ne!(
        profile[0], profile[1],
        "object and canonical bytes must differ"
    );
    json!({"revision":revision,"seed":seed,"profile":profile,"values":values})
}

fn capacities(pic: &PocketIc, cid: Principal) -> Value {
    let status = pic.canister_status(cid, None).unwrap();
    json!({
        "wasm_bytes":status.memory_metrics.wasm_memory_size.0.to_string().parse::<u64>().unwrap(),
        "stable_bytes":status.memory_metrics.stable_memory_size.0.to_string().parse::<u64>().unwrap(),
    })
}

fn ordered_trap(pic: &PocketIc, cid: Principal, seed: u64) -> String {
    let rejection = pic
        .update_call(
            cid,
            Principal::anonymous(),
            "ordered_mutate_trap",
            candid::encode_args((seed,)).unwrap(),
        )
        .expect_err("ordered object mutation must trap");
    assert!(
        rejection
            .reject_message
            .contains("intentional ordered object rollback")
    );
    rejection.reject_message
}

fn upgrade(pic: &PocketIc, cid: Principal, wasm: &[u8]) {
    // Preserve the IC install-code debit policy while allowing repeated tests.
    for _ in 0..64 {
        pic.tick();
    }
    pic.upgrade_eop_canister(cid, wasm.to_vec(), candid::encode_args(()).unwrap(), None)
        .expect("typed conversion keep-memory upgrade");
    assert_eq!(
        pic.canister_status(cid, None).unwrap().module_hash,
        Some(Sha256::digest(wasm).to_vec())
    );
}

pub(super) fn run(root: &Path, out: &Path, placement: &str) {
    assert!(["retained", "stable"].contains(&placement));
    let sources = verify(root, &out.join("sources.json"));
    let artifacts = verify(root, &out.join("artifacts.json"));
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
    let mut wasms = Vec::new();
    for revision in [1, 2] {
        let profile: Value = serde_json::from_slice(
            &std::fs::read(out.join(format!(
                "wasm/conversion-{placement}-v{revision}.memory.json"
            )))
            .unwrap(),
        )
        .unwrap();
        assert_eq!(profile["memory64"], true);
        assert_eq!(profile["pointer_width"], 64);
        assert_eq!(profile["address_limit"], 6u64 * 1024 * 1024 * 1024);
        wasms.push(
            std::fs::read(out.join(format!("wasm/conversion-{placement}-v{revision}.wasm")))
                .unwrap(),
        );
    }
    assert_ne!(
        digest(&wasms[0]),
        digest(&wasms[1]),
        "conversion must install a changed binary"
    );
    let pic = PocketIcBuilder::new()
        .with_application_subnet()
        .with_server_binary(server)
        .build();
    let cid = pic.create_canister();
    pic.add_cycles(cid, 100_000_000_000_000);
    pic.install_canister(
        cid,
        wasms[0].clone(),
        candid::encode_args(()).unwrap(),
        None,
    );
    assert_eq!(
        pic.canister_status(cid, None).unwrap().module_hash,
        Some(Sha256::digest(&wasms[0]).to_vec())
    );
    assert_eq!(query::<u32, _>(&pic, cid, "build_revision", ()), 1);
    assert_eq!(
        query::<bool, _>(&pic, cid, "placement_is_stable", ()),
        placement == "stable"
    );
    update_unit(&pic, cid, "populate", ());
    let before: Vec<u64> = query(&pic, cid, "verify", ());
    assert_eq!(before, [1, 65, 5, 6695, 906, 0, 0]);
    update_unit(&pic, cid, "ordered_prepare", ());
    let ordered_prepared = ordered(&pic, cid, 1, None, placement == "stable");
    let v1_before_trap_stable = pic.get_stable_memory(cid);
    let v1_before_trap_capacity = capacities(&pic, cid);
    let v1_rejection = ordered_trap(&pic, cid, 1);
    assert_eq!(
        ordered(&pic, cid, 1, None, placement == "stable"),
        ordered_prepared
    );
    assert_eq!(capacities(&pic, cid), v1_before_trap_capacity);
    assert_eq!(pic.get_stable_memory(cid), v1_before_trap_stable);
    assert_eq!(query::<Vec<u64>, _>(&pic, cid, "verify", ()), before);
    update_unit(&pic, cid, "ordered_mutate", (1u64,));
    let ordered_v1 = ordered(&pic, cid, 1, Some(1), placement == "stable");
    let v1_keep_stable = pic.get_stable_memory(cid);
    upgrade(&pic, cid, &wasms[0]);
    assert_eq!(query::<u32, _>(&pic, cid, "build_revision", ()), 1);
    assert_eq!(
        ordered(&pic, cid, 1, Some(1), placement == "stable"),
        ordered_v1
    );
    assert_eq!(query::<Vec<u64>, _>(&pic, cid, "verify", ()), before);
    assert_eq!(pic.get_stable_memory(cid), v1_keep_stable);
    let stable_before = pic.get_stable_memory(cid);
    upgrade(&pic, cid, &wasms[1]);
    assert_eq!(query::<u32, _>(&pic, cid, "build_revision", ()), 2);
    assert_eq!(
        query::<bool, _>(&pic, cid, "placement_is_stable", ()),
        placement == "stable"
    );
    let after: Vec<u64> = query(&pic, cid, "verify", ());
    assert_eq!(after, [2, 65, 5, 6695, 906, 71695, 5906]);
    let ordered_converted = ordered(&pic, cid, 2, Some(1), placement == "stable");
    let stable_after = pic.get_stable_memory(cid);
    let before_trap_capacity = capacities(&pic, cid);
    let rejection = ordered_trap(&pic, cid, 2);
    assert_eq!(
        ordered(&pic, cid, 2, Some(1), placement == "stable"),
        ordered_converted
    );
    assert_eq!(capacities(&pic, cid), before_trap_capacity);
    assert_eq!(pic.get_stable_memory(cid), stable_after);
    assert_eq!(query::<Vec<u64>, _>(&pic, cid, "verify", ()), after);
    update_unit(&pic, cid, "ordered_mutate", (2u64,));
    let ordered_retried = ordered(&pic, cid, 2, Some(2), placement == "stable");
    update_unit(&pic, cid, "mutate", ());
    let mutated: Vec<u64> = query(&pic, cid, "verify", ());
    assert_eq!(mutated, [2, 66, 6, 8496, 2468, 74496, 8468]);
    let before_reopen = pic.get_stable_memory(cid);
    upgrade(&pic, cid, &wasms[1]);
    assert_eq!(query::<Vec<u64>, _>(&pic, cid, "verify", ()), mutated);
    assert_eq!(
        ordered(&pic, cid, 2, Some(2), placement == "stable"),
        ordered_retried
    );
    assert_eq!(
        query::<bool, _>(&pic, cid, "placement_is_stable", ()),
        placement == "stable"
    );
    assert_eq!(pic.get_stable_memory(cid), before_reopen);
    verify(root, &out.join("sources.json"));
    verify(root, &out.join("artifacts.json"));
    let report = json!({
        "status":"complete","kind":"conversion","placement":placement,"canister_id":cid.to_text(),
        "provenance_checked_before_execution_and_report":true,
        "provenance":{"sources":sources,"artifacts":artifacts,"pocketic_version":version.trim(),
            "pocketic_sha256":server_hash,"runner_sha256":digest(&std::fs::read(std::env::current_exe().unwrap()).unwrap())},
        "upgrade":{"mode":"keep","root_contract":"V1 to V2, composing opaque child V1 to V2",
            "value_change":"Value { value } to Value { value, tagged: value + 1000 }",
            "collections":["HashMap<u64, Value>","RadixMap<Value, 4096>","Map<u64, Value>"],
            "full_length_radix_keys":4,"radix_key_bytes":4096,
            "cursor_bound_exceeds_former_512_byte_limit":true,
            "all_key_values_and_tags_checked_by_typed_canister":true,
            "before":before,"after":after,"after_mutation_and_reopen":mutated,
            "stable_before":stable_evidence(&stable_before),"stable_after":stable_evidence(&stable_after),
            "second_same_contract_reopen":true},
        "ordered_map":{
            "format_scope":"current-format typed value conversion, not legacy format compatibility; profile widths describe the value codec, not active Map storage. Selected Map source determines wire versus object representation; codec metadata alone does not prove which is stored",
            "profile_columns":["codec_object_bytes","codec_canonical_bytes","entries","actual_stable"],
            "full_sorted_key_value_tag_oracle":true,"prepared":ordered_prepared,
            "v1_late_trap":{"seed":1,"state":ordered_prepared,"capacities":v1_before_trap_capacity,
                "stable_image":stable_evidence(&v1_before_trap_stable),"expected_reject":v1_rejection,
                "retained_check":"all logical triples, representation profile and IC capacities; not the complete Wasm-memory image"},
            "v1_same_input_retry":ordered_v1,
            "v1_mutation_and_same_contract_keep":{"state":ordered_v1,"stable_image":stable_evidence(&v1_keep_stable)},
            "typed_v1_to_v2":{"before":ordered_v1,"after":ordered_converted},
            "v2_late_trap":{"seed":2,"state":ordered_converted,"capacities":before_trap_capacity,
                "stable_image":stable_evidence(&stable_after),"expected_reject":rejection,
                "retained_check":"all logical triples, representation profile and IC capacities; not the complete Wasm-memory image"},
            "same_input_retry":ordered_retried,"v2_same_contract_keep":true,
            "v2_keep_stable_image":stable_evidence(&before_reopen)},
        "qualification_not_performance_comparison":true,
    });
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(out.join(format!("conversion-{placement}.json")))
        .unwrap();
    file.write_all(&serde_json::to_vec_pretty(&report).unwrap())
        .unwrap();
    file.write_all(b"\n").unwrap();
    println!(
        "PASS conversion-{placement}: typed Hash/Radix/Map value upgrade, ordered mutation rollback and KEEP"
    );
}
