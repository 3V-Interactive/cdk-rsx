# cdk-rsx collection API benchmark — 2026-10-17 11:14:30 UTC

Focused configuration (complete for the selected cases): 132 cases, 132 verified samples, 560 measured canister messages; 1 trial(s) per case. Sizes: 100, 10,000, 100,000. Placements: retained, stable.

Raw verified outputs and per-message snapshots: [api.json.gz](api.json.gz). All instruction summaries: [summary.csv](summary.csv); per-trial totals: [samples.csv](samples.csv); per-message counters: [steps.csv](steps.csv); all memory summaries: [memory-summary.csv](memory-summary.csv); all per-trial memory measurements: [memory.csv](memory.csv).

## Measurement boundaries

performance_counter(0). Body includes root scope admission/finalization; inner includes module field access, collection operation, output allocation/checksum. Candid decoding/encoding, request construction, snapshot control, preparation, verification and memory queries excluded. Read workloads execute as updates with immutable scoped access.

Each row reports the median of measured totals, and divides that median by the declared number of units. Operations that stream or clear in several bounded messages sum those measured messages. Setup and verification are outside the timed samples. `populate` measures construction of the initial population; it does not imply separate timing of every constructor. The raw run records its setup and output checks. Cell and Blob sizes denote bytes; Bloom filter sizes denote configured capacity; other collection sizes denote entries unless the case unit says otherwise. Bloom filters have no exact cardinality: `state.entries` is null, never a capacity or insertion count disguised as cardinality.

Wasm/stable figures are committed IC capacities. Store counters are separately named and may overlap; do not add allocated, reserved and pooled bytes. Net means after minus before, including negative changes. The maximum observed committed snapshot samples message boundaries; it is **not an intra-call memory peak**. Allocation traffic, temporary peak heap, dirty pages and billed cycles are **unavailable** unless explicitly recorded by the runner. No absent metric is zero-filled. One trial supplies no repeatability evidence; repeated deterministic trials do not cover other payload types or key distributions.

This is the current RSX API suite. It does not establish a comparison with mo:fast or upstream stable structures; such comparisons require matched workloads and recorded reference runs.

All canonical workloads use module-owned persistent memory and ordinary scoped field access. Fixture composition changed from historical direct collection bindings; body deltas are not isolated algorithm changes.

**New collection trace:** hash-map/hash-set/radix-map/bloom-filter use shuffled integer ordinals 0..size; map values equal keys, radix keys are BE8; differs from BTreeMap full-width alternating-key trace

**Radix auxiliary corpus:** corpus32_* uses a fixed separate 32-key long-prefix/branching/binary-key corpus; size remains the main numeric population, not the auxiliary corpus size

**Hash partition probe:** insert_partition_boundary_probe inserts key100123 at every size; independently selected to split a local hash leaf only at100000 in this fixture

## Instructions

Body/inner columns are total instructions for the case; `/unit` columns use the declared normalization. Min/max over trials are retained in CSV.

| Collection | Placement | Size | Case | Count / unit | Messages | Body total | Inner total | Body/unit | Inner/unit |
|---|---|---:|---|---|---:|---:|---:|---:|---:|
| rtree | retained | 100 | insert-batch | 32 / call | 1 | 1,809,897 | 1,724,038 | 56,559.28 | 53,876.19 |
| rtree | retained | 100 | insert-duplicate | 1 / call | 1 | 322,391 | 236,501 | 322,391 | 236,501 |
| rtree | retained | 100 | insert-single | 1 / call | 1 | 206,386 | 120,496 | 206,386 | 120,496 |
| rtree | retained | 100 | is-empty | 1 / call | 1 | 95,141 | 10,251 | 95,141 | 10,251 |
| rtree | retained | 100 | len | 1 / call | 1 | 95,147 | 10,257 | 95,147 | 10,257 |
| rtree | retained | 100 | populate | 100 / entry | 1 | 3,616,395 | 3,530,765 | 36,163.95 | 35,307.65 |
| rtree | retained | 100 | remove-batch | 32 / call | 1 | 1,645,814 | 1,559,955 | 51,431.69 | 48,748.59 |
| rtree | retained | 100 | remove-budget-4096 | 1 / call | 1 | 211,855 | 125,965 | 211,855 | 125,965 |
| rtree | retained | 100 | remove-budget-65536 | 1 / call | 1 | 211,855 | 125,965 | 211,855 | 125,965 |
| rtree | retained | 100 | remove-missing | 1 / call | 1 | 102,715 | 16,825 | 102,715 | 16,825 |
| rtree | retained | 100 | remove-missing-budget-1 | 1 / call | 1 | 102,694 | 16,804 | 102,694 | 16,804 |
| rtree | retained | 100 | remove-single | 1 / call | 1 | 211,876 | 125,986 | 211,876 | 125,986 |
| rtree | retained | 100 | search-boundary | 1 / call | 1 | 113,688 | 28,414 | 113,688 | 28,414 |
| rtree | retained | 100 | search-page-node-budget | 1 / call | 1 | 103,828 | 18,554 | 103,828 | 18,554 |
| rtree | retained | 100 | search-pages-budget-1 | 100 / entry | 1 | 343,775 | 258,501 | 3,437.75 | 2,585.01 |
| rtree | retained | 100 | search-pages-budget-128 | 100 / entry | 1 | 291,552 | 206,278 | 2,915.52 | 2,062.78 |
| rtree | retained | 100 | search-pages-budget-8 | 100 / entry | 1 | 281,379 | 196,105 | 2,813.79 | 1,961.05 |
| rtree | retained | 100 | search-pages-result-1 | 100 / entry | 1 | 892,094 | 806,820 | 8,920.94 | 8,068.20 |
| rtree | retained | 100 | search-pages-result-256 | 100 / entry | 1 | 264,133 | 178,859 | 2,641.33 | 1,788.59 |
| rtree | retained | 100 | search-point-hit | 1 / call | 1 | 119,871 | 34,597 | 119,871 | 34,597 |
| rtree | retained | 100 | search-point-miss | 1 / call | 1 | 102,294 | 17,020 | 102,294 | 17,020 |
| rtree | retained | 100 | search-window | 1 / call | 1 | 165,111 | 79,982 | 165,111 | 79,982 |
| rtree | retained | 10,000 | insert-batch | 32 / call | 1 | 3,752,337 | 3,666,592 | 117,260.53 | 114,581 |
| rtree | retained | 10,000 | insert-duplicate | 1 / call | 1 | 1,039,570 | 953,680 | 1,039,570 | 953,680 |
| rtree | retained | 10,000 | insert-single | 1 / call | 1 | 1,036,858 | 950,968 | 1,036,858 | 950,968 |
| rtree | retained | 10,000 | is-empty | 1 / call | 1 | 95,261 | 10,371 | 95,261 | 10,371 |
| rtree | retained | 10,000 | len | 1 / call | 1 | 95,267 | 10,377 | 95,267 | 10,377 |
| rtree | retained | 10,000 | populate | 10,000 / entry | 20 | 682,240,179 | 680,525,061 | 68,224.02 | 68,052.51 |
| rtree | retained | 10,000 | remove-batch | 32 / call | 1 | 6,597,744 | 6,511,999 | 206,179.50 | 203,499.97 |
| rtree | retained | 10,000 | remove-budget-4096 | 1 / call | 1 | 964,560 | 878,670 | 964,560 | 878,670 |
| rtree | retained | 10,000 | remove-budget-65536 | 1 / call | 1 | 964,560 | 878,670 | 964,560 | 878,670 |
| rtree | retained | 10,000 | remove-missing | 1 / call | 1 | 182,726 | 96,836 | 182,726 | 96,836 |
| rtree | retained | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 182,705 | 96,815 | 182,705 | 96,815 |
| rtree | retained | 10,000 | remove-single | 1 / call | 1 | 964,581 | 878,691 | 964,581 | 878,691 |
| rtree | retained | 10,000 | search-boundary | 1 / call | 1 | 841,995 | 756,721 | 841,995 | 756,721 |
| rtree | retained | 10,000 | search-page-node-budget | 1 / call | 1 | 183,824 | 98,550 | 183,824 | 98,550 |
| rtree | retained | 10,000 | search-pages-budget-1 | 10,000 / entry | 1 | 30,165,231 | 30,079,957 | 3,016.52 | 3,008.00 |
| rtree | retained | 10,000 | search-pages-budget-128 | 10,000 / entry | 1 | 22,936,821 | 22,851,547 | 2,293.68 | 2,285.15 |
| rtree | retained | 10,000 | search-pages-budget-8 | 10,000 / entry | 1 | 22,635,529 | 22,550,255 | 2,263.55 | 2,255.03 |
| rtree | retained | 10,000 | search-pages-result-1 | 10,000 / entry | 1 | 81,781,995 | 81,696,721 | 8,178.20 | 8,169.67 |
| rtree | retained | 10,000 | search-pages-result-256 | 10,000 / entry | 1 | 20,589,945 | 20,504,671 | 2,058.99 | 2,050.47 |
| rtree | retained | 10,000 | search-point-hit | 1 / call | 1 | 930,744 | 845,470 | 930,744 | 845,470 |
| rtree | retained | 10,000 | search-point-miss | 1 / call | 1 | 182,294 | 97,020 | 182,294 | 97,020 |
| rtree | retained | 10,000 | search-window | 1 / call | 1 | 955,840 | 870,447 | 955,840 | 870,447 |
| rtree | retained | 100,000 | insert-batch | 32 / call | 1 | 4,291,065 | 4,205,320 | 134,095.78 | 131,416.25 |
| rtree | retained | 100,000 | insert-duplicate | 1 / call | 1 | 1,591,307 | 1,505,417 | 1,591,307 | 1,505,417 |
| rtree | retained | 100,000 | insert-single | 1 / call | 1 | 1,209,791 | 1,123,901 | 1,209,791 | 1,123,901 |
| rtree | retained | 100,000 | is-empty | 1 / call | 1 | 95,261 | 10,371 | 95,261 | 10,371 |
| rtree | retained | 100,000 | len | 1 / call | 1 | 95,267 | 10,377 | 95,267 | 10,377 |
| rtree | retained | 100,000 | populate | 100,000 / entry | 196 | 10,686,006,886 | 10,669,197,490 | 106,860.07 | 106,691.97 |
| rtree | retained | 100,000 | remove-batch | 32 / call | 1 | 24,894,202 | 24,808,457 | 777,943.81 | 775,264.28 |
| rtree | retained | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,852,594 | 2,766,704 | 2,852,594 | 2,766,704 |
| rtree | retained | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,852,594 | 2,766,704 | 2,852,594 | 2,766,704 |
| rtree | retained | 100,000 | remove-missing | 1 / call | 1 | 182,881 | 96,991 | 182,881 | 96,991 |
| rtree | retained | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 182,860 | 96,970 | 182,860 | 96,970 |
| rtree | retained | 100,000 | remove-single | 1 / call | 1 | 2,852,611 | 2,766,721 | 2,852,611 | 2,766,721 |
| rtree | retained | 100,000 | search-boundary | 1 / call | 1 | 833,071 | 747,797 | 833,071 | 747,797 |
| rtree | retained | 100,000 | search-page-node-budget | 1 / call | 1 | 183,910 | 98,636 | 183,910 | 98,636 |
| rtree | retained | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 298,716,072 | 298,630,798 | 2,987.16 | 2,986.31 |
| rtree | retained | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 226,798,046 | 226,712,772 | 2,267.98 | 2,267.13 |
| rtree | retained | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 223,803,115 | 223,717,841 | 2,238.03 | 2,237.18 |
| rtree | retained | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 815,813,512 | 815,728,238 | 8,158.14 | 8,157.28 |
| rtree | retained | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 203,539,566 | 203,454,292 | 2,035.40 | 2,034.54 |
| rtree | retained | 100,000 | search-point-hit | 1 / call | 1 | 2,258,826 | 2,173,552 | 2,258,826 | 2,173,552 |
| rtree | retained | 100,000 | search-point-miss | 1 / call | 1 | 182,406 | 97,132 | 182,406 | 97,132 |
| rtree | retained | 100,000 | search-window | 1 / call | 1 | 1,041,029 | 955,636 | 1,041,029 | 955,636 |
| rtree | stable | 100 | insert-batch | 32 / call | 1 | 1,833,097 | 1,746,902 | 57,284.28 | 54,590.69 |
| rtree | stable | 100 | insert-duplicate | 1 / call | 1 | 485,780 | 399,567 | 485,780 | 399,567 |
| rtree | stable | 100 | insert-single | 1 / call | 1 | 370,485 | 284,272 | 370,485 | 284,272 |
| rtree | stable | 100 | is-empty | 1 / call | 1 | 95,968 | 10,856 | 95,968 | 10,856 |
| rtree | stable | 100 | len | 1 / call | 1 | 95,974 | 10,862 | 95,974 | 10,862 |
| rtree | stable | 100 | populate | 100 / entry | 1 | 3,843,661 | 3,757,690 | 38,436.61 | 37,576.90 |
| rtree | stable | 100 | remove-batch | 32 / call | 1 | 1,855,016 | 1,768,821 | 57,969.25 | 55,275.66 |
| rtree | stable | 100 | remove-budget-4096 | 1 / call | 1 | 376,185 | 289,938 | 376,185 | 289,938 |
| rtree | stable | 100 | remove-budget-65536 | 1 / call | 1 | 376,185 | 289,938 | 376,185 | 289,938 |
| rtree | stable | 100 | remove-missing | 1 / call | 1 | 106,097 | 19,884 | 106,097 | 19,884 |
| rtree | stable | 100 | remove-missing-budget-1 | 1 / call | 1 | 105,877 | 19,630 | 105,877 | 19,630 |
| rtree | stable | 100 | remove-single | 1 / call | 1 | 376,405 | 290,192 | 376,405 | 290,192 |
| rtree | stable | 100 | search-boundary | 1 / call | 1 | 197,921 | 112,290 | 197,921 | 112,290 |
| rtree | stable | 100 | search-page-node-budget | 1 / call | 1 | 107,071 | 21,440 | 107,071 | 21,440 |
| rtree | stable | 100 | search-pages-budget-1 | 100 / entry | 1 | 441,803 | 356,172 | 4,418.03 | 3,561.72 |
| rtree | stable | 100 | search-pages-budget-128 | 100 / entry | 1 | 391,472 | 305,841 | 3,914.72 | 3,058.41 |
| rtree | stable | 100 | search-pages-budget-8 | 100 / entry | 1 | 379,763 | 294,132 | 3,797.63 | 2,941.32 |
| rtree | stable | 100 | search-pages-result-1 | 100 / entry | 1 | 1,032,757 | 947,126 | 10,327.57 | 9,471.26 |
| rtree | stable | 100 | search-pages-result-256 | 100 / entry | 1 | 362,670 | 277,039 | 3,626.70 | 2,770.39 |
| rtree | stable | 100 | search-point-hit | 1 / call | 1 | 204,599 | 118,968 | 204,599 | 118,968 |
| rtree | stable | 100 | search-point-miss | 1 / call | 1 | 105,537 | 19,906 | 105,537 | 19,906 |
| rtree | stable | 100 | search-window | 1 / call | 1 | 253,215 | 167,729 | 253,215 | 167,729 |
| rtree | stable | 10,000 | insert-batch | 32 / call | 1 | 3,980,347 | 3,894,256 | 124,385.84 | 121,695.50 |
| rtree | stable | 10,000 | insert-duplicate | 1 / call | 1 | 1,044,660 | 958,548 | 1,044,660 | 958,548 |
| rtree | stable | 10,000 | insert-single | 1 / call | 1 | 1,041,948 | 955,836 | 1,041,948 | 955,836 |
| rtree | stable | 10,000 | is-empty | 1 / call | 1 | 96,202 | 10,976 | 96,202 | 10,976 |
| rtree | stable | 10,000 | len | 1 / call | 1 | 96,208 | 10,982 | 96,208 | 10,982 |
| rtree | stable | 10,000 | populate | 10,000 / entry | 20 | 700,817,721 | 699,095,878 | 70,081.77 | 69,909.59 |
| rtree | stable | 10,000 | remove-batch | 32 / call | 1 | 6,772,288 | 6,686,197 | 211,634 | 208,943.66 |
| rtree | stable | 10,000 | remove-budget-4096 | 1 / call | 1 | 890,617 | 804,360 | 890,617 | 804,360 |
| rtree | stable | 10,000 | remove-budget-65536 | 1 / call | 1 | 890,617 | 804,360 | 890,617 | 804,360 |
| rtree | stable | 10,000 | remove-missing | 1 / call | 1 | 105,887 | 19,775 | 105,887 | 19,775 |
| rtree | stable | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 105,908 | 19,651 | 105,908 | 19,651 |
| rtree | stable | 10,000 | remove-single | 1 / call | 1 | 890,596 | 804,484 | 890,596 | 804,484 |
| rtree | stable | 10,000 | search-boundary | 1 / call | 1 | 535,649 | 450,008 | 535,649 | 450,008 |
| rtree | stable | 10,000 | search-page-node-budget | 1 / call | 1 | 107,083 | 21,442 | 107,083 | 21,442 |
| rtree | stable | 10,000 | search-pages-budget-1 | 10,000 / entry | 1 | 32,082,655 | 31,997,014 | 3,208.27 | 3,199.70 |
| rtree | stable | 10,000 | search-pages-budget-128 | 10,000 / entry | 1 | 24,975,932 | 24,890,291 | 2,497.59 | 2,489.03 |
| rtree | stable | 10,000 | search-pages-budget-8 | 10,000 / entry | 1 | 24,541,589 | 24,455,948 | 2,454.16 | 2,445.59 |
| rtree | stable | 10,000 | search-pages-result-1 | 10,000 / entry | 1 | 87,783,664 | 87,698,023 | 8,778.37 | 8,769.80 |
| rtree | stable | 10,000 | search-pages-result-256 | 10,000 / entry | 1 | 22,521,758 | 22,436,117 | 2,252.18 | 2,243.61 |
| rtree | stable | 10,000 | search-point-hit | 1 / call | 1 | 705,388 | 619,747 | 705,388 | 619,747 |
| rtree | stable | 10,000 | search-point-miss | 1 / call | 1 | 105,553 | 19,912 | 105,553 | 19,912 |
| rtree | stable | 10,000 | search-window | 1 / call | 1 | 571,934 | 486,185 | 571,934 | 486,185 |
| rtree | stable | 100,000 | insert-batch | 32 / call | 1 | 4,535,437 | 4,449,346 | 141,732.41 | 139,042.06 |
| rtree | stable | 100,000 | insert-duplicate | 1 / call | 1 | 1,753,620 | 1,667,508 | 1,753,620 | 1,667,508 |
| rtree | stable | 100,000 | insert-single | 1 / call | 1 | 1,215,291 | 1,129,179 | 1,215,291 | 1,129,179 |
| rtree | stable | 100,000 | is-empty | 1 / call | 1 | 96,202 | 10,976 | 96,202 | 10,976 |
| rtree | stable | 100,000 | len | 1 / call | 1 | 96,208 | 10,982 | 96,208 | 10,982 |
| rtree | stable | 100,000 | populate | 100,000 / entry | 196 | 10,928,626,013 | 10,911,750,767 | 109,286.26 | 109,117.51 |
| rtree | stable | 100,000 | remove-batch | 32 / call | 1 | 22,403,126 | 22,317,035 | 700,097.69 | 697,407.34 |
| rtree | stable | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,392,661 | 2,306,404 | 2,392,661 | 2,306,404 |
| rtree | stable | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,392,661 | 2,306,404 | 2,392,661 | 2,306,404 |
| rtree | stable | 100,000 | remove-missing | 1 / call | 1 | 106,048 | 19,936 | 106,048 | 19,936 |
| rtree | stable | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 106,069 | 19,812 | 106,069 | 19,812 |
| rtree | stable | 100,000 | remove-single | 1 / call | 1 | 2,392,636 | 2,306,524 | 2,392,636 | 2,306,524 |
| rtree | stable | 100,000 | search-boundary | 1 / call | 1 | 525,741 | 440,100 | 525,741 | 440,100 |
| rtree | stable | 100,000 | search-page-node-budget | 1 / call | 1 | 107,175 | 21,534 | 107,175 | 21,534 |
| rtree | stable | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 317,904,357 | 317,818,716 | 3,179.04 | 3,178.19 |
| rtree | stable | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 247,183,976 | 247,098,335 | 2,471.84 | 2,470.98 |
| rtree | stable | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 242,878,644 | 242,793,003 | 2,428.79 | 2,427.93 |
| rtree | stable | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 875,864,542 | 875,778,901 | 8,758.65 | 8,757.79 |
| rtree | stable | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 222,879,342 | 222,793,701 | 2,228.79 | 2,227.94 |
| rtree | stable | 100,000 | search-point-hit | 1 / call | 1 | 1,647,336 | 1,561,695 | 1,647,336 | 1,561,695 |
| rtree | stable | 100,000 | search-point-miss | 1 / call | 1 | 105,671 | 20,030 | 105,671 | 20,030 |
| rtree | stable | 100,000 | search-window | 1 / call | 1 | 657,624 | 571,875 | 657,624 | 571,875 |

## Committed memory

Median before → after (net change) for each case. Full counters, all IC capacities and the median of each trial's maximum observed committed snapshot are in the memory CSVs. Missing counters remain unavailable.

| Collection | Placement | Size | Case | Wasm capacity bytes | Stable capacity bytes | Allocated block bytes |
|---|---|---:|---|---:|---:|---:|
| rtree | retained | 100 | insert-batch | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 33,024 (4,096) |
| rtree | retained | 100 | insert-duplicate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 29,952 (1,024) |
| rtree | retained | 100 | insert-single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | is-empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,712 → 28,928 (9,216) |
| rtree | retained | 100 | remove-batch | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 27,904 (-1,024) |
| rtree | retained | 100 | remove-budget-4096 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | remove-budget-65536 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | remove-missing | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | remove-missing-budget-1 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | remove-single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-boundary | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-page-node-budget | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-budget-1 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-budget-128 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-budget-8 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-result-1 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-result-256 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-point-hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-point-miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-window | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 10,000 | insert-batch | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,109,248 (4,096) |
| rtree | retained | 10,000 | insert-duplicate | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | insert-single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | is-empty | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | len | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | populate | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 19,712 → 1,105,152 (1,085,440) |
| rtree | retained | 10,000 | remove-batch | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,102,592 (-2,560) |
| rtree | retained | 10,000 | remove-budget-4096 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | remove-budget-65536 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | remove-missing | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | remove-missing-budget-1 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | remove-single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-boundary | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-page-node-budget | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-pages-budget-1 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-pages-budget-128 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-pages-budget-8 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-pages-result-1 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-pages-result-256 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-point-hit | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-point-miss | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-window | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 100,000 | insert-batch | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,852,096 (4,096) |
| rtree | retained | 100,000 | insert-duplicate | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,512 (512) |
| rtree | retained | 100,000 | insert-single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | is-empty | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | len | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | populate | 18,153,472 → 28,639,232 (10,485,760) | 65,536 → 65,536 (0) | 19,712 → 10,848,000 (10,828,288) |
| rtree | retained | 100,000 | remove-batch | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,846,976 (-1,024) |
| rtree | retained | 100,000 | remove-budget-4096 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | remove-budget-65536 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | remove-missing | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | remove-missing-budget-1 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | remove-single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-boundary | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-page-node-budget | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-pages-budget-1 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-pages-budget-128 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-pages-budget-8 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-pages-result-1 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-pages-result-256 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-point-hit | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-point-miss | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-window | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100 | insert-batch | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 33,024 (4,096) |
| rtree | stable | 100 | insert-duplicate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 29,952 (1,024) |
| rtree | stable | 100 | insert-single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | is-empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 28,928 (9,216) |
| rtree | stable | 100 | remove-batch | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 27,904 (-1,024) |
| rtree | stable | 100 | remove-budget-4096 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | remove-budget-65536 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | remove-missing | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | remove-missing-budget-1 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | remove-single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-boundary | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-page-node-budget | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-budget-1 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-budget-128 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-budget-8 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-result-1 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-result-256 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-point-hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-point-miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-window | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 10,000 | insert-batch | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,109,248 (4,096) |
| rtree | stable | 10,000 | insert-duplicate | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | insert-single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | is-empty | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 19,712 → 1,105,152 (1,085,440) |
| rtree | stable | 10,000 | remove-batch | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,102,592 (-2,560) |
| rtree | stable | 10,000 | remove-budget-4096 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | remove-budget-65536 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | remove-missing | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | remove-missing-budget-1 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | remove-single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-boundary | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-page-node-budget | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-pages-budget-1 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-pages-budget-128 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-pages-budget-8 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-pages-result-1 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-pages-result-256 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-point-hit | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-point-miss | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-window | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 100,000 | insert-batch | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,852,096 (4,096) |
| rtree | stable | 100,000 | insert-duplicate | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,512 (512) |
| rtree | stable | 100,000 | insert-single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | is-empty | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 11,862,016 (10,485,760) | 19,712 → 10,848,000 (10,828,288) |
| rtree | stable | 100,000 | remove-batch | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,846,976 (-1,024) |
| rtree | stable | 100,000 | remove-budget-4096 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | remove-budget-65536 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | remove-missing | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | remove-missing-budget-1 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | remove-single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-boundary | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-page-node-budget | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-pages-budget-1 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-pages-budget-128 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-pages-budget-8 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-pages-result-1 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-pages-result-256 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-point-hit | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-point-miss | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-window | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |

## API coverage

Method names identify the public API exercised by each timed workload. A row can cover collaborating methods; it is not an isolated timing for each method in that row. The mandatory source/catalog check passed with scope **explicit subset/custom configuration**: [coverage.json](coverage.json). The exact authoritative method classifications, case catalog and exclusions are archived in [api-coverage.json](api-coverage.json); the checker is [check-api-coverage.py](check-api-coverage.py). These inputs are hash-bound to the raw run's source manifest.

| Method | Timed case(s) |
|---|---|
| `RTree::insert` | rtree/insert-batch, rtree/insert-duplicate, rtree/insert-single |
| `RTree::is_empty` | rtree/is-empty |
| `RTree::len` | rtree/len |
| `RTree::remove` | rtree/remove-batch, rtree/remove-missing, rtree/remove-single |
| `RTree::remove_with_budget` | rtree/remove-budget-4096, rtree/remove-budget-65536, rtree/remove-missing-budget-1 |
| `RTree::search_page` | rtree/search-boundary, rtree/search-page-node-budget, rtree/search-pages-budget-1, rtree/search-pages-budget-128, rtree/search-pages-budget-8, rtree/search-pages-result-1, rtree/search-pages-result-256, rtree/search-point-hit, rtree/search-point-miss, rtree/search-window |

Authoritative exclusions from this scoped timing matrix follow. These are not claimed as separately timed functions.

| Excluded surface | Classification | Explanation |
|---|---|---|
| Cell::new | setup_constructor | Persistent module setup is performed and checked before population; installation instruction cost is not included in the scoped-operation matrix. Constructor allocation is visible in empty-state memory snapshots. This constructor is not claimed as a separately timed method. |
| Deque::new | setup_constructor | Persistent module setup is performed and checked before population; installation instruction cost is not included in the scoped-operation matrix. Constructor allocation is visible in empty-state memory snapshots. This constructor is not claimed as a separately timed method. |
| HistoryRing::new | setup_constructor | Persistent module setup is performed and checked before population; installation instruction cost is not included in the scoped-operation matrix. Constructor allocation is visible in empty-state memory snapshots. This constructor is not claimed as a separately timed method. |
| AppendLog::new | setup_constructor | Persistent module setup is performed and checked before population; installation instruction cost is not included in the scoped-operation matrix. Constructor allocation is visible in empty-state memory snapshots. This constructor is not claimed as a separately timed method. |
| NodeStore::new | setup_constructor | Persistent module setup is performed and checked before population; installation instruction cost is not included in the scoped-operation matrix. Constructor allocation is visible in empty-state memory snapshots. This constructor is not claimed as a separately timed method. |
| BlobBuilder::create | setup_constructor | Persistent module setup is performed and checked before population; installation instruction cost is not included in the scoped-operation matrix. Constructor allocation is visible in empty-state memory snapshots. This constructor is not claimed as a separately timed method. |
| RTree::create | setup_constructor | Persistent module setup is performed and checked before population; installation instruction cost is not included in the scoped-operation matrix. Constructor allocation is visible in empty-state memory snapshots. This constructor is not claimed as a separately timed method. |
| raw Store-argument variants of scoped operations, id/resource/from_id, dispose/retire, allocation/profile helpers | raw_collection_author_interface | Trusted collection/lifecycle authoring interface, not ordinary scoped application operations. Equivalent public scoped operations are required in the matrix; ownership/disposal are validated by native and PocketIC qualification. |
| Codec, FixedCodec, Binding, MemoryField, Copy/Clone/Debug, UpgradeCollections | persistence_and_binding_traits | Representation, capability construction, handle copying and upgrade contracts are build/lifecycle behavior, not standalone collection workloads. Handle clone is not a deep collection copy. |
| Rect constructors and geometry predicates, NodeId identity/codec helpers, SearchCursor codec, progress/page field access | value_types_and_validation | Auxiliary value operations are used by verified fixtures and qualified tests; the matrix measures persistent collection access rather than every public value helper. |
| rejected edits, stale/fused iterators, invalid schema/ownership, input-stream failure rollback | error_paths | Meaningful hit/miss/empty/bounded variants are timed. Deliberate rejection and rollback are correctness tests, not successful performance samples; an unexpected error aborts the benchmark. |
| Collection::bind | capability_projection | Zero-storage capability projection; used when binding newly built output handles, not reported as a standalone storage operation. |

## Provenance and reproduction

- Run `bash bench/run.sh` from the repository root. The command builds, runs, verifies and renders the configured matrix.
- Runner: `5394cc360c816df4725dedb0ac0f92481d06ca94769998b3c5eb0be4ab86cf8f`.
- PocketIC: `pocket-ic-server 16.0.0`; SHA-256 `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
- Toolchain: `rustc 1.101.0-nightly (7df81381d 2026-10-14) binary: rustc commit-hash: 7df81381d027710708209f36b98d11b1c88f8d2e commit-date: 2026-10-14 host: x86_64-unknown-linux-gnu release: 1.101.0-nightly LLVM version: 23.1.3`.
- Archived raw-file SHA-256: `92bc07652183955057b0538f2d3b85b8ccce7ac739e09e49eb7a60dd0ef230f0` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [rtree-retained](artifacts/rtree-retained.wasm) | 1,012,031 | `fa2d3d39d0945c5740291ca119142d05b6175baba16fd2373e9a13c83476a17d` |
| [rtree-stable](artifacts/rtree-stable.wasm) | 1,012,055 | `8e79bc55cc7fa0a74a538e77d7fcf3883cf2f84f04503bf9d542d174c667f465` |
