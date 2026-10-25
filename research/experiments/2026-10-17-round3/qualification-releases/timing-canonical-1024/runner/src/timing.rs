//! Matched fixture timing; each observation uses a fresh canister.
use super::{digest, memory, query, update, update_unit, verify};
use pocket_ic::PocketIcBuilder;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

pub(super) fn run(root: &Path, out: &Path, kind: &str, placement: &str) {
    let sources = verify(root, &out.join("sources.json"));
    let artifacts = verify(root, &out.join("artifacts.json"));
    let control_sources = verify(root, &out.join("control/archived-sources.json"));
    let control_artifacts = verify(root, &out.join("control/artifacts.json"));
    let selected = kind == "timing-selected";
    let artifact_dir = if selected {
        out.to_path_buf()
    } else {
        out.join("control")
    };
    let label = format!("{kind}-{placement}");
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
    let wasm = std::fs::read(artifact_dir.join(format!("wasm/pooling-{placement}.wasm"))).unwrap();
    let profile: Value = serde_json::from_slice(
        &std::fs::read(artifact_dir.join(format!("wasm/pooling-{placement}.memory.json"))).unwrap(),
    )
    .unwrap();
    assert_eq!(profile["memory64"], true);
    assert_eq!(profile["pointer_width"], 64);
    assert_eq!(profile["address_limit"], 6u64 * 1024 * 1024 * 1024);
    let pic = PocketIcBuilder::new()
        .with_application_subnet()
        .with_server_binary(server)
        .build();
    let mut observations = Vec::new();
    for encoded_size in [64u64, 512, 1024, 1025, 2048, 2049] {
        for count in [1u64, 32] {
            for trial in 0..3u64 {
                let cid = pic.create_canister();
                pic.add_cycles(cid, 100_000_000_000_000);
                pic.install_canister(cid, wasm.clone(), candid::encode_args(()).unwrap(), None);
                assert_eq!(
                    pic.canister_status(cid, None).unwrap().module_hash,
                    Some(Sha256::digest(&wasm).to_vec())
                );
                update_unit(&pic, cid, "timing_prepare", (encoded_size,));
                let expected = |revision: u64, changed: u64| {
                    let sum: u64 = (0..32u64)
                        .map(|key| key ^ if key < changed { revision } else { 1 })
                        .sum();
                    vec![
                        32,
                        encoded_size,
                        revision,
                        u64::from(placement == "stable"),
                        sum * (encoded_size - 8),
                        changed,
                    ]
                };
                assert_eq!(
                    query::<Vec<u64>, _>(&pic, cid, "timing_verify", (encoded_size, 1u8, 32u64)),
                    expected(1, 32)
                );
                let before = memory(&pic, cid);
                let measured: Vec<u64> =
                    update(&pic, cid, "timing_replace", (encoded_size, 2u8, count));
                assert_eq!(measured.len(), 2);
                assert!(measured[0] > 0);
                assert_eq!(measured[1], count);
                let verified: Vec<u64> =
                    query(&pic, cid, "timing_verify", (encoded_size, 2u8, count));
                assert_eq!(verified, expected(2, count));
                let after = memory(&pic, cid);
                let stable = pic.get_stable_memory(cid);
                observations.push(json!({
                    "encoded_size":encoded_size,"payload_bytes":encoded_size-8,"trial":trial,
                    "replacements":count,"body_instructions":measured[0],"verification":verified,
                    "before":before,"after":after,"canister_id":cid.to_text(),
                    "stable_image":{"bytes":stable.len(),"sha256":digest(&stable)},
                }));
            }
        }
    }
    assert_eq!(observations.len(), 36);
    verify(root, &out.join("sources.json"));
    verify(root, &out.join("artifacts.json"));
    verify(root, &out.join("control/archived-sources.json"));
    verify(root, &out.join("control/artifacts.json"));
    let report = json!({
        "status":"complete","kind":kind,"placement":placement,
        "provenance_checked_before_execution_and_report":true,
        "provenance":{"sources":sources,"artifacts":artifacts,"control_sources":control_sources,
            "control_artifacts":control_artifacts,"pocketic_version":version.trim(),
            "pocketic_sha256":server_hash,"runner_sha256":digest(&std::fs::read(std::env::current_exe().unwrap()).unwrap())},
        "interval":"counter0 immediately around one ordinary root::with; 1 or32 same-width replacements, including payload construction and scope finalization",
        "preparation_and_exact_readback_timed":false,"trials_per_width_and_count":3,
        "fresh_canister_per_observation":true,"control_commit":"1f0076f",
        "scope":"selected combination versus committed control; not isolated attribution to Radix",
        "observations":observations,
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
    println!("PASS {label}: 36 matched-width/count observations with exact untimed readback");
}
