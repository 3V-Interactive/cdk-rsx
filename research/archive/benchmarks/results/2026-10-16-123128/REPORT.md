# IC map comparison — 2026-10-16-123128 UTC

## Store optimization stage versus the earlier run

The Map algorithm and workload are unchanged. This stage removes the undo journal and adds scoped metadata caching and narrow revision writes; the improvement cannot be attributed to journal removal alone. Both runs use the same PocketIC and compiler configuration. Values below are median body instructions per operation at 100,000 entries.

| Operation | Retained before → after | Retained speedup | Stable before → after | Stable speedup |
| --- | ---: | ---: | ---: | ---: |
| build | 265,341.5 → 212,272.4 | 1.25× | 247,304.5 → 206,469.5 | 1.20× |
| lookup-hit | 217,799.1 → 217,790.8 | 1.00× | 214,450.8 → 214,442.4 | 1.00× |
| insert-new | 347,735.2 → 278,626.6 | 1.25× | 334,527.6 → 280,447.4 | 1.19× |
| replace | 502,472.8 → 446,044.5 | 1.13× | 487,591.0 → 443,937.2 | 1.10× |
| delete-present | 864,798.3 → 664,191.8 | 1.30× | 832,551.5 → 661,294.4 | 1.26× |

All 336 observations passed value/length verification. These results are an intermediate Store optimization stage; they do not demonstrate mo:fast parity. The exact source snapshots for both runs are archived beside their raw results.

3 fresh-canister trials per Rust implementation and size; medians below. Raw observations: [rust.json](rust.json); all summaries: [summary.csv](summary.csv).

Rust workloads run on PocketIC 16 with the same pinned Rust compiler and release/SIMD settings. cdk-rsx uses wasm64; upstream ic-cdk 0.20.3 + ic-stable-structures 0.7.2 uses its actual wasm32 IC stable backend. The archived mo:fast cohort uses PocketIC 10 and method-local maps. These are measured storage stacks with different guarantees, not an isolated language or B-tree algorithm ranking.

## Construction: instructions per inserted entry

Build means inserting the complete shuffled population into an initialized empty persistent map. Rust totals sum update bodies across 1,024-key messages; RSX uses write scopes of at most 64 keys. Map initialization/install, input generation/Candid decode and replies are outside this total. Motoko’s archived build includes creating its empty local map and inserts in one timed closure.

| Entries | RSX retained body / loop | RSX stable body / loop | Upstream raw body / loop | Upstream managed body / loop | mo:fast archived loop |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 100 | 106,996.6 / 105,065.8 | 112,350.6 / 110,419.8 | 25,736.3 / 25,729.6 | 32,641.7 / 32,635.0 | — |
| 1,000 | 137,320.8 / 136,717.2 | 133,880.7 / 133,277.2 | 32,114.2 / 32,110.4 | 41,150.7 / 41,147.0 | 4,530.9 |
| 10,000 | 172,802.2 / 172,189.0 | 167,999.2 / 167,385.9 | 38,217.8 / 38,214.1 | 48,916.4 / 48,912.8 | 5,135.3 |
| 100,000 | 212,272.4 / 211,657.6 | 206,469.5 / 205,854.7 | 47,790.8 / 47,787.1 | 60,041.6 / 60,037.9 | 5,770.1 |

## Point operations: instructions per operation

Each batch uses 32 probes against a restored copy of the same populated map. Body includes Store reopening and write-scope finalization; loop isolates the map calls plus the probe loop, but still includes allocation and reference-accounting work inside those calls. Lookups are update entrypoints for all Rust stacks, matching the archive’s execution mode. A separate single-lookup sample is included in CSV to show amortization.

| Entries | Operation | RSX retained body / loop | RSX stable body / loop | Upstream raw body / loop | Upstream managed body / loop | mo:fast archived loop |
| ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 100 | lookup-hit | 32,127.4 / 27,077.4 | 34,021.8 / 28,971.8 | 13,408.4 / 13,394.6 | 16,784.8 / 16,771 | — |
| 100 | lookup-miss | 27,190.8 / 22,162.9 | 29,436.9 / 24,409.1 | 13,070.7 / 13,056.9 | 16,405.7 / 16,391.9 | — |
| 100 | insert-new | 134,288.5 / 129,071.1 | 134,728.4 / 129,511 | 36,474.2 / 36,460.7 | 45,392.7 / 45,379.2 | — |
| 100 | replace | 116,304.5 / 111,068.9 | 119,439.9 / 114,204.3 | 30,345.8 / 30,332.3 | 37,593.4 / 37,580 | — |
| 100 | delete-present | 187,554.4 / 182,339.7 | 189,637.7 / 184,423.0 | 32,450.3 / 32,436.8 | 40,406.1 / 40,392.7 | — |
| 1,000 | lookup-hit | 52,325.8 / 47,300.8 | 53,434.8 / 48,409.9 | 18,480.9 / 18,467.1 | 22,658.0 / 22,644.2 | 2,144.3 |
| 1,000 | lookup-miss | 42,496 / 37,514.8 | 44,631.2 / 39,650.1 | 18,889.1 / 18,875.3 | 23,463.1 / 23,449.3 | — |
| 1,000 | insert-new | 169,460.9 / 164,273.9 | 170,678.3 / 165,491.3 | 44,764.4 / 44,750.9 | 55,665.2 / 55,651.7 | 4,297.3 |
| 1,000 | replace | 154,033.3 / 148,808.7 | 156,353.8 / 151,129.2 | 34,166.5 / 34,153.1 | 41,963.2 / 41,949.8 | — |
| 1,000 | delete-present | 275,311.4 / 270,075.2 | 276,598.3 / 271,362.0 | 45,293.4 / 45,280.0 | 56,225.2 / 56,211.8 | 3,218.3 |
| 10,000 | lookup-hit | 87,582.3 / 82,501.6 | 87,818.8 / 82,726.8 | 34,187.1 / 34,173.3 | 39,166.5 / 39,152.7 | 2,091.5 |
| 10,000 | lookup-miss | 55,191.9 / 50,192.3 | 57,295.2 / 52,295.6 | 30,168.1 / 30,154.3 | 35,767.1 / 35,753.3 | — |
| 10,000 | insert-new | 225,428.8 / 220,233.7 | 226,771.4 / 221,576.3 | 68,395.6 / 68,382.2 | 80,211.5 / 80,198.0 | 4,743.4 |
| 10,000 | replace | 247,796.1 / 242,515.3 | 250,033.8 / 244,741.5 | 67,296.9 / 67,283.4 | 75,815.0 / 75,801.6 | — |
| 10,000 | delete-present | 387,380.2 / 382,097.1 | 386,108.4 / 380,814.3 | 95,529.8 / 95,516.3 | 111,609.4 / 111,595.9 | 3,192.8 |
| 100,000 | lookup-hit | 217,790.8 / 212,659.3 | 214,442.4 / 209,310.9 | 133,747.8 / 133,734.1 | 140,130.8 / 140,117.0 | 2,648.0 |
| 100,000 | lookup-miss | 81,486.5 / 76,487.1 | 80,947.0 / 75,947.5 | 49,095.3 / 49,081.5 | 56,351.3 / 56,337.5 | — |
| 100,000 | insert-new | 278,626.6 / 273,425.7 | 280,447.4 / 275,246.5 | 88,870.3 / 88,856.8 | 101,929.3 / 101,915.9 | 5,689.9 |
| 100,000 | replace | 446,044.5 / 440,715.9 | 443,937.2 / 438,608.5 | 214,719.6 / 214,706.2 | 224,697.6 / 224,684.2 | — |
| 100,000 | delete-present | 664,191.8 / 658,863.1 | 661,294.4 / 655,965.8 | 308,074.1 / 308,060.7 | 325,769.7 / 325,756.2 | 4,429.9 |

## Single present lookup: instructions for one call

One probe per canister call makes the fixed scoped-access cost visible. These are body / loop deltas; decode and reply remain excluded.

| Entries | RSX retained | RSX stable | Upstream raw | Upstream managed |
| ---: | ---: | ---: | ---: | ---: |
| 100 | 205,771 / 45,218 | 282,389 / 121,836 | 87,942 / 87,501 | 89,926 / 89,485 |
| 1,000 | 296,049 / 136,915 | 371,566 / 212,432 | 99,316 / 98,875 | 104,433 / 103,992 |
| 10,000 | 377,318 / 215,883 | 452,835 / 291,400 | 346,180 / 345,739 | 353,297 / 352,856 |
| 100,000 | 878,480 / 717,045 | 952,896 / 791,461 | 339,486 / 339,045 | 344,445 / 344,004 |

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
