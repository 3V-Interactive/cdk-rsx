//! Real IC execution smoke qualification. All process state is rooted in ver1.
mod actor;
use candid::Principal;
use ic_management_canister_types::{
    CanisterInstallMode, CanisterSettings, InstallCodeArgs, UpgradeFlags, WasmMemoryPersistence,
};
use pocket_ic::common::rest::RawEffectivePrincipal;
use pocket_ic::{PocketIc, PocketIcBuilder, call_candid_as};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

const WASM64_LIMIT: u64 = 6 * 1024 * 1024 * 1024;
const HIGH_ADDRESS: u64 = (1u64 << 32) + 16 * 1024 * 1024 + 64 + 65536 + 123;
const HIGH_MARKER: &[u8; 16] = b"ICRM64-HIGH-PAGE";

fn verify_manifest(root: &Path, manifest: &str) {
    assert!(
        !manifest.is_empty(),
        "qualification manifest must not be empty"
    );
    for entry in manifest.lines() {
        let (expected, relative) = entry.split_once("  ").expect("SHA256 manifest entry");
        let bytes = std::fs::read(root.join(relative)).expect("manifest file must exist");
        assert_eq!(
            format!("{:x}", Sha256::digest(bytes)),
            expected,
            "qualification source or artifact changed: {relative}; rebuild before running"
        );
    }
}

fn words(bytes: &[u8]) -> Vec<u64> {
    assert_eq!(bytes.len() % 8, 0);
    bytes
        .as_chunks::<8>()
        .0
        .iter()
        .map(|b| u64::from_le_bytes(*b))
        .collect()
}

// Installation debits drain by scheduler round. These idle rounds keep the
// deliberate replacement/anchor failures testing their intended guards rather
// than the IC's independent install_code rate limiter. Limits stay enabled.
fn settle_install_debit(pic: &PocketIc) {
    for _ in 0..64 {
        pic.tick();
    }
}

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let source_manifest =
        std::fs::read_to_string(root.join("target/ic/source-after-build.sha256")).unwrap();
    assert_eq!(
        source_manifest,
        std::fs::read_to_string(root.join("target/ic/source-before-build.sha256")).unwrap(),
        "implementation sources must stay frozen across the three-artifact build"
    );
    let artifact_manifest = std::fs::read_to_string(root.join("target/ic/SHA256SUMS")).unwrap();
    verify_manifest(&root, &source_manifest);
    verify_manifest(&root, &artifact_manifest);
    let mut artifact_inspection = serde_json::Map::new();
    for name in [
        "memory-demo-v1",
        "memory-demo-v2",
        "memory-demo-stable-placement",
    ] {
        let inspection: serde_json::Value = serde_json::from_slice(
            &std::fs::read(root.join(format!("target/ic/{name}.inspect.json"))).unwrap(),
        )
        .unwrap();
        assert!(
            inspection["simd_operators"].as_u64().unwrap() > 0,
            "default artifact emitted no SIMD: {name}"
        );
        artifact_inspection.insert(name.to_owned(), inspection);
    }
    let server = std::env::var_os("POCKET_IC_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("tmp/pocketic16/pocket-ic"));
    assert!(
        server.is_file(),
        "set POCKET_IC_BIN to PocketIC server 16, or run tools/wasm-retain/smoke.sh"
    );
    let server_version = std::process::Command::new(&server)
        .arg("--version")
        .output()
        .unwrap();
    assert!(server_version.status.success());
    let server_version = String::from_utf8(server_version.stdout).unwrap();
    assert!(
        server_version.trim() == "pocket-ic-server 16.0.0",
        "PocketIC 16.0.0 is required"
    );
    let pic = PocketIcBuilder::new()
        .with_application_subnet()
        .with_server_binary(server)
        .build();
    let cid = pic.create_canister();
    pic.add_cycles(cid, 10_000_000_000_000);
    let v1 = std::fs::read(root.join("target/ic/memory-demo-v1.wasm")).unwrap();
    let v2 = std::fs::read(root.join("target/ic/memory-demo-v2.wasm")).unwrap();
    let memory_profile: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("target/ic/memory-demo-v1.memory.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(memory_profile["profile"], "icrustmem-retained-wasm64-v1");
    assert_eq!(memory_profile["memory64"], true);
    assert_eq!(memory_profile["pointer_width"], 64);
    assert_eq!(memory_profile["address_limit"], WASM64_LIMIT);
    pic.install_canister(cid, v1.clone(), vec![], None);
    let profile = |canister| {
        let values = words(
            &pic.query_call(canister, Principal::anonymous(), "memory_profile", vec![])
                .unwrap(),
        );
        assert_eq!(values.len(), 3);
        assert_eq!(values[0], 64, "Rust must actually use 64-bit pointers");
        assert_eq!(values[2], WASM64_LIMIT);
        assert_eq!(values[1] % 65536, 0);
        values
    };
    profile(cid);
    let state = || {
        let bytes = pic
            .query_call(cid, Principal::anonymous(), "state", vec![])
            .unwrap();
        assert_eq!(bytes.len(), 32);
        let values: Vec<u64> = bytes
            .as_chunks::<8>()
            .0
            .iter()
            .map(|b| u64::from_le_bytes(*b))
            .collect();
        values
    };
    let update =
        |method: &str, arg: Vec<u8>| pic.update_call(cid, Principal::anonymous(), method, arg);
    assert_eq!(state(), vec![7, 111, 0, 0]);
    let instructions = update("map_fill", vec![]).unwrap();
    let instructions = i64::from_le_bytes(instructions.try_into().unwrap());
    println!(
        "IC instrumented instructions, hybrid store reopen + 256 retained-map inserts: {instructions}"
    );
    let stable_cid = pic.create_canister();
    pic.add_cycles(stable_cid, 10_000_000_000_000);
    let stable = std::fs::read(root.join("target/ic/memory-demo-stable-placement.wasm")).unwrap();
    pic.install_canister(stable_cid, stable.clone(), vec![], None);
    profile(stable_cid);
    let stable_instructions = pic
        .update_call(stable_cid, Principal::anonymous(), "map_fill", vec![])
        .unwrap();
    let stable_instructions = i64::from_le_bytes(stable_instructions.try_into().unwrap());
    println!(
        "IC instrumented instructions, hybrid store reopen + 256 stable-placement map inserts: {stable_instructions}"
    );
    let mut samples = vec![
        serde_json::json!({"workload": "ordered_insert_empty_map", "operations": 256,
        "retained_instructions": instructions, "stable64_instructions": stable_instructions}),
    ];
    for method in [
        "bench_read_hot",
        "bench_read_varied",
        "bench_update_hot",
        "bench_update_varied",
    ] {
        let retained = pic
            .update_call(cid, Principal::anonymous(), method, vec![])
            .unwrap();
        let stable = pic
            .update_call(stable_cid, Principal::anonymous(), method, vec![])
            .unwrap();
        let retained = i64::from_le_bytes(retained.try_into().unwrap());
        let stable = i64::from_le_bytes(stable.try_into().unwrap());
        println!(
            "IC instrumented instructions, {method} x1000: retained={retained}, stable64={stable}"
        );
        samples.push(serde_json::json!({"workload": method, "operations": 1000,
            "retained_instructions": retained, "stable64_instructions": stable}));
    }
    let map_handle = |canister| {
        let handle = pic
            .query_call(canister, Principal::anonymous(), "map_handle", vec![])
            .unwrap();
        assert_eq!(
            handle.len(),
            32,
            "public handles include a 128-bit store identity"
        );
        handle
    };
    let retained_handle = map_handle(cid);
    let stable_handle = map_handle(stable_cid);
    assert_eq!(
        retained_handle[..16],
        stable_handle[..16],
        "both storage placements share the canister-local graph namespace"
    );
    let mut wrong_namespace = retained_handle.clone();
    wrong_namespace[0] ^= 0xff;
    let probe_handle = |canister, handle: &[u8], foreign: bool| {
        let response = pic
            .query_call(
                canister,
                Principal::anonymous(),
                "probe_map_handle",
                handle.to_vec(),
            )
            .unwrap();
        if foreign {
            assert_eq!(response, vec![1], "foreign store must return WrongStore");
        } else {
            let mut expected = vec![0];
            expected.extend_from_slice(&597u64.to_le_bytes());
            assert_eq!(response, expected, "the original handle must remain usable");
        }
    };
    probe_handle(cid, &retained_handle, false);
    probe_handle(stable_cid, &stable_handle, false);
    probe_handle(cid, &wrong_namespace, true);
    probe_handle(stable_cid, &wrong_namespace, true);
    let mut report = serde_json::json!({
        "schema": "icrustmem.ic-instruction-samples.v3",
        "server": server_version.trim(),
        "rust_toolchain": std::fs::read_to_string(root.join("target/ic/toolchain.txt")).unwrap(),
        "artifact_sha256": artifact_manifest,
        "artifact_inspection": artifact_inspection,
        "source_sha256": source_manifest,
        "qualification_harness_sha256": {
            "main.rs": format!("{:x}", Sha256::digest(include_bytes!("main.rs"))),
            "actor.rs": format!("{:x}", Sha256::digest(include_bytes!("actor.rs"))),
        },
        "provenance_checked_before_execution_and_report": true,
        "memory_profile": memory_profile,
        "configuration": "PocketIC application subnet default; wasm64; one HybridMemory store with a retained catalog, scoped write capabilities and both physical stores. Fixed default root plus explicit retained scores root; only scores Map allocation placement changes retained vs stable64. Same split-index/payload map and custom transient allocator. Small benchmark canisters keep default settings; separate >4GiB qualification canister explicitly sets a 6GiB wasm memory limit",
        "metric": "ic0.performance_counter(0) difference from entrypoint body start through store/module reopen and operation loop; Module::update per put (including root validation/encoding), one Module::read for each 1000-read loop; excludes final reply and any post-return accounting; not a cycles or full replicated-cost measurement",
        "workload": "u64 keys/values; empty map initialized during install in the explicit scores attachment; insert keys0..255 with value3*key; hot repeats key199; varied key=(i*73)%256; updates replace with same value; independent module transaction per put; no application cache",
        "comparison_note": "Both samples now use the same unified store; the stable sample changes Map placement, not the whole store backend. Earlier retained-versus-standalone-stable-store counters measure a different design and are not an isolated performance baseline.",
        "handle_qualification": {
            "encoded_resource_id_bytes": 32,
            "one_namespace_for_both_placements": true,
            "tampered_namespace_rejected_in_both_placements": true,
            "scope": "canister-local graph identities; not globally unique cross-canister identities or authentication tokens"
        },
        "repetitions": 1,
        "upgrade_harness": "64 idle PocketIC rounds before each upgrade attempt drain install_code scheduling debit; rate limits remain enabled, and benchmark samples are completed first",
        "mutation_failure": "direct IC trap; host rollback covers all write scopes and both physical memories",
        "samples": samples,
    });

    let stable_lookup = || {
        let response = pic
            .query_call(
                stable_cid,
                Principal::anonymous(),
                "map_get",
                199u64.to_le_bytes().to_vec(),
            )
            .unwrap();
        assert_eq!(response[0], 1);
        u64::from_le_bytes(response[1..].try_into().unwrap())
    };
    assert_eq!(stable_lookup(), 597);
    settle_install_debit(&pic);
    pic.upgrade_eop_canister(stable_cid, stable, vec![], None)
        .unwrap();
    assert_eq!(
        stable_lookup(),
        597,
        "stable-placed map reopens through the same hybrid store after binary replacement"
    );
    assert_eq!(map_handle(stable_cid), stable_handle);
    probe_handle(stable_cid, &wrong_namespace, true);
    let map_get = || {
        let response = pic
            .query_call(
                cid,
                Principal::anonymous(),
                "map_get",
                199u64.to_le_bytes().to_vec(),
            )
            .unwrap();
        assert_eq!(response[0], 1);
        u64::from_le_bytes(response[1..].try_into().unwrap())
    };
    assert_eq!(map_get(), 597);
    update("put", 12345u64.to_le_bytes().to_vec()).unwrap();
    update("dirty_runtime", vec![]).unwrap();
    assert_eq!(state(), vec![12345, 999, 888, 65536]);
    update("allocator_churn", vec![]).unwrap();
    assert_eq!(state(), vec![12345, 999, 888, 65536]);
    let trap_error = update("trap_after_write", vec![]).unwrap_err();
    assert!(format!("{trap_error:?}").contains("intentional rollback probe"));
    assert_eq!(
        state()[0],
        12345,
        "trapping execution must roll back durable writes"
    );
    settle_install_debit(&pic);
    let err = pic
        .upgrade_canister(cid, v2.clone(), vec![], None)
        .unwrap_err();
    assert!(format!("{err:?}").contains("wasm_memory_persistence"));
    assert_eq!(
        state(),
        vec![12345, 999, 888, 65536],
        "failed upgrade preserves old runtime"
    );
    settle_install_debit(&pic);
    let replaced = call_candid_as::<_, ()>(
        &pic,
        Principal::management_canister(),
        RawEffectivePrincipal::CanisterId(cid.as_slice().to_vec()),
        Principal::anonymous(),
        "install_code",
        (InstallCodeArgs {
            mode: CanisterInstallMode::Upgrade(Some(UpgradeFlags {
                skip_pre_upgrade: None,
                wasm_memory_persistence: Some(WasmMemoryPersistence::Replace),
            })),
            canister_id: cid,
            wasm_module: v2.clone(),
            arg: vec![],
            sender_canister_version: None,
        },),
    );
    let replaced_error = format!("{:?}", replaced.unwrap_err());
    assert!(
        replaced_error.contains("memory contract rejected"),
        "unexpected explicit-replace rejection: {replaced_error}"
    );
    assert_eq!(
        state(),
        vec![12345, 999, 888, 65536],
        "explicit replace fails closed with missing anchor"
    );
    let stripped = strip_custom(&v2, b"icp:private enhanced-orthogonal-persistence");
    settle_install_debit(&pic);
    let err = pic
        .upgrade_eop_canister(cid, stripped, vec![], None)
        .unwrap_err();
    assert!(format!("{err:?}").contains("enhanced orthogonal persistence"));
    assert_eq!(map_get(), 597);
    settle_install_debit(&pic);
    pic.upgrade_eop_canister(cid, v2.clone(), vec![], None)
        .unwrap();
    assert_eq!(
        state(),
        vec![12345, 222, 0, 0],
        "durable data survives, new statics/BSS initialize"
    );
    assert_eq!(
        map_get(),
        597,
        "collection nodes/root handles survive upgrade"
    );
    assert_eq!(map_handle(cid), retained_handle);
    probe_handle(cid, &wrong_namespace, true);
    update("allocator_churn", vec![]).unwrap();
    update("dirty_runtime", vec![]).unwrap();
    update("allocator_churn", vec![]).unwrap();
    assert_eq!(state(), vec![12345, 999, 888, 65536]);
    update("corrupt_anchor", vec![]).unwrap();
    settle_install_debit(&pic);
    let err = pic
        .upgrade_eop_canister(cid, v2.clone(), vec![], None)
        .unwrap_err();
    assert!(format!("{err:?}").contains("memory contract rejected"));

    report["actor_install_qualification"] = actor::qualify(&pic, &v1, &v2);
    report["upgrade_qualification"] = qualify_upgrades(&pic, &v1, &v2);
    report["hybrid_qualification"] = qualify_hybrid(&pic, &v1, &v2);
    report["typed_field_qualification"] = qualify_typed_fields(&pic, &v1, &v2);
    report["dynamic_upgrade_qualification"] = qualify_dynamic_upgrade(&pic, &v1, &v2);
    report["stable64_high_address_qualification"] = qualify_stable_high(&pic, &v1, &v2);
    report["scale_qualification"] = qualify_scale(&pic, &v1, &v2);

    // A separate canister exercises actual addresses beyond wasm32's range.
    // It does not distort the small-heap instruction workloads above.
    let high_cid = pic.create_canister_with_settings(
        None,
        Some(CanisterSettings {
            wasm_memory_limit: Some(WASM64_LIMIT.into()),
            reserved_cycles_limit: Some(100_000_000_000_000u128.into()),
            ..Default::default()
        }),
    );
    pic.add_cycles(high_cid, 100_000_000_000_000);
    pic.install_canister(high_cid, v1, vec![], None);
    let before_growth = profile(high_cid);
    assert!(before_growth[1] < 1u64 << 32);
    let high = words(
        &pic.update_call(
            high_cid,
            Principal::anonymous(),
            "high_address_write",
            vec![],
        )
        .unwrap(),
    );
    assert_eq!(high.len(), 2);
    assert_eq!(high[0], HIGH_ADDRESS);
    assert!(
        high[1] > 1u64 << 32,
        "arena-relative lengths must stay 64-bit"
    );
    let after_growth = profile(high_cid);
    assert!(
        after_growth[1] > 1u64 << 32,
        "IC must actually grow and execute a memory64 heap beyond 4GiB"
    );
    assert!(after_growth[1] <= WASM64_LIMIT);
    let high_read = || {
        let response = pic
            .query_call(
                high_cid,
                Principal::anonymous(),
                "high_address_read",
                vec![],
            )
            .unwrap();
        assert_eq!(response.len(), 24);
        assert_eq!(&response[..16], HIGH_MARKER);
        u64::from_le_bytes(response[16..].try_into().unwrap())
    };
    assert_eq!(high_read(), high[1]);
    let trap_error = pic
        .update_call(
            high_cid,
            Principal::anonymous(),
            "high_address_trap",
            vec![],
        )
        .unwrap_err();
    assert!(format!("{trap_error:?}").contains("intentional high-address rollback probe"));
    assert_eq!(high_read(), high[1], "trap rolls back high-address writes");
    let extended = words(
        &pic.update_call(
            high_cid,
            Principal::anonymous(),
            "high_address_extend",
            vec![],
        )
        .unwrap(),
    );
    assert_eq!(extended.len(), 1);
    assert!(extended[0] > high[1]);
    assert_eq!(high_read(), extended[0]);
    let before_upgrade = profile(high_cid);
    settle_install_debit(&pic);
    pic.upgrade_eop_canister(high_cid, v2, vec![], None)
        .unwrap();
    assert_eq!(high_read(), extended[0]);
    let after_upgrade = profile(high_cid);
    assert_eq!(after_upgrade, before_upgrade);
    assert!(after_upgrade[1] >= after_growth[1]);
    assert_eq!(
        words(
            &pic.query_call(high_cid, Principal::anonymous(), "state", vec![])
                .unwrap()
        ),
        vec![7, 222, 0, 0],
        "store and fresh runtime remain usable beside retained high-address data"
    );
    report["qualification"] = serde_json::json!({
        "pointer_width_bits": after_upgrade[0],
        "high_address_bytes": HIGH_ADDRESS,
        "high_arena_offset_bytes": HIGH_ADDRESS - 16 * 1024 * 1024 - 64,
        "memory_before_growth_bytes": before_growth[1],
        "memory_after_growth_bytes": after_growth[1],
        "memory_after_upgrade_bytes": after_upgrade[1],
        "retained_logical_length_bytes": extended[0],
        "high_address_marker_survived_keep_upgrade": true,
        "high_address_trap_rollback": true,
        "partial_page_and_new_page_growth_zeroed": true,
        "wasm_memory_limit_bytes": WASM64_LIMIT,
        "settings_note": "Separate canister; explicit 6GiB wasm limit, 100T reserved-cycles limit, added 100T cycles; other settings default. High-address probing demonstrates crossing 4GiB, not filling every byte of the 6GiB ceiling."
    });
    let report_path = std::env::var_os("ICRUSTMEM_IC_REPORT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("tests/ic/measurements.json"));
    assert!(
        !report_path.is_absolute(),
        "report path must be relative to ver1"
    );
    assert!(
        !report_path
            .components()
            .any(|part| matches!(part, std::path::Component::ParentDir)),
        "report path must stay within ver1"
    );
    // A report must describe the frozen implementation and artifacts actually
    // tested, even when this executable is invoked directly after a build.
    verify_manifest(&root, &source_manifest);
    verify_manifest(&root, &artifact_manifest);
    std::fs::write(
        root.join(report_path),
        serde_json::to_string_pretty(&report).unwrap() + "\n",
    )
    .unwrap();
    println!(
        "PASS: dynamic nested upgrade with 32 mixed-placement children and a shared alias, bounded reopening with 1024 nested children and 8192 retirements, sparse stable64 upgrade/rollback above 4GiB, resumable typed upgrade across binary replacement, atomic conversion rollback/publication, same-shape semantic revisions, fixed default and named roots, one mixed retained/stable graph, bidirectional cross-store references, ignored mutation errors trap and restore all earlier scopes across both stores, stable-child-preserving schema conversion, global reclamation, wasm64 retained upgrade above 4GiB, high-address growth/zeroing/rollback, changed statics/BSS, cross-message transient lifetime, allocator reuse, trap rollback, missing keep/section rejection, explicit replace rejection, corrupt anchor rejection"
    );
}

fn qualify_dynamic_upgrade(pic: &PocketIc, v1: &[u8], v2: &[u8]) -> serde_json::Value {
    let cid = pic.create_canister();
    pic.add_cycles(cid, 100_000_000_000_000);
    pic.install_canister(cid, v1.to_vec(), vec![], None);
    let update = |method| {
        pic.update_call(cid, Principal::anonymous(), method, vec![])
            .unwrap()
    };
    let query = |method| {
        pic.query_call(cid, Principal::anonymous(), method, vec![])
            .unwrap()
    };
    let original = update("dynamic_upgrade_init");
    assert_eq!(original.len(), 40 + 32 * 4 * 32);
    let original_fields = words(&original[..40]);
    assert_eq!(&original_fields[..2], &[1, 32]);
    assert_eq!(original_fields[4], 0);
    assert_eq!(words(&update("dynamic_upgrade_begin")), vec![1, 0]);
    let frozen_progress = query("dynamic_upgrade_progress");
    let frozen_snapshot = query("dynamic_upgrade_snapshot");
    let rejected = pic
        .update_call(
            cid,
            Principal::anonymous(),
            "dynamic_upgrade_frozen_write",
            vec![],
        )
        .unwrap_err();
    assert!(
        rejected
            .reject_message
            .contains("storage mutation failed: Busy")
    );
    assert_eq!(query("dynamic_upgrade_progress"), frozen_progress);
    assert_eq!(query("dynamic_upgrade_snapshot"), frozen_snapshot);
    let first = words(&update("dynamic_upgrade_step"));
    assert_eq!(
        first[0], 1,
        "first bounded batch must leave nested work to resume"
    );
    let progress = query("dynamic_upgrade_progress");
    let before_upgrade = query("dynamic_upgrade_snapshot");
    assert_eq!(&before_upgrade[..24], &original[..24]);
    assert_eq!(&before_upgrade[40..], &original[40..]);
    settle_install_debit(pic);
    pic.upgrade_eop_canister(cid, v2.to_vec(), vec![], None)
        .unwrap();
    assert_eq!(query("dynamic_upgrade_progress"), progress);
    assert_eq!(query("dynamic_upgrade_snapshot"), before_upgrade);
    let mut turns = 0;
    let items;
    loop {
        turns += 1;
        assert!(turns < 4096, "nested upgrade must finish cooperative work");
        let result = words(&update("dynamic_upgrade_step"));
        if result[0] == 6 {
            items = result[1];
            break;
        }
    }
    let mut reclaim_turns = 0;
    loop {
        reclaim_turns += 1;
        assert!(reclaim_turns < 4096);
        if words(&update("dynamic_upgrade_reclaim"))[0] == 0 {
            break;
        }
    }
    let converted = query("dynamic_upgrade_snapshot");
    let converted_fields = words(&converted[..40]);
    assert_eq!(&converted_fields[..2], &[2, 32]);
    assert_eq!(converted_fields[2], original_fields[2] + 32 * 4 * 2000);
    // Each child drops one Blob and adds one Cell plus one Map; the root adds
    // another Cell. All old roots/maps/cells/modules and driver metadata vanish.
    assert_eq!(converted_fields[3], original_fields[3] + 32 + 1);
    assert_eq!(converted_fields[4], 0);
    for (old, new) in original[40..]
        .as_chunks::<{ 4 * 32 }>()
        .0
        .iter()
        .zip(converted[40..].as_chunks::<32>().0.iter())
    {
        assert_ne!(&old[..32], new);
    }
    for old in original[40..].as_chunks::<32>().0.iter() {
        assert_eq!(
            pic.query_call(
                cid,
                Principal::anonymous(),
                "dynamic_upgrade_old_resource",
                old.to_vec()
            )
            .unwrap(),
            vec![1]
        );
    }
    println!(
        "IC dynamic upgrade PASS: 32 mixed-placement children + shared alias, nested maps, converted Cells/new resources, {turns} resumed turns, {reclaim_turns} reclaim turns"
    );
    serde_json::json!({
        "source": "canisters/memory-demo/src/dynamic_upgrade_probe.rs",
        "unique_child_modules": 32,
        "parent_map_entries": 33,
        "nested_map_entries_per_child": 4,
        "child_placement_alternates_retained_stable": true,
        "converted_cell_representation": "u32 -> u64 plus 1000",
        "converted_nested_map_values": "u32 -> u64 plus 2000",
        "new_child_resources": "Cell<u64> and Map<u64,u64>, inheriting saved child placement",
        "new_root_resource": "stable Cell<u64>",
        "omitted_blob_descendants_reclaimed": 32,
        "shared_child_alias_preserved": true,
        "source_visible_during_copy": true,
        "changed_binary_keep_upgrade_during_copy": true,
        "saved_progress_identical_after_binary_upgrade": true,
        "all_child_values_placements_and_old_handles_checked": true,
        "old_module_cell_map_blob_handles_rejected_after_cleanup": 128,
        "final_live_resource_delta": converted_fields[3] - original_fields[3],
        "cooperative_items_per_turn": 16,
        "cooperative_bytes_per_turn": 64 * 1024,
        "copied_items": items,
        "resumed_turns": turns,
        "terminal_reclaim_turns": reclaim_turns,
        "scope": "Actual IC mixed-placement dynamic child-module conversion and disposal through high-level UpgradeContext APIs. Source manifests identical across replacement binaries; no async executor changes. This is a correctness/restart fixture, not a throughput benchmark."
    })
}

fn qualify_scale(pic: &PocketIc, v1: &[u8], v2: &[u8]) -> serde_json::Value {
    let cid = pic.create_canister();
    pic.add_cycles(cid, 100_000_000_000_000);
    pic.install_canister(cid, v1.to_vec(), vec![], None);
    let update = |method: &str, argument: Vec<u8>| {
        pic.update_call(cid, Principal::anonymous(), method, argument)
            .unwrap()
    };
    update("scale_init", vec![]);
    let mut samples = Vec::new();
    let mut sample = |children: u64, retired: u64, phase: &str| {
        for repetition in 0..3 {
            let result = words(&update("scale_read", vec![]));
            assert_eq!(result.len(), 10);
            assert_eq!(result[1], children);
            assert_eq!(result[2], retired);
            assert_eq!(
                result[3],
                if children == 0 {
                    0
                } else {
                    (children - 1) * 100 + 7
                }
            );
            println!(
                "IC scale read: {children} children, {retired} retired, {phase}, {} instructions",
                result[0]
            );
            samples.push(serde_json::json!({
                "children": children,
                "retired_resources": retired,
                "phase": phase,
                "repetition": repetition,
                "instructions": result[0],
                "live_resources": result[4],
                "descriptor_pages": result[5],
                "store_open_instructions": result[6],
                "module_open_instructions": result[7],
                "nested_lookup_instructions": result[8],
                "physical_backing_bytes": result[9],
            }));
        }
    };
    sample(0, 0, "before_binary_upgrade");
    let mut children = 0u64;
    for target in [128, 1024] {
        while children < target {
            children += 16;
            assert_eq!(
                words(&update("scale_add_children", 16u64.to_le_bytes().to_vec())),
                vec![children]
            );
        }
        sample(children, 0, "before_binary_upgrade");
    }
    let mut retired = 0u64;
    for target in [1024, 8192] {
        while retired < target {
            retired += 64;
            assert_eq!(
                words(&update("scale_add_retired", 64u64.to_le_bytes().to_vec())),
                vec![retired]
            );
        }
        sample(children, retired, "before_binary_upgrade");
    }
    settle_install_debit(pic);
    pic.upgrade_eop_canister(cid, v2.to_vec(), vec![], None)
        .unwrap();
    sample(children, retired, "after_binary_upgrade");
    let mut reclaim_turns = 0;
    let mut maximum_reclaim_instructions = 0;
    loop {
        reclaim_turns += 1;
        assert!(reclaim_turns < 1024, "bounded reclaim must make progress");
        let result = words(&update("scale_reclaim", vec![]));
        assert_eq!(result.len(), 2);
        maximum_reclaim_instructions = maximum_reclaim_instructions.max(result[1]);
        if result[0] == 0 {
            break;
        }
    }
    sample(children, 0, "after_reclamation");
    let baseline = samples
        .iter()
        .filter(|s| {
            s["children"] == 1024
                && s["retired_resources"] == 0
                && s["phase"] == "before_binary_upgrade"
        })
        .map(|s| s["instructions"].as_u64().unwrap())
        .max()
        .unwrap();
    let maximum_with_backlog = samples
        .iter()
        .filter(|s| s["retired_resources"].as_u64().unwrap() > 0)
        .map(|s| s["instructions"].as_u64().unwrap())
        .max()
        .unwrap();
    let same_geometry_without_backlog = samples
        .iter()
        .filter(|s| s["phase"] == "after_reclamation")
        .map(|s| s["instructions"].as_u64().unwrap())
        .max()
        .unwrap();
    assert!(
        maximum_with_backlog <= same_geometry_without_backlog + 5_000,
        "the same nested lookup at matched directory geometry must not scan the retirement backlog: drained={same_geometry_without_backlog}, backlog={maximum_with_backlog}"
    );
    let minimum_store_open = samples
        .iter()
        .map(|s| s["store_open_instructions"].as_u64().unwrap())
        .min()
        .unwrap();
    let maximum_store_open = samples
        .iter()
        .map(|s| s["store_open_instructions"].as_u64().unwrap())
        .max()
        .unwrap();
    assert!(
        maximum_store_open <= minimum_store_open + 500,
        "Store::open must not scale with resources, descriptor pages or retirement backlog"
    );
    serde_json::json!({
        "source": "canisters/memory-demo/src/scale_probe.rs",
        "nested_modules": 1024,
        "child_maps": 1024,
        "entries_per_child_map": 8,
        "cross_placement_child_cells": 1024,
        "maximum_pending_retirements": 8192,
        "no_backlog_lookup_instructions": baseline,
        "maximum_backlog_lookup_instructions": maximum_with_backlog,
        "same_geometry_drained_lookup_instructions": same_geometry_without_backlog,
        "allowed_backlog_instruction_delta": 5000,
        "minimum_store_open_instructions": minimum_store_open,
        "maximum_store_open_instructions": maximum_store_open,
        "allowed_store_open_instruction_delta": 500,
        "comparison_note": "Backlog comparison uses the same descriptor high-water geometry before and after reclamation. Descriptor slots resolve directly to their immutable page rather than traversing a growing directory. Initial lower-resource samples separately show application map growth; neither reopening nor descriptor lookup scans unrelated resources or retired entries.",
        "setup_children_per_message": 16,
        "setup_retirements_per_message": 64,
        "samples": samples,
        "reclaim_work_budget": 256,
        "reclaim_turns": reclaim_turns,
        "maximum_reclaim_instructions": maximum_reclaim_instructions,
        "changed_binary_keep_upgrade_with_backlog": true,
        "metric": "ic0.performance_counter(0) from the first line of scale_read through Store::open, Module::open_named, root read, parent-map lookup, child-module decode, child-map lookup, opposite-placement Cell read and value checks. Excludes stats inspected after sampling, final reply encoding, reply and post-return accounting. Reclaim counter includes one transaction/reclaim_step, excludes store/module reopen.",
        "scope": "A separate real IC canister; alternating retained/stable child modules, with each child holding a Cell in the opposite store. Setup and cleanup are outside lookup samples. Three samples per state follow the same last-child path (a stable child and its retained Cell), not a randomized workload; no full replicated-cost, latency, production-scale saturation or arbitrary graph-topology claim."
    })
}

fn qualify_stable_high(pic: &PocketIc, v1: &[u8], v2: &[u8]) -> serde_json::Value {
    const OFFSET: u64 = (1u64 << 32) + 65_536 + 123;
    const MARKER: &[u8; 16] = b"stable64-at-4GiB";
    let cid = pic.create_canister_with_settings(
        None,
        Some(CanisterSettings {
            reserved_cycles_limit: Some(100_000_000_000_000u128.into()),
            ..Default::default()
        }),
    );
    pic.add_cycles(cid, 100_000_000_000_000);
    pic.install_canister(cid, v1.to_vec(), vec![], None);
    let query = |method| {
        pic.query_call(cid, Principal::anonymous(), method, vec![])
            .unwrap()
    };
    let update = |method| {
        pic.update_call(cid, Principal::anonymous(), method, vec![])
            .unwrap()
    };
    let before = words(&query("stable_memory_profile"))[0];
    assert!(before < 1u64 << 32);
    let written = words(&update("stable_high_address_write"));
    assert_eq!(written.len(), 2);
    assert_eq!(written[0], OFFSET);
    assert!(written[1] > 1u64 << 32);
    let read = || {
        let response = query("stable_high_address_read");
        assert_eq!(response.len(), 24);
        assert_eq!(&response[..16], MARKER);
        words(&response[16..])[0]
    };
    assert_eq!(read(), written[1]);
    let trap_error = pic
        .update_call(
            cid,
            Principal::anonymous(),
            "stable_high_address_trap",
            vec![],
        )
        .unwrap_err();
    assert!(format!("{trap_error:?}").contains("intentional stable64 high-address rollback probe"));
    assert_eq!(
        read(),
        written[1],
        "IC trap must restore high stable bytes and growth"
    );
    assert_eq!(words(&query("stable_memory_profile")), vec![written[1]]);
    let extended = words(&update("stable_high_address_extend"));
    assert_eq!(extended.len(), 1);
    assert!(extended[0] > written[1]);
    assert_eq!(read(), extended[0]);
    assert_eq!(words(&query("state")), vec![7, 111, 0, 0]);
    settle_install_debit(pic);
    pic.upgrade_eop_canister(cid, v2.to_vec(), vec![], None)
        .unwrap();
    assert_eq!(read(), extended[0]);
    assert_eq!(words(&query("state")), vec![7, 222, 0, 0]);
    println!(
        "IC stable64 high-address PASS: sparse {}-byte stable backing, boundary markers, grow/trap rollback, changed binary keep upgrade",
        extended[0]
    );
    serde_json::json!({
        "source": "canisters/memory-demo/src/stable_high_probe.rs",
        "high_offset_bytes": OFFSET,
        "stable_before_growth_bytes": before,
        "stable_after_first_growth_bytes": written[1],
        "stable_after_extension_and_upgrade_bytes": extended[0],
        "straddles_4gib_boundary": true,
        "sampled_fresh_pages_zeroed": true,
        "trap_restores_high_markers_and_physical_size": true,
        "changed_binary_keep_upgrade_preserves_high_markers": true,
        "ordinary_store_readable_after_raw_growth": true,
        "scope": "Separate canister; raw StableMemory adapter sparse-address qualification above 4 GiB, not 4 GiB of store-allocated collections. Only sparse page markers are read; the harness never fetches the whole stable image. 100T reserved-cycles limit and added cycles."
    })
}

fn qualify_hybrid(pic: &PocketIc, v1: &[u8], v2: &[u8]) -> serde_json::Value {
    let cid = pic.create_canister();
    pic.add_cycles(cid, 10_000_000_000_000);
    pic.install_canister(cid, v1.to_vec(), vec![], None);
    let update = |method: &str| {
        pic.update_call(cid, Principal::anonymous(), method, vec![])
            .unwrap()
    };
    let snapshot = || {
        pic.query_call(cid, Principal::anonymous(), "hybrid_snapshot", vec![])
            .unwrap()
    };
    let initial = update("hybrid_init");
    assert_eq!(initial.len(), 64 + 5 * 32);
    assert_eq!(&words(&initial[..64])[..4], &[1, 101, 202, 101]);
    assert!(
        words(&initial[..64])[4] > 65536,
        "stable allocations must grow actual stable pages beyond the anchor"
    );
    let before_trap = snapshot();
    let retained_len = words(&before_trap[..64])[5];
    let retained_before_trap = actor::retained(pic, cid, retained_len);
    let stable_before_trap = pic.get_stable_memory(cid);
    for (method, reason) in [
        ("hybrid_ignored_retained_error", "Bounds"),
        ("hybrid_ignored_stable_error", "Bounds"),
        ("hybrid_ignored_scope_error", "third write scope failure"),
    ] {
        let rejection = pic
            .update_call(cid, Principal::anonymous(), method, vec![])
            .unwrap_err();
        let message = format!("{rejection:?}");
        assert!(
            message.contains("storage mutation failed:") && message.contains(reason),
            "{message}"
        );
        assert_eq!(snapshot(), before_trap);
        assert_eq!(
            actor::retained(pic, cid, retained_len),
            retained_before_trap
        );
        assert_eq!(pic.get_stable_memory(cid), stable_before_trap);
    }
    let trap_error = pic
        .update_call(cid, Principal::anonymous(), "hybrid_trap", vec![])
        .unwrap_err();
    assert!(format!("{trap_error:?}").contains("intentional mixed-store IC trap"));
    assert_eq!(snapshot(), before_trap);
    assert_eq!(
        pic.get_stable_memory(cid),
        stable_before_trap,
        "the IC trap rolls back actual stable bytes, not only retained metadata"
    );
    let written = update("hybrid_write");
    assert_eq!(&words(&written[..64])[..4], &[1, 303, 403, 303]);
    assert_eq!(&written[64..], &initial[64..]);
    assert_ne!(
        pic.get_stable_memory(cid),
        stable_before_trap,
        "stable child data actually changed through the common store"
    );
    let stable_before_upgrade = pic.get_stable_memory(cid);
    settle_install_debit(pic);
    pic.upgrade_eop_canister(cid, v2.to_vec(), vec![], None)
        .unwrap();
    assert_eq!(
        snapshot(),
        written,
        "the entire mixed graph survives a changed binary keep upgrade"
    );
    assert_eq!(pic.get_stable_memory(cid), stable_before_upgrade);
    assert_eq!(
        words(
            &pic.query_call(cid, Principal::anonymous(), "state", vec![])
                .unwrap()
        ),
        vec![7, 222, 0, 0]
    );
    let converted = update("hybrid_convert");
    assert_eq!(&words(&converted[..64])[..4], &[2, 303, 403, 303]);
    assert_eq!(
        &converted[64..],
        &initial[64..],
        "root conversion adopts the exact unchanged stable child and all retained/stable collection handles"
    );
    let reclaimed = update("hybrid_reclaim");
    assert_eq!(&reclaimed[..32], &converted[..32]);
    assert_eq!(&reclaimed[48..], &converted[48..]);
    assert_eq!(words(&reclaimed[..64])[7], 0);
    let after = update("hybrid_write");
    assert_eq!(&after[..32], &converted[..32]);
    assert_eq!(&after[64..], &initial[64..]);
    println!(
        "IC hybrid PASS: retained root -> stable module -> retained cell; whole-execution rollback across successful scopes, changed binary keep upgrade, root schema conversion preserves stable child, and both placements reclaimed"
    );
    serde_json::json!({
        "source": "canisters/memory-demo/src/hybrid_probe.rs",
        "single_store_and_resource_namespace": true,
        "retained_root_to_stable_module_handle": true,
        "stable_map_value_to_retained_cell_handle": true,
        "actual_stable_memory_bytes_changed": true,
        "stable_physical_bytes_after_construction": words(&initial[..64])[4],
        "ignored_storage_errors_trap_and_restore_all_prior_write_scopes": true,
        "ic_trap_restores_snapshot_and_actual_stable_bytes": true,
        "changed_binary_keep_upgrade_preserves_both_stores": true,
        "root_schema_conversion_preserves_stable_child_identity": true,
        "retained_and_stable_resources_reclaimed_by_one_queue": true,
        "scope": "Separate actual IC canister using the unified store. Mutation errors trap immediately; IC rollback restores both complete backing images and physical capacity. No async runtime changes."
    })
}

fn upgrade_progress(bytes: &[u8]) -> Vec<u64> {
    assert!(bytes.len() >= 40);
    let fields = words(&bytes[..40]);
    assert_eq!(bytes.len(), 40 + fields[4] as usize);
    fields
}

fn qualify_upgrades(pic: &PocketIc, v1: &[u8], v2: &[u8]) -> serde_json::Value {
    let cid = pic.create_canister();
    pic.add_cycles(cid, 10_000_000_000_000);
    pic.install_canister(cid, v1.to_vec(), vec![], None);
    let update = |method: &str, name: &[u8]| {
        pic.update_call(cid, Principal::anonymous(), method, name.to_vec())
            .unwrap()
    };
    let query = |method: &str, name: &[u8]| {
        pic.query_call(cid, Principal::anonymous(), method, name.to_vec())
            .unwrap()
    };
    assert_eq!(update("revision_probe_init", b""), vec![1]);
    let before = update("upgrade_probe_init", b"resumable");
    assert_eq!(before.len(), 40 + 17 * 32);
    assert_eq!(&words(&before[..40])[..3], &[1, 7, 71]);
    let begin = update("upgrade_probe_begin", b"resumable");
    assert_eq!(&upgrade_progress(&begin)[..2], &[1, 0]);
    let frozen_snapshot = query("upgrade_probe_snapshot", b"resumable");
    let rejected = pic
        .update_call(
            cid,
            Principal::anonymous(),
            "upgrade_probe_frozen_write",
            b"resumable".to_vec(),
        )
        .unwrap_err();
    assert!(
        rejected
            .reject_message
            .contains("storage mutation failed: Busy")
    );
    assert_eq!(query("upgrade_probe_progress", b"resumable"), begin);
    assert_eq!(
        query("upgrade_probe_snapshot", b"resumable"),
        frozen_snapshot
    );
    let first_batch = update("upgrade_probe_step", b"resumable");
    assert_eq!(&upgrade_progress(&first_batch)[..2], &[1, 2]);
    let saved_progress = query("upgrade_probe_progress", b"resumable");
    assert_eq!(first_batch, saved_progress);
    assert_eq!(
        &query("upgrade_probe_snapshot", b"resumable")[40..],
        &before[40..],
        "copying keeps the source graph readable with unchanged child handles"
    );
    settle_install_debit(pic);
    pic.upgrade_eop_canister(cid, v2.to_vec(), vec![], None)
        .unwrap();
    assert_eq!(
        words(&query("state", b"")),
        vec![7, 222, 0, 0],
        "real replacement binary initialized its new runtime statics"
    );
    assert_eq!(
        query("upgrade_probe_progress", b"resumable"),
        saved_progress,
        "frozen plan, traversal cursor and progress survive the actual keep upgrade"
    );
    assert_eq!(words(&query("memory_profile", b""))[0], 64);

    let finish = |name: &[u8], original: &[u8]| {
        let mut turns = 0;
        let mut saw_cleanup = false;
        loop {
            turns += 1;
            assert!(turns < 512, "small upgrade must finish bounded turns");
            let progress = upgrade_progress(&update("upgrade_probe_step", name));
            assert_eq!(progress[1].min(7), progress[1]);
            saw_cleanup |= progress[0] == 4;
            if progress[0] == 6 {
                assert_eq!(progress[1], 7);
                break;
            }
        }
        assert!(saw_cleanup);
        let mut reclaim_turns = 0;
        loop {
            reclaim_turns += 1;
            assert!(
                reclaim_turns < 512,
                "terminal allocator reclamation must finish"
            );
            if words(&update("upgrade_probe_reclaim", name))[0] == 0 {
                break;
            }
        }
        let after = query("upgrade_probe_snapshot", name);
        assert_eq!(after.len(), original.len());
        assert_eq!(&words(&after[..40])[..3], &[2, 7, 71]);
        assert_ne!(
            &after[40..72],
            &original[40..72],
            "changed map gets a new identity"
        );
        assert_eq!(
            &after[72..],
            &original[72..],
            "all sixteen adopted Cell/Blob identities remain exact"
        );
        assert_eq!(
            words(&after[..40])[3],
            words(&original[..40])[3],
            "obsolete map/root/upgrade resources must be reclaimed"
        );
        assert_eq!(words(&after[..40])[4], 0);
        let mut old_handle = original[40..72].to_vec();
        old_handle.extend_from_slice(name);
        assert_eq!(query("upgrade_probe_old_map", &old_handle), vec![1]);
        (turns, reclaim_turns)
    };
    let (resume_turns, resume_reclaim_turns) = finish(b"resumable", &before);

    let atomic_before = update("upgrade_probe_init", b"atomic");
    for (method, reason) in [
        ("upgrade_probe_atomic_budget_failure", "BudgetExceeded"),
        (
            "upgrade_probe_atomic_converter_failure",
            "qualification converter failure",
        ),
    ] {
        let rejected = pic
            .update_call(cid, Principal::anonymous(), method, b"atomic".to_vec())
            .unwrap_err();
        assert!(
            rejected.reject_message.contains("storage mutation failed:")
                && rejected.reject_message.contains(reason),
            "{rejected:?}"
        );
        assert_eq!(query("upgrade_probe_snapshot", b"atomic"), atomic_before);
    }
    let atomic = words(&update("upgrade_probe_atomic", b"atomic"));
    assert_eq!(atomic, vec![4, 7]);
    let (atomic_cleanup_turns, atomic_reclaim_turns) = finish(b"atomic", &atomic_before);
    assert_eq!(words(&update("revision_probe_apply", b"")), vec![12500]);
    println!(
        "IC same-shape revision PASS: equal structural fingerprints, V2 open rejected before conversion, persisted V1 reopened after binary upgrade, atomic semantic conversion and old-version rejection"
    );
    println!(
        "IC typed upgrade PASS: 7 records, preserved cursor across binary upgrade, {resume_turns} resumed driver turns, {resume_reclaim_turns} allocator cleanup turns; atomic budget/converter rollback and publication, {atomic_cleanup_turns} cleanup turns"
    );
    serde_json::json!({
        "same_shape_semantic_revision": {
            "equal_structural_schema_fingerprints": true,
            "inferred_versions": [1, 2],
            "wrong_version_rejected_before_and_after_keep_upgrade": true,
            "source_value": 1250,
            "converted_value": 12500,
            "old_version_rejected_after_activation": true,
            "source": "canisters/memory-demo/src/revision_probe.rs"
        },
        "records": 7,
        "items_per_turn": 2,
        "records_copied_before_binary_upgrade": 2,
        "actual_retained_wasm64_binary_upgrade": true,
        "frozen_source_manifest": "canisters/memory-demo/src/upgrade_probe.rs",
        "source_digest_generated_at_compile_time": true,
        "saved_cursor_and_progress_identical_after_upgrade": true,
        "root_child_map_composition": true,
        "adopted_cell_blob_handles_preserved": 16,
        "all_converted_values_and_adopted_contents_verified": true,
        "old_schema_rejected_and_old_map_reclaimed": true,
        "resumed_driver_turns": resume_turns,
        "resumable_terminal_allocator_reclaim_turns": resume_reclaim_turns,
        "atomic_budget_failure_rolled_back": true,
        "atomic_mapper_error_rolled_back": true,
        "atomic_source_writable_after_failures": true,
        "atomic_target_published_before_cleanup": true,
        "atomic_cleanup_turns": atomic_cleanup_turns,
        "atomic_terminal_allocator_reclaim_turns": atomic_reclaim_turns,
        "scope": "Separate retained canister after benchmark samples; two-item cooperative budgets, generic driver cursors/phases, ordinary bounded allocator reclamation after terminal job retirement; no async executor changes."
    })
}

// Test-only manipulation of a known-built Wasm artifact, preserving all other
// sections byte-for-byte. The replica still performs full Wasm validation.
fn strip_custom(bytes: &[u8], target: &[u8]) -> Vec<u8> {
    fn leb(bytes: &[u8], pos: &mut usize) -> usize {
        let mut value = 0;
        let mut shift = 0;
        loop {
            let b = bytes[*pos];
            *pos += 1;
            value |= ((b & 127) as usize) << shift;
            if b < 128 {
                return value;
            }
            shift += 7;
        }
    }
    let mut out = bytes[..8].to_vec();
    let mut pos = 8;
    let mut removed = 0;
    while pos < bytes.len() {
        let begin = pos;
        let kind = bytes[pos];
        pos += 1;
        let len = leb(bytes, &mut pos);
        let end = pos + len;
        let skip = if kind == 0 {
            let mut name_pos = pos;
            let name_len = leb(bytes, &mut name_pos);
            &bytes[name_pos..name_pos + name_len] == target
        } else {
            false
        };
        if !skip {
            out.extend_from_slice(&bytes[begin..end]);
        } else {
            removed += 1;
        }
        pos = end;
    }
    assert_eq!(removed, 1);
    out
}

fn qualify_typed_fields(pic: &PocketIc, v1: &[u8], v2: &[u8]) -> serde_json::Value {
    let cid = pic.create_canister();
    pic.add_cycles(cid, 10_000_000_000_000);
    pic.install_canister(cid, v1.to_vec(), vec![], None);
    let initial = pic
        .update_call(cid, Principal::anonymous(), "typed_fields_init", vec![])
        .unwrap();
    let before = words(&initial);
    assert_eq!(
        &before[..20],
        &[
            5, 7, 1, 768, 0, 1, 31, 41, 41, 767, 6, 7, 1, 768, 0, 1, 31, 41, 41, 767,
        ]
    );
    let retained = actor::retained(pic, cid, before[20]);
    let stable = pic.get_stable_memory(cid);
    let trap = pic
        .update_call(cid, Principal::anonymous(), "typed_fields_trap", vec![])
        .unwrap_err();
    assert!(format!("{trap:?}").contains("intentional generated field IC trap"));
    assert_eq!(
        pic.query_call(cid, Principal::anonymous(), "typed_fields_snapshot", vec![])
            .unwrap(),
        initial
    );
    assert_eq!(actor::retained(pic, cid, before[20]), retained);
    assert_eq!(pic.get_stable_memory(cid), stable);
    let updated = pic
        .update_call(cid, Principal::anonymous(), "typed_fields_write", vec![])
        .unwrap();
    assert_eq!(
        &words(&updated)[..20],
        &[
            15, 19, 32768, 768, 512, 17, 527, 42, 42, 1279, 16, 19, 32768, 768, 512, 17, 527, 42,
            42, 1279,
        ]
    );
    let stable_updated = pic.get_stable_memory(cid);
    assert_ne!(stable_updated, stable);
    settle_install_debit(pic);
    pic.upgrade_eop_canister(cid, v2.to_vec(), vec![], None)
        .unwrap();
    assert_eq!(
        pic.query_call(cid, Principal::anonymous(), "typed_fields_snapshot", vec![])
            .unwrap(),
        updated
    );
    assert_eq!(pic.get_stable_memory(cid), stable_updated);
    let after_upgrade_write = pic
        .update_call(cid, Principal::anonymous(), "typed_fields_write", vec![])
        .unwrap();
    assert_eq!(
        &words(&after_upgrade_write)[..20],
        &[
            25, 19, 32768, 768, 1024, 17, 527, 43, 43, 1791, 26, 19, 32768, 768, 1024, 17, 527, 43,
            43, 1791,
        ]
    );
    println!(
        "IC typed fields PASS: mixed retained/stable generated setters, inline tail growth/shrink, duplicate child replacement, pooled sequence churn, full exposed backing rollback, keep upgrade and post-upgrade writes"
    );
    serde_json::json!({
        "source": "canisters/memory-demo/src/typed_projection_probe.rs",
        "generated_setters_and_getters_in_both_placements": true,
        "neighbor_sentinels_preserved": true,
        "referenced_cell_growth_bytes": 32768,
        "inline_dynamic_tail_lengths": [1, 32768, 0, 4097, 17],
        "scalar_write_preserves_inline_tail": true,
        "duplicate_child_replacement_and_in_scope_move": true,
        "old_child_rejected_after_final_attachment_removed": true,
        "sequence_initial_entries_per_placement": 768,
        "sequence_removed_and_refilled_per_mutation": 512,
        "all_sequence_values_verified": true,
        "sequence_handle_projection": true,
        "late_trap_restores_both_complete_backing_images": true,
        "changed_binary_keep_upgrade": true,
        "post_upgrade_growth_reference_replacement_and_sequence_churn": true,
        "retained_bytes_before_trap": before[20],
        "stable_bytes_before_trap": before[21],
        "scope": "Separate qualification canister: one named probe root attaches both module memories; normal bound service operations use one shared Actor frame. The application suite independently qualifies generated root installation and V1-to-V2 conversion."
    })
}
