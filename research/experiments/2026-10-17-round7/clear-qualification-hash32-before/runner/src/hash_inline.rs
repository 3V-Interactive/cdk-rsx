//! Committed inline leaf promotion and splitting through the ordinary SDK.
use super::*;

fn expected(stage: u8) -> Vec<u64> {
    let end = if stage == 0 { 64 } else { 65 };
    let mut entries: Vec<(u64, u64)> = (0..end).map(|rank| (rank, rank)).collect();
    if stage == 1 {
        entries.push((256, 1000));
    }
    entries
        .into_iter()
        .flat_map(|(key, value)| [key, value])
        .collect()
}

fn inspect(pic: &PocketIc, cid: Principal, stage: u8) -> Vec<u64> {
    let actual: Vec<u64> = query(pic, cid, "hash_inline_verify", ());
    assert_eq!(actual, expected(stage));
    actual
}

pub(super) fn run(pic: &PocketIc, cid: Principal, wasm: &[u8]) -> Value {
    assert_eq!(update::<u64, _>(pic, cid, "hash_inline_prepare", ()), 64);
    reclaim(pic, cid);
    let prepared = inspect(pic, cid, 0);
    let before = memory(pic, cid);
    let stable = pic.get_stable_memory(cid);
    let reject = pic
        .update_call(
            cid,
            Principal::anonymous(),
            "hash_inline_trap",
            candid::encode_args(()).unwrap(),
        )
        .expect_err("committed inline collision promotion and split must trap");
    assert!(
        reject
            .reject_message
            .contains("intentional inline hash rollback")
    );
    assert_eq!(inspect(pic, cid, 0), prepared);
    assert_eq!(memory(pic, cid), before);
    assert_eq!(pic.get_stable_memory(cid), stable);
    assert_eq!(update::<u64, _>(pic, cid, "hash_inline_mutate", ()), 66);
    let changed = inspect(pic, cid, 1);
    reclaim(pic, cid);
    let before_keep = memory(pic, cid);
    let keep_stable = pic.get_stable_memory(cid);
    for _ in 0..64 {
        pic.tick();
    }
    pic.upgrade_eop_canister(cid, wasm.to_vec(), candid::encode_args(()).unwrap(), None)
        .expect("inline collision and split survive same-contract KEEP");
    assert_eq!(
        pic.canister_status(cid, None).unwrap().module_hash,
        Some(Sha256::digest(wasm).to_vec())
    );
    assert_eq!(inspect(pic, cid, 1), changed);
    let after_keep = memory(pic, cid);
    assert_eq!(after_keep["state"], before_keep["state"]);
    assert_eq!(after_keep["stats"], before_keep["stats"]);
    assert_eq!(pic.get_stable_memory(cid), keep_stable);
    assert_eq!(update::<u64, _>(pic, cid, "hash_inline_collapse", ()), 65);
    let after_collapse = inspect(pic, cid, 2);
    assert_eq!(
        update::<Vec<u64>, _>(pic, cid, "hash_inline_clear", (1u64,)),
        [1, 64]
    );
    let partial: Vec<u64> = query(pic, cid, "hash_inline_verify", ());
    assert_eq!(partial.len(), 128);
    assert!(
        partial
            .chunks_exact(2)
            .all(|pair| pair[0] <= 64 && pair[0] == pair[1])
    );
    assert!(
        partial
            .chunks_exact(2)
            .map(|pair| pair[0])
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            == 64
    );
    assert_eq!(
        update::<Vec<u64>, _>(pic, cid, "hash_inline_clear", (u64::MAX,)),
        [64, 0]
    );
    assert!(query::<Vec<u64>, _>(pic, cid, "hash_inline_verify", ()).is_empty());
    assert_eq!(update::<u64, _>(pic, cid, "hash_inline_prepare", ()), 64);
    assert_eq!(inspect(pic, cid, 0), prepared);
    assert_eq!(
        update::<Vec<u64>, _>(pic, cid, "hash_inline_clear", (u64::MAX,)),
        [64, 0]
    );
    assert!(query::<Vec<u64>, _>(pic, cid, "hash_inline_verify", ()).is_empty());
    reclaim(pic, cid);
    json!({"prepared_entries":64,"prepared":prepared,"after_retry":changed,
        "same_hash_unequal_key_promotion":true,"distinct_hash_groups_after_mutation":65,
        "all_zero_key_hash_and_value":true,
        "late_trap":{"before":before,"expected_reject":reject.reject_message,
            "stable_image_sha256":digest(&stable)},
        "keep":{"same_artifact_and_contract":true,"before":before_keep,"after":after_keep,
            "stable_image_sha256":digest(&keep_stable)},
        "after_collision_removal_and_zero_reinsert":after_collapse,
        "bounded_clear_budget_one":true,"clear_and_refill":true})
}
