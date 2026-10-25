# Combined performance comparison: 2026-10-17 14:15:08 UTC

**524 improvements, 2,324 ties and 92 regressions in both instruction intervals** versus accepted `80b18c3` / run `114639`. The complete 13-family matrix contains 2,940 cases and 8,820 samples: 100/10k/100k sizes, both placements and three trials. Instructions, complete steps and recorded memory repeat exactly across all three trials. Of the 524 body improvements, **281 are at least 1%** and 243 are smaller. **Accepted after independent performance and correctness review.** The [final decision](../../../experiments/2026-10-17-collection-notes/2026-10-17-round8.md) selects these four changes and preserves the rejected experiments.

The measured combination contains packed Hash mutations, packed Map edits with NodeStore delegation, RTree removal output changes and borrowed Radix mutations. It contains no Store, public API or persistent-format change. These are measured combined results, not added standalone percentages.

At **100,000 entries**, cells show **control body/inner → candidate body/inner instructions**. Each row is one update unless `[98]` or `[196]` specifies the total number of separate updates. A `32` operation processes 32 entries in one update; full iteration processes all entries.

| Workload | Retained | Stable |
|---|---:|---:|
| Map single hit | 419,399/334,917 (tie) | 112,618/28,034 (tie) |
| Map new put | 671,732/585,970 → 671,686/585,924 | 525,026/438,925 → 524,980/438,879 |
| Map edit existing | 707,950/622,188 → 583,689/497,927 | 561,362/475,261 → 357,194/271,093 |
| Map replace32 | 8,162,126/8,076,364 (tie) | 7,768,125/7,682,024 (tie) |
| NodeStore edit existing | 675,296/589,238 → 584,038/497,980 | 696,490/610,062 → 357,614/271,186 |
| NodeStore edit32 | 11,583,977/11,497,905 → 9,064,830/8,978,758 | 12,159,710/12,073,400 → 5,797,668/5,711,358 |
| NodeStore populate [196] | 2,810,028,512/2,793,206,292 → 2,806,428,494/2,789,606,274 | 3,568,430,568/3,551,553,106 → 3,564,830,550/3,547,953,088 |
| HashMap single hit | 257,781/173,323 (tie) | 183,985/99,425 (tie) |
| HashMap new put | 438,326/352,564 → 422,656/336,894 | 443,492/357,384 → 429,331/343,223 |
| HashMap existing put | 436,140/350,378 → 420,910/335,148 | 442,382/356,274 → 427,678/341,570 |
| HashMap insert32 | 6,086,659/6,001,042 → 5,624,895/5,539,278 | 6,337,951/6,251,992 → 5,867,702/5,781,743 |
| HashMap populate [196] | 3,784,809,517/3,767,984,833 → 2,474,166,353/2,457,341,669 | 4,150,776,295/4,133,880,526 → 2,799,969,308/2,783,073,539 |
| HashMap clear [98] | 586,872,431/578,467,766 → 586,889,033/578,484,368 | 597,362,057/588,923,504 → 597,379,737/588,941,184 |
| HashSet populate [196] | 3,739,053,330/3,722,249,470 → 2,432,076,487/2,415,272,627 | 4,102,390,360/4,085,515,415 → 2,757,960,240/2,741,085,295 |
| RTree remove one | 2,707,373/2,621,483 → 2,684,497/2,598,607 | 2,247,398/2,161,286 → 2,224,522/2,138,410 |
| RTree remove32 | 22,592,174/22,506,429 → 21,975,964/21,890,219 | 20,101,098/20,015,007 → 19,484,888/19,398,797 |
| Radix single hit | 336,830/252,491 (tie) | 105,712/21,271 (tie) |
| Radix new put | 642,098/556,720 → 625,886/540,508 | 649,503/563,775 → 633,291/547,563 |
| Radix existing put | 542,267/456,889 → 502,158/416,780 | 391,471/305,743 → 351,362/265,634 |
| Radix insert32 | 2,817,252/2,731,874 → 2,289,897/2,204,519 | 2,853,183/2,767,573 → 2,341,599/2,255,989 |
| Radix full iteration | 283,705,095/283,620,756 → 283,604,701/283,520,362 | 300,476,755/300,392,314 → 300,376,361/300,291,920 |
| Radix populate [196] | 7,096,466,167/7,079,705,009 → 5,288,113,888/5,271,352,730 | 7,498,072,736/7,481,268,258 → 5,689,719,862/5,672,915,384 |
| Radix clear [98] | 13,283,412,819/13,275,008,143 → 10,252,095,965/10,243,691,289 | 14,397,521,641/14,389,082,665 → 11,366,204,787/11,357,765,811 |

Useful point changes include stable Map edit (**−36.37% body/−42.96% inner**) and NodeStore edit (**−48.65%/−55.55%**); NodeStore edit32 improves **52.32%/52.69%**. HashMap new put improves 3.57% retained/3.19% stable body, existing put 3.49%/3.32%, and population 34.63%/32.54%. Radix existing put improves 7.40%/10.25% body; insert32 improves 18.72%/17.93%, and full clear 22.82%/21.05%.

The displayed single reads tie. All Set, Deque, HistoryRing, AppendLog, Cell, Blob and BloomFilter cases tie. RTree search, insertion and population controls also tie; its gains are removal operations. Map replace32 ties despite the faster edit callback path. Radix full iteration improves only 0.0354% retained/0.0334% stable body. No general read or collection-wide improvement is claimed.

| Family | Improved | Tied | Regressed |
|---|---:|---:|---:|
| map | 108 | 434 | 10 |
| set | 0 | 360 | 0 |
| node-store | 30 | 156 | 0 |
| hash-map | 102 | 174 | 42 |
| hash-set | 42 | 132 | 30 |
| radix-map | 206 | 90 | 10 |
| rtree | 36 | 96 | 0 |
| deque | 0 | 222 | 0 |
| history-ring | 0 | 174 | 0 |
| append-log | 0 | 192 | 0 |
| cell | 0 | 54 | 0 |
| blob | 0 | 132 | 0 |
| bloom-filter | 0 | 108 | 0 |

**All 92 body-or-inner residuals are preserved** in [regressions.csv](../../artifacts/2026-10-17-round8/combined/comparison/regressions.csv): ten Radix, ten Map, 42 HashMap and 30 HashSet. There are no inner-only residuals. Representative losses include the largest percentages and absolute totals:

| Size / placement / workload | Body before → after | Inner before → after | Body / inner change |
|---|---:|---:|---:|
| 100 / retained / radix-map populate | 2,917,420 → 2,996,117 | 2,831,819 → 2,910,516 | +2.6975% / +2.7790% |
| 100 / stable / radix-map populate | 2,966,851 → 3,045,548 | 2,880,792 → 2,959,489 | +2.6525% / +2.7318% |
| 100 / retained / radix-map insert_new_batch32 | 1,509,409 → 1,531,649 | 1,424,031 → 1,446,271 | +1.4734% / +1.5618% |
| 100 / stable / radix-map insert_new_batch32 | 1,562,067 → 1,584,307 | 1,476,339 → 1,498,579 | +1.4238% / +1.5064% |
| 100,000 / retained / map retain_all_bounded1024 [98 updates] | 5,884,443,046 → 5,884,470,648 | 5,876,038,370 → 5,876,065,972 | +0.0005% / +0.0005% |
| 10,000 / retained / map retain_budget32 | 1,936,542 → 1,936,562 | 1,850,780 → 1,850,800 | +0.0010% / +0.0011% |
| 100 / retained / hash-map take_hit_single | 188,200 → 188,364 | 102,438 → 102,602 | +0.0871% / +0.1601% |
| 100 / retained / hash-map take_miss_single | 101,972 → 102,039 | 16,210 → 16,277 | +0.0657% / +0.4133% |
| 100,000 / stable / hash-map clear_all_bounded [98 updates] | 597,362,057 → 597,379,737 | 588,923,504 → 588,941,184 | +0.0030% / +0.0030% |

All ten Radix losses occur at 100 entries: population adds **78,697**, insert32 adds **22,240**, and new put/insert/swap each add **695**, in each interval. The maximum is **2.6975% body/2.7790% inner** for retained population. Map’s largest relative loss is **0.001033% body/0.001081% inner**, but its 100k retain total adds **27,602** across 98 updates. HashMap’s largest relative losses are **0.08714% body** for a retained 100-entry take hit and **0.41333% inner** for a take miss; stable full clear adds **17,680** across 98 calls. These clear/retain totals are not one-call costs.

**All observed committed-memory metrics are unchanged:** 177,696 operation-memory rows and 1,584 population-memory rows. Another 324 operation and six population cardinality rows are unavailable for Bloom, not zero. The [complete population table](../../artifacts/2026-10-17-round8/combined/comparison/population-memory.csv) retains every size and placement. At the 100k fixture size, these bytes are identical in control and candidate:

| Family | Allocated block bytes, either placement | Retained: Wasm / stable capacity | Stable: Wasm / stable capacity |
|---|---:|---:|---:|
| map | 7,108,864 | 24,444,928 / 65,536 | 18,153,472 / 7,667,712 |
| set | 4,746,240 | 22,347,776 / 65,536 | 18,153,472 / 5,570,560 |
| node-store | 10,016,512 | 27,590,656 / 65,536 | 18,153,472 / 10,813,440 |
| hash-map | 6,316,032 | 24,444,928 / 65,536 | 18,153,472 / 7,667,712 |
| hash-set | 6,316,032 | 24,444,928 / 65,536 | 18,153,472 / 7,667,712 |
| radix-map | 8,253,952 | 25,493,504 / 65,536 | 18,153,472 / 8,716,288 |
| rtree | 10,848,000 | 28,639,232 / 65,536 | 18,153,472 / 11,862,016 |
| deque | 966,400 | 18,153,472 / 65,536 | 18,153,472 / 1,376,256 |
| history-ring | 966,400 | 18,153,472 / 65,536 | 18,153,472 / 1,376,256 |
| append-log | 966,400 | 18,153,472 / 65,536 | 18,153,472 / 1,376,256 |
| cell | 281,344 | 18,153,472 / 65,536 | 18,153,472 / 1,376,256 |
| blob | 136,448 | 18,153,472 / 65,536 | 18,153,472 / 1,376,256 |
| bloom-filter | 225,536 | 18,153,472 / 65,536 | 18,153,472 / 1,376,256 |

Size means entry count for counting collections, payload bytes for Blob and Cell, and inserted attempts for Bloom; Bloom does not expose exact cardinality. Capacities include reserved memory and are not live payload sizes. Allocation and capacity counters overlap and must not be added. Equal committed snapshots do not establish equal transient peaks, allocation traffic or dirty pages.

The [native summary](../../artifacts/2026-10-17-round8/qualification/native-summary.json) records **1,253 overlapping passing executions and three ignored tests**, not 1,253 unique tests. The completed [build execution JSON](../../artifacts/2026-10-17-round8/qualification/build-execution.json) records successful format and static codec/source/Wasm contract checks. **All 27 fresh IC artifacts passed, with independent qualification audits complete:** [13 shared qualification artifacts](../../artifacts/2026-10-17-round8/qualification/summary.json), [12 new-collection artifacts](../../artifacts/2026-10-17-round8/new-collection-qualification/summary.json) and [two dedicated clear/pooling artifacts](../../artifacts/2026-10-17-round8/clear-qualification/summary.json). The [final closure](../../artifacts/2026-10-17-round8/final-close.json) verifies unchanged final source and benchmark Wasms and completed worker cleanup; no post-freeze source successor was applied. Acceptance follows the measured combination and these gates, not standalone screens.

Rejected experiments remain separate: [group-backed Hash hint default controls](bench-2026-10-17-132653-comparison.md), [group-backed policy companion](../../artifacts/2026-10-17-round8/growth-group/core-summary.md), [embedded-pool hint companion](../../artifacts/2026-10-17-round8/growth-embedded/core-summary.md), [automatic Map object values alone](bench-2026-10-17-135730-comparison.md) and [with packed edits](bench-2026-10-17-140222-comparison.md), and [fresh-allocation admission](bench-2026-10-17-140751-comparison.md). Record16 companion regressions caused the object-profile rejection; ordinary scalar timings do not establish derived-record performance. No hint accessor or object-profile machinery is included in this combination.

Reads here use immutable Store access **inside update calls**, not query endpoints. Body includes scope entry/finalization; inner excludes it. Both exclude Candid and host verification and are not whole billed-call costs. Bounded clear/retain totals combine separate updates, not deterministic time slicing. RTree full-paged scans run within one update with an in-memory cursor and do not measure client pagination across messages. The Hash partition-probe case preserves its historical key; it does not imply a split under the selected 32-entry geometry. Native backing requests are not IC page-charge measurements.

[Full generated report](bench-2026-10-17-141508.md) · [all instruction rows](../../artifacts/2026-10-17-round8/combined/comparison/instructions.csv) · [operation memory](../../artifacts/2026-10-17-round8/combined/comparison/operation-memory.csv) · [raw candidate](../results/2026-10-17-141508/merged/api.json.gz) · [raw control](../results/2026-10-17-114639/merged/api.json.gz) · [completed guards](../../artifacts/2026-10-17-round8/combined/completed.json) · [candidate composition](../../artifacts/2026-10-17-round8/combined/candidate.json) · [comparison provenance](../../artifacts/2026-10-17-round8/combined/comparison/summary.json).

Exact frozen inputs:

| Input | SHA-256 |
|---|---|
| [Candidate raw](../results/2026-10-17-141508/merged/api.json.gz) | `3fee7ee097e6f4f9c4db17018c0a7ad7d370a199b093a0b0caf5763e5ba2744a` |
| [Control raw](../results/2026-10-17-114639/merged/api.json.gz) | `7dd54516cca8e46ffc793101b7f180a8e3f268e22a04bd7364abf9675471efcd` |
| [Baseline pin](../../artifacts/2026-10-17-round8/baseline.json) | `29915129f38807f9593e1a54a1d9441d9bf45139d3c0c191c7a85dcc828a8483` |
| [Combined candidate](../../artifacts/2026-10-17-round8/combined/candidate.json) | `794c03ece09ede63d32f011e94ac7a1e65894f1131eb7b0c709896506d2531a0` |
| [Completed run](../../artifacts/2026-10-17-round8/combined/completed.json) | `e7bf7b71e5935e352abc761f3288841a4b61eb9aa076d5dd41269acd1c52afe1` |
| [Comparison](../../artifacts/2026-10-17-round8/combined/comparison/summary.json) | `3a85a58fd9998ca4c54cf8e4fa72b1bd538942df4f9311846409f1ee1d381c5a` |
| [Instructions](../../artifacts/2026-10-17-round8/combined/comparison/instructions.csv) | `98554ee1526a0bd21ee7c8449f05b1fbff79f36beaf843748c4496abd42d43ed` |
| [Residuals](../../artifacts/2026-10-17-round8/combined/comparison/regressions.csv) | `07be5dd0b95f7862aba80aa328a79e9205ac5b0b49ff9cf0d7f1ede32014798a` |
| [Population memory](../../artifacts/2026-10-17-round8/combined/comparison/population-memory.csv) | `8541754997c0040d1a7830dec88f4d381c7750b10ce8038df4c97428933b26d1` |
| [Native summary](../../artifacts/2026-10-17-round8/qualification/native-summary.json) | `ce91fa408ff2600f351911acb11b3c7fb7e02e2d0e2f6730b2546656ee654af0` |
| [Completed build](../../artifacts/2026-10-17-round8/qualification/build-execution.json) | `bbea27685efb418aec339e263d0b6e4d4f2039b10ade56f78d90174e8e086c51` |
| [Shared13 qualification](../../artifacts/2026-10-17-round8/qualification/summary.json) | `db44dd9313b5e140f8207f37e5eac86eed4211a757201528ef9fa68a704de929` |
| [New12 qualification](../../artifacts/2026-10-17-round8/new-collection-qualification/summary.json) | `6a346b8ba27f3ef9754d5d98328f0c3bb5ac232b2a88cfd87cd5bee95db0e836` |
| [Clear2 qualification](../../artifacts/2026-10-17-round8/clear-qualification/summary.json) | `7ce823021bba6b019bf441183b033e5236e55dd48f481a04a690a1c0e10cc7bb` |
| [Final closure](../../artifacts/2026-10-17-round8/final-close.json) | `a75f20805b8525d5572279226c28634495c89446691e07321ca806bc619e37a1` |
| [Accepted decision](../../../experiments/2026-10-17-collection-notes/2026-10-17-round8.md) | `841a4266979be6a916a87354d04899cadf43bcd502b202ba2d785bcdfadddcc2` |
