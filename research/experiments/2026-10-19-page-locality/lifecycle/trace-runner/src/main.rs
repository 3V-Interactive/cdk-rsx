//! Typed PocketIC business endpoints; no generic request transport or timing prewarm.
use app_scenarios_protocol::{self as app, Decision, Inspection, Preview, Rejection};
use candid::{CandidType, Deserialize, Principal, utils::ArgumentEncoder};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[derive(Clone, Deserialize)]
struct Control {
    name: String,
    wasm: String,
    original: String,
    receipt: String,
    target: String,
    memory64: bool,
    persistent: bool,
}
fn query<R: CandidType + for<'de> Deserialize<'de>, A: ArgumentEncoder>(
    pic: &PocketIc,
    cid: Principal,
    method: &str,
    args: A,
) -> R {
    candid::decode_one(
        &pic.query_call(
            cid,
            Principal::anonymous(),
            method,
            candid::encode_args(args).unwrap(),
        )
        .unwrap_or_else(|e| panic!("{method}: {e:?}")),
    )
    .unwrap()
}
fn update<R: CandidType + for<'de> Deserialize<'de>, A: ArgumentEncoder>(
    pic: &PocketIc,
    cid: Principal,
    method: &str,
    args: A,
) -> R {
    candid::decode_one(
        &pic.update_call(
            cid,
            Principal::anonymous(),
            method,
            candid::encode_args(args).unwrap(),
        )
        .unwrap_or_else(|e| panic!("{method}: {e:?}")),
    )
    .unwrap()
}
fn totals(pic: &PocketIc, cid: Principal) -> [u64; 6] {
    let bytes = pic
        .query_call(
            cid,
            Principal::anonymous(),
            "benchmark_instruction_totals",
            candid::encode_args(()).unwrap(),
        )
        .unwrap();
    let (a, b, c, d, e, f): (u64, u64, u64, u64, u64, u64) = candid::decode_args(&bytes).unwrap();
    [a, b, c, d, e, f]
}
fn memory(pic: &PocketIc, cid: Principal) -> Value {
    let s = pic.canister_status(cid, None).unwrap();
    let u = |n: upstream_candid::Nat| n.0.to_string().parse::<u64>().unwrap();
    json!({"main_bytes":u(s.memory_metrics.wasm_memory_size),"stable_bytes":u(s.memory_metrics.stable_memory_size),"configured_wasm_memory_limit_bytes":u(s.settings.wasm_memory_limit)})
}
#[derive(Clone, Debug, Serialize)]
enum Action {
    Transfer {
        from: u64,
        to: u64,
        amount: u64,
        id: u64,
    },
    Checkout {
        buyer: u64,
        skus: Vec<u64>,
        id: u64,
    },
    Preview {
        buyer: u64,
        skus: Vec<u64>,
        id: u64,
    },
}
fn execute(pic: &PocketIc, cid: Principal, a: &Action) -> Value {
    match a {
        Action::Transfer {
            from,
            to,
            amount,
            id,
        } => json!(update::<Decision, _>(
            pic,
            cid,
            "transfer",
            (*from, *to, *amount, *id)
        )),
        Action::Checkout { buyer, skus, id } => json!(update::<Decision, _>(
            pic,
            cid,
            "checkout",
            (*buyer, skus.clone(), *id)
        )),
        Action::Preview { buyer, skus, id } => json!(update::<Preview, _>(
            pic,
            cid,
            "preview",
            (*buyer, skus.clone(), *id)
        )),
    }
}
#[derive(Clone)]
struct Model {
    balances: BTreeMap<u64, u64>,
    stock: BTreeMap<u64, u64>,
    receipts: BTreeMap<u64, u64>,
}
impl Model {
    fn new(n: u64) -> Self {
        Self {
            balances: (0..n).map(|i| (2 * i, app::balance(2 * i))).collect(),
            stock: (0..n).map(|i| (2 * i, app::stock(2 * i))).collect(),
            receipts: (0..app::receipt_count(n))
                .map(|i| (2 * i, app::receipt(2 * i)))
                .collect(),
        }
    }
    // Independent state oracle; it does not call the canisters' shared business functions.
    fn apply(&mut self, a: &Action) -> Value {
        match a {
            Action::Transfer {
                from,
                to,
                amount,
                id,
            } => {
                let decision = if let Some(&saved) = self.receipts.get(id) {
                    Decision::Duplicate(saved)
                } else if from == to || *amount == 0 {
                    Decision::Rejected(Rejection::InvalidRequest)
                } else if !self.balances.contains_key(from) || !self.balances.contains_key(to) {
                    Decision::Rejected(Rejection::MissingAccount)
                } else if self.balances[from] < *amount {
                    Decision::Rejected(Rejection::InsufficientBalance)
                } else if let Some(to_after) = self.balances[to].checked_add(*amount) {
                    let from_after = self.balances[from] - amount;
                    let saved = from_after ^ to_after.rotate_left(17) ^ amount.rotate_left(37) ^ id;
                    self.balances.insert(*from, from_after);
                    self.balances.insert(*to, to_after);
                    self.receipts.insert(*id, saved);
                    Decision::Applied(saved)
                } else {
                    Decision::Rejected(Rejection::Overflow)
                };
                json!(decision)
            }
            Action::Checkout { buyer, skus, id } => {
                let decision = if let Some(&saved) = self.receipts.get(id) {
                    Decision::Duplicate(saved)
                } else if skus.is_empty()
                    || skus.len() > 8
                    || skus.iter().enumerate().any(|(i, k)| skus[..i].contains(k))
                {
                    Decision::Rejected(Rejection::InvalidRequest)
                } else if !self.balances.contains_key(buyer) {
                    Decision::Rejected(Rejection::MissingAccount)
                } else if skus.iter().any(|k| !self.stock.contains_key(k)) {
                    Decision::Rejected(Rejection::MissingStock)
                } else if skus.iter().any(|k| self.stock[k] == 0) {
                    Decision::Rejected(Rejection::OutOfStock)
                } else {
                    let price: u64 = skus.iter().map(|k| 10 + k % 90).sum();
                    if self.balances[buyer] < price {
                        Decision::Rejected(Rejection::InsufficientBalance)
                    } else {
                        let balance = self.balances[buyer] - price;
                        let saved = balance ^ price.rotate_left(17) ^ id;
                        self.balances.insert(*buyer, balance);
                        for key in skus {
                            *self.stock.get_mut(key).unwrap() -= 1;
                        }
                        self.receipts.insert(*id, saved);
                        Decision::Applied(saved)
                    }
                };
                json!(decision)
            }
            Action::Preview { buyer, skus, id } => json!(Preview {
                balance: self.balances.get(buyer).copied(),
                stock: skus.iter().map(|k| self.stock.get(k).copied()).collect(),
                price: skus.iter().map(|k| 10 + k % 90).sum(),
                receipt: self.receipts.get(id).copied()
            }),
        }
    }
    fn inspect(&self, accounts: &[u64], skus: &[u64], receipts: &[u64]) -> Inspection {
        Inspection {
            balances: accounts
                .iter()
                .map(|k| self.balances.get(k).copied())
                .collect(),
            stock: skus.iter().map(|k| self.stock.get(k).copied()).collect(),
            receipts: receipts
                .iter()
                .map(|k| self.receipts.get(k).copied())
                .collect(),
            counts: [
                self.balances.len() as u64,
                self.stock.len() as u64,
                self.receipts.len() as u64,
            ],
        }
    }
}
fn inspect(
    pic: &PocketIc,
    cid: Principal,
    keys: &[u64],
    receipt_ids: &[u64],
    model: &Model,
) -> Inspection {
    let got: Inspection = query(
        pic,
        cid,
        "inspect",
        (keys.to_vec(), keys.to_vec(), receipt_ids.to_vec()),
    );
    assert_eq!(got, model.inspect(keys, keys, receipt_ids));
    got
}
fn populate(pic: &PocketIc, cid: Principal, n: u64) -> Value {
    let begin = pic.cycle_balance(cid);
    let start = std::time::Instant::now();
    let mut calls = 0;
    for (method, size) in [
        ("seed_accounts", n),
        ("seed_inventory", n),
        ("seed_receipts", app::receipt_count(n)),
    ] {
        for keys in app::population(size).chunks(1024) {
            update::<(), _>(pic, cid, method, (keys.to_vec(),));
            calls += 1;
        }
    }
    // Verify every populated entry before creating any measurement snapshot.
    for start in (0..n).step_by(1024) {
        let keys: Vec<_> = (start..(start + 1024).min(n)).map(|i| 2 * i).collect();
        let receipts: Vec<_> = (start..(start + 1024).min(app::receipt_count(n)))
            .map(|i| 2 * i)
            .collect();
        let got: Inspection = query(
            pic,
            cid,
            "inspect",
            (keys.clone(), keys.clone(), receipts.clone()),
        );
        assert_eq!(
            got.balances,
            keys.iter()
                .map(|k| Some(app::balance(*k)))
                .collect::<Vec<_>>()
        );
        assert_eq!(
            got.stock,
            keys.iter()
                .map(|k| Some(app::stock(*k)))
                .collect::<Vec<_>>()
        );
        assert_eq!(
            got.receipts,
            receipts
                .iter()
                .map(|k| Some(app::receipt(*k)))
                .collect::<Vec<_>>()
        );
        assert_eq!(got.counts, [n, n, app::receipt_count(n)]);
    }
    json!({"calls":calls,"observed_cycle_debit":(begin-pic.cycle_balance(cid)).to_string(),"wall_seconds":start.elapsed().as_secs_f64(),"all_populated_records_verified":true})
}
fn cases(n: u64) -> Vec<(&'static str, Vec<Action>, Vec<Action>)> {
    let transfer = Action::Transfer {
        from: 0,
        to: 2 * (n - 1),
        amount: 37,
        id: 2 * n + 101,
    };
    let checkout = Action::Checkout {
        buyer: n,
        skus: vec![0, n, 2 * (n - 1)],
        id: 2 * n + 103,
    };
    let preview = Action::Preview {
        buyer: n,
        skus: vec![0, n, 2 * (n - 1)],
        id: 2 * n + 105,
    };
    let mut cases = vec![
        ("transfer-success", vec![], vec![transfer.clone()]),
        (
            "transfer-duplicate",
            vec![transfer.clone()],
            vec![transfer.clone()],
        ),
        (
            "transfer-rejected",
            vec![],
            vec![Action::Transfer {
                from: 0,
                to: 2 * (n - 1),
                amount: u64::MAX,
                id: 2 * n + 107,
            }],
        ),
        ("checkout-success", vec![], vec![checkout.clone()]),
        (
            "checkout-duplicate",
            vec![checkout.clone()],
            vec![checkout.clone()],
        ),
        (
            "checkout-rejected",
            vec![],
            vec![Action::Checkout {
                buyer: n,
                skus: vec![0, n, 2 * n + 999],
                id: 2 * n + 109,
            }],
        ),
        ("preview-available", vec![], vec![preview.clone()]),
        (
            "preview-missing",
            vec![],
            vec![Action::Preview {
                buyer: n,
                skus: vec![0, n, 2 * n + 999],
                id: 2 * n + 111,
            }],
        ),
        ("mixed-sequence", vec![], vec![transfer, checkout, preview]),
    ];
    // Independent from population order; 32 distinct ranks per business trace.
    let mut ranks: Vec<_> = (0..n).collect();
    let mut state = 0x9e3779b97f4a7c15u64;
    for i in (1..ranks.len()).rev() {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ranks.swap(i, (state % (i as u64 + 1)) as usize);
    }
    let key = |i: usize| 2 * ranks[i % ranks.len()];
    cases.push((
        "transfer-distributed32",
        vec![],
        (0..32)
            .map(|i| Action::Transfer {
                from: key(i),
                to: key(i + 32),
                amount: 1 + (i as u64 % 17),
                id: 2 * n + 1001 + 2 * i as u64,
            })
            .collect(),
    ));
    cases.push((
        "checkout-distributed32",
        vec![],
        (0..32)
            .map(|i| Action::Checkout {
                buyer: key(i + 64),
                skus: vec![key(i), key(i + 33), key(i + 66)],
                id: 2 * n + 2001 + 2 * i as u64,
            })
            .collect(),
    ));
    cases.push((
        "preview-distributed32",
        vec![],
        (0..32)
            .map(|i| Action::Preview {
                buyer: key(i + 13),
                skus: vec![
                    key(i),
                    key(i + 33),
                    if i % 8 == 0 { 2 * n + 999 } else { key(i + 66) },
                ],
                id: 2 * n + 3001 + 2 * i as u64,
            })
            .collect(),
    ));
    cases
}
fn inspection_keys(n: u64, setup: &[Action], actions: &[Action]) -> (Vec<u64>, Vec<u64>) {
    let mut keys = vec![0, 2, 4, 6, 2 * (n - 1), 2 * n + 999];
    let mut receipts = vec![0, 2];
    for action in setup.iter().chain(actions) {
        match action {
            Action::Transfer { from, to, id, .. } => {
                keys.extend([*from, *to]);
                receipts.push(*id);
            }
            Action::Checkout { buyer, skus, id } | Action::Preview { buyer, skus, id } => {
                keys.push(*buyer);
                keys.extend(skus);
                receipts.push(*id);
            }
        }
    }
    keys.sort_unstable();
    keys.dedup();
    receipts.sort_unstable();
    receipts.dedup();
    (keys, receipts)
}
// The official client still owns all canister operations. These host-only
// extension endpoints are not exposed by pocket-ic16's Rust API.
fn host_trace(pic: &PocketIc, cid: Principal, method: &str, output: &Path) -> Value {
    let body = serde_json::to_string(&pocket_ic::common::rest::RawCanisterId {
        canister_id: cid.as_slice().to_vec(),
    })
    .unwrap();
    let url = pic
        .get_server_url()
        .join(&format!("instances/{}/{}", pic.instance_id(), method))
        .unwrap();
    let response = std::process::Command::new("curl")
        .args([
            "--silent",
            "--show-error",
            "--fail-with-body",
            "--max-time",
            "30",
            "--header",
            "Content-Type: application/json",
            "--data-binary",
            &body,
            "--write-out",
            "\n%{http_code}",
            url.as_str(),
        ])
        .output()
        .unwrap();
    std::fs::write(output, &response.stdout).unwrap();
    assert!(
        response.status.success(),
        "host trace failed: {}",
        String::from_utf8_lossy(&response.stderr)
    );
    let raw = String::from_utf8(response.stdout).unwrap();
    let (json, status) = raw.rsplit_once('\n').unwrap();
    assert_eq!(
        status, "200",
        "host trace must complete synchronously: {raw}"
    );
    if json.trim().is_empty() {
        Value::Null
    } else {
        serde_json::from_str(json).unwrap()
    }
}
fn range_count(value: &Value) -> u64 {
    let mut last = 0;
    let mut total = 0;
    for row in value.as_array().unwrap() {
        let a = row[0].as_u64().unwrap();
        let b = row[1].as_u64().unwrap();
        assert!(b > a && a >= last);
        last = b;
        total += b - a;
    }
    total
}
fn run(server: &Path, archive: &Path, out: &Path, control: &Control) -> Value {
    let n = 100_000;
    let wasm = std::fs::read(&control.wasm).unwrap();
    let receipt: Value = serde_json::from_slice(&std::fs::read(&control.receipt).unwrap()).unwrap();
    assert_eq!(control.target, "wasm64-unknown-unknown");
    assert!(control.memory64 && control.persistent);
    assert_eq!(
        receipt["input_sha256"],
        format!(
            "{:x}",
            Sha256::digest(std::fs::read(&control.original).unwrap())
        )
    );
    assert_eq!(
        receipt["output_sha256"],
        format!("{:x}", Sha256::digest(&wasm))
    );
    let old: Value = serde_json::from_slice(
        &std::fs::read(archive.join(format!("{}-{n}.json", control.name))).unwrap(),
    )
    .unwrap();
    let pic = PocketIcBuilder::new()
        .with_application_subnet()
        .with_server_binary(server.to_owned())
        .build();
    assert!(!pic.auto_progress_enabled());
    let cid = pic.create_canister();
    pic.add_cycles(cid, 1_000_000_000_000_000);
    pic.install_canister(cid, wasm.clone(), candid::encode_args(()).unwrap(), None);
    assert_eq!(
        pic.canister_status(cid, None).unwrap().module_hash,
        Some(Sha256::digest(&wasm).to_vec())
    );
    let population = populate(&pic, cid, n);
    let populated = memory(&pic, cid);
    assert_eq!(populated, old["memory"]);
    pic.stop_canister(cid, None).unwrap();
    let snapshot = pic.take_canister_snapshot(cid, None, None).unwrap();
    let mut result = Vec::new();
    for (name, setup, actions) in cases(n).into_iter().filter(|(name, _, _)| {
        *name == "preview-available"
            || (control.name == "rsx-stable" && *name == "transfer-success")
    }) {
        assert!(setup.is_empty());
        assert_eq!(actions.len(), 1);
        let historical = old["samples"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["case"] == name)
            .unwrap();
        let (keys, receipts) = inspection_keys(n, &setup, &actions);
        let mut off: Option<Value> = None;
        for tracing in [false, true] {
            pic.load_canister_snapshot(cid, None, snapshot.id.clone())
                .unwrap();
            pic.start_canister(cid, None).unwrap();
            let mut model = Model::new(n);
            let before = inspect(&pic, cid, &keys, &receipts, &model);
            let mem_before = memory(&pic, cid);
            let obs_before = totals(&pic, cid);
            update::<(), _>(&pic, cid, "benchmark_warmup", ());
            let cycles_before = pic.cycle_balance(cid);
            let stem = format!(
                "{}-{name}-{}",
                control.name,
                if tracing { "on" } else { "off" }
            );
            let trace_before = if tracing {
                let before = host_trace(
                    &pic,
                    cid,
                    "read/get_memory_access_trace",
                    &out.join(format!("{stem}-before.http")),
                );
                host_trace(
                    &pic,
                    cid,
                    "update/start_memory_access_tracing",
                    &out.join(format!("{stem}-start.http")),
                );
                before
            } else {
                Value::Null
            };
            let outcomes: Vec<_> = actions
                .iter()
                .map(|a| {
                    let got = execute(&pic, cid, a);
                    assert_eq!(got, model.apply(a));
                    got
                })
                .collect();
            let cycles = cycles_before - pic.cycle_balance(cid);
            let trace = if tracing {
                host_trace(
                    &pic,
                    cid,
                    "update/stop_memory_access_tracing",
                    &out.join(format!("{stem}-stop.http")),
                );
                let t = host_trace(
                    &pic,
                    cid,
                    "read/get_memory_access_trace",
                    &out.join(format!("{stem}-trace.http")),
                );
                assert_eq!(t["wasm_page_size"], 65_536);
                let previous = trace_before["executions"]
                    .as_array()
                    .unwrap()
                    .last()
                    .map(|r| r["sequence_number"].as_u64().unwrap());
                let selected: Vec<_> = t["executions"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|r| previous.is_none_or(|p| r["sequence_number"].as_u64().unwrap() > p))
                    .cloned()
                    .collect();
                assert_eq!(selected.len(), 1);
                let row = &selected[0];
                assert_eq!(row["api_type"], "update");
                assert_eq!(row["outcome"], "reply");
                assert_eq!(
                    row["page_access_instructions"].as_u64().unwrap(),
                    80_000
                        * (range_count(&row["accessed_pages"]) + range_count(&row["dirty_pages"]))
                );
                json!({"before":trace_before,"after":t,"selected":selected})
            } else {
                Value::Null
            };
            let obs_after = totals(&pic, cid);
            assert_eq!(obs_after[1] - obs_before[1], 1);
            assert_eq!(obs_after[4] - obs_before[4], 1);
            let whole = obs_after[0] - obs_before[0];
            let after = inspect(&pic, cid, &keys, &receipts, &model);
            let mem_after = memory(&pic, cid);
            assert_eq!(whole, historical["whole_instructions"].as_u64().unwrap());
            assert_eq!(
                cycles,
                historical["total_cycles"]
                    .as_str()
                    .unwrap()
                    .parse::<u128>()
                    .unwrap()
            );
            assert_eq!(json!(outcomes), historical["outcomes"]);
            assert_eq!(json!(before), historical["inspection_before"]);
            assert_eq!(json!(after), historical["inspection_after"]);
            let row = json!({"case":name,"tracing":tracing,"actions":actions,"outcomes":outcomes,"whole_instructions":whole,"cycles":cycles.to_string(),"inspection_before":before,"inspection_after":after,"memory_before":mem_before,"memory_after":mem_after});
            if let Some(previous) = &off {
                for field in [
                    "whole_instructions",
                    "cycles",
                    "outcomes",
                    "inspection_before",
                    "inspection_after",
                    "memory_before",
                    "memory_after",
                ] {
                    assert_eq!(previous[field], row[field]);
                }
            } else {
                off = Some(row.clone());
            }
            result.push(json!({"sample":row,"native_trace":trace}));
            pic.stop_canister(cid, None).unwrap();
        }
    }
    pic.delete_canister_snapshot(cid, None, snapshot.id)
        .unwrap();
    json!({"control":control.name,"size":n,"wasm_sha256":format!("{:x}",Sha256::digest(&wasm)),"population":population,"memory":populated,"samples":result})
}
fn main() {
    let args: Vec<_> = std::env::args_os().collect();
    assert_eq!(args.len(), 4, "ARCHIVE OUTPUT SERVER");
    let archive = PathBuf::from(&args[1]);
    let out = PathBuf::from(&args[2]);
    let server = PathBuf::from(&args[3]);
    std::fs::create_dir_all(&out).unwrap();
    let controls: Vec<Control> =
        serde_json::from_slice(&std::fs::read(archive.join("controls.json")).unwrap()).unwrap();
    let mut results = Vec::new();
    for c in controls
        .iter()
        .filter(|c| c.name == "rsx-stable" || c.name == "rsx-retained")
    {
        let row = run(&server, &archive, &out, c);
        std::fs::write(
            out.join(format!("{}.json", c.name)),
            serde_json::to_vec_pretty(&row).unwrap(),
        )
        .unwrap();
        results.push(row);
    }
    std::fs::write(out.join("results.json"),serde_json::to_vec_pretty(&json!({"status":"passed","scope":"Exact archived Wasms and matching historical single-call outcomes, state, memory, wrapper instructions and cycles; native host trace on/off identity.","cohorts":results})).unwrap()).unwrap();
}
