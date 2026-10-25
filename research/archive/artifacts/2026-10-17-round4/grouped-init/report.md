# Grouped initialization: rejected standalone screen

This candidate is **rejected for this round**: its small measured gains do not justify the added public API and adapters. Against the accepted `032600` control, **42 cases improve, 1,232 are unchanged and 30 regress** in both body and inner instructions. The largest body improvement is 0.05218%; the largest body regression is 0.00218%. The 100,000-entry Map single-new-insert cases are unchanged. Source and evidence remain available for a future wide-value investigation; this screen does not establish that workload’s performance.

Coverage is the complete selected catalogs for Map, NodeStore, RadixMap, HashMap, Deque, RTree, Blob and BloomFilter at sizes **100 and 100,000**, in both placements: 32 cohorts and 1,304 cases. Each candidate case has **one trial**, compared with the median of three control trials. Candidate repeatability is unestablished and its repetition fields are null. This is an exploratory selected screen, not final combined qualification.

| Interval | Improved | Unchanged | Regressed |
|---|---:|---:|---:|
| Body | 42 | 1,232 | 30 |
| Inner | 42 | 1,232 | 30 |

Representative absolute instructions follow. Values are totals across the stated calls; negative changes are improvements.

| Collection | Placement | Size | Operation | Calls | Body control → candidate (change) | Inner control → candidate (change) |
|---|---|---:|---|---:|---:|---:|
| map | retained | 100,000 | `populate` | 196 | 6,908,786,401 → 6,907,093,506 (-0.02450%) | 6,891,729,293 → 6,890,036,398 (-0.02456%) |
| map | stable | 100,000 | `populate` | 196 | 7,727,793,970 → 7,726,154,835 (-0.02121%) | 7,710,667,025 → 7,709,027,890 (-0.02126%) |
| node-store | retained | 100,000 | `populate` | 196 | 5,524,614,719 → 5,522,253,086 (-0.04275%) | 5,507,790,147 → 5,505,428,514 (-0.04288%) |
| node-store | stable | 100,000 | `populate` | 196 | 6,562,091,742 → 6,559,805,109 (-0.03485%) | 6,545,212,552 → 6,542,925,919 (-0.03494%) |
| map | retained | 100,000 | `insert_new_single` | 1 | 692,686 → 692,686 (+0.00000%) | 606,912 → 606,912 (+0.00000%) |
| map | stable | 100,000 | `insert_new_single` | 1 | 625,396 → 625,396 (+0.00000%) | 539,283 → 539,283 (+0.00000%) |
| node-store | retained | 100,000 | `insert-single` | 1 | 854,920 → 854,542 (-0.04421%) | 768,487 → 768,109 (-0.04919%) |
| node-store | stable | 100,000 | `insert-single` | 1 | 952,807 → 952,441 (-0.03841%) | 866,014 → 865,648 (-0.04226%) |
| map | retained | 100 | `filter_map_into_all_bounded1024` | 1 | 2,523,816 → 2,522,499 (-0.05218%) | 2,438,042 → 2,436,725 (-0.05402%) |
| map | retained | 100 | `clear_all_bounded1024` | 1 | 2,341,571 → 2,341,622 (+0.00218%) | 2,255,797 → 2,255,848 (+0.00226%) |
| map | stable | 100 | `clear_all_bounded1024` | 1 | 2,604,955 → 2,605,006 (+0.00196%) | 2,518,842 → 2,518,893 (+0.00202%) |
| map | retained | 100,000 | `clear_all_bounded1024` | 98 | 5,551,155,149 → 5,551,253,588 (+0.00177%) | 5,542,749,297 → 5,542,847,736 (+0.00178%) |
| map | stable | 100,000 | `clear_all_bounded1024` | 98 | 6,132,845,335 → 6,132,943,774 (+0.00161%) | 6,124,406,261 → 6,124,504,700 (+0.00161%) |

At 100,000 entries, population improves by only 0.02450% retained / 0.02121% stable for Map and 0.04275% / 0.03485% for NodeStore. The other six selected families’ population cases are unchanged. [All 30 body-or-inner residuals](comparison/regressions.csv) preserve absolute before/after instructions, deltas, operation, size and placement; [all 1,304 instruction rows](comparison/instructions.csv) include the unchanged cases.

All observed committed memory metrics are unchanged: **79,104 operation-memory rows** and **656 population-memory rows**. Another 216 operation rows and four population rows have unavailable BloomFilter cardinality; these remain unavailable, not zero. No metric was added or removed. [Operation memory](comparison/operation-memory.csv) and [population memory](comparison/population-memory.csv) include IC capacities and Store counters. Before/after and maximum-observed message-boundary snapshots do not measure allocation traffic, transient peaks or dirty pages; allocation figures overlap capacities and must not be summed.

The native Store-author diagnostic does show less backing work for initialized grouped publication: **two fewer reads / 65 bytes and two fewer writes / 1,544 bytes**, summed across the retained and stable backings. The stable case removes one write from each backing. This is a backing-operation count in a controlled native fixture, not full SDK execution or an attribution of IC instruction charges. It does not imply an 80,000-instruction saving. The actual IC gains above remain very small. [Native tests and diagnostic](native.log) record 174 passing executions; the separate [locality check](locality-check.log) also passes.

Body includes scoped access entry/finalization; inner excludes them. Both exclude Candid and host verification, and neither is a complete billed IC call. Read workloads execute inside updates with immutable Store access, not actual query execution. RTree full paged loops stay within one update with an in-memory cursor; they do not measure client pagination across messages.

This report uses the already-published strict comparison; no comparison or benchmark was rerun to generate it. Its receipt binds the unchanged runner, protocol, timed fixture, catalog and runtime to actual Wasms, source/compiler archives and worker cleanup. The source guard closed before the candidate was removed from the working tree. Independent numeric/provenance review passed; rejection is a performance and API-complexity decision.

Evidence: [candidate identity](candidate.json), [source patch](source.patch), [test patch](tests.patch), [completed receipt](completed.json), [raw candidate](../../../../bench/results/2026-10-17-034758/merged/api.json.gz), [raw control](../../../../bench/results/2026-10-17-032600/merged/api.json.gz), [matched receipt](comparison/summary.json), [repetition fields](comparison/repetition.csv), [independent review](../../../2026-10-17-round4-review.md).

Exact immutable input and output hashes:

| File | SHA-256 |
|---|---|
| [baseline.json](../baseline.json) | `edb1c491a08aaf47713bf2c3d61eac156cf0819e2da84806c289e57f3f47a359` |
| [api.json.gz](../../../../bench/results/2026-10-17-032600/merged/api.json.gz) | `6c3724528a6262fc1c2b573757bb3890197f02170b8ddafe08c229568fdcf55c` |
| [api.json.gz](../../../../bench/results/2026-10-17-034758/merged/api.json.gz) | `15981eef6601ba85d2de0c6d31e30dcc2fb6171e1985f6760c1bfda457ac6cf3` |
| [candidate.json](candidate.json) | `222cde153e71a9db1c019749b4ba43bf8ed8a44f2b95fc2dbecd4b457eecc73f` |
| [summary.json](comparison/summary.json) | `ce6a1f03e3b6dac2879d41b6ad66946e7bbe0bff06f6dc72c217479e7ee2f95f` |
| [instructions.csv](comparison/instructions.csv) | `ca3e236dccf7d32e67f772f2eacee0ce647efaca08d03a2c62f22839b65827d1` |
| [regressions.csv](comparison/regressions.csv) | `a4b3c94d19fc133c949279761a1206faedecf0aa76f032a63fa780523196dddb` |
| [population-memory.csv](comparison/population-memory.csv) | `42dc6f12ae7c8563d89b37ade128fd6b95b921c40dfb64a2e48daa03a238f150` |
| [operation-memory.csv](comparison/operation-memory.csv) | `c4cc508d14e9bdf93c205530097d81c5d9e31192e4d8f751df32bb9014749063` |
| [native.log](native.log) | `4b80860e9609cfcf82f190c65d6eda94c4ffa40bab49970135d243d74350ff06` |
| [locality-check.log](locality-check.log) | `758740fecb5423af79a47b5f5701c69cadc8a447681412abab8ea6b27bad0489` |
