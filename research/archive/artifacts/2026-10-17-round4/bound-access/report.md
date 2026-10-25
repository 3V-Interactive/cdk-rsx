# Bound access: standalone exploratory screen

This candidate materially reduces several **warmed single-lookup update workloads**, but gains vary sharply by placement and batch size. At 100,000 entries, stable single-hit body instructions improve 41.21% for Map, 45.27% for HashMap and 31.68% for Deque; RadixMap improves 1.04%. Stable Map population instead regresses **2.54%**, and small RadixMap scans regress up to **4.68% body / 5.81% inner**. Selection remains pending separate cold, single-field, dynamic-binding and actual-query controls.

Coverage is the complete selected catalogs for Map, NodeStore, RadixMap, HashMap, Deque, RTree, Cell and BloomFilter at sizes **100 and 100,000**, in both placements: 32 cohorts and 1,252 cases. Each candidate case has **one trial**, compared with the median of three accepted `032600` control trials. Candidate repeatability is unestablished and its repetition fields remain null. This is an exploratory selected screen, not final combined qualification.

| Interval | Improved | Unchanged | Regressed |
|---|---:|---:|---:|
| Body | 1,026 | 0 | 226 |
| Inner | 1,026 | 127 | 99 |

Representative absolute instructions follow. `get_hit_batch32` measures 32 lookups within one call; population totals span 196 calls. Negative changes are improvements.

| Collection | Placement | Size | Operation | Calls | Body control → candidate (change) | Inner control → candidate (change) |
|---|---|---:|---|---:|---:|---:|
| map | retained | 100,000 | `get_hit_single` | 1 | 431,719 → 428,429 (-0.762%) | 346,445 → 343,507 (-0.848%) |
| map | stable | 100,000 | `get_hit_single` | 1 | 205,018 → 120,536 (-41.207%) | 119,405 → 35,264 (-70.467%) |
| hash-map | retained | 100,000 | `get_hit_single` | 1 | 421,353 → 418,174 (-0.754%) | 336,079 → 333,252 (-0.841%) |
| hash-map | stable | 100,000 | `get_hit_single` | 1 | 186,388 → 102,013 (-45.268%) | 100,892 → 16,869 (-83.280%) |
| deque | retained | 100,000 | `get_hit_single` | 1 | 257,966 → 255,790 (-0.844%) | 173,076 → 170,868 (-1.276%) |
| deque | stable | 100,000 | `get_hit_single` | 1 | 258,663 → 176,713 (-31.682%) | 173,437 → 91,455 (-47.269%) |
| radix-map | retained | 100,000 | `get_hit_single` | 1 | 339,257 → 337,043 (-0.653%) | 254,367 → 252,121 (-0.883%) |
| radix-map | stable | 100,000 | `get_hit_single` | 1 | 188,473 → 186,519 (-1.037%) | 103,233 → 101,247 (-1.924%) |
| map | stable | 100,000 | `get_hit_batch32` | 1 | 1,624,236 → 1,608,778 (-0.952%) | 1,538,746 → 1,523,506 (-0.990%) |
| hash-map | stable | 100,000 | `get_hit_batch32` | 1 | 907,697 → 894,032 (-1.505%) | 822,222 → 808,774 (-1.636%) |
| deque | stable | 100,000 | `get_hit_batch32` | 1 | 912,042 → 909,106 (-0.322%) | 826,816 → 823,953 (-0.346%) |
| radix-map | stable | 100,000 | `get_hit_batch32` | 1 | 3,034,698 → 3,031,833 (-0.094%) | 2,949,576 → 2,946,561 (-0.102%) |
| map | retained | 100,000 | `populate` | 196 | 6,908,786,401 → 6,882,220,734 (-0.385%) | 6,891,729,293 → 6,865,227,783 (-0.385%) |
| map | stable | 100,000 | `populate` | 196 | 7,727,793,970 → 7,924,268,357 (+2.542%) | 7,710,667,025 → 7,907,255,026 (+2.550%) |
| radix-map | retained | 100 | `keys_full` | 1 | 433,410 → 453,690 (+4.679%) | 348,520 → 368,768 (+5.810%) |
| radix-map | stable | 100 | `keys_full` | 1 | 455,914 → 474,987 (+4.183%) | 370,674 → 389,715 (+5.137%) |
| node-store | retained | 100,000 | `get-single` | 1 | 422,620 → 422,652 (+0.008%) | 337,133 → 337,133 (+0.000%) |
| node-store | stable | 100,000 | `get-single` | 1 | 196,293 → 196,325 (+0.016%) | 110,440 → 110,440 (+0.000%) |

The 32-lookup totals improve much less than the stable single-hit cases: 0.95% Map, 1.51% HashMap, 0.32% Deque and 0.09% RadixMap in body instructions. Retained single-hit improvements in these four collections are below 1%. The stable Map population regression adds **196,474,387 body instructions** across 196 calls. All 124 NodeStore rows add exactly **32 body instructions per call**, with inner instructions unchanged. [All 230 body-or-inner residuals](comparison/regressions.csv) preserve every regression, including four inner-only rows; [all 1,252 instruction rows](comparison/instructions.csv) preserve absolute values, operations, sizes, placements and call counts.

All observed committed memory metrics are unchanged: **75,984 operation-memory rows** and **656 population-memory rows**. Another 216 operation rows and four population rows have unavailable BloomFilter cardinality; these remain unavailable, not zero. No metric was added or removed. [Operation memory](comparison/operation-memory.csv) and [population memory](comparison/population-memory.csv) include IC capacities and Store counters. These before/after and maximum-observed message-boundary snapshots do not measure transient cache allocations, allocation traffic, transient peaks or dirty pages. Store allocation figures overlap IC capacities and must not be summed.

**The large lookup gains are warmed-update measurements.** Population updates can leave heap binding caches warm for subsequent measured calls. The read workloads use immutable Store access inside updates; they are not actual queries. This screen therefore does not establish cold query, cold single-field or dynamically rebound module performance. Separate actual-query controls are pending and cannot be inferred from these numbers.

Body includes scoped access entry/finalization; inner excludes them. Both exclude Candid and host verification, and neither is a complete billed IC call. RTree full paged loops stay within one update with an in-memory cursor, not client pagination across messages. Different collections retain their own fixtures; these figures support matched before/after comparisons, not cross-collection speed ratios.

This report uses the already-published strict comparison; no comparison or benchmark was rerun to generate it. Its receipt binds the unchanged runner, protocol, timed fixture, catalog and runtime to actual Wasms, source/compiler archives and worker cleanup. The source guard closed before the candidate was removed from the working tree. [Native tests](native.log) record 158 passing executions; these do not replace final combined IC qualification.

Evidence: [candidate identity](candidate.json), [source patch](source.patch), [test patch](tests.patch), [completed receipt](completed.json), [raw candidate](../../../../bench/results/2026-10-17-035213/merged/api.json.gz), [raw control](../../../../bench/results/2026-10-17-032600/merged/api.json.gz), [matched receipt](comparison/summary.json), [repetition fields](comparison/repetition.csv), [independent review](../../../2026-10-17-round4-review.md).

Exact immutable input and output hashes:

| File | SHA-256 |
|---|---|
| [baseline.json](../baseline.json) | `edb1c491a08aaf47713bf2c3d61eac156cf0819e2da84806c289e57f3f47a359` |
| [api.json.gz](../../../../bench/results/2026-10-17-032600/merged/api.json.gz) | `6c3724528a6262fc1c2b573757bb3890197f02170b8ddafe08c229568fdcf55c` |
| [api.json.gz](../../../../bench/results/2026-10-17-035213/merged/api.json.gz) | `df4f8b0d85b54e508913266d6a196dde33991165f57e8cac033a477ee9fa5a1c` |
| [candidate.json](candidate.json) | `735dcb16437a12db53602744997f25a3cd306ae0e5d4ac900472199927cec056` |
| [summary.json](comparison/summary.json) | `8a90132d2c415bfe1a2d9ea1a047729b88487681d967e43de5ac66368ef31869` |
| [instructions.csv](comparison/instructions.csv) | `6665d3894c9eac99e285229b279e76b734b441feccc2e0948d3cd687ed6a9b38` |
| [regressions.csv](comparison/regressions.csv) | `1ba1f06ea38928e0c87702e20d7d1542b6a27e7b3d103bc3707e4d2a6d33a254` |
| [population-memory.csv](comparison/population-memory.csv) | `5650f2b8de8e2d2856a11e8c415c83988fd7407bc4b379c8f5841aa16b6bb7fa` |
| [operation-memory.csv](comparison/operation-memory.csv) | `3e512d06d48ba80bdb29cecbe5a903b6c1dd2778afe78d604bde54b8e3ff7699` |
| [native.log](native.log) | `0b6aa3943383a6a781d0363e3c7002f4424b470590f62a82db1f3ff6d0e2f1b8` |
