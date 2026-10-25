//! Fitting mutation of a committed scalar Map, then late trap, retry and KEEP.
use super::*;

fn expected(changed: bool) -> Vec<u64> {
    let mut entries: Vec<_> = (0..31u64)
        .map(|index| (index * 2, index * 6))
        .filter(|(key, _)| *key != 20)
        .collect();
    if changed {
        entries.push((1, 8888));
        entries.iter_mut().find(|(key, _)| *key == 22).unwrap().1 = 7777;
        entries.sort_unstable();
    }
    let mut result = vec![entries.len() as u64];
    for (key, value) in entries {
        result.extend([key, value]);
    }
    result
}

fn inspect(pic: &PocketIc, cid: Principal, changed: bool) -> Vec<u64> {
    let actual: Vec<u64> = query(pic, cid, "packed_verify", ());
    assert_eq!(actual, expected(changed));
    actual
}

pub(super) fn run(pic: &PocketIc, cid: Principal, wasm: &[u8]) -> Value {
    let _: () = update(pic, cid, "packed_prepare", ());
    reclaim(pic, cid);
    let prepared = inspect(pic, cid, false);
    let before = memory(pic, cid);
    let stable = pic.get_stable_memory(cid);
    let reject = pic
        .update_call(
            cid,
            Principal::anonymous(),
            "packed_trap",
            candid::encode_args(()).unwrap(),
        )
        .expect_err("committed fitting Map mutation must trap");
    assert!(
        reject
            .reject_message
            .contains("intentional packed leaf rollback")
    );
    assert_eq!(inspect(pic, cid, false), prepared);
    assert_eq!(memory(pic, cid), before);
    assert_eq!(pic.get_stable_memory(cid), stable);
    let _: () = update(pic, cid, "packed_mutate", ());
    let changed = inspect(pic, cid, true);
    reclaim(pic, cid);
    let before_keep = memory(pic, cid);
    let keep_stable = pic.get_stable_memory(cid);
    for _ in 0..64 {
        pic.tick();
    }
    pic.upgrade_eop_canister(cid, wasm.to_vec(), candid::encode_args(()).unwrap(), None)
        .expect("fitting Map writes survive same-contract KEEP");
    assert_eq!(
        pic.canister_status(cid, None).unwrap().module_hash,
        Some(Sha256::digest(wasm).to_vec())
    );
    assert_eq!(inspect(pic, cid, true), changed);
    let after_keep = memory(pic, cid);
    assert_eq!(after_keep["state"], before_keep["state"]);
    assert_eq!(after_keep["stats"], before_keep["stats"]);
    assert_eq!(pic.get_stable_memory(cid), keep_stable);
    let cleared: u64 = update(pic, cid, "packed_clear", ());
    assert_eq!(cleared, 31);
    assert_eq!(query::<Vec<u64>, _>(pic, cid, "packed_verify", ()), [0]);
    reclaim(pic, cid);
    json!({"prepared":prepared,"after_retry":changed,"prepared_entries":30,
        "fitting_insert_and_replacement":true,"payload_hole_reused":true,
        "late_trap":{"before":before,"expected_reject":reject.reject_message,
            "stable_image_sha256":digest(&stable)},
        "keep":{"same_artifact_and_contract":true,"before":before_keep,"after":after_keep,
            "stable_image_sha256":digest(&keep_stable)},"cleared":cleared})
}
