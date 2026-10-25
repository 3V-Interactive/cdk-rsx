//! Committed bounded clear, whole-message rollback and partial-state reopening.
use super::*;

fn expected(removed: [usize; 3]) -> Vec<u64> {
    let hash_order: Vec<u64> = [113, 97, 81, 65]
        .into_iter()
        .chain((0..50).rev())
        .chain((1..16).flat_map(|branch| [97 + branch, 81 + branch, 65 + branch, 49 + branch]))
        .collect();
    let counts = [48 - removed[0], 114 - removed[1], 114 - removed[2]];
    let mut result = vec![
        counts[0] as u64,
        counts[1] as u64,
        counts[2] as u64,
        (1 + 2 * counts[0] + 3 * counts[1] + counts[2]) as u64,
    ];
    result.extend((removed[0] as u64)..48);
    for count in &removed[1..] {
        let mut survivors = hash_order[*count..].to_vec();
        survivors.sort_unstable();
        result.extend(survivors);
    }
    result
}

fn inspect(pic: &PocketIc, cid: Principal, removed: [usize; 3]) -> Vec<u64> {
    let actual: Vec<u64> = query(pic, cid, "clear_verify", ());
    assert_eq!(actual, expected(removed));
    actual
}

fn step(pic: &PocketIc, cid: Principal, removed: &mut [usize; 3], kind: u8, budget: u64) {
    let total = if kind == 0 { 48 } else { 114 };
    let index = usize::from(kind);
    let count = budget.min((total - removed[index]) as u64);
    let actual: Vec<u64> = update(pic, cid, "clear_step", (kind, budget));
    removed[index] += count as usize;
    assert_eq!(actual, [count, (total - removed[index]) as u64]);
    inspect(pic, cid, *removed);
}

pub(super) fn run(pic: &PocketIc, cid: Principal, wasm: &[u8]) -> Value {
    let prepared: Vec<u64> = update(pic, cid, "clear_prepare", ());
    assert_eq!(prepared, expected([0; 3]));
    reclaim(pic, cid);
    let mut removed = [0usize; 3];
    let initial = memory(pic, cid);
    for kind in 0..3u8 {
        let before = memory(pic, cid);
        let stable = pic.get_stable_memory(cid);
        step(pic, cid, &mut removed, kind, 0);
        assert_eq!(memory(pic, cid), before);
        assert_eq!(pic.get_stable_memory(cid), stable);
    }
    step(pic, cid, &mut removed, 0, 8);
    for kind in 1..3u8 {
        step(pic, cid, &mut removed, kind, 1);
        step(pic, cid, &mut removed, kind, 7);
    }
    let mut traps = Vec::new();
    for kind in 0..3u8 {
        // The 65 distinct hashes create the same tree for leaf capacities 16
        // and 64. After budgets 1 and 7, Hash clears IDs 45..0 and 52 entries
        // in branches 1..13. HashMap queues 51 short entries + 14 drained
        // leaves (64 + 1); 47 ordinary entries free immediately. HashSet queues
        // 98 entries + 14 leaves (64 + 48). Eight survivors cross KEEP.
        let budget = if kind == 0 { 17u64 } else { 98 };
        let before = memory(pic, cid);
        let survivors = inspect(pic, cid, removed);
        let stable = pic.get_stable_memory(cid);
        let reject = pic
            .update_call(
                cid,
                Principal::anonymous(),
                "clear_trap",
                candid::encode_args((kind, budget)).unwrap(),
            )
            .expect_err("committed bounded clear must trap");
        assert!(
            reject
                .reject_message
                .contains("intentional bounded clear rollback")
        );
        assert_eq!(memory(pic, cid), before);
        assert_eq!(inspect(pic, cid, removed), survivors);
        assert_eq!(pic.get_stable_memory(cid), stable);
        step(pic, cid, &mut removed, kind, budget);
        traps.push(json!({"kind":kind,"budget":budget,"before":before,
            "survivors_before":survivors,"stable_image_sha256":digest(&stable),
            "expected_reject":reject.reject_message,"after_retry":expected(removed)}));
    }
    assert_eq!(removed, [25, 106, 106]);
    reclaim(pic, cid);
    let before_keep = memory(pic, cid);
    let survivors = inspect(pic, cid, removed);
    assert_eq!(&survivors[..4], &[23, 8, 8, 79]);
    let stable = pic.get_stable_memory(cid);
    for _ in 0..64 {
        pic.tick();
    }
    pic.upgrade_eop_canister(cid, wasm.to_vec(), candid::encode_args(()).unwrap(), None)
        .expect("partially cleared collections survive same-contract KEEP");
    assert_eq!(
        pic.canister_status(cid, None).unwrap().module_hash,
        Some(Sha256::digest(wasm).to_vec())
    );
    assert_eq!(inspect(pic, cid, removed), survivors);
    let after_keep = memory(pic, cid);
    assert_eq!(after_keep["state"], before_keep["state"]);
    assert_eq!(after_keep["stats"], before_keep["stats"]);
    assert_eq!(pic.get_stable_memory(cid), stable);
    step(pic, cid, &mut removed, 0, 1);
    for kind in 0..3u8 {
        step(pic, cid, &mut removed, kind, u64::MAX);
    }
    reclaim(pic, cid);
    let drained = memory(pic, cid);
    assert_eq!(inspect(pic, cid, removed), [0, 0, 0, 1]);
    let refilled: Vec<u64> = update(pic, cid, "clear_prepare", ());
    assert_eq!(refilled, expected([0; 3]));
    removed = [0; 3];
    for kind in 0..3u8 {
        step(pic, cid, &mut removed, kind, u64::MAX);
    }
    reclaim(pic, cid);
    let final_memory = memory(pic, cid);
    assert_eq!(inspect(pic, cid, removed), [0, 0, 0, 1]);
    assert_eq!(final_memory["stats"][0], drained["stats"][0]);
    assert_eq!(final_memory["stats"][1], drained["stats"][1]);
    json!({"collections":["Map","HashMap","HashSet"],"initial_entries":[48,114,114],
        "reference_weights":[2,3,1],"pinned_cell_references":1,
        "ordered_minimum_left_full_right_leaves":true,
        "hash_collision_entries":50,"hash_distinct_groups":65,"hash_path_node_levels":16,
        "candidate_release_batch_geometry":{"source_derived":true,"capacity":64,
            "hash_map_trap":{"pooled_entries":51,"ordinary_entries":47,
                "private_nodes":14,"queued_slots":65,"flush_lengths":[64,1]},
            "hash_set_trap":{"pooled_entries":98,"private_nodes":14,
                "queued_slots":112,"flush_lengths":[64,48]},
            "whole_refill_drain":{"private_nodes_each":30,
                "hash_map_queued_slots":87,"hash_set_queued_slots":144}},
        "actual_ids_payloads_and_reference_counts_checked":true,
        "zero_budget_preserves_state":true,"initial":initial,"traps":traps,
        "partial_keep":{"before":before_keep,"after":after_keep,"survivors":survivors,
            "stable_image_sha256":digest(&stable),"same_artifact_and_contract":true},
        "maximum_budget_and_refill":true,"drained":drained,"final":final_memory})
}
