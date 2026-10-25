//! Real production-size DTS slices during one root upgrade.
use super::*;
use pocket_ic::common::rest::RawMessageId;

fn state(pic: &PocketIc, cid: Principal) -> Vec<u64> {
    words(
        &pic.query_call(cid, Principal::anonymous(), "actor_state", vec![])
            .unwrap(),
    )
}
pub(super) fn retained(pic: &PocketIc, cid: Principal, len: u64) -> Vec<u8> {
    let mut image = Vec::new();
    for offset in (0..len).step_by(65536) {
        let count = (len - offset).min(65536);
        let arg = [offset.to_le_bytes(), count.to_le_bytes()].concat();
        image.extend(
            pic.query_call(cid, Principal::anonymous(), "actor_bytes", arg)
                .unwrap(),
        );
    }
    image
}
fn install(pic: &PocketIc, wasm: &[u8]) -> Principal {
    let cid = pic.create_canister();
    pic.add_cycles(cid, 100_000_000_000_000);
    pic.install_canister(cid, wasm.to_vec(), b"actor".to_vec(), None);
    cid
}
fn submit(pic: &PocketIc, cid: Principal, wasm: &[u8], mode: &[u8]) -> RawMessageId {
    settle_install_debit(pic);
    pic.submit_call_with_effective_principal(
        Principal::management_canister(),
        RawEffectivePrincipal::CanisterId(cid.as_slice().to_vec()),
        Principal::anonymous(),
        "install_code",
        candid::encode_args((InstallCodeArgs {
            mode: CanisterInstallMode::Upgrade(Some(UpgradeFlags {
                wasm_memory_persistence: Some(WasmMemoryPersistence::Keep),
                skip_pre_upgrade: None,
            })),
            canister_id: cid,
            wasm_module: wasm.to_vec(),
            arg: mode.to_vec(),
            sender_canister_version: None,
        },))
        .unwrap(),
    )
    .unwrap()
}
fn finish(pic: &PocketIc, id: RawMessageId) -> (Result<Vec<u8>, pocket_ic::RejectResponse>, u64) {
    for round in 0..100 {
        if let Some(result) = pic.ingress_status(id.clone()) {
            return (result, round);
        }
        pic.tick();
    }
    panic!("actor install exceeded 100 scheduler rounds")
}

pub fn qualify(pic: &PocketIc, v1: &[u8], v2: &[u8]) -> serde_json::Value {
    let cid = install(pic, v1);
    let before = state(pic, cid);
    assert_eq!(&before[..7], &[1, 0, 17, 136, 77, 0, 0]);
    let upgrading = submit(pic, cid, v2, b"actor-burn");
    pic.tick();
    assert!(pic.ingress_status(upgrading.clone()).is_none());
    let queued = pic
        .submit_call(cid, Principal::anonymous(), "actor_touch", vec![])
        .unwrap();
    pic.tick();
    assert!(pic.ingress_status(upgrading.clone()).is_none());
    assert!(pic.ingress_status(queued.clone()).is_none());
    assert_eq!(
        state(pic, cid),
        before,
        "query while upgrade pauses sees old snapshot"
    );
    let (result, remaining_rounds) = finish(pic, upgrading);
    result.unwrap();
    assert_eq!(words(&pic.await_call(queued).unwrap()), [2]);
    let after = state(pic, cid);
    assert_eq!(&after[..7], &[2, 1, 17, 17136, 177, 0, 0]);
    assert!(after[9] > 4_100_000_000);
    assert!(after[7] < before[7], "obsolete root field reclaimed");

    let failure = install(pic, v1);
    let old_state = state(pic, failure);
    let old_retained = retained(pic, failure, old_state[8]);
    let old_stable = pic.get_stable_memory(failure);
    let old_hash = pic.canister_status(failure, None).unwrap().module_hash;
    let failing = submit(pic, failure, v2, b"actor-fail");
    pic.tick();
    assert!(pic.ingress_status(failing.clone()).is_none());
    pic.tick();
    assert!(pic.ingress_status(failing.clone()).is_none());
    let (result, failure_rounds) = finish(pic, failing);
    let error = format!("{:?}", result.unwrap_err());
    assert!(
        error.contains("intentional failure after actor conversion and cleanup"),
        "{error}"
    );
    assert_eq!(state(pic, failure), old_state);
    assert_eq!(retained(pic, failure, old_state[8]), old_retained);
    assert_eq!(pic.get_stable_memory(failure), old_stable);
    assert_eq!(
        pic.canister_status(failure, None).unwrap().module_hash,
        old_hash
    );
    assert_eq!(
        words(
            &pic.update_call(failure, Principal::anonymous(), "actor_touch", vec![])
                .unwrap()
        ),
        [1]
    );
    let retry = submit(pic, failure, v2, b"actor");
    finish(pic, retry).0.unwrap();
    assert_eq!(&state(pic, failure)[..7], &[2, 1, 17, 17136, 177, 0, 0]);
    let repeat = submit(pic, failure, v2, b"actor");
    finish(pic, repeat).0.unwrap();
    assert_eq!(&state(pic, failure)[..7], &[2, 1, 17, 17136, 177, 0, 0]);
    let downgrade = submit(pic, failure, v1, b"actor");
    let rejected = finish(pic, downgrade).0.unwrap_err();
    assert!(
        format!("{rejected:?}").contains("storage mutation failed: SchemaMismatch"),
        "{rejected:?}"
    );
    assert_eq!(&state(pic, failure)[..7], &[2, 1, 17, 17136, 177, 0, 0]);
    let fresh = install(pic, v2);
    assert_eq!(&state(pic, fresh)[..7], &[2, 0, 17, 17136, 177, 0, 0]);

    serde_json::json!({
        "install_instructions": after[9], "observed_rounds": remaining_rounds + 2,
        "late_failure_rounds": failure_rounds + 2,
        "queued_update_waits_then_executes_v2": true,
        "query_during_paused_upgrade_observes_old_snapshot": true,
        "late_failure": error,
        "late_failure_restores_both_stores_byte_for_byte_and_old_binary": true,
        "retained_snapshot_bytes": old_retained.len(),
        "retained_snapshot_sha256": format!("{:x}", Sha256::digest(&old_retained)),
        "stable_snapshot_bytes": old_stable.len(),
        "stable_snapshot_sha256": format!("{:x}", Sha256::digest(&old_stable)),
        "fresh_v2_same_version_retry_and_wrong_source_rejection": true,
        "conversion_cleanup_and_reclamation_complete_before_calls_resume": true,
        "harness_sha256": format!("{:x}", Sha256::digest(include_bytes!("actor.rs"))),
        "scope": "Actual actor install driver inside post_upgrade; generated hooks separately exercised by four app canisters. Production 2B slices, finite whole-install limit."
    })
}
