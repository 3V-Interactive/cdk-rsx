# Radix parent-link updates: standalone exploratory screen

At 100,000 entries, this candidate reduces new-key put from **749,203 → 642,939 retained** and **838,717 → 650,334 stable body instructions**: **14.18% / 22.46%**. Single removal improves **14.57% / 4.51%**. Point reads are unchanged, and existing-value put adds **368 / 366 instructions**. Across the full selected catalog, **36 cases improve, 222 are unchanged and 48 regress** in both intervals. Root selection remains pending; the small-size costs below prevent a blanket mutation-speedup claim.

The [candidate patch](candidate.patch) captures the parent child-slot address during traversal. When a descendant keeps the same link, it skips rewriting that parent. When the link changes, it writes the captured eight-byte slot; removal still loads a parent when its child list must change. These are private structural links, with normal ownership handling preserved. The candidate changes neither the persisted format nor the read path.

Coverage is the complete RadixMap catalog at **100 / 10,000 / 100,000**, both placements: **six cohorts / 306 cases / one candidate trial**, compared with the median of three control trials. Candidate repeatability remains unestablished/null. Runner, timed fixtures, protocol, catalogs and PocketIC inputs are matched; this is not final combined qualification.

| Size | Body improved / unchanged / regressed | Inner improved / unchanged / regressed |
|---:|---:|---:|
| 100 | 0 / 74 / 28 | 0 / 74 / 28 |
| 10,000 | 18 / 74 / 10 | 18 / 74 / 10 |
| 100,000 | 18 / 74 / 10 | 18 / 74 / 10 |

Absolute instructions follow, leading point get/new-key put/existing-value put before batch and scan cases. Batch32 processes 32 keys in one update; full scans also run in one update. Population spans **1 / 20 / 196 updates** and full clear **1 / 10 / 98 updates** at the three sizes. Bounded totals are separate calls, not single time-sliced updates. Negative changes are improvements.

| Placement | Size | Operation | Calls | Body control → candidate (change) | Inner control → candidate (change) |
|---|---:|---|---:|---:|---:|
| retained | 100,000 | `get_hit_single` | 1 | 338,791 → 338,791 (+0.0000%) | 253,901 → 253,901 (+0.0000%) |
| stable | 100,000 | `get_hit_single` | 1 | 107,895 → 107,895 (+0.0000%) | 22,655 → 22,655 (+0.0000%) |
| retained | 100,000 | `put_new_single` | 1 | 749,203 → 642,939 (-14.1836%) | 663,813 → 557,549 (-16.0081%) |
| stable | 100,000 | `put_new_single` | 1 | 838,717 → 650,334 (-22.4609%) | 752,977 → 564,594 (-25.0184%) |
| retained | 100,000 | `put_existing_single` | 1 | 542,082 → 542,450 (+0.0679%) | 456,692 → 457,060 (+0.0806%) |
| stable | 100,000 | `put_existing_single` | 1 | 391,279 → 391,645 (+0.0935%) | 305,539 → 305,905 (+0.1198%) |
| retained | 100,000 | `remove_hit_single` | 1 | 778,015 → 664,642 (-14.5721%) | 692,625 → 579,252 (-16.3686%) |
| stable | 100,000 | `remove_hit_single` | 1 | 792,917 → 757,185 (-4.5064%) | 707,177 → 671,445 (-5.0528%) |
| retained | 100,000 | `get_hit_batch32` | 1 | 4,065,204 → 4,065,204 (+0.0000%) | 3,980,314 → 3,980,314 (+0.0000%) |
| stable | 100,000 | `get_hit_batch32` | 1 | 614,714 → 614,714 (+0.0000%) | 529,592 → 529,592 (+0.0000%) |
| retained | 100,000 | `insert_new_batch32` | 1 | 3,754,002 → 2,817,783 (-24.9392%) | 3,668,612 → 2,732,393 (-25.5197%) |
| stable | 100,000 | `insert_new_batch32` | 1 | 3,908,703 → 2,920,447 (-25.2835%) | 3,823,081 → 2,834,825 (-25.8497%) |
| retained | 100,000 | `iter_full` | 1 | 283,606,670 → 283,606,670 (+0.0000%) | 283,521,780 → 283,521,780 (+0.0000%) |
| stable | 100,000 | `iter_full` | 1 | 301,333,042 → 301,333,042 (+0.0000%) | 301,247,802 → 301,247,802 (+0.0000%) |
| retained | 10,000 | `put_new_single` | 1 | 555,518 → 546,659 (-1.5947%) | 469,657 → 460,798 (-1.8863%) |
| stable | 10,000 | `put_new_single` | 1 | 716,582 → 706,867 (-1.3557%) | 630,354 → 620,639 (-1.5412%) |
| retained | 10,000 | `put_existing_single` | 1 | 445,500 → 445,847 (+0.0779%) | 360,110 → 360,457 (+0.0964%) |
| stable | 10,000 | `put_existing_single` | 1 | 375,067 → 375,412 (+0.0920%) | 289,327 → 289,672 (+0.1192%) |
| retained | 100 | `put_new_single` | 1 | 382,862 → 383,164 (+0.0789%) | 297,472 → 297,774 (+0.1015%) |
| stable | 100 | `put_new_single` | 1 | 387,819 → 388,119 (+0.0774%) | 302,079 → 302,379 (+0.0993%) |
| retained | 100 | `put_existing_single` | 1 | 356,115 → 356,434 (+0.0896%) | 270,725 → 271,044 (+0.1178%) |
| stable | 100 | `put_existing_single` | 1 | 362,872 → 363,189 (+0.0874%) | 277,132 → 277,449 (+0.1144%) |
| retained | 100 | `remove_hit_single` | 1 | 387,544 → 387,921 (+0.0973%) | 302,154 → 302,531 (+0.1248%) |
| stable | 100 | `remove_hit_single` | 1 | 398,213 → 398,588 (+0.0942%) | 312,473 → 312,848 (+0.1200%) |
| retained | 100 | `populate` | 1 | 2,889,246 → 2,918,253 (+1.0040%) | 2,803,633 → 2,832,640 (+1.0346%) |
| stable | 100 | `populate` | 1 | 2,939,134 → 2,967,949 (+0.9804%) | 2,853,063 → 2,881,878 (+1.0100%) |
| retained | 100 | `clear_all_bounded` | 1 | 7,141,620 → 7,177,500 (+0.5024%) | 7,055,846 → 7,091,726 (+0.5085%) |
| stable | 100 | `clear_all_bounded` | 1 | 8,223,352 → 8,259,034 (+0.4339%) | 8,137,228 → 8,172,910 (+0.4385%) |
| retained | 10,000 | `populate` | 20 | 516,091,573 → 416,238,030 (-19.3480%) | 514,381,640 → 414,528,097 (-19.4123%) |
| stable | 10,000 | `populate` | 20 | 557,467,669 → 451,515,706 (-19.0059%) | 555,752,873 → 449,800,910 (-19.0646%) |
| retained | 10,000 | `clear_all_bounded` | 10 | 957,451,037 → 875,149,028 (-8.5959%) | 956,593,297 → 874,291,288 (-8.6037%) |
| stable | 10,000 | `clear_all_bounded` | 10 | 1,105,738,667 → 1,016,998,508 (-8.0254%) | 1,104,877,427 → 1,016,137,268 (-8.0317%) |
| retained | 100,000 | `populate` | 196 | 10,191,722,173 → 7,095,653,397 (-30.3783%) | 10,174,958,663 → 7,078,889,887 (-30.4283%) |
| stable | 100,000 | `populate` | 196 | 11,054,851,558 → 7,711,961,292 (-30.2391%) | 11,038,044,728 → 7,695,154,462 (-30.2852%) |
| retained | 100,000 | `clear_all_bounded` | 98 | 15,807,158,317 → 13,282,690,377 (-15.9704%) | 15,798,752,465 → 13,274,284,525 (-15.9789%) |
| stable | 100,000 | `clear_all_bounded` | 98 | 17,721,486,407 → 14,986,218,661 (-15.4348%) | 17,713,046,255 → 14,977,778,509 (-15.4421%) |

Every measured single/batch get, contains and full pair/key/value scan control is unchanged across all sizes and placements. New-key put/removal improves modestly at 10,000 entries; 10,000-entry removal saves **10,227 retained / 10,874 stable instructions** in both intervals. Existing-value put adds **347 / 345** at 10,000 and **319 / 317** at 100. The 100-entry insert32 control also regresses, by **9,664 / 9,600 instructions** (+0.6441% / +0.6181% body).

The worst percentage residual is retained 100-entry population, **+29,007 instructions / +1.00396% body / +1.03462% inner**. The largest absolute residual is retained 100-entry full clear, **+35,880** in both intervals. Larger population and clear improvements do not erase these controls. [All 48 body-or-inner residuals](comparison/regressions.csv) and [all 306 instruction rows](comparison/instructions.csv) preserve exact cases, placements, sizes and call counts.

A separate four-case native diagnostic uses the **same source on exact baseline `0ad1dd5` and candidate**, in both placements. It captures one write scope including finalization, before logical survivor verification. Each row sums successful software requests to retained and stable backing objects. These are logical request/byte counts, not IC instructions, syscalls, charged pages, dirty regions or latency.

| Placement | Diagnostic case | Read requests control → candidate | Read bytes control → candidate | Write requests control → candidate | Write bytes control → candidate |
|---|---|---:|---:|---:|---:|
| retained | `insert_same_link` | 16 → 15 | 1,386 → 1,282 | 9 → 7 | 368 → 256 |
| retained | `insert_relocated_child` | 56 → 55 | 2,626 → 2,522 | 39 → 39 | 1,190 → 1,094 |
| retained | `remove_same_link` | 4 → 3 | 552 → 448 | 5 → 3 | 272 → 160 |
| retained | `remove_collapsed_child` | 19 → 18 | 1,236 → 1,132 | 11 → 11 | 296 → 200 |
| stable | `insert_same_link` | 16 → 15 | 1,386 → 1,282 | 9 → 7 | 368 → 256 |
| stable | `insert_relocated_child` | 58 → 57 | 2,642 → 2,538 | 44 → 44 | 1,265 → 1,169 |
| stable | `remove_same_link` | 4 → 3 | 552 → 448 | 5 → 3 | 272 → 160 |
| stable | `remove_collapsed_child` | 19 → 18 | 1,236 → 1,132 | 11 → 11 | 296 → 200 |

Every native case eliminates **one read request / 104 read bytes**. Unchanged-link cases additionally eliminate **two writes / 112 write bytes**; changed-link cases keep the write count but reduce written bytes by 96. All pairs report zero backing growth. These finite fixtures demonstrate less parent bookkeeping; they do not assign a portion of the ordinary IC workload savings to individual requests. [Baseline execution](../baseline-diagnostics/baseline-execution.json), [baseline log](../baseline-diagnostics/baseline.log), [candidate log](native.log) and [identical diagnostic source](../../../experiments/2026-10-17-round6/hash-radix/diagnostic/radix_parent_diagnostic.rs) preserve the exact evidence.

All **18,360 operation-memory rows** and **120 population-memory rows** are unchanged, with no unavailable, added or removed metrics. [Operation memory](comparison/operation-memory.csv) and [population memory](comparison/population-memory.csv) include IC capacities and Store counters. Overlapping allocation views must not be summed; before/after and maximum-observed message-boundary snapshots do not measure allocation traffic, transient peaks or dirty pages.

Body includes scoped access entry/finalization; inner excludes them. Both exclude Candid and host verification, and neither is a complete billed IC call. Read workloads run inside updates with immutable Store access, not actual queries. This scalar-value screen does not establish variable-width/reference-bearing value performance, and standalone gains cannot be added to other candidates' gains.

This report uses the already-published comparison without rerunning it or the benchmarks. The strict receipt binds **416 archived source inputs**, two actual Wasms, compiler closure, six shard receipts and cleanup; the source guard closed after execution. [Native validation](native.log) records **37 passing executions**, including three parent-link tests and the five-test diagnostic target. Final combined three-trial and IC qualification remain separate.

Evidence: [candidate identity](candidate.json), [completed receipt](completed.json), [raw candidate](../../../../bench/results/2026-10-17-054624/merged/api.json.gz), [raw control](../../../../bench/results/2026-10-17-045958/merged/api.json.gz), [matched receipt](comparison/summary.json), [repetition fields](comparison/repetition.csv), [independent review](../../../2026-10-17-round6-review.md).

Exact immutable input and output hashes:

| File | SHA-256 |
|---|---|
| [baseline.json](../baseline.json) | `7058daefe3730893e638d62afee9e21b19a3f0ae3604f5a4f8a33cd7e33a4fa9` |
| [api.json.gz](../../../../bench/results/2026-10-17-045958/merged/api.json.gz) | `36c5737601b58cb4a3c3b773723c9018d09c69ef7205d0a5d95581f77ee4568e` |
| [api.json.gz](../../../../bench/results/2026-10-17-054624/merged/api.json.gz) | `26ffdd138c1a23fd2dba325d8f9efc80ff104370bbb724bc2b3ca32f9c277000` |
| [candidate.json](candidate.json) | `d0837fd376e0ea6729c33101fa230a33de587969ee87350a4ca0614748159ff8` |
| [completed.json](completed.json) | `3337103c2f16994681754037b2cee0c8994d62c2cd105d2dbdaa979975087cbd` |
| [candidate.patch](candidate.patch) | `4fdbf06a0a9eae7171c71434e68c1222e8e3127b837ee2ab2ed870939aa5bde0` |
| [summary.json](comparison/summary.json) | `68a0753f2eaf3ab29ec243cb3beb944fbe7a9f2b3484d648e899dcb18ee28de1` |
| [instructions.csv](comparison/instructions.csv) | `7b42b9b7e05d4eb2c3bd46d5df434756f90303bd658ae1b395a36670a57534a5` |
| [regressions.csv](comparison/regressions.csv) | `56e29c9b1f8a3ba559d519d4a6b753108c107755173a1ec6ee21e611b4d773f9` |
| [population-memory.csv](comparison/population-memory.csv) | `8368a84c2eba2c310df0d89d3b8f240bc0080bd540e754aa49304e7f2449c486` |
| [operation-memory.csv](comparison/operation-memory.csv) | `324ace520009849664049bdf29f69f6c93003e8c51b502896d9aee5c655bb607` |
| [baseline.log](../baseline-diagnostics/baseline.log) | `d33bf6216d0201f409021b92ea1698aca747eacbd6c67a2e470897c14764a065` |
| [native.log](native.log) | `42d6a512882cec63b4de0f951f2ca8928e2f39ca8fb1a4943a0dc617a37313e6` |
| [radix_parent_diagnostic.rs](../../../experiments/2026-10-17-round6/hash-radix/diagnostic/radix_parent_diagnostic.rs) | `0318055e2f5c748e0f0cf1b853299998d3bfeded8322ab079b26ba71e83d1704` |
