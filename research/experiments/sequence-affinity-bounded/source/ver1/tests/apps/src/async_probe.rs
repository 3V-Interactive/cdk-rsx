//! Actual wasm64 callbacks, trap recovery and quiescent replacement.
use super::*;
use pocket_ic::common::rest::RawMessageId;

fn query_state(pic: &PocketIc, id: Principal) -> (u64, u64, u64, u64, u64) {
    candid::decode_args(
        &pic.query_call(
            id,
            Principal::anonymous(),
            "state",
            candid::encode_args(()).unwrap(),
        )
        .unwrap(),
    )
    .unwrap()
}
fn call(pic: &PocketIc, id: Principal, peer: Principal, fail: bool, rounds: u8) -> RawMessageId {
    pic.submit_call(
        id,
        Principal::anonymous(),
        "roundtrip",
        candid::encode_args((peer, fail, rounds)).unwrap(),
    )
    .unwrap()
}
fn finish(pic: &PocketIc, id: RawMessageId) -> Result<Vec<u8>, pocket_ic::RejectResponse> {
    for _ in 0..1000 {
        if let Some(result) = pic.ingress_status(id.clone()) {
            return result;
        }
        pic.tick();
    }
    panic!("async fixture exceeded round budget")
}
fn suspended(pic: &PocketIc, id: Principal, call: &RawMessageId, started: u64) {
    for _ in 0..30 {
        if query_state(pic, id).0 == started {
            assert!(pic.ingress_status(call.clone()).is_none());
            return;
        }
        pic.tick();
    }
    panic!("did not observe suspended call")
}

fn wait_timer(pic: &PocketIc, id: Principal, expected: u64) {
    for _ in 0..100 {
        let bytes = pic
            .query_call(
                id,
                Principal::anonymous(),
                "timer_ticks",
                candid::encode_args(()).unwrap(),
            )
            .unwrap();
        if candid::decode_one::<u64>(&bytes).unwrap() == expected {
            return;
        }
        pic.tick();
    }
    panic!("timer did not run after runtime restoration")
}

pub fn qualify(pic: &PocketIc, root: &Path) -> Value {
    let v1 = std::fs::read(root.join("target/ic-apps/async-probe-v1.wasm")).unwrap();
    let v2 = std::fs::read(root.join("target/ic-apps/async-probe-v2.wasm")).unwrap();
    let subnets = pic.topology().get_app_subnets();
    let install = |subnet| {
        let id = pic.create_canister_on_subnet(None, None, subnet);
        pic.add_cycles(id, 100_000_000_000_000);
        pic.install_canister(id, v1.clone(), candid::encode_args(()).unwrap(), None);
        assert_eq!(
            pic.canister_status(id, None).unwrap().module_hash,
            Some(Sha256::digest(&v1).to_vec())
        );
        id
    };
    let id = install(subnets[0]);
    let peer = install(subnets[1]);
    let before = query_state(pic, id);
    let rejection = pic
        .query_call(
            id,
            Principal::anonymous(),
            "bad_query_guard",
            candid::encode_args(()).unwrap(),
        )
        .unwrap_err();
    assert!(
        rejection
            .reject_message
            .contains("query cannot acquire mutable storage access"),
        "{rejection:?}"
    );
    assert_eq!(query_state(pic, id), before);
    let private_timer = pic
        .update_call(
            id,
            Principal::anonymous(),
            "<cdk-rsx internal> timer_executor",
            0u64.to_be_bytes().to_vec(),
        )
        .unwrap_err();
    assert!(
        private_timer
            .reject_message
            .contains("should not be called externally")
    );
    let singleton = pic
        .query_call(
            id,
            Principal::anonymous(),
            "singleton_tuple",
            candid::encode_args(()).unwrap(),
        )
        .unwrap();
    assert_eq!(candid::decode_args::<(u64,)>(&singleton).unwrap(), (7,));
    wait_timer(pic, id, 1);
    wait_timer(pic, peer, 1);
    assert_eq!(query_state(pic, id), (0, 0, 0, 0, 0));
    let first = call(pic, id, peer, false, 32);
    suspended(pic, id, &first, 1);
    let touch = pic
        .submit_call(
            id,
            Principal::anonymous(),
            "touch",
            candid::encode_args(()).unwrap(),
        )
        .unwrap();
    finish(pic, touch).unwrap();
    assert!(
        pic.ingress_status(first.clone()).is_none(),
        "touch must run while roundtrip is suspended"
    );
    assert_eq!(query_state(pic, id), (1, 0, 1, 10, 0));
    assert_eq!(
        candid::decode_one::<u64>(&finish(pic, first).unwrap()).unwrap(),
        42
    );
    assert_eq!(query_state(pic, id), (1, 1, 1, 11, 0));
    let rejection = pic
        .update_call(
            id,
            Principal::anonymous(),
            "rejected",
            candid::encode_args((peer,)).unwrap(),
        )
        .unwrap();
    assert!(candid::decode_one::<bool>(&rejection).unwrap());
    let lease = pic
        .update_call(
            id,
            Principal::anonymous(),
            "bad_lease",
            candid::encode_args((peer,)).unwrap(),
        )
        .unwrap_err();
    assert!(lease.reject_message.contains("release Store access"));
    assert_eq!(query_state(pic, id), (1, 1, 1, 11, 0));

    // Retaining one 256-KiB future on every trap would exhaust the 14-MiB arena.
    for n in 1..=64 {
        let request = call(pic, id, peer, true, 0);
        let error = finish(pic, request).unwrap_err();
        assert!(
            error
                .reject_message
                .contains("intentional callback failure"),
            "{error:?}"
        );
        assert_eq!(query_state(pic, id), (1 + n, 1, 1, 11 + 10 * n, n));
    }
    assert_eq!(
        candid::decode_one::<u64>(&finish(pic, call(pic, id, peer, false, 0)).unwrap()).unwrap(),
        42
    );
    let before = query_state(pic, id);
    assert_eq!(before, (66, 2, 1, 662, 64));

    for _ in 0..64 {
        pic.tick();
    }
    let pending = call(pic, id, peer, false, 32);
    suspended(pic, id, &pending, 67);
    let upgrading = pic
        .submit_call_with_effective_principal(
            Principal::management_canister(),
            RawEffectivePrincipal::CanisterId(id.as_slice().to_vec()),
            Principal::anonymous(),
            "install_code",
            candid::encode_args((InstallCodeArgs {
                mode: CanisterInstallMode::Upgrade(Some(UpgradeFlags {
                    wasm_memory_persistence: Some(WasmMemoryPersistence::Keep),
                    skip_pre_upgrade: None,
                })),
                canister_id: id,
                wasm_module: v2.clone(),
                arg: candid::encode_args(()).unwrap(),
                sender_canister_version: None,
            },))
            .unwrap(),
        )
        .unwrap();
    let blocked = finish(pic, upgrading).unwrap_err();
    assert!(
        blocked
            .reject_message
            .contains("requires drained callbacks"),
        "{blocked:?}"
    );
    assert!(pic.ingress_status(pending.clone()).is_none());
    finish(pic, pending).unwrap();
    assert_eq!(
        pic.canister_status(id, None).unwrap().module_hash,
        Some(Sha256::digest(&v1).to_vec())
    );

    for _ in 0..64 {
        pic.tick();
    }
    let pending = call(pic, id, peer, false, 32);
    suspended(pic, id, &pending, 68);
    let stopping = pic
        .submit_call_with_effective_principal(
            Principal::management_canister(),
            RawEffectivePrincipal::CanisterId(id.as_slice().to_vec()),
            Principal::anonymous(),
            "stop_canister",
            candid::encode_args((ic_management_canister_types::CanisterIdRecord {
                canister_id: id,
            },))
            .unwrap(),
        )
        .unwrap();
    // Process the stop request before submitting its observation; management
    // messages submitted together need not execute in submission order.
    pic.tick();
    let status = pic
        .submit_call_with_effective_principal(
            Principal::management_canister(),
            RawEffectivePrincipal::CanisterId(id.as_slice().to_vec()),
            Principal::anonymous(),
            "canister_status",
            candid::encode_one(ic_management_canister_types::CanisterIdRecord { canister_id: id })
                .unwrap(),
        )
        .unwrap();
    let status = candid::decode_one::<ic_management_canister_types::CanisterStatusResult>(
        &finish(pic, status).unwrap(),
    )
    .unwrap();
    assert_eq!(
        status.status,
        ic_management_canister_types::CanisterStatusType::Stopping
    );
    assert!(pic.ingress_status(pending.clone()).is_none());
    assert!(
        pic.ingress_status(stopping.clone()).is_none(),
        "stop must await the outstanding call"
    );
    finish(pic, pending).unwrap();
    finish(pic, stopping).unwrap();
    let stable = pic.get_stable_memory(id);
    pic.upgrade_eop_canister(id, v2.clone(), candid::encode_args(()).unwrap(), None)
        .unwrap();
    pic.start_canister(id, None).unwrap();
    wait_timer(pic, id, 2);
    assert_eq!(pic.get_stable_memory(id), stable);
    assert_eq!(query_state(pic, id), (68, 4, 1, 684, 0));
    assert_eq!(
        pic.canister_status(id, None).unwrap().module_hash,
        Some(Sha256::digest(&v2).to_vec())
    );
    finish(pic, call(pic, id, peer, false, 0)).unwrap();
    assert_eq!(query_state(pic, id), (69, 5, 1, 695, 0));
    println!(
        "cdk-rsx: async calls, competing ingress, 64 callback-trap cleanups, upgrade gate and stopped/drained upgrade passed"
    );
    json!({"v1_sha256":digest(&v1),"v2_sha256":digest(&v2),
        "cross_subnet_calls":true,"store_access_between_awaits":true,
        "held_store_call_rejected":true,"peer_rejection_handled":true,
        "private_timer_rejects_external_call":true,
        "callback_cleanup_count":64,"live_future_payload_bytes":256*1024,
        "callback_mutations_rolled_back_in_both_arenas":true,
        "inflight_upgrade_rejected":true,"stop_waited_for_callback":true,
        "stopped_keep_upgrade_preserved_both_arenas":true,"post_upgrade_async_call":true,"timer_registration_restored":true})
}
