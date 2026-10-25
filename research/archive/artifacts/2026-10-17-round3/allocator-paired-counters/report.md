# Paired allocator counters: standalone exploratory screen

The candidate combines adjacent allocation-counter backing operations. Against the frozen 022339 control, **210 cases improve, 846 are unchanged, and none regress** in either measured instruction interval. Recorded committed memory is unchanged. This standalone result supports selection; final combined confirmation and qualification are separate.

Coverage is Deque, HashMap, Map, NodeStore and RadixMap, retained and stable, at sizes **100 and 100,000**: 20 complete cohorts and 1,056 cases. Each candidate case has **one trial**, compared with the median of three control trials. Candidate repeatability is unestablished and repetition fields remain null. This selected screen does not establish performance for the omitted families or 10,000-entry size.

| Interval | Improved | Unchanged | Regressed |
|---|---:|---:|---:|
| Body | 210 | 846 | 0 |
| Inner | 210 | 846 | 0 |

Representative absolute measurements cover all five selected families. Values total the named workload, including all bounded calls where shown; negative changes are improvements.

| Family / placement | Size | Operation | Calls | Body control → candidate | Body change | Inner control → candidate | Inner change |
|---|---:|---|---:|---:|---:|---:|---:|
| deque / retained | 100,000 | `populate` | 196 | 542,849,542 → 541,884,108 | -965,434 (-0.178%) | 526,123,404 → 525,157,970 | -965,434 (-0.183%) |
| deque / stable | 100,000 | `populate` | 196 | 551,905,490 → 550,940,056 | -965,434 (-0.175%) | 535,135,840 → 534,170,406 | -965,434 (-0.180%) |
| hash-map / retained | 100,000 | `populate` | 196 | 6,365,218,451 → 6,320,380,676 | -44,837,775 (-0.704%) | 6,348,315,732 → 6,303,477,957 | -44,837,775 (-0.706%) |
| hash-map / stable | 100,000 | `populate` | 196 | 6,505,172,411 → 6,460,334,636 | -44,837,775 (-0.689%) | 6,488,199,098 → 6,443,361,323 | -44,837,775 (-0.691%) |
| map / retained | 100,000 | `populate` | 196 | 6,911,465,968 → 6,908,545,112 | -2,920,856 (-0.042%) | 6,894,408,860 → 6,891,488,004 | -2,920,856 (-0.042%) |
| map / stable | 100,000 | `populate` | 196 | 7,730,473,537 → 7,727,552,681 | -2,920,856 (-0.038%) | 7,713,346,592 → 7,710,425,736 | -2,920,856 (-0.038%) |
| node-store / retained | 100,000 | `populate` | 196 | 5,528,359,884 → 5,524,277,164 | -4,082,720 (-0.074%) | 5,511,535,312 → 5,507,452,592 | -4,082,720 (-0.074%) |
| node-store / stable | 100,000 | `populate` | 196 | 6,565,836,907 → 6,561,754,187 | -4,082,720 (-0.062%) | 6,548,957,717 → 6,544,874,997 | -4,082,720 (-0.062%) |
| radix-map / retained | 100,000 | `populate` | 196 | 13,417,064,300 → 13,359,978,402 | -57,085,898 (-0.425%) | 13,400,300,790 → 13,343,214,892 | -57,085,898 (-0.426%) |
| radix-map / stable | 100,000 | `populate` | 196 | 14,201,636,412 → 14,144,550,514 | -57,085,898 (-0.402%) | 14,184,829,582 → 14,127,743,684 | -57,085,898 (-0.402%) |
| hash-map / retained | 100 | `populate` | 1 | 2,115,342 → 2,081,039 | -34,303 (-1.622%) | 2,029,151 → 1,994,848 | -34,303 (-1.691%) |
| hash-map / stable | 100 | `populate` | 1 | 2,139,462 → 2,105,159 | -34,303 (-1.603%) | 2,052,941 → 2,018,638 | -34,303 (-1.671%) |
| radix-map / retained | 100,000 | `clear_all_bounded` | 98 | 23,168,183,983 → 23,107,766,833 | -60,417,150 (-0.261%) | 23,159,778,142 → 23,099,360,992 | -60,417,150 (-0.261%) |
| radix-map / stable | 100,000 | `clear_all_bounded` | 98 | 24,899,206,059 → 24,838,788,909 | -60,417,150 (-0.243%) | 24,890,766,985 → 24,830,349,835 | -60,417,150 (-0.243%) |
| map / retained | 100,000 | `get_hit_single` | 1 | 433,306 → 433,306 | +0 (+0.000%) | 347,479 → 347,479 | +0 (+0.000%) |
| map / stable | 100,000 | `get_hit_single` | 1 | 206,559 → 206,559 | +0 (+0.000%) | 120,393 → 120,393 | +0 (+0.000%) |

The largest relative body gain is HashMap retained population at size 100 (−1.6216%); the largest absolute gain is Radix100k bounded clearing (−60,417,150 measured instructions in each placement). [All 1,056 instruction rows](comparison/instructions.csv) include unchanged cases and exact operation counts. The [body-or-inner residual CSV](comparison/regressions.csv) is empty apart from its header; no residuals were filtered out.

All [400 population-memory metrics](comparison/population-memory.csv) and [63,360 operation-memory metrics](comparison/operation-memory.csv) are unchanged. No metric is missing, added or removed. Store allocation figures overlap IC Wasm/stable capacities and must not be added to them. Memory records committed before/after and maximum observed message-boundary snapshots, not allocation traffic, an intra-call peak, or dirty-page work.

Body includes scoped access entry/exit; inner excludes them. Both exclude Candid/host-oracle work and are not the complete billed IC call. Read workloads run inside updates with immutable Store access, not actual query execution. These standalone gains cannot be added arithmetically to those of other candidates; their combined behavior requires measurement.

The matched validator checked the frozen runner, protocol, timed fixture, catalog, PocketIC and source/build/archive receipts, complete selected catalogs, actual Wasms and worker cleanup. Production source may now contain another candidate; this report uses the archived build and measurements. Opaque NodeStore IDs may differ across layouts, while each run still passes the unchanged logical oracle.

Evidence: [candidate identity](candidate.json), [source patch](candidate.patch), [104 native passing executions](native.log), [run](run.json), [completed receipt](completed.json), [raw candidate](../../../../bench/results/2026-10-17-030330/merged/api.json.gz), [raw control](../../../../bench/results/2026-10-17-022339/merged/api.json.gz), [matched validation receipt](comparison/summary.json), [independent review](../../../2026-10-17-round3-review.md).

Exact immutable input and output hashes:

| File | SHA-256 |
|---|---|
| [baseline.json](../baseline.json) | `80d2de8e809043d1f5960d4051063d35227a9925d8a4eb7b951661b70d9ea914` |
| [api.json.gz](../../../../bench/results/2026-10-17-022339/merged/api.json.gz) | `5af6edcd490df6e8cfcde890573e8324f98213689f72e5ebfddf1997279fd9d1` |
| [api.json.gz](../../../../bench/results/2026-10-17-030330/merged/api.json.gz) | `0f68e3fc2415027ab02eb9dfe6c6366d0af0e88d2fb5f5b1bb3ab5d0425a6ab3` |
| [candidate.json](candidate.json) | `a2e41e8dd1a38dc1d908ad0b68e2c88aa34cc9780b5c64c6ceb948e5619ddbb8` |
| [summary.json](comparison/summary.json) | `8f8fb23f1d3889e6dd0f3e6f7b687111431362920041a8d210833cf3c402862c` |
| [instructions.csv](comparison/instructions.csv) | `2a62df84b54ae66443dad93fdaa98c8ed14e6f9caec09cac200586315dc12a97` |
| [regressions.csv](comparison/regressions.csv) | `524919e0a250056a0f6b907077ec670356ed5d89ed18b9aaa4ec903e2f0ebc98` |
| [population-memory.csv](comparison/population-memory.csv) | `94d8931c84b2038ed1e956d7715f74091cf6c58ef6e1d1681c251a62b7aaecde` |
| [operation-memory.csv](comparison/operation-memory.csv) | `be526c90324db047a70b98e968ebedf216bd8327439ff3ffb38a3c24a474f970` |
