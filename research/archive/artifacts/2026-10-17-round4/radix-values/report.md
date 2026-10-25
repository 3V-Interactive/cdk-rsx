# Radix value traversal: standalone exploratory screen

Value-only traversal is substantially faster, while key and pair traversal regress. Against the accepted `032600` control, **36 cases improve, 168 are unchanged, and 102 regress** in both body and inner instructions. At 100,000 entries, `values_full` improves by 29.36% retained and 25.69% stable in body instructions. The worst body residual is 10,000-entry retained `keys_full`, up 2.5942%; its inner interval increases 2.6025%. Candidate selection remains open.

The candidate avoids materializing discarded result keys for value-only streams. Coverage is the complete RadixMap catalog, retained and stable, at sizes **100, 10,000 and 100,000**: six cohorts and 306 cases. Each candidate case has **one trial**, compared with the median of three control trials. Candidate repeatability is unestablished and its repetition fields remain null. This is an exploratory selected screen, not final combined qualification.

| Interval | Improved | Unchanged | Regressed |
|---|---:|---:|---:|
| Body | 36 | 168 | 102 |
| Inner | 36 | 168 | 102 |

Representative absolute instructions follow. Every displayed scan covers the full stated size within one update call; the single-hit cases perform one lookup. Negative changes are improvements.

| Placement | Size | Operation | Body control → candidate (change) | Inner control → candidate (change) |
|---|---:|---|---:|---:|
| retained | 100,000 | `values_full` | 335,488,190 → 236,988,192 (-29.360%) | 335,403,300 → 236,903,302 (-29.368%) |
| stable | 100,000 | `values_full` | 383,358,992 → 284,858,994 (-25.694%) | 383,273,752 → 284,773,754 (-25.700%) |
| retained | 100,000 | `values_try_next_full` | 334,687,554 → 235,987,558 (-29.490%) | 334,602,664 → 235,902,668 (-29.498%) |
| stable | 100,000 | `values_try_next_full` | 382,558,356 → 283,858,360 (-25.800%) | 382,473,116 → 283,773,120 (-25.806%) |
| retained | 100,000 | `iter_full` | 337,287,872 → 341,787,866 (+1.334%) | 337,202,982 → 341,702,976 (+1.335%) |
| stable | 100,000 | `iter_full` | 385,158,674 → 389,658,668 (+1.168%) | 385,073,434 → 389,573,428 (+1.169%) |
| retained | 100,000 | `try_next_full` | 334,687,439 → 340,187,429 (+1.643%) | 334,602,549 → 340,102,539 (+1.644%) |
| stable | 100,000 | `try_next_full` | 382,558,241 → 388,058,231 (+1.438%) | 382,473,001 → 387,972,991 (+1.438%) |
| retained | 100,000 | `keys_full` | 286,588,189 → 293,488,187 (+2.408%) | 286,503,299 → 293,403,297 (+2.408%) |
| stable | 100,000 | `keys_full` | 304,314,561 → 311,214,559 (+2.267%) | 304,229,321 → 311,129,319 (+2.268%) |
| retained | 100,000 | `get_hit_single` | 339,257 → 339,257 (+0.000%) | 254,367 → 254,367 (+0.000%) |
| stable | 100,000 | `get_hit_single` | 188,473 → 188,473 (+0.000%) | 103,233 → 103,233 (+0.000%) |
| retained | 10,000 | `keys_full` | 26,597,533 → 27,287,531 (+2.594%) | 26,512,643 → 27,202,641 (+2.603%) |
| stable | 10,000 | `keys_full` | 28,454,515 → 29,144,513 (+2.425%) | 28,369,275 → 29,059,273 (+2.432%) |

The 100,000-entry pair scan `iter_full` regresses 1.3342% retained / 1.1683% stable in body instructions; the `try_next_full` path regresses 1.6433% / 1.4377%. Key scans regress too, as the table shows. The 100,000-entry single and batch32 lookup cases and single new insertion remain unchanged. Bounded full clearing saves 900,000 measured instructions across 98 calls in each placement (about 0.005%). [All 102 body-or-inner residuals](comparison/regressions.csv) preserve absolute before/after values, deltas, size, placement and operation; [all 306 instruction rows](comparison/instructions.csv) include unchanged cases and exact counts.

All [120 population-memory metrics](comparison/population-memory.csv) and [18,360 operation-memory metrics](comparison/operation-memory.csv) are unchanged; no metric is missing, added or removed. These committed before/after and maximum-observed message-boundary snapshots do not measure temporary allocation traffic, transient peaks or dirty pages. Unchanged committed memory does not imply unchanged transient key allocations. Store allocation figures overlap IC Wasm/stable capacities and must not be summed.

Body includes scoped access entry/finalization; inner excludes them. Both exclude Candid and host verification, and neither is a complete billed IC call. Read workloads execute inside updates with immutable Store access, not actual query execution. Ordinary scalar values are measured here; no variable-width or cross-collection speed claim follows.

This report uses the already-published strict comparison; no comparison or benchmark was rerun to generate it. The frozen runner, protocol, timed fixture, catalog, runtime, actual Wasms, source/compiler archives and cleanup evidence are retained in its receipt. The source guard closed before the candidate was removed from the working tree.

Evidence: [candidate identity](candidate.json), [source patch](candidate.patch), [44 native passing executions](native.log), [completed receipt](completed.json), [raw candidate](../../../../bench/results/2026-10-17-034452/merged/api.json.gz), [raw control](../../../../bench/results/2026-10-17-032600/merged/api.json.gz), [matched receipt](comparison/summary.json), [repetition fields](comparison/repetition.csv), [independent review](../../../2026-10-17-round4-review.md).

Exact immutable input and output hashes:

| File | SHA-256 |
|---|---|
| [baseline.json](../baseline.json) | `edb1c491a08aaf47713bf2c3d61eac156cf0819e2da84806c289e57f3f47a359` |
| [api.json.gz](../../../../bench/results/2026-10-17-032600/merged/api.json.gz) | `6c3724528a6262fc1c2b573757bb3890197f02170b8ddafe08c229568fdcf55c` |
| [api.json.gz](../../../../bench/results/2026-10-17-034452/merged/api.json.gz) | `a034af7bd7f8d7bff9a8d1e98168b04940c1f006b4d658757a3d7cee576a4e6a` |
| [candidate.json](candidate.json) | `9c15c1207f329be5e1649e1b01cea1e687c7471488d2c0f3a2805ab7cc9056b9` |
| [summary.json](comparison/summary.json) | `a010c020458a261d332ec0a910884ad368309d925f6692c55e97ce8b21029a0a` |
| [instructions.csv](comparison/instructions.csv) | `3456e55597b60cea18d871355fd951e18cb741232797d7e29cecd19f5ac382c2` |
| [regressions.csv](comparison/regressions.csv) | `8be3a13866ce48041f2402a22fdeb0a7cd5848fdc02d9f8a310f2fff625264d0` |
| [population-memory.csv](comparison/population-memory.csv) | `aa04dd3d7608b029cf41f593889c807189884fb51547193f4e5831199407da9a` |
| [operation-memory.csv](comparison/operation-memory.csv) | `9e32afd037787dcb5dd71e08088198db4f5322917deed0486e93a3bc63912539` |
