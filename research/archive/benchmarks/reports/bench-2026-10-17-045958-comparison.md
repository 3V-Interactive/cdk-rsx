# RSX matched comparison — 2026-10-17 04:59 UTC

Against the matched `041451` control, the combined build improves **931 of 2,940 cases**, leaves **1,887 unchanged**, and regresses in **122** in body instructions. Inner instructions improve in **945**, remain unchanged in **1,887**, and regress in **108**. There are **126 cases with a regression in either interval**, including four inner-only losses. Of the body improvements, 86 are at least 1%; 845 are smaller. All three trials repeat exactly for instructions, committed memory and measured steps.

The measured combination contains **Write cold fixed-object read fusion, structural HashMap/HashSet clearing, batched ordered Map/Set prefix-clear rebalancing, and direct coalesced grouped-allocation return**. These are combined measurements, not sums of standalone gains. This build is accepted after independent review of the full benchmark, source/provenance and all 27 actual qualification Wasms, with the NodeStore regressions below retained as measured tradeoffs.

[Full absolute report](bench-2026-10-17-045958.md) · [all matched instructions](../../artifacts/2026-10-17-round5/final-comparison/instructions.csv) · [all 126 residuals](../../artifacts/2026-10-17-round5/final-comparison/regressions.csv) · [provenance receipt](../../artifacts/2026-10-17-round5/final-comparison/summary.json).

Coverage is **13 families × two placements × three sizes (100, 10,000, 100,000): 78 cohorts, 2,940 cases and 8,820 samples**, with three candidate trials versus three control trials. Frozen runner, timed fixtures, protocol, catalog, PocketIC 16 and measurement intervals match the control. The strict receipt validates 26 actual Wasms, 415 archived source inputs, compiler closures, shard coverage and worker cleanup. Rows are independent per-case medians, not an averaged whole-suite speedup.

| Family | Cases | Body improved / same / regressed | Inner improved / same / regressed |
|---|---:|---:|---:|
| append-log | 192 | 38 / 150 / 4 | 39 / 150 / 3 |
| blob | 132 | 36 / 96 / 0 | 36 / 96 / 0 |
| bloom-filter | 108 | 45 / 54 / 9 | 52 / 54 / 2 |
| cell | 54 | 43 / 6 / 5 | 48 / 6 / 0 |
| deque | 222 | 67 / 150 / 5 | 68 / 150 / 4 |
| hash-map | 318 | 87 / 231 / 0 | 87 / 231 / 0 |
| hash-set | 204 | 57 / 138 / 9 | 57 / 138 / 9 |
| history-ring | 174 | 14 / 156 / 4 | 15 / 156 / 3 |
| map | 552 | 178 / 362 / 12 | 178 / 362 / 12 |
| node-store | 186 | 70 / 70 / 46 | 69 / 70 / 47 |
| radix-map | 306 | 90 / 210 / 6 | 90 / 210 / 6 |
| rtree | 132 | 55 / 72 / 5 | 55 / 72 / 5 |
| set | 360 | 151 / 192 / 17 | 151 / 192 / 17 |

The primary 100,000-entry cases follow. **Batch32 totals 32 operations in one update; full bounded clears total 98 separate updates.** Full scans visit the entire collection. Negative changes are improvements. Clearing gains do not establish a general lookup or insertion speedup.

| Collection / placement | Operation at 100,000 entries | Calls | Body control → candidate (change) | Inner control → candidate (change) |
|---|---|---:|---:|---:|
| map / retained | `get_hit_single` | 1 | 431,719 → 431,719 (+0.000%) | 346,445 → 346,445 (+0.000%) |
| map / stable | `get_hit_single` | 1 | 205,018 → 205,018 (+0.000%) | 119,405 → 119,405 (+0.000%) |
| map / retained | `get_hit_batch32` | 1 | 4,538,999 → 4,538,999 (+0.000%) | 4,453,870 → 4,453,870 (+0.000%) |
| map / stable | `get_hit_batch32` | 1 | 1,624,236 → 1,624,236 (+0.000%) | 1,538,746 → 1,538,746 (+0.000%) |
| map / retained | `put_new_single` | 1 | 691,996 → 691,762 (-0.034%) | 606,222 → 605,988 (-0.039%) |
| map / stable | `put_new_single` | 1 | 624,706 → 624,912 (+0.033%) | 538,593 → 538,799 (+0.038%) |
| map / retained | `clear_budget32` | 1 | 3,210,113 → 1,943,911 (-39.444%) | 3,124,339 → 1,858,137 (-40.527%) |
| map / stable | `clear_budget32` | 1 | 3,630,459 → 2,173,460 (-40.133%) | 3,544,346 → 2,087,347 (-41.108%) |
| map / retained | `clear_all_bounded1024` | 98 | 5,551,155,149 → 2,785,345,173 (-49.824%) | 5,542,749,297 → 2,776,939,321 (-49.900%) |
| map / stable | `clear_all_bounded1024` | 98 | 6,132,845,335 → 2,951,750,741 (-51.870%) | 6,124,406,261 → 2,943,311,667 (-51.941%) |
| set / retained | `clear-full-bounded` | 98 | 4,661,982,337 → 2,051,977,789 (-55.985%) | 4,653,576,496 → 2,043,571,948 (-56.086%) |
| set / stable | `clear-full-bounded` | 98 | 5,278,742,508 → 2,230,499,902 (-57.746%) | 5,270,303,434 → 2,222,060,828 (-57.838%) |
| hash-map / retained | `get_hit_single` | 1 | 421,353 → 421,353 (+0.000%) | 336,079 → 336,079 (+0.000%) |
| hash-map / stable | `get_hit_single` | 1 | 186,388 → 186,388 (+0.000%) | 100,892 → 100,892 (+0.000%) |
| hash-map / retained | `get_hit_batch32` | 1 | 6,648,415 → 6,648,415 (+0.000%) | 6,563,286 → 6,563,286 (+0.000%) |
| hash-map / stable | `get_hit_batch32` | 1 | 907,697 → 907,697 (+0.000%) | 822,222 → 822,222 (+0.000%) |
| hash-map / retained | `put_new_single` | 1 | 683,363 → 683,129 (-0.034%) | 597,589 → 597,355 (-0.039%) |
| hash-map / stable | `put_new_single` | 1 | 767,309 → 767,309 (+0.000%) | 681,199 → 681,199 (+0.000%) |
| hash-map / retained | `clear_all_bounded` | 98 | 10,907,924,178 → 6,792,984,846 (-37.724%) | 10,899,482,278 → 6,784,547,046 (-37.753%) |
| hash-map / stable | `clear_all_bounded` | 98 | 11,599,232,340 → 6,796,050,346 (-41.409%) | 11,590,767,479 → 6,787,589,717 (-41.440%) |
| hash-set / retained | `clear_all_bounded` | 98 | 10,874,818,078 → 6,780,589,746 (-37.649%) | 10,866,376,178 → 6,772,151,946 (-37.678%) |
| hash-set / stable | `clear_all_bounded` | 98 | 11,566,127,318 → 6,783,656,324 (-41.349%) | 11,557,662,457 → 6,775,195,695 (-41.379%) |
| radix-map / retained | `put_existing_single` | 1 | 542,320 → 542,082 (-0.044%) | 456,930 → 456,692 (-0.052%) |
| radix-map / stable | `put_existing_single` | 1 | 472,730 → 391,279 (-17.230%) | 386,990 → 305,539 (-21.047%) |
| node-store / retained | `insert-single` | 1 | 854,920 → 854,492 (-0.050%) | 768,487 → 768,059 (-0.056%) |
| node-store / stable | `insert-single` | 1 | 952,807 → 947,919 (-0.513%) | 866,014 → 861,126 (-0.564%) |
| node-store / retained | `remove-batch` | 1 | 24,944,928 → 24,569,280 (-1.506%) | 24,858,844 → 24,483,196 (-1.511%) |
| node-store / stable | `remove-batch` | 1 | 23,611,363 → 23,525,504 (-0.364%) | 23,525,051 → 23,439,182 (-0.365%) |
| radix-map / stable | `remove_miss_single` | 1 | 223,829 → 142,378 (-36.390%) | 138,089 → 56,638 (-58.984%) |
| bloom-filter / stable | `clear` | 1 | 256,828 → 176,932 (-31.109%) | 171,216 → 91,206 (-46.730%) |

The displayed Map/HashMap single and batch32 lookup controls are exactly unchanged. The ordinary Map full-scan controls are also unchanged at 100,000 entries. The Map new-key put improves by only 234 instructions retained and adds 206 stable; stable HashMap new-key put is unchanged. Stable Radix existing-value replacement genuinely changes the saved value from `key` to `key + 7`, with an untimed oracle verifying it; its 17.23% body improvement is not a no-op result. Native software request diagnostics remain in the [Hash clear](../../artifacts/2026-10-17-round5/hash-clear/report.md) and [allocator](../../artifacts/2026-10-17-round5/allocator/report.md) screen reports, separate from IC instruction attribution. The [access](../../artifacts/2026-10-17-round5/access/report.md) and [ordered-clear](../../artifacts/2026-10-17-round5/map-clear/report.md) reports preserve the other standalone evidence.

The largest three body percentage losses are **stable NodeStore at 10,000 entries**: scan-after-removed +1.949%, insert32 +1.666%, and scan-prefix +1.329%. Every other body increase is at most 0.516%; inner percentages differ and are reported independently. The largest absolute body loss is the stable 100,000-entry page32 full scan, +628,170 instructions. These residuals remain despite the clearing gains.

| Collection / placement | Size | Operation | Calls | Body control → candidate (change) | Inner control → candidate (change) |
|---|---:|---|---:|---:|---:|
| node-store / stable | 10,000 | `scan-after-removed` | 1 | 504,913 → 514,752 (+1.949%) | 419,298 → 429,267 (+2.378%) |
| node-store / stable | 10,000 | `insert-batch` | 1 | 2,950,134 → 2,999,283 (+1.666%) | 2,863,697 → 2,912,842 (+1.716%) |
| node-store / stable | 10,000 | `scan-prefix` | 1 | 338,483 → 342,980 (+1.329%) | 252,868 → 257,365 (+1.778%) |
| node-store / stable | 100 | `edit-batch` | 1 | 2,057,983 → 2,068,591 (+0.515%) | 1,971,797 → 1,982,405 (+0.538%) |
| node-store / stable | 100,000 | `scan-pages-32` | 1 | 227,025,752 → 227,653,922 (+0.277%) | 226,939,899 → 227,568,065 (+0.277%) |
| node-store / stable | 10,000 | `scan-zero` | 1 | 92,530 → 92,735 (+0.222%) | 7,155 → 7,256 (+1.412%) |
| node-store / stable | 10,000 | `contains-batch` | 1 | 1,404,342 → 1,404,125 (-0.015%) | 1,318,502 → 1,318,505 (+0.000%) |
| node-store / stable | 10,000 | `get-batch` | 1 | 1,444,035 → 1,443,818 (-0.015%) | 1,358,195 → 1,358,198 (+0.000%) |
| node-store / stable | 10,000 | `iter-from-after-last` | 1 | 213,335 → 213,291 (-0.021%) | 127,469 → 127,562 (+0.073%) |
| node-store / stable | 10,000 | `remove-missing` | 1 | 222,655 → 222,649 (-0.003%) | 136,198 → 136,235 (+0.027%) |

The last four rows are the inner-only losses: +3, +3, +93 and +37 inner instructions, respectively, despite lower body totals. The [complete 126-row residual CSV](../../artifacts/2026-10-17-round5/final-comparison/regressions.csv) includes these, 18 body-only losses and all remaining population, mutation and scan residuals. No residual was dropped based on a percentage threshold.

All measured committed memory metrics are unchanged. All 26 population rows at size 100,000 follow, in bytes; each value is identical in control and candidate. Logical size is the exact entry count, except payload bytes for Blob and Cell; BloomFilter cardinality remains unknown.

| Collection / placement | Logical size | Allocated bytes | Wasm capacity | Stable capacity |
|---|---:|---:|---:|---:|
| append-log / retained | 100,000 | 966,400 | 18,153,472 | 65,536 |
| append-log / stable | 100,000 | 966,400 | 18,153,472 | 1,376,256 |
| blob / retained | 100,000 | 136,448 | 18,153,472 | 65,536 |
| blob / stable | 100,000 | 136,448 | 18,153,472 | 1,376,256 |
| bloom-filter / retained | unknown | 225,536 | 18,153,472 | 65,536 |
| bloom-filter / stable | unknown | 225,536 | 18,153,472 | 1,376,256 |
| cell / retained | 100,000 | 281,344 | 18,153,472 | 65,536 |
| cell / stable | 100,000 | 281,344 | 18,153,472 | 1,376,256 |
| deque / retained | 100,000 | 966,400 | 18,153,472 | 65,536 |
| deque / stable | 100,000 | 966,400 | 18,153,472 | 1,376,256 |
| hash-map / retained | 100,000 | 28,651,264 | 46,465,024 | 65,536 |
| hash-map / stable | 100,000 | 28,651,264 | 18,153,472 | 29,687,808 |
| hash-set / retained | 100,000 | 28,651,264 | 46,465,024 | 65,536 |
| hash-set / stable | 100,000 | 28,651,264 | 18,153,472 | 29,687,808 |
| history-ring / retained | 100,000 | 966,400 | 18,153,472 | 65,536 |
| history-ring / stable | 100,000 | 966,400 | 18,153,472 | 1,376,256 |
| map / retained | 100,000 | 7,108,864 | 24,444,928 | 65,536 |
| map / stable | 100,000 | 7,108,864 | 18,153,472 | 7,667,712 |
| node-store / retained | 100,000 | 10,016,512 | 27,590,656 | 65,536 |
| node-store / stable | 100,000 | 10,016,512 | 18,153,472 | 10,813,440 |
| radix-map / retained | 100,000 | 8,253,952 | 25,493,504 | 65,536 |
| radix-map / stable | 100,000 | 8,253,952 | 18,153,472 | 8,716,288 |
| rtree / retained | 100,000 | 10,848,000 | 28,639,232 | 65,536 |
| rtree / stable | 100,000 | 10,848,000 | 18,153,472 | 11,862,016 |
| set / retained | 100,000 | 4,746,240 | 22,347,776 | 65,536 |
| set / stable | 100,000 | 4,746,240 | 18,153,472 | 5,570,560 |

Across all sizes, [1,590 population-memory rows](../../artifacts/2026-10-17-round5/final-comparison/population-memory.csv) contain **1,584 observed ties and six unavailable Bloom counts**. [178,020 operation-memory rows](../../artifacts/2026-10-17-round5/final-comparison/operation-memory.csv) contain **177,696 observed ties and 324 unavailable values**. No observed metric changes, appears or disappears; the [changed-memory CSV](../../artifacts/2026-10-17-round5/final-comparison/memory-changes.csv) is empty. Allocation counters overlap each other and IC capacity and must not be summed. These are committed snapshots and maxima observed at message boundaries, **not allocation traffic, intra-call peaks or dirty-page counts**.

Body includes scoped access entry/finalization; inner excludes them. Both exclude Candid and host verification, and **neither is a complete billed IC call**. Read cases execute inside updates with immutable Store access, not actual queries. RTree full paged loops retain an in-memory cursor within one update; they do not measure decoded client pagination across messages. Comparisons stay within frozen workloads, not ratios between differently shaped Map, Hash and Radix traces.

Correctness qualification is separate from throughput. The [new-collection lifecycle/conversion run](../../artifacts/2026-10-17-round5/new-collection-qualification/qualification.md) records ten passing cases using twelve final Wasms, including root/child conversion from eight- to sixteen-byte values. The [committed-clear run](../../artifacts/2026-10-17-round5/clear-qualification/qualification.md) records both final placements passing committed reference-bearing Map/HashMap/HashSet partial clears, late traps after scope finalization, exact survivor/reference checks, retry and KEEP, alongside the existing inline/pooled controls. These two artifacts cover 1,024/1,025 allocation boundaries and fixed-width terminal controls. Retained evidence is logical values and Store counters, not a complete Wasm-memory image; KEEP checks reopen the same compiled contracts.

The [existing application/lifecycle qualification](../../artifacts/2026-10-17-round5/qualification-final/qualification.md) records thirteen final Wasms passing generated root installation, typed nested conversion, query discard, rollback/retry, retained/stable growth, KEEP, bounded reclamation and sparse addresses above 4 GiB. Its first IC attempt completed the checks but failed publication because the report path was absolute; the unchanged IC runner alone was retried with its normal relative output path, preserving the failed attempt and successful application receipt. Together the three campaigns cover **27 actual passing Wasms**, with independent evidence review complete.

[Fresh final-source native runs](../../artifacts/2026-10-17-round5/qualification-final/native-summary.json) record **1,165 overlapping passing executions and three ignored executions**, not 1,165 unique tests. The accepted [round decision record](../../../experiments/2026-10-17-collection-notes/2026-10-17-round5.md) preserves selection rationale and all measured tradeoffs.

Exact frozen inputs, outputs and final decision record:

| Evidence | SHA-256 |
|---|---|
| [2026-10-17-round5/baseline.json](../../artifacts/2026-10-17-round5/baseline.json) | `8003f39865cafd2ae2f45aeee2846f538bee6fc6f199a70e5b74e3dcec5a260f` |
| [merged/api.json.gz](../results/2026-10-17-041451/merged/api.json.gz) | `f8f708c6f8cffeb11e4f711f2158a68cc119b31a8c576c08aa2b670728e6abc1` |
| [merged/api.json.gz](../results/2026-10-17-045958/merged/api.json.gz) | `36c5737601b58cb4a3c3b773723c9018d09c69ef7205d0a5d95581f77ee4568e` |
| [combined/composition.json](../../artifacts/2026-10-17-round5/combined/composition.json) | `0bd5d97a343f2576053611b36ad751c66d4038da0e566769b0933803f79bfd40` |
| [2026-10-17-round5/full-completed.json](../../artifacts/2026-10-17-round5/full-completed.json) | `76b263ae23b00b2805e5b34284106167ff23f4d9f1201421733d8c8aae8a83ab` |
| [final-comparison/summary.json](../../artifacts/2026-10-17-round5/final-comparison/summary.json) | `acc926f33407e392776a9af2c270ae6ac62236a113d37aecc10196451c8caf38` |
| [final-comparison/instructions.csv](../../artifacts/2026-10-17-round5/final-comparison/instructions.csv) | `6e2a092bb07e132148cc307ea1b0f4ee388abd383fd94bf4a18f7f6b652b715f` |
| [final-comparison/regressions.csv](../../artifacts/2026-10-17-round5/final-comparison/regressions.csv) | `6a3c892c26046e895590ffb9e9fe0b0fee4a04dafdc217478979292eb2f0c67c` |
| [final-comparison/population-memory.csv](../../artifacts/2026-10-17-round5/final-comparison/population-memory.csv) | `cd5882263306970e2bfc6d9a827973d6655f46c365c3307fa4208810d9f49612` |
| [final-comparison/operation-memory.csv](../../artifacts/2026-10-17-round5/final-comparison/operation-memory.csv) | `5476e9ab52be87d6f38d40aa29d5e2b2acebf2d8d6b34d396317df2ed0705a2f` |
| [final-comparison/memory-changes.csv](../../artifacts/2026-10-17-round5/final-comparison/memory-changes.csv) | `63d2380b37c76ee6ea300d85afd90f17c3216b2c88c0189fc34a2b32f8ad8d52` |
| [final-comparison/repetition.csv](../../artifacts/2026-10-17-round5/final-comparison/repetition.csv) | `84839fe00684086e66afeabf8f0623c1aee080d18dd2bed1aeef6327722f9682` |
| [qualification-final/native-summary.json](../../artifacts/2026-10-17-round5/qualification-final/native-summary.json) | `edfd505532bec84e9d2d6465eae3ef6e8724476bb3b18a168c632f8cd36f53e2` |
| [new-collection-qualification/summary.json](../../artifacts/2026-10-17-round5/new-collection-qualification/summary.json) | `bc65596ee24ee635e8f74fdbbbb250f76bb9fe8893739680e2f6a6116bd77348` |
| [clear-qualification/summary.json](../../artifacts/2026-10-17-round5/clear-qualification/summary.json) | `de1a92c7f611039a402cc9867d742dcbc972bcc778d439cb72a787f1eb51608f` |
| [qualification-final/qualification.md](../../artifacts/2026-10-17-round5/qualification-final/qualification.md) | `a658f02433a879c9a0f361478eabf3a05497c35d2b35fe397632cbf2343ab8c2` |
| [qualification-final/execution-provenance.json](../../artifacts/2026-10-17-round5/qualification-final/execution-provenance.json) | `67bb64bddd27bbeb7a4a3e3f23253e6254fce97a16655e68b4b0af66f0f85af3` |
| [Final decision record](../../../experiments/2026-10-17-collection-notes/2026-10-17-round5.md) | `86e3ca90b88825a9eaae88e9bce7956efd3942ff531f69b79f6a6ce6558cad46` |
