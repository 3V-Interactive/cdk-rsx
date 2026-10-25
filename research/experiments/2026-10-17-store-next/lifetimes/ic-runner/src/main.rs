use candid::Principal;
use pocket_ic::PocketIcBuilder;
use sha2::{Digest, Sha256};
use std::path::PathBuf;

fn main() {
    let fixture = PathBuf::from(std::env::args_os().nth(1).expect("checked Wasm path"));
    let output = PathBuf::from(std::env::args_os().nth(2).expect("JSON report path"));
    let server = PathBuf::from(std::env::var_os("POCKET_IC_BIN").expect("PocketIC 16 server"));
    let version = std::process::Command::new(&server)
        .arg("--version")
        .output()
        .unwrap();
    assert!(version.status.success());
    assert_eq!(
        String::from_utf8(version.stdout).unwrap().trim(),
        "pocket-ic-server 16.0.0"
    );
    let pic = PocketIcBuilder::new()
        .with_application_subnet()
        .with_server_binary(server)
        .build();
    let canister = pic.create_canister();
    pic.add_cycles(canister, 10_000_000_000_000);
    let wasm = std::fs::read(&fixture).unwrap();
    let hash = format!("{:x}", Sha256::digest(&wasm));
    pic.install_canister(canister, wasm, candid::encode_args(()).unwrap(), None);
    let query = |method| {
        pic.query_call(
            canister,
            Principal::anonymous(),
            method,
            candid::encode_args(()).unwrap(),
        )
        .unwrap()
    };
    let state = || candid::decode_one::<Vec<u64>>(&query("state")).unwrap();
    let update = |method| {
        pic.update_call(
            canister,
            Principal::anonymous(),
            method,
            candid::encode_args(()).unwrap(),
        )
    };
    let drain = || {
        let mut turns = 0;
        loop {
            turns += 1;
            let pending = candid::decode_one::<bool>(&update("reclaim_one").unwrap()).unwrap();
            if !pending {
                break turns;
            }
            assert!(turns < 16);
        }
    };
    let empty = vec![0; 7];
    assert_eq!(state(), empty);
    for method in ["stale_root", "stale_child"] {
        for attempt in 1..=2 {
            let error = update(method).expect_err("stale changed snapshot must trap");
            assert!(error.reject_message.contains("Busy"), "{error:?}");
            assert_eq!(state(), empty, "retained and stable values roll back");
            assert_eq!(
                candid::decode_one::<u64>(&query("executable_revision")).unwrap(),
                1
            );
            println!("{method} attempt={attempt}: Busy trap, both placements unchanged");
        }
    }
    update("nested_unchanged").unwrap();
    assert_eq!(state(), vec![1, 0, 1, 0, 77, 0, 0]);
    update("metadata_only_constructors").unwrap();
    assert_eq!(state(), vec![1, 2, 1, 2, 77, 1, 0]);
    let constructor_turns = drain();
    assert_eq!(state(), vec![1, 2, 1, 2, 77, 0, 0]);
    update("temporary_retaining_anchor").unwrap();
    assert_eq!(state(), vec![1, 2, 1, 2, 77, 1, 2]);
    let turns = drain();
    assert_eq!(state(), vec![1, 2, 1, 2, 77, 0, 0]);
    let error = update("retire_anchor").expect_err("explicit anchor retirement must trap");
    assert!(
        error
            .reject_message
            .contains("cannot retire actor root anchor")
    );
    assert_eq!(state(), vec![1, 2, 1, 2, 77, 0, 0]);
    update("touch_after_cleanup").unwrap();
    assert_eq!(state(), vec![2, 2, 2, 2, 77, 0, 0]);
    let report = serde_json::json!({
        "pocket_ic": "16.0.0",
        "fixture_sha256": hash,
        "target": "wasm64-unknown-unknown",
        "stale_root_traps": 2,
        "stale_child_traps": 2,
        "both_placements_restored": true,
        "unchanged_snapshot_controls": 2,
        "metadata_only_constructor_controls": 2,
        "post_cleanup_root_and_child_update": true,
        "constructor_reclaim_scopes": constructor_turns,
        "duplicate_anchor_edges_released": 2,
        "one_unit_reclaim_scopes": turns,
        "explicit_anchor_retirement_traps": 1,
        "final_state": state(),
        "instructions_measured": false,
    });
    std::fs::write(output, format!("{report:#}\n")).unwrap();
    println!("{report:#}");
}
