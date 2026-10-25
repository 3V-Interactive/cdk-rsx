# IC map comparison — 2026-10-16-153123 UTC

1 fresh-canister trials per Rust implementation and size; medians below. Raw observations: [rust.json](rust.json); all summaries: [summary.csv](summary.csv).

Rust workloads run on PocketIC 16 with the same pinned Rust compiler and release/SIMD settings. cdk-rsx uses wasm64; upstream ic-cdk 0.20.3 + ic-stable-structures 0.7.2 uses its actual wasm32 IC stable backend. The archived mo:fast cohort uses PocketIC 10 and method-local maps. These are measured storage stacks with different guarantees, not an isolated language or B-tree algorithm ranking.

## Construction: instructions per inserted entry

Build means inserting the complete shuffled population into an initialized empty persistent map. Rust totals sum update bodies across 1,024-key messages; RSX startup-bound services share one write scope per message (up to 1,024 keys); 64-key chunks only group loop measurements. Earlier reports used separate 64-key scopes, so changes do not isolate binding overhead. Map initialization/install, input generation/Candid decode and replies are outside this total. Motoko’s archived build includes creating its empty local map and inserts in one timed closure.

| Entries | RSX retained body / loop | RSX stable body / loop | Upstream raw body / loop | Upstream managed body / loop | mo:fast archived loop |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 100,000 | 195,302.9 / 195,192.7 | 190,975.0 / 190,864.8 | 47,790.8 / 47,787.1 | 60,041.6 / 60,037.9 | 5,770.1 |

## Point operations: instructions per operation

Each batch uses 32 probes against a restored copy of the same populated map. Body includes Store reopening and write-scope finalization; loop isolates the map calls plus the probe loop, but still includes allocation and reference-accounting work inside those calls. Lookups are update entrypoints for all Rust stacks, matching the archive’s execution mode. A separate single-lookup sample is included in CSV to show amortization.

| Entries | Operation | RSX retained body / loop | RSX stable body / loop | Upstream raw body / loop | Upstream managed body / loop | mo:fast archived loop |
| ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 100,000 | lookup-hit | 207,319.7 / 204,044.1 | 204,761.3 / 201,485.7 | 133,747.8 / 133,734.1 | 140,130.8 / 140,117.0 | 2,648.0 |
| 100,000 | lookup-miss | 70,545.0 / 67,404.5 | 70,005.5 / 66,864.9 | 49,095.3 / 49,081.5 | 56,351.3 / 56,337.5 | — |
| 100,000 | insert-new | 249,178.7 / 245,810.7 | 252,380.5 / 249,012.5 | 88,870.3 / 88,856.8 | 101,929.3 / 101,915.9 | 5,689.9 |
| 100,000 | replace | 419,809.1 / 416,312.5 | 418,723.8 / 415,227.1 | 214,719.6 / 214,706.2 | 224,697.6 / 224,684.2 | — |
| 100,000 | delete-present | 612,258.8 / 608,761.6 | 610,383.4 / 606,886.2 | 308,074.1 / 308,060.7 | 325,769.7 / 325,756.2 | 4,429.9 |

## Single present lookup: instructions for one call

One probe per canister call makes the fixed scoped-access cost visible. These are body / loop deltas; decode and reply remain excluded.

| Entries | RSX retained | RSX stable | Upstream raw | Upstream managed |
| ---: | ---: | ---: | ---: | ---: |
| 100,000 | 808,900 / 707,663 | 884,106 / 782,869 | 339,486 / 339,045 | 344,445 / 344,004 |

## Committed memory after construction

Bytes below are management-canister Wasm/stable capacities, not live heap allocation. Δ subtracts the initialized-empty canister. The RSX Wasm prefix reserves 16 MiB for runtime/statics/transient allocation; upstream MemoryManager reserves default 8-MiB buckets. Absolute capacity and baseline are both relevant. The logical payload is 16 bytes per entry, excluding every tree/allocator/header overhead.

| Entries | Implementation | Empty Wasm + stable | Loaded Wasm + stable | Δ total | Δ bytes/entry | RSX allocated block bytes |
| ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 100,000 | rsx-retained | 17,891,328 + 65,536 | 24,248,320 + 65,536 | 6,356,992 | 63.6 | 6,889,984 |
| 100,000 | rsx-stable | 17,891,328 + 65,536 | 17,891,328 + 7,471,104 | 7,405,568 | 74.1 | 6,889,984 |
| 100,000 | upstream-raw | 1,179,648 + 65,536 | 1,179,648 + 3,997,696 | 3,932,160 | 39.3 | unavailable |
| 100,000 | upstream-managed | 1,245,184 + 8,454,144 | 1,245,184 + 8,454,144 | 0 | 0 | unavailable |

RSX allocated block bytes include headers and allocator rounding; group-reserved bytes overlap them and are not added. Additional allocator counters and post-mutation capacities are retained in raw JSON. A zero capacity delta for a small managed map means it fits inside already reserved buckets; it does not mean the map consumes no memory.

## Archived Motoko allocation measurements

These are allocation/heap-statistic deltas from the archived timed build, not persistent-memory capacities. Do not compare this column as if it were the Rust capacity or RSX allocated-block column.

| Entries | Total allocated bytes during build | Heap-size delta | Max-live-statistic delta |
| ---: | ---: | ---: | ---: |
| 100,000 | 19,771,912 | 19,771,912 | 0 |

## Reproduction and interpretation

- Run `bash bench/run.sh` from the repository root. The runner verifies source and artifact hashes before publishing a complete result.
- Keys cross the unsigned 64-bit midpoint and follow the exact archived Fisher–Yates trace. Values are their ordinal: Rust `u64`, Motoko `Nat` (all tested values fit `u64`).
- Archive: comparator-dispatch candidate; compiler banner 2.0.0-13-gfc7612098, actual source commit 92b1bdecbc7bc67fd51ad226f8d147d15494fc09. Verified selected-data SHA-256: `897fc3995c5dd3608e35e1e7a6c96ec3a1a38d6a261de052f3538c8347a2bd8b`.
- Three archive trials agree exactly. Rust min/max are preserved in CSV rather than assuming deterministic medians.
- Instructions exclude decode, reply and final IC accounting; they are not total billed instructions or latency. Stable-memory syscall charges are part of the measured counter.
- Input generation, full build verification, snapshots and memory/stat queries are untimed. Full contents are checked after construction; each point result and expected final map length are checked.
- No warmup is run. Snapshot restoration does not promise cold host pages. Snapshots preserve each implementation’s own post-build state, including any cache already stored in that state.
- mo:fast data were imported, not rerun here. Its point setup and measurement happen in one message on a local map. Its counter interval includes three RTS-stat reads before the closure. The Rust runs preserve application storage costs and use counter 0; the archive uses synchronous counter 1.
- This deterministic trace measures reproducibility, not diverse random populations. Variable-size values, nested modules, ranges and upgrades are outside this suite.
- Replacement uses each public API: upstream returns the old value; RSX put discards it. Costs include different storage guarantees.
- Missing archived sizes/operations are marked unavailable; no interpolation. No new claim about live heap, transient peak, dirty pages, or cycles is made.
- See [methodology](../../README.md), [import provenance](../../reference/mo-fast/import.json), and [upstream source](../../../../cdk-rs-bench/README.md).
