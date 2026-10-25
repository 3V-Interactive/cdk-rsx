# Typed application scenarios

```sh
bash bench/app-scenarios/run.sh
```

This compares actual typed application endpoints across RSX retained, RSX
stable, ordinary RSX heap and upstream IC stable structures. The primary metric
is **complete generated-endpoint metered instructions**, including argument
decoding, business validation, collection work, reply encoding and runtime
cleanup. A benchmark-only observer samples after the original synchronous
wrapper returns; it adds a small overhead/prepaid block tail. Scheduler-only
round overhead is outside that counter. Cycles are recorded separately.

The endpoints use the same business rules and logical value shapes. RSX uses
bounded unframed native Wire: requests encode the argument tuple and replies
encode the direct return value. The external control keeps its frozen Candid
protocol and separate DTO crate; native runners select the protocol explicitly.
The reference crate’s existing explicit source path stays byte-identical at
`protocol/src/lib.rs`; the RSX crate selects `protocol/src/wire.rs` in Cargo.
RSX builds generate and validate `.wire.json` interfaces. Existing source-pinned
results describe their original artifacts and are not qualification of this port.

| Endpoint | Work |
|---|---|
| `transfer(from, to, amount, transaction_id)` | Read a receipt and two balances; validate; update both balances and save a receipt. |
| `checkout(buyer, skus, order_id)` | Read a receipt, balance and bounded cart inventory; validate; update stock and balance and save a receipt. |
| `preview(buyer, skus, order_id)` | Read balance, inventory and receipt, then return a typed response. Measured as an update for matching IC accounting. |

Success, duplicate and rejected transfer/checkout paths are separate cases;
preview includes present and missing records. A mixed trace calls transfer,
checkout and preview as **three separate updates**, with no observer or state
query between them. Three additional traces run 32 distinct transfers, checkouts
and previews with one fixed rank-permutation seed independent of population order, different customer
pairs/SKU combinations and unique receipt IDs. The primary distributed averages
include all 32 endpoint calls. Repeating each trace three times checks
reproducibility; it does not create 96 independent inputs. Receipt identifiers share one global operation namespace.
This is a storage/runtime benchmark fixture, not a complete payment service.

Each size `N` has `N` account balances, `N` inventory records and
`max(10, N/10)` existing receipts. Thus the 100,000-size cohort has **210,000
records across three maps**. Population uses earlier committed batches of at
most 1,024 records with exact contents verified before timing. Each scenario
restores the matched populated state and runs one separate no-op before its
measured sequence. All replies and relevant post-state are checked against
expected outcomes; duplicates and rejections must preserve state.

RSX canisters use wasm64; the independent upstream control uses wasm32.
Build manifests, the runner and reporter validate actual Wasm memory types and
retain them in the raw results. These different targets are part of the measured
storage stacks, not a target-selection option in RSX.

Defaults are sizes 100, 10,000 and 100,000, three trials and four workers.
`BENCH_SIZES`, `BENCH_TRIALS` and `BENCH_JOBS` select a focused run.
`APP_SCENARIOS_ARCHIVE`, `CARGO_TARGET_DIR`, `POCKET_IC_BIN` and a short
repository-local `TMPDIR` select output, cache and server locations. The command
builds fresh original and instrumented Wasms, checks source/artifact identities,
runs the typed PocketIC client and writes `bench-*-app-scenarios.md` plus raw
evidence. The reporter checks observer call-count/sum deltas and frozen inputs.

RSX uses wasm64; upstream uses wasm32. Compare the direct instruction counts
without converting cycle prices. Wasm/stable capacities and allocator placement
are separate from live payload size. Plain heap has no upgrade-persistence
guarantee, and this suite does not measure upgrades. Follow the
[measurement guide](../../../../../docs/benchmarks.md); raw transport probes and admitted-loop
microbenchmarks do not replace these normal typed endpoints.
