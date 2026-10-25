# RSX matched comparison — 2026-10-17 04:14 UTC

Against the matched `032600` control, this combined build improves **310 of 2,940 cases**, leaves **2,436 unchanged**, and regresses in **194**, in both body and inner instructions. Of the body improvements, 197 are at least 1%; 113 are smaller. All three trials repeat exactly for instructions, committed memory and measured steps. The largest losses are three stable auxiliary Radix corpus traversals; all other increases are at most **0.3411% body / 0.3491% inner**.

The measured composition contains **inline fixed reference-free Radix values, specialized value-only traversal, and private-pool release admission reuse**. Grouped initialization, the bound-field cache and the original unspecialized keyless traversal are excluded. These are combined measurements, not sums of standalone gains. This build is accepted after independent review of the full benchmark, source/provenance and all 27 actual qualification Wasms.

[Full absolute report](bench-2026-10-17-041451.md) · [all matched instructions](../../artifacts/2026-10-17-round4/final-comparison/instructions.csv) · [all 194 residuals](../../artifacts/2026-10-17-round4/final-comparison/regressions.csv) · [provenance receipt](../../artifacts/2026-10-17-round4/final-comparison/summary.json).

Coverage is **13 families × two placements × three sizes (100, 10,000, 100,000): 78 cohorts, 2,940 cases and 8,820 samples**, with three candidate trials versus three control trials. The frozen runner, timed fixtures, protocol, catalog, PocketIC 16 and measurement intervals match the control. The receipt validates 26 actual Wasms, 414 archived source inputs, compiler closures, shard coverage and worker cleanup. Rows are independent per-case medians, not an averaged whole-suite speedup.

| Family | Cases | Improved | Unchanged | Regressed |
|---|---:|---:|---:|---:|
| append-log | 192 | 6 | 166 | 20 |
| blob | 132 | 0 | 132 | 0 |
| bloom-filter | 108 | 0 | 108 | 0 |
| cell | 54 | 0 | 54 | 0 |
| deque | 222 | 6 | 178 | 38 |
| hash-map | 318 | 12 | 240 | 66 |
| hash-set | 204 | 12 | 144 | 48 |
| history-ring | 174 | 6 | 160 | 8 |
| map | 552 | 0 | 552 | 0 |
| node-store | 186 | 0 | 186 | 0 |
| radix-map | 306 | 268 | 24 | 14 |
| rtree | 132 | 0 | 132 | 0 |
| set | 360 | 0 | 360 | 0 |

Family counts apply separately to both counters. The main 100,000-entry cases follow. **Batch32 totals 32 operations in one call; full scans visit the entire collection. Full bounded clears total 98 updates, and population totals 196.** All 552 Map cases are unchanged, including single lookup, batch lookup, insertion, scans and clearing.

| Collection / placement | Operation at 100,000 entries | Calls | Body control → candidate (change) | Inner control → candidate (change) |
|---|---|---:|---:|---:|
| map / retained | `get_hit_single` | 1 | 431,719 → 431,719 (+0.000%) | 346,445 → 346,445 (+0.000%) |
| map / stable | `get_hit_single` | 1 | 205,018 → 205,018 (+0.000%) | 119,405 → 119,405 (+0.000%) |
| map / retained | `get_hit_batch32` | 1 | 4,538,999 → 4,538,999 (+0.000%) | 4,453,870 → 4,453,870 (+0.000%) |
| map / stable | `get_hit_batch32` | 1 | 1,624,236 → 1,624,236 (+0.000%) | 1,538,746 → 1,538,746 (+0.000%) |
| map / retained | `put_new_single` | 1 | 691,996 → 691,996 (+0.000%) | 606,222 → 606,222 (+0.000%) |
| map / stable | `put_new_single` | 1 | 624,706 → 624,706 (+0.000%) | 538,593 → 538,593 (+0.000%) |
| radix-map / retained | `get_hit_single` | 1 | 339,257 → 338,791 (-0.137%) | 254,367 → 253,901 (-0.183%) |
| radix-map / stable | `get_hit_single` | 1 | 188,473 → 107,895 (-42.753%) | 103,233 → 22,655 (-78.054%) |
| radix-map / retained | `get_hit_batch32` | 1 | 4,640,116 → 4,065,204 (-12.390%) | 4,555,226 → 3,980,314 (-12.621%) |
| radix-map / stable | `get_hit_batch32` | 1 | 3,034,698 → 614,714 (-79.744%) | 2,949,576 → 529,592 (-82.045%) |
| radix-map / retained | `put_new_single` | 1 | 754,217 → 749,441 (-0.633%) | 668,827 → 664,051 (-0.714%) |
| radix-map / stable | `put_new_single` | 1 | 844,450 → 840,168 (-0.507%) | 758,710 → 754,428 (-0.564%) |
| radix-map / retained | `populate` | 196 | 11,432,487,335 → 10,191,764,090 (-10.853%) | 11,415,723,825 → 10,175,000,580 (-10.869%) |
| radix-map / stable | `populate` | 196 | 12,219,367,522 → 11,055,129,024 (-9.528%) | 12,202,560,692 → 11,038,322,194 (-9.541%) |
| radix-map / retained | `iter_full` | 1 | 337,287,872 → 283,606,670 (-15.916%) | 337,202,982 → 283,521,780 (-15.920%) |
| radix-map / stable | `iter_full` | 1 | 385,158,674 → 301,333,042 (-21.764%) | 385,073,434 → 301,247,802 (-21.769%) |
| radix-map / retained | `keys_full` | 1 | 286,588,189 → 278,907,007 (-2.680%) | 286,503,299 → 278,822,117 (-2.681%) |
| radix-map / stable | `keys_full` | 1 | 304,314,561 → 296,633,379 (-2.524%) | 304,229,321 → 296,548,139 (-2.525%) |
| radix-map / retained | `values_full` | 1 | 335,488,190 → 182,107,401 (-45.719%) | 335,403,300 → 182,022,511 (-45.730%) |
| radix-map / stable | `values_full` | 1 | 383,358,992 → 199,833,773 (-47.873%) | 383,273,752 → 199,748,533 (-47.884%) |
| radix-map / retained | `clear_all_bounded` | 98 | 17,884,190,808 → 15,807,063,438 (-11.614%) | 17,875,822,588 → 15,798,657,586 (-11.620%) |
| radix-map / stable | `clear_all_bounded` | 98 | 19,758,161,806 → 17,721,469,340 (-10.308%) | 19,749,759,286 → 17,713,029,188 (-10.313%) |
| hash-map / retained | `clear_all_bounded` | 98 | 11,037,360,064 → 10,907,924,178 (-1.173%) | 11,028,954,223 → 10,899,482,278 (-1.174%) |
| hash-map / stable | `clear_all_bounded` | 98 | 11,664,110,476 → 11,599,232,340 (-0.556%) | 11,655,682,899 → 11,590,767,479 (-0.557%) |
| hash-set / retained | `clear_all_bounded` | 98 | 11,004,253,964 → 10,874,818,078 (-1.176%) | 10,995,848,123 → 10,866,376,178 (-1.177%) |
| hash-set / stable | `clear_all_bounded` | 98 | 11,631,005,454 → 11,566,127,318 (-0.558%) | 11,622,577,877 → 11,557,662,457 (-0.559%) |
| deque / retained | `truncate_front_budget256` | 1 | 360,038 → 355,032 (-1.390%) | 274,567 → 269,561 (-1.823%) |
| deque / stable | `truncate_front_budget256` | 1 | 510,876 → 507,004 (-0.758%) | 425,183 → 421,311 (-0.911%) |
| append-log / retained | `prune_before_budget256` | 1 | 359,171 → 354,165 (-1.394%) | 273,653 → 268,647 (-1.829%) |
| append-log / stable | `prune_before_budget256` | 1 | 510,009 → 506,137 (-0.759%) | 424,269 → 420,397 (-0.913%) |
| history-ring / retained | `push_overwrite_batch32` | 1 | 650,112 → 647,656 (-0.378%) | 564,584 → 562,128 (-0.435%) |
| history-ring / stable | `push_overwrite_batch32` | 1 | 719,570 → 717,359 (-0.307%) | 633,820 → 631,609 (-0.349%) |

At 100,000 entries, Radix pair and key scans improve in the combined build, while value scans improve **45.72% retained / 47.87% stable**. This ordinary fixture stores fixed eight-byte values. The implementation also supports eligible compiled fixed widths through sixteen bytes, but the performance table does not establish variable-width, reference-bearing or all-width performance.

Every body-or-inner regression, including small population and removal increases, is preserved in the [complete 194-row residual CSV](../../artifacts/2026-10-17-round4/final-comparison/regressions.csv) with absolute before/after instructions, size, operation and call count. There are no additional inner-only residuals. The material residuals and a representative removal regression are shown below.

| Collection / placement | Size | Operation | Body control → candidate (change) | Inner control → candidate (change) |
|---|---:|---|---:|---:|
| radix-map / stable | 100,000 | `corpus32_prefix_branching` | 532,090 → 593,322 (+11.508%) | 446,388 → 507,620 (+13.717%) |
| radix-map / stable | 100,000 | `corpus32_prefix_continuation` | 498,308 → 564,061 (+13.195%) | 412,827 → 478,580 (+15.927%) |
| radix-map / stable | 100,000 | `corpus32_range` | 440,194 → 509,468 (+15.737%) | 354,594 → 423,868 (+19.536%) |
| radix-map / retained | 100,000 | `insert_new_batch32` | 3,741,479 → 3,754,240 (+0.341%) | 3,656,089 → 3,668,850 (+0.349%) |
| hash-set / stable | 10,000 | `remove_hit_single` | 696,228 → 697,670 (+0.207%) | 610,232 → 611,337 (+0.181%) |

The three `corpus32` cases traverse a **separately attached fixed 32-key diagnostic map**, prepared outside timing while the primary map contains 100,000 entries. Prefix branching, prefix continuation and range return 26, 20 and 15 auxiliary entries; they are not 32 lookups into the primary map. Their body and inner increases are respectively **61,232, 65,753 and 69,274 instructions**, in one call each. Retained new-insert batch32 adds 12,761 instructions. These tradeoffs remain despite the primary-map gains.

Only Radix changes measured allocation/capacity totals. At 100,000 entries, Store allocated bytes fall **14,860,800 → 8,253,952** in either placement; total IC capacity falls **7,340,032 bytes (7 MiB)**. Pool-reserved bytes fall 14,839,808 → 8,232,960 and private-slot bytes fall 13,630,120 → 7,230,120. These counters overlap each other and IC capacity, so savings must not be summed.

All 26 population rows at size 100,000 follow, in bytes. An arrow means control → candidate; a single value is unchanged. Logical size is the exact entry count, except payload bytes for Blob and Cell; BloomFilter cardinality remains unknown.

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
| radix-map / retained | 100,000 | 14,860,800 → 8,253,952 | 32,833,536 → 25,493,504 | 65,536 |
| radix-map / stable | 100,000 | 14,860,800 → 8,253,952 | 18,153,472 | 16,056,320 → 8,716,288 |
| rtree / retained | 100,000 | 10,848,000 | 28,639,232 | 65,536 |
| rtree / stable | 100,000 | 10,848,000 | 18,153,472 | 11,862,016 |
| set / retained | 100,000 | 4,746,240 | 22,347,776 | 65,536 |
| set / stable | 100,000 | 4,746,240 | 18,153,472 | 5,570,560 |

Across all sizes, [1,590 population-memory rows](../../artifacts/2026-10-17-round4/final-comparison/population-memory.csv) contain 1,530 unchanged, 54 decreased and six unavailable Bloom counts. [178,020 operation-memory rows](../../artifacts/2026-10-17-round4/final-comparison/operation-memory.csv) contain 169,518 unchanged, 8,178 decreased and 324 unavailable values. No observed metric increases, disappears or is zero-filled. [All 8,178 changed operation-memory rows](../../artifacts/2026-10-17-round4/final-comparison/memory-changes.csv) retain exact values. These are committed snapshots and maxima observed at message boundaries, **not allocation traffic, intra-call peaks or dirty-page counts**.

Body includes scoped access entry/finalization; inner excludes them. Both exclude Candid and host verification, and **neither is a complete billed IC call**. Read cases execute inside updates with immutable Store access, not actual queries. RTree full paged loops retain an in-memory cursor within one update; they do not measure decoded client pagination across messages. Comparisons stay within frozen workloads, not ratios between differently shaped Map, Hash and Radix traces.

Correctness qualification is separate from throughput. The [new-collection lifecycle/conversion run](../../artifacts/2026-10-17-round4/new-collection-qualification/qualification.md) passed ten cases using twelve final Wasms, including changed root/child value conversion and persistent cursors. The [inline/pooled-value run](../../artifacts/2026-10-17-round4/collection-qualification/qualification.md) passed two final Wasms covering unit/fixed16 terminal presence, fixed17/variable16 external storage, reference-bearing 1024/1025 boundaries, ownership, trap/rollback/retry, KEEP and reclamation. Retained evidence is logical values and Store counters, not full memory images; same-contract KEEP does not establish migration from an older internal Radix format. The [existing application/lifecycle qualification](../../artifacts/2026-10-17-round4/qualification-final/qualification.md) passed thirteen final Wasms covering generated root installation, typed nested conversion, query discard, rollback/retry, growth, KEEP, reclamation and sparse addresses above 4 GiB. Together these campaigns cover 27 actual Wasms; their correctness probes are separate from collection throughput.

[Fresh final-source native runs](../../artifacts/2026-10-17-round4/qualification-final/native-summary.json) record **1,138 overlapping passing executions and three ignored executions**, not 1,138 unique tests. The accepted [round decision record](../../../experiments/2026-10-17-collection-notes/2026-10-17-round4.md) preserves selection rationale, rejected experiments and all measured tradeoffs.

Exact frozen inputs, outputs and final decision record:

| Evidence | SHA-256 |
|---|---|
| [2026-10-17-round4/baseline.json](../../artifacts/2026-10-17-round4/baseline.json) | `edb1c491a08aaf47713bf2c3d61eac156cf0819e2da84806c289e57f3f47a359` |
| [merged/api.json.gz](../results/2026-10-17-032600/merged/api.json.gz) | `6c3724528a6262fc1c2b573757bb3890197f02170b8ddafe08c229568fdcf55c` |
| [merged/api.json.gz](../results/2026-10-17-041451/merged/api.json.gz) | `f8f708c6f8cffeb11e4f711f2158a68cc119b31a8c576c08aa2b670728e6abc1` |
| [combined/composition.json](../../artifacts/2026-10-17-round4/combined/composition.json) | `869ca75667e824978ac13532f170b3693f6ab188f2234ecea4902295b1964e38` |
| [2026-10-17-round4/full-completed.json](../../artifacts/2026-10-17-round4/full-completed.json) | `6328bd16dfc155e2467d3d70d9c0f39a9faf835fc31a584e77d7cd028170d8a1` |
| [final-comparison/summary.json](../../artifacts/2026-10-17-round4/final-comparison/summary.json) | `13abf8357273a81203fcdf3e056139a6a85bb00d2a56890bc905b6c6a57e0726` |
| [final-comparison/instructions.csv](../../artifacts/2026-10-17-round4/final-comparison/instructions.csv) | `03e7714f7469a8e3924714e547c7fd7c331d1a21f689938776b4a409355695d8` |
| [final-comparison/regressions.csv](../../artifacts/2026-10-17-round4/final-comparison/regressions.csv) | `ac036a93f1f2ed56d737eb86ecf961708f43c7ce522a43586d4906c1044f6644` |
| [final-comparison/population-memory.csv](../../artifacts/2026-10-17-round4/final-comparison/population-memory.csv) | `bab0ca5901dd291d1e086707a0557c0389040b2a52929082de6d2a1c2d0d4352` |
| [final-comparison/operation-memory.csv](../../artifacts/2026-10-17-round4/final-comparison/operation-memory.csv) | `02fe9cf1f6aa55311012e2493a812ea67ee17893e589f35952eb756eb7e8fe7c` |
| [final-comparison/memory-changes.csv](../../artifacts/2026-10-17-round4/final-comparison/memory-changes.csv) | `0253a338637b713ba6408c808b65bfe788da7796cb20c6059f07acdb6a1905db` |
| [final-comparison/repetition.csv](../../artifacts/2026-10-17-round4/final-comparison/repetition.csv) | `84839fe00684086e66afeabf8f0623c1aee080d18dd2bed1aeef6327722f9682` |
| [qualification-final/native-summary.json](../../artifacts/2026-10-17-round4/qualification-final/native-summary.json) | `e813c395544d14fb3e4087e0426eec4d86bdbeb9ff26f6aaf67cd20c0c5e8ab7` |
| [new-collection-qualification/summary.json](../../artifacts/2026-10-17-round4/new-collection-qualification/summary.json) | `8ba04f8dce35348cc7f7e3879a1d4fea8127bcaee8267e935e2d2501e11bc412` |
| [collection-qualification/summary.json](../../artifacts/2026-10-17-round4/collection-qualification/summary.json) | `ee7a5f5c638ad0762571ac8e175d5ad88d16554d1763a844010562b6df7ec41d` |
| [qualification-final/qualification.md](../../artifacts/2026-10-17-round4/qualification-final/qualification.md) | `3a4a747b6b69e53684812a822d84916b45232dfa5c9f54dd4581ae1aaaa6617c` |
| [qualification-final/execution-provenance.json](../../artifacts/2026-10-17-round4/qualification-final/execution-provenance.json) | `ab95f395a9183aa1b2d2f393efe7070c7d39d35ccc55ca955c75aa150faa5c87` |
| [Final decision record](../../../experiments/2026-10-17-collection-notes/2026-10-17-round4.md) | `ae388dc981c16706ec45c66ec09041e7132ec264d367f0081a533c037e782851` |
