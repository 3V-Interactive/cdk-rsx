# IC map comparison — 2026-10-16-173913 UTC

3 fresh-canister trials per Rust implementation and size; medians below. Raw observations: [rust.json](typed-rooted-map.json); all summaries: [summary.csv](summary.csv).

Rust workloads run on PocketIC 16 with the same pinned Rust compiler and release/SIMD settings. cdk-rsx uses wasm64; upstream ic-cdk 0.20.3 + ic-stable-structures 0.7.2 uses its actual wasm32 IC stable backend. The archived mo:fast cohort uses PocketIC 10 and method-local maps. These are measured storage stacks with different guarantees, not an isolated language or B-tree algorithm ranking.

## Construction: instructions per inserted entry

Build means inserting the complete shuffled population into an initialized empty persistent map. Rust totals sum update bodies across 1,024-key messages; RSX startup-bound services share one write scope per message (up to 1,024 keys); 64-key chunks only group loop measurements. Earlier reports used separate 64-key scopes, so changes do not isolate binding overhead. Map initialization/install, input generation/Candid decode and replies are outside this total. Motoko’s archived build includes creating its empty local map and inserts in one timed closure.

| Entries | RSX retained body / loop | RSX stable body / loop | Upstream raw body / loop | Upstream managed body / loop | mo:fast archived loop |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 100 | 76,179.1 / 75,210.5 | 84,011.4 / 83,034.4 | 25,736.3 / 25,729.6 | 32,641.7 / 32,635.0 | — |
| 1,000 | 102,877.7 / 102,770.7 | 104,709.4 / 104,603.4 | 32,114.2 / 32,110.4 | 41,150.7 / 41,147.0 | 4,530.9 |
| 10,000 | 128,475.8 / 128,367.9 | 130,367.9 / 130,259.4 | 38,217.8 / 38,214.1 | 48,916.4 / 48,912.8 | 5,135.3 |
| 100,000 | 160,769.0 / 160,662.7 | 163,543.2 / 163,436.5 | 47,790.8 / 47,787.1 | 60,041.6 / 60,037.9 | 5,770.1 |

## Point operations: instructions per operation

Each batch uses 32 probes against a restored copy of the same populated map. Body includes Store reopening, root-access checks and write-scope finalization; services themselves bind at startup. Loop isolates the map calls plus the probe loop, but still includes allocation and reference-accounting work inside those calls. Lookups are update entrypoints for all Rust stacks, matching the archive’s execution mode. A separate single-lookup sample is included in CSV to show amortization.

| Entries | Operation | RSX retained body / loop | RSX stable body / loop | Upstream raw body / loop | Upstream managed body / loop | mo:fast archived loop |
| ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 100 | lookup-hit | 15,902.6 / 12,993.8 | 21,365.4 / 18,433.8 | 13,408.4 / 13,394.6 | 16,784.8 / 16,771 | — |
| 100 | lookup-miss | 13,163.3 / 10,254.5 | 17,886.9 / 14,955.2 | 13,070.7 / 13,056.9 | 16,405.7 / 16,391.9 | — |
| 100 | insert-new | 87,853.8 / 84,833.8 | 91,519.8 / 88,478.8 | 36,474.2 / 36,460.7 | 45,392.7 / 45,379.2 | — |
| 100 | replace | 77,750.2 / 74,730.2 | 82,823.2 / 79,782.2 | 30,345.8 / 30,332.3 | 37,593.4 / 37,580 | — |
| 100 | delete-present | 126,760.4 / 123,740.3 | 133,476.2 / 130,435.2 | 32,450.3 / 32,436.8 | 40,406.1 / 40,392.7 | — |
| 1,000 | lookup-hit | 26,660.8 / 23,715.2 | 33,043.6 / 30,075.5 | 18,480.9 / 18,467.1 | 22,658.0 / 22,644.2 | 2,144.3 |
| 1,000 | lookup-miss | 22,059.0 / 19,150.3 | 27,776.6 / 24,845.4 | 18,889.1 / 18,875.3 | 23,463.1 / 23,449.3 | — |
| 1,000 | insert-new | 115,529.3 / 112,501.6 | 121,484 / 118,435.0 | 44,764.4 / 44,750.9 | 55,665.2 / 55,651.7 | 4,297.3 |
| 1,000 | replace | 105,028.3 / 101,968.7 | 111,319.4 / 108,234.5 | 34,166.5 / 34,153.1 | 41,963.2 / 41,949.8 | — |
| 1,000 | delete-present | 188,743.4 / 185,670.3 | 197,732 / 194,633.8 | 45,293.4 / 45,280.0 | 56,225.2 / 56,211.8 | 3,218.3 |
| 10,000 | lookup-hit | 59,342.7 / 56,345.8 | 65,305.2 / 62,306 | 34,187.1 / 34,173.3 | 39,166.5 / 39,152.7 | 2,091.5 |
| 10,000 | lookup-miss | 34,509.2 / 31,600.5 | 40,224.3 / 37,293.1 | 30,168.1 / 30,154.3 | 35,767.1 / 35,753.3 | — |
| 10,000 | insert-new | 158,172.2 / 155,123.0 | 166,394.0 / 163,322.3 | 68,395.6 / 68,382.2 | 80,211.5 / 80,198.0 | 4,743.4 |
| 10,000 | replace | 178,388.9 / 175,272 | 185,898.3 / 182,778.5 | 67,296.9 / 67,283.4 | 75,815.0 / 75,801.6 | — |
| 10,000 | delete-present | 269,147.0 / 266,030.0 | 279,979.2 / 276,855.2 | 95,529.8 / 95,516.3 | 111,609.4 / 111,595.9 | 3,192.8 |
| 100,000 | lookup-hit | 176,887.3 / 173,853.0 | 184,019.1 / 180,973.8 | 133,747.8 / 133,734.1 | 140,130.8 / 140,117.0 | 2,648.0 |
| 100,000 | lookup-miss | 54,511 / 51,590.9 | 51,156.7 / 48,225.5 | 49,095.3 / 49,081.5 | 56,351.3 / 56,337.5 | — |
| 100,000 | insert-new | 206,057.8 / 202,994.2 | 206,149.6 / 203,077.9 | 88,870.3 / 88,856.8 | 101,929.3 / 101,915.9 | 5,689.9 |
| 100,000 | replace | 364,573.7 / 361,406.7 | 372,897.8 / 369,720.2 | 214,719.6 / 214,706.2 | 224,697.6 / 224,684.2 | — |
| 100,000 | delete-present | 517,586.5 / 514,419.9 | 528,346.4 / 525,168.8 | 308,074.1 / 308,060.7 | 325,769.7 / 325,756.2 | 4,429.9 |

## Single present lookup: instructions for one call

One probe per canister call makes the fixed scoped-access cost visible. These are body / loop deltas; decode and reply remain excluded.

| Entries | RSX retained | RSX stable | Upstream raw | Upstream managed |
| ---: | ---: | ---: | ---: | ---: |
| 100 | 115,463 / 22,381 | 200,103 / 106,414 | 87,942 / 87,501 | 89,926 / 89,485 |
| 1,000 | 199,089 / 106,000 | 284,894 / 191,082 | 99,316 / 98,875 | 104,433 / 103,992 |
| 10,000 | 276,016 / 182,928 | 361,731 / 267,950 | 346,180 / 345,739 | 353,297 / 352,856 |
| 100,000 | 770,996 / 677,555 | 616,746 / 522,965 | 339,486 / 339,045 | 344,445 / 344,004 |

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
- See [methodology](../README.md), [import provenance](../reference/mo-fast/import.json), and [upstream source](../../../cdk-rs-bench/README.md).
