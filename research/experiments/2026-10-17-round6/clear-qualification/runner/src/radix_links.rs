//! Actual IC publication of a changed link at dense edge 254, sorted index 64.
use super::*;

fn expected(collapsed: bool) -> Vec<Vec<u8>> {
    let mut keys = vec![vec![0x10]];
    for edge in (0..=126u8).step_by(2) {
        keys.push(vec![0x80, edge]);
    }
    let mut selected = vec![0x80, 254];
    if collapsed {
        selected.push(4);
        selected.resize(43, 0xaa);
    }
    keys.push(selected);
    keys
}

fn inspect(pic: &PocketIc, cid: Principal, collapsed: bool) -> Vec<Vec<u8>> {
    let keys: Vec<Vec<u8>> = query(pic, cid, "radix_links_verify", ());
    assert_eq!(keys, expected(collapsed));
    keys
}

pub(super) fn run(pic: &PocketIc, cid: Principal, wasm: &[u8]) -> Value {
    let initial = memory(pic, cid);
    assert_eq!(update::<u64, _>(pic, cid, "radix_links_prepare", ()), 66);
    let initial_keys = inspect(pic, cid, false);
    let before_trap = memory(pic, cid);
    let stable_before_trap = pic.get_stable_memory(cid);
    let reject = pic
        .update_call(
            cid,
            Principal::anonymous(),
            "radix_links_trap",
            candid::encode_args(()).unwrap(),
        )
        .expect_err("dense parent publication must trap");
    assert!(
        reject
            .reject_message
            .contains("intentional radix parent-link rollback")
    );
    assert_eq!(inspect(pic, cid, false), initial_keys);
    assert_eq!(memory(pic, cid), before_trap);
    assert_eq!(pic.get_stable_memory(cid), stable_before_trap);

    assert_eq!(update::<u64, _>(pic, cid, "radix_links_mutate", ()), 66);
    let collapsed_keys = inspect(pic, cid, true);
    reclaim(pic, cid);
    let before_keep = memory(pic, cid);
    let stable_before_keep = pic.get_stable_memory(cid);
    for _ in 0..64 {
        pic.tick();
    }
    pic.upgrade_eop_canister(cid, wasm.to_vec(), candid::encode_args(()).unwrap(), None)
        .expect("collapsed long prefix survives same-contract KEEP");
    assert_eq!(
        pic.canister_status(cid, None).unwrap().module_hash,
        Some(Sha256::digest(wasm).to_vec())
    );
    assert_eq!(inspect(pic, cid, true), collapsed_keys);
    let after_keep = memory(pic, cid);
    assert_eq!(after_keep["state"], before_keep["state"]);
    assert_eq!(after_keep["stats"], before_keep["stats"]);
    assert_eq!(pic.get_stable_memory(cid), stable_before_keep);

    assert_eq!(update::<u64, _>(pic, cid, "radix_links_clear", ()), 66);
    assert!(query::<Vec<Vec<u8>>, _>(pic, cid, "radix_links_verify", ()).is_empty());
    assert_eq!(query::<Vec<u64>, _>(pic, cid, "inline_verify", ()), [0; 4]);
    reclaim(pic, cid);
    let final_memory = memory(pic, cid);
    assert_eq!(final_memory["state"], initial["state"]);
    assert_eq!(final_memory["stats"][0], initial["stats"][0]);
    assert_eq!(final_memory["stats"][1], initial["stats"][1]);
    json!({
        "dense_parent_children":65,"selected_edge":254,"sorted_child_index":64,
        "descendant_promotions":[0,4,16],"unchanged_links_checked":true,
        "collapsed_prefix_bytes":41,"initial_keys":initial_keys,"collapsed_keys":collapsed_keys,
        "trap":{"before":before_trap,"expected_reject":reject.reject_message,
            "stable_image_sha256":digest(&stable_before_trap),"retry_committed":true},
        "keep":{"before":before_keep,"after":after_keep,"same_artifact_and_contract":true,
            "stable_image_sha256":digest(&stable_before_keep)},
        "drained_entries":66,"final":final_memory
    })
}
