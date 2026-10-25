use candid::{CandidType, Deserialize, Principal, utils::ArgumentEncoder};
use pocket_ic::{CanisterSettings, PocketIc, PocketIcBuilder};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn update<R: CandidType + for<'de> Deserialize<'de>, A: ArgumentEncoder>(
    p: &PocketIc,
    c: Principal,
    m: &str,
    a: A,
) -> R {
    candid::decode_one(
        &p.update_call(
            c,
            Principal::anonymous(),
            m,
            candid::encode_args(a).unwrap(),
        )
        .unwrap_or_else(|e| panic!("{m}: {e:?}")),
    )
    .unwrap()
}
fn query<R: CandidType + for<'de> Deserialize<'de>, A: ArgumentEncoder>(
    p: &PocketIc,
    c: Principal,
    m: &str,
    a: A,
) -> R {
    candid::decode_one(
        &p.query_call(
            c,
            Principal::anonymous(),
            m,
            candid::encode_args(a).unwrap(),
        )
        .unwrap_or_else(|e| panic!("{m}: {e:?}")),
    )
    .unwrap()
}
fn query_args<R: for<'de> candid::utils::ArgumentDecoder<'de>, A: ArgumentEncoder>(
    p: &PocketIc,
    c: Principal,
    m: &str,
    a: A,
) -> R {
    candid::decode_args(
        &p.query_call(
            c,
            Principal::anonymous(),
            m,
            candid::encode_args(a).unwrap(),
        )
        .unwrap_or_else(|e| panic!("{m}: {e:?}")),
    )
    .unwrap()
}
fn status(p: &PocketIc, c: Principal) -> Value {
    let s = p.canister_status(c, None).unwrap();
    json!({"main_bytes":s.memory_metrics.wasm_memory_size.0.to_string(),"stable_bytes":s.memory_metrics.stable_memory_size.0.to_string(),"limit":s.settings.wasm_memory_limit.0.to_string(),"module_sha256":s.module_hash.map(|h|h.iter().map(|b|format!("{b:02x}")).collect::<String>())})
}
fn settle(p: &PocketIc) {
    for _ in 0..256 {
        p.tick();
    }
}
fn upgrade(p: &PocketIc, c: Principal, w: &[u8]) {
    settle(p);
    p.upgrade_eop_canister(c, w.to_vec(), vec![], None).unwrap();
}
fn installed(p: &PocketIc, w: &[u8], mode: u8) -> Principal {
    let c = p.create_canister_with_settings(
        None,
        Some(CanisterSettings {
            wasm_memory_limit: Some(candid::Nat::from(4u64 << 30)),
            ..Default::default()
        }),
    );
    p.add_cycles(c, 1_000_000_000_000_000);
    p.install_canister(c, w.to_vec(), vec![mode], None);
    c
}
fn rejected_width(p: &PocketIc, c: Principal, w: &[u8]) -> String {
    let before = status(p, c);
    settle(p);
    let error = format!(
        "{:?}",
        p.upgrade_eop_canister(c, w.to_vec(), vec![], None)
            .unwrap_err()
    );
    assert!(
        error.contains("unreachable"),
        "expected early physical-profile trap, got {error}"
    );
    assert_eq!(status(p, c), before);
    error
}
fn main() {
    let archive = PathBuf::from(std::env::args().nth(1).expect("archive"));
    let server = PathBuf::from(std::env::var_os("POCKET_IC_BIN").unwrap());
    let v1 = std::fs::read(archive.join("inputs/wasm32-v1.wasm")).unwrap();
    let v2 = std::fs::read(archive.join("inputs/wasm32-v2.wasm")).unwrap();
    let wide = std::fs::read(archive.join("inputs/wasm64-v1.wasm")).unwrap();
    assert_ne!(v1, v2);
    let p = PocketIcBuilder::new()
        .with_application_subnet()
        .with_server_binary(server.clone())
        .build();
    assert!(!p.auto_progress_enabled());
    let mut rows = Vec::new();
    // Separate initialized Stores prove native payloads at ordinary and >3GiB physical addresses.
    for mode in [0u8, 2u8] {
        let c = installed(&p, &v1, mode);
        update::<(), _>(&p, c, "populate", (0u64, 1000u64, false));
        assert_eq!(
            query_args::<(u64, u64, u64, u64), _>(&p, c, "verify", (1000u64,)),
            (1000, 1000, 1000, 1000)
        );
        let before = status(&p, c);
        let trap = format!(
            "{:?}",
            p.update_call(
                c,
                Principal::anonymous(),
                "populate",
                candid::encode_args((1000u64, 1024u64, true)).unwrap()
            )
            .unwrap_err()
        );
        assert!(trap.contains("intentional target rollback"));
        assert_eq!(status(&p, c), before);
        assert_eq!(
            query_args::<(u64, u64, u64, u64), _>(&p, c, "verify", (1000u64,)),
            (1000, 1000, 1000, 1000)
        );
        upgrade(&p, c, &v2);
        assert_eq!(query::<u64, _>(&p, c, "revision", ()), 2);
        assert_eq!(
            query_args::<(u64, u64, u64, u64), _>(&p, c, "verify", (1000u64,)),
            (1000, 1000, 1000, 1000)
        );
        update::<(), _>(&p, c, "populate", (1000u64, 100u64, false));
        let reject = rejected_width(&p, c, &wide);
        assert_eq!(
            query_args::<(u64, u64, u64, u64), _>(&p, c, "verify", (1100u64,)),
            (1100, 1100, 1100, 1100)
        );
        update::<(), _>(&p, c, "populate", (1100u64, 100u64, false));
        upgrade(&p, c, &v2);
        assert_eq!(
            query_args::<(u64, u64, u64, u64), _>(&p, c, "verify", (1200u64,)),
            (1200, 1200, 1200, 1200)
        );
        rows.push(json!({"mode":if mode==0{"ordinary-store"}else{"Store-at-3GiB-physical-bias"},"exact_collections":["retained Map","retained HashMap","retained Vec","stable Map"],"verified_records_each":1200,"late_growth_trap":trap,"cross_width_rejection":reject,"repeated_KEEP":true,"postfailure_fresh_writes":true,"memory":status(&p,c)}));
        p.stop_canister(c, None).unwrap();
        p.delete_canister(c, None).unwrap();
    }
    // A full retained capability crosses isize::MAX; only eight-byte windows are lent.
    let c = installed(&p, &v1, 1);
    let base = (16u64 << 20) + 64;
    let end = (4u64 << 30) - 65536;
    let len = end - base;
    let offsets = vec![
        (2u64 << 30) - 8 - base,
        (2u64 << 30) + 17 - base,
        (3u64 << 30) + 32 - base,
        end - 32 - base,
    ];
    assert!(offsets[2] > i32::MAX as u64);
    assert_eq!(
        update::<u64, _>(
            &p,
            c,
            "sparse_write",
            (len, offsets.clone(), 0xabcdu64, false)
        ),
        len
    );
    assert_eq!(
        query_args::<(u64, Vec<u64>), _>(&p, c, "sparse_read", (offsets.clone(),)),
        (len, vec![0xabcd; 4])
    );
    let before = status(&p, c);
    let trap = format!(
        "{:?}",
        p.update_call(
            c,
            Principal::anonymous(),
            "sparse_write",
            candid::encode_args((len, offsets.clone(), 0xdeadu64, true)).unwrap()
        )
        .unwrap_err()
    );
    assert!(trap.contains("intentional high-window rollback"));
    assert_eq!(status(&p, c), before);
    assert_eq!(
        query_args::<(u64, Vec<u64>), _>(&p, c, "sparse_read", (offsets.clone(),)),
        (len, vec![0xabcd; 4])
    );
    let beyond = format!(
        "{:?}",
        p.update_call(
            c,
            Principal::anonymous(),
            "sparse_write",
            candid::encode_args((len + 1, offsets.clone(), 0xdeadu64, false)).unwrap()
        )
        .unwrap_err()
    );
    assert!(beyond.contains("Capacity"));
    assert_eq!(status(&p, c), before);
    let stable_offset = (4u64 << 30) + 12345;
    update::<(), _>(&p, c, "stable_write", (stable_offset, 0x13579u64, false));
    assert_eq!(
        query::<u64, _>(&p, c, "stable_read", (stable_offset,)),
        0x13579
    );
    let stable_trap = format!(
        "{:?}",
        p.update_call(
            c,
            Principal::anonymous(),
            "stable_write",
            candid::encode_args((stable_offset, 0xdeadbeefu64, true)).unwrap()
        )
        .unwrap_err()
    );
    assert!(stable_trap.contains("intentional stable64 rollback"));
    upgrade(&p, c, &v2);
    assert_eq!(
        query_args::<(u64, Vec<u64>), _>(&p, c, "sparse_read", (offsets.clone(),)),
        (len, vec![0xabcd; 4])
    );
    assert_eq!(
        query::<u64, _>(&p, c, "stable_read", (stable_offset,)),
        0x13579
    );
    let reject = rejected_width(&p, c, &wide);
    update::<u64, _>(
        &p,
        c,
        "sparse_write",
        (len, offsets.clone(), 0x9876u64, false),
    );
    assert_eq!(
        query_args::<(u64, Vec<u64>), _>(&p, c, "sparse_read", (offsets.clone(),)),
        (len, vec![0x9876; 4])
    );
    rows.push(json!({"mode":"large-retained-capability","absolute_window_addresses":offsets.iter().map(|o|o+base).collect::<Vec<_>>(),"logical_extent":len,"stable64_offset":stable_offset,"late_trap":trap,"beyond_usable_end":beyond,"stable_trap":stable_trap,"KEEP_preserves_high_windows":true,"cross_width_rejection":reject,"postfailure_fresh_write":true,"memory":status(&p,c)}));
    p.stop_canister(c, None).unwrap();
    p.delete_canister(c, None).unwrap();
    // Reverse target crossing also rejects before interpreting the saved profile.
    let c = installed(&p, &wide, 0);
    update::<(), _>(&p, c, "populate", (0u64, 100u64, false));
    let reject = rejected_width(&p, c, &v1);
    assert_eq!(
        query_args::<(u64, u64, u64, u64), _>(&p, c, "verify", (100u64,)),
        (100, 100, 100, 100)
    );
    update::<(), _>(&p, c, "populate", (100u64, 100u64, false));
    assert_eq!(
        query_args::<(u64, u64, u64, u64), _>(&p, c, "verify", (200u64,)),
        (200, 200, 200, 200)
    );
    rows.push(json!({"mode":"reverse-width-rejection","error":reject,"latest_values_and_fresh_writes":true,"memory":status(&p,c)}));
    p.stop_canister(c, None).unwrap();
    p.delete_canister(c, None).unwrap();
    drop(p);
    let out = json!({"sdk":"5d673a2401b035e301f21ff2251a1d38fbb4377e","artifacts":{"wasm32-v1":sha(&v1),"wasm32-v2":sha(&v2),"wasm64-v1":sha(&wide)},"server_sha256":sha(&std::fs::read(server).unwrap()),"cases":rows,"scope":"Trusted fixture; shifted Store tests high absolute payload addresses, not logical collection offsets above2GiB. Large adapter capability separately tests high relative windows. No performance claim."});
    std::fs::write(
        archive.join("results.json"),
        serde_json::to_vec_pretty(&out).unwrap(),
    )
    .unwrap();
    println!("{}", serde_json::to_string_pretty(&out).unwrap());
}
