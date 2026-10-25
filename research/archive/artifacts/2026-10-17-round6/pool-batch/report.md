# Private-pool batch release: standalone exploratory screen

This candidate improves **81 cases**, leaves **2,813 unchanged** and regresses **46**, in both body and inner instructions, against the accepted `045958` control. Full 100,000-entry HashMap/HashSet clearing improves **2.67–2.68% body**, with larger relative gains at smaller sizes. The worst relative residual is retained 100-entry HashMap single removal, **+86 instructions / +0.04502% body / +0.08170% inner**. Root selection remains pending; this is an exploratory standalone result.

The [source patch](source.patch) batches private-slot counter and cursor-revision publication. Individual slot liveness and slab transitions still occur during release, and shared counters/revision are published before the batch returns. Hash structural clearing supplies a bounded 64-address buffer, releasing owned references first and flushing before return. Single-slot release uses the same machinery; its small costs remain visible in the controls below. The change does not defer this work across messages or add a separate transaction layer.

Coverage is the complete 13-family catalog at **100 / 10,000 / 100,000**, both placements: **78 cohorts / 2,940 cases / one candidate trial**, compared with the median of three control trials. Candidate repeatability remains unestablished/null. Timed fixtures, runner, protocol, catalogs and PocketIC inputs are matched.

| Interval | Improved | Unchanged | Regressed |
|---|---:|---:|---:|
| Body | 81 | 2,813 | 46 |
| Inner | 81 | 2,813 | 46 |

Absolute instructions follow. Full clears span **1 / 10 / 98 separate bounded updates** for 100 / 10,000 / 100,000 entries. Clear32 removes 32 entries in one update. These totals are not a single time-sliced update. Negative changes are improvements.

| Collection | Placement | Size | Operation | Calls | Body control → candidate (change) | Inner control → candidate (change) |
|---|---|---:|---|---:|---:|---:|
| hash-map | retained | 100 | `clear_all_bounded` | 1 | 701,673 → 564,602 (-19.5349%) | 615,573 → 478,502 (-22.2672%) |
| hash-map | stable | 100 | `clear_all_bounded` | 1 | 853,007 → 715,892 (-16.0743%) | 766,571 → 629,456 (-17.8868%) |
| hash-map | retained | 10,000 | `clear_all_bounded` | 10 | 129,455,077 → 112,915,506 (-12.7763%) | 128,594,077 → 112,054,506 (-12.8618%) |
| hash-map | stable | 10,000 | `clear_all_bounded` | 10 | 130,199,254 → 113,645,583 (-12.7141%) | 129,335,929 → 112,782,258 (-12.7990%) |
| hash-map | retained | 100,000 | `clear_all_bounded` | 98 | 6,792,984,846 → 6,611,594,980 (-2.6703%) | 6,784,547,046 → 6,603,157,180 (-2.6736%) |
| hash-map | stable | 100,000 | `clear_all_bounded` | 98 | 6,796,050,346 → 6,614,505,729 (-2.6713%) | 6,787,589,717 → 6,606,044,979 (-2.6747%) |
| hash-set | retained | 100 | `clear_all_bounded` | 1 | 689,323 → 552,252 (-19.8849%) | 603,223 → 466,152 (-22.7231%) |
| hash-set | stable | 100 | `clear_all_bounded` | 1 | 840,668 → 703,553 (-16.3102%) | 754,232 → 617,117 (-18.1794%) |
| hash-set | retained | 100,000 | `clear_all_bounded` | 98 | 6,780,589,746 → 6,599,199,880 (-2.6751%) | 6,772,151,946 → 6,590,762,080 (-2.6785%) |
| hash-set | stable | 100,000 | `clear_all_bounded` | 98 | 6,783,656,324 → 6,602,111,707 (-2.6762%) | 6,775,195,695 → 6,593,650,957 (-2.6795%) |
| hash-map | retained | 100,000 | `clear_step32` | 1 | 5,404,516 → 5,348,866 (-1.0297%) | 5,318,416 → 5,262,766 (-1.0464%) |
| hash-map | stable | 100,000 | `clear_step32` | 1 | 5,717,323 → 5,661,617 (-0.9743%) | 5,630,990 → 5,575,284 (-0.9893%) |
| hash-map | retained | 100 | `remove_hit_single` | 1 | 191,042 → 191,128 (+0.0450%) | 105,268 → 105,354 (+0.0817%) |
| hash-map | stable | 100 | `remove_hit_single` | 1 | 354,396 → 354,477 (+0.0229%) | 268,286 → 268,367 (+0.0302%) |
| hash-map | retained | 10,000 | `remove_hit_single` | 1 | 692,602 → 692,772 (+0.0245%) | 606,502 → 606,672 (+0.0280%) |
| hash-map | stable | 10,000 | `remove_hit_single` | 1 | 697,875 → 698,035 (+0.0229%) | 611,542 → 611,702 (+0.0262%) |
| hash-map | retained | 100,000 | `remove_hit_single` | 1 | 676,878 → 676,965 (+0.0129%) | 591,104 → 591,191 (+0.0147%) |
| hash-map | stable | 100,000 | `remove_hit_single` | 1 | 681,147 → 681,229 (+0.0120%) | 595,151 → 595,233 (+0.0138%) |
| hash-map | retained | 100,000 | `get_hit_single` | 1 | 421,353 → 421,353 (+0.0000%) | 336,079 → 336,079 (+0.0000%) |
| hash-map | stable | 100,000 | `get_hit_single` | 1 | 186,388 → 186,388 (+0.0000%) | 100,892 → 100,892 (+0.0000%) |

All **24 Hash clear cases** improve. The other 57 wins are small, at most **0.01341% body**; they do not establish a broad lookup/insertion speedup. Every Map, Set, NodeStore, RTree, Cell, Blob and BloomFilter case is unchanged in both intervals. All 46 residuals occur in HashMap, HashSet, RadixMap, Deque, AppendLog or HistoryRing. The largest absolute loss is retained 10,000-entry HashMap remove/take, **+170 instructions** in both intervals. [Every body-or-inner residual](comparison/regressions.csv) and [all 2,940 instruction rows](comparison/instructions.csv) preserve exact operations, sizes and absolute counts, including the cold single-removal costs.

The separate native diagnostic uses a 4,096-entry HashMap and the **same diagnostic source** on exact round-six baseline `0ad1dd5` and candidate. The baseline already has structural Hash clearing: hash/decode/equality counts are **zero on both sides**. Counters reset after population and cursor capture; they include the write scope and finalization and are captured before exact survivor verification. Values below sum successful logical requests to both backing objects, not just the collection's selected placement.

| Placement | Clear budget | Read requests control → candidate | Read bytes control → candidate | Write requests control → candidate | Write bytes control → candidate |
|---|---:|---:|---:|---:|---:|
| retained | 1 | 14 → 14 | 1,747 → 1,747 | 9 → 9 | 504 → 504 |
| retained | 32 | 209 → 176 | 8,613 → 8,085 | 221 → 155 | 2,848 → 2,056 |
| retained | 1,024 | 7,294 → 5,915 | 389,204 → 367,140 | 4,944 → 2,186 | 52,671 → 19,575 |
| stable | 1 | 13 → 13 | 1,747 → 1,747 | 9 → 9 | 504 → 504 |
| stable | 32 | 208 → 175 | 8,613 → 8,085 | 221 → 155 | 2,848 → 2,056 |
| stable | 1,024 | 7,293 → 5,914 | 389,204 → 367,140 | 4,944 → 2,186 | 52,671 → 19,575 |

At budget32, each placement removes **33 read requests / 528 read bytes and 66 write requests / 792 write bytes**. At budget1, all recorded backing counters are unchanged. All six pairs report zero backing growth. These software interface counts demonstrate less publication work in this fixture; they do not apportion IC instruction savings or measure IC syscalls, physical pages, dirty regions or latency. [Exact baseline execution](../baseline-diagnostics/baseline-execution.json), [baseline log](../baseline-diagnostics/baseline.log), [candidate native log](native.log), [candidate receipt](candidate.json) and [identical diagnostic source](../../../experiments/2026-10-17-round5/hash-clear/diagnostic/hash_clear_diagnostic.rs) preserve the scope.

All **177,696 available operation-memory rows** and **1,584 available population-memory rows** are unchanged. Another 324 operation rows and six population rows preserve unavailable BloomFilter cardinality rather than zero. No metric was added or removed. [Operation memory](comparison/operation-memory.csv) and [population memory](comparison/population-memory.csv) include IC capacities and Store counters. Overlapping allocation views must not be summed; before/after and maximum-observed message-boundary snapshots do not measure allocation traffic, transient peaks or dirty pages.

Body includes scoped access entry/finalization; inner excludes them. Both exclude Candid and host verification, and neither is a complete billed IC call. Read workloads execute inside updates with immutable Store access, not actual queries. RTree paged loops stay within one update with an in-memory cursor. Standalone gains are not additive with other candidates.

This report uses the already-published comparison without rerunning it or the benchmarks. The strict receipt binds **416 archived source inputs**, 26 actual Wasms, compiler closure, 78 shard receipts and cleanup; the source guard closed after execution. [Native validation](native.log) records **119 passing executions**, including three private-pool batch tests and the one Hash diagnostic execution, plus a successful locality-tool check. Final combined three-trial and IC qualification remain separate.

Evidence: [candidate identity](candidate.json), [completed receipt](completed.json), [tests patch](tests.patch), [raw candidate](../../../../bench/results/2026-10-17-053710/merged/api.json.gz), [raw control](../../../../bench/results/2026-10-17-045958/merged/api.json.gz), [matched receipt](comparison/summary.json), [repetition fields](comparison/repetition.csv), [independent review](../../../2026-10-17-round6-review.md).

Exact immutable input and output hashes:

| File | SHA-256 |
|---|---|
| [baseline.json](../baseline.json) | `7058daefe3730893e638d62afee9e21b19a3f0ae3604f5a4f8a33cd7e33a4fa9` |
| [api.json.gz](../../../../bench/results/2026-10-17-045958/merged/api.json.gz) | `36c5737601b58cb4a3c3b773723c9018d09c69ef7205d0a5d95581f77ee4568e` |
| [api.json.gz](../../../../bench/results/2026-10-17-053710/merged/api.json.gz) | `a332184f872bed905aac97c36cb295e1c3e7dfa6dfa94b3efd7329f385eea362` |
| [candidate.json](candidate.json) | `e7b13c1ea87e53fc1e7228c3072466c499c31baa24211e80ee09d3f058ed8c2a` |
| [completed.json](completed.json) | `672c12363fb9d320ce4c5062bf990ad1c211d76f5583bfe2d5c494eaa5617419` |
| [summary.json](comparison/summary.json) | `6b474bf7db1b71fe3b084700594a1b8fdca5fe0d77e75ee966b7b23331ac313e` |
| [instructions.csv](comparison/instructions.csv) | `beae650f4856d1d91f52382e5c5bee703b8aff1b07f76c6b24a3ff7321b00055` |
| [regressions.csv](comparison/regressions.csv) | `20f67959d9ef8b36ce5e61ed420e139e9d88e1bfbd910c9334a9d0879c0d817b` |
| [population-memory.csv](comparison/population-memory.csv) | `b2e76a1320091b486b4a456bf9719496309045d5c1d904e644180bdd7338fb7a` |
| [operation-memory.csv](comparison/operation-memory.csv) | `d0800c1a4f3953973361725b504c52d844a57fcf04885a5a7541f5cd97a62b33` |
| [baseline-execution.json](../baseline-diagnostics/baseline-execution.json) | `0b4d89fbeabcb76886b5f06fb0845c4da128635cef519bb4c16007facd57df39` |
| [baseline.log](../baseline-diagnostics/baseline.log) | `d33bf6216d0201f409021b92ea1698aca747eacbd6c67a2e470897c14764a065` |
| [native.log](native.log) | `ebf51dbfff360661e15e96d7435b0a8fb488646fa55a19a09f479ecc4d41c3b1` |
| [hash_clear_diagnostic.rs](../../../experiments/2026-10-17-round5/hash-clear/diagnostic/hash_clear_diagnostic.rs) | `0b59817da49e2489abb3015935668df0e01db543505a0ae2de1a55cab2b2c99e` |
