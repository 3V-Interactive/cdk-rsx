//! Real installation/upgrade qualification of the generated RSX lifecycle.
use candid::{
    Principal,
    utils::{ArgumentDecoder, ArgumentEncoder},
};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{path::PathBuf, time::Duration};
type Snapshot = (u32, u64, u32, Option<u64>, Option<u128>, u64, bool);
type EffectSnapshot = (
    u32,
    Option<(Principal, u64)>,
    Vec<u64>,
    u32,
    Option<Vec<u8>>,
    u32,
    u32,
    Option<u64>,
);
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn call<A: ArgumentEncoder, R: for<'a> ArgumentDecoder<'a>>(
    pic: &PocketIc,
    id: Principal,
    method: &str,
    args: A,
) -> R {
    candid::decode_args(
        &pic.update_call(
            id,
            Principal::anonymous(),
            method,
            candid::encode_args(args).unwrap(),
        )
        .unwrap_or_else(|e| panic!("{method}: {e:?}")),
    )
    .unwrap()
}
fn snapshot(pic: &PocketIc, id: Principal) -> Snapshot {
    candid::decode_args(
        &pic.query_call(
            id,
            Principal::anonymous(),
            "snapshot",
            candid::encode_args(()).unwrap(),
        )
        .unwrap(),
    )
    .unwrap()
}
fn effect_snapshot(pic: &PocketIc, id: Principal) -> EffectSnapshot {
    candid::decode_args(
        &pic.query_call(
            id,
            Principal::anonymous(),
            "effect_snapshot",
            candid::encode_args(()).unwrap(),
        )
        .unwrap(),
    )
    .unwrap()
}
fn install(pic: &PocketIc, wasm: &[u8]) -> Principal {
    let id = pic.create_canister();
    pic.add_cycles(id, 100_000_000_000_000);
    pic.install_canister(id, wasm.to_vec(), candid::encode_args(()).unwrap(), None);
    id
}
fn until(pic: &PocketIc, mut condition: impl FnMut() -> bool) {
    for _ in 0..200 {
        if condition() {
            return;
        }
        pic.tick();
    }
    panic!("condition did not become true")
}
fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    assert_eq!(
        args.len(),
        6,
        "usage: rrt-takt-ic V1.wasm V2.wasm BAD.wasm CHANGED.wasm build-receipt.json report.json"
    );
    let old = std::fs::read(&args[0]).unwrap();
    let new = std::fs::read(&args[1]).unwrap();
    let bad = std::fs::read(&args[2]).unwrap();
    let changed = std::fs::read(&args[3]).unwrap();
    let receipt_bytes =
        std::fs::read(&args[4]).expect("build all four artifacts through build.py first");
    let receipt: serde_json::Value = serde_json::from_slice(&receipt_bytes).unwrap();
    assert_eq!(receipt["source_unchanged_during_build"], true);
    for (name, bytes) in [
        ("v1", &old),
        ("v2", &new),
        ("bad", &bad),
        ("changed", &changed),
    ] {
        let entry = receipt["artifacts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["fixture"] == name)
            .unwrap();
        assert_eq!(entry["sha256"].as_str().unwrap(), hash(bytes));
    }
    let mut builder = PocketIcBuilder::new()
        .with_application_subnet()
        .with_server_binary(PathBuf::from(std::env::var_os("POCKET_IC_BIN").unwrap()));
    if let Ok(url) = std::env::var("POCKET_IC_URL") {
        builder = builder.with_server_url(url.parse().unwrap());
    }
    let pic = builder.build();
    let id = install(&pic, &old);
    // This call precedes any measured or upgrade observations and proves startup.
    let initial = snapshot(&pic, id);
    assert_eq!(initial.0, 1);
    let at = pic.get_time().as_nanos_since_unix_epoch() + 30_000_000_000;
    let (admitted,): (Result<u64, String>,) = call(&pic, id, "wait_until", (at,));
    assert_eq!(admitted.unwrap(), 0);
    let before = snapshot(&pic, id);
    assert_eq!(before.2, 1);
    assert_eq!(before.3, Some(at));
    assert!(before.5 >= 2);
    pic.stop_canister(id, None).unwrap();
    pic.upgrade_eop_canister(id, new.clone(), candid::encode_args(()).unwrap(), None)
        .unwrap();
    pic.start_canister(id, None).unwrap();
    let after = snapshot(&pic, id);
    assert_eq!(after.0, 2);
    assert_eq!(after.1, before.1);
    assert_eq!(after.2, 1);
    assert_eq!(after.3, Some(at));
    assert!(after.5 > before.5);
    pic.advance_time(Duration::from_secs(31));
    until(&pic, || snapshot(&pic, id).2 == 2);
    let completed = snapshot(&pic, id);
    assert_eq!(completed.4, Some(u128::from(at) + 100));
    let pinned = install(&pic, &old);
    let (_id,): (Result<u64, String>,) = call(&pic, pinned, "unresolved_effect", ());
    until(&pic, || snapshot(&pic, pinned).6);
    pic.stop_canister(pinned, None).unwrap();
    let pin_error = pic
        .upgrade_eop_canister(pinned, new.clone(), candid::encode_args(()).unwrap(), None)
        .expect_err("unresolved external address must pin definition");
    assert!(
        format!("{pin_error:?}").contains("unresolved external effect pins definition"),
        "wrong pin rejection: {pin_error:?}"
    );
    pic.start_canister(pinned, None).unwrap();
    assert_eq!(snapshot(&pic, pinned).0, 1);
    assert!(snapshot(&pic, pinned).6);
    let mismatch = install(&pic, &old);
    pic.stop_canister(mismatch, None).unwrap();
    let contract_error = pic
        .upgrade_eop_canister(
            mismatch,
            bad.clone(),
            candid::encode_args(()).unwrap(),
            None,
        )
        .expect_err("changed same-version memory graph must reject");
    assert!(
        format!("{contract_error:?}").contains("SchemaMismatch"),
        "wrong root-contract rejection: {contract_error:?}"
    );
    pic.start_canister(mismatch, None).unwrap();
    assert_eq!(snapshot(&pic, mismatch).0, 1);
    let definition = install(&pic, &old);
    let definition_at = pic.get_time().as_nanos_since_unix_epoch() + 30_000_000_000;
    let (admitted,): (Result<u64, String>,) =
        call(&pic, definition, "wait_until", (definition_at,));
    admitted.unwrap();
    pic.stop_canister(definition, None).unwrap();
    pic.upgrade_eop_canister(
        definition,
        changed.clone(),
        candid::encode_args(()).unwrap(),
        None,
    )
    .unwrap();
    pic.start_canister(definition, None).unwrap();
    assert_eq!(
        snapshot(&pic, definition).2,
        4,
        "changed graph must block old execution"
    );
    pic.advance_time(Duration::from_secs(31));
    for _ in 0..5 {
        pic.tick();
    }
    assert_eq!(snapshot(&pic, definition).2, 4);
    pic.stop_canister(definition, None).unwrap();
    pic.upgrade_eop_canister(
        definition,
        old.clone(),
        candid::encode_args(()).unwrap(),
        None,
    )
    .unwrap();
    pic.start_canister(definition, None).unwrap();
    until(&pic, || snapshot(&pic, definition).2 == 2);
    assert_eq!(
        snapshot(&pic, definition).4,
        Some(u128::from(definition_at))
    );
    let handlers = install(&pic, &old);
    let (ids,): (Vec<u64>,) = call(&pic, handlers, "start_handler", (vec![1u64, 2u64],));
    let handler_status = |id: u64| -> (u32, u32, u32, u32) {
        candid::decode_args(
            &pic.query_call(
                handlers,
                Principal::anonymous(),
                "handler_snapshot",
                candid::encode_args((id,)).unwrap(),
            )
            .unwrap(),
        )
        .unwrap()
    };
    until(&pic, || {
        let early = handler_status(ids[0]);
        let fault = handler_status(ids[1]);
        early.0 == 2 && fault.0 == 3 && early.3 == 1 && early.2 == 0
    });
    call::<_, ()>(&pic, handlers, "handler_release", ());
    until(&pic, || handler_status(ids[0]).3 == 0);
    let (empty,): (Vec<u64>,) = call(&pic, handlers, "start_handler", (vec![0u64],));
    until(&pic, || handler_status(empty[0]).0 == 3);
    assert_eq!(handler_status(empty[0]).3, 0);
    // Delay the actual Reactor response beyond the task's ReadOnly timeout.
    // No replacement request, catch or terminal result may bypass its address.
    let readonly = install(&pic, &old);
    let (admitted,): (Result<u64, String>,) = call(&pic, readonly, "readonly_effect", ());
    assert_eq!(admitted.unwrap(), 0);
    until(&pic, || effect_snapshot(&pic, readonly).1.is_some());
    let calling = effect_snapshot(&pic, readonly);
    assert_eq!(calling.0, 1);
    assert_eq!(calling.1.unwrap().0, readonly);
    assert_eq!(calling.2.len(), 5);
    assert_eq!(calling.3, 1);
    assert_eq!(calling.4, Some(2u64.to_le_bytes().to_vec()));
    assert_eq!((calling.5, calling.6), (1, 1));
    pic.advance_time(Duration::from_secs(2));
    until(&pic, || effect_snapshot(&pic, readonly).0 == 3);
    let timed_out = effect_snapshot(&pic, readonly);
    assert_eq!(timed_out.1, calling.1);
    assert_eq!(timed_out.2, calling.2);
    assert_eq!(timed_out.3, calling.3);
    assert_eq!(timed_out.4, calling.4);
    assert_eq!((timed_out.5, timed_out.6), (1, 0));
    assert_eq!(timed_out.7, None);
    pic.stop_canister(readonly, None).unwrap();
    pic.upgrade_eop_canister(
        readonly,
        old.clone(),
        candid::encode_args(()).unwrap(),
        None,
    )
    .unwrap();
    pic.start_canister(readonly, None).unwrap();
    assert_eq!(effect_snapshot(&pic, readonly), timed_out);
    call::<_, ()>(&pic, readonly, "readonly_release", ());
    pic.advance_time(Duration::from_secs(65));
    until(&pic, || effect_snapshot(&pic, readonly).0 == 2);
    let settled = effect_snapshot(&pic, readonly);
    assert_eq!(settled.1, None);
    assert_eq!((settled.5, settled.6), (0, 0));
    assert_eq!(settled.7, Some(202));
    let mut report = json!({"source_sha256":receipt["source_sha256"],"source_file_count":receipt["source_file_count"],"v1_sha256":hash(&old),"v2_sha256":hash(&new),"bad_sha256":hash(&bad),"v1_bytes":old.len(),"v2_bytes":new.len(),"early_handler_reply_keeps_physical_until_exit":true,"callback_trap_does_not_cancel_sibling":true,"handler_without_reply_is_unknown":true,"changed_typed_root_keep":true,"data_u64_to_u128":true,"absolute_wait_resumed":true,"namespace_preserved":true,"history_preserved":true,"pending_external_address_pins":true,"failed_upgrade_preserves_old_program":true,"memory_contract_rejected":true,"same_version_definition_graph_blocked":true,"original_definition_restores_expired_wait":true,"changed_definition_sha256":hash(&changed),"pin_error":format!("{pin_error:?}"),"contract_error":format!("{contract_error:?}")});
    let server = std::env::var_os("POCKET_IC_BIN").unwrap();
    report["readonly_timeout_retains_exact_request_address"] = json!(true);
    report["readonly_unresolved_address_survives_keep"] = json!(true);
    report["readonly_late_reply_settles_original_address"] = json!(true);
    report["representation"] = json!("specialized native retained collections under one root");
    report["scope"] = json!("actual IC lifecycle qualification; no performance claim");
    report["build_receipt_sha256"] = json!(hash(&receipt_bytes));
    report["server_sha256"] = json!(hash(&std::fs::read(&server).unwrap()));
    report["runner_sha256"] = json!(hash(
        &std::fs::read(std::env::current_exe().unwrap()).unwrap()
    ));
    std::fs::write(&args[5], serde_json::to_vec_pretty(&report).unwrap()).unwrap();
    println!("{report}");
}
