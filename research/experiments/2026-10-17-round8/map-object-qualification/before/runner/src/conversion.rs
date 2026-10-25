//! Public typed root conversion through the SDK's actual IC upgrade hooks.
use super::{digest, query, stable_evidence, verify};
use candid::Principal;
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

fn update_unit(pic: &PocketIc, cid: Principal, method: &str) {
    let bytes = pic
        .update_call(
            cid,
            Principal::anonymous(),
            method,
            candid::encode_args(()).unwrap(),
        )
        .unwrap_or_else(|error| panic!("{method}: {error:?}"));
    candid::decode_args::<()>(&bytes).unwrap();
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
    update_unit(&pic, cid, "populate");
    let before: Vec<u64> = query(&pic, cid, "verify", ());
    assert_eq!(before, [1, 65, 5, 6695, 906, 0, 0]);
    let stable_before = pic.get_stable_memory(cid);
    upgrade(&pic, cid, &wasms[1]);
    assert_eq!(query::<u32, _>(&pic, cid, "build_revision", ()), 2);
    assert_eq!(
        query::<bool, _>(&pic, cid, "placement_is_stable", ()),
        placement == "stable"
    );
    let after: Vec<u64> = query(&pic, cid, "verify", ());
    assert_eq!(after, [2, 65, 5, 6695, 906, 71695, 5906]);
    let stable_after = pic.get_stable_memory(cid);
    update_unit(&pic, cid, "mutate");
    let mutated: Vec<u64> = query(&pic, cid, "verify", ());
    assert_eq!(mutated, [2, 66, 6, 8496, 2468, 74496, 8468]);
    let before_reopen = pic.get_stable_memory(cid);
    upgrade(&pic, cid, &wasms[1]);
    assert_eq!(query::<Vec<u64>, _>(&pic, cid, "verify", ()), mutated);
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
            "collections":["HashMap<u64, Value>","RadixMap<Value, 4096>"],
            "full_length_radix_keys":4,"radix_key_bytes":4096,
            "cursor_bound_exceeds_former_512_byte_limit":true,
            "all_key_values_and_tags_checked_by_typed_canister":true,
            "before":before,"after":after,"after_mutation_and_reopen":mutated,
            "stable_before":stable_evidence(&stable_before),"stable_after":stable_evidence(&stable_after),
            "second_same_contract_reopen":true},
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
        "PASS conversion-{placement}: typed root and Hash/Radix value upgrade, 4096-byte keys, reopen"
    );
}
