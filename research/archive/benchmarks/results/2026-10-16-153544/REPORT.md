# IC map comparison — 2026-10-16-153544 UTC

3 fresh-canister trials per Rust implementation and size; medians below. Raw observations: [rust.json](rust.json); all summaries: [summary.csv](summary.csv).

Rust workloads run on PocketIC 16 with the same pinned Rust compiler and release/SIMD settings. cdk-rsx uses wasm64; upstream ic-cdk 0.20.3 + ic-stable-structures 0.7.2 uses its actual wasm32 IC stable backend. The archived mo:fast cohort uses PocketIC 10 and method-local maps. These are measured storage stacks with different guarantees, not an isolated language or B-tree algorithm ranking.

## Construction: instructions per inserted entry

Build means inserting the complete shuffled population into an initialized empty persistent map. Rust totals sum update bodies across 1,024-key messages; RSX startup-bound services share one write scope per message (up to 1,024 keys); 64-key chunks only group loop measurements. Earlier reports used separate 64-key scopes, so changes do not isolate binding overhead. Map initialization/install, input generation/Candid decode and replies are outside this total. Motoko’s archived build includes creating its empty local map and inserts in one timed closure.

| Entries | RSX retained body / loop | RSX stable body / loop | Upstream raw body / loop | Upstream managed body / loop | mo:fast archived loop |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 100 | 88,509.0 / 87,438.6 | 95,207.9 / 94,137.6 | 25,736.3 / 25,729.6 | 32,641.7 / 32,635.0 | — |
| 1,000 | 119,957.9 / 119,846.3 | 118,162.1 / 118,050.5 | 32,114.2 / 32,110.4 | 41,150.7 / 41,147.0 | 4,530.9 |
| 10,000 | 149,005.5 / 148,893.3 | 145,736.9 / 145,624.7 | 38,217.8 / 38,214.1 | 48,916.4 / 48,912.8 | 5,135.3 |
| 100,000 | 187,806.6 / 187,696.4 | 183,483.0 / 183,372.8 | 47,790.8 / 47,787.1 | 60,041.6 / 60,037.9 | 5,770.1 |

## Point operations: instructions per operation

Each batch uses 32 probes against a restored copy of the same populated map. Body includes Store reopening and write-scope finalization; loop isolates the map calls plus the probe loop, but still includes allocation and reference-accounting work inside those calls. Lookups are update entrypoints for all Rust stacks, matching the archive’s execution mode. A separate single-lookup sample is included in CSV to show amortization.

| Entries | Operation | RSX retained body / loop | RSX stable body / loop | Upstream raw body / loop | Upstream managed body / loop | mo:fast archived loop |
| ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 100 | lookup-hit | 24,399.7 / 21,230.3 | 27,059.1 / 23,889.7 | 13,408.4 / 13,394.6 | 16,784.8 / 16,771 | — |
| 100 | lookup-miss | 20,382.7 / 17,237.5 | 22,628.9 / 19,483.7 | 13,070.7 / 13,056.9 | 16,405.7 / 16,391.9 | — |
| 100 | insert-new | 105,412.9 / 102,047.9 | 107,269.4 / 103,904.5 | 36,474.2 / 36,460.7 | 45,392.7 / 45,379.2 | — |
| 100 | replace | 91,660.0 / 88,273.8 | 95,821.4 / 92,435.2 | 30,345.8 / 30,332.3 | 37,593.4 / 37,580 | — |
| 100 | delete-present | 154,611.5 / 151,246.6 | 157,724.2 / 154,359.2 | 32,450.3 / 32,436.8 | 40,406.1 / 40,392.7 | — |
| 1,000 | lookup-hit | 42,586.9 / 39,414.7 | 44,485.7 / 41,313.5 | 18,480.9 / 18,467.1 | 22,658.0 / 22,644.2 | 2,144.3 |
| 1,000 | lookup-miss | 33,030.5 / 29,903 | 35,165.8 / 32,038.2 | 18,889.1 / 18,875.3 | 23,463.1 / 23,449.3 | — |
| 1,000 | insert-new | 138,479.9 / 135,125.1 | 141,168.2 / 137,813.3 | 44,764.4 / 44,750.9 | 55,665.2 / 55,651.7 | 4,297.3 |
| 1,000 | replace | 126,081.7 / 122,687.8 | 129,453.1 / 126,059.2 | 34,166.5 / 34,153.1 | 41,963.2 / 41,949.8 | — |
| 1,000 | delete-present | 228,208.5 / 224,803.7 | 230,526.6 / 227,121.8 | 45,293.4 / 45,280.0 | 56,225.2 / 56,211.8 | 3,218.3 |
| 10,000 | lookup-hit | 78,921.8 / 75,697.4 | 79,789.2 / 76,564.8 | 34,187.1 / 34,173.3 | 39,166.5 / 39,152.7 | 2,091.5 |
| 10,000 | lookup-miss | 45,885.3 / 42,744.7 | 47,988.6 / 44,848.0 | 30,168.1 / 30,154.3 | 35,767.1 / 35,753.3 | — |
| 10,000 | insert-new | 190,925 / 187,557.0 | 193,820.4 / 190,452.4 | 68,395.6 / 68,382.2 | 80,211.5 / 80,198.0 | 4,743.4 |
| 10,000 | replace | 212,249.9 / 208,804.1 | 214,977.8 / 211,532 | 67,296.9 / 67,283.4 | 75,815.0 / 75,801.6 | — |
| 10,000 | delete-present | 329,455.9 / 326,010.2 | 331,102.8 / 327,657 | 95,529.8 / 95,516.3 | 111,609.4 / 111,595.9 | 3,192.8 |
| 100,000 | lookup-hit | 207,319.7 / 204,044.1 | 204,761.3 / 201,485.7 | 133,747.8 / 133,734.1 | 140,130.8 / 140,117.0 | 2,648.0 |
| 100,000 | lookup-miss | 70,545.0 / 67,404.5 | 70,005.5 / 66,864.9 | 49,095.3 / 49,081.5 | 56,351.3 / 56,337.5 | — |
| 100,000 | insert-new | 241,849.9 / 238,481.9 | 245,056.0 / 241,687.9 | 88,870.3 / 88,856.8 | 101,929.3 / 101,915.9 | 5,689.9 |
| 100,000 | replace | 412,864.1 / 409,367.5 | 411,782.8 / 408,286.1 | 214,719.6 / 214,706.2 | 224,697.6 / 224,684.2 | — |
| 100,000 | delete-present | 596,013.8 / 592,516.6 | 594,148.4 / 590,651.2 | 308,074.1 / 308,060.7 | 325,769.7 / 325,756.2 | 4,429.9 |

## Single present lookup: instructions for one call

One probe per canister call makes the fixed scoped-access cost visible. These are body / loop deltas; decode and reply remain excluded.

| Entries | RSX retained | RSX stable | Upstream raw | Upstream managed |
| ---: | ---: | ---: | ---: | ---: |
| 100 | 139,776 / 38,932 | 217,159 / 116,315 | 87,942 / 87,501 | 89,926 / 89,485 |
| 1,000 | 229,858 / 129,568 | 306,165 / 205,875 | 99,316 / 98,875 | 104,433 / 103,992 |
| 10,000 | 309,057 / 207,820 | 385,364 / 284,127 | 346,180 / 345,739 | 353,297 / 352,856 |
| 100,000 | 808,900 / 707,663 | 884,106 / 782,869 | 339,486 / 339,045 | 344,445 / 344,004 |

## Committed memory after construction

Bytes below are management-canister Wasm/stable capacities, not live heap allocation. Δ subtracts the initialized-empty canister. The RSX Wasm prefix reserves 16 MiB for runtime/statics/transient allocation; upstream MemoryManager reserves default 8-MiB buckets. Absolute capacity and baseline are both relevant. The logical payload is 16 bytes per entry, excluding every tree/allocator/header overhead.

| Entries | Implementation | Empty Wasm + stable | Loaded Wasm + stable | Δ total | Δ bytes/entry | RSX allocated block bytes |
| ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 100 | rsx-retained | 17,891,328 + 65,536 | 17,891,328 + 65,536 | 0 | 0 | 27,904 |
| 100 | rsx-stable | 17,891,328 + 65,536 | 17,891,328 + 1,114,112 | 1,048,576 | 10,485.8 | 27,904 |
| 100 | upstream-raw | 1,179,648 + 65,536 | 1,179,648 + 65,536 | 0 | 0 | unavailable |
| 100 | upstream-managed | 1,245,184 + 8,454,144 | 1,245,184 + 8,454,144 | 0 | 0 | unavailable |
| 1,000 | rsx-retained | 17,891,328 + 65,536 | 17,891,328 + 65,536 | 0 | 0 | 90,624 |
| 1,000 | rsx-stable | 17,891,328 + 65,536 | 17,891,328 + 1,114,112 | 1,048,576 | 1,048.6 | 90,624 |
| 1,000 | upstream-raw | 1,179,648 + 65,536 | 1,179,648 + 65,536 | 0 | 0 | unavailable |
| 1,000 | upstream-managed | 1,245,184 + 8,454,144 | 1,245,184 + 8,454,144 | 0 | 0 | unavailable |
| 10,000 | rsx-retained | 17,891,328 + 65,536 | 17,891,328 + 65,536 | 0 | 0 | 720,384 |
| 10,000 | rsx-stable | 17,891,328 + 65,536 | 17,891,328 + 1,114,112 | 1,048,576 | 104.9 | 720,384 |
| 10,000 | upstream-raw | 1,179,648 + 65,536 | 1,179,648 + 458,752 | 393,216 | 39.3 | unavailable |
| 10,000 | upstream-managed | 1,245,184 + 8,454,144 | 1,245,184 + 8,454,144 | 0 | 0 | unavailable |
| 100,000 | rsx-retained | 17,891,328 + 65,536 | 24,248,320 + 65,536 | 6,356,992 | 63.6 | 6,889,984 |
| 100,000 | rsx-stable | 17,891,328 + 65,536 | 17,891,328 + 7,471,104 | 7,405,568 | 74.1 | 6,889,984 |
| 100,000 | upstream-raw | 1,179,648 + 65,536 | 1,179,648 + 3,997,696 | 3,932,160 | 39.3 | unavailable |
| 100,000 | upstream-managed | 1,245,184 + 8,454,144 | 1,245,184 + 8,454,144 | 0 | 0 | unavailable |

RSX allocated block bytes include headers and allocator rounding; group-reserved bytes overlap them and are not added. Additional allocator counters and post-mutation capacities are retained in raw JSON. A zero capacity delta for a small managed map means it fits inside already reserved buckets; it does not mean the map consumes no memory.

## Archived Motoko allocation measurements

These are allocation/heap-statistic deltas from the archived timed build, not persistent-memory capacities. Do not compare this column as if it were the Rust capacity or RSX allocated-block column.

| Entries | Total allocated bytes during build | Heap-size delta | Max-live-statistic delta |
| ---: | ---: | ---: | ---: |
| 1,000 | 198,520 | 198,520 | 0 |
| 10,000 | 1,978,424 | 1,978,424 | 0 |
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
