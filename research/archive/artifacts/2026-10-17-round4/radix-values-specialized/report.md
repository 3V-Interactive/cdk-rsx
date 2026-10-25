# Specialized Radix value traversal: standalone exploratory screen

This successor is **provisionally selected, pending independent evidence audit and final combined qualification**. It improves 18 cases, leaves 288 unchanged and has no measured body-or-inner regressions against the accepted `032600` control. At 100,000 entries, `values_full` improves **29.48% retained / 25.80% stable** in body instructions. Key and pair controls return to exact control costs, removing the regressions of the earlier keyless candidate.

Compile-time specialization avoids cloning a discarded result key on value-only traversal while retaining the working traversal key and the ordinary key/pair paths. Coverage is the complete RadixMap catalog at sizes 100, 10,000 and 100,000, in both placements: six cohorts and 306 cases. Each candidate case has one trial versus the median of three control trials; candidate repeatability remains unestablished/null. These standalone numbers are not additive with the separate inline-value candidate and do not establish final combined performance.

| Interval | Improved | Unchanged | Regressed |
|---|---:|---:|---:|
| Body | 18 | 288 | 0 |
| Inner | 18 | 288 | 0 |

The measured improvements are exactly the three value traversal operations at all three sizes in both placements. Every displayed value scan visits the full stated number of entries within one update call. Negative changes are improvements.

| Placement | Size | Operation | Body control → specialized (change) | Inner control → specialized (change) |
|---|---:|---|---:|---:|
| retained | 100 | `values_full` | 482,311 → 405,911 (-15.840%) | 397,421 → 321,021 (-19.224%) |
| stable | 100 | `values_full` | 534,825 → 458,425 (-14.285%) | 449,585 → 373,185 (-16.993%) |
| retained | 10,000 | `values_full` | 31,487,534 → 23,847,574 (-24.263%) | 31,402,644 → 23,762,684 (-24.329%) |
| stable | 10,000 | `values_full` | 36,358,788 → 28,718,828 (-21.013%) | 36,273,548 → 28,633,588 (-21.062%) |
| retained | 100,000 | `values_full` | 335,488,190 → 236,588,583 (-29.479%) | 335,403,300 → 236,503,693 (-29.487%) |
| stable | 100,000 | `values_full` | 383,358,992 → 284,459,385 (-25.798%) | 383,273,752 → 284,374,145 (-25.804%) |
| retained | 100,000 | `cursor_values_full` | 335,488,030 → 236,588,423 (-29.479%) | 335,403,140 → 236,503,533 (-29.487%) |
| stable | 100,000 | `cursor_values_full` | 383,358,832 → 284,459,225 (-25.798%) | 383,273,592 → 284,373,985 (-25.804%) |
| retained | 100,000 | `values_try_next_full` | 334,687,554 → 235,987,947 (-29.490%) | 334,602,664 → 235,903,057 (-29.498%) |
| stable | 100,000 | `values_try_next_full` | 382,558,356 → 283,858,749 (-25.800%) | 382,473,116 → 283,773,509 (-25.806%) |

The [original keyless screen](../radix-values/report.md) had 36 wins, 168 unchanged cases and **102 regressions** in both intervals. Its value gains came with slower key and pair traversal. The following exact controls show the specialized successor eliminating those losses; each scan is one call, and all three columns refer to independently measured standalone candidates on the same control. Cells are **body / inner instructions**.

| Placement | Size | Operation | Control | Original keyless | Specialized |
|---|---:|---|---:|---:|---:|
| retained | 10,000 | `keys_full` | 26,597,533 / 26,512,643 | 27,287,531 / 27,202,641 | 26,597,533 / 26,512,643 |
| stable | 10,000 | `keys_full` | 28,454,515 / 28,369,275 | 29,144,513 / 29,059,273 | 28,454,515 / 28,369,275 |
| retained | 100,000 | `iter_full` | 337,287,872 / 337,202,982 | 341,787,866 / 341,702,976 | 337,287,872 / 337,202,982 |
| stable | 100,000 | `iter_full` | 385,158,674 / 385,073,434 | 389,658,668 / 389,573,428 | 385,158,674 / 385,073,434 |
| retained | 100,000 | `try_next_full` | 334,687,439 / 334,602,549 | 340,187,429 / 340,102,539 | 334,687,439 / 334,602,549 |
| stable | 100,000 | `try_next_full` | 382,558,241 / 382,473,001 | 388,058,231 / 387,972,991 | 382,558,241 / 382,473,001 |

All 288 non-value-traversal cases are unchanged, including lookup, insertion, population, clear, keys and pair iteration. [All 306 instruction rows](comparison/instructions.csv) and the [empty residual catalog](comparison/regressions.csv) preserve that finite measured scope; the earlier candidate and its [102 residuals](../radix-values/comparison/regressions.csv) remain separate historical evidence.

All [120 population-memory rows](comparison/population-memory.csv) and [18,360 operation-memory rows](comparison/operation-memory.csv) are unchanged. No metric is missing, added or removed. This includes IC capacities and Store counters, whose overlapping figures must not be summed. Committed before/after and maximum-observed message-boundary snapshots do not measure transient key-clone allocation traffic, transient peaks or dirty pages. Unchanged committed memory does not mean the value-only iterator performs the same transient allocations.

Body includes scoped access entry/finalization; inner excludes them. Both exclude Candid and host verification, and neither is a complete billed IC call. Read workloads execute inside updates with immutable Store access, not actual queries. This ordinary scalar fixture does not establish variable-width value performance.

This report uses the already-published comparisons; no comparison or benchmark was rerun to generate it. The successor receipt binds unchanged runner/protocol/fixture/catalog/runtime inputs to actual Wasms, source/compiler archives and cleanup evidence. The source guard closed before restoration. [Native validation](native.log) records 44 passing executions and does not replace final combined IC qualification.

Evidence: [candidate identity](candidate.json), [source and tests](candidate.patch), [completed receipt](completed.json), [raw successor](../../../../bench/results/2026-10-17-035920/merged/api.json.gz), [raw control](../../../../bench/results/2026-10-17-032600/merged/api.json.gz), [matched receipt](comparison/summary.json), [repetition fields](comparison/repetition.csv), [independent review](../../../2026-10-17-round4-review.md).

Exact immutable input and output hashes:

| File | SHA-256 |
|---|---|
| [baseline.json](../baseline.json) | `edb1c491a08aaf47713bf2c3d61eac156cf0819e2da84806c289e57f3f47a359` |
| [api.json.gz](../../../../bench/results/2026-10-17-032600/merged/api.json.gz) | `6c3724528a6262fc1c2b573757bb3890197f02170b8ddafe08c229568fdcf55c` |
| [api.json.gz](../../../../bench/results/2026-10-17-035920/merged/api.json.gz) | `8f6d1cece2a1387343bbfed393516afbc3035badd471efff4cf375db47e958f9` |
| [candidate.json](candidate.json) | `29cef3aa9fe62f885c9f70a4a140960827bccae6717bd9721ab00aa57c8b5d9d` |
| [summary.json](comparison/summary.json) | `5ec76c535f15a6d50835631b68212b41d5bef165aa0549de5c792bf3130e6764` |
| [instructions.csv](comparison/instructions.csv) | `b1ac7857e9fdea7c6c1c5ce490c2bd3b12605d940fb9f365316099d8c3ca75c0` |
| [regressions.csv](comparison/regressions.csv) | `524919e0a250056a0f6b907077ec670356ed5d89ed18b9aaa4ec903e2f0ebc98` |
| [population-memory.csv](comparison/population-memory.csv) | `aa04dd3d7608b029cf41f593889c807189884fb51547193f4e5831199407da9a` |
| [operation-memory.csv](comparison/operation-memory.csv) | `9e32afd037787dcb5dd71e08088198db4f5322917deed0486e93a3bc63912539` |
| [instructions.csv](../radix-values/comparison/instructions.csv) | `3456e55597b60cea18d871355fd951e18cb741232797d7e29cecd19f5ac382c2` |
| [native.log](native.log) | `2f0bc36cc654325e3bee053b8530f8ee65ae3e5a2c92547e18da842a3ad2f15c` |
