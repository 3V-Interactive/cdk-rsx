//! Matched complete transport screen using the existing typed Reactor fixture.
use candid::{
    Principal,
    utils::{ArgumentDecoder, ArgumentEncoder},
};
use cdk_rsx_reactor::Address;
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    time::Instant,
};
type Snapshot = (u64, u64, u64, u64, u64, u32, u32, u32);
type Diagnostics = (u64, Option<u64>, bool, bool, bool, bool, u64, u64, u64);
fn sha(path: &Path) -> String {
    format!("{:x}", Sha256::digest(std::fs::read(path).unwrap()))
}
fn update<A: ArgumentEncoder, R: for<'a> ArgumentDecoder<'a>>(
    pic: &PocketIc,
    id: Principal,
    method: &str,
    args: A,
) -> R {
    let result = pic
        .update_call(
            id,
            Principal::anonymous(),
            method,
            candid::encode_args(args).unwrap(),
        )
        .unwrap_or_else(|e| panic!("{method}: {e:?}"));
    candid::decode_args(&result).unwrap()
}
fn query<A: ArgumentEncoder, R: for<'a> ArgumentDecoder<'a>>(
    pic: &PocketIc,
    id: Principal,
    method: &str,
    args: A,
) -> R {
    let result = pic
        .query_call(
            id,
            Principal::anonymous(),
            method,
            candid::encode_args(args).unwrap(),
        )
        .unwrap_or_else(|e| panic!("{method}: {e:?}"));
    candid::decode_args(&result).unwrap()
}
fn snapshot(pic: &PocketIc, id: Principal) -> Snapshot {
    query(pic, id, "snapshot", ())
}
fn diagnostics(pic: &PocketIc, id: Principal) -> Diagnostics {
    query(pic, id, "diagnostics", ())
}
fn publications(pic: &PocketIc, id: Principal) -> (u64, u64, u64, u64, u64) {
    query(pic, id, "publication_stats", ())
}
fn idle(pic: &PocketIc, id: Principal) -> bool {
    let s = snapshot(pic, id);
    let d = diagnostics(pic, id);
    s.3 == 0 && s.4 == 0 && s.5 == 0 && s.6 == 0 && !d.2 && !d.3 && !d.4 && !d.5
}
fn counters(pic: &PocketIc, id: Principal, observed: bool) -> Vec<u64> {
    if !observed {
        return Vec::new();
    }
    let (v,): (Vec<u64>,) = query(pic, id, "benchmark_message_instructions", ());
    v
}
fn install(pic: &PocketIc, subnet: Principal, wasm: &[u8]) -> Principal {
    let id = pic.create_canister_on_subnet(None, None, subnet);
    pic.add_cycles(id, 100_000_000_000_000);
    pic.install_canister(id, wasm.to_vec(), candid::encode_args(()).unwrap(), None);
    id
}
fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    assert_eq!(args.len(), 2, "manifest.json results.json");
    let manifest_path = PathBuf::from(&args[0]);
    let output = PathBuf::from(&args[1]);
    // Refuse to replace any existing evidence, including a failed prior run.
    std::fs::OpenOptions::new().write(true).create_new(true).open(&output).expect("exclusive new result path");
    let manifest: Value = serde_json::from_slice(&std::fs::read(&manifest_path).unwrap()).unwrap();
    let server = PathBuf::from(manifest["server"].as_str().unwrap());
    let pic = PocketIcBuilder::new()
        .with_application_subnet()
        .with_application_subnet()
        .with_server_binary(server.clone())
        .build();
    let subnets = pic.topology().get_app_subnets();
    assert_eq!(subnets.len(), 2);
    let started = Instant::now();
    let mut rows = Vec::new();
    let mut case = 0;
    for flavor in ["ordinary", "observer"] {
        let observed = flavor == "observer";
        for bytes in [304u32] {
            for count in [128u32] {
                for requests in [false, true] {
                    let variants = manifest["variants"].as_array().unwrap();
                    let order = if case % 2 == 0 {
                        vec![0, 1]
                    } else {
                        vec![1, 0]
                    };
                    for index in order {
                        let variant = &variants[index];
                        let name = variant["name"].as_str().unwrap();
                        let wasm_path = PathBuf::from(variant[flavor].as_str().unwrap());
                        let wasm = std::fs::read(&wasm_path).unwrap();
                        let a = install(&pic, subnets[0], &wasm);
                        let b = install(&pic, subnets[1], &wasm);
                        update::<_, ()>(&pic, a, "add_peer", (b,));
                        update::<_, ()>(&pic, b, "add_peer", (a,));
                        assert!(idle(&pic, a) && idle(&pic, b));
                        let before = [counters(&pic, a, observed), counters(&pic, b, observed)];
                        let cycle_before = pic.cycle_balance(a) + pic.cycle_balance(b);
                        let wall = Instant::now();
                        let (addresses,): (Vec<Address>,) =
                            update(&pic, a, "queue_screen", (b, count, bytes, requests));
                        assert_eq!(addresses.len(), if requests { count as usize } else { 0 });
                        let queued = [snapshot(&pic, a), snapshot(&pic, b)];
                        // The queue call must commit all ownership before the first
                        // launch, not put preparation/encoding in an excluded entry.
                        assert_eq!(queued[0].4, u64::from(count));
                        assert_eq!(queued[0].5, 0);
                        assert_eq!(queued[1].0, 0);
                        let queued_metrics = diagnostics(&pic, a);
                        assert_eq!(queued_metrics.7, 0);
                        let mut ticks = 0;
                        loop {
                            let delivered = snapshot(&pic, b);
                            if delivered.0 == u64::from(count)
                                && delivered.1 == u64::from(count) * u64::from(bytes)
                                && idle(&pic, a)
                                && idle(&pic, b)
                                && (!requests || publications(&pic, a).4 == u64::from(count))
                            {
                                break;
                            }
                            assert!(
                                ticks < 2000,
                                "transport did not drain {name}/{flavor}/{bytes}/{count}/{requests}"
                            );
                            pic.tick();
                            ticks += 1;
                        }
                        if requests {
                            let (consumed, body_bytes): (u64, u64) =
                                update(&pic, a, "consume_screen", (addresses, bytes));
                            assert_eq!(
                                (consumed, body_bytes),
                                (u64::from(count), u64::from(count) * u64::from(bytes))
                            );
                        }
                        // Host-only phase boundary after unchanged work/consume.
                        // No extra root update, reclamation or warmup occurs here.
                        let after_work = [counters(&pic, a, observed), counters(&pic, b, observed)];
                        let cycles_after_work = pic.cycle_balance(a) + pic.cycle_balance(b);
                        let mut reclaim = Vec::new();
                        for (label, id) in [("a", a), ("b", b)] {
                            for turn in 0..2000 {
                                let (pending, units): (bool, u64) =
                                    update(&pic, id, "screen_reclaim", ());
                                assert!(units <= 8);
                                reclaim.push(json!({"canister":label,"turn":turn,"pending":pending,"work_units":units}));
                                if !pending {
                                    break;
                                }
                                assert!(turn < 1999, "bounded cleanup did not drain");
                            }
                        }
                        assert!(idle(&pic, a) && idle(&pic, b));
                        assert_eq!(publications(&pic, a), (0, 0, 0, 0, 0));
                        assert_eq!(publications(&pic, b), (0, 0, 0, 0, 0));
                        let final_state = [snapshot(&pic, a), snapshot(&pic, b)];
                        assert_eq!(final_state[0].0, 0);
                        assert_eq!(final_state[1].0, u64::from(count));
                        assert_eq!(final_state[1].1, u64::from(count) * u64::from(bytes));
                        assert_eq!(final_state[0].2 + final_state[1].2, 0);
                        let final_diagnostics = [diagnostics(&pic, a), diagnostics(&pic, b)];
                        assert_eq!(final_diagnostics[0].8 + final_diagnostics[1].8, 0);
                        let after = [counters(&pic, a, observed), counters(&pic, b, observed)];
                        let mut entries = BTreeMap::new();
                        if observed {
                            let receipt: Value = serde_json::from_slice(
                                &std::fs::read(variant["receipt"].as_str().unwrap()).unwrap(),
                            )
                            .unwrap();
                            let labels = receipt["entries"].as_array().unwrap();
                            for (i, label) in labels.iter().enumerate() {
                                let sum = (0..2)
                                    .map(|c| after[c][i * 4] - before[c][i * 4])
                                    .sum::<u64>();
                                let calls = (0..2)
                                    .map(|c| after[c][i * 4 + 1] - before[c][i * 4 + 1])
                                    .sum::<u64>();
                                entries.insert(
                                    label["label"].as_str().unwrap().to_owned(),
                                    json!({"sum":sum,"count":calls,
                                        "work_sum":(0..2).map(|c| after_work[c][i * 4] - before[c][i * 4]).sum::<u64>(),
                                        "work_count":(0..2).map(|c| after_work[c][i * 4 + 1] - before[c][i * 4 + 1]).sum::<u64>(),
                                        "cleanup_sum":(0..2).map(|c| after[c][i * 4] - after_work[c][i * 4]).sum::<u64>(),
                                        "cleanup_count":(0..2).map(|c| after[c][i * 4 + 1] - after_work[c][i * 4 + 1]).sum::<u64>()}),
                                );
                            }
                            std::fs::write(
                                output.with_extension("last-counter-check.json"),
                                serde_json::to_vec_pretty(&json!({
                                    "variant": name, "flavor": flavor, "size": bytes,
                                    "items": count, "requests": requests,
                                    "before": before, "after": after, "entries": entries,
                                    "final_snapshots": final_state, "final_diagnostics": final_diagnostics,
                                })).unwrap(),
                            ).unwrap();
                            assert_eq!(entries["canister_update queue_screen"]["count"], 1);
                            assert_eq!(entries["cdk_cleanup"]["count"], 0);
                            assert_eq!(entries["timer_scope_cleanup"]["count"], 0);
                            let calls = entries["canister_update reactor_receive"]["count"]
                                .as_u64()
                                .unwrap()
                                + entries["canister_update reactor_turn"]["count"]
                                    .as_u64()
                                    .unwrap();
                            assert_eq!(
                                entries["cdk_reply_or_reject"]["count"], calls,
                                "callback closure"
                            );
                            assert_eq!(
                                entries["timer_scope_reply_or_reject"]["count"],
                                entries["canister_update <cdk-rsx internal> timer_executor"]["count"]
                            );
                        }
                        let whole = entries
                            .values()
                            .map(|e| e["sum"].as_u64().unwrap())
                            .sum::<u64>();
                        let work = entries.values().map(|e| e["work_sum"].as_u64().unwrap()).sum::<u64>();
                        let cleanup = entries.values().map(|e| e["cleanup_sum"].as_u64().unwrap()).sum::<u64>();
                        assert_eq!(whole, work + cleanup);
                        if observed {
                            for (label, e) in &entries {
                                assert_eq!(e["sum"].as_u64().unwrap(), e["work_sum"].as_u64().unwrap() + e["cleanup_sum"].as_u64().unwrap());
                                assert_eq!(e["count"].as_u64().unwrap(), e["work_count"].as_u64().unwrap() + e["cleanup_count"].as_u64().unwrap());
                                if label == "canister_update screen_reclaim" {
                                    assert_eq!(e["work_count"], 0);
                                    assert_eq!(e["cleanup_count"].as_u64().unwrap(), reclaim.len() as u64);
                                } else {
                                    assert_eq!(e["cleanup_count"], 0, "unexpected deferred work during explicit cleanup: {label}");
                                }
                            }
                        }
                        let queue = entries
                            .get("canister_update queue_screen")
                            .map_or(0, |e| e["sum"].as_u64().unwrap());
                        let row = json!({"variant":name,"flavor":flavor,"size":bytes,"items":count,"requests":requests,"canisters":[a.to_text(),b.to_text()],"wasm_sha256":sha(&wasm_path),"queued_before_first_launch":queued,"queued_diagnostics":queued_metrics,"snapshots":final_state,"diagnostics":final_diagnostics,"reclaim":reclaim,"ticks":ticks,"wall_seconds":wall.elapsed().as_secs_f64(),"cycle_debit":(cycle_before-pic.cycle_balance(a)-pic.cycle_balance(b)).to_string(),"counters_before":before,"counters_after_work":after_work,"counters_after":after,"work_instructions":work,"cleanup_instructions":cleanup,"work_cycle_debit":(cycle_before-cycles_after_work).to_string(),"cleanup_cycle_debit":(cycles_after_work-pic.cycle_balance(a)-pic.cycle_balance(b)).to_string(),"entries":entries,"whole_instructions":whole,"transport_consume_cleanup_instructions":whole-queue});
                        println!(
                            "{}",
                            json!({"finished":name,"flavor":flavor,"size":bytes,"items":count,"requests":requests,"whole_instructions":whole,"ticks":ticks})
                        );
                        rows.push(row);
                        let result = json!({"status":"running","manifest":manifest,"manifest_sha256":sha(&manifest_path),"runner_sha256":sha(&std::env::current_exe().unwrap()),"server_sha256":sha(&server),"wall_seconds":started.elapsed().as_secs_f64(),"rows":rows});
                        std::fs::write(&output, serde_json::to_vec_pretty(&result).unwrap())
                            .unwrap();
                    }
                    case += 1;
                }
            }
        }
    }
    let mut result: Value = serde_json::from_slice(&std::fs::read(&output).unwrap()).unwrap();
    result["status"] = json!("passed");
    result["wall_seconds"] = json!(started.elapsed().as_secs_f64());
    std::fs::write(&output, serde_json::to_vec_pretty(&result).unwrap()).unwrap();
}
