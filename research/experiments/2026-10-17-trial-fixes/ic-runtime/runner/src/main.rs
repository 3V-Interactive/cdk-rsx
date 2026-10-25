use candid::{CandidType, Principal, utils::ArgumentEncoder};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    path::PathBuf,
    process::{Child, Command},
    time::Duration,
};
use trial_fixes_ic_runtime_probe::Snapshot;
struct Server(Child);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
fn invoke<A: ArgumentEncoder>(p: &PocketIc, c: Principal, m: &str, a: A, q: bool) -> Vec<u8> {
    let b = candid::encode_args(a).unwrap();
    (if q {
        p.query_call(c, Principal::anonymous(), m, b)
    } else {
        p.update_call(c, Principal::anonymous(), m, b)
    })
    .unwrap_or_else(|e| panic!("{m}: {e:?}"))
}
fn get<R: CandidType + for<'de> Deserialize<'de>, A: ArgumentEncoder>(
    p: &PocketIc,
    c: Principal,
    m: &str,
    a: A,
    q: bool,
) -> R {
    candid::decode_one(&invoke(p, c, m, a, q)).unwrap()
}
fn unit<A: ArgumentEncoder>(p: &PocketIc, c: Principal, m: &str, a: A) {
    candid::decode_args::<()>(&invoke(p, c, m, a, false)).unwrap();
}
fn maintenance(p: &PocketIc, c: Principal, budget: u32) -> (u64, bool) {
    candid::decode_args(&invoke(p, c, "maintenance", (budget,), false)).unwrap()
}
fn stats(p: &PocketIc, c: Principal) -> Vec<u64> {
    get(p, c, "stats", (), true)
}
fn state(p: &PocketIc, c: Principal, t: bool) -> Snapshot {
    get(p, c, "state", (t,), true)
}
fn diag(p: &PocketIc, c: Principal, t: bool) -> Vec<u64> {
    get(p, c, "inspect_allocation", (t,), false)
}
fn hash<T: serde::Serialize>(v: &T) -> String {
    format!("{:x}", Sha256::digest(serde_json::to_vec(v).unwrap()))
}
fn set(p: &PocketIc, c: Principal, k: u8, n: u32, b: u8, t: bool) -> Vec<u64> {
    let r: Vec<u64> = get(p, c, "assign", (k, n, b, t), false);
    assert_eq!(r.len(), 5);
    assert_eq!(r[0], r[1] + r[2] + r[3]);
    assert_eq!(r[4], u64::from(n));
    r
}
fn bytes(s: &Snapshot, k: u8) -> &[u8] {
    match k {
        0 => &s.plain,
        1 => &s.mixed,
        2 => &s.tight,
        3 => &s.wide,
        _ => unreachable!(),
    }
}
fn verify(old: &Snapshot, next: &Snapshot, k: u8, n: u64, fill: u8, prefix: u64) {
    assert_eq!(
        (
            next.scalar,
            &next.plain_id,
            &next.mixed_id,
            &next.tight_id,
            &next.wide_id,
            &next.anchor_id
        ),
        (
            old.scalar,
            &old.plain_id,
            &old.mixed_id,
            &old.tight_id,
            &old.wide_id,
            &old.anchor_id
        )
    );
    assert_eq!(
        (
            next.a_id.clone(),
            next.b_id.clone(),
            next.garbage_id.clone()
        ),
        (old.a_id.clone(), old.b_id.clone(), old.garbage_id.clone())
    );
    assert_eq!(next.anchor_bytes, b"anchor!!");
    let len = n - if k == 1 { prefix } else { 0 };
    assert_eq!(bytes(next, k), vec![fill; len as usize]);
    for j in 0..4u8 {
        if j != k {
            assert_eq!(bytes(old, j), bytes(next, j));
        }
    }
    if k == 1 {
        assert_eq!(next.mixed_child_id, next.anchor_id);
        assert_eq!(next.child_bytes, b"anchor!!");
        assert_eq!(next.mixed_stamp, 7);
    } else {
        assert_eq!(next.mixed_child_id, old.mixed_child_id);
        assert_eq!(next.mixed_stamp, old.mixed_stamp);
    }
}
fn reserve(mode: &str, n: u64, max: u64) -> u64 {
    if mode == "current" {
        ((n + 64).next_power_of_two().max(256) - 64).min(max)
    } else {
        n.next_power_of_two().min(max).max(n)
    }
}
fn cleanup_checks(p: &PocketIc, c: Principal, base: &Vec<u8>, rows: &mut Vec<Value>) {
    for stable in [false, true] {
        for nested in [false, true] {
            p.load_canister_snapshot(c, None, base.clone()).unwrap();
            unit(p, c, "create_garbage", (nested, stable));
            let in_scope: u64 = get(p, c, "detach_garbage", (nested, stable), false);
            assert_eq!(in_scope, 0);
            let before = stats(p, c);
            assert!(before[1] > 0);
            let status: (u64, bool) = maintenance(p, c, 0);
            assert_eq!(status, (0, true));
            assert_eq!(stats(p, c), before);
            let mut steps = Vec::new();
            for _ in 0..128 {
                let progress: (u64, bool) = maintenance(p, c, 1);
                assert!(progress.0 <= 1);
                steps.push(progress);
                if !progress.1 {
                    break;
                }
            }
            assert!(!steps.last().unwrap().1);
            assert_eq!(stats(p, c)[1], 0);
            let done: (u64, bool) = maintenance(p, c, 0);
            assert_eq!(done, (0, false));
            assert_eq!(state(p, c, stable).anchor_bytes, b"anchor!!");
            rows.push(json!({"case":"maintenance","stable":stable,"nested":nested,"in_scope_zero":in_scope,"zero_budget":status,"one_turn_progress":steps,"after":stats(p,c)}));
        }
        for moving in [true, false] {
            p.load_canister_snapshot(c, None, base.clone()).unwrap();
            unit(p, c, "create_garbage", (false, stable));
            let before = state(p, c, stable);
            assert!(!before.a_id.is_empty());
            if moving {
                unit(p, c, "move_alias", (stable,));
            } else {
                unit(p, c, "share_alias", (stable,));
                let _: u64 = get(p, c, "detach_garbage", (false, stable), false);
            }
            let after = state(p, c, stable);
            assert!(after.a_id.is_empty());
            assert_eq!(after.b_id, before.a_id);
            assert_eq!(after.b_bytes, b"garbage!");
            let progress: (u64, bool) = maintenance(p, c, 0);
            assert_eq!(progress, (0, false));
            assert_eq!(stats(p, c)[1], 0);
            rows.push(json!({"case":if moving{"move_in_one_scope"}else{"shared_survives_detach"},"stable":stable,"progress":progress,"identity_preserved":true,"content_verified":true}));
        }
        for trap in [false, true] {
            p.load_canister_snapshot(c, None, base.clone()).unwrap();
            let _ = set(p, c, 0, 508, 0x31, stable);
            unit(p, c, "create_garbage", (false, stable));
            let _: u64 = get(p, c, "detach_garbage", (false, stable), false);
            let before_state = state(p, c, stable);
            let before_stats = stats(p, c);
            assert!(before_stats[1] > 0);
            if trap {
                let error = p
                    .update_call(
                        c,
                        Principal::anonymous(),
                        "mutate_then_store_error",
                        candid::encode_args((stable,)).unwrap(),
                    )
                    .expect_err("Store Err must trap");
                assert!(
                    error
                        .reject_message
                        .contains("probe rollback after earlier scope")
                );
                assert_eq!(state(p, c, stable), before_state);
                assert_eq!(stats(p, c), before_stats);
            } else {
                let rejected: bool = get(p, c, "business_reject", (stable,), false);
                assert!(rejected);
                assert_eq!(state(p, c, stable), before_state);
                assert_eq!(stats(p, c)[1], 0);
                assert!(stats(p, c)[3] < before_stats[3]);
            }
            let after = stats(p, c);
            let progress: (u64, bool) = maintenance(p, c, 0);
            assert_eq!(progress.1, trap);
            rows.push(json!({"case":if trap{"trap_rolls_back_earlier_scope_and_cleanup"}else{"business_err_data_commits_cleanup"},"stable":stable,"state_unchanged":true,"stats_before":before_stats,"stats_after":after,"maintenance":progress}));
        }
        for kind in 0..4u8 {
            p.load_canister_snapshot(c, None, base.clone()).unwrap();
            let before = state(p, c, stable);
            let before_stats = stats(p, c);
            let max = match kind {
                0 => 8192,
                1 => {
                    let v: Vec<u64> = get(p, c, "bounds", (), true);
                    v[1] as u32
                }
                2 => 1036,
                3 => 4096,
                _ => unreachable!(),
            };
            let error = p
                .update_call(
                    c,
                    Principal::anonymous(),
                    "assign",
                    candid::encode_args((kind, max + 1, 0x55u8, stable)).unwrap(),
                )
                .expect_err("declared bound must reject");
            assert!(error.reject_message.contains("bytes exceed declared bound"));
            assert_eq!(state(p, c, stable), before);
            assert_eq!(stats(p, c), before_stats);
            rows.push(json!({"case":"declared_bound_rejection","kind":kind,"stable":stable,"state_and_stats_unchanged":true}));
        }
    }
    let error = p
        .query_call(
            c,
            Principal::anonymous(),
            "maintenance_query_reject",
            candid::encode_args(()).unwrap(),
        )
        .expect_err("query must reject mutable maintenance");
    assert!(
        error
            .reject_message
            .contains("query cannot acquire mutable storage access")
    );
    rows.push(json!({"case":"query_rejects_maintenance","rejection":error.reject_message}));
}
fn main() {
    let lane = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf();
    let current_only = std::env::args().any(|arg| arg == "--current-only");
    let binary = PathBuf::from(std::env::var("POCKET_IC_BIN").unwrap());
    let port = lane.join("pocketic.port");
    let _ = std::fs::remove_file(&port);
    let mut server = Server(
        Command::new(&binary)
            .args(["--ttl", "120", "--hard-ttl", "1800", "--port-file"])
            .arg(&port)
            .stdout(std::fs::File::create(lane.join("pocketic-server.log")).unwrap())
            .stderr(std::fs::File::create(lane.join("pocketic-server.err.log")).unwrap())
            .spawn()
            .unwrap(),
    );
    let pid = server.0.id();
    let url = (0..500)
        .find_map(|_| {
            if let Ok(s) = std::fs::read_to_string(&port) {
                if let Ok(p) = s.trim().parse::<u16>() {
                    return Some(format!("http://127.0.0.1:{p}/"));
                }
            }
            std::thread::sleep(Duration::from_millis(20));
            None
        })
        .unwrap();
    let mut samples = Vec::new();
    let mut correctness = Vec::new();
    let mut artifacts = Vec::new();
    let mut bounds_record = Vec::new();
    {
        let pic = PocketIcBuilder::new()
            .with_application_subnet()
            .with_server_url(url.parse().unwrap())
            .build();
        for mode in if current_only {
            vec!["current"]
        } else {
            vec!["control", "current"]
        } {
            let wasm = std::fs::read(lane.join(format!(
                "artifacts/{mode}/trial-fixes-ic-runtime-probe.wasm"
            )))
            .unwrap();
            artifacts.push(json!({"mode":mode,"sha256":format!("{:x}",Sha256::digest(&wasm)),"bytes":wasm.len()}));
            for trial in 0..3u8 {
                let cid = pic.create_canister();
                pic.add_cycles(cid, 100_000_000_000_000);
                pic.install_canister(cid, wasm.clone(), candid::encode_args(()).unwrap(), None);
                unit(&pic, cid, "seed", ());
                let bounds: Vec<u64> = get(&pic, cid, "bounds", (), true);
                let prefix = bounds[0];
                let maxima = [8192, bounds[1], 1036, 4096];
                bounds_record.push(json!({"mode":mode,"trial":trial,"bounds":bounds}));
                let base = pic.take_canister_snapshot(cid, None, None).unwrap();
                assert_eq!(stats(&pic, cid)[1], 0);
                for stable in [false, true] {
                    for scalar in [false, true] {
                        pic.load_canister_snapshot(cid, None, base.id.clone())
                            .unwrap();
                        let values: Vec<u64> =
                            get(&pic, cid, "read_control", (scalar, stable), true);
                        assert_eq!(values[0], values[1] + values[2] + values[3]);
                        assert_eq!(values[4], if scalar { 7 } else { 0 });
                        samples.push(json!({"mode":mode,"trial":trial,"case":"read_control","stable":stable,"scalar":scalar,"counters":values}));
                    }
                    for kind in 0..3u8 {
                        pic.load_canister_snapshot(cid, None, base.id.clone())
                            .unwrap();
                        let before = stats(&pic, cid);
                        let values: Vec<u64> =
                            get(&pic, cid, "write_control", (kind, stable), false);
                        assert_eq!(values[0], values[1] + values[2] + values[3]);
                        assert_eq!(values[4], if kind == 0 { 0 } else { 7 });
                        let after = stats(&pic, cid);
                        if kind < 2 {
                            assert_eq!(before, after);
                        } else {
                            assert_eq!(after[1], before[1] + 1);
                        }
                        samples.push(json!({"mode":mode,"trial":trial,"case":"write_control","stable":stable,"kind":kind,"counters":values,"stats_before":before,"stats_after":after}));
                    }
                    for kind in 0..4u8 {
                        let max = maxima[kind as usize];
                        let mut lengths = vec![192u64, 193, 449, 508, 772, 960, 961, 1000, max];
                        lengths.sort();
                        lengths.dedup();
                        lengths.retain(|n| *n <= max && (kind != 1 || *n >= prefix));
                        for n in lengths {
                            pic.load_canister_snapshot(cid, None, base.id.clone())
                                .unwrap();
                            let before = state(&pic, cid, stable);
                            let before_stats = stats(&pic, cid);
                            let values = set(&pic, cid, kind, n as u32, 0x5a, stable);
                            let after = state(&pic, cid, stable);
                            verify(&before, &after, kind, n, 0x5a, prefix);
                            let physical = diag(&pic, cid, stable);
                            let d = &physical[kind as usize * 6..kind as usize * 6 + 6];
                            assert_eq!(d[0], n);
                            assert_eq!(d[1], reserve(mode, n, max));
                            assert_eq!(
                                d[5], 0,
                                "initialized tail must be zero after fresh assignment"
                            );
                            samples.push(json!({"mode":mode,"trial":trial,"case":"from_default","kind":kind,"object_len":n,"stable":stable,"counters":values,"allocation":d,"stats_before":before_stats,"stats_after":stats(&pic,cid),"state_sha256":hash(&after)}));
                        }
                    }
                    for (kind, sequence) in [
                        (2u8, vec![508u32, 772, 961, 1025, 1036]),
                        (
                            3u8,
                            vec![100, 129, 193, 449, 508, 772, 961, 1025, 1985, 4000],
                        ),
                        (1u8, vec![508, 772, 961, 1025, 1036]),
                    ] {
                        pic.load_canister_snapshot(cid, None, base.id.clone())
                            .unwrap();
                        let mut old_diag = diag(&pic, cid, stable);
                        let mut old_state = state(&pic, cid, stable);
                        for n in sequence {
                            let before_stats = stats(&pic, cid);
                            let values = set(&pic, cid, kind, n, 0x6b, stable);
                            let after = state(&pic, cid, stable);
                            verify(&old_state, &after, kind, u64::from(n), 0x6b, prefix);
                            let after_diag = diag(&pic, cid, stable);
                            let start = kind as usize * 6;
                            let d = &after_diag[start..start + 6];
                            let old = &old_diag[start..start + 6];
                            let reused = u64::from(n) <= old[1] && old[2] != 0;
                            assert_eq!(d[0], u64::from(n));
                            assert_eq!(
                                d[1],
                                if reused {
                                    old[1]
                                } else {
                                    reserve(mode, u64::from(n), maxima[kind as usize])
                                }
                            );
                            assert_eq!((d[2], d[3]) == (old[2], old[3]), reused);
                            assert_eq!(d[5], 0);
                            samples.push(json!({"mode":mode,"trial":trial,"case":"growth_sequence","kind":kind,"object_len":n,"stable":stable,"counters":values,"allocation_before":old,"allocation":d,"reused":reused,"stats_before":before_stats,"stats_after":stats(&pic,cid),"state_sha256":hash(&after)}));
                            old_diag = after_diag;
                            old_state = after;
                        }
                    }
                }
                if mode == "current" && trial == 0 {
                    cleanup_checks(&pic, cid, &base.id, &mut correctness);
                }
                pic.delete_canister_snapshot(cid, None, base.id).unwrap();
                println!("{mode} trial{trial} passed");
            }
        }
    }
    server.0.kill().unwrap();
    let exit = server.0.wait().unwrap();
    let report = json!({"status":"passed","pocket_ic":"16.0.0","subnet":"application; default Production instruction config","server_sha256":format!("{:x}",Sha256::digest(std::fs::read(binary).unwrap())),"server_pid":pid,"server_reaped":true,"server_exit":format!("{exit}"),"counter_order":["complete_scope","entry","body","exit","object_len_or_value"],"allocation_order":["encoded_len","initialized_capacity","block_offset","incarnation","revision","tail_nonzero_bytes"],"stats_order":["live","retired","allocated_blocks","allocated_bytes","retained_exposed","stable_capacity","descriptor_pages"],"artifacts":artifacts,"bounds":bounds_record,"sample_count":samples.len(),"samples":samples,"correctness":correctness});
    std::fs::write(
        lane.join(if current_only {
            "final-current-results.json"
        } else {
            "results.json"
        }),
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .unwrap();
    println!(
        "PASS {} timed samples + {} semantic checks; server {pid} reaped",
        report["sample_count"],
        report["correctness"].as_array().unwrap().len()
    );
}
