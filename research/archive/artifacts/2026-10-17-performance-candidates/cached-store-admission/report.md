# cached-store-admission

**10-cohort EXPLORATORY one-trial screen; not a full suite or merged publication.** Composition: **cached Store plus Actor admission; incremental against cached-store**. SDK cached Store and Actor admission only; allocator and Map algorithms unchanged Base commit: `acbb2d7b46bbf7d06575b63801cc26e57fffd836`.

The gate has 548 cases and 548 verified samples. Its counter/memory repetition is unestablished: this is a single-trial screen. The independent Map point matrix uses three trials per case. These subsets do not establish a full-suite result.

Body includes root admission/finalization; inner covers service/collection work. They are separate measured intervals, not whole IC-call instruction totals. Batch rows are totals for their declared batch.

| Gate reference | Candidate / reference trials | Body improved / regressed / unchanged | Inner improved / regressed / unchanged |
|---|---:|---:|---:|
| baseline | 1 / 3 | 534 / 14 / 0 | 528 / 20 / 0 |
| previous-candidate | 1 / 1 | 529 / 19 / 0 | 528 / 20 / 0 |

Baseline deltas describe the complete candidate composition; previous-candidate deltas isolate the step from that recorded checkpoint. Cohort profiles can differ between candidates, so their row counts are not an application speedup.

## Map points against baseline (100,000 entries)

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100,000 | insert-new position median | 667,714 | 657,057 | -10,657 | 572,537 | 571,592 | -945 |
| map / retained | 100,000 | lookup-hit position median | 395,563 | 387,993 | -7,570 | 303,422 | 302,358 | -1,064 |
| map / retained | 100,000 | lookup-miss position median | 357,691 | 350,121 | -7,570 | 265,550 | 264,486 | -1,064 |
| map / stable | 100,000 | insert-new position median | 717,382 | 706,617 | -10,765 | 621,995 | 621,050 | -945 |
| map / stable | 100,000 | lookup-hit position median | 288,970.5 | 281,292.5 | -7,678 | 196,371.5 | 195,307.5 | -1,064 |
| map / stable | 100,000 | lookup-miss position median | 291,168 | 283,490 | -7,678 | 198,569 | 197,505 | -1,064 |

Tail, historical split candidate and batch totals

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100,000 | insert-new-batch32-append | 3,210,716 | 3,200,276 | -10,440 | 3,115,550 | 3,114,822 | -728 |
| map / retained | 100,000 | insert-new-batch32-neighbor | 3,583,277 | 3,572,837 | -10,440 | 3,488,111 | 3,487,383 | -728 |
| map / retained | 100,000 | insert-new-batch32-scatter | 11,044,213 | 11,033,773 | -10,440 | 10,949,047 | 10,948,319 | -728 |
| map / retained | 100,000 | insert-new-rank-99999 | 630,897 | 620,240 | -10,657 | 535,720 | 534,775 | -945 |
| map / retained | 100,000 | insert-new-split-candidate-rank-325 | 1,095,804 | 1,085,147 | -10,657 | 1,000,627 | 999,682 | -945 |
| map / stable | 100,000 | insert-new-batch32-append | 3,728,702 | 3,718,201 | -10,501 | 3,633,326 | 3,632,645 | -681 |
| map / stable | 100,000 | insert-new-batch32-neighbor | 4,105,929 | 4,095,428 | -10,501 | 4,010,553 | 4,009,872 | -681 |
| map / stable | 100,000 | insert-new-batch32-scatter | 10,604,180 | 10,593,679 | -10,501 | 10,508,804 | 10,508,123 | -681 |
| map / stable | 100,000 | insert-new-rank-99999 | 723,700 | 712,935 | -10,765 | 628,313 | 627,368 | -945 |
| map / stable | 100,000 | insert-new-split-candidate-rank-325 | 1,270,584 | 1,259,819 | -10,765 | 1,175,197 | 1,174,252 | -945 |

All point regressions in either interval

No rows regress in either measured interval.

## Incremental Map points against previous candidate

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100,000 | insert-new position median | 660,404 | 657,057 | -3,347 | 572,537 | 571,592 | -945 |
| map / retained | 100,000 | lookup-hit position median | 391,569 | 387,993 | -3,576 | 303,422 | 302,358 | -1,064 |
| map / retained | 100,000 | lookup-miss position median | 353,697 | 350,121 | -3,576 | 265,550 | 264,486 | -1,064 |
| map / stable | 100,000 | insert-new position median | 709,964 | 706,617 | -3,347 | 621,995 | 621,050 | -945 |
| map / stable | 100,000 | lookup-hit position median | 284,868.5 | 281,292.5 | -3,576 | 196,371.5 | 195,307.5 | -1,064 |
| map / stable | 100,000 | lookup-miss position median | 287,066 | 283,490 | -3,576 | 198,569 | 197,505 | -1,064 |

Tail, historical split candidate and batch totals

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100,000 | insert-new-batch32-append | 3,203,406 | 3,200,276 | -3,130 | 3,115,550 | 3,114,822 | -728 |
| map / retained | 100,000 | insert-new-batch32-neighbor | 3,575,967 | 3,572,837 | -3,130 | 3,488,111 | 3,487,383 | -728 |
| map / retained | 100,000 | insert-new-batch32-scatter | 11,036,903 | 11,033,773 | -3,130 | 10,949,047 | 10,948,319 | -728 |
| map / retained | 100,000 | insert-new-rank-99999 | 623,587 | 620,240 | -3,347 | 535,720 | 534,775 | -945 |
| map / retained | 100,000 | insert-new-split-candidate-rank-325 | 1,088,494 | 1,085,147 | -3,347 | 1,000,627 | 999,682 | -945 |
| map / stable | 100,000 | insert-new-batch32-append | 3,721,284 | 3,718,201 | -3,083 | 3,633,326 | 3,632,645 | -681 |
| map / stable | 100,000 | insert-new-batch32-neighbor | 4,098,511 | 4,095,428 | -3,083 | 4,010,553 | 4,009,872 | -681 |
| map / stable | 100,000 | insert-new-batch32-scatter | 10,596,762 | 10,593,679 | -3,083 | 10,508,804 | 10,508,123 | -681 |
| map / stable | 100,000 | insert-new-rank-99999 | 716,282 | 712,935 | -3,347 | 628,313 | 627,368 | -945 |
| map / stable | 100,000 | insert-new-split-candidate-rank-325 | 1,263,166 | 1,259,819 | -3,347 | 1,175,197 | 1,174,252 | -945 |

All point regressions in either interval

No rows regress in either measured interval.

## All gate regressions against baseline in either interval

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| node-store / retained | 10,000 | edit-batch | 4,244,772 | 4,238,813 | -5,959 | 4,148,973 | 4,152,733 | 3,760 |
| node-store / retained | 10,000 | insert-batch | 2,691,067 | 2,741,899 | 50,832 | 2,595,146 | 2,655,818 | 60,672 |
| node-store / stable | 10,000 | insert-batch | 3,254,006 | 3,273,415 | 19,409 | 3,157,745 | 3,186,860 | 29,115 |
| node-store / retained | 10,000 | populate | 599,862,397 | 601,044,464 | 1,182,067 | 597,952,211 | 599,326,599 | 1,374,388 |
| node-store / stable | 10,000 | remove-single | 1,537,855 | 1,528,326 | -9,529 | 1,441,704 | 1,442,014 | 310 |
| node-store / retained | 10,000 | scan-after-removed | 575,271 | 582,730 | 7,459 | 482,822 | 496,776 | 13,954 |
| node-store / stable | 10,000 | scan-after-removed | 601,489 | 603,998 | 2,509 | 508,948 | 517,684 | 8,736 |
| node-store / retained | 10,000 | scan-middle | 490,676 | 495,463 | 4,787 | 398,097 | 409,520 | 11,423 |
| node-store / retained | 10,000 | scan-pages-32 | 17,760,320 | 17,757,270 | -3,050 | 17,667,741 | 17,671,213 | 3,472 |
| node-store / stable | 10,000 | scan-prefix | 429,334 | 425,655 | -3,679 | 336,545 | 339,474 | 2,929 |
| node-store / retained | 100,000 | edit-batch | 12,325,785 | 12,327,107 | 1,322 | 12,230,016 | 12,241,027 | 11,011 |
| node-store / retained | 100,000 | insert-batch | 2,642,865 | 2,689,181 | 46,316 | 2,546,843 | 2,603,005 | 56,162 |
| node-store / retained | 100,000 | insert-single | 938,724 | 936,033 | -2,691 | 842,575 | 849,628 | 7,053 |
| node-store / retained | 100,000 | populate | 6,158,645,963 | 6,182,474,027 | 23,828,064 | 6,139,919,426 | 6,165,648,768 | 25,729,342 |
| node-store / retained | 100,000 | remove-batch | 36,500,076 | 36,829,363 | 329,287 | 36,404,307 | 36,743,283 | 338,976 |
| node-store / retained | 100,000 | remove-single | 2,150,264 | 2,143,457 | -6,807 | 2,054,472 | 2,057,377 | 2,905 |
| node-store / retained | 100,000 | scan-middle | 567,148 | 573,786 | 6,638 | 474,817 | 487,837 | 13,020 |
| node-store / retained | 100,000 | scan-pages-256 | 132,730,352 | 133,950,234 | 1,219,882 | 132,637,793 | 133,864,171 | 1,226,378 |
| node-store / retained | 100,000 | scan-pages-32 | 174,333,589 | 175,944,872 | 1,611,283 | 174,241,030 | 175,858,809 | 1,617,779 |
| node-store / stable | 100,000 | scan-pages-32 | 229,110,649 | 229,127,647 | 16,998 | 229,017,613 | 229,041,238 | 23,625 |

## All gate regressions against previous-candidate in either interval

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| node-store / retained | 10,000 | edit-batch | 4,237,462 | 4,238,813 | 1,351 | 4,148,973 | 4,152,733 | 3,760 |
| node-store / retained | 10,000 | insert-batch | 2,683,757 | 2,741,899 | 58,142 | 2,595,146 | 2,655,818 | 60,672 |
| node-store / stable | 10,000 | insert-batch | 3,246,588 | 3,273,415 | 26,827 | 3,157,745 | 3,186,860 | 29,115 |
| node-store / retained | 10,000 | populate | 599,716,197 | 601,044,464 | 1,328,267 | 597,952,211 | 599,326,599 | 1,374,388 |
| node-store / stable | 10,000 | remove-single | 1,530,437 | 1,528,326 | -2,111 | 1,441,704 | 1,442,014 | 310 |
| node-store / retained | 10,000 | scan-after-removed | 571,277 | 582,730 | 11,453 | 482,822 | 496,776 | 13,954 |
| node-store / stable | 10,000 | scan-after-removed | 597,387 | 603,998 | 6,611 | 508,948 | 517,684 | 8,736 |
| node-store / retained | 10,000 | scan-middle | 486,682 | 495,463 | 8,781 | 398,097 | 409,520 | 11,423 |
| node-store / retained | 10,000 | scan-pages-32 | 17,756,326 | 17,757,270 | 944 | 17,667,741 | 17,671,213 | 3,472 |
| node-store / stable | 10,000 | scan-prefix | 425,232 | 425,655 | 423 | 336,545 | 339,474 | 2,929 |
| node-store / retained | 100,000 | edit-batch | 12,318,475 | 12,327,107 | 8,632 | 12,230,016 | 12,241,027 | 11,011 |
| node-store / retained | 100,000 | insert-batch | 2,635,555 | 2,689,181 | 53,626 | 2,546,843 | 2,603,005 | 56,162 |
| node-store / retained | 100,000 | insert-single | 931,414 | 936,033 | 4,619 | 842,575 | 849,628 | 7,053 |
| node-store / retained | 100,000 | populate | 6,157,213,203 | 6,182,474,027 | 25,260,824 | 6,139,919,426 | 6,165,648,768 | 25,729,342 |
| node-store / retained | 100,000 | remove-batch | 36,492,766 | 36,829,363 | 336,597 | 36,404,307 | 36,743,283 | 338,976 |
| node-store / retained | 100,000 | remove-single | 2,142,954 | 2,143,457 | 503 | 2,054,472 | 2,057,377 | 2,905 |
| node-store / retained | 100,000 | scan-middle | 563,154 | 573,786 | 10,632 | 474,817 | 487,837 | 13,020 |
| node-store / retained | 100,000 | scan-pages-256 | 132,726,358 | 133,950,234 | 1,223,876 | 132,637,793 | 133,864,171 | 1,226,378 |
| node-store / retained | 100,000 | scan-pages-32 | 174,329,595 | 175,944,872 | 1,615,277 | 174,241,030 | 175,858,809 | 1,617,779 |
| node-store / stable | 100,000 | scan-pages-32 | 229,106,547 | 229,127,647 | 21,100 | 229,017,613 | 229,041,238 | 23,625 |

## Population memory

Store committed allocation counters and IC Wasm/stable capacities overlap; do not add them together. They do not measure temporary peaks or dirty pages.

380 population-memory comparison rows are unchanged. All metrics and trial counts remain in the CSV.

## Exact inputs

- [summary.json](../../../../bench/results/2026-10-17-cached-store-admission/comparison/summary.json) — `23f3a7ffefd76eae4271aa81890f4986bb95a290b781cebca83414950697e706`
- [instructions.csv](../../../../bench/results/2026-10-17-cached-store-admission/comparison/instructions.csv) — `707d1591d4500a003e33723d765102b71711ebbdf1d087cb644b90c2e34dfe8e`
- [population-memory.csv](../../../../bench/results/2026-10-17-cached-store-admission/comparison/population-memory.csv) — `20116f9e11f4267007c38562bcf2e69fb1cbe5dfba16553b88403ecc1378f9f5`
- [journal-cleanup.json](../../../../bench/results/2026-10-17-cached-store-admission/comparison/journal-cleanup.json) — `1eb6456439422760c1787c57f94cdfeebc81137af402216cf519974cb5e175e3`
- [plan.json](../../../../bench/results/2026-10-17-cached-store-admission/plan.json) — `0854351800e08bf45931cc2206061f5a463ac5c0278037bd10c97aa9bb8c94fd`
- [execution.json](../../../../bench/results/2026-10-17-cached-store-admission/execution.json) — `aeefc8cc56e4816d5b0a4061f864d546d7f0bf1f272a5dc10cf55da690027159`
- [candidate-run.json](../../../../bench/results/2026-10-17-cached-store-admission/candidate-run.json) — `c7062436fddb3efeb84484961cfacea7469a33ba8fb3a92eff267bad1580d683`
- [source-manifest.json](../../../../bench/results/2026-10-17-cached-store-admission/source-manifest.json) — `3fb1079aa59de8593ca3553c5026256444f076ab96e705e2e67aa1dc366ede9f`
- [compiler-input-audit.json](../../../../bench/results/2026-10-17-cached-store-admission/compiler-input-audit.json) — `7d85066631ff08acf57765077f0451a1368a0457626aaec295541360bb029e4d`
- [candidate.json](../../../../bench/results/2026-10-17-cached-store-admission/candidate-inputs/candidate.json) — `da9a1744b5eeb15f253e296b9c8dbfd9a8b30962b7f9145968b9e443addff81a`
- [points-comparison.json](points-comparison.json) — `a9597413ff547e7311f9a5b06e6033b5bd469ad38d9361736537cd33ed886b1e`
- [points-comparison.json](immediate/points-comparison.json) — `14b6e096011ae8bb8b86cf1733eee740ab79eba9af25f26052fea65050952ad5`
- [api.json](../../../../bench/results/2026-10-16-234007/merged/api.json) — `6b668a6e91faf728c38b9823c402f00232a2fa6426ca0c048b59a923c6e2d505`
- [summary.json](../../../../bench/results/2026-10-17-cached-store/comparison/summary.json) — `1f1955e242b740a9add0a80dbc6c5ad1468a04efb61abea20b0163b18ccf8a7b`
- [results.json](../../2026-10-16-compact-private-access/points-candidate/new-retained/results.json) — `981d51e763e661c8ec420162c77b81a5022d69a7a66afd4f6bba9e5cf241c815`
- [results.json](points/new-retained/results.json) — `3b5b68d5a2be45f6a81ed087c2cf4048153aa28c1510d790f98871c534ca47f5`
- [results.json](../../2026-10-16-compact-private-access/points-candidate/new-stable/results.json) — `332b05bc23df136599b2b610c879fa2e75591f4093ce5f34cbbd6b30ac5a1e59`
- [results.json](points/new-stable/results.json) — `7911243f3633725d0f8342530624c81614a55e333c983ef095ea85c4db8135b8`
- [results.json](../cached-store/points/new-retained/results.json) — `cc928243b750dbbe4479f9bc4701559ba8e60708f07ea367f922b338bab3e418`
- [results.json](../cached-store/points/new-stable/results.json) — `3585739ff72f81d5e2200b4a4b37a7569fa681063d3c16e55c430f4d4323d009`

Report helper SHA-256: `5749dd033aac462667e9b43d7a6041f2609c78eaedba3439c2b48468de2f5f67`. Raw measurements and frozen candidate identity were read only.
