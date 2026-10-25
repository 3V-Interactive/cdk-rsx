//! Real Candid calls against separately installed hybrid-memory canisters.
//! This is test machinery: application entrypoints contain no test scenarios.
mod async_probe;
use candid::utils::ArgumentEncoder;
use candid::{CandidType, Deserialize, Principal};
use ic_management_canister_types::{
    CanisterInstallMode, CanisterSettings, InstallCodeArgs, UpgradeFlags, WasmMemoryPersistence,
};
use pocket_ic::common::rest::RawEffectivePrincipal;
use pocket_ic::{PocketIc, PocketIcBuilder, call_candid_as};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use shop_canister::api::{AddListing, InitArgs, Listing};
use std::cell::Cell;
use std::path::{Path, PathBuf};
use workflow_canister::api::{Completion, Progress};
use world_canister::api::{Entity, Rect, SearchPage};

fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn verify_manifest(root: &Path, manifest: &str) {
    assert!(
        !manifest.is_empty(),
        "qualification manifest must not be empty"
    );
    for line in manifest.lines() {
        let (expected, path) = line.split_once("  ").unwrap();
        assert_eq!(
            expected,
            digest(&std::fs::read(root.join(path)).unwrap()),
            "changed source/artifact: {path}"
        );
    }
}

fn stable_evidence(bytes: &[u8]) -> Value {
    json!({"bytes": bytes.len(), "sha256": digest(bytes)})
}

fn contains_bytes(memory: &[u8], payload: &[u8]) -> bool {
    memory.windows(payload.len()).any(|bytes| bytes == payload)
}

struct App<'a> {
    pic: &'a PocketIc,
    name: &'static str,
    cid: Principal,
    controller: Principal,
    v2: Vec<u8>,
    artifact_report: Value,
    queries: Cell<usize>,
    updates: Cell<usize>,
    rejections: Cell<usize>,
}

impl<'a> App<'a> {
    fn install<A: ArgumentEncoder>(
        pic: &'a PocketIc,
        root: &Path,
        name: &'static str,
        controller: Principal,
        init: A,
    ) -> Self {
        let v1 = std::fs::read(root.join(format!("target/ic-apps/{name}-v1.wasm")))
            .expect("build app artifacts first with tools/wasm-retain/build-apps.sh");
        let v2 = std::fs::read(root.join(format!("target/ic-apps/{name}-v2.wasm"))).unwrap();
        assert_ne!(digest(&v1), digest(&v2), "upgrade must change the binary");
        for revision in [1, 2] {
            // Inspect the exact binaries we install; canister_status below
            // confirms the installed hash. Candid needs no runtime endpoint.
            cdk_rsx_wasm::check_candid(
                &std::fs::read(root.join(format!("target/ic-apps/{name}-v{revision}.wasm")))
                    .unwrap(),
                &std::fs::read(root.join(format!("target/ic-apps/{name}-v{revision}.did")))
                    .unwrap(),
            )
            .unwrap();
            let profile: Value = serde_json::from_slice(
                &std::fs::read(root.join(format!("target/ic-apps/{name}-v{revision}.memory.json")))
                    .unwrap(),
            )
            .unwrap();
            assert_eq!(profile["profile"], "icrustmem-retained-wasm64-v1");
            assert_eq!(profile["memory64"], true);
            assert_eq!(profile["pointer_width"], 64);
            assert_eq!(profile["address_limit"], 6u64 * 1024 * 1024 * 1024);
        }
        let cid = pic.create_canister_with_settings(
            Some(controller),
            Some(CanisterSettings {
                controllers: Some(vec![controller]),
                ..CanisterSettings::default()
            }),
        );
        pic.add_cycles(cid, 10_000_000_000_000);
        pic.install_canister(
            cid,
            v1.clone(),
            candid::encode_args(init).unwrap(),
            Some(controller),
        );
        let status = pic.canister_status(cid, Some(controller)).unwrap();
        assert_eq!(status.module_hash, Some(Sha256::digest(&v1).to_vec()));
        let artifact_report = json!({
            "v1": {"sha256": digest(&v1), "bytes": v1.len()},
            "v2": {"sha256": digest(&v2), "bytes": v2.len()},
            "did_v1_sha256": digest(&std::fs::read(root.join(format!("target/ic-apps/{name}-v1.did"))).unwrap()),
            "did_v2_sha256": digest(&std::fs::read(root.join(format!("target/ic-apps/{name}-v2.did"))).unwrap()),
            "candid_metadata": "icp:public candid:service",
            "candid_query_export_absent": true,
        });
        let app = Self {
            pic,
            name,
            cid,
            controller,
            v2,
            artifact_report,
            queries: Cell::new(0),
            updates: Cell::new(0),
            rejections: Cell::new(0),
        };
        assert_eq!(app.query::<u32, _>("build_revision", ()), 1);
        app
    }

    fn query<R, A>(&self, method: &str, args: A) -> R
    where
        R: CandidType + for<'de> Deserialize<'de>,
        A: ArgumentEncoder,
    {
        let reply = self
            .pic
            .query_call(
                self.cid,
                Principal::anonymous(),
                method,
                candid::encode_args(args).unwrap(),
            )
            .unwrap_or_else(|error| panic!("{} query {method}: {error:?}", self.name));
        self.queries.set(self.queries.get() + 1);
        candid::decode_one(&reply).unwrap()
    }

    fn update<R, A>(&self, method: &str, args: A) -> R
    where
        R: CandidType + for<'de> Deserialize<'de>,
        A: ArgumentEncoder,
    {
        let reply = self.update_bytes(method, candid::encode_args(args).unwrap());
        candid::decode_one(&reply).unwrap()
    }

    fn update_unit<A: ArgumentEncoder>(&self, method: &str, args: A) {
        let reply = self.update_bytes(method, candid::encode_args(args).unwrap());
        candid::decode_args::<()>(&reply).unwrap();
    }

    fn update_bytes(&self, method: &str, args: Vec<u8>) -> Vec<u8> {
        let reply = self
            .pic
            .update_call(self.cid, self.controller, method, args)
            .unwrap_or_else(|error| panic!("{} update {method}: {error:?}", self.name));
        self.updates.set(self.updates.get() + 1);
        reply
    }

    fn reject_update<A: ArgumentEncoder>(&self, caller: Principal, method: &str, args: A) {
        self.reject_raw(caller, method, candid::encode_args(args).unwrap());
    }

    fn reject_raw(&self, caller: Principal, method: &str, bytes: Vec<u8>) {
        self.pic
            .update_call(self.cid, caller, method, bytes)
            .expect_err("invalid or unauthorized update must reject");
        self.rejections.set(self.rejections.get() + 1);
    }

    fn assert_controller_guards(&self, methods: &[&str]) {
        let before = self.stable_image();
        for method in methods {
            // Deliberately invalid Candid proves authorization runs before decoding.
            let error = self
                .pic
                .update_call(self.cid, Principal::anonymous(), method, vec![0xff])
                .unwrap_err();
            assert!(
                error.reject_message.contains("controller required"),
                "{} {method}: {error:?}",
                self.name
            );
            self.rejections.set(self.rejections.get() + 1);
        }
        self.assert_stable_unchanged(&before);
    }

    fn assert_bounded_decoder(&self, method: &str) {
        self.reject_raw(self.controller, method, vec![0xff]);
        let error = self
            .pic
            .update_call(self.cid, self.controller, method, vec![0; 128 * 1024 + 1])
            .unwrap_err();
        assert!(
            error.reject_message.contains("128 KiB"),
            "{} {method}: {error:?}",
            self.name
        );
        self.rejections.set(self.rejections.get() + 1);
    }

    fn reject_query<A: ArgumentEncoder>(&self, method: &str, args: A) {
        self.pic
            .query_call(
                self.cid,
                Principal::anonymous(),
                method,
                candid::encode_args(args).unwrap(),
            )
            .expect_err("invalid query must trap");
        self.rejections.set(self.rejections.get() + 1);
    }

    fn stable_image(&self) -> Vec<u8> {
        // Inspect the IC's actual stable backing, outside the application API.
        self.pic.get_stable_memory(self.cid)
    }

    fn assert_stable_unchanged(&self, expected: &[u8]) {
        let actual = self.stable_image();
        assert!(
            actual == expected,
            "{} stable image changed: expected {}, actual {}",
            self.name,
            stable_evidence(expected),
            stable_evidence(&actual)
        );
    }

    fn install_upgrade(&self) {
        // Drain installation debit by scheduler rounds, preserving IC limits.
        for _ in 0..64 {
            self.pic.tick();
        }
        self.pic
            .upgrade_eop_canister(
                self.cid,
                self.v2.clone(),
                candid::encode_args(()).unwrap(),
                Some(self.controller),
            )
            .unwrap_or_else(|error| panic!("{} keep-memory upgrade: {error:?}", self.name));
        let status = self
            .pic
            .canister_status(self.cid, Some(self.controller))
            .unwrap();
        assert_eq!(status.module_hash, Some(Sha256::digest(&self.v2).to_vec()));
        assert_eq!(self.query::<u32, _>("build_revision", ()), 2);
    }

    fn upgrade(&self) -> Value {
        let stable_before = self.stable_image();
        self.install_upgrade();
        self.assert_stable_unchanged(&stable_before);
        stable_evidence(&stable_before)
    }

    fn report(&self, proof: Value) -> Value {
        println!(
            "{}: installed {}, Candid calls passed, changed-binary keep upgrade preserved state",
            self.name, self.cid
        );
        json!({
            "app": self.name,
            "canister_id": self.cid.to_text(),
            "controller": self.controller.to_text(),
            "installed": true,
            "typed_cdk_endpoints": true,
            "all_updates_guard_before_decode": true,
            "memory": "one hybrid store: retained wasm64 and IC stable memory",
            "upgrade": if self.name == "shop" {
                "wasm_memory_persistence=keep; build_revision 1 -> 2; root and inventory schema V1 -> V2; bounded copy and cleanup"
            } else {
                "wasm_memory_persistence=keep; build_revision 1 -> 2; schema unchanged"
            },
            "artifacts": self.artifact_report,
            "successful_query_calls": self.queries.get(),
            "successful_update_calls": self.updates.get(),
            "expected_rejections": self.rejections.get(),
            "proof": proof,
        })
    }
}

fn quickstart(pic: &PocketIc, root: &Path, controller: Principal) -> Value {
    let app = App::install(pic, root, "quickstart", controller, ());
    app.assert_controller_guards(&["put", "remove"]);
    let stable_initial = app.stable_image();
    assert!(
        !stable_initial.is_empty(),
        "hybrid stable anchor is initialized"
    );
    assert_eq!(app.query::<u64, _>("count", ()), 0);
    app.update_unit("put", (11u64, 77u32));
    app.update_unit("put", (12u64, 88u32));
    app.update_unit("put", (11u64, 79u32));
    app.reject_update(Principal::anonymous(), "put", (11u64, 999u32));
    app.reject_raw(controller, "put", b"not Candid".to_vec());
    app.reject_raw(controller, "put", vec![0; 128 * 1024 + 1]);
    assert_eq!(app.query::<Option<u32>, _>("get", (11u64,)), Some(79));
    assert_eq!(app.query::<u64, _>("count", ()), 2);
    // Explicit replacement discards Wasm memory. Reopen must reject the absent
    // retained anchor, and IC rollback must preserve the old binary and root.
    for _ in 0..64 {
        pic.tick();
    }
    let rejected = call_candid_as::<_, ()>(
        pic,
        Principal::management_canister(),
        RawEffectivePrincipal::CanisterId(app.cid.as_slice().to_vec()),
        controller,
        "install_code",
        (InstallCodeArgs {
            mode: CanisterInstallMode::Upgrade(Some(UpgradeFlags {
                skip_pre_upgrade: None,
                wasm_memory_persistence: Some(WasmMemoryPersistence::Replace),
            })),
            canister_id: app.cid,
            wasm_module: app.v2.clone(),
            arg: candid::encode_args(()).unwrap(),
            sender_canister_version: None,
        },),
    )
    .expect_err("retained apps must reject upgrades that replace Wasm memory");
    assert!(
        format!("{rejected:?}").contains("retained anchor"),
        "{rejected:?}"
    );
    app.rejections.set(app.rejections.get() + 1);
    assert_eq!(app.query::<u32, _>("build_revision", ()), 1);
    assert_eq!(app.query::<Option<u32>, _>("get", (11u64,)), Some(79));
    let stable_at_upgrade = app.upgrade();
    assert_eq!(app.query::<Option<u32>, _>("get", (11u64,)), Some(79));
    assert_eq!(app.query::<Option<u32>, _>("get", (12u64,)), Some(88));
    assert_eq!(app.query::<u64, _>("count", ()), 2);
    app.update_unit("put", (11u64, 81u32));
    assert!(app.update::<bool, _>("remove", (12u64,)));
    assert!(!app.update::<bool, _>("remove", (12u64,)));
    assert_eq!(app.query::<Option<u32>, _>("get", (11u64,)), Some(81));
    assert_eq!(app.query::<Option<u32>, _>("get", (12u64,)), None);
    assert_eq!(app.query::<u64, _>("count", ()), 1);
    app.assert_stable_unchanged(&stable_initial);
    app.report(json!({
        "placement": "retained root and player map",
        "retained_mutations_leave_stable_image_unchanged": stable_evidence(&stable_initial),
        "stable_image_preserved_across_upgrade": stable_at_upgrade,
        "initial_root_empty": true,
        "overwrite_count_stable": true,
        "explicit_replace_upgrade_rejected_with_old_binary_and_data_preserved": true,
        "values_retained_across_upgrade": [79, 88],
        "post_upgrade_value": 81,
        "malformed_and_over_envelope_rejected": true,
        "unauthorized_mutation_rejected": true,
    }))
}

fn shop(pic: &PocketIc, root: &Path, controller: Principal) -> Value {
    let app = App::install(
        pic,
        root,
        "shop",
        controller,
        (InitArgs {
            name: "Mountain market".into(),
            banner: "Welcome".into(),
        },),
    );
    app.assert_controller_guards(&[
        "add_listing",
        "reserve",
        "set_price",
        "set_featured",
        "set_banner",
        "set_currency",
        "remove",
        "reclaim",
        "purchase",
        "create_branch",
        "add_to_main_and_branch",
        "move_branch",
        "remove_branch",
    ]);
    app.assert_bounded_decoder("add_listing");
    app.reject_update(controller, "set_currency", ("COIN".to_owned(),));
    for budget in [0u32, 65] {
        app.reject_update(controller, "reclaim", (budget,));
    }
    let stable_initial = app.stable_image();
    assert!(contains_bytes(&stable_initial, b"Welcome"));
    assert_eq!(app.query::<String, _>("currency", ()), "COIN");
    let description = vec![b'x'; 16 * 1024];
    let listing = AddListing {
        id: 1,
        name: "Sword".into(),
        price: 250,
        available: 12,
        description: description.clone(),
    };
    app.update_unit("add_listing", (listing.clone(),));
    app.reject_update(controller, "set_featured", (1u64, true));
    app.reject_query("description", (1u64, 0u64, 16_385u32));
    app.reject_update(controller, "add_listing", (listing,));
    app.update_unit("set_price", (1u64, 275u64));
    app.update_unit("reserve", (1u64, 3u32));
    app.reject_update(controller, "reserve", (1u64, 99u32));
    // Several records exercise nested conversion batches inside installation. V1 has no
    // persisted `featured` field and each stock cell uses the V1 representation.
    for id in 2..=7u64 {
        app.update_unit(
            "add_listing",
            (AddListing {
                id,
                name: format!("Item {id}"),
                price: 100 + id,
                available: id as u32,
                description: vec![id as u8; id as usize],
            },),
        );
    }
    app.assert_stable_unchanged(&stable_initial);
    app.update_unit("set_banner", ("Winter stock".to_owned(),));
    let stable_winter = app.stable_image();
    assert!(stable_winter != stable_initial);
    assert!(contains_bytes(&stable_winter, b"Winter stock"));
    app.reject_update(Principal::anonymous(), "set_price", (1u64, 1u64));
    let expected = Listing {
        id: 1,
        name: "Sword".into(),
        price: 275,
        available: 9,
        description_bytes: description.len() as u64,
        featured: false,
    };
    assert_eq!(
        app.query::<Option<Listing>, _>("listing", (1u64,)),
        Some(expected.clone())
    );
    assert_eq!(
        app.query::<Vec<u8>, _>("description", (1u64, 0u64, 16_384u32)),
        description
    );
    app.assert_stable_unchanged(&stable_winter);
    app.update_unit("create_branch", (4u64,));
    assert_eq!(
        app.query::<Option<Listing>, _>("branch_listing", (4u64, 80u64)),
        None
    );
    app.update_unit(
        "add_to_main_and_branch",
        (
            4u64,
            AddListing {
                id: 80,
                name: "Test branch stock".into(),
                price: 10,
                available: 100,
                description: b"Fixture supplied by the test".to_vec(),
            },
        ),
    );
    app.update_unit("move_branch", (4u64, 8u64));
    assert_eq!(
        app.query::<Option<Listing>, _>("branch_listing", (8u64, 80u64))
            .unwrap()
            .price,
        10
    );
    let stable_before_upgrade = stable_evidence(&app.stable_image());
    app.install_upgrade();
    assert_eq!(
        app.query::<Option<Listing>, _>("branch_listing", (8u64, 80u64))
            .unwrap()
            .price,
        10
    );
    // All conversion and old-graph cleanup completes inside install_code.
    // The first business query therefore sees the complete V2 root.
    assert_eq!(app.query::<u32, _>("build_revision", ()), 2);
    let stable_after_first_upgrade = app.stable_image();
    app.install_upgrade();
    app.assert_stable_unchanged(&stable_after_first_upgrade);
    let stable_after_conversion = app.stable_image();
    assert_eq!(app.query::<String, _>("name", ()), "Mountain market");
    assert_eq!(app.query::<String, _>("banner", ()), "Winter stock");
    assert_eq!(app.query::<String, _>("currency", ()), "COIN");
    assert_eq!(
        app.query::<Vec<u8>, _>("description", (1u64, 0u64, 16_384u32)),
        description
    );
    assert_eq!(
        app.query::<Option<Listing>, _>("listing", (1u64,)),
        Some(expected)
    );
    for id in 2..=7u64 {
        assert_eq!(
            app.query::<Option<Listing>, _>("listing", (id,)),
            Some(Listing {
                id,
                name: format!("Item {id}"),
                price: 100 + id,
                available: id as u32,
                description_bytes: id,
                featured: false,
            })
        );
        assert_eq!(
            app.query::<Vec<u8>, _>("description", (id, 0u64, 32u32)),
            vec![id as u8; id as usize]
        );
    }
    app.update_unit("set_featured", (1u64, true));
    assert!(
        app.query::<Option<Listing>, _>("listing", (1u64,))
            .unwrap()
            .featured
    );
    assert_eq!(
        app.query::<Vec<u8>, _>("description", (1u64, 16_380u64, 16u32)),
        vec![b'x'; 4]
    );
    app.update_unit("reserve", (1u64, 1u32));
    assert_eq!(
        app.query::<Option<Listing>, _>("listing", (1u64,))
            .unwrap()
            .available,
        8
    );
    assert!(app.update::<bool, _>("remove", (1u64,)));
    let reclaimed: u32 = app.update("reclaim", (64u32,));
    assert!(reclaimed <= 64);
    assert_eq!(app.query::<Option<Listing>, _>("listing", (1u64,)), None);
    app.assert_stable_unchanged(&stable_after_conversion);
    app.update_unit("set_currency", ("GEM".to_owned(),));
    assert_eq!(app.query::<String, _>("currency", ()), "GEM");
    let stable_currency = app.stable_image();
    assert!(stable_currency != stable_after_conversion);
    assert!(contains_bytes(&stable_currency, b"GEM"));
    app.update_unit("set_banner", ("Spring arrivals".to_owned(),));
    assert_eq!(app.query::<String, _>("banner", ()), "Spring arrivals");
    assert_eq!(app.update::<u64, _>("purchase", (2u64, 1u32)), 102);
    assert_eq!(
        app.query::<Option<Listing>, _>("listing", (2u64,))
            .unwrap()
            .available,
        1
    );
    let shared_listing = AddListing {
        id: 70,
        name: "Two inventories".into(),
        price: 25,
        available: 4,
        description: b"Shared product, independent stock".to_vec(),
    };
    app.update_unit("add_to_main_and_branch", (8u64, shared_listing.clone()));
    let main_copy = app
        .query::<Option<Listing>, _>("listing", (70u64,))
        .unwrap();
    assert_eq!(
        app.query::<Option<Listing>, _>("branch_listing", (8u64, 70u64)),
        Some(main_copy.clone())
    );
    // Leave only the branch copy: the second insert will now fail after the first succeeds.
    assert!(app.update::<bool, _>("remove", (70u64,)));
    let stable_before_rejection = app.stable_image();
    app.reject_update(controller, "add_to_main_and_branch", (8u64, shared_listing));
    assert_eq!(app.query::<Option<Listing>, _>("listing", (70u64,)), None);
    assert_eq!(
        app.query::<Option<Listing>, _>("branch_listing", (8u64, 70u64)),
        Some(main_copy)
    );
    app.assert_stable_unchanged(&stable_before_rejection);
    assert!(app.update::<bool, _>("remove_branch", (8u64,)));
    app.reject_query("branch_listing", (8u64, 80u64));
    let stable_spring = app.stable_image();
    assert!(stable_spring != stable_currency);
    assert!(contains_bytes(&stable_spring, b"Spring arrivals"));
    app.report(json!({
        "placement": "retained root/main inventory; stable branch directory, branch inventories, settings and V2 pricing",
        "initial_stable_settings": stable_evidence(&stable_initial),
        "inventory_mutations_leave_stable_image_unchanged": true,
        "banner_payload_observed_in_physical_stable_memory": true,
        "stable_image_before_schema_upgrade": stable_before_upgrade,
        "stable_image_after_schema_conversion": stable_evidence(&stable_after_conversion),
        "schema_transition": "root V1 -> V2 delegates Branches V1 -> V2 and Inventory V1 -> V2; converted stock Cells, adopted settings/descriptions, created stable pricing",
        "conversion_and_cleanup_complete_before_install_returns": true,
        "same_version_keep_upgrade_preserves_current_root": true,
        "migrated_main_listing_count": 8,
        "migrated_branch_listing_count": 1,
        "post_upgrade_stable_mutation": stable_evidence(&stable_spring),
        "settings_name": "Mountain market",
        "nested_stock_value_converted_and_preserved": true,
        "nested_blob_bytes_retained": 16384,
        "settings_banner_retained": "Winter stock",
        "new_pricing_module_currency": "GEM",
        "new_featured_field_defaults_false_then_updates": true,
        "duplicate_and_over_reservation_rejected_without_state_change": true,
        "post_upgrade_remove_and_bounded_reclaim": true,
        "unauthorized_mutation_rejected": true,
    }))
}

fn workflow(pic: &PocketIc, root: &Path, controller: Principal) -> Value {
    let app = App::install(pic, root, "workflow", controller, ());
    app.assert_controller_guards(&["admit", "advance"]);
    app.assert_bounded_decoder("admit");
    let stable_initial = app.stable_image();
    let payload = vec![7u8; 64 * 1024];
    app.update_unit("admit", (41u64, 20u32, payload));
    app.update_unit("admit", (42u64, 3u32, vec![1u8; 8]));
    let stable_admitted = app.stable_image();
    assert!(stable_admitted != stable_initial);
    assert!(contains_bytes(&stable_admitted, &[7u8; 64]));
    app.reject_update(controller, "admit", (43u64, 0u32, Vec::<u8>::new()));
    app.reject_update(Principal::anonymous(), "advance", (41u64,));
    app.assert_stable_unchanged(&stable_admitted);
    for node in 0..5 {
        assert_eq!(
            app.update::<Option<Completion>, _>("advance", (41u64,)),
            Some(Completion {
                node,
                result: 224 + node as u64
            })
        );
    }
    let expected = Progress {
        total_nodes: 20,
        completed: 5,
        ready: 15,
        history_entries: 5,
        input_bytes: 65_536,
    };
    assert_eq!(app.query::<Progress, _>("progress", (41u64,)), expected);
    let recent: Vec<Completion> = app.query("recent", (41u64,));
    assert!(app.stable_image() != stable_admitted);
    let stable_at_upgrade = app.upgrade();
    assert_eq!(app.query::<Progress, _>("progress", (41u64,)), expected);
    assert_eq!(app.query::<Vec<Completion>, _>("recent", (41u64,)), recent);
    assert_eq!(app.query::<Progress, _>("progress", (42u64,)).completed, 0);
    for node in 5..20 {
        assert_eq!(
            app.update::<Option<Completion>, _>("advance", (41u64,)),
            Some(Completion {
                node,
                result: 224 + node as u64
            })
        );
    }
    assert_eq!(
        app.update::<Option<Completion>, _>("advance", (41u64,)),
        None
    );
    let complete: Progress = app.query("progress", (41u64,));
    assert_eq!(complete.completed, 20);
    assert_eq!(complete.ready, 0);
    assert_eq!(complete.history_entries, 16);
    assert_eq!(
        app.query::<Vec<Completion>, _>("recent", (41u64,)).len(),
        16
    );
    assert_eq!(
        app.update::<Option<Completion>, _>("advance", (42u64,)),
        Some(Completion { node: 0, result: 8 })
    );
    let stable_completed = app.stable_image();
    assert_ne!(stable_evidence(&stable_completed), stable_at_upgrade);
    app.report(json!({
        "placement": "retained root; stable workflow module and execution resources",
        "initial_stable_workflow": stable_evidence(&stable_initial),
        "admission_changes_stable_memory": stable_evidence(&stable_admitted),
        "input_payload_fragment_observed_in_physical_stable_memory": true,
        "rejected_operations_leave_stable_image_unchanged": true,
        "stable_image_preserved_across_upgrade": stable_at_upgrade,
        "post_upgrade_stable_progress": stable_evidence(&stable_completed),
        "full_payload_bytes": 65536,
        "completed_before_upgrade": 5,
        "completed_after_upgrade": 20,
        "history_ring_entries": 16,
        "independent_execution_preserved": true,
        "invalid_admission_rejected_without_state_change": true,
        "unauthorized_mutation_rejected": true,
    }))
}

fn rect(min_x: i64, min_y: i64, max_x: i64, max_y: i64) -> Rect {
    Rect {
        min_x,
        min_y,
        max_x,
        max_y,
    }
}

fn search_all(app: &App<'_>, area: Rect, initial: Option<Vec<u8>>) -> Vec<Entity> {
    let mut cursor = initial;
    let mut entities = Vec::new();
    for _ in 0..128 {
        let page: SearchPage = app.query("search", (area, 3u8, 2u8, cursor));
        assert!(page.entities.len() <= 3);
        assert!(page.visited_index_nodes <= 2);
        entities.extend(page.entities);
        cursor = page.next;
        if cursor.is_none() {
            return entities;
        }
    }
    panic!("bounded spatial pages did not finish");
}

fn world(pic: &PocketIc, root: &Path, controller: Principal) -> Value {
    let app = App::install(pic, root, "world", controller, ());
    app.assert_controller_guards(&["spawn", "move_entity", "remove", "reclaim"]);
    app.assert_bounded_decoder("spawn");
    for budget in [0u32, 129] {
        app.reject_update(controller, "reclaim", (budget,));
    }
    for (limit, nodes) in [(0u8, 1u8), (33, 1), (1, 0), (1, 33)] {
        app.reject_query(
            "search",
            (rect(0, 0, 10, 10), limit, nodes, None::<Vec<u8>>),
        );
    }
    app.reject_update(
        controller,
        "spawn",
        (99u64, "Invalid".to_owned(), rect(1, 0, 0, 1)),
    );
    let stable_initial = app.stable_image();
    assert!(
        !stable_initial.is_empty(),
        "hybrid stable anchor is initialized"
    );
    for id in 0..18u64 {
        let x = id as i64 * 10;
        app.update_unit("spawn", (id, format!("Tree {id}"), rect(x, 0, x + 2, 2)));
    }
    app.reject_update(
        Principal::anonymous(),
        "move_entity",
        (1u64, rect(900, 0, 902, 2)),
    );
    let area = rect(-1, -1, 200, 3);
    let first: SearchPage = app.query("search", (area, 3u8, 2u8, None::<Vec<u8>>));
    assert!(first.entities.len() <= 3);
    assert!(first.visited_index_nodes <= 2);
    let continuation = first.next.clone().expect("fixture must need several pages");
    app.reject_query("search", (area, 3u8, 2u8, Some(vec![0u8; 4])));
    let stable_at_upgrade = app.upgrade();
    let mut entities = first.entities;
    entities.extend(search_all(&app, area, Some(continuation.clone())));
    entities.sort_by_key(|entity| entity.id);
    assert_eq!(entities.len(), 18);
    for (id, entity) in entities.iter().enumerate() {
        assert_eq!(entity.id, id as u64);
        assert_eq!(entity.name, format!("Tree {id}"));
        assert_eq!(entity.energy, 100);
        assert_eq!(entity.area, rect(id as i64 * 10, 0, id as i64 * 10 + 2, 2));
    }
    app.update_unit("move_entity", (1u64, rect(900, 0, 902, 2)));
    app.reject_query("search", (area, 3u8, 2u8, Some(continuation)));
    assert!(app.update::<bool, _>("remove", (2u64,)));
    let reclaimed: u32 = app.update("reclaim", (64u32,));
    assert!(reclaimed <= 64);
    let remaining = search_all(&app, area, None);
    assert_eq!(remaining.len(), 16);
    assert!(
        !remaining
            .iter()
            .any(|entity| entity.id == 1 || entity.id == 2)
    );
    let moved = search_all(&app, rect(899, -1, 903, 3), None);
    assert_eq!(moved.len(), 1);
    assert_eq!(moved[0].id, 1);
    app.assert_stable_unchanged(&stable_initial);
    app.report(json!({
        "placement": "retained root, spatial index, and entity resources",
        "retained_mutations_leave_stable_image_unchanged": stable_evidence(&stable_initial),
        "stable_image_preserved_across_upgrade": stable_at_upgrade,
        "spatial_entities_retained": 18,
        "bounded_query_cursor_survives_upgrade": true,
        "query_result_limit": 3,
        "query_node_budget": 2,
        "malformed_and_stale_cursors_rejected": true,
        "post_upgrade_move_remove_and_reclaim": true,
        "unauthorized_mutation_rejected": true,
    }))
}

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let source_manifest =
        std::fs::read_to_string(root.join("target/ic-apps/source-after-build.sha256")).unwrap();
    assert_eq!(
        source_manifest,
        std::fs::read_to_string(root.join("target/ic-apps/source-before-build.sha256")).unwrap()
    );
    let artifact_manifest =
        std::fs::read_to_string(root.join("target/ic-apps/SHA256SUMS")).unwrap();
    verify_manifest(&root, &source_manifest);
    verify_manifest(&root, &artifact_manifest);
    let mut artifact_inspection = serde_json::Map::new();
    for name in [
        "quickstart-v1",
        "quickstart-v2",
        "shop-v1",
        "shop-v2",
        "workflow-v1",
        "workflow-v2",
        "world-v1",
        "world-v2",
        "async-probe-v1",
        "async-probe-v2",
    ] {
        let inspection: serde_json::Value = serde_json::from_slice(
            &std::fs::read(root.join(format!("target/ic-apps/{name}.inspect.json"))).unwrap(),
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
        "run tools/run-examples.sh or set POCKET_IC_BIN to PocketIC 16"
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
        .with_application_subnet()
        .with_server_binary(server)
        .build();
    let controller = Principal::self_authenticating(b"icrustmem example controller");
    assert_ne!(controller, Principal::anonymous());
    let reports = vec![
        quickstart(&pic, &root, controller),
        shop(&pic, &root, controller),
        workflow(&pic, &root, controller),
        world(&pic, &root, controller),
    ];
    let async_report = async_probe::qualify(&pic, &root);
    verify_manifest(&root, &source_manifest);
    verify_manifest(&root, &artifact_manifest);
    let report = json!({
        "artifact_sha256": artifact_manifest,
        "artifact_inspection": artifact_inspection,
        "provenance_checked_before_execution_and_report": true,
        "schema": "cdk-rsx.canister-proof.v1",
        "source_manifest_sha256": digest(source_manifest.as_bytes()),
        "server": server_version.trim(),
        "rust_toolchain": std::fs::read_to_string(root.join("target/ic-apps/toolchain.txt")).unwrap(),
        "tested_at_unix_seconds": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs(),
        "apps": reports,
        "cdk_rsx": async_report,
        "harness_sha256": { "main.rs": digest(include_bytes!("main.rs")), "async_probe.rs": digest(include_bytes!("async_probe.rs")) },
        "scope": "Four separate application canisters plus a cross-subnet cdk-rsx async fixture. Shop performs root/inventory/stock V1 -> V2 conversion and cleanup inside atomic installation, adopting settings/blobs and creating stable pricing. The other apps perform same-contract keep upgrades. Async tests cover real callbacks, trap cleanup, Store release, timers and the upgrade drain boundary. Native tests separately check exact resource identities; low-level memory/DTS tests remain in the store qualification suite.",
    });
    std::fs::write(
        root.join("tests/apps/report.json"),
        format!("{}\n", serde_json::to_string_pretty(&report).unwrap()),
    )
    .unwrap();
    println!("All four application canisters passed; evidence: tests/apps/report.json");
}
