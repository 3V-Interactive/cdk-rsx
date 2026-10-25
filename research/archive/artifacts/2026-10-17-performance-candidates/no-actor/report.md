# Selected composition without Actor admission: rejected screen

The qualified 005041 combination retains Actor admission. Reversing only its approved patch improved 32 of 106 whole-body rows and regressed 74. Full RTree paged scans improved modestly, leaving most of their regression against the previous accepted release; sparse controls worsened and NodeStore results were mixed. All population-memory measurements were unchanged.

This is a one-trial screen of four complete 100,000-entry cohorts against the matching three-trial 005041 medians. Reads use immutable Store access inside update calls. Body excludes Candid and host verification; inner additionally excludes scope entry and exit. Six native binding tests passed. It is not a new complete qualification.

| Collection | Placement | Operation | Qualified body | No-Actor body | Change | Inner change |
|---|---|---|---:|---:|---:|---:|
| node-store | retained | insert-batch | 2,539,026 | 2,476,585 | -2.459% | -2.658% |
| node-store | retained | insert-single | 856,512 | 857,096 | +0.068% | -0.252% |
| node-store | retained | populate | 5,531,583,088 | 5,501,856,532 | -0.537% | -0.548% |
| node-store | retained | remove-batch | 25,136,485 | 24,984,102 | -0.606% | -0.618% |
| node-store | retained | remove-single | 1,758,089 | 1,758,735 | +0.037% | -0.113% |
| node-store | stable | insert-batch | 3,038,968 | 3,039,623 | +0.022% | -0.061% |
| node-store | stable | insert-single | 954,516 | 958,761 | +0.445% | +0.197% |
| node-store | stable | populate | 6,569,082,926 | 6,567,140,456 | -0.030% | -0.037% |
| node-store | stable | remove-batch | 23,803,037 | 24,063,350 | +1.094% | +1.086% |
| node-store | stable | remove-single | 1,874,644 | 1,877,950 | +0.176% | +0.043% |
| rtree | retained | insert-batch | 4,479,921 | 4,469,854 | -0.225% | -0.287% |
| rtree | retained | insert-single | 1,225,010 | 1,230,311 | +0.433% | +0.244% |
| rtree | retained | populate | 14,962,033,146 | 14,953,044,627 | -0.060% | -0.064% |
| rtree | retained | remove-batch | 27,553,794 | 27,519,640 | -0.124% | -0.129% |
| rtree | retained | remove-single | 2,925,225 | 2,918,370 | -0.234% | -0.330% |
| rtree | retained | search-pages-budget-1 | 549,781,479 | 541,338,963 | -1.536% | -1.536% |
| rtree | retained | search-pages-budget-128 | 484,064,220 | 472,433,485 | -2.403% | -2.404% |
| rtree | retained | search-pages-budget-8 | 486,098,569 | 473,413,242 | -2.610% | -2.611% |
| rtree | retained | search-pages-result-1 | 988,241,759 | 982,026,321 | -0.629% | -0.629% |
| rtree | retained | search-pages-result-256 | 462,714,413 | 451,264,181 | -2.475% | -2.476% |
| rtree | retained | search-point-hit | 2,348,984 | 2,356,152 | +0.305% | +0.170% |
| rtree | retained | search-point-miss | 183,528 | 187,464 | +2.145% | +0.802% |
| rtree | retained | search-window | 1,084,349 | 1,089,041 | +0.433% | +0.154% |
| rtree | stable | insert-batch | 4,694,705 | 4,684,927 | -0.208% | -0.267% |
| rtree | stable | insert-single | 1,309,468 | 1,314,769 | +0.405% | +0.227% |
| rtree | stable | populate | 15,195,487,928 | 15,199,375,449 | +0.026% | +0.022% |
| rtree | stable | remove-batch | 25,103,166 | 25,041,716 | -0.245% | -0.251% |
| rtree | stable | remove-single | 2,463,055 | 2,454,017 | -0.367% | -0.487% |
| rtree | stable | search-pages-budget-1 | 583,402,951 | 567,161,788 | -2.784% | -2.785% |
| rtree | stable | search-pages-budget-128 | 512,495,941 | 499,988,461 | -2.441% | -2.441% |
| rtree | stable | search-pages-budget-8 | 511,348,911 | 499,887,453 | -2.241% | -2.242% |
| rtree | stable | search-pages-result-1 | 1,051,392,388 | 1,027,773,708 | -2.246% | -2.247% |
| rtree | stable | search-pages-result-256 | 489,241,614 | 477,841,063 | -2.330% | -2.331% |
| rtree | stable | search-point-hit | 1,832,918 | 1,829,435 | -0.190% | -0.381% |
| rtree | stable | search-point-miss | 187,050 | 190,927 | +2.073% | +0.740% |
| rtree | stable | search-window | 786,100 | 786,853 | +0.096% | -0.359% |

The [complete 106-row comparison](../../../../bench/results/2026-10-17-no-actor/comparison/instructions.csv) preserves absolute body and inner counters for every case; [memory comparisons](../../../../bench/results/2026-10-17-no-actor/comparison/population-memory.csv) are unchanged. [Candidate identity](candidate.json), [execution and source receipts](../../../../bench/results/2026-10-17-no-actor/comparison/summary.json), [decision](decision.json) and [exact restoration](restoration.json) preserve both alternatives.

No causal attribution to cache eviction or compiler behavior is established by these counters. The qualified source, all 18 benchmark Wasms, compiler manifest and runner were restored byte-for-byte; unchanged qualification was not rerun.
