# Private-pool release admission reuse: standalone exploratory screen

This candidate improves repeated clear/release workloads with small regressions elsewhere. Against the accepted `032600` control, **52 cases improve, 968 are unchanged and 120 regress** in both body and inner instructions. At 100,000 entries, full bounded HashMap/HashSet clearing improves roughly 1.17% retained / 0.56% stable; RadixMap clearing improves 1.00% / 0.74%. The worst measured regression is 0.1295% body / 0.2370% inner. Selection remains a separate decision.

The change reuses an exact pool-control identity already admitted in the current write scope; it retains active-resource admission and cold control validation. Coverage is the complete selected catalogs for Map, HashMap, HashSet, RadixMap, Deque and BloomFilter at sizes 100 and 100,000, in both placements: 24 cohorts and 1,140 cases. One candidate trial is compared with the median of three control trials. Candidate repeatability remains unestablished/null; this is an exploratory standalone screen.

| Interval | Improved | Unchanged | Regressed |
|---|---:|---:|---:|
| Body | 52 | 968 | 120 |
| Inner | 52 | 968 | 120 |

Representative absolute instructions follow. Full clear totals span 98 bounded updates at 100,000 entries; population totals span 196 updates. Truncation removes the stated budget of entries in one call. Negative changes are improvements.

| Collection | Placement | Size | Operation | Calls | Body control → candidate (change) | Inner control → candidate (change) |
|---|---|---:|---|---:|---:|---:|
| hash-map | retained | 100,000 | `clear_all_bounded` | 98 | 11,037,360,064 → 10,907,924,178 (-1.1727%) | 11,028,954,223 → 10,899,482,278 (-1.1739%) |
| hash-map | stable | 100,000 | `clear_all_bounded` | 98 | 11,664,110,476 → 11,599,232,340 (-0.5562%) | 11,655,682,899 → 11,590,767,479 (-0.5569%) |
| hash-set | retained | 100,000 | `clear_all_bounded` | 98 | 11,004,253,964 → 10,874,818,078 (-1.1762%) | 10,995,848,123 → 10,866,376,178 (-1.1775%) |
| hash-set | stable | 100,000 | `clear_all_bounded` | 98 | 11,631,005,454 → 11,566,127,318 (-0.5578%) | 11,622,577,877 → 11,557,662,457 (-0.5585%) |
| radix-map | retained | 100,000 | `clear_all_bounded` | 98 | 17,884,190,808 → 17,704,972,717 (-1.0021%) | 17,875,822,588 → 17,696,566,865 (-1.0028%) |
| radix-map | stable | 100,000 | `clear_all_bounded` | 98 | 19,758,161,806 → 19,611,375,629 (-0.7429%) | 19,749,759,286 → 19,602,935,477 (-0.7434%) |
| hash-set | retained | 100 | `clear_all_bounded` | 1 | 2,889,167 → 2,809,353 (-2.7625%) | 2,803,393 → 2,723,253 (-2.8587%) |
| hash-set | stable | 100 | `clear_all_bounded` | 1 | 3,319,412 → 3,242,124 (-2.3284%) | 3,233,302 → 3,155,554 (-2.4046%) |
| deque | retained | 100,000 | `truncate_front_budget256` | 1 | 360,038 → 355,032 (-1.3904%) | 274,567 → 269,561 (-1.8232%) |
| deque | stable | 100,000 | `truncate_front_budget256` | 1 | 510,876 → 507,004 (-0.7579%) | 425,183 → 421,311 (-0.9107%) |
| hash-map | retained | 100,000 | `populate` | 196 | 6,320,569,485 → 6,323,452,535 (+0.0456%) | 6,303,666,766 → 6,306,549,816 (+0.0457%) |
| hash-map | stable | 100,000 | `populate` | 196 | 6,460,523,445 → 6,463,406,495 (+0.0446%) | 6,443,550,132 → 6,446,433,182 (+0.0447%) |
| radix-map | retained | 100,000 | `populate` | 196 | 11,432,487,335 → 11,435,629,847 (+0.0275%) | 11,415,723,825 → 11,418,866,337 (+0.0275%) |
| radix-map | stable | 100,000 | `populate` | 196 | 12,219,367,522 → 12,222,698,777 (+0.0273%) | 12,202,560,692 → 12,205,891,947 (+0.0273%) |
| deque | retained | 100 | `truncate_front_budget32` | 1 | 188,428 → 188,672 (+0.1295%) | 102,957 → 103,201 (+0.2370%) |
| map | retained | 100,000 | `insert_new_single` | 1 | 692,686 → 692,686 (+0.0000%) | 606,912 → 606,912 (+0.0000%) |
| map | stable | 100,000 | `insert_new_single` | 1 | 625,396 → 625,396 (+0.0000%) | 539,283 → 539,283 (+0.0000%) |

All **368 Map cases** and **72 BloomFilter cases** are unchanged in both intervals, including the Map single lookup, insertion and population controls. The largest percentage win is 100-entry retained HashSet full clear (−2.7625% body / −2.8587% inner). The worst residual, 100-entry retained Deque truncate32, adds 244 instructions to each interval. At 100,000 entries, HashMap population adds 2,883,050 instructions per placement; RadixMap population adds 3,142,512 retained / 3,331,255 stable. [All 120 body-or-inner residuals](comparison/regressions.csv) and [all 1,140 instruction rows](comparison/instructions.csv) retain every operation, size, placement, absolute value and call count.

All observed committed memory metrics are unchanged: **69,264 operation-memory rows** and **496 population-memory rows**. Another 216 operation rows and four population rows have unavailable BloomFilter cardinality, retained as unavailable rather than zero. No metric was added or removed. [Operation memory](comparison/operation-memory.csv) and [population memory](comparison/population-memory.csv) include IC capacities and Store counters; these overlapping allocation views must not be summed. Before/after and maximum-observed message-boundary snapshots do not measure allocation traffic, transient peaks or dirty pages.

Body includes scoped access entry/finalization; inner excludes them. Both exclude Candid and host verification, and neither is a complete billed IC call. Read workloads execute inside updates with immutable Store access, not actual queries. Standalone gains are not additive with other candidates; any selected combination needs its own measurements.

This report uses the already-published comparison; no comparison or benchmark was rerun to generate it. Its receipt binds unchanged runner/protocol/fixture/catalog/runtime inputs to actual Wasms, source/compiler archives and cleanup evidence. The source guard closed before restoration. [Native validation](native.log) records 108 passing executions.

The author’s [tests manifest](../../../experiments/2026-10-17-round4/allocator/private-release/tests-manifest.json) describes **baseline plus tests only**. It is not the measured source composition. The [candidate identity](candidate.json) pins the actual source-plus-tests `pool.rs` SHA-256 `46846d5d45689649cca9e80e54f05735735464448d193a9a1b478780680e9935`; that composition was independently reconstructed before measurement. The frozen build/source receipts remain authoritative.

Evidence: [source patch](source.patch), [test patch](tests.patch), [completed receipt](completed.json), [raw candidate](../../../../bench/results/2026-10-17-040423/merged/api.json.gz), [raw control](../../../../bench/results/2026-10-17-032600/merged/api.json.gz), [matched receipt](comparison/summary.json), [repetition fields](comparison/repetition.csv), [independent review](../../../2026-10-17-round4-review.md).

Exact immutable input and output hashes:

| File | SHA-256 |
|---|---|
| [baseline.json](../baseline.json) | `edb1c491a08aaf47713bf2c3d61eac156cf0819e2da84806c289e57f3f47a359` |
| [api.json.gz](../../../../bench/results/2026-10-17-032600/merged/api.json.gz) | `6c3724528a6262fc1c2b573757bb3890197f02170b8ddafe08c229568fdcf55c` |
| [api.json.gz](../../../../bench/results/2026-10-17-040423/merged/api.json.gz) | `2f245e76eefa9eb92b77bc16754a84cae98116d073c472798ffc5cfcd858d6fd` |
| [candidate.json](candidate.json) | `acd0b522cb752dbcdda8df58a2f868f0e3866b7563e553eb915d1a3139a253a4` |
| [summary.json](comparison/summary.json) | `718280da4c98e74e6ee80d0fc1f98130dc059ea7f42de01d27cdc226a33b3f65` |
| [instructions.csv](comparison/instructions.csv) | `7dc2b09f5ba614e450756c492d4f6faddb3e32a5b520d4fd25c66bdc61aada1a` |
| [regressions.csv](comparison/regressions.csv) | `9065126077dcaeec4baf64400d1f1ea15040c2ac3809a7cb76a6b7f1f78c434b` |
| [population-memory.csv](comparison/population-memory.csv) | `6ffe464aff19d7f195e2d051d9440f6115cf883279c67c15f6cb5fae8bb4b08e` |
| [operation-memory.csv](comparison/operation-memory.csv) | `e6b1d6cee0341855909b42ad43f5153d52eb4a0e8ea7f5298ffd624f8980712c` |
| [native.log](native.log) | `1a0a8e788b99813d893aead404c540bd8ebc4b8591e34d058a9d1dc1060d79d9` |
