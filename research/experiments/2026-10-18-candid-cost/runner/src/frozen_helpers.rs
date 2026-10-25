use app_scenarios_protocol::{self as app, Decision, Inspection, Preview, Rejection};
use candid::{CandidType, Deserialize, Principal, utils::ArgumentEncoder};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, VecDeque},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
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
    let u = |n: candid::Nat| n.0.to_string().parse::<u64>().unwrap();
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
