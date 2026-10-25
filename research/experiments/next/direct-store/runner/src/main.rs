use candid::Principal;
use pocket_ic::PocketIcBuilder;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::path::PathBuf;
fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn call(pic: &pocket_ic::PocketIc, id: Principal, m: &str, words: &[u64]) -> Vec<u64> {
    let b = pic
        .update_call(
            id,
            Principal::anonymous(),
            m,
            words.iter().flat_map(|x| x.to_le_bytes()).collect(),
        )
        .unwrap();
    assert_eq!(b.len() % 8, 0);
    b.chunks_exact(8)
        .map(|x| u64::from_le_bytes(x.try_into().unwrap()))
        .collect()
}
fn verify(pic: &pocket_ic::PocketIc, id: Principal, from: u64, count: u64, mode: u64) {
    let b = pic
        .query_call(
            id,
            Principal::anonymous(),
            "verify",
            [from, count, mode]
                .iter()
                .flat_map(|x| x.to_le_bytes())
                .collect(),
        )
        .unwrap();
    assert_eq!(b.len(), 16);
    assert_eq!(u64::from_le_bytes(b[8..16].try_into().unwrap()), 1);
}
fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf();
    let wasm = std::fs::read(root.join("artifacts/probe.wasm")).unwrap();
    let server = PathBuf::from("/srv/shared/code/icrustmem/ver1/tmp/pocketic16/pocket-ic");
    let sh = hash(&std::fs::read(&server).unwrap());
    assert_eq!(
        sh,
        "69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792"
    );
    let mut report = json!({"status":"running","wasm_sha256":hash(&wasm),"server_sha256":sh,"trials":3,"settings":"application subnet defaults; one fresh canister per backend/population/trial; identical production Map/Deque source; already-open Store on both sides; counter0 includes scope and excludes transport; separate build messages of512; first+second pass within one update","rows":[],"build_rows":[],"stats":[]});
    let pic = PocketIcBuilder::new()
        .with_application_subnet()
        .with_server_binary(server)
        .build();
    for trial in 1..=3 {
        for n in [10000u64, 100000] {
            for backend in [0u64, 1] {
                let id = pic.create_canister();
                pic.add_cycles(id, 100_000_000_000_000);
                pic.install_canister(id, wasm.clone(), backend.to_le_bytes().to_vec(), None);
                assert_eq!(
                    pic.canister_status(id, None).unwrap().module_hash,
                    Some(Sha256::digest(&wasm).to_vec())
                );
                for which in [0u64, 1] {
                    let mut sum = 0;
                    for from in (0..n).step_by(512) {
                        let count = (n - from).min(512);
                        let r = call(&pic, id, "build", &[from, count, n, which]);
                        assert_eq!(r[1], count);
                        assert_eq!(r[2], 1);
                        sum += r[0];
                        report["build_rows"].as_array_mut().unwrap().push(json!({"trial":trial,"population":n,"backend":backend,"collection":which,"from":from,"count":count,"instructions":r[0]}));
                    }
                    report["rows"].as_array_mut().unwrap().push(json!({"trial":trial,"population":n,"backend":backend,"case":if which==0{"map_build"}else{"deque_build"},"operations":n,"first":sum,"second":null,"verified":true}));
                }
                for from in (0..n).step_by(4096) {
                    verify(&pic, id, from, (n - from).min(4096), 0);
                }
                for (which, name) in [
                    (0, "map_hit"),
                    (1, "deque_get"),
                    (2, "map_replace"),
                    (3, "deque_append"),
                    (4, "map_delete_reinsert"),
                    (5, "deque_pop_push"),
                ] {
                    for count in [1u64, 32] {
                        let r = call(&pic, id, "probe", &[which, count]);
                        verify(&pic, id, 0, count, 1);
                        assert_eq!(r[4], count);
                        assert_eq!(r[5], 1);
                        if which != 3 {
                            assert_eq!(r[1], r[3]);
                        }
                        if which == 0 || which == 2 || which == 4 {
                            assert_eq!(
                                r[1],
                                (0..count).map(|i| ((i * 313 + 17) % n) * 3).sum::<u64>()
                            );
                        }
                        if which == 1 {
                            assert_eq!(r[1], (0..count).map(|i| (i * 313 + 17) % n).sum::<u64>());
                        }
                        report["rows"].as_array_mut().unwrap().push(json!({"trial":trial,"population":n,"backend":backend,"case":name,"operations":count,"first":r[0],"second":r[2],"checksum_first":r[1],"checksum_second":r[3],"verified":true}));
                    }
                }
                verify(&pic, id, 0, 128, 1);
                let bytes = pic
                    .query_call(id, Principal::anonymous(), "stats", vec![])
                    .unwrap();
                let stats: Vec<u64> = bytes
                    .chunks_exact(8)
                    .map(|x| u64::from_le_bytes(x.try_into().unwrap()))
                    .collect();
                report["stats"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!({"trial":trial,"population":n,"backend":backend,"words":stats}));
                std::fs::write(
                    root.join("artifacts/results.json"),
                    serde_json::to_vec_pretty(&report).unwrap(),
                )
                .unwrap();
                pic.stop_canister(id, None).unwrap();
                pic.delete_canister(id, None).unwrap();
                println!("trial{trial} population{n} backend{backend} complete");
            }
        }
    }
    report["status"] = json!("complete");
    std::fs::write(
        root.join("artifacts/results.json"),
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .unwrap();
}
