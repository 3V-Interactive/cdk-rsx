# RSX matched comparison — 2026-10-17 05:58 UTC

At 100,000 entries, stable Map single get improves **205,018 → 115,179 body instructions (−43.82%)**, new-key put **624,912 → 525,026 (−15.98%)**, and existing-value put **639,358 → 523,645 (−18.10%)**. Stable Radix new-key put improves **838,717 → 649,503 (−22.56%)**. Stable HashMap single get improves only **186,388 → 186,180 (−208; −0.1116%)**. The point workloads below separate these outcomes rather than presenting a universal lookup gain.

Against the matched `045958` control, the combined build improves **2,563 of 2,940 cases** in body instructions and regresses in **377**, with no ties. Inner instructions improve in **2,560**, tie in **three**, and regress in **377**. The same 377 cases regress in either interval; no inner-only or body-only loss is hidden. **656 body wins are at least 1%; 1,907 are smaller.** All three trials repeat exactly for instructions, committed memory and measured steps.

The measured [five-change composition](../../artifacts/2026-10-17-round6/combined/composition.json) contains scratch high-water reuse, private-slot batch release, packed fixed-key Map paths, Radix parent-link updates and current-root admission. These are measurements of the combination, not sums of standalone gains. **The composition is accepted after independent full-benchmark, source/provenance, native and all 27 actual-Wasm qualification audits.** The reviewed test-only assertion correction preserves the measured production and benchmark bytes, as recorded in the source lineage below. The [accepted decision](../../../experiments/2026-10-17-collection-notes/2026-10-17-round6.md) retains the measured tradeoffs.

[Full absolute report](bench-2026-10-17-055802.md) · [all matched instructions](../../artifacts/2026-10-17-round6/final-comparison/instructions.csv) · [all 377 residuals](../../artifacts/2026-10-17-round6/final-comparison/regressions.csv) · [strict provenance receipt](../../artifacts/2026-10-17-round6/final-comparison/summary.json).

Coverage is **13 families × two placements × three sizes (100, 10,000, 100,000): 78 cohorts, 2,940 cases and 8,820 samples**, with three candidate trials versus three control trials. Frozen runner, timed fixtures, protocol, catalog, PocketIC 16 and measurement intervals match the control. The receipt validates 26 actual benchmark Wasms, **421 archived benchmark source inputs**, compiler closures, complete shard coverage and worker cleanup. Rows are independent per-case medians, not an averaged whole-suite speedup.

| Family | Cases | Body improved / same / regressed | Inner improved / same / regressed |
|---|---:|---:|---:|
| append-log | 192 | 176 / 0 / 16 | 176 / 0 / 16 |
| blob | 132 | 113 / 0 / 19 | 110 / 3 / 19 |
| bloom-filter | 108 | 84 / 0 / 24 | 84 / 0 / 24 |
| cell | 54 | 51 / 0 / 3 | 51 / 0 / 3 |
| deque | 222 | 206 / 0 / 16 | 206 / 0 / 16 |
| hash-map | 318 | 268 / 0 / 50 | 268 / 0 / 50 |
| hash-set | 204 | 168 / 0 / 36 | 168 / 0 / 36 |
| history-ring | 174 | 158 / 0 / 16 | 158 / 0 / 16 |
| map | 552 | 519 / 0 / 33 | 519 / 0 / 33 |
| node-store | 186 | 168 / 0 / 18 | 168 / 0 / 18 |
| radix-map | 306 | 244 / 0 / 62 | 244 / 0 / 62 |
| rtree | 132 | 90 / 0 / 42 | 90 / 0 / 42 |
| set | 360 | 318 / 0 / 42 | 318 / 0 / 42 |

All following point cases start with 100,000 entries. Each point call processes one key: get an existing value, put a new key or overwrite an existing value. Cells show **control → candidate (absolute delta; percentage)**. Negative deltas are improvements. Map, HashMap and RadixMap retain their own frozen traces; these are within-workload comparisons, not an algorithm ranking.

| Collection | Placement | Operation | Calls | Body instructions | Inner instructions |
|---|---|---|---:|---:|---:|
| map | retained | `get_hit_single` | 1 | 431,719 → 421,745 (-9,974; -2.3103%) | 346,445 → 336,471 (-9,974; -2.8790%) |
| map | stable | `get_hit_single` | 1 | 205,018 → 115,179 (-89,839; -43.8201%) | 119,405 → 29,566 (-89,839; -75.2389%) |
| map | retained | `put_new_single` | 1 | 691,762 → 671,732 (-20,030; -2.8955%) | 605,988 → 585,970 (-20,018; -3.3034%) |
| map | stable | `put_new_single` | 1 | 624,912 → 525,026 (-99,886; -15.9840%) | 538,799 → 438,925 (-99,874; -18.5364%) |
| map | retained | `put_existing_single` | 1 | 706,208 → 670,351 (-35,857; -5.0774%) | 620,434 → 584,589 (-35,845; -5.7774%) |
| map | stable | `put_existing_single` | 1 | 639,358 → 523,645 (-115,713; -18.0983%) | 553,245 → 437,544 (-115,701; -20.9132%) |
| hash-map | retained | `get_hit_single` | 1 | 421,353 → 421,018 (-335; -0.0795%) | 336,079 → 335,744 (-335; -0.0997%) |
| hash-map | stable | `get_hit_single` | 1 | 186,388 → 186,180 (-208; -0.1116%) | 100,892 → 100,684 (-208; -0.2062%) |
| hash-map | retained | `put_new_single` | 1 | 683,129 → 682,510 (-619; -0.0906%) | 597,355 → 596,748 (-607; -0.1016%) |
| hash-map | stable | `put_new_single` | 1 | 767,309 → 766,826 (-483; -0.0629%) | 681,199 → 680,728 (-471; -0.0691%) |
| hash-map | retained | `put_existing_single` | 1 | 592,351 → 591,994 (-357; -0.0603%) | 506,577 → 506,232 (-345; -0.0681%) |
| hash-map | stable | `put_existing_single` | 1 | 437,651 → 437,429 (-222; -0.0507%) | 351,541 → 351,331 (-210; -0.0597%) |
| radix-map | retained | `get_hit_single` | 1 | 338,791 → 338,625 (-166; -0.0490%) | 253,901 → 253,735 (-166; -0.0654%) |
| radix-map | stable | `get_hit_single` | 1 | 107,895 → 107,733 (-162; -0.1501%) | 22,655 → 22,493 (-162; -0.7151%) |
| radix-map | retained | `put_new_single` | 1 | 749,203 → 642,098 (-107,105; -14.2959%) | 663,813 → 556,720 (-107,093; -16.1330%) |
| radix-map | stable | `put_new_single` | 1 | 838,717 → 649,503 (-189,214; -22.5599%) | 752,977 → 563,775 (-189,202; -25.1272%) |
| radix-map | retained | `put_existing_single` | 1 | 542,082 → 542,267 (+185; +0.0341%) | 456,692 → 456,889 (+197; +0.0431%) |
| radix-map | stable | `put_existing_single` | 1 | 391,279 → 391,471 (+192; +0.0491%) | 305,539 → 305,743 (+204; +0.0668%) |

Get32 processes 32 keys within one update; prefix iteration visits 32 entries, and full iteration visits all 100,000. Full clear totals span **98 separate bounded updates**, not a single deterministic time-sliced update. The displayed retained full scans regress: Map **+4,134**, HashMap **+353,426**, RadixMap **+100,224** instructions in each interval. Radix existing-value put also adds **185 retained / 192 stable body instructions**, while its new-key path improves.

| Collection | Placement | Operation | Calls | Body instructions | Inner instructions |
|---|---|---|---:|---:|---:|
| map | retained | `get_hit_batch32` | 1 | 4,538,999 → 4,428,324 (-110,675; -2.4383%) | 4,453,870 → 4,343,195 (-110,675; -2.4849%) |
| map | stable | `get_hit_batch32` | 1 | 1,624,236 → 1,404,266 (-219,970; -13.5430%) | 1,538,746 → 1,318,776 (-219,970; -14.2954%) |
| map | retained | `iter_prefix32` | 1 | 373,822 → 373,479 (-343; -0.0918%) | 288,548 → 288,205 (-343; -0.1189%) |
| map | stable | `iter_prefix32` | 1 | 227,625 → 227,417 (-208; -0.0914%) | 142,012 → 141,804 (-208; -0.1465%) |
| map | retained | `iter_full` | 1 | 98,211,642 → 98,215,776 (+4,134; +0.0042%) | 98,126,368 → 98,130,502 (+4,134; +0.0042%) |
| map | stable | `iter_full` | 1 | 101,421,437 → 101,421,229 (-208; -0.0002%) | 101,335,824 → 101,335,616 (-208; -0.0002%) |
| map | retained | `clear_all_bounded1024` | 98 | 2,785,345,173 → 2,785,463,719 (+118,546; +0.0043%) | 2,776,939,321 → 2,777,059,043 (+119,722; +0.0043%) |
| map | stable | `clear_all_bounded1024` | 98 | 2,951,750,741 → 2,902,160,876 (-49,589,865; -1.6800%) | 2,943,311,667 → 2,893,722,978 (-49,588,689; -1.6848%) |
| hash-map | retained | `get_hit_batch32` | 1 | 6,648,415 → 6,648,328 (-87; -0.0013%) | 6,563,286 → 6,563,199 (-87; -0.0013%) |
| hash-map | stable | `get_hit_batch32` | 1 | 907,697 → 892,485 (-15,212; -1.6759%) | 822,222 → 807,010 (-15,212; -1.8501%) |
| hash-map | retained | `iter_prefix32` | 1 | 2,732,152 → 2,731,927 (-225; -0.0082%) | 2,646,758 → 2,646,533 (-225; -0.0085%) |
| hash-map | stable | `iter_prefix32` | 1 | 2,684,890 → 2,674,496 (-10,394; -0.3871%) | 2,599,274 → 2,588,880 (-10,394; -0.3999%) |
| hash-map | retained | `iter_full` | 1 | 395,422,624 → 395,776,050 (+353,426; +0.0894%) | 395,337,350 → 395,690,776 (+353,426; +0.0894%) |
| hash-map | stable | `iter_full` | 1 | 489,216,567 → 454,763,765 (-34,452,802; -7.0424%) | 489,130,957 → 454,678,155 (-34,452,802; -7.0437%) |
| hash-map | retained | `clear_all_bounded` | 98 | 6,792,984,846 → 6,611,587,802 (-181,397,044; -2.6704%) | 6,784,547,046 → 6,603,151,178 (-181,395,868; -2.6737%) |
| hash-map | stable | `clear_all_bounded` | 98 | 6,796,050,346 → 6,589,490,110 (-206,560,236; -3.0394%) | 6,787,589,717 → 6,581,030,536 (-206,559,181; -3.0432%) |
| radix-map | retained | `get_hit_batch32` | 1 | 4,065,204 → 4,065,162 (-42; -0.0010%) | 3,980,314 → 3,980,272 (-42; -0.0011%) |
| radix-map | stable | `get_hit_batch32` | 1 | 614,714 → 542,260 (-72,454; -11.7866%) | 529,592 → 457,138 (-72,454; -13.6811%) |
| radix-map | retained | `iter_prefix32` | 1 | 2,466,571 → 2,466,436 (-135; -0.0055%) | 2,381,681 → 2,381,546 (-135; -0.0057%) |
| radix-map | stable | `iter_prefix32` | 1 | 320,635 → 320,473 (-162; -0.0505%) | 235,395 → 235,233 (-162; -0.0688%) |
| radix-map | retained | `iter_full` | 1 | 283,606,670 → 283,706,894 (+100,224; +0.0353%) | 283,521,780 → 283,622,004 (+100,224; +0.0353%) |
| radix-map | stable | `iter_full` | 1 | 301,333,042 → 300,478,780 (-854,262; -0.2835%) | 301,247,802 → 300,393,540 (-854,262; -0.2836%) |
| radix-map | retained | `clear_all_bounded` | 98 | 15,807,158,317 → 13,283,412,819 (-2,523,745,498; -15.9658%) | 15,798,752,465 → 13,275,008,143 (-2,523,744,322; -15.9743%) |
| radix-map | stable | `clear_all_bounded` | 98 | 17,721,486,407 → 14,397,521,641 (-3,323,964,766; -18.7567%) | 17,713,046,255 → 14,389,082,665 (-3,323,963,590; -18.7656%) |

The following residuals retain small-map, 10,000-entry and large aggregate controls. The worst relative loss is retained 100-entry Radix population: **+0.97513% body / +1.00534% inner**. The largest absolute loss is 100,000-entry HashMap/HashSet population, **+3,839,414 body / +3,841,766 inner** retained and **+3,150,699 / +3,153,051** stable, over 196 updates. NodeStore's listed 10,000-entry costs are in retained placement; stable NodeStore cases improve. The complete CSV preserves all 377 residuals, including cases not repeated here.

| Collection | Placement | Size | Operation | Calls | Body instructions | Inner instructions |
|---|---|---:|---|---:|---:|---:|
| radix-map | retained | 100 | `populate` | 1 | 2,889,246 → 2,917,420 (+28,174; +0.9751%) | 2,803,633 → 2,831,819 (+28,186; +1.0053%) |
| radix-map | stable | 100 | `populate` | 1 | 2,939,134 → 2,966,851 (+27,717; +0.9430%) | 2,853,063 → 2,880,792 (+27,729; +0.9719%) |
| radix-map | retained | 100 | `insert_new_batch32` | 1 | 1,500,340 → 1,509,409 (+9,069; +0.6045%) | 1,414,950 → 1,424,031 (+9,081; +0.6418%) |
| radix-map | stable | 100 | `insert_new_batch32` | 1 | 1,553,049 → 1,562,067 (+9,018; +0.5807%) | 1,467,309 → 1,476,339 (+9,030; +0.6154%) |
| radix-map | retained | 100 | `clear_all_bounded` | 1 | 7,141,620 → 7,177,768 (+36,148; +0.5062%) | 7,055,846 → 7,092,006 (+36,160; +0.5125%) |
| bloom-filter | stable | 10,000 | `populate` | 20 | 48,635,071 → 48,880,161 (+245,090; +0.5039%) | 46,913,074 → 47,158,404 (+245,330; +0.5229%) |
| hash-map | retained | 100,000 | `populate` | 196 | 6,323,406,671 → 6,327,246,085 (+3,839,414; +0.0607%) | 6,306,503,952 → 6,310,345,718 (+3,841,766; +0.0609%) |
| hash-map | stable | 100,000 | `populate` | 196 | 6,463,268,029 → 6,466,418,728 (+3,150,699; +0.0487%) | 6,446,294,716 → 6,449,447,767 (+3,153,051; +0.0489%) |
| set | retained | 100,000 | `retain-even-full-bounded` | 98 | 5,112,602,232 → 5,115,917,628 (+3,315,396; +0.0648%) | 5,104,196,391 → 5,107,512,963 (+3,316,572; +0.0650%) |
| map | retained | 100,000 | `retain_all_bounded1024` | 98 | 5,881,143,705 → 5,884,443,046 (+3,299,341; +0.0561%) | 5,872,737,853 → 5,876,038,370 (+3,300,517; +0.0562%) |
| rtree | retained | 100,000 | `populate` | 196 | 8,960,089,684 → 8,963,153,784 (+3,064,100; +0.0342%) | 8,943,279,112 → 8,946,344,388 (+3,065,276; +0.0343%) |
| node-store | retained | 10,000 | `insert-single` | 1 | 864,054 → 864,871 (+817; +0.0946%) | 777,601 → 778,430 (+829; +0.1066%) |
| node-store | retained | 10,000 | `scan-pages-32` | 1 | 17,694,128 → 17,705,967 (+11,839; +0.0669%) | 17,608,644 → 17,620,483 (+11,839; +0.0672%) |
| node-store | retained | 100,000 | `insert-single` | 1 | 854,492 → 855,309 (+817; +0.0956%) | 768,059 → 768,888 (+829; +0.1079%) |
| append-log | retained | 100,000 | `iter_try_fold_full` | 1 | 50,503,082 → 50,602,912 (+99,830; +0.1977%) | 50,418,192 → 50,518,022 (+99,830; +0.1980%) |

All **177,696 available operation-memory rows** and **1,584 available population-memory rows** are identical to the control; no metric increases, decreases, appears or disappears. Another 324 operation rows and six population rows preserve unavailable BloomFilter cardinality. The three inner instruction ties are stable Blob `append_byte`, one at each size; their body cost decreases by six instructions. [All memory snapshots](../../artifacts/2026-10-17-round6/final-comparison/operation-memory.csv), [population memory](../../artifacts/2026-10-17-round6/final-comparison/population-memory.csv) and [repetition evidence](../../artifacts/2026-10-17-round6/final-comparison/repetition.csv) retain the complete metrics and three-trial repetitions.

After the size-100,000 population, these byte counts are **identical in control and candidate**. Logical size means entries for counting collections, payload bytes for Blob and Cell, and unknown cardinality for BloomFilter. Allocated bytes overlap group/private/pool accounting; they must not be summed with those counters or IC capacities.

| Collection | Placement | Logical size | Allocated block bytes | Wasm capacity bytes | Stable capacity bytes |
|---|---|---:|---:|---:|---:|
| append-log | retained | 100,000 | 966,400 | 18,153,472 | 65,536 |
| append-log | stable | 100,000 | 966,400 | 18,153,472 | 1,376,256 |
| blob | retained | 100,000 | 136,448 | 18,153,472 | 65,536 |
| blob | stable | 100,000 | 136,448 | 18,153,472 | 1,376,256 |
| bloom-filter | retained | unknown | 225,536 | 18,153,472 | 65,536 |
| bloom-filter | stable | unknown | 225,536 | 18,153,472 | 1,376,256 |
| cell | retained | 100,000 | 281,344 | 18,153,472 | 65,536 |
| cell | stable | 100,000 | 281,344 | 18,153,472 | 1,376,256 |
| deque | retained | 100,000 | 966,400 | 18,153,472 | 65,536 |
| deque | stable | 100,000 | 966,400 | 18,153,472 | 1,376,256 |
| hash-map | retained | 100,000 | 28,651,264 | 46,465,024 | 65,536 |
| hash-map | stable | 100,000 | 28,651,264 | 18,153,472 | 29,687,808 |
| hash-set | retained | 100,000 | 28,651,264 | 46,465,024 | 65,536 |
| hash-set | stable | 100,000 | 28,651,264 | 18,153,472 | 29,687,808 |
| history-ring | retained | 100,000 | 966,400 | 18,153,472 | 65,536 |
| history-ring | stable | 100,000 | 966,400 | 18,153,472 | 1,376,256 |
| map | retained | 100,000 | 7,108,864 | 24,444,928 | 65,536 |
| map | stable | 100,000 | 7,108,864 | 18,153,472 | 7,667,712 |
| node-store | retained | 100,000 | 10,016,512 | 27,590,656 | 65,536 |
| node-store | stable | 100,000 | 10,016,512 | 18,153,472 | 10,813,440 |
| radix-map | retained | 100,000 | 8,253,952 | 25,493,504 | 65,536 |
| radix-map | stable | 100,000 | 8,253,952 | 18,153,472 | 8,716,288 |
| rtree | retained | 100,000 | 10,848,000 | 28,639,232 | 65,536 |
| rtree | stable | 100,000 | 10,848,000 | 18,153,472 | 11,862,016 |
| set | retained | 100,000 | 4,746,240 | 22,347,776 | 65,536 |
| set | stable | 100,000 | 4,746,240 | 18,153,472 | 5,570,560 |

Body includes scoped access entry/finalization; inner excludes them. Both exclude Candid and host verification, and neither is a complete billed IC call. Read workloads execute inside updates with immutable Store access, not actual queries. RTree paged loops run within one update with an in-memory cursor, not decoded client pagination across messages. Before/after and maximum-observed message-boundary snapshots do not establish allocation traffic, temporary scratch/decoding peaks or dirty-page counts. Radix removal-path entries grow from 16 to 32 bytes; the maximum 4,096-edge path requires 131,072 bytes (128 KiB) of element storage before Vec/allocator overhead and reallocation peaks. Committed-memory ties do not measure this transient path peak.

Current-root admission reuses the proof for the exact current root of an admitted resource descriptor; it keeps allocation-header identity/kind/extent checks and independent bitmap admission for nonroots, former roots and proposed replacement roots. It assumes Store's supported writer transitions. Independently clearing only a published root's live bit while preserving its descriptor/header is outside that proof and is no longer diagnosed by the root read. The [standalone proof and native range evidence](../../artifacts/2026-10-17-round6/root-admission/report.md) describe that boundary; native logical request counts/source-address buckets are not instrumented IC page charges.

Final qualification passed **1,199 overlapping native executions**: 748 workspace/all-features, 4 Shop V1, 166 Store without derives and 281 Collections without derives. Three existing documentation tests remain ignored; seven focused tree-access executions passed separately and are excluded from that total. Format, static codec contracts, source policy and Wasm contracts passed. These are execution counts, not unique tests. [Native receipt](../../artifacts/2026-10-17-round6/qualification-final-retry/native-summary.json).

Fresh PocketIC qualification passed **27 actual Wasms**: [13 application/memory lifecycle artifacts](../../artifacts/2026-10-17-round6/qualification-final-retry/qualification.md), [12 collection lifecycle/conversion artifacts](../../artifacts/2026-10-17-round6/new-collection-qualification/qualification.md) and [two targeted clear/packed-Map/Radix artifacts](../../artifacts/2026-10-17-round6/clear-qualification/qualification.md). The separate campaigns cover typed/nested conversion, actual query discard, late traps and retries, retained/stable growth, KEEP, high addresses, bounded clear with full64-plus-tail batches, packed-leaf mutation and dense Radix parent changes. Retained rollback checks in the dedicated collection campaigns cover logical values/references, counters and capacities, not complete Wasm images; stable-image comparisons are byte-exact. The shared lifecycle freeze has 341 inputs, 330 guarded build inputs and 51 artifact entries; [execution/cleanup](../../artifacts/2026-10-17-round6/qualification-final-retry/execution.json) and [provenance](../../artifacts/2026-10-17-round6/qualification-final-retry/execution-provenance.json) retain their exact identities.

The [first native attempt](../../artifacts/2026-10-17-round6/qualification-final/build-execution.json) is preserved: one obsolete exact error-message expectation stopped the broad run. The [test-only successor](../../artifacts/2026-10-17-round6/test-expectation-successor.json) changes that expectation for the fixed-key decoder while retaining all six corruption cases, both placements and exact assertions for both decoders. Full native/static qualification was rerun before the fresh shared 13-Wasm campaign. The benchmark and dedicated 14-Wasm snapshots remain unchanged and retain their original source identities; the successor proves measured production identity. The [completed benchmark receipt](../../artifacts/2026-10-17-round6/combined/completed.json) is unchanged. After validation, [cleanup](../../artifacts/2026-10-17-round6/combined/plaintext-cleanup.json) removed 78 duplicate plaintext worker files (121,077,028 bytes), preserving compressed originals and every receipt.

Standalone evidence remains separate: [scratch](../../artifacts/2026-10-17-round6/scratch/report.md), [pool batch](../../artifacts/2026-10-17-round6/pool-batch/report.md), [packed Map](../../artifacts/2026-10-17-round6/packed-map/report.md), [Radix parent links](../../artifacts/2026-10-17-round6/radix-parent/report.md), [root admission](../../artifacts/2026-10-17-round6/root-admission/report.md). [Independent review](../../../experiments/2026-10-17-collection-notes/2026-10-17-round6-review.md) retains the separate source and evidence audits.

Exact frozen benchmark, qualification and decision inputs:

| File | SHA-256 |
|---|---|
| [baseline.json](../../artifacts/2026-10-17-round6/baseline.json) | `7058daefe3730893e638d62afee9e21b19a3f0ae3604f5a4f8a33cd7e33a4fa9` |
| [api.json.gz](../results/2026-10-17-045958/merged/api.json.gz) | `36c5737601b58cb4a3c3b773723c9018d09c69ef7205d0a5d95581f77ee4568e` |
| [api.json.gz](../results/2026-10-17-055802/merged/api.json.gz) | `44421cb2cc889148c7a3f945b87dd838d7dff39b0820baa178835a4478918fca` |
| [composition.json](../../artifacts/2026-10-17-round6/combined/composition.json) | `31c8838bffb6636a2e1e5333064c7e2de166a716309d7f6398d45511bb1ee751` |
| [completed.json](../../artifacts/2026-10-17-round6/combined/completed.json) | `696f70941fb35bb29d035f60b99dd7516bc120019ed40bdf7f4415ee2940d800` |
| [summary.json](../../artifacts/2026-10-17-round6/final-comparison/summary.json) | `6923e75275c9fa32aa812bfe9407bbad7b39baaa44d9055be2440c781cac4818` |
| [instructions.csv](../../artifacts/2026-10-17-round6/final-comparison/instructions.csv) | `074deff53d7b82f6e657f1afc41a89539f362fa86020d5537744796edc3c6c6f` |
| [regressions.csv](../../artifacts/2026-10-17-round6/final-comparison/regressions.csv) | `d20ed6d423bb39844a8e7b314e165133472a62563f040a26b7451afdb7eabfc6` |
| [population-memory.csv](../../artifacts/2026-10-17-round6/final-comparison/population-memory.csv) | `cd5882263306970e2bfc6d9a827973d6655f46c365c3307fa4208810d9f49612` |
| [operation-memory.csv](../../artifacts/2026-10-17-round6/final-comparison/operation-memory.csv) | `5476e9ab52be87d6f38d40aa29d5e2b2acebf2d8d6b34d396317df2ed0705a2f` |
| [repetition.csv](../../artifacts/2026-10-17-round6/final-comparison/repetition.csv) | `84839fe00684086e66afeabf8f0623c1aee080d18dd2bed1aeef6327722f9682` |
| [qualification.md](../../artifacts/2026-10-17-round6/qualification-final-retry/qualification.md) | `3550efcd76129c9fe3e4b8893f45f88a5e6de4f73f73dfd0cea8f0523038b286` |
| [native-summary.json](../../artifacts/2026-10-17-round6/qualification-final-retry/native-summary.json) | `9d08b1589779e04688b7e81bd11bb7aa993f68c274d497589944d3b7b63dc798` |
| [execution.json](../../artifacts/2026-10-17-round6/qualification-final-retry/execution.json) | `1a044d54ffda1c9ac7c5554632b6bf6541d4057a5d0a0123f383cc023a735195` |
| [execution-provenance.json](../../artifacts/2026-10-17-round6/qualification-final-retry/execution-provenance.json) | `53402464d838eaf909ca7cab0b9c02f927db4c4398cd0c9c453e98a07876a2cc` |
| [qualification.md](../../artifacts/2026-10-17-round6/new-collection-qualification/qualification.md) | `1578277401d7005b6e645778c5bf9ac0c6b57dfcb2da4432b12aa654580e94b8` |
| [qualification.md](../../artifacts/2026-10-17-round6/clear-qualification/qualification.md) | `887bf6049aaf8f46cc2f425da1026428d935fa6a3a653df3673c03eabe2a84aa` |
| [test-expectation-successor.json](../../artifacts/2026-10-17-round6/test-expectation-successor.json) | `d99478a4a5b43d40f3e94b0bcdbcadd4178b308074f6ce5d57f735b2b8626f0b` |
| [plaintext-cleanup.json](../../artifacts/2026-10-17-round6/combined/plaintext-cleanup.json) | `c43c228d371eac5f022ed91a10ade152f1eaa943fe3726f38e93829ad0e4aeb5` |
| [2026-10-17-round6.md](../../../experiments/2026-10-17-collection-notes/2026-10-17-round6.md) | `da1252e911280f59353e87164fae62bd432f938f295b014c69b97dc913780d62` |
