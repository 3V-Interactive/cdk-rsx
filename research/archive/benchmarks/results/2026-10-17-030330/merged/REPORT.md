# cdk-rsx collection API benchmark — 2026-10-17 03:05:26 UTC

Focused configuration (complete for the selected cases): 1,056 cases, 1,056 verified samples, 4,170 measured canister messages; 1 trial(s) per case. Sizes: 100, 100,000. Placements: retained, stable.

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
| deque | retained | 100 | back | 1 / entry | 1 | 98,249 | 12,806 | 98,249 | 12,806 |
| deque | retained | 100 | front | 1 / entry | 1 | 98,223 | 12,780 | 98,223 | 12,780 |
| deque | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 172,434 | 86,991 | 5,388.56 | 2,718.47 |
| deque | retained | 100 | get_hit_single | 1 / entry | 1 | 98,869 | 13,426 | 98,869 | 13,426 |
| deque | retained | 100 | get_miss_single | 1 / entry | 1 | 97,158 | 11,715 | 97,158 | 11,715 |
| deque | retained | 100 | is_empty | 1 / call | 1 | 96,824 | 11,381 | 96,824 | 11,381 |
| deque | retained | 100 | iter_all_false | 51 / entry | 1 | 124,864 | 39,421 | 2,448.31 | 772.96 |
| deque | retained | 100 | iter_all_true | 100 / entry | 1 | 149,793 | 64,350 | 1,497.93 | 643.50 |
| deque | retained | 100 | iter_any_hit | 51 / entry | 1 | 124,857 | 39,414 | 2,448.18 | 772.82 |
| deque | retained | 100 | iter_any_miss | 100 / entry | 1 | 149,786 | 64,343 | 1,497.86 | 643.43 |
| deque | retained | 100 | iter_find_middle | 51 / entry | 1 | 124,886 | 39,443 | 2,448.75 | 773.39 |
| deque | retained | 100 | iter_find_miss | 100 / entry | 1 | 149,815 | 64,372 | 1,498.15 | 643.72 |
| deque | retained | 100 | iter_from_end | 1 / call | 1 | 97,782 | 12,339 | 97,782 | 12,339 |
| deque | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 114,442 | 28,999 | 3,576.31 | 906.22 |
| deque | retained | 100 | iter_full | 100 / entry | 1 | 148,158 | 62,715 | 1,481.58 | 627.15 |
| deque | retained | 100 | iter_prefix32 | 32 / entry | 1 | 113,935 | 28,492 | 3,560.47 | 890.38 |
| deque | retained | 100 | iter_read_page32 | 32 / entry | 1 | 103,914 | 18,471 | 3,247.31 | 577.22 |
| deque | retained | 100 | iter_remaining | 1 / call | 1 | 98,675 | 13,232 | 98,675 | 13,232 |
| deque | retained | 100 | iter_size_hint | 1 / call | 1 | 98,390 | 12,947 | 98,390 | 12,947 |
| deque | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 147,780 | 62,337 | 1,477.80 | 623.37 |
| deque | retained | 100 | iter_try_next32 | 32 / entry | 1 | 113,843 | 28,400 | 3,557.59 | 887.50 |
| deque | retained | 100 | len | 1 / call | 1 | 96,831 | 11,388 | 96,831 | 11,388 |
| deque | retained | 100 | pop_back_batch32 | 32 / entry | 1 | 314,287 | 228,816 | 9,821.47 | 7,150.50 |
| deque | retained | 100 | pop_back_single | 1 / entry | 1 | 178,720 | 93,249 | 178,720 | 93,249 |
| deque | retained | 100 | pop_front_batch32 | 32 / entry | 1 | 323,381 | 237,910 | 10,105.66 | 7,434.69 |
| deque | retained | 100 | pop_front_single | 1 / entry | 1 | 179,141 | 93,670 | 179,141 | 93,670 |
| deque | retained | 100 | populate | 100 / entry | 1 | 640,022 | 554,806 | 6,400.22 | 5,548.06 |
| deque | retained | 100 | push_back_batch32 | 32 / entry | 1 | 317,610 | 232,139 | 9,925.31 | 7,254.34 |
| deque | retained | 100 | push_back_single | 1 / entry | 1 | 178,401 | 92,930 | 178,401 | 92,930 |
| deque | retained | 100 | push_front_batch32 | 32 / entry | 1 | 331,996 | 246,525 | 10,374.88 | 7,703.91 |
| deque | retained | 100 | push_front_single | 1 / entry | 1 | 178,862 | 93,391 | 178,862 | 93,391 |
| deque | retained | 100 | read_page_end | 1 / call | 1 | 98,162 | 12,719 | 98,162 | 12,719 |
| deque | retained | 100 | read_page_middle32 | 32 / entry | 1 | 104,107 | 18,664 | 3,253.34 | 583.25 |
| deque | retained | 100 | read_page_tail32 | 8 / entry | 1 | 100,671 | 15,228 | 12,583.88 | 1,903.50 |
| deque | retained | 100 | truncate_front_budget256 | 100 / entry | 1 | 219,481 | 134,010 | 2,194.81 | 1,340.10 |
| deque | retained | 100 | truncate_front_budget32 | 32 / entry | 1 | 188,428 | 102,957 | 5,888.38 | 3,217.41 |
| deque | retained | 100 | truncate_front_single | 1 / entry | 1 | 178,698 | 93,227 | 178,698 | 93,227 |
| deque | retained | 100,000 | back | 1 / entry | 1 | 178,369 | 92,926 | 178,369 | 92,926 |
| deque | retained | 100,000 | front | 1 / entry | 1 | 98,343 | 12,900 | 98,343 | 12,900 |
| deque | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,399,410 | 1,313,967 | 43,731.56 | 41,061.47 |
| deque | retained | 100,000 | get_hit_single | 1 / entry | 1 | 259,593 | 174,150 | 259,593 | 174,150 |
| deque | retained | 100,000 | get_miss_single | 1 / entry | 1 | 97,158 | 11,715 | 97,158 | 11,715 |
| deque | retained | 100,000 | is_empty | 1 / call | 1 | 96,944 | 11,501 | 96,944 | 11,501 |
| deque | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,312,362 | 26,226,919 | 526.24 | 524.53 |
| deque | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,604,789 | 52,519,346 | 526.05 | 525.19 |
| deque | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,312,355 | 26,226,912 | 526.24 | 524.53 |
| deque | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,604,782 | 52,519,339 | 526.05 | 525.19 |
| deque | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,312,384 | 26,226,941 | 526.24 | 524.53 |
| deque | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,604,811 | 52,519,368 | 526.05 | 525.19 |
| deque | retained | 100,000 | iter_from_end | 1 / call | 1 | 97,782 | 12,339 | 97,782 | 12,339 |
| deque | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 275,166 | 189,723 | 8,598.94 | 5,928.84 |
| deque | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,704,054 | 51,618,611 | 517.04 | 516.19 |
| deque | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 113,935 | 28,492 | 3,560.47 | 890.38 |
| deque | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 264,111 | 178,668 | 8,253.47 | 5,583.38 |
| deque | retained | 100,000 | iter_remaining | 1 / call | 1 | 259,399 | 173,956 | 259,399 | 173,956 |
| deque | retained | 100,000 | iter_size_hint | 1 / call | 1 | 259,114 | 173,671 | 259,114 | 173,671 |
| deque | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,604,776 | 50,519,333 | 506.05 | 505.19 |
| deque | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 274,567 | 189,124 | 8,580.22 | 5,910.12 |
| deque | retained | 100,000 | len | 1 / call | 1 | 96,951 | 11,508 | 96,951 | 11,508 |
| deque | retained | 100,000 | pop_back_batch32 | 32 / entry | 1 | 636,552 | 551,081 | 19,892.25 | 17,221.28 |
| deque | retained | 100,000 | pop_back_single | 1 / entry | 1 | 258,840 | 173,369 | 258,840 | 173,369 |
| deque | retained | 100,000 | pop_front_batch32 | 32 / entry | 1 | 406,995 | 321,524 | 12,718.59 | 10,047.62 |
| deque | retained | 100,000 | pop_front_single | 1 / entry | 1 | 179,141 | 93,670 | 179,141 | 93,670 |
| deque | retained | 100,000 | populate | 100,000 / entry | 196 | 541,884,108 | 525,157,970 | 5,418.84 | 5,251.58 |
| deque | retained | 100,000 | push_back_batch32 | 32 / entry | 1 | 638,416 | 552,945 | 19,950.50 | 17,279.53 |
| deque | retained | 100,000 | push_back_single | 1 / entry | 1 | 338,401 | 252,930 | 338,401 | 252,930 |
| deque | retained | 100,000 | push_front_batch32 | 32 / entry | 1 | 572,802 | 487,331 | 17,900.06 | 15,229.09 |
| deque | retained | 100,000 | push_front_single | 1 / entry | 1 | 178,862 | 93,391 | 178,862 | 93,391 |
| deque | retained | 100,000 | read_page_end | 1 / call | 1 | 98,162 | 12,719 | 98,162 | 12,719 |
| deque | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 264,304 | 178,861 | 8,259.50 | 5,589.41 |
| deque | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 180,671 | 95,228 | 22,583.88 | 11,903.50 |
| deque | retained | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 360,038 | 274,567 | 1,406.40 | 1,072.53 |
| deque | retained | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 271,831 | 186,360 | 8,494.72 | 5,823.75 |
| deque | retained | 100,000 | truncate_front_single | 1 / entry | 1 | 178,698 | 93,227 | 178,698 | 93,227 |
| deque | stable | 100 | back | 1 / entry | 1 | 179,208 | 93,543 | 179,208 | 93,543 |
| deque | stable | 100 | front | 1 / entry | 1 | 179,182 | 93,517 | 179,182 | 93,517 |
| deque | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 252,173 | 166,508 | 7,880.41 | 5,203.38 |
| deque | stable | 100 | get_hit_single | 1 / entry | 1 | 179,740 | 94,075 | 179,740 | 94,075 |
| deque | stable | 100 | get_miss_single | 1 / entry | 1 | 178,101 | 92,436 | 178,101 | 92,436 |
| deque | stable | 100 | is_empty | 1 / call | 1 | 177,767 | 92,102 | 177,767 | 92,102 |
| deque | stable | 100 | iter_all_false | 51 / entry | 1 | 210,847 | 125,182 | 4,134.25 | 2,454.55 |
| deque | stable | 100 | iter_all_true | 100 / entry | 1 | 240,784 | 155,119 | 2,407.84 | 1,551.19 |
| deque | stable | 100 | iter_any_hit | 51 / entry | 1 | 210,840 | 125,175 | 4,134.12 | 2,454.41 |
| deque | stable | 100 | iter_any_miss | 100 / entry | 1 | 240,777 | 155,112 | 2,407.77 | 1,551.12 |
| deque | stable | 100 | iter_find_middle | 51 / entry | 1 | 210,869 | 125,204 | 4,134.69 | 2,454.98 |
| deque | stable | 100 | iter_find_miss | 100 / entry | 1 | 240,806 | 155,141 | 2,408.06 | 1,551.41 |
| deque | stable | 100 | iter_from_end | 1 / call | 1 | 178,637 | 92,972 | 178,637 | 92,972 |
| deque | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 198,449 | 112,784 | 6,201.53 | 3,524.50 |
| deque | stable | 100 | iter_full | 100 / entry | 1 | 239,149 | 153,484 | 2,391.49 | 1,534.84 |
| deque | stable | 100 | iter_prefix32 | 32 / entry | 1 | 198,030 | 112,365 | 6,188.44 | 3,511.41 |
| deque | stable | 100 | iter_read_page32 | 32 / entry | 1 | 186,416 | 100,643 | 5,825.50 | 3,145.09 |
| deque | stable | 100 | iter_remaining | 1 / call | 1 | 179,442 | 93,777 | 179,442 | 93,777 |
| deque | stable | 100 | iter_size_hint | 1 / call | 1 | 179,277 | 93,603 | 179,277 | 93,603 |
| deque | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 238,771 | 153,106 | 2,387.71 | 1,531.06 |
| deque | stable | 100 | iter_try_next32 | 32 / entry | 1 | 197,850 | 112,185 | 6,182.81 | 3,505.78 |
| deque | stable | 100 | len | 1 / call | 1 | 177,774 | 92,109 | 177,774 | 92,109 |
| deque | stable | 100 | pop_back_batch32 | 32 / entry | 1 | 474,713 | 389,020 | 14,834.78 | 12,156.88 |
| deque | stable | 100 | pop_back_single | 1 / entry | 1 | 259,679 | 173,986 | 259,679 | 173,986 |
| deque | stable | 100 | pop_front_batch32 | 32 / entry | 1 | 480,924 | 395,231 | 15,028.88 | 12,350.97 |
| deque | stable | 100 | pop_front_single | 1 / entry | 1 | 340,007 | 254,314 | 340,007 | 254,314 |
| deque | stable | 100 | populate | 100 / entry | 1 | 775,054 | 689,616 | 7,750.54 | 6,896.16 |
| deque | stable | 100 | push_back_batch32 | 32 / entry | 1 | 471,651 | 385,958 | 14,739.09 | 12,061.19 |
| deque | stable | 100 | push_back_single | 1 / entry | 1 | 339,163 | 253,470 | 339,163 | 253,470 |
| deque | stable | 100 | push_front_batch32 | 32 / entry | 1 | 483,154 | 397,461 | 15,098.56 | 12,420.66 |
| deque | stable | 100 | push_front_single | 1 / entry | 1 | 339,531 | 253,838 | 339,531 | 253,838 |
| deque | stable | 100 | read_page_end | 1 / call | 1 | 179,017 | 93,352 | 179,017 | 93,352 |
| deque | stable | 100 | read_page_middle32 | 32 / entry | 1 | 186,609 | 100,836 | 5,831.53 | 3,151.12 |
| deque | stable | 100 | read_page_tail32 | 8 / entry | 1 | 183,116 | 97,337 | 22,889.50 | 12,167.12 |
| deque | stable | 100 | truncate_front_budget256 | 100 / entry | 1 | 376,124 | 290,431 | 3,761.24 | 2,904.31 |
| deque | stable | 100 | truncate_front_budget32 | 32 / entry | 1 | 348,254 | 262,561 | 10,882.94 | 8,205.03 |
| deque | stable | 100 | truncate_front_single | 1 / entry | 1 | 339,460 | 253,767 | 339,460 | 253,767 |
| deque | stable | 100,000 | back | 1 / entry | 1 | 179,328 | 93,663 | 179,328 | 93,663 |
| deque | stable | 100,000 | front | 1 / entry | 1 | 179,302 | 93,637 | 179,302 | 93,637 |
| deque | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 912,945 | 827,280 | 28,529.53 | 25,852.50 |
| deque | stable | 100,000 | get_hit_single | 1 / entry | 1 | 260,288 | 174,623 | 260,288 | 174,623 |
| deque | stable | 100,000 | get_miss_single | 1 / entry | 1 | 178,101 | 92,436 | 178,101 | 92,436 |
| deque | stable | 100,000 | is_empty | 1 / call | 1 | 177,887 | 92,222 | 177,887 | 92,222 |
| deque | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,455,777 | 31,370,112 | 629.10 | 627.39 |
| deque | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,730,644 | 62,644,979 | 627.31 | 626.45 |
| deque | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,455,770 | 31,370,105 | 629.10 | 627.39 |
| deque | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,730,637 | 62,644,972 | 627.31 | 626.45 |
| deque | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,455,799 | 31,370,134 | 629.10 | 627.39 |
| deque | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,730,666 | 62,645,001 | 627.31 | 626.45 |
| deque | stable | 100,000 | iter_from_end | 1 / call | 1 | 178,637 | 92,972 | 178,637 | 92,972 |
| deque | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 278,997 | 193,332 | 8,718.66 | 6,041.62 |
| deque | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,829,909 | 61,744,244 | 618.30 | 617.44 |
| deque | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 198,030 | 112,365 | 6,188.44 | 3,511.41 |
| deque | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 266,588 | 180,809 | 8,330.88 | 5,650.28 |
| deque | stable | 100,000 | iter_remaining | 1 / call | 1 | 259,990 | 174,325 | 259,990 | 174,325 |
| deque | stable | 100,000 | iter_size_hint | 1 / call | 1 | 259,825 | 174,151 | 259,825 | 174,151 |
| deque | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,730,631 | 60,644,966 | 607.31 | 606.45 |
| deque | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 278,398 | 192,733 | 8,699.94 | 6,022.91 |
| deque | stable | 100,000 | len | 1 / call | 1 | 177,894 | 92,229 | 177,894 | 92,229 |
| deque | stable | 100,000 | pop_back_batch32 | 32 / entry | 1 | 716,714 | 631,021 | 22,397.31 | 19,719.41 |
| deque | stable | 100,000 | pop_back_single | 1 / entry | 1 | 259,799 | 174,106 | 259,799 | 174,106 |
| deque | stable | 100,000 | pop_front_batch32 | 32 / entry | 1 | 563,950 | 478,257 | 17,623.44 | 14,945.53 |
| deque | stable | 100,000 | pop_front_single | 1 / entry | 1 | 340,007 | 254,314 | 340,007 | 254,314 |
| deque | stable | 100,000 | populate | 100,000 / entry | 196 | 550,940,056 | 534,170,406 | 5,509.40 | 5,341.70 |
| deque | stable | 100,000 | push_back_batch32 | 32 / entry | 1 | 632,281 | 546,588 | 19,758.78 | 17,080.88 |
| deque | stable | 100,000 | push_back_single | 1 / entry | 1 | 419,163 | 333,470 | 419,163 | 333,470 |
| deque | stable | 100,000 | push_front_batch32 | 32 / entry | 1 | 643,784 | 558,091 | 20,118.25 | 17,440.34 |
| deque | stable | 100,000 | push_front_single | 1 / entry | 1 | 339,531 | 253,838 | 339,531 | 253,838 |
| deque | stable | 100,000 | read_page_end | 1 / call | 1 | 179,017 | 93,352 | 179,017 | 93,352 |
| deque | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 266,781 | 181,002 | 8,336.91 | 5,656.31 |
| deque | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 183,002 | 97,337 | 22,875.25 | 12,167.12 |
| deque | stable | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 510,876 | 425,183 | 1,995.61 | 1,660.87 |
| deque | stable | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 431,069 | 345,376 | 13,470.91 | 10,793 |
| deque | stable | 100,000 | truncate_front_single | 1 / entry | 1 | 339,460 | 253,767 | 339,460 | 253,767 |
| hash-map | retained | 100 | all_false | 1 / calls | 1 | 112,077 | 26,250 | 112,077 | 26,250 |
| hash-map | retained | 100 | all_true | 1 / calls | 1 | 386,772 | 300,945 | 386,772 | 300,945 |
| hash-map | retained | 100 | any_false | 1 / calls | 1 | 386,824 | 300,997 | 386,824 | 300,997 |
| hash-map | retained | 100 | any_true | 1 / calls | 1 | 124,199 | 38,372 | 124,199 | 38,372 |
| hash-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 2,926,390 | 2,840,616 | 29,263.90 | 28,406.16 |
| hash-map | retained | 100 | clear_step32 | 32 / entries | 1 | 1,093,116 | 1,007,342 | 34,159.88 | 31,479.44 |
| hash-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 105,133 | 19,306 | 105,133 | 19,306 |
| hash-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 103,906 | 18,079 | 103,906 | 18,079 |
| hash-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 348,322 | 262,495 | 3,483.22 | 2,624.95 |
| hash-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 387,420 | 301,593 | 3,874.20 | 3,015.93 |
| hash-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 189,379 | 103,605 | 189,379 | 103,605 |
| hash-map | retained | 100 | edit_miss_single | 1 / calls | 1 | 102,400 | 16,626 | 102,400 | 16,626 |
| hash-map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 639,816 | 554,187 | 19,994.25 | 17,318.34 |
| hash-map | retained | 100 | find_hit | 1 / calls | 1 | 125,405 | 39,578 | 125,405 | 39,578 |
| hash-map | retained | 100 | find_miss | 1 / calls | 1 | 386,149 | 300,322 | 386,149 | 300,322 |
| hash-map | retained | 100 | fold_full | 100 / entries | 1 | 395,691 | 309,864 | 3,956.91 | 3,098.64 |
| hash-map | retained | 100 | for_each_full | 100 / entries | 1 | 388,445 | 302,618 | 3,884.45 | 3,026.18 |
| hash-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 335,530 | 249,734 | 10,485.31 | 7,804.19 |
| hash-map | retained | 100 | get_hit_single | 1 / calls | 1 | 105,556 | 19,729 | 105,556 | 19,729 |
| hash-map | retained | 100 | get_key_value_hit | 1 / calls | 1 | 106,565 | 20,738 | 106,565 | 20,738 |
| hash-map | retained | 100 | get_key_value_miss | 1 / calls | 1 | 104,474 | 18,647 | 104,474 | 18,647 |
| hash-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 295,215 | 209,419 | 9,225.47 | 6,544.34 |
| hash-map | retained | 100 | get_miss_single | 1 / calls | 1 | 104,145 | 18,318 | 104,145 | 18,318 |
| hash-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 188,128 | 102,354 | 188,128 | 102,354 |
| hash-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 742,983 | 657,240 | 23,218.22 | 20,538.75 |
| hash-map | retained | 100 | insert_new_single | 1 / calls | 1 | 198,401 | 112,627 | 198,401 | 112,627 |
| hash-map | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 199,262 | 113,488 | 199,262 | 113,488 |
| hash-map | retained | 100 | is_empty | 1 / calls | 1 | 96,852 | 11,409 | 96,852 | 11,409 |
| hash-map | retained | 100 | iter_full | 100 / entries | 1 | 388,212 | 302,385 | 3,882.12 | 3,023.85 |
| hash-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 221,836 | 135,910 | 6,932.38 | 4,247.19 |
| hash-map | retained | 100 | keys_full | 100 / entries | 1 | 349,032 | 263,205 | 3,490.32 | 2,632.05 |
| hash-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 348,144 | 262,317 | 3,481.44 | 2,623.17 |
| hash-map | retained | 100 | len | 1 / calls | 1 | 96,859 | 11,416 | 96,859 | 11,416 |
| hash-map | retained | 100 | new_empty | 1 / calls | 1 | 247,441 | 160,166 | 247,441 | 160,166 |
| hash-map | retained | 100 | populate | 100 / entry | 1 | 2,081,039 | 1,994,848 | 20,810.39 | 19,948.48 |
| hash-map | retained | 100 | put_existing_single | 1 / calls | 1 | 187,414 | 101,640 | 187,414 | 101,640 |
| hash-map | retained | 100 | put_new_single | 1 / calls | 1 | 197,687 | 111,913 | 197,687 | 111,913 |
| hash-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 191,040 | 105,266 | 191,040 | 105,266 |
| hash-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,263 | 16,489 | 102,263 | 16,489 |
| hash-map | retained | 100 | replace_hit_single | 1 / calls | 1 | 189,389 | 103,615 | 189,389 | 103,615 |
| hash-map | retained | 100 | replace_miss_single | 1 / calls | 1 | 102,434 | 16,660 | 102,434 | 16,660 |
| hash-map | retained | 100 | storage | 1 / calls | 1 | 95,475 | 10,032 | 95,475 | 10,032 |
| hash-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 188,495 | 102,721 | 188,495 | 102,721 |
| hash-map | retained | 100 | swap_new_single | 1 / calls | 1 | 198,392 | 112,618 | 198,392 | 112,618 |
| hash-map | retained | 100 | take_hit_single | 1 / calls | 1 | 191,377 | 105,603 | 191,377 | 105,603 |
| hash-map | retained | 100 | take_miss_single | 1 / calls | 1 | 102,219 | 16,445 | 102,219 | 16,445 |
| hash-map | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 639,592 | 553,963 | 19,987.25 | 17,311.34 |
| hash-map | retained | 100 | try_next_full | 100 / entries | 1 | 388,015 | 302,188 | 3,880.15 | 3,021.88 |
| hash-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 347,814 | 261,987 | 3,478.14 | 2,619.87 |
| hash-map | retained | 100 | upsert_existing_single | 1 / calls | 1 | 189,015 | 103,241 | 189,015 | 103,241 |
| hash-map | retained | 100 | upsert_new_single | 1 / calls | 1 | 198,897 | 113,123 | 198,897 | 113,123 |
| hash-map | retained | 100 | values_full | 100 / entries | 1 | 387,830 | 302,003 | 3,878.30 | 3,020.03 |
| hash-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 386,805 | 300,978 | 3,868.05 | 3,009.78 |
| hash-map | retained | 100,000 | all_false | 1 / calls | 1 | 442,491 | 356,664 | 442,491 | 356,664 |
| hash-map | retained | 100,000 | all_true | 1 / calls | 1 | 397,784,757 | 397,698,930 | 397,784,757 | 397,698,930 |
| hash-map | retained | 100,000 | any_false | 1 / calls | 1 | 397,884,709 | 397,798,882 | 397,884,709 | 397,798,882 |
| hash-map | retained | 100,000 | any_true | 1 / calls | 1 | 126,485,377 | 126,399,550 | 126,485,377 | 126,399,550 |
| hash-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,045,921,215 | 11,037,515,374 | 110,459.21 | 110,375.15 |
| hash-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 6,809,106 | 6,723,332 | 212,784.56 | 210,104.12 |
| hash-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 430,064 | 344,237 | 430,064 | 344,237 |
| hash-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 349,288 | 263,461 | 349,288 | 263,461 |
| hash-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 361,183,703 | 361,097,876 | 3,611.84 | 3,610.98 |
| hash-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 400,283,701 | 400,197,874 | 4,002.84 | 4,001.98 |
| hash-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 594,550 | 508,776 | 594,550 | 508,776 |
| hash-map | retained | 100,000 | edit_miss_single | 1 / calls | 1 | 347,795 | 262,021 | 347,795 | 262,021 |
| hash-map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 8,493,687 | 8,407,555 | 265,427.72 | 262,736.09 |
| hash-map | retained | 100,000 | find_hit | 1 / calls | 1 | 126,461,428 | 126,375,601 | 126,461,428 | 126,375,601 |
| hash-map | retained | 100,000 | find_miss | 1 / calls | 1 | 397,784,014 | 397,698,187 | 397,784,014 | 397,698,187 |
| hash-map | retained | 100,000 | fold_full | 100,000 / entries | 1 | 407,383,956 | 407,298,129 | 4,073.84 | 4,072.98 |
| hash-map | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 400,084,010 | 399,998,183 | 4,000.84 | 3,999.98 |
| hash-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 6,897,893 | 6,812,211 | 215,559.16 | 212,881.59 |
| hash-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 430,708 | 344,881 | 430,708 | 344,881 |
| hash-map | retained | 100,000 | get_key_value_hit | 1 / calls | 1 | 431,398 | 345,571 | 431,398 | 345,571 |
| hash-map | retained | 100,000 | get_key_value_miss | 1 / calls | 1 | 349,869 | 264,042 | 349,869 | 264,042 |
| hash-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 4,359,224 | 4,273,542 | 136,225.75 | 133,548.19 |
| hash-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 349,527 | 263,700 | 349,527 | 263,700 |
| hash-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 593,299 | 507,525 | 593,299 | 507,525 |
| hash-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,558,699 | 7,472,713 | 236,209.34 | 233,522.28 |
| hash-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 684,058 | 598,284 | 684,058 | 598,284 |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 832,989 | 746,757 | 832,989 | 746,757 |
| hash-map | retained | 100,000 | is_empty | 1 / calls | 1 | 96,972 | 11,529 | 96,972 | 11,529 |
| hash-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 400,683,177 | 400,597,350 | 4,006.83 | 4,005.97 |
| hash-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,735,667 | 2,649,720 | 85,489.59 | 82,803.75 |
| hash-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 361,183,497 | 361,097,670 | 3,611.83 | 3,610.98 |
| hash-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 360,684,025 | 360,598,198 | 3,606.84 | 3,605.98 |
| hash-map | retained | 100,000 | len | 1 / calls | 1 | 96,979 | 11,536 | 96,979 | 11,536 |
| hash-map | retained | 100,000 | new_empty | 1 / calls | 1 | 567,306 | 480,031 | 567,306 | 480,031 |
| hash-map | retained | 100,000 | populate | 100,000 / entry | 196 | 6,320,380,676 | 6,303,477,957 | 63,203.81 | 63,034.78 |
| hash-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 592,585 | 506,811 | 592,585 | 506,811 |
| hash-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 683,344 | 597,570 | 683,344 | 597,570 |
| hash-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 676,876 | 591,102 | 676,876 | 591,102 |
| hash-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 347,658 | 261,884 | 347,658 | 261,884 |
| hash-map | retained | 100,000 | replace_hit_single | 1 / calls | 1 | 594,560 | 508,786 | 594,560 | 508,786 |
| hash-map | retained | 100,000 | replace_miss_single | 1 / calls | 1 | 347,829 | 262,055 | 347,829 | 262,055 |
| hash-map | retained | 100,000 | storage | 1 / calls | 1 | 95,475 | 10,032 | 95,475 | 10,032 |
| hash-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 593,666 | 507,892 | 593,666 | 507,892 |
| hash-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 684,049 | 598,275 | 684,049 | 598,275 |
| hash-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 677,213 | 591,439 | 677,213 | 591,439 |
| hash-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 347,614 | 261,840 | 347,614 | 261,840 |
| hash-map | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 8,496,280 | 8,410,180 | 265,508.75 | 262,818.12 |
| hash-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 400,483,180 | 400,397,353 | 4,004.83 | 4,003.97 |
| hash-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 360,683,695 | 360,597,868 | 3,606.84 | 3,605.98 |
| hash-map | retained | 100,000 | upsert_existing_single | 1 / calls | 1 | 594,186 | 508,412 | 594,186 | 508,412 |
| hash-map | retained | 100,000 | upsert_new_single | 1 / calls | 1 | 684,556 | 598,782 | 684,556 | 598,782 |
| hash-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 400,283,195 | 400,197,368 | 4,002.83 | 4,001.97 |
| hash-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 399,683,686 | 399,597,859 | 3,996.84 | 3,995.98 |
| hash-map | stable | 100 | all_false | 1 / calls | 1 | 196,264 | 110,101 | 196,264 | 110,101 |
| hash-map | stable | 100 | all_true | 1 / calls | 1 | 533,712 | 447,549 | 533,712 | 447,549 |
| hash-map | stable | 100 | any_false | 1 / calls | 1 | 533,764 | 447,601 | 533,764 | 447,601 |
| hash-map | stable | 100 | any_true | 1 / calls | 1 | 211,236 | 125,073 | 211,236 | 125,073 |
| hash-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 3,356,624 | 3,270,514 | 33,566.24 | 32,705.14 |
| hash-map | stable | 100 | clear_step32 | 32 / entries | 1 | 1,341,468 | 1,255,358 | 41,920.88 | 39,229.94 |
| hash-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 188,639 | 102,590 | 188,639 | 102,590 |
| hash-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 187,276 | 101,227 | 187,276 | 101,227 |
| hash-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 484,833 | 398,670 | 4,848.33 | 3,986.70 |
| hash-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 534,331 | 448,168 | 5,343.31 | 4,481.68 |
| hash-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 353,089 | 266,979 | 353,089 | 266,979 |
| hash-map | stable | 100 | edit_miss_single | 1 / calls | 1 | 185,963 | 99,853 | 185,963 | 99,853 |
| hash-map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 833,198 | 747,233 | 26,037.44 | 23,351.03 |
| hash-map | stable | 100 | find_hit | 1 / calls | 1 | 212,442 | 126,279 | 212,442 | 126,279 |
| hash-map | stable | 100 | find_miss | 1 / calls | 1 | 533,089 | 446,926 | 533,089 | 446,926 |
| hash-map | stable | 100 | fold_full | 100 / entries | 1 | 542,631 | 456,468 | 5,426.31 | 4,564.68 |
| hash-map | stable | 100 | for_each_full | 100 / entries | 1 | 535,385 | 449,222 | 5,353.85 | 4,492.22 |
| hash-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 472,419 | 386,287 | 14,763.09 | 12,071.47 |
| hash-map | stable | 100 | get_hit_single | 1 / calls | 1 | 189,391 | 103,228 | 189,391 | 103,228 |
| hash-map | stable | 100 | get_key_value_hit | 1 / calls | 1 | 190,188 | 104,139 | 190,188 | 104,139 |
| hash-map | stable | 100 | get_key_value_miss | 1 / calls | 1 | 187,857 | 101,808 | 187,857 | 101,808 |
| hash-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 407,398 | 321,266 | 12,731.19 | 10,039.56 |
| hash-map | stable | 100 | get_miss_single | 1 / calls | 1 | 187,740 | 101,577 | 187,740 | 101,577 |
| hash-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 351,734 | 265,624 | 351,734 | 265,624 |
| hash-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 909,681 | 823,602 | 28,427.53 | 25,737.56 |
| hash-map | stable | 100 | insert_new_single | 1 / calls | 1 | 360,883 | 274,773 | 360,883 | 274,773 |
| hash-map | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 361,795 | 275,685 | 361,795 | 275,685 |
| hash-map | stable | 100 | is_empty | 1 / calls | 1 | 177,795 | 92,130 | 177,795 | 92,130 |
| hash-map | stable | 100 | iter_full | 100 / entries | 1 | 535,152 | 448,989 | 5,351.52 | 4,489.89 |
| hash-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 325,323 | 239,051 | 10,166.34 | 7,470.34 |
| hash-map | stable | 100 | keys_full | 100 / entries | 1 | 485,572 | 399,409 | 4,855.72 | 3,994.09 |
| hash-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 484,655 | 398,492 | 4,846.55 | 3,984.92 |
| hash-map | stable | 100 | len | 1 / calls | 1 | 177,802 | 92,137 | 177,802 | 92,137 |
| hash-map | stable | 100 | new_empty | 1 / calls | 1 | 400,912 | 313,415 | 400,912 | 313,415 |
| hash-map | stable | 100 | populate | 100 / entry | 1 | 2,105,159 | 2,018,638 | 21,051.59 | 20,186.38 |
| hash-map | stable | 100 | put_existing_single | 1 / calls | 1 | 351,020 | 264,910 | 351,020 | 264,910 |
| hash-map | stable | 100 | put_new_single | 1 / calls | 1 | 360,169 | 274,059 | 360,169 | 274,059 |
| hash-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 354,160 | 268,050 | 354,160 | 268,050 |
| hash-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 185,826 | 99,716 | 185,826 | 99,716 |
| hash-map | stable | 100 | replace_hit_single | 1 / calls | 1 | 353,099 | 266,989 | 353,099 | 266,989 |
| hash-map | stable | 100 | replace_miss_single | 1 / calls | 1 | 185,997 | 99,887 | 185,997 | 99,887 |
| hash-map | stable | 100 | storage | 1 / calls | 1 | 176,418 | 90,753 | 176,418 | 90,753 |
| hash-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 352,205 | 266,095 | 352,205 | 266,095 |
| hash-map | stable | 100 | swap_new_single | 1 / calls | 1 | 360,874 | 274,764 | 360,874 | 274,764 |
| hash-map | stable | 100 | take_hit_single | 1 / calls | 1 | 354,601 | 268,491 | 354,601 | 268,491 |
| hash-map | stable | 100 | take_miss_single | 1 / calls | 1 | 185,782 | 99,672 | 185,782 | 99,672 |
| hash-map | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 832,912 | 746,947 | 26,028.50 | 23,342.09 |
| hash-map | stable | 100 | try_next_full | 100 / entries | 1 | 534,955 | 448,792 | 5,349.55 | 4,487.92 |
| hash-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 484,325 | 398,162 | 4,843.25 | 3,981.62 |
| hash-map | stable | 100 | upsert_existing_single | 1 / calls | 1 | 352,725 | 266,615 | 352,725 | 266,615 |
| hash-map | stable | 100 | upsert_new_single | 1 / calls | 1 | 361,379 | 275,269 | 361,379 | 275,269 |
| hash-map | stable | 100 | values_full | 100 / entries | 1 | 534,770 | 448,607 | 5,347.70 | 4,486.07 |
| hash-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 533,716 | 447,553 | 5,337.16 | 4,475.53 |
| hash-map | stable | 100,000 | all_false | 1 / calls | 1 | 286,907 | 200,858 | 286,907 | 200,858 |
| hash-map | stable | 100,000 | all_true | 1 / calls | 1 | 491,578,643 | 491,492,594 | 491,578,643 | 491,492,594 |
| hash-map | stable | 100,000 | any_false | 1 / calls | 1 | 491,678,595 | 491,592,546 | 491,678,595 | 491,592,546 |
| hash-map | stable | 100,000 | any_true | 1 / calls | 1 | 150,071,427 | 149,985,378 | 150,071,427 | 149,985,378 |
| hash-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,672,671,627 | 11,664,244,050 | 116,726.72 | 116,642.44 |
| hash-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 7,289,477 | 7,203,481 | 227,796.16 | 225,108.78 |
| hash-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 195,310 | 109,116 | 195,310 | 109,116 |
| hash-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 194,398 | 108,204 | 194,398 | 108,204 |
| hash-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 444,610,454 | 444,524,291 | 4,446.10 | 4,445.24 |
| hash-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 494,110,452 | 494,024,289 | 4,941.10 | 4,940.24 |
| hash-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 439,495 | 353,499 | 439,495 | 353,499 |
| hash-map | stable | 100,000 | edit_miss_single | 1 / calls | 1 | 192,597 | 106,601 | 192,597 | 106,601 |
| hash-map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 6,087,313 | 6,000,835 | 190,228.53 | 187,526.09 |
| hash-map | stable | 100,000 | find_hit | 1 / calls | 1 | 150,047,487 | 149,961,438 | 150,047,487 | 149,961,438 |
| hash-map | stable | 100,000 | find_miss | 1 / calls | 1 | 491,578,134 | 491,491,971 | 491,578,134 | 491,491,971 |
| hash-map | stable | 100,000 | fold_full | 100,000 / entries | 1 | 501,178,076 | 501,091,913 | 5,011.78 | 5,010.92 |
| hash-map | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 493,878,130 | 493,791,967 | 4,938.78 | 4,937.92 |
| hash-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 3,561,492 | 3,475,464 | 111,296.62 | 108,608.25 |
| hash-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 275,782 | 189,733 | 275,782 | 189,733 |
| hash-map | stable | 100,000 | get_key_value_hit | 1 / calls | 1 | 276,748 | 190,554 | 276,748 | 190,554 |
| hash-map | stable | 100,000 | get_key_value_miss | 1 / calls | 1 | 194,979 | 108,785 | 194,979 | 108,785 |
| hash-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 914,933 | 828,905 | 28,591.66 | 25,903.28 |
| hash-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 194,361 | 108,312 | 194,361 | 108,312 |
| hash-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 438,140 | 352,144 | 438,140 | 352,144 |
| hash-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,730,968 | 6,644,604 | 210,342.75 | 207,643.88 |
| hash-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 767,779 | 681,783 | 767,779 | 681,783 |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,069,412 | 982,947 | 1,069,412 | 982,947 |
| hash-map | stable | 100,000 | is_empty | 1 / calls | 1 | 177,915 | 92,250 | 177,915 | 92,250 |
| hash-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 494,477,297 | 494,391,134 | 4,944.77 | 4,943.91 |
| hash-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,688,582 | 2,602,413 | 84,018.19 | 81,325.41 |
| hash-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 444,577,617 | 444,491,454 | 4,445.78 | 4,444.91 |
| hash-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 444,110,776 | 444,024,613 | 4,441.11 | 4,440.25 |
| hash-map | stable | 100,000 | len | 1 / calls | 1 | 177,922 | 92,257 | 177,922 | 92,257 |
| hash-map | stable | 100,000 | new_empty | 1 / calls | 1 | 400,912 | 313,415 | 400,912 | 313,415 |
| hash-map | stable | 100,000 | populate | 100,000 / entry | 196 | 6,460,334,636 | 6,443,361,323 | 64,603.35 | 64,433.61 |
| hash-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 437,651 | 351,541 | 437,651 | 351,541 |
| hash-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 767,290 | 681,180 | 767,290 | 681,180 |
| hash-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 680,911 | 594,915 | 680,911 | 594,915 |
| hash-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 192,460 | 106,464 | 192,460 | 106,464 |
| hash-map | stable | 100,000 | replace_hit_single | 1 / calls | 1 | 439,505 | 353,509 | 439,505 | 353,509 |
| hash-map | stable | 100,000 | replace_miss_single | 1 / calls | 1 | 192,631 | 106,635 | 192,631 | 106,635 |
| hash-map | stable | 100,000 | storage | 1 / calls | 1 | 176,418 | 90,753 | 176,418 | 90,753 |
| hash-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 438,611 | 352,615 | 438,611 | 352,615 |
| hash-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 767,770 | 681,774 | 767,770 | 681,774 |
| hash-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 681,352 | 595,356 | 681,352 | 595,356 |
| hash-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 192,416 | 106,420 | 192,416 | 106,420 |
| hash-map | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 6,081,564 | 5,995,231 | 190,048.88 | 187,350.97 |
| hash-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 494,277,300 | 494,191,137 | 4,942.77 | 4,941.91 |
| hash-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 444,110,446 | 444,024,283 | 4,441.10 | 4,440.24 |
| hash-map | stable | 100,000 | upsert_existing_single | 1 / calls | 1 | 439,131 | 353,135 | 439,131 | 353,135 |
| hash-map | stable | 100,000 | upsert_new_single | 1 / calls | 1 | 768,277 | 682,281 | 768,277 | 682,281 |
| hash-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 494,077,315 | 493,991,152 | 4,940.77 | 4,939.91 |
| hash-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 493,510,437 | 493,424,274 | 4,935.10 | 4,934.24 |
| map | retained | 100 | all_false_first | 1 / entries | 1 | 116,451 | 30,624 | 116,451 | 30,624 |
| map | retained | 100 | all_true_full | 100 / entries | 1 | 190,969 | 105,142 | 1,909.69 | 1,051.42 |
| map | retained | 100 | any_first | 1 / entries | 1 | 116,480 | 30,653 | 116,480 | 30,653 |
| map | retained | 100 | any_miss_full | 100 / entries | 1 | 191,890 | 106,063 | 1,918.90 | 1,060.63 |
| map | retained | 100 | clear_all_bounded1024 | 100 / entries | 1 | 2,354,280 | 2,268,506 | 23,542.80 | 22,685.06 |
| map | retained | 100 | clear_budget32 | 32 / entries | 1 | 661,599 | 575,825 | 20,674.97 | 17,994.53 |
| map | retained | 100 | collect_seek75_page32 | 25 / entries | 1 | 142,347 | 56,520 | 5,693.88 | 2,260.80 |
| map | retained | 100 | contains_key_hit | 1 / entries | 1 | 102,180 | 16,353 | 102,180 | 16,353 |
| map | retained | 100 | contains_key_miss | 1 / entries | 1 | 105,231 | 19,404 | 105,231 | 19,404 |
| map | retained | 100 | copied | 100 / entries | 1 | 4,914,335 | 4,826,662 | 49,143.35 | 48,266.62 |
| map | retained | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 4,860,290 | 4,774,516 | 48,602.90 | 47,745.16 |
| map | retained | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 126,511 | 40,684 | 5,060.44 | 1,627.36 |
| map | retained | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 136,230 | 50,403 | 5,449.20 | 2,016.12 |
| map | retained | 100 | edit_hit_single | 1 / entries | 1 | 212,211 | 126,437 | 212,211 | 126,437 |
| map | retained | 100 | edit_miss_single | 1 / entries | 1 | 115,181 | 29,407 | 115,181 | 29,407 |
| map | retained | 100 | extend_existing32 | 32 / entries | 1 | 1,364,103 | 1,278,329 | 42,628.22 | 39,947.78 |
| map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,372,388 | 1,286,614 | 42,887.12 | 40,206.69 |
| map | retained | 100 | extend_new32 | 32 / entries | 1 | 1,678,245 | 1,592,471 | 52,445.16 | 49,764.72 |
| map | retained | 100 | filter_map_half | 100 / entries | 1 | 2,578,595 | 2,490,922 | 25,785.95 | 24,909.22 |
| map | retained | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,525,507 | 2,439,733 | 25,255.07 | 24,397.33 |
| map | retained | 100 | find_first | 1 / entries | 1 | 116,470 | 30,643 | 116,470 | 30,643 |
| map | retained | 100 | find_last | 100 / entries | 1 | 191,626 | 105,799 | 1,916.26 | 1,057.99 |
| map | retained | 100 | find_middle | 51 / entries | 1 | 151,539 | 65,712 | 2,971.35 | 1,288.47 |
| map | retained | 100 | find_miss_full | 100 / entries | 1 | 191,773 | 105,946 | 1,917.73 | 1,059.46 |
| map | retained | 100 | first | 1 / calls | 1 | 116,970 | 31,143 | 116,970 | 31,143 |
| map | retained | 100 | fold | 100 / entries | 1 | 199,797 | 113,970 | 1,997.97 | 1,139.70 |
| map | retained | 100 | for_each | 100 / entries | 1 | 191,957 | 106,130 | 1,919.57 | 1,061.30 |
| map | retained | 100 | from_iter | 100 / entries | 1 | 4,748,401 | 4,660,741 | 47,484.01 | 46,607.41 |
| map | retained | 100 | get_hit_batch32 | 32 / entries | 1 | 335,295 | 249,468 | 10,477.97 | 7,795.88 |
| map | retained | 100 | get_hit_single | 1 / entries | 1 | 102,638 | 16,811 | 102,638 | 16,811 |
| map | retained | 100 | get_key_value_hit | 1 / entries | 1 | 102,498 | 16,671 | 102,498 | 16,671 |
| map | retained | 100 | get_key_value_miss | 1 / entries | 1 | 105,173 | 19,346 | 105,173 | 19,346 |
| map | retained | 100 | get_miss_single | 1 / entries | 1 | 105,296 | 19,469 | 105,296 | 19,469 |
| map | retained | 100 | insert_existing_single | 1 / entries | 1 | 207,834 | 122,060 | 207,834 | 122,060 |
| map | retained | 100 | insert_new_single | 1 / entries | 1 | 211,374 | 125,600 | 211,374 | 125,600 |
| map | retained | 100 | is_empty | 1 / calls | 1 | 97,029 | 11,586 | 97,029 | 11,586 |
| map | retained | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 136,397 | 50,570 | 5,455.88 | 2,022.80 |
| map | retained | 100 | iter_full | 100 / entries | 1 | 193,715 | 107,888 | 1,937.15 | 1,078.88 |
| map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 136,469 | 50,642 | 4,264.66 | 1,582.56 |
| map | retained | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 142,258 | 56,431 | 4,445.56 | 1,763.47 |
| map | retained | 100 | iter_rev_full | 100 / entries | 1 | 203,408 | 117,581 | 2,034.08 | 1,175.81 |
| map | retained | 100 | iter_rev_prefix32 | 32 / entries | 1 | 146,440 | 60,613 | 4,576.25 | 1,894.16 |
| map | retained | 100 | keys_full | 100 / entries | 1 | 160,962 | 75,135 | 1,609.62 | 751.35 |
| map | retained | 100 | keys_prefix32 | 32 / entries | 1 | 124,572 | 38,745 | 3,892.88 | 1,210.78 |
| map | retained | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 132,951 | 47,124 | 5,318.04 | 1,884.96 |
| map | retained | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 127,596 | 41,769 | 5,103.84 | 1,670.76 |
| map | retained | 100 | keys_rev_full | 100 / entries | 1 | 168,836 | 83,009 | 1,688.36 | 830.09 |
| map | retained | 100 | keys_rev_prefix32 | 32 / entries | 1 | 132,806 | 46,979 | 4,150.19 | 1,468.09 |
| map | retained | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 127,540 | 41,713 | 5,101.60 | 1,668.52 |
| map | retained | 100 | last | 1 / calls | 1 | 119,310 | 33,483 | 119,310 | 33,483 |
| map | retained | 100 | len | 1 / calls | 1 | 97,027 | 11,584 | 97,027 | 11,584 |
| map | retained | 100 | new | 1 / calls | 1 | 244,217 | 156,955 | 244,217 | 156,955 |
| map | retained | 100 | pop_first | 1 / entries | 1 | 217,816 | 132,042 | 217,816 | 132,042 |
| map | retained | 100 | pop_last | 1 / entries | 1 | 210,710 | 124,936 | 210,710 | 124,936 |
| map | retained | 100 | populate | 100 / entry | 1 | 4,743,392 | 4,657,946 | 47,433.92 | 46,579.46 |
| map | retained | 100 | put_existing_single | 1 / entries | 1 | 207,144 | 121,370 | 207,144 | 121,370 |
| map | retained | 100 | put_new_single | 1 / entries | 1 | 210,684 | 124,910 | 210,684 | 124,910 |
| map | retained | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 147,311 | 61,484 | 5,892.44 | 2,459.36 |
| map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 141,226 | 55,399 | 5,649.04 | 2,215.96 |
| map | retained | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 133,203 | 47,376 | 5,328.12 | 1,895.04 |
| map | retained | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 127,366 | 41,539 | 5,094.64 | 1,661.56 |
| map | retained | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 146,109 | 60,282 | 5,844.36 | 2,411.28 |
| map | retained | 100 | read_page_seek75_page32 | 25 / entries | 1 | 140,267 | 54,440 | 5,610.68 | 2,177.60 |
| map | retained | 100 | remove_hit_single | 1 / entries | 1 | 291,027 | 205,253 | 291,027 | 205,253 |
| map | retained | 100 | remove_miss_single | 1 / entries | 1 | 115,178 | 29,404 | 115,178 | 29,404 |
| map | retained | 100 | replace_hit_single | 1 / entries | 1 | 212,164 | 126,390 | 212,164 | 126,390 |
| map | retained | 100 | replace_miss_single | 1 / entries | 1 | 115,126 | 29,352 | 115,126 | 29,352 |
| map | retained | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,193,855 | 4,108,081 | 41,938.55 | 41,080.81 |
| map | retained | 100 | retain_budget32 | 32 / entries | 1 | 973,643 | 887,869 | 30,426.34 | 27,745.91 |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 129,907 | 44,080 | 4,059.59 | 1,377.50 |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 142,034 | 56,207 | 4,438.56 | 1,756.47 |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 129,421 | 43,594 | 4,044.41 | 1,362.31 |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 129,411 | 43,584 | 4,044.09 | 1,362 |
| map | retained | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 141,136 | 55,309 | 4,410.50 | 1,728.41 |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 141,003 | 55,176 | 4,406.34 | 1,724.25 |
| map | retained | 100 | storage | 1 / calls | 1 | 95,542 | 10,099 | 95,542 | 10,099 |
| map | retained | 100 | swap_existing_single | 1 / entries | 1 | 208,264 | 122,490 | 208,264 | 122,490 |
| map | retained | 100 | swap_new_single | 1 / entries | 1 | 211,405 | 125,631 | 211,405 | 125,631 |
| map | retained | 100 | take_entry_hit_single | 1 / entries | 1 | 291,632 | 205,858 | 291,632 | 205,858 |
| map | retained | 100 | take_entry_miss_single | 1 / entries | 1 | 115,148 | 29,374 | 115,148 | 29,374 |
| map | retained | 100 | take_hit_single | 1 / entries | 1 | 291,416 | 205,642 | 291,416 | 205,642 |
| map | retained | 100 | take_miss_single | 1 / entries | 1 | 115,161 | 29,387 | 115,161 | 29,387 |
| map | retained | 100 | try_extend_new32 | 32 / entries | 1 | 1,678,029 | 1,592,255 | 52,438.41 | 49,757.97 |
| map | retained | 100 | try_fold_full | 100 / entries | 1 | 291,863 | 206,036 | 2,918.63 | 2,060.36 |
| map | retained | 100 | try_fold_prefix32 | 32 / entries | 1 | 168,113 | 82,286 | 5,253.53 | 2,571.44 |
| map | retained | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 126,032 | 40,205 | 5,041.28 | 1,608.20 |
| map | retained | 100 | try_next_seek75_page32 | 25 / entries | 1 | 135,904 | 50,077 | 5,436.16 | 2,003.08 |
| map | retained | 100 | upsert_existing_single | 1 / entries | 1 | 212,215 | 126,441 | 212,215 | 126,441 |
| map | retained | 100 | upsert_new_single | 1 / entries | 1 | 229,946 | 144,172 | 229,946 | 144,172 |
| map | retained | 100 | values_full | 100 / entries | 1 | 192,781 | 106,954 | 1,927.81 | 1,069.54 |
| map | retained | 100 | values_prefix32 | 32 / entries | 1 | 135,875 | 50,048 | 4,246.09 | 1,564 |
| map | retained | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 135,757 | 49,930 | 5,430.28 | 1,997.20 |
| map | retained | 100,000 | all_false_first | 1 / entries | 1 | 194,622 | 108,795 | 194,622 | 108,795 |
| map | retained | 100,000 | all_true_full | 100,000 / entries | 1 | 95,313,392 | 95,227,565 | 953.13 | 952.28 |
| map | retained | 100,000 | any_first | 1 / entries | 1 | 194,651 | 108,824 | 194,651 | 108,824 |
| map | retained | 100,000 | any_miss_full | 100,000 / entries | 1 | 96,213,413 | 96,127,586 | 962.13 | 961.28 |
| map | retained | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 5,562,190,038 | 5,553,784,186 | 55,621.90 | 55,537.84 |
| map | retained | 100,000 | clear_budget32 | 32 / entries | 1 | 3,215,013 | 3,129,239 | 100,469.16 | 97,788.72 |
| map | retained | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 800,043 | 714,216 | 25,001.34 | 22,319.25 |
| map | retained | 100,000 | contains_key_hit | 1 / entries | 1 | 352,857 | 267,030 | 352,857 | 267,030 |
| map | retained | 100,000 | contains_key_miss | 1 / entries | 1 | 345,941 | 260,114 | 345,941 | 260,114 |
| map | retained | 100,000 | copied | 100,000 / entries | 1 | 5,040,409,558 | 5,040,321,891 | 50,404.10 | 50,403.22 |
| map | retained | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 5,609,245,906 | 5,600,840,054 | 56,092.46 | 56,008.40 |
| map | retained | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 539,820 | 453,993 | 16,869.38 | 14,187.28 |
| map | retained | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 793,021 | 707,194 | 24,781.91 | 22,099.81 |
| map | retained | 100,000 | edit_hit_single | 1 / entries | 1 | 708,512 | 622,738 | 708,512 | 622,738 |
| map | retained | 100,000 | edit_miss_single | 1 / entries | 1 | 356,078 | 270,304 | 356,078 | 270,304 |
| map | retained | 100,000 | extend_existing32 | 32 / entries | 1 | 9,063,319 | 8,977,545 | 283,228.72 | 280,548.28 |
| map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,300,648 | 2,214,874 | 71,895.25 | 69,214.81 |
| map | retained | 100,000 | extend_new32 | 32 / entries | 1 | 2,950,355 | 2,864,581 | 92,198.59 | 89,518.16 |
| map | retained | 100,000 | filter_map_half | 100,000 / entries | 1 | 2,560,599,167 | 2,560,511,500 | 25,605.99 | 25,605.12 |
| map | retained | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 3,089,652,909 | 3,081,247,057 | 30,896.53 | 30,812.47 |
| map | retained | 100,000 | find_first | 1 / entries | 1 | 194,641 | 108,814 | 194,641 | 108,814 |
| map | retained | 100,000 | find_last | 100,000 / entries | 1 | 96,113,249 | 96,027,422 | 961.13 | 960.27 |
| map | retained | 100,000 | find_middle | 50,001 / entries | 1 | 52,516,894 | 52,431,067 | 1,050.32 | 1,048.60 |
| map | retained | 100,000 | find_miss_full | 100,000 / entries | 1 | 96,113,396 | 96,027,569 | 961.13 | 960.28 |
| map | retained | 100,000 | first | 1 / calls | 1 | 195,141 | 109,314 | 195,141 | 109,314 |
| map | retained | 100,000 | fold | 100,000 / entries | 1 | 104,313,211 | 104,227,384 | 1,043.13 | 1,042.27 |
| map | retained | 100,000 | for_each | 100,000 / entries | 1 | 97,012,671 | 96,926,844 | 970.13 | 969.27 |
| map | retained | 100,000 | from_iter | 100,000 / entries | 1 | 5,041,378,857 | 5,041,291,153 | 50,413.79 | 50,412.91 |
| map | retained | 100,000 | get_hit_batch32 | 32 / entries | 1 | 4,540,586 | 4,454,904 | 141,893.31 | 139,215.75 |
| map | retained | 100,000 | get_hit_single | 1 / entries | 1 | 433,306 | 347,479 | 433,306 | 347,479 |
| map | retained | 100,000 | get_key_value_hit | 1 / entries | 1 | 433,172 | 347,345 | 433,172 | 347,345 |
| map | retained | 100,000 | get_key_value_miss | 1 / entries | 1 | 345,880 | 260,053 | 345,880 | 260,053 |
| map | retained | 100,000 | get_miss_single | 1 / entries | 1 | 345,997 | 260,170 | 345,997 | 260,170 |
| map | retained | 100,000 | insert_existing_single | 1 / entries | 1 | 707,132 | 621,358 | 707,132 | 621,358 |
| map | retained | 100,000 | insert_new_single | 1 / entries | 1 | 692,686 | 606,912 | 692,686 | 606,912 |
| map | retained | 100,000 | is_empty | 1 / calls | 1 | 97,038 | 11,595 | 97,038 | 11,595 |
| map | retained | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 793,244 | 707,417 | 24,788.88 | 22,106.78 |
| map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 98,213,229 | 98,127,402 | 982.13 | 981.27 |
| map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 375,409 | 289,582 | 11,731.53 | 9,049.44 |
| map | retained | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 666,216 | 580,389 | 20,819.25 | 18,137.16 |
| map | retained | 100,000 | iter_rev_full | 100,000 / entries | 1 | 101,895,370 | 101,809,543 | 1,018.95 | 1,018.10 |
| map | retained | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 589,464 | 503,637 | 18,420.75 | 15,738.66 |
| map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 67,419,151 | 67,333,324 | 674.19 | 673.33 |
| map | retained | 100,000 | keys_prefix32 | 32 / entries | 1 | 283,871 | 198,044 | 8,870.97 | 6,188.88 |
| map | retained | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 580,265 | 494,438 | 18,133.28 | 15,451.19 |
| map | retained | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 540,970 | 455,143 | 16,905.31 | 14,223.22 |
| map | retained | 100,000 | keys_rev_full | 100,000 / entries | 1 | 70,014,250 | 69,928,423 | 700.14 | 699.28 |
| map | retained | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 496,051 | 410,224 | 15,501.59 | 12,819.50 |
| map | retained | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 541,166 | 455,339 | 16,911.44 | 14,229.34 |
| map | retained | 100,000 | last | 1 / calls | 1 | 367,919 | 282,092 | 367,919 | 282,092 |
| map | retained | 100,000 | len | 1 / calls | 1 | 97,036 | 11,593 | 97,036 | 11,593 |
| map | retained | 100,000 | new | 1 / calls | 1 | 244,272 | 156,966 | 244,272 | 156,966 |
| map | retained | 100,000 | pop_first | 1 / entries | 1 | 291,219 | 205,445 | 291,219 | 205,445 |
| map | retained | 100,000 | pop_last | 1 / entries | 1 | 536,947 | 451,173 | 536,947 | 451,173 |
| map | retained | 100,000 | populate | 100,000 / entry | 196 | 6,908,545,112 | 6,891,488,004 | 69,085.45 | 68,914.88 |
| map | retained | 100,000 | put_existing_single | 1 / entries | 1 | 706,442 | 620,668 | 706,442 | 620,668 |
| map | retained | 100,000 | put_new_single | 1 / entries | 1 | 691,996 | 606,222 | 691,996 | 606,222 |
| map | retained | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 838,445 | 752,618 | 26,201.41 | 23,519.31 |
| map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 798,496 | 712,669 | 24,953 | 22,270.91 |
| map | retained | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 581,571 | 495,744 | 18,174.09 | 15,492 |
| map | retained | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 540,871 | 455,044 | 16,902.22 | 14,220.12 |
| map | retained | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 838,172 | 752,345 | 26,192.88 | 23,510.78 |
| map | retained | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 797,438 | 711,611 | 24,919.94 | 22,237.84 |
| map | retained | 100,000 | remove_hit_single | 1 / entries | 1 | 545,377 | 459,603 | 545,377 | 459,603 |
| map | retained | 100,000 | remove_miss_single | 1 / entries | 1 | 356,375 | 270,601 | 356,375 | 270,601 |
| map | retained | 100,000 | replace_hit_single | 1 / entries | 1 | 708,465 | 622,691 | 708,465 | 622,691 |
| map | retained | 100,000 | replace_miss_single | 1 / entries | 1 | 356,023 | 270,249 | 356,023 | 270,249 |
| map | retained | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 5,902,241,423 | 5,893,835,571 | 59,022.41 | 58,938.36 |
| map | retained | 100,000 | retain_budget32 | 32 / entries | 1 | 2,036,821 | 1,951,047 | 63,650.66 | 60,970.22 |
| map | retained | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 493,751 | 407,924 | 15,429.72 | 12,747.62 |
| map | retained | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 666,706 | 580,879 | 20,834.56 | 18,152.47 |
| map | retained | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 493,265 | 407,438 | 15,414.53 | 12,732.44 |
| map | retained | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 493,255 | 407,428 | 15,414.22 | 12,732.12 |
| map | retained | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 665,094 | 579,267 | 20,784.19 | 18,102.09 |
| map | retained | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 665,675 | 579,848 | 20,802.34 | 18,120.25 |
| map | retained | 100,000 | storage | 1 / calls | 1 | 95,542 | 10,099 | 95,542 | 10,099 |
| map | retained | 100,000 | swap_existing_single | 1 / entries | 1 | 707,563 | 621,789 | 707,563 | 621,789 |
| map | retained | 100,000 | swap_new_single | 1 / entries | 1 | 692,718 | 606,944 | 692,718 | 606,944 |
| map | retained | 100,000 | take_entry_hit_single | 1 / entries | 1 | 626,043 | 540,269 | 626,043 | 540,269 |
| map | retained | 100,000 | take_entry_miss_single | 1 / entries | 1 | 356,842 | 271,068 | 356,842 | 271,068 |
| map | retained | 100,000 | take_hit_single | 1 / entries | 1 | 625,767 | 539,993 | 625,767 | 539,993 |
| map | retained | 100,000 | take_miss_single | 1 / entries | 1 | 356,359 | 270,585 | 356,359 | 270,585 |
| map | retained | 100,000 | try_extend_new32 | 32 / entries | 1 | 2,956,990 | 2,871,216 | 92,405.94 | 89,725.50 |
| map | retained | 100,000 | try_fold_full | 100,000 / entries | 1 | 196,013,577 | 195,927,750 | 1,960.14 | 1,959.28 |
| map | retained | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 407,053 | 321,226 | 12,720.41 | 10,038.31 |
| map | retained | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 539,312 | 453,485 | 16,853.50 | 14,171.41 |
| map | retained | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 792,698 | 706,871 | 24,771.81 | 22,089.72 |
| map | retained | 100,000 | upsert_existing_single | 1 / entries | 1 | 708,516 | 622,742 | 708,516 | 622,742 |
| map | retained | 100,000 | upsert_new_single | 1 / entries | 1 | 712,155 | 626,381 | 712,155 | 626,381 |
| map | retained | 100,000 | values_full | 100,000 / entries | 1 | 97,712,795 | 97,626,968 | 977.13 | 976.27 |
| map | retained | 100,000 | values_prefix32 | 32 / entries | 1 | 374,815 | 288,988 | 11,712.97 | 9,030.88 |
| map | retained | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 792,531 | 706,704 | 24,766.59 | 22,084.50 |
| map | stable | 100 | all_false_first | 1 / entries | 1 | 206,020 | 119,854 | 206,020 | 119,854 |
| map | stable | 100 | all_true_full | 100 / entries | 1 | 283,322 | 197,156 | 2,833.22 | 1,971.56 |
| map | stable | 100 | any_first | 1 / entries | 1 | 206,049 | 119,883 | 206,049 | 119,883 |
| map | stable | 100 | any_miss_full | 100 / entries | 1 | 284,243 | 198,077 | 2,842.43 | 1,980.77 |
| map | stable | 100 | clear_all_bounded1024 | 100 / entries | 1 | 2,617,664 | 2,531,551 | 26,176.64 | 25,315.51 |
| map | stable | 100 | clear_budget32 | 32 / entries | 1 | 865,214 | 779,101 | 27,037.94 | 24,346.91 |
| map | stable | 100 | collect_seek75_page32 | 25 / entries | 1 | 232,612 | 146,446 | 9,304.48 | 5,857.84 |
| map | stable | 100 | contains_key_hit | 1 / entries | 1 | 192,075 | 105,909 | 192,075 | 105,909 |
| map | stable | 100 | contains_key_miss | 1 / entries | 1 | 195,126 | 108,960 | 195,126 | 108,960 |
| map | stable | 100 | copied | 100 / entries | 1 | 5,375,860 | 5,287,848 | 53,758.60 | 52,878.48 |
| map | stable | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 5,326,951 | 5,240,838 | 53,269.51 | 52,408.38 |
| map | stable | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 216,956 | 130,790 | 8,678.24 | 5,231.60 |
| map | stable | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 226,499 | 140,333 | 9,059.96 | 5,613.32 |
| map | stable | 100 | edit_hit_single | 1 / entries | 1 | 381,762 | 295,649 | 381,762 | 295,649 |
| map | stable | 100 | edit_miss_single | 1 / entries | 1 | 204,814 | 118,701 | 204,814 | 118,701 |
| map | stable | 100 | extend_existing32 | 32 / entries | 1 | 1,746,520 | 1,660,407 | 54,578.75 | 51,887.72 |
| map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,754,805 | 1,668,692 | 54,837.66 | 52,146.62 |
| map | stable | 100 | extend_new32 | 32 / entries | 1 | 2,057,519 | 1,971,406 | 64,297.47 | 61,606.44 |
| map | stable | 100 | filter_map_half | 100 / entries | 1 | 2,699,119 | 2,611,107 | 26,991.19 | 26,111.07 |
| map | stable | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,649,257 | 2,563,144 | 26,492.57 | 25,631.44 |
| map | stable | 100 | find_first | 1 / entries | 1 | 206,039 | 119,873 | 206,039 | 119,873 |
| map | stable | 100 | find_last | 100 / entries | 1 | 283,979 | 197,813 | 2,839.79 | 1,978.13 |
| map | stable | 100 | find_middle | 51 / entries | 1 | 242,500 | 156,334 | 4,754.90 | 3,065.37 |
| map | stable | 100 | find_miss_full | 100 / entries | 1 | 284,126 | 197,960 | 2,841.26 | 1,979.60 |
| map | stable | 100 | first | 1 / calls | 1 | 206,539 | 120,373 | 206,539 | 120,373 |
| map | stable | 100 | fold | 100 / entries | 1 | 292,150 | 205,984 | 2,921.50 | 2,059.84 |
| map | stable | 100 | for_each | 100 / entries | 1 | 284,310 | 198,144 | 2,843.10 | 1,981.44 |
| map | stable | 100 | from_iter | 100 / entries | 1 | 5,183,387 | 5,095,388 | 51,833.87 | 50,953.88 |
| map | stable | 100 | get_hit_batch32 | 32 / entries | 1 | 668,844 | 582,678 | 20,901.38 | 18,208.69 |
| map | stable | 100 | get_hit_single | 1 / entries | 1 | 192,403 | 106,237 | 192,403 | 106,237 |
| map | stable | 100 | get_key_value_hit | 1 / entries | 1 | 192,497 | 106,331 | 192,497 | 106,331 |
| map | stable | 100 | get_key_value_miss | 1 / entries | 1 | 195,068 | 108,902 | 195,068 | 108,902 |
| map | stable | 100 | get_miss_single | 1 / entries | 1 | 194,957 | 108,791 | 194,957 | 108,791 |
| map | stable | 100 | insert_existing_single | 1 / entries | 1 | 377,281 | 291,168 | 377,281 | 291,168 |
| map | stable | 100 | insert_new_single | 1 / entries | 1 | 380,821 | 294,708 | 380,821 | 294,708 |
| map | stable | 100 | is_empty | 1 / calls | 1 | 177,968 | 92,294 | 177,968 | 92,294 |
| map | stable | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 226,666 | 140,500 | 9,066.64 | 5,620 |
| map | stable | 100 | iter_full | 100 / entries | 1 | 286,068 | 199,902 | 2,860.68 | 1,999.02 |
| map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 226,734 | 140,568 | 7,085.44 | 4,392.75 |
| map | stable | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 232,527 | 146,361 | 7,266.47 | 4,573.78 |
| map | stable | 100 | iter_rev_full | 100 / entries | 1 | 295,761 | 209,595 | 2,957.61 | 2,095.95 |
| map | stable | 100 | iter_rev_prefix32 | 32 / entries | 1 | 236,705 | 150,539 | 7,397.03 | 4,704.34 |
| map | stable | 100 | keys_full | 100 / entries | 1 | 253,755 | 167,589 | 2,537.55 | 1,675.89 |
| map | stable | 100 | keys_prefix32 | 32 / entries | 1 | 215,013 | 128,847 | 6,719.16 | 4,026.47 |
| map | stable | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 223,630 | 137,464 | 8,945.20 | 5,498.56 |
| map | stable | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 218,275 | 132,109 | 8,731 | 5,284.36 |
| map | stable | 100 | keys_rev_full | 100 / entries | 1 | 261,629 | 175,463 | 2,616.29 | 1,754.63 |
| map | stable | 100 | keys_rev_prefix32 | 32 / entries | 1 | 223,247 | 137,081 | 6,976.47 | 4,283.78 |
| map | stable | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 217,985 | 131,819 | 8,719.40 | 5,272.76 |
| map | stable | 100 | last | 1 / calls | 1 | 209,071 | 122,905 | 209,071 | 122,905 |
| map | stable | 100 | len | 1 / calls | 1 | 177,966 | 92,292 | 177,966 | 92,292 |
| map | stable | 100 | new | 1 / calls | 1 | 401,639 | 314,041 | 401,639 | 314,041 |
| map | stable | 100 | pop_first | 1 / entries | 1 | 387,460 | 301,347 | 387,460 | 301,347 |
| map | stable | 100 | pop_last | 1 / entries | 1 | 380,350 | 294,237 | 380,350 | 294,237 |
| map | stable | 100 | populate | 100 / entry | 1 | 5,248,131 | 5,162,227 | 52,481.31 | 51,622.27 |
| map | stable | 100 | put_existing_single | 1 / entries | 1 | 376,591 | 290,478 | 376,591 | 290,478 |
| map | stable | 100 | put_new_single | 1 / entries | 1 | 380,131 | 294,018 | 380,131 | 294,018 |
| map | stable | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 241,412 | 155,246 | 9,656.48 | 6,209.84 |
| map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 235,093 | 148,927 | 9,403.72 | 5,957.08 |
| map | stable | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 223,882 | 137,716 | 8,955.28 | 5,508.64 |
| map | stable | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 218,045 | 131,879 | 8,721.80 | 5,275.16 |
| map | stable | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 240,210 | 154,044 | 9,608.40 | 6,161.76 |
| map | stable | 100 | read_page_seek75_page32 | 25 / entries | 1 | 234,368 | 148,202 | 9,374.72 | 5,928.08 |
| map | stable | 100 | remove_hit_single | 1 / entries | 1 | 467,683 | 381,570 | 467,683 | 381,570 |
| map | stable | 100 | remove_miss_single | 1 / entries | 1 | 204,811 | 118,698 | 204,811 | 118,698 |
| map | stable | 100 | replace_hit_single | 1 / entries | 1 | 381,715 | 295,602 | 381,715 | 295,602 |
| map | stable | 100 | replace_miss_single | 1 / entries | 1 | 204,759 | 118,646 | 204,759 | 118,646 |
| map | stable | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,890,396 | 4,804,283 | 48,903.96 | 48,042.83 |
| map | stable | 100 | retain_budget32 | 32 / entries | 1 | 1,259,071 | 1,172,958 | 39,345.97 | 36,654.94 |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 220,352 | 134,186 | 6,886 | 4,193.31 |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 232,303 | 146,137 | 7,259.47 | 4,566.78 |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 219,866 | 133,700 | 6,870.81 | 4,178.12 |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 219,856 | 133,690 | 6,870.50 | 4,177.81 |
| map | stable | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 231,405 | 145,239 | 7,231.41 | 4,538.72 |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 231,272 | 145,106 | 7,227.25 | 4,534.56 |
| map | stable | 100 | storage | 1 / calls | 1 | 176,481 | 90,807 | 176,481 | 90,807 |
| map | stable | 100 | swap_existing_single | 1 / entries | 1 | 377,815 | 291,702 | 377,815 | 291,702 |
| map | stable | 100 | swap_new_single | 1 / entries | 1 | 380,852 | 294,739 | 380,852 | 294,739 |
| map | stable | 100 | take_entry_hit_single | 1 / entries | 1 | 469,306 | 383,193 | 469,306 | 383,193 |
| map | stable | 100 | take_entry_miss_single | 1 / entries | 1 | 205,015 | 118,902 | 205,015 | 118,902 |
| map | stable | 100 | take_hit_single | 1 / entries | 1 | 468,856 | 382,743 | 468,856 | 382,743 |
| map | stable | 100 | take_miss_single | 1 / entries | 1 | 204,794 | 118,681 | 204,794 | 118,681 |
| map | stable | 100 | try_extend_new32 | 32 / entries | 1 | 2,057,303 | 1,971,190 | 64,290.72 | 61,599.69 |
| map | stable | 100 | try_fold_full | 100 / entries | 1 | 384,216 | 298,050 | 3,842.16 | 2,980.50 |
| map | stable | 100 | try_fold_prefix32 | 32 / entries | 1 | 258,378 | 172,212 | 8,074.31 | 5,381.62 |
| map | stable | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 216,477 | 130,311 | 8,659.08 | 5,212.44 |
| map | stable | 100 | try_next_seek75_page32 | 25 / entries | 1 | 226,169 | 140,003 | 9,046.76 | 5,600.12 |
| map | stable | 100 | upsert_existing_single | 1 / entries | 1 | 381,766 | 295,653 | 381,766 | 295,653 |
| map | stable | 100 | upsert_new_single | 1 / entries | 1 | 406,449 | 320,336 | 406,449 | 320,336 |
| map | stable | 100 | values_full | 100 / entries | 1 | 285,134 | 198,968 | 2,851.34 | 1,989.68 |
| map | stable | 100 | values_prefix32 | 32 / entries | 1 | 226,140 | 139,974 | 7,066.88 | 4,374.19 |
| map | stable | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 226,026 | 139,860 | 9,041.04 | 5,594.40 |
| map | stable | 100,000 | all_false_first | 1 / entries | 1 | 207,683 | 121,517 | 207,683 | 121,517 |
| map | stable | 100,000 | all_true_full | 100,000 / entries | 1 | 98,523,141 | 98,436,975 | 985.23 | 984.37 |
| map | stable | 100,000 | any_first | 1 / entries | 1 | 207,712 | 121,546 | 207,712 | 121,546 |
| map | stable | 100,000 | any_miss_full | 100,000 / entries | 1 | 99,423,162 | 99,336,996 | 994.23 | 993.37 |
| map | stable | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 6,143,880,224 | 6,135,441,150 | 61,438.80 | 61,354.41 |
| map | stable | 100,000 | clear_budget32 | 32 / entries | 1 | 3,635,359 | 3,549,246 | 113,604.97 | 110,913.94 |
| map | stable | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 254,496 | 168,330 | 7,953 | 5,260.31 |
| map | stable | 100,000 | contains_key_hit | 1 / entries | 1 | 206,006 | 119,840 | 206,006 | 119,840 |
| map | stable | 100,000 | contains_key_miss | 1 / entries | 1 | 199,090 | 112,924 | 199,090 | 112,924 |
| map | stable | 100,000 | copied | 100,000 / entries | 1 | 6,061,843,105 | 6,061,755,077 | 60,618.43 | 60,617.55 |
| map | stable | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 6,206,747,438 | 6,198,308,364 | 62,067.47 | 61,983.08 |
| map | stable | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 234,537 | 148,371 | 7,329.28 | 4,636.59 |
| map | stable | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 247,474 | 161,308 | 7,733.56 | 5,040.88 |
| map | stable | 100,000 | edit_hit_single | 1 / entries | 1 | 641,551 | 555,438 | 641,551 | 555,438 |
| map | stable | 100,000 | edit_miss_single | 1 / entries | 1 | 209,199 | 123,086 | 209,199 | 123,086 |
| map | stable | 100,000 | extend_existing32 | 32 / entries | 1 | 8,757,352 | 8,671,239 | 273,667.25 | 270,976.22 |
| map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,714,681 | 2,628,568 | 84,833.78 | 82,142.75 |
| map | stable | 100,000 | extend_new32 | 32 / entries | 1 | 3,443,862 | 3,357,749 | 107,620.69 | 104,929.66 |
| map | stable | 100,000 | filter_map_half | 100,000 / entries | 1 | 3,069,256,656 | 3,069,168,628 | 30,692.57 | 30,691.69 |
| map | stable | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 3,162,483,241 | 3,154,044,167 | 31,624.83 | 31,540.44 |
| map | stable | 100,000 | find_first | 1 / entries | 1 | 207,702 | 121,536 | 207,702 | 121,536 |
| map | stable | 100,000 | find_last | 100,000 / entries | 1 | 99,322,998 | 99,236,832 | 993.23 | 992.37 |
| map | stable | 100,000 | find_middle | 50,001 / entries | 1 | 54,169,691 | 54,083,525 | 1,083.37 | 1,081.65 |
| map | stable | 100,000 | find_miss_full | 100,000 / entries | 1 | 99,323,145 | 99,236,979 | 993.23 | 992.37 |
| map | stable | 100,000 | first | 1 / calls | 1 | 208,202 | 122,036 | 208,202 | 122,036 |
| map | stable | 100,000 | fold | 100,000 / entries | 1 | 107,522,960 | 107,436,794 | 1,075.23 | 1,074.37 |
| map | stable | 100,000 | for_each | 100,000 / entries | 1 | 100,222,420 | 100,136,254 | 1,002.22 | 1,001.36 |
| map | stable | 100,000 | from_iter | 100,000 / entries | 1 | 6,058,993,983 | 6,058,905,929 | 60,589.94 | 60,589.06 |
| map | stable | 100,000 | get_hit_batch32 | 32 / entries | 1 | 1,625,773 | 1,539,730 | 50,805.41 | 48,116.56 |
| map | stable | 100,000 | get_hit_single | 1 / entries | 1 | 206,559 | 120,393 | 206,559 | 120,393 |
| map | stable | 100,000 | get_key_value_hit | 1 / entries | 1 | 206,425 | 120,259 | 206,425 | 120,259 |
| map | stable | 100,000 | get_key_value_miss | 1 / entries | 1 | 199,029 | 112,863 | 199,029 | 112,863 |
| map | stable | 100,000 | get_miss_single | 1 / entries | 1 | 199,146 | 112,980 | 199,146 | 112,980 |
| map | stable | 100,000 | insert_existing_single | 1 / entries | 1 | 639,842 | 553,729 | 639,842 | 553,729 |
| map | stable | 100,000 | insert_new_single | 1 / entries | 1 | 625,396 | 539,283 | 625,396 | 539,283 |
| map | stable | 100,000 | is_empty | 1 / calls | 1 | 177,981 | 92,316 | 177,981 | 92,316 |
| map | stable | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 247,697 | 161,531 | 7,740.53 | 5,047.84 |
| map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 101,422,978 | 101,336,812 | 1,014.23 | 1,013.37 |
| map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 229,166 | 143,000 | 7,161.44 | 4,468.75 |
| map | stable | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 281,569 | 195,403 | 8,799.03 | 6,106.34 |
| map | stable | 100,000 | iter_rev_full | 100,000 / entries | 1 | 105,417,077 | 105,330,911 | 1,054.17 | 1,053.31 |
| map | stable | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 284,813 | 198,647 | 8,900.41 | 6,207.72 |
| map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 71,023,052 | 70,936,886 | 710.23 | 709.37 |
| map | stable | 100,000 | keys_prefix32 | 32 / entries | 1 | 217,804 | 131,638 | 6,806.38 | 4,113.69 |
| map | stable | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 273,445 | 187,279 | 8,545.16 | 5,852.47 |
| map | stable | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 235,687 | 149,521 | 7,365.22 | 4,672.53 |
| map | stable | 100,000 | keys_rev_full | 100,000 / entries | 1 | 73,930,109 | 73,843,943 | 739.30 | 738.44 |
| map | stable | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 271,576 | 185,410 | 8,486.75 | 5,794.06 |
| map | stable | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 235,883 | 149,717 | 7,371.34 | 4,678.66 |
| map | stable | 100,000 | last | 1 / calls | 1 | 220,884 | 134,724 | 220,884 | 134,724 |
| map | stable | 100,000 | len | 1 / calls | 1 | 177,979 | 92,314 | 177,979 | 92,314 |
| map | stable | 100,000 | new | 1 / calls | 1 | 401,919 | 314,277 | 401,919 | 314,277 |
| map | stable | 100,000 | pop_first | 1 / entries | 1 | 384,351 | 298,238 | 384,351 | 298,238 |
| map | stable | 100,000 | pop_last | 1 / entries | 1 | 470,079 | 383,966 | 470,079 | 383,966 |
| map | stable | 100,000 | populate | 100,000 / entry | 196 | 7,727,552,681 | 7,710,425,736 | 77,275.53 | 77,104.26 |
| map | stable | 100,000 | put_existing_single | 1 / entries | 1 | 639,152 | 553,039 | 639,152 | 553,039 |
| map | stable | 100,000 | put_new_single | 1 / entries | 1 | 624,706 | 538,593 | 624,706 | 538,593 |
| map | stable | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 536,597 | 450,431 | 16,768.66 | 14,075.97 |
| map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 498,185 | 412,019 | 15,568.28 | 12,875.59 |
| map | stable | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 274,471 | 188,305 | 8,577.22 | 5,884.53 |
| map | stable | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 235,588 | 149,422 | 7,362.12 | 4,669.44 |
| map | stable | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 535,185 | 449,019 | 16,724.53 | 14,031.84 |
| map | stable | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 497,127 | 410,961 | 15,535.22 | 12,842.53 |
| map | stable | 100,000 | remove_hit_single | 1 / entries | 1 | 478,405 | 392,292 | 478,405 | 392,292 |
| map | stable | 100,000 | remove_miss_single | 1 / entries | 1 | 209,496 | 123,383 | 209,496 | 123,383 |
| map | stable | 100,000 | replace_hit_single | 1 / entries | 1 | 641,504 | 555,391 | 641,504 | 555,391 |
| map | stable | 100,000 | replace_miss_single | 1 / entries | 1 | 209,144 | 123,031 | 209,144 | 123,031 |
| map | stable | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 6,677,605,650 | 6,669,166,576 | 66,776.06 | 66,691.67 |
| map | stable | 100,000 | retain_budget32 | 32 / entries | 1 | 2,395,967 | 2,309,854 | 74,873.97 | 72,182.94 |
| map | stable | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 269,284 | 183,118 | 8,415.12 | 5,722.44 |
| map | stable | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 282,063 | 195,897 | 8,814.47 | 6,121.78 |
| map | stable | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 268,798 | 182,632 | 8,399.94 | 5,707.25 |
| map | stable | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 268,788 | 182,622 | 8,399.62 | 5,706.94 |
| map | stable | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 280,447 | 194,281 | 8,763.97 | 6,071.28 |
| map | stable | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 281,032 | 194,866 | 8,782.25 | 6,089.56 |
| map | stable | 100,000 | storage | 1 / calls | 1 | 176,485 | 90,820 | 176,485 | 90,820 |
| map | stable | 100,000 | swap_existing_single | 1 / entries | 1 | 640,377 | 554,264 | 640,377 | 554,264 |
| map | stable | 100,000 | swap_new_single | 1 / entries | 1 | 625,428 | 539,315 | 625,428 | 539,315 |
| map | stable | 100,000 | take_entry_hit_single | 1 / entries | 1 | 479,175 | 393,062 | 479,175 | 393,062 |
| map | stable | 100,000 | take_entry_miss_single | 1 / entries | 1 | 209,963 | 123,850 | 209,963 | 123,850 |
| map | stable | 100,000 | take_hit_single | 1 / entries | 1 | 478,899 | 392,786 | 478,899 | 392,786 |
| map | stable | 100,000 | take_miss_single | 1 / entries | 1 | 209,480 | 123,367 | 209,480 | 123,367 |
| map | stable | 100,000 | try_extend_new32 | 32 / entries | 1 | 3,450,272 | 3,364,159 | 107,821 | 105,129.97 |
| map | stable | 100,000 | try_fold_full | 100,000 / entries | 1 | 199,223,326 | 199,137,160 | 1,992.23 | 1,991.37 |
| map | stable | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 260,810 | 174,644 | 8,150.31 | 5,457.62 |
| map | stable | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 234,029 | 147,863 | 7,313.41 | 4,620.72 |
| map | stable | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 247,151 | 160,985 | 7,723.47 | 5,030.78 |
| map | stable | 100,000 | upsert_existing_single | 1 / entries | 1 | 641,555 | 555,442 | 641,555 | 555,442 |
| map | stable | 100,000 | upsert_new_single | 1 / entries | 1 | 815,634 | 729,521 | 815,634 | 729,521 |
| map | stable | 100,000 | values_full | 100,000 / entries | 1 | 100,922,544 | 100,836,378 | 1,009.23 | 1,008.36 |
| map | stable | 100,000 | values_prefix32 | 32 / entries | 1 | 228,572 | 142,406 | 7,142.88 | 4,450.19 |
| map | stable | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 246,984 | 160,818 | 7,718.25 | 5,025.56 |
| node-store | retained | 100 | contains-batch | 32 / call | 1 | 317,587 | 231,804 | 9,924.59 | 7,243.88 |
| node-store | retained | 100 | contains-missing | 1 / call | 1 | 108,246 | 22,419 | 108,246 | 22,419 |
| node-store | retained | 100 | contains-single | 1 / call | 1 | 102,475 | 16,793 | 102,475 | 16,793 |
| node-store | retained | 100 | edit-batch | 32 / call | 1 | 1,439,715 | 1,353,902 | 44,991.09 | 42,309.44 |
| node-store | retained | 100 | edit-single | 1 / call | 1 | 212,153 | 126,441 | 212,153 | 126,441 |
| node-store | retained | 100 | get-batch | 32 / call | 1 | 332,872 | 247,089 | 10,402.25 | 7,721.53 |
| node-store | retained | 100 | get-missing | 1 / call | 1 | 108,351 | 22,524 | 108,351 | 22,524 |
| node-store | retained | 100 | get-single | 1 / call | 1 | 102,982 | 17,300 | 102,982 | 17,300 |
| node-store | retained | 100 | ids-full | 100 / entry | 1 | 241,827 | 156,145 | 2,418.27 | 1,561.45 |
| node-store | retained | 100 | ids-try-next | 100 / entry | 1 | 240,430 | 154,748 | 2,404.30 | 1,547.48 |
| node-store | retained | 100 | insert-batch | 32 / call | 1 | 1,792,483 | 1,706,174 | 56,015.09 | 53,317.94 |
| node-store | retained | 100 | insert-single | 1 / call | 1 | 222,387 | 136,312 | 222,387 | 136,312 |
| node-store | retained | 100 | is-empty | 1 / call | 1 | 96,946 | 11,503 | 96,946 | 11,503 |
| node-store | retained | 100 | iter-from-after-last | 1 / call | 1 | 114,082 | 28,400 | 114,082 | 28,400 |
| node-store | retained | 100 | iter-from-middle | 32 / entry | 1 | 146,412 | 60,730 | 4,575.38 | 1,897.81 |
| node-store | retained | 100 | iter-full | 100 / entry | 1 | 190,312 | 104,630 | 1,903.12 | 1,046.30 |
| node-store | retained | 100 | iter-ids-full | 100 / entry | 1 | 241,888 | 156,206 | 2,418.88 | 1,562.06 |
| node-store | retained | 100 | iter-try-next | 100 / entry | 1 | 188,959 | 103,277 | 1,889.59 | 1,032.77 |
| node-store | retained | 100 | iter-try-next-id | 100 / entry | 1 | 240,404 | 154,722 | 2,404.04 | 1,547.22 |
| node-store | retained | 100 | len | 1 / call | 1 | 96,955 | 11,512 | 96,955 | 11,512 |
| node-store | retained | 100 | populate | 100 / entry | 1 | 5,045,792 | 4,959,931 | 50,457.92 | 49,599.31 |
| node-store | retained | 100 | remove-batch | 32 / call | 1 | 2,562,592 | 2,476,779 | 80,081 | 77,399.34 |
| node-store | retained | 100 | remove-missing | 1 / call | 1 | 126,494 | 40,637 | 126,494 | 40,637 |
| node-store | retained | 100 | remove-single | 1 / call | 1 | 336,909 | 251,197 | 336,909 | 251,197 |
| node-store | retained | 100 | scan-after-last | 1 / call | 1 | 113,173 | 27,491 | 113,173 | 27,491 |
| node-store | retained | 100 | scan-after-removed | 1 / call | 1 | 246,920 | 160,973 | 246,920 | 160,973 |
| node-store | retained | 100 | scan-middle | 1 / call | 1 | 236,792 | 150,845 | 236,792 | 150,845 |
| node-store | retained | 100 | scan-pages-256 | 100 / entry | 1 | 219,777 | 134,095 | 2,197.77 | 1,340.95 |
| node-store | retained | 100 | scan-pages-32 | 100 / entry | 1 | 261,512 | 175,830 | 2,615.12 | 1,758.30 |
| node-store | retained | 100 | scan-prefix | 1 / call | 1 | 234,682 | 148,735 | 234,682 | 148,735 |
| node-store | retained | 100 | scan-zero | 1 / call | 1 | 92,329 | 6,886 | 92,329 | 6,886 |
| node-store | retained | 100,000 | contains-batch | 32 / call | 1 | 4,510,610 | 4,424,559 | 140,956.56 | 138,267.47 |
| node-store | retained | 100,000 | contains-missing | 1 / call | 1 | 269,380 | 183,311 | 269,380 | 183,311 |
| node-store | retained | 100,000 | contains-single | 1 / call | 1 | 343,709 | 257,669 | 343,709 | 257,669 |
| node-store | retained | 100,000 | edit-batch | 32 / call | 1 | 12,326,109 | 12,240,025 | 385,190.91 | 382,500.78 |
| node-store | retained | 100,000 | edit-single | 1 / call | 1 | 695,805 | 609,735 | 695,805 | 609,735 |
| node-store | retained | 100,000 | get-batch | 32 / call | 1 | 6,525,895 | 6,439,844 | 203,934.22 | 201,245.12 |
| node-store | retained | 100,000 | get-missing | 1 / call | 1 | 269,485 | 183,416 | 269,485 | 183,416 |
| node-store | retained | 100,000 | get-single | 1 / call | 1 | 424,207 | 338,167 | 424,207 | 338,167 |
| node-store | retained | 100,000 | ids-full | 100,000 / entry | 1 | 149,769,318 | 149,683,278 | 1,497.69 | 1,496.83 |
| node-store | retained | 100,000 | ids-try-next | 100,000 / entry | 1 | 148,769,159 | 148,683,119 | 1,487.69 | 1,486.83 |
| node-store | retained | 100,000 | insert-batch | 32 / call | 1 | 2,536,236 | 2,450,155 | 79,257.38 | 76,567.34 |
| node-store | retained | 100,000 | insert-single | 1 / call | 1 | 854,866 | 768,433 | 854,866 | 768,433 |
| node-store | retained | 100,000 | is-empty | 1 / call | 1 | 97,422 | 11,735 | 97,422 | 11,735 |
| node-store | retained | 100,000 | iter-from-after-last | 1 / call | 1 | 281,706 | 195,666 | 281,706 | 195,666 |
| node-store | retained | 100,000 | iter-from-middle | 32 / entry | 1 | 463,370 | 377,330 | 14,480.31 | 11,791.56 |
| node-store | retained | 100,000 | iter-full | 100,000 / entry | 1 | 97,288,795 | 97,202,755 | 972.89 | 972.03 |
| node-store | retained | 100,000 | iter-ids-full | 100,000 / entry | 1 | 149,769,379 | 149,683,339 | 1,497.69 | 1,496.83 |
| node-store | retained | 100,000 | iter-try-next | 100,000 / entry | 1 | 96,289,114 | 96,203,074 | 962.89 | 962.03 |
| node-store | retained | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 148,769,133 | 148,683,093 | 1,487.69 | 1,486.83 |
| node-store | retained | 100,000 | len | 1 / call | 1 | 97,431 | 11,744 | 97,431 | 11,744 |
| node-store | retained | 100,000 | populate | 100,000 / entry | 196 | 5,524,277,164 | 5,507,452,592 | 55,242.77 | 55,074.53 |
| node-store | retained | 100,000 | remove-batch | 32 / call | 1 | 25,058,853 | 24,972,769 | 783,089.16 | 780,399.03 |
| node-store | retained | 100,000 | remove-missing | 1 / call | 1 | 288,943 | 202,844 | 288,943 | 202,844 |
| node-store | retained | 100,000 | remove-single | 1 / call | 1 | 1,755,097 | 1,669,027 | 1,755,097 | 1,669,027 |
| node-store | retained | 100,000 | scan-after-last | 1 / call | 1 | 280,865 | 194,825 | 280,865 | 194,825 |
| node-store | retained | 100,000 | scan-after-removed | 1 / call | 1 | 499,609 | 413,662 | 499,609 | 413,662 |
| node-store | retained | 100,000 | scan-middle | 1 / call | 1 | 575,679 | 489,781 | 575,679 | 489,781 |
| node-store | retained | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 134,610,446 | 134,524,406 | 1,346.10 | 1,345.24 |
| node-store | retained | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 175,334,915 | 175,248,875 | 1,753.35 | 1,752.49 |
| node-store | retained | 100,000 | scan-prefix | 1 / call | 1 | 326,136 | 240,238 | 326,136 | 240,238 |
| node-store | retained | 100,000 | scan-zero | 1 / call | 1 | 92,805 | 7,118 | 92,805 | 7,118 |
| node-store | stable | 100 | contains-batch | 32 / call | 1 | 626,587 | 540,431 | 19,580.84 | 16,888.47 |
| node-store | stable | 100 | contains-missing | 1 / call | 1 | 198,223 | 112,057 | 198,223 | 112,057 |
| node-store | stable | 100 | contains-single | 1 / call | 1 | 192,723 | 106,567 | 192,723 | 106,567 |
| node-store | stable | 100 | edit-batch | 32 / call | 1 | 2,057,983 | 1,971,797 | 64,311.97 | 61,618.66 |
| node-store | stable | 100 | edit-single | 1 / call | 1 | 389,509 | 303,323 | 389,509 | 303,323 |
| node-store | stable | 100 | get-batch | 32 / call | 1 | 666,280 | 580,124 | 20,821.25 | 18,128.88 |
| node-store | stable | 100 | get-missing | 1 / call | 1 | 198,328 | 112,162 | 198,328 | 112,162 |
| node-store | stable | 100 | get-single | 1 / call | 1 | 193,325 | 107,169 | 193,325 | 107,169 |
| node-store | stable | 100 | ids-full | 100 / entry | 1 | 336,242 | 250,086 | 3,362.42 | 2,500.86 |
| node-store | stable | 100 | ids-try-next | 100 / entry | 1 | 334,849 | 248,693 | 3,348.49 | 2,486.93 |
| node-store | stable | 100 | insert-batch | 32 / call | 1 | 2,165,559 | 2,079,003 | 67,673.72 | 64,968.84 |
| node-store | stable | 100 | insert-single | 1 / call | 1 | 391,408 | 305,103 | 391,408 | 305,103 |
| node-store | stable | 100 | is-empty | 1 / call | 1 | 178,064 | 92,399 | 178,064 | 92,399 |
| node-store | stable | 100 | iter-from-after-last | 1 / call | 1 | 204,316 | 118,160 | 204,316 | 118,160 |
| node-store | stable | 100 | iter-from-middle | 32 / entry | 1 | 237,438 | 151,282 | 7,419.94 | 4,727.56 |
| node-store | stable | 100 | iter-full | 100 / entry | 1 | 284,535 | 198,379 | 2,845.35 | 1,983.79 |
| node-store | stable | 100 | iter-ids-full | 100 / entry | 1 | 336,303 | 250,147 | 3,363.03 | 2,501.47 |
| node-store | stable | 100 | iter-try-next | 100 / entry | 1 | 283,180 | 197,024 | 2,831.80 | 1,970.24 |
| node-store | stable | 100 | iter-try-next-id | 100 / entry | 1 | 334,823 | 248,667 | 3,348.23 | 2,486.67 |
| node-store | stable | 100 | len | 1 / call | 1 | 178,073 | 92,408 | 178,073 | 92,408 |
| node-store | stable | 100 | populate | 100 / entry | 1 | 5,438,085 | 5,351,897 | 54,380.85 | 53,518.97 |
| node-store | stable | 100 | remove-batch | 32 / call | 1 | 3,027,459 | 2,941,273 | 94,608.09 | 91,914.78 |
| node-store | stable | 100 | remove-missing | 1 / call | 1 | 216,443 | 130,247 | 216,443 | 130,247 |
| node-store | stable | 100 | remove-single | 1 / call | 1 | 512,928 | 426,742 | 512,928 | 426,742 |
| node-store | stable | 100 | scan-after-last | 1 / call | 1 | 203,345 | 117,189 | 203,345 | 117,189 |
| node-store | stable | 100 | scan-after-removed | 1 / call | 1 | 357,671 | 271,374 | 357,671 | 271,374 |
| node-store | stable | 100 | scan-middle | 1 / call | 1 | 350,997 | 264,700 | 350,997 | 264,700 |
| node-store | stable | 100 | scan-pages-256 | 100 / entry | 1 | 328,384 | 242,228 | 3,283.84 | 2,422.28 |
| node-store | stable | 100 | scan-pages-32 | 100 / entry | 1 | 392,039 | 305,883 | 3,920.39 | 3,058.83 |
| node-store | stable | 100 | scan-prefix | 1 / call | 1 | 337,885 | 251,588 | 337,885 | 251,588 |
| node-store | stable | 100 | scan-zero | 1 / call | 1 | 173,336 | 87,671 | 173,336 | 87,671 |
| node-store | stable | 100,000 | contains-batch | 32 / call | 1 | 851,120 | 764,857 | 26,597.50 | 23,901.78 |
| node-store | stable | 100,000 | contains-missing | 1 / call | 1 | 203,133 | 116,706 | 203,133 | 116,706 |
| node-store | stable | 100,000 | contains-single | 1 / call | 1 | 197,201 | 110,795 | 197,201 | 110,795 |
| node-store | stable | 100,000 | edit-batch | 32 / call | 1 | 13,100,301 | 13,013,855 | 409,384.41 | 406,682.97 |
| node-store | stable | 100,000 | edit-single | 1 / call | 1 | 800,867 | 714,545 | 800,867 | 714,545 |
| node-store | stable | 100,000 | get-batch | 32 / call | 1 | 890,813 | 804,550 | 27,837.91 | 25,142.19 |
| node-store | stable | 100,000 | get-missing | 1 / call | 1 | 203,238 | 116,811 | 203,238 | 116,811 |
| node-store | stable | 100,000 | get-single | 1 / call | 1 | 198,148 | 111,742 | 198,148 | 111,742 |
| node-store | stable | 100,000 | ids-full | 100,000 / entry | 1 | 154,761,251 | 154,674,845 | 1,547.61 | 1,546.75 |
| node-store | stable | 100,000 | ids-try-next | 100,000 / entry | 1 | 153,760,952 | 153,674,546 | 1,537.61 | 1,536.75 |
| node-store | stable | 100,000 | insert-batch | 32 / call | 1 | 3,036,061 | 2,949,410 | 94,876.91 | 92,169.06 |
| node-store | stable | 100,000 | insert-single | 1 / call | 1 | 952,753 | 865,960 | 952,753 | 865,960 |
| node-store | stable | 100,000 | is-empty | 1 / call | 1 | 178,560 | 92,641 | 178,560 | 92,641 |
| node-store | stable | 100,000 | iter-from-after-last | 1 / call | 1 | 215,440 | 129,148 | 215,440 | 129,148 |
| node-store | stable | 100,000 | iter-from-middle | 32 / entry | 1 | 397,858 | 311,566 | 12,433.06 | 9,736.44 |
| node-store | stable | 100,000 | iter-full | 100,000 / entry | 1 | 101,731,041 | 101,644,635 | 1,017.31 | 1,016.45 |
| node-store | stable | 100,000 | iter-ids-full | 100,000 / entry | 1 | 154,761,312 | 154,674,906 | 1,547.61 | 1,546.75 |
| node-store | stable | 100,000 | iter-try-next | 100,000 / entry | 1 | 100,730,555 | 100,644,149 | 1,007.31 | 1,006.44 |
| node-store | stable | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 153,760,926 | 153,674,520 | 1,537.61 | 1,536.75 |
| node-store | stable | 100,000 | len | 1 / call | 1 | 178,569 | 92,650 | 178,569 | 92,650 |
| node-store | stable | 100,000 | populate | 100,000 / entry | 196 | 6,561,754,187 | 6,544,874,997 | 65,617.54 | 65,448.75 |
| node-store | stable | 100,000 | remove-batch | 32 / call | 1 | 23,725,288 | 23,638,976 | 741,415.25 | 738,718 |
| node-store | stable | 100,000 | remove-missing | 1 / call | 1 | 223,101 | 136,661 | 223,101 | 136,661 |
| node-store | stable | 100,000 | remove-single | 1 / call | 1 | 1,871,535 | 1,785,099 | 1,871,535 | 1,785,099 |
| node-store | stable | 100,000 | scan-after-last | 1 / call | 1 | 214,370 | 127,964 | 214,370 | 127,964 |
| node-store | stable | 100,000 | scan-after-removed | 1 / call | 1 | 522,036 | 435,868 | 522,036 | 435,868 |
| node-store | stable | 100,000 | scan-middle | 1 / call | 1 | 510,508 | 424,359 | 510,508 | 424,359 |
| node-store | stable | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 158,929,196 | 158,842,790 | 1,589.29 | 1,588.43 |
| node-store | stable | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 227,027,599 | 226,941,193 | 2,270.28 | 2,269.41 |
| node-store | stable | 100,000 | scan-prefix | 1 / call | 1 | 344,369 | 258,220 | 344,369 | 258,220 |
| node-store | stable | 100,000 | scan-zero | 1 / call | 1 | 173,832 | 87,913 | 173,832 | 87,913 |
| radix-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 8,414,754 | 8,328,980 | 84,147.54 | 83,289.80 |
| radix-map | retained | 100 | clear_step32 | 32 / entries | 1 | 2,983,693 | 2,897,919 | 93,240.41 | 90,559.97 |
| radix-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 178,824 | 93,381 | 178,824 | 93,381 |
| radix-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 178,084 | 92,641 | 178,084 | 92,641 |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 188,810 | 102,983 | 62,936.67 | 34,327.67 |
| radix-map | retained | 100 | corpus32_longest_prefix | 1 / calls | 1 | 191,593 | 105,766 | 191,593 | 105,766 |
| radix-map | retained | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 634,547 | 546,692 | 24,405.65 | 21,026.62 |
| radix-map | retained | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 552,403 | 464,840 | 27,620.15 | 23,242 |
| radix-map | retained | 100 | corpus32_range | 15 / auxiliary entries | 1 | 453,331 | 366,202 | 30,222.07 | 24,413.47 |
| radix-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 436,425 | 350,982 | 4,364.25 | 3,509.82 |
| radix-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 1,155,175 | 1,065,426 | 11,551.75 | 10,654.26 |
| radix-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 380,112 | 294,338 | 380,112 | 294,338 |
| radix-map | retained | 100 | first | 1 / calls | 1 | 202,837 | 117,027 | 202,837 | 117,027 |
| radix-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 446,276 | 359,065 | 13,946.12 | 11,220.78 |
| radix-map | retained | 100 | get_hit_single | 1 / calls | 1 | 181,672 | 95,845 | 181,672 | 95,845 |
| radix-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 234,710 | 149,267 | 7,334.69 | 4,664.59 |
| radix-map | retained | 100 | get_miss_single | 1 / calls | 1 | 178,153 | 92,710 | 178,153 | 92,710 |
| radix-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 377,488 | 291,714 | 377,488 | 291,714 |
| radix-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,816,537 | 1,731,147 | 56,766.78 | 54,098.34 |
| radix-map | retained | 100 | insert_new_single | 1 / calls | 1 | 393,753 | 308,363 | 393,753 | 308,363 |
| radix-map | retained | 100 | is_empty | 1 / calls | 1 | 96,923 | 11,480 | 96,923 | 11,480 |
| radix-map | retained | 100 | iter_full | 100 / entries | 1 | 1,161,819 | 1,072,070 | 11,618.19 | 10,720.70 |
| radix-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 447,696 | 360,478 | 13,990.50 | 11,264.94 |
| radix-map | retained | 100 | keys_full | 100 / entries | 1 | 436,709 | 351,266 | 4,367.09 | 3,512.66 |
| radix-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 434,184 | 348,741 | 4,341.84 | 3,487.41 |
| radix-map | retained | 100 | last | 1 / calls | 1 | 199,387 | 113,560 | 199,387 | 113,560 |
| radix-map | retained | 100 | len | 1 / calls | 1 | 96,910 | 11,467 | 96,910 | 11,467 |
| radix-map | retained | 100 | longest_prefix_hit | 1 / calls | 1 | 183,108 | 97,281 | 183,108 | 97,281 |
| radix-map | retained | 100 | longest_prefix_miss | 1 / calls | 1 | 177,662 | 92,219 | 177,662 | 92,219 |
| radix-map | retained | 100 | new_empty | 1 / calls | 1 | 405,086 | 317,811 | 405,086 | 317,811 |
| radix-map | retained | 100 | page_first32 | 32 / entries | 1 | 458,159 | 370,941 | 14,317.47 | 11,591.91 |
| radix-map | retained | 100 | page_seek75_next32 | 24 / entries | 1 | 449,660 | 362,737 | 18,735.83 | 15,114.04 |
| radix-map | retained | 100 | populate | 100 / entry | 1 | 3,905,834 | 3,820,221 | 39,058.34 | 38,202.21 |
| radix-map | retained | 100 | prefix_iter_group | 100 / entries | 1 | 1,278,470 | 1,188,721 | 12,784.70 | 11,887.21 |
| radix-map | retained | 100 | prefix_miss | 1 / calls | 1 | 216,276 | 130,833 | 216,276 | 130,833 |
| radix-map | retained | 100 | prefix_page32 | 32 / entries | 1 | 496,095 | 408,877 | 15,502.97 | 12,777.41 |
| radix-map | retained | 100 | put_existing_single | 1 / calls | 1 | 376,775 | 291,001 | 376,775 | 291,001 |
| radix-map | retained | 100 | put_new_single | 1 / calls | 1 | 393,040 | 307,650 | 393,040 | 307,650 |
| radix-map | retained | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 486,521 | 399,703 | 19,460.84 | 15,988.12 |
| radix-map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 490,520 | 403,722 | 19,620.80 | 16,148.88 |
| radix-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 397,349 | 311,575 | 397,349 | 311,575 |
| radix-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 192,824 | 107,434 | 192,824 | 107,434 |
| radix-map | retained | 100 | storage | 1 / calls | 1 | 95,548 | 10,105 | 95,548 | 10,105 |
| radix-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 380,099 | 294,325 | 380,099 | 294,325 |
| radix-map | retained | 100 | swap_new_single | 1 / calls | 1 | 395,115 | 309,725 | 395,115 | 309,725 |
| radix-map | retained | 100 | take_hit_single | 1 / calls | 1 | 399,963 | 314,189 | 399,963 | 314,189 |
| radix-map | retained | 100 | take_miss_single | 1 / calls | 1 | 176,233 | 90,843 | 176,233 | 90,843 |
| radix-map | retained | 100 | try_next_full | 100 / entries | 1 | 1,159,782 | 1,070,033 | 11,597.82 | 10,700.33 |
| radix-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 433,868 | 348,425 | 4,338.68 | 3,484.25 |
| radix-map | retained | 100 | values_full | 100 / entries | 1 | 1,155,541 | 1,065,792 | 11,555.41 | 10,657.92 |
| radix-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 1,153,701 | 1,063,952 | 11,537.01 | 10,639.52 |
| radix-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 23,107,766,833 | 23,099,360,992 | 231,077.67 | 230,993.61 |
| radix-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 12,064,153 | 11,978,379 | 377,004.78 | 374,324.34 |
| radix-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 340,410 | 254,967 | 340,410 | 254,967 |
| radix-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 259,670 | 174,227 | 259,670 | 174,227 |
| radix-map | retained | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 268,751 | 182,945 | 89,583.67 | 60,981.67 |
| radix-map | retained | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 271,410 | 185,604 | 271,410 | 185,604 |
| radix-map | retained | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 714,060 | 626,305 | 27,463.85 | 24,088.65 |
| radix-map | retained | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 631,878 | 544,424 | 31,593.90 | 27,221.20 |
| radix-map | retained | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 532,318 | 445,628 | 35,487.87 | 29,708.53 |
| radix-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 311,494,426 | 311,408,983 | 3,114.94 | 3,114.09 |
| radix-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 939,639,979 | 939,547,547 | 9,396.40 | 9,395.48 |
| radix-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 1,048,353 | 962,579 | 1,048,353 | 962,579 |
| radix-map | retained | 100,000 | first | 1 / calls | 1 | 389,751 | 303,924 | 389,751 | 303,924 |
| radix-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 5,142,632 | 5,055,510 | 160,707.25 | 157,984.69 |
| radix-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 343,249 | 257,422 | 343,249 | 257,422 |
| radix-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 366,343 | 280,900 | 11,448.22 | 8,778.12 |
| radix-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 259,739 | 174,296 | 259,739 | 174,296 |
| radix-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 1,043,656 | 957,882 | 1,043,656 | 957,882 |
| radix-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 4,156,872 | 4,071,482 | 129,902.25 | 127,233.81 |
| radix-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 1,160,361 | 1,074,971 | 1,160,361 | 1,074,971 |
| radix-map | retained | 100,000 | is_empty | 1 / calls | 1 | 97,043 | 11,600 | 97,043 | 11,600 |
| radix-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 946,239,817 | 946,147,385 | 9,462.40 | 9,461.47 |
| radix-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 3,049,043 | 2,961,808 | 95,282.59 | 92,556.50 |
| radix-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 311,494,504 | 311,409,061 | 3,114.95 | 3,114.09 |
| radix-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 309,394,285 | 309,308,842 | 3,093.94 | 3,093.09 |
| radix-map | retained | 100,000 | last | 1 / calls | 1 | 378,951 | 293,124 | 378,951 | 293,124 |
| radix-map | retained | 100,000 | len | 1 / calls | 1 | 97,030 | 11,587 | 97,030 | 11,587 |
| radix-map | retained | 100,000 | longest_prefix_hit | 1 / calls | 1 | 344,578 | 258,751 | 344,578 | 258,751 |
| radix-map | retained | 100,000 | longest_prefix_miss | 1 / calls | 1 | 259,252 | 173,809 | 259,252 | 173,809 |
| radix-map | retained | 100,000 | new_empty | 1 / calls | 1 | 565,086 | 477,811 | 565,086 | 477,811 |
| radix-map | retained | 100,000 | page_first32 | 32 / entries | 1 | 3,051,296 | 2,964,435 | 95,353 | 92,638.59 |
| radix-map | retained | 100,000 | page_seek75_next32 | 32 / entries | 1 | 3,577,486 | 3,490,535 | 111,796.44 | 109,079.22 |
| radix-map | retained | 100,000 | populate | 100,000 / entry | 196 | 13,359,978,402 | 13,343,214,892 | 133,599.78 | 133,432.15 |
| radix-map | retained | 100,000 | prefix_iter_group | 256 / entries | 1 | 21,628,257 | 21,535,935 | 84,485.38 | 84,124.75 |
| radix-map | retained | 100,000 | prefix_miss | 1 / calls | 1 | 105,155 | 19,712 | 105,155 | 19,712 |
| radix-map | retained | 100,000 | prefix_page32 | 32 / entries | 1 | 3,472,721 | 3,386,032 | 108,522.53 | 105,813.50 |
| radix-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 1,042,943 | 957,169 | 1,042,943 | 957,169 |
| radix-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 1,159,648 | 1,074,258 | 1,159,648 | 1,074,258 |
| radix-map | retained | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 3,499,080 | 3,411,840 | 109,346.25 | 106,620 |
| radix-map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 3,502,458 | 3,415,597 | 109,451.81 | 106,737.41 |
| radix-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 948,281 | 862,507 | 948,281 | 862,507 |
| radix-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 293,533 | 208,143 | 293,533 | 208,143 |
| radix-map | retained | 100,000 | storage | 1 / calls | 1 | 95,548 | 10,105 | 95,548 | 10,105 |
| radix-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 1,048,340 | 962,566 | 1,048,340 | 962,566 |
| radix-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 1,163,309 | 1,077,919 | 1,163,309 | 1,077,919 |
| radix-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 952,968 | 867,194 | 952,968 | 867,194 |
| radix-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 257,819 | 172,429 | 257,819 | 172,429 |
| radix-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 944,639,380 | 944,546,948 | 9,446.39 | 9,445.47 |
| radix-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 309,393,969 | 309,308,526 | 3,093.94 | 3,093.09 |
| radix-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 939,640,139 | 939,547,707 | 9,396.40 | 9,395.48 |
| radix-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 938,639,505 | 938,547,073 | 9,386.40 | 9,385.47 |
| radix-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 9,481,879 | 9,395,766 | 94,818.79 | 93,957.66 |
| radix-map | stable | 100 | clear_step32 | 32 / entries | 1 | 3,475,464 | 3,389,351 | 108,608.25 | 105,917.22 |
| radix-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 185,438 | 99,645 | 185,438 | 99,645 |
| radix-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 184,538 | 98,745 | 184,538 | 98,745 |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 271,980 | 185,931 | 90,660 | 61,977 |
| radix-map | stable | 100 | corpus32_longest_prefix | 1 / calls | 1 | 277,828 | 191,779 | 277,828 | 191,779 |
| radix-map | stable | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 734,766 | 646,674 | 28,260.23 | 24,872.08 |
| radix-map | stable | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 652,187 | 564,217 | 32,609.35 | 28,210.85 |
| radix-map | stable | 100 | corpus32_range | 15 / auxiliary entries | 1 | 547,984 | 460,494 | 36,532.27 | 30,699.60 |
| radix-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 458,879 | 373,086 | 4,588.79 | 3,730.86 |
| radix-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 1,271,848 | 1,182,040 | 12,718.48 | 11,820.40 |
| radix-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 547,577 | 461,464 | 547,577 | 461,464 |
| radix-map | stable | 100 | first | 1 / calls | 1 | 209,160 | 123,248 | 209,160 | 123,248 |
| radix-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 674,052 | 586,750 | 21,064.12 | 18,335.94 |
| radix-map | stable | 100 | get_hit_single | 1 / calls | 1 | 268,232 | 182,066 | 268,232 | 182,066 |
| radix-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 389,623 | 303,830 | 12,175.72 | 9,494.69 |
| radix-map | stable | 100 | get_miss_single | 1 / calls | 1 | 184,607 | 98,814 | 184,607 | 98,814 |
| radix-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 540,457 | 454,344 | 540,457 | 454,344 |
| radix-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 1,990,276 | 1,904,536 | 62,196.12 | 59,516.75 |
| radix-map | stable | 100 | insert_new_single | 1 / calls | 1 | 555,898 | 470,158 | 555,898 | 470,158 |
| radix-map | stable | 100 | is_empty | 1 / calls | 1 | 177,866 | 92,201 | 177,866 | 92,201 |
| radix-map | stable | 100 | iter_full | 100 / entries | 1 | 1,278,492 | 1,188,684 | 12,784.92 | 11,886.84 |
| radix-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 543,497 | 456,216 | 16,984.28 | 14,256.75 |
| radix-map | stable | 100 | keys_full | 100 / entries | 1 | 459,163 | 373,370 | 4,591.63 | 3,733.70 |
| radix-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 456,638 | 370,845 | 4,566.38 | 3,708.45 |
| radix-map | stable | 100 | last | 1 / calls | 1 | 205,947 | 119,781 | 205,947 | 119,781 |
| radix-map | stable | 100 | len | 1 / calls | 1 | 177,853 | 92,188 | 177,853 | 92,188 |
| radix-map | stable | 100 | longest_prefix_hit | 1 / calls | 1 | 269,668 | 183,502 | 269,668 | 183,502 |
| radix-map | stable | 100 | longest_prefix_miss | 1 / calls | 1 | 184,116 | 98,323 | 184,116 | 98,323 |
| radix-map | stable | 100 | new_empty | 1 / calls | 1 | 565,851 | 478,354 | 565,851 | 478,354 |
| radix-map | stable | 100 | page_first32 | 32 / entries | 1 | 554,240 | 466,679 | 17,320 | 14,583.72 |
| radix-map | stable | 100 | page_seek75_next32 | 24 / entries | 1 | 543,433 | 456,179 | 22,643.04 | 19,007.46 |
| radix-map | stable | 100 | populate | 100 / entry | 1 | 3,982,090 | 3,896,019 | 39,820.90 | 38,960.19 |
| radix-map | stable | 100 | prefix_iter_group | 100 / entries | 1 | 1,395,147 | 1,305,339 | 13,951.47 | 13,053.39 |
| radix-map | stable | 100 | prefix_miss | 1 / calls | 1 | 222,724 | 136,931 | 222,724 | 136,931 |
| radix-map | stable | 100 | prefix_page32 | 32 / entries | 1 | 592,417 | 504,856 | 18,513.03 | 15,776.75 |
| radix-map | stable | 100 | put_existing_single | 1 / calls | 1 | 539,744 | 453,631 | 539,744 | 453,631 |
| radix-map | stable | 100 | put_new_single | 1 / calls | 1 | 555,185 | 469,445 | 555,185 | 469,445 |
| radix-map | stable | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 580,192 | 493,292 | 23,207.68 | 19,731.68 |
| radix-map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 584,448 | 497,307 | 23,377.92 | 19,892.28 |
| radix-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 567,159 | 481,046 | 567,159 | 481,046 |
| radix-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 199,278 | 113,538 | 199,278 | 113,538 |
| radix-map | stable | 100 | storage | 1 / calls | 1 | 176,491 | 90,826 | 176,491 | 90,826 |
| radix-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 547,564 | 461,451 | 547,564 | 461,451 |
| radix-map | stable | 100 | swap_new_single | 1 / calls | 1 | 559,243 | 473,503 | 559,243 | 473,503 |
| radix-map | stable | 100 | take_hit_single | 1 / calls | 1 | 574,498 | 488,385 | 574,498 | 488,385 |
| radix-map | stable | 100 | take_miss_single | 1 / calls | 1 | 182,687 | 96,947 | 182,687 | 96,947 |
| radix-map | stable | 100 | try_next_full | 100 / entries | 1 | 1,276,455 | 1,186,647 | 12,764.55 | 11,866.47 |
| radix-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 456,322 | 370,529 | 4,563.22 | 3,705.29 |
| radix-map | stable | 100 | values_full | 100 / entries | 1 | 1,272,214 | 1,182,406 | 12,722.14 | 11,824.06 |
| radix-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 1,270,374 | 1,180,566 | 12,703.74 | 11,805.66 |
| radix-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 24,838,788,909 | 24,830,349,835 | 248,387.89 | 248,303.50 |
| radix-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 13,468,685 | 13,382,572 | 420,896.41 | 418,205.38 |
| radix-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 191,142 | 105,366 | 191,142 | 105,366 |
| radix-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 190,242 | 104,466 | 190,242 | 104,466 |
| radix-map | stable | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 432,793 | 346,651 | 144,264.33 | 115,550.33 |
| radix-map | stable | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 357,691 | 271,652 | 357,691 | 271,652 |
| radix-map | stable | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 894,390 | 806,522 | 34,399.62 | 31,020.08 |
| radix-map | stable | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 812,633 | 724,941 | 40,631.65 | 36,247.05 |
| radix-map | stable | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 710,928 | 623,893 | 47,395.20 | 41,592.87 |
| radix-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 329,222,195 | 329,136,402 | 3,292.22 | 3,291.36 |
| radix-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 972,057,106 | 971,964,218 | 9,720.57 | 9,719.64 |
| radix-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 1,222,255 | 1,136,142 | 1,222,255 | 1,136,142 |
| radix-map | stable | 100,000 | first | 1 / calls | 1 | 320,198 | 234,032 | 320,198 | 234,032 |
| radix-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 3,372,786 | 3,285,531 | 105,399.56 | 102,672.84 |
| radix-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 273,696 | 187,530 | 273,696 | 187,530 |
| radix-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 666,488 | 580,813 | 20,827.75 | 18,150.41 |
| radix-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 190,080 | 104,287 | 190,080 | 104,287 |
| radix-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 1,050,287 | 964,174 | 1,050,287 | 964,174 |
| radix-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 4,432,640 | 4,347,018 | 138,520 | 135,844.31 |
| radix-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 1,088,289 | 1,002,549 | 1,088,289 | 1,002,549 |
| radix-map | stable | 100,000 | is_empty | 1 / calls | 1 | 177,986 | 92,321 | 177,986 | 92,321 |
| radix-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 978,656,944 | 978,564,056 | 9,786.57 | 9,785.64 |
| radix-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,828,753 | 2,741,433 | 88,398.53 | 85,669.78 |
| radix-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 329,222,273 | 329,136,480 | 3,292.22 | 3,291.36 |
| radix-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 327,122,054 | 327,036,261 | 3,271.22 | 3,270.36 |
| radix-map | stable | 100,000 | last | 1 / calls | 1 | 309,398 | 223,232 | 309,398 | 223,232 |
| radix-map | stable | 100,000 | len | 1 / calls | 1 | 177,973 | 92,308 | 177,973 | 92,308 |
| radix-map | stable | 100,000 | longest_prefix_hit | 1 / calls | 1 | 274,754 | 188,587 | 274,754 | 188,587 |
| radix-map | stable | 100,000 | longest_prefix_miss | 1 / calls | 1 | 189,598 | 103,809 | 189,598 | 103,809 |
| radix-map | stable | 100,000 | new_empty | 1 / calls | 1 | 727,427 | 639,930 | 727,427 | 639,930 |
| radix-map | stable | 100,000 | page_first32 | 32 / entries | 1 | 2,831,282 | 2,744,060 | 88,477.56 | 85,751.88 |
| radix-map | stable | 100,000 | page_seek75_next32 | 32 / entries | 1 | 3,121,678 | 3,034,377 | 97,552.44 | 94,824.28 |
| radix-map | stable | 100,000 | populate | 100,000 / entry | 196 | 14,144,550,514 | 14,127,743,684 | 141,445.51 | 141,277.44 |
| radix-map | stable | 100,000 | prefix_iter_group | 256 / entries | 1 | 19,635,250 | 19,543,122 | 76,700.20 | 76,340.32 |
| radix-map | stable | 100,000 | prefix_miss | 1 / calls | 1 | 187,787 | 102,008 | 187,787 | 102,008 |
| radix-map | stable | 100,000 | prefix_page32 | 32 / entries | 1 | 3,252,463 | 3,165,413 | 101,639.47 | 98,919.16 |
| radix-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 1,049,574 | 963,461 | 1,049,574 | 963,461 |
| radix-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 1,087,576 | 1,001,836 | 1,087,576 | 1,001,836 |
| radix-map | stable | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 3,202,995 | 3,115,670 | 100,093.59 | 97,364.69 |
| radix-map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 3,206,628 | 3,119,406 | 100,207.12 | 97,481.44 |
| radix-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 1,283,771 | 1,197,658 | 1,283,771 | 1,197,658 |
| radix-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 223,874 | 138,134 | 223,874 | 138,134 |
| radix-map | stable | 100,000 | storage | 1 / calls | 1 | 176,491 | 90,826 | 176,491 | 90,826 |
| radix-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 1,222,242 | 1,136,129 | 1,222,242 | 1,136,129 |
| radix-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 1,097,999 | 1,012,259 | 1,097,999 | 1,012,259 |
| radix-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 1,295,733 | 1,209,620 | 1,295,733 | 1,209,620 |
| radix-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 188,160 | 102,420 | 188,160 | 102,420 |
| radix-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 977,056,507 | 976,963,619 | 9,770.57 | 9,769.64 |
| radix-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 327,121,738 | 327,035,945 | 3,271.22 | 3,270.36 |
| radix-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 972,057,266 | 971,964,378 | 9,720.57 | 9,719.64 |
| radix-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 971,056,632 | 970,963,744 | 9,710.57 | 9,709.64 |

## Committed memory

Median before → after (net change) for each case. Full counters, all IC capacities and the median of each trial's maximum observed committed snapshot are in the memory CSVs. Missing counters remain unavailable.

| Collection | Placement | Size | Case | Wasm capacity bytes | Stable capacity bytes | Allocated block bytes |
|---|---|---:|---|---:|---:|---:|
| deque | retained | 100 | back | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | front | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_any_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_any_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_find_middle | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_from_end | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_from_middle32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_read_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_remaining | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_size_hint | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_try_fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_try_next32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | pop_back_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | pop_back_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | pop_front_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | pop_front_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,968 → 24,320 (4,352) |
| deque | retained | 100 | push_back_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | push_back_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | push_front_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | push_front_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | read_page_end | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | read_page_middle32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | read_page_tail32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | truncate_front_budget256 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | truncate_front_budget32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | truncate_front_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100,000 | back | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | front | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_any_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_any_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_find_middle | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_from_end | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_from_middle32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_read_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_remaining | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_size_hint | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_try_fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_try_next32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | pop_back_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | pop_back_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | pop_front_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | pop_front_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,968 → 966,400 (946,432) |
| deque | retained | 100,000 | push_back_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | push_back_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | push_front_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | push_front_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | read_page_end | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | read_page_middle32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | read_page_tail32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | truncate_front_budget256 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | truncate_front_budget32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | truncate_front_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100 | back | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | front | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_any_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_any_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_find_middle | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_from_end | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_from_middle32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_read_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_remaining | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_size_hint | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_try_fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_try_next32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | pop_back_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | pop_back_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | pop_front_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | pop_front_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,968 → 24,320 (4,352) |
| deque | stable | 100 | push_back_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | push_back_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | push_front_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | push_front_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | read_page_end | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | read_page_middle32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | read_page_tail32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | truncate_front_budget256 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | truncate_front_budget32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | truncate_front_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100,000 | back | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | front | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_any_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_any_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_find_middle | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_from_end | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_from_middle32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_read_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_remaining | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_size_hint | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_try_fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_try_next32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | pop_back_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | pop_back_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | pop_front_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | pop_front_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,968 → 966,400 (946,432) |
| deque | stable | 100,000 | push_back_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | push_back_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | push_front_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | push_front_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | read_page_end | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | read_page_middle32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | read_page_tail32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | truncate_front_budget256 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | truncate_front_budget32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | truncate_front_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| hash-map | retained | 100 | all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | any_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | any_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 27,904 (-8,704) |
| hash-map | retained | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 40,704 (4,096) |
| hash-map | retained | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 37,120 (512) |
| hash-map | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,200 → 36,608 (17,408) |
| hash-map | retained | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100,000 | all_false | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | all_true | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | any_false | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | any_true | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | clear_all_bounded | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 27,904 (-28,623,360) |
| hash-map | retained | 100,000 | clear_step32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | contains_key_hit | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | contains_key_miss | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | cursor_keys_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | cursor_values_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | edit_hit_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | edit_miss_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | extend_mixed32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,655,360 (4,096) |
| hash-map | retained | 100,000 | find_hit | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | find_miss | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | fold_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | for_each_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | get_hit_batch32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | get_hit_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | get_key_value_hit | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | get_key_value_miss | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | get_miss_batch32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | get_miss_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | insert_existing_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | insert_new_batch32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,659,456 (8,192) |
| hash-map | retained | 100,000 | insert_new_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,655,360 (4,096) |
| hash-map | retained | 100,000 | is_empty | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | iter_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | iter_prefix32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | keys_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | keys_try_next_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | len | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | new_empty | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,776 (512) |
| hash-map | retained | 100,000 | populate | 18,153,472 → 46,465,024 (28,311,552) | 65,536 → 65,536 (0) | 19,200 → 28,651,264 (28,632,064) |
| hash-map | retained | 100,000 | put_existing_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | put_new_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | remove_hit_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | remove_miss_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | replace_hit_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | replace_miss_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | storage | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | swap_existing_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | swap_new_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | take_hit_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | take_miss_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | try_extend_mixed32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,655,360 (4,096) |
| hash-map | retained | 100,000 | try_next_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | try_next_key_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | upsert_existing_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | upsert_new_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | values_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | values_try_next_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100 | all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | any_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | any_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 27,904 (-8,704) |
| hash-map | stable | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 40,704 (4,096) |
| hash-map | stable | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 37,120 (512) |
| hash-map | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 36,608 (17,408) |
| hash-map | stable | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100,000 | all_false | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | all_true | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | any_false | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | any_true | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 27,904 (-28,623,360) |
| hash-map | stable | 100,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,655,360 (4,096) |
| hash-map | stable | 100,000 | find_hit | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | find_miss | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | fold_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,659,456 (8,192) |
| hash-map | stable | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,655,360 (4,096) |
| hash-map | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | keys_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | new_empty | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,776 (512) |
| hash-map | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 29,687,808 (28,311,552) | 19,200 → 28,651,264 (28,632,064) |
| hash-map | stable | 100,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | storage | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,655,360 (4,096) |
| hash-map | stable | 100,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | values_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| map | retained | 100 | all_false_first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | all_true_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | any_first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | any_miss_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | clear_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 20,224 (-11,776) |
| map | retained | 100 | clear_budget32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 28,928 (-3,072) |
| map | retained | 100 | collect_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | copied | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 46,336 (14,336) |
| map | retained | 100 | copy_into_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,512 → 46,336 (13,824) |
| map | retained | 100 | cursor_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | cursor_values_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | extend_existing32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | extend_new32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 35,072 (3,072) |
| map | retained | 100 | filter_map_half | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 41,728 (9,728) |
| map | retained | 100 | filter_map_into_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,512 → 41,728 (9,216) |
| map | retained | 100 | find_first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | find_last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | find_middle | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | find_miss_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | fold | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | for_each | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | from_iter | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 44,800 (12,800) |
| map | retained | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | iter_from_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | iter_rev_from_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | iter_rev_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | iter_rev_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_range_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_rev_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_rev_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | new | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,512 (512) |
| map | retained | 100 | pop_first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | pop_last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,712 → 32,000 (12,288) |
| map | retained | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | range_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | read_keys_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | read_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | read_page_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | read_page_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | retain_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 28,928 (-3,072) |
| map | retained | 100 | retain_budget32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 30,464 (-1,536) |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | reverse_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | take_entry_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | take_entry_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | try_extend_new32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 35,072 (3,072) |
| map | retained | 100 | try_fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | try_fold_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | try_next_key_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | values_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | values_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100,000 | all_false_first | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | all_true_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | any_first | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | any_miss_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | clear_all_bounded1024 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 20,224 (-7,088,640) |
| map | retained | 100,000 | clear_budget32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,105,792 (-3,072) |
| map | retained | 100,000 | collect_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | contains_key_hit | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | contains_key_miss | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | copied | 24,444,928 → 34,930,688 (10,485,760) | 65,536 → 65,536 (0) | 7,108,864 → 17,105,664 (9,996,800) |
| map | retained | 100,000 | copy_into_all_bounded1024 | 24,444,928 → 34,930,688 (10,485,760) | 65,536 → 65,536 (0) | 7,109,376 → 17,105,664 (9,996,288) |
| map | retained | 100,000 | cursor_keys_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | cursor_values_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | edit_hit_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | edit_miss_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | extend_existing32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | extend_mixed32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | extend_new32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,110,400 (1,536) |
| map | retained | 100,000 | filter_map_half | 24,444,928 → 29,687,808 (5,242,880) | 65,536 → 65,536 (0) | 7,108,864 → 12,109,056 (5,000,192) |
| map | retained | 100,000 | filter_map_into_all_bounded1024 | 24,444,928 → 29,687,808 (5,242,880) | 65,536 → 65,536 (0) | 7,109,376 → 12,109,056 (4,999,680) |
| map | retained | 100,000 | find_first | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | find_last | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | find_middle | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | find_miss_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | first | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | fold | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | for_each | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | from_iter | 24,444,928 → 34,930,688 (10,485,760) | 65,536 → 65,536 (0) | 7,108,864 → 17,105,664 (9,996,800) |
| map | retained | 100,000 | get_hit_batch32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | get_hit_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | get_key_value_hit | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | get_key_value_miss | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | get_miss_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | insert_existing_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | insert_new_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | is_empty | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | iter_from_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | iter_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | iter_prefix32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | iter_rev_from_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | iter_rev_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | iter_rev_prefix32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | keys_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | keys_prefix32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | keys_range_rev_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | keys_range_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | keys_rev_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | keys_rev_prefix32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | keys_try_next_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | last | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | len | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | new | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,109,376 (512) |
| map | retained | 100,000 | pop_first | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | pop_last | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | populate | 18,153,472 → 24,444,928 (6,291,456) | 65,536 → 65,536 (0) | 19,712 → 7,108,864 (7,089,152) |
| map | retained | 100,000 | put_existing_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | put_new_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | range_rev_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | range_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | read_keys_rev_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | read_keys_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | read_page_rev_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | read_page_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | remove_hit_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | remove_miss_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | replace_hit_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | replace_miss_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | retain_all_bounded1024 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 4,246,272 (-2,862,592) |
| map | retained | 100,000 | retain_budget32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,107,328 (-1,536) |
| map | retained | 100,000 | reverse_cursor_keys_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | reverse_cursor_values_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | reverse_keys_try_next_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | reverse_try_next_key_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | reverse_try_next_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | reverse_values_try_next_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | storage | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | swap_existing_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | swap_new_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | take_entry_hit_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | take_entry_miss_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | take_hit_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | take_miss_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | try_extend_new32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,110,400 (1,536) |
| map | retained | 100,000 | try_fold_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | try_fold_prefix32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | try_next_key_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | try_next_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | upsert_existing_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | upsert_new_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | values_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | values_prefix32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | values_try_next_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100 | all_false_first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | all_true_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | any_first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | any_miss_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | clear_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 20,224 (-11,776) |
| map | stable | 100 | clear_budget32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 28,928 (-3,072) |
| map | stable | 100 | collect_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | copied | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 46,336 (14,336) |
| map | stable | 100 | copy_into_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,512 → 46,336 (13,824) |
| map | stable | 100 | cursor_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | cursor_values_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | extend_existing32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | extend_new32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 35,072 (3,072) |
| map | stable | 100 | filter_map_half | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 41,728 (9,728) |
| map | stable | 100 | filter_map_into_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,512 → 41,728 (9,216) |
| map | stable | 100 | find_first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | find_last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | find_middle | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | find_miss_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | fold | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | for_each | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | from_iter | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 44,800 (12,800) |
| map | stable | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | iter_from_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | iter_rev_from_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | iter_rev_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | iter_rev_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_range_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_rev_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_rev_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | new | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,512 (512) |
| map | stable | 100 | pop_first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | pop_last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 32,000 (12,288) |
| map | stable | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | range_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | read_keys_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | read_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | read_page_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | read_page_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | retain_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 28,928 (-3,072) |
| map | stable | 100 | retain_budget32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 30,464 (-1,536) |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | reverse_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | take_entry_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | take_entry_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | try_extend_new32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 35,072 (3,072) |
| map | stable | 100 | try_fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | try_fold_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | try_next_key_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | values_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | values_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100,000 | all_false_first | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | all_true_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | any_first | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | any_miss_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | clear_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 20,224 (-7,088,640) |
| map | stable | 100,000 | clear_budget32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,105,792 (-3,072) |
| map | stable | 100,000 | collect_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | copied | 18,153,472 → 18,153,472 (0) | 7,667,712 → 18,153,472 (10,485,760) | 7,108,864 → 17,105,664 (9,996,800) |
| map | stable | 100,000 | copy_into_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 18,153,472 (10,485,760) | 7,109,376 → 17,105,664 (9,996,288) |
| map | stable | 100,000 | cursor_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | cursor_values_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | extend_existing32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | extend_new32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,110,400 (1,536) |
| map | stable | 100,000 | filter_map_half | 18,153,472 → 18,153,472 (0) | 7,667,712 → 12,910,592 (5,242,880) | 7,108,864 → 12,109,056 (5,000,192) |
| map | stable | 100,000 | filter_map_into_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 12,910,592 (5,242,880) | 7,109,376 → 12,109,056 (4,999,680) |
| map | stable | 100,000 | find_first | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | find_last | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | find_middle | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | find_miss_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | first | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | fold | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | for_each | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | from_iter | 18,153,472 → 18,153,472 (0) | 7,667,712 → 18,153,472 (10,485,760) | 7,108,864 → 17,105,664 (9,996,800) |
| map | stable | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | iter_from_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | iter_rev_from_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | iter_rev_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | iter_rev_prefix32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | keys_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | keys_prefix32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | keys_range_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | keys_range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | keys_rev_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | keys_rev_prefix32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | keys_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | last | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | new | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,109,376 (512) |
| map | stable | 100,000 | pop_first | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | pop_last | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 7,667,712 (6,291,456) | 19,712 → 7,108,864 (7,089,152) |
| map | stable | 100,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | range_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | read_keys_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | read_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | read_page_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | read_page_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | retain_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 4,246,272 (-2,862,592) |
| map | stable | 100,000 | retain_budget32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,107,328 (-1,536) |
| map | stable | 100,000 | reverse_cursor_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | reverse_cursor_values_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | reverse_keys_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | reverse_try_next_key_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | reverse_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | reverse_values_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | storage | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | take_entry_hit_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | take_entry_miss_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | try_extend_new32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,110,400 (1,536) |
| map | stable | 100,000 | try_fold_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | try_fold_prefix32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | try_next_key_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | values_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | values_prefix32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | values_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| node-store | retained | 100 | contains-batch | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | contains-missing | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,512 → 32,512 (0) |
| node-store | retained | 100 | contains-single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | edit-batch | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | edit-single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | get-batch | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | get-missing | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,512 → 32,512 (0) |
| node-store | retained | 100 | get-single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | ids-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | ids-try-next | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | insert-batch | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 37,120 (3,072) |
| node-store | retained | 100 | insert-single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | is-empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-from-after-last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-from-middle | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-ids-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-try-next | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-try-next-id | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 20,224 → 34,048 (13,824) |
| node-store | retained | 100 | remove-batch | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 29,440 (-4,608) |
| node-store | retained | 100 | remove-missing | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,512 → 32,512 (0) |
| node-store | retained | 100 | remove-single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 32,512 (-1,536) |
| node-store | retained | 100 | scan-after-last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | scan-after-removed | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,512 → 32,512 (0) |
| node-store | retained | 100 | scan-middle | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | scan-pages-256 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | scan-pages-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | scan-prefix | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | scan-zero | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100,000 | contains-batch | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | contains-missing | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | retained | 100,000 | contains-single | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | edit-batch | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | edit-single | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | get-batch | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | get-missing | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | retained | 100,000 | get-single | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | ids-full | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | ids-try-next | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | insert-batch | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,019,584 (3,072) |
| node-store | retained | 100,000 | insert-single | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,018,048 (1,536) |
| node-store | retained | 100,000 | is-empty | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | iter-from-after-last | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | iter-from-middle | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | iter-full | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | iter-ids-full | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | iter-try-next | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | iter-try-next-id | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | len | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | populate | 18,153,472 → 27,590,656 (9,437,184) | 65,536 → 65,536 (0) | 20,224 → 10,016,512 (9,996,288) |
| node-store | retained | 100,000 | remove-batch | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 9,841,920 (-174,592) |
| node-store | retained | 100,000 | remove-missing | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | retained | 100,000 | remove-single | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,010,880 (-5,632) |
| node-store | retained | 100,000 | scan-after-last | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | scan-after-removed | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | retained | 100,000 | scan-middle | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | scan-pages-256 | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | scan-pages-32 | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | scan-prefix | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | scan-zero | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100 | contains-batch | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | contains-missing | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,512 → 32,512 (0) |
| node-store | stable | 100 | contains-single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | edit-batch | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | edit-single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | get-batch | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | get-missing | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,512 → 32,512 (0) |
| node-store | stable | 100 | get-single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | ids-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | ids-try-next | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | insert-batch | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 37,120 (3,072) |
| node-store | stable | 100 | insert-single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | is-empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-from-after-last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-from-middle | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-ids-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-try-next | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-try-next-id | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 20,224 → 34,048 (13,824) |
| node-store | stable | 100 | remove-batch | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 29,440 (-4,608) |
| node-store | stable | 100 | remove-missing | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,512 → 32,512 (0) |
| node-store | stable | 100 | remove-single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 32,512 (-1,536) |
| node-store | stable | 100 | scan-after-last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | scan-after-removed | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,512 → 32,512 (0) |
| node-store | stable | 100 | scan-middle | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | scan-pages-256 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | scan-pages-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | scan-prefix | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | scan-zero | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100,000 | contains-batch | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | contains-missing | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | stable | 100,000 | contains-single | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | edit-batch | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | edit-single | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | get-batch | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | get-missing | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | stable | 100,000 | get-single | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | ids-full | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | ids-try-next | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | insert-batch | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,019,584 (3,072) |
| node-store | stable | 100,000 | insert-single | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,018,048 (1,536) |
| node-store | stable | 100,000 | is-empty | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | iter-from-after-last | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | iter-from-middle | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | iter-full | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | iter-ids-full | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | iter-try-next | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | iter-try-next-id | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 10,813,440 (9,437,184) | 20,224 → 10,016,512 (9,996,288) |
| node-store | stable | 100,000 | remove-batch | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 9,841,920 (-174,592) |
| node-store | stable | 100,000 | remove-missing | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | stable | 100,000 | remove-single | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,010,880 (-5,632) |
| node-store | stable | 100,000 | scan-after-last | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | scan-after-removed | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | stable | 100,000 | scan-middle | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | scan-pages-256 | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | scan-pages-32 | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | scan-prefix | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | scan-zero | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| radix-map | retained | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 41,472 (-29,696) |
| radix-map | retained | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 62,976 (-8,192) |
| radix-map | retained | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 94,976 → 94,976 (0) |
| radix-map | retained | 100 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 94,976 → 94,976 (0) |
| radix-map | retained | 100 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 94,976 → 94,976 (0) |
| radix-map | retained | 100 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 94,976 → 94,976 (0) |
| radix-map | retained | 100 | corpus32_range | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 94,976 → 94,976 (0) |
| radix-map | retained | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 83,456 (12,288) |
| radix-map | retained | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,424 (256) |
| radix-map | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,680 (512) |
| radix-map | retained | 100 | page_first32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,712 → 71,168 (51,456) |
| radix-map | retained | 100 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | prefix_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,424 (256) |
| radix-map | retained | 100 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 70,912 (-256) |
| radix-map | retained | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,424 (256) |
| radix-map | retained | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 70,912 (-256) |
| radix-map | retained | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100,000 | clear_all_bounded | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 41,472 (-33,812,480) |
| radix-map | retained | 100,000 | clear_step32 | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,845,760 (-8,192) |
| radix-map | retained | 100,000 | contains_key_hit | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | contains_key_miss | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | corpus32_binary_and_empty_keys | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,877,760 → 33,877,760 (0) |
| radix-map | retained | 100,000 | corpus32_longest_prefix | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,877,760 → 33,877,760 (0) |
| radix-map | retained | 100,000 | corpus32_prefix_branching | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,877,760 → 33,877,760 (0) |
| radix-map | retained | 100,000 | corpus32_prefix_continuation | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,877,760 → 33,877,760 (0) |
| radix-map | retained | 100,000 | corpus32_range | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,877,760 → 33,877,760 (0) |
| radix-map | retained | 100,000 | cursor_keys_full | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | cursor_values_full | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | edit_hit_single | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | first | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | get_hit_batch32 | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | get_hit_single | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | get_miss_batch32 | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | get_miss_single | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | insert_existing_single | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | insert_new_batch32 | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,866,240 (12,288) |
| radix-map | retained | 100,000 | insert_new_single | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,854,208 (256) |
| radix-map | retained | 100,000 | is_empty | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | iter_full | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | iter_prefix32 | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | keys_full | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | keys_try_next_full | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | last | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | len | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | longest_prefix_hit | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | longest_prefix_miss | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | new_empty | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,854,464 (512) |
| radix-map | retained | 100,000 | page_first32 | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | page_seek75_next32 | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | populate | 18,153,472 → 51,970,048 (33,816,576) | 65,536 → 65,536 (0) | 19,712 → 33,853,952 (33,834,240) |
| radix-map | retained | 100,000 | prefix_iter_group | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | prefix_miss | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | prefix_page32 | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | put_existing_single | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | put_new_single | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,854,208 (256) |
| radix-map | retained | 100,000 | range_iter_seek75_page32 | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | range_seek75_page32 | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | remove_hit_single | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,696 (-256) |
| radix-map | retained | 100,000 | remove_miss_single | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | storage | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | swap_existing_single | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | swap_new_single | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,854,208 (256) |
| radix-map | retained | 100,000 | take_hit_single | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,696 (-256) |
| radix-map | retained | 100,000 | take_miss_single | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | try_next_full | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | try_next_key_full | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | values_full | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | values_try_next_full | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 41,472 (-29,696) |
| radix-map | stable | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 62,976 (-8,192) |
| radix-map | stable | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 94,976 → 94,976 (0) |
| radix-map | stable | 100 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 94,976 → 94,976 (0) |
| radix-map | stable | 100 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 94,976 → 94,976 (0) |
| radix-map | stable | 100 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 94,976 → 94,976 (0) |
| radix-map | stable | 100 | corpus32_range | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 94,976 → 94,976 (0) |
| radix-map | stable | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 83,456 (12,288) |
| radix-map | stable | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,424 (256) |
| radix-map | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,680 (512) |
| radix-map | stable | 100 | page_first32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 71,168 (51,456) |
| radix-map | stable | 100 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | prefix_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,424 (256) |
| radix-map | stable | 100 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 70,912 (-256) |
| radix-map | stable | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,424 (256) |
| radix-map | stable | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 70,912 (-256) |
| radix-map | stable | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 41,472 (-33,812,480) |
| radix-map | stable | 100,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,845,760 (-8,192) |
| radix-map | stable | 100,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,877,760 → 33,877,760 (0) |
| radix-map | stable | 100,000 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,877,760 → 33,877,760 (0) |
| radix-map | stable | 100,000 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,877,760 → 33,877,760 (0) |
| radix-map | stable | 100,000 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,877,760 → 33,877,760 (0) |
| radix-map | stable | 100,000 | corpus32_range | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,877,760 → 33,877,760 (0) |
| radix-map | stable | 100,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | first | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,866,240 (12,288) |
| radix-map | stable | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,854,208 (256) |
| radix-map | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | keys_full | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | last | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | new_empty | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,854,464 (512) |
| radix-map | stable | 100,000 | page_first32 | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 35,192,832 (33,816,576) | 19,712 → 33,853,952 (33,834,240) |
| radix-map | stable | 100,000 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | prefix_miss | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,854,208 (256) |
| radix-map | stable | 100,000 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,696 (-256) |
| radix-map | stable | 100,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | storage | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,854,208 (256) |
| radix-map | stable | 100,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,696 (-256) |
| radix-map | stable | 100,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | values_full | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |

## API coverage

Method names identify the public API exercised by each timed workload. A row can cover collaborating methods; it is not an isolated timing for each method in that row. The mandatory source/catalog check passed with scope **explicit subset/custom configuration**: [coverage.json](coverage.json). The exact authoritative method classifications, case catalog and exclusions are archived in [api-coverage.json](api-coverage.json); the checker is [check-api-coverage.py](check-api-coverage.py). These inputs are hash-bound to the raw run's source manifest.

| Method | Timed case(s) |
|---|---|
| `Deque::back` | deque/back |
| `Deque::front` | deque/front |
| `Deque::get` | deque/get_hit_batch32, deque/get_hit_single, deque/get_miss_single |
| `Deque::is_empty` | deque/is_empty |
| `Deque::iter` | deque/iter_full, deque/iter_prefix32 |
| `Deque::iter_from` | deque/iter_all_false, deque/iter_all_true, deque/iter_any_hit, deque/iter_any_miss, deque/iter_find_middle, deque/iter_find_miss, deque/iter_from_end, deque/iter_from_middle32, deque/iter_read_page32, deque/iter_remaining, deque/iter_size_hint, deque/iter_try_fold_full, deque/iter_try_next32 |
| `Deque::len` | deque/len |
| `Deque::pop_back` | deque/pop_back_batch32, deque/pop_back_single |
| `Deque::pop_front` | deque/pop_front_batch32, deque/pop_front_single |
| `Deque::push_back` | deque/push_back_batch32, deque/push_back_single |
| `Deque::push_front` | deque/push_front_batch32, deque/push_front_single |
| `Deque::read_page` | deque/read_page_end, deque/read_page_middle32, deque/read_page_tail32 |
| `Deque::truncate_front` | deque/truncate_front_budget256, deque/truncate_front_budget32, deque/truncate_front_single |
| `HashMap::all` | hash-map/all_false, hash-map/all_true |
| `HashMap::any` | hash-map/any_false, hash-map/any_true |
| `HashMap::clear` | hash-map/clear_all_bounded, hash-map/clear_step32 |
| `HashMap::contains_key` | hash-map/contains_key_hit, hash-map/contains_key_miss |
| `HashMap::edit` | hash-map/edit_hit_single, hash-map/edit_miss_single |
| `HashMap::extend` | hash-map/extend_mixed32 |
| `HashMap::find` | hash-map/find_hit, hash-map/find_miss |
| `HashMap::fold` | hash-map/fold_full |
| `HashMap::for_each` | hash-map/for_each_full |
| `HashMap::get` | hash-map/get_hit_batch32, hash-map/get_hit_single, hash-map/get_miss_batch32, hash-map/get_miss_single |
| `HashMap::get_key_value` | hash-map/get_key_value_hit, hash-map/get_key_value_miss |
| `HashMap::insert` | hash-map/insert_existing_single, hash-map/insert_new_batch32, hash-map/insert_new_single, hash-map/insert_partition_boundary_probe |
| `HashMap::is_empty` | hash-map/is_empty |
| `HashMap::iter` | hash-map/cursor_keys_full, hash-map/cursor_values_full, hash-map/iter_full, hash-map/iter_prefix32, hash-map/try_next_full, hash-map/try_next_key_full |
| `HashMap::keys` | hash-map/keys_full, hash-map/keys_try_next_full |
| `HashMap::len` | hash-map/len |
| `HashMap::new` | hash-map/new_empty |
| `HashMap::put` | hash-map/put_existing_single, hash-map/put_new_single |
| `HashMap::remove` | hash-map/remove_hit_single, hash-map/remove_miss_single |
| `HashMap::replace` | hash-map/replace_hit_single, hash-map/replace_miss_single |
| `HashMap::storage` | hash-map/storage |
| `HashMap::swap` | hash-map/swap_existing_single, hash-map/swap_new_single |
| `HashMap::take` | hash-map/take_hit_single, hash-map/take_miss_single |
| `HashMap::try_extend` | hash-map/try_extend_mixed32 |
| `HashMap::upsert` | hash-map/upsert_existing_single, hash-map/upsert_new_single |
| `HashMap::values` | hash-map/values_full, hash-map/values_try_next_full |
| `HashMapCursor::keys` | hash-map/cursor_keys_full |
| `HashMapCursor::next` | hash-map/iter_full, hash-map/iter_prefix32 |
| `HashMapCursor::try_next` | hash-map/try_next_full |
| `HashMapCursor::try_next_key` | hash-map/try_next_key_full |
| `HashMapCursor::values` | hash-map/cursor_values_full |
| `HashMapKeys::next` | hash-map/cursor_keys_full, hash-map/keys_full |
| `HashMapKeys::try_next` | hash-map/keys_try_next_full |
| `HashMapValues::next` | hash-map/cursor_values_full, hash-map/values_full |
| `HashMapValues::try_next` | hash-map/values_try_next_full |
| `Iterator::collect` | map/collect_seek75_page32 |
| `Iterator::next` | map/iter_from_seek75_page32, map/iter_full, map/iter_prefix32, map/iter_rev_from_seek75_page32, map/iter_rev_full, map/iter_rev_prefix32, map/keys_full, map/keys_prefix32, map/keys_rev_full, map/keys_rev_prefix32, map/values_full, map/values_prefix32 |
| `Iterator::try_fold` | deque/iter_try_fold_full, map/try_fold_full, map/try_fold_prefix32 |
| `Map::all` | map/all_false_first, map/all_true_full |
| `Map::any` | map/any_first, map/any_miss_full |
| `Map::clear` | map/clear_all_bounded1024, map/clear_budget32 |
| `Map::contains_key` | map/contains_key_hit, map/contains_key_miss |
| `Map::copied` | map/copied |
| `Map::copy_into` | map/copy_into_all_bounded1024 |
| `Map::edit` | map/edit_hit_single, map/edit_miss_single |
| `Map::extend` | map/extend_existing32, map/extend_mixed32, map/extend_new32 |
| `Map::filter_map` | map/filter_map_half |
| `Map::filter_map_into` | map/filter_map_into_all_bounded1024 |
| `Map::find` | map/find_first, map/find_last, map/find_middle, map/find_miss_full |
| `Map::first` | map/first |
| `Map::fold` | map/fold |
| `Map::for_each` | map/for_each |
| `Map::from_iter` | map/from_iter |
| `Map::get` | map/get_hit_batch32, map/get_hit_single, map/get_miss_single |
| `Map::get_key_value` | map/get_key_value_hit, map/get_key_value_miss |
| `Map::insert` | map/insert_existing_single, map/insert_new_single |
| `Map::is_empty` | map/is_empty |
| `Map::iter` | map/iter_full, map/iter_prefix32, map/try_fold_full, map/try_fold_prefix32 |
| `Map::iter_from` | map/collect_seek75_page32, map/cursor_keys_seek75_page32, map/cursor_values_seek75_page32, map/iter_from_seek75_page32, map/try_next_key_seek75_page32, map/try_next_seek75_page32 |
| `Map::iter_rev` | map/iter_rev_full, map/iter_rev_prefix32 |
| `Map::iter_rev_from` | map/iter_rev_from_seek75_page32, map/reverse_cursor_keys_seek75_page32, map/reverse_cursor_values_seek75_page32, map/reverse_try_next_key_seek75_page32, map/reverse_try_next_seek75_page32 |
| `Map::keys` | map/keys_full, map/keys_prefix32 |
| `Map::keys_range` | map/keys_range_seek75_page32, map/keys_try_next_seek75_page32 |
| `Map::keys_range_rev` | map/keys_range_rev_seek75_page32, map/reverse_keys_try_next_seek75_page32 |
| `Map::keys_rev` | map/keys_rev_full, map/keys_rev_prefix32 |
| `Map::last` | map/last |
| `Map::len` | map/len |
| `Map::new` | map/new |
| `Map::pop_first` | map/pop_first |
| `Map::pop_last` | map/pop_last |
| `Map::put` | map/put_existing_single, map/put_new_single |
| `Map::range` | map/range_seek75_page32 |
| `Map::range_rev` | map/range_rev_seek75_page32 |
| `Map::read_keys` | map/read_keys_seek75_page32 |
| `Map::read_keys_rev` | map/read_keys_rev_seek75_page32 |
| `Map::read_page` | map/read_page_seek75_page32 |
| `Map::read_page_rev` | map/read_page_rev_seek75_page32 |
| `Map::remove` | map/remove_hit_single, map/remove_miss_single |
| `Map::replace` | map/replace_hit_single, map/replace_miss_single |
| `Map::retain` | map/retain_all_bounded1024, map/retain_budget32 |
| `Map::storage` | map/storage |
| `Map::swap` | map/swap_existing_single, map/swap_new_single |
| `Map::take` | map/take_hit_single, map/take_miss_single |
| `Map::take_entry` | map/take_entry_hit_single, map/take_entry_miss_single |
| `Map::try_extend` | map/try_extend_new32 |
| `Map::upsert` | map/upsert_existing_single, map/upsert_new_single |
| `Map::values` | map/values_full, map/values_prefix32 |
| `MapCursor::keys` | map/cursor_keys_seek75_page32 |
| `MapCursor::next` | map/iter_from_seek75_page32, map/iter_full, map/iter_prefix32 |
| `MapCursor::try_next` | map/try_next_seek75_page32 |
| `MapCursor::try_next_key` | map/try_next_key_seek75_page32 |
| `MapCursor::values` | map/cursor_values_seek75_page32, map/values_try_next_seek75_page32 |
| `MapKeys::next` | map/keys_full, map/keys_prefix32 |
| `MapKeys::try_next` | map/keys_try_next_seek75_page32 |
| `MapReverseCursor::keys` | map/reverse_cursor_keys_seek75_page32 |
| `MapReverseCursor::next` | map/iter_rev_from_seek75_page32, map/iter_rev_full, map/iter_rev_prefix32 |
| `MapReverseCursor::try_next` | map/reverse_try_next_seek75_page32 |
| `MapReverseCursor::try_next_key` | map/reverse_try_next_key_seek75_page32 |
| `MapReverseCursor::values` | map/reverse_cursor_values_seek75_page32, map/reverse_values_try_next_seek75_page32 |
| `MapReverseKeys::next` | map/keys_rev_full, map/keys_rev_prefix32 |
| `MapReverseKeys::try_next` | map/reverse_keys_try_next_seek75_page32 |
| `MapValues::next` | map/values_full, map/values_prefix32 |
| `MapValues::try_next` | map/reverse_values_try_next_seek75_page32, map/values_try_next_seek75_page32 |
| `NodeIds::next` | node-store/ids-full |
| `NodeIds::try_next` | node-store/ids-try-next |
| `NodeIter::ids` | node-store/iter-ids-full |
| `NodeIter::next` | node-store/iter-full |
| `NodeIter::try_next` | node-store/iter-try-next |
| `NodeIter::try_next_id` | node-store/iter-try-next-id |
| `NodeStore::contains` | node-store/contains-batch, node-store/contains-missing, node-store/contains-single |
| `NodeStore::edit` | node-store/edit-batch, node-store/edit-single |
| `NodeStore::get` | node-store/get-batch, node-store/get-missing, node-store/get-single |
| `NodeStore::ids` | node-store/ids-full |
| `NodeStore::insert` | node-store/insert-batch, node-store/insert-single |
| `NodeStore::is_empty` | node-store/is-empty |
| `NodeStore::iter` | node-store/iter-full |
| `NodeStore::iter_from` | node-store/iter-from-after-last, node-store/iter-from-middle |
| `NodeStore::len` | node-store/len |
| `NodeStore::remove` | node-store/remove-batch, node-store/remove-missing, node-store/remove-single |
| `NodeStore::scan` | node-store/scan-after-last, node-store/scan-after-removed, node-store/scan-middle, node-store/scan-pages-256, node-store/scan-pages-32, node-store/scan-prefix, node-store/scan-zero |
| `RadixIter::keys` | radix-map/cursor_keys_full |
| `RadixIter::next` | radix-map/iter_full, radix-map/iter_prefix32, radix-map/prefix_iter_group, radix-map/range_iter_seek75_page32 |
| `RadixIter::try_next` | radix-map/try_next_full |
| `RadixIter::try_next_key` | radix-map/try_next_key_full |
| `RadixIter::values` | radix-map/cursor_values_full |
| `RadixKeys::next` | radix-map/cursor_keys_full, radix-map/keys_full |
| `RadixKeys::try_next` | radix-map/keys_try_next_full |
| `RadixMap::clear` | radix-map/clear_all_bounded, radix-map/clear_step32 |
| `RadixMap::contains_key` | radix-map/contains_key_hit, radix-map/contains_key_miss |
| `RadixMap::edit` | radix-map/edit_hit_single |
| `RadixMap::first` | radix-map/first |
| `RadixMap::get` | radix-map/corpus32_binary_and_empty_keys, radix-map/get_hit_batch32, radix-map/get_hit_single, radix-map/get_miss_batch32, radix-map/get_miss_single |
| `RadixMap::insert` | radix-map/insert_existing_single, radix-map/insert_new_batch32, radix-map/insert_new_single |
| `RadixMap::is_empty` | radix-map/is_empty |
| `RadixMap::iter` | radix-map/cursor_keys_full, radix-map/cursor_values_full, radix-map/iter_full, radix-map/iter_prefix32, radix-map/try_next_full, radix-map/try_next_key_full |
| `RadixMap::keys` | radix-map/keys_full, radix-map/keys_try_next_full |
| `RadixMap::last` | radix-map/last |
| `RadixMap::len` | radix-map/len |
| `RadixMap::longest_prefix` | radix-map/corpus32_longest_prefix, radix-map/longest_prefix_hit, radix-map/longest_prefix_miss |
| `RadixMap::new` | radix-map/new_empty |
| `RadixMap::page` | radix-map/page_first32, radix-map/page_seek75_next32 |
| `RadixMap::prefix` | radix-map/corpus32_prefix_branching, radix-map/corpus32_prefix_continuation, radix-map/prefix_miss, radix-map/prefix_page32 |
| `RadixMap::prefix_iter` | radix-map/prefix_iter_group |
| `RadixMap::put` | radix-map/put_existing_single, radix-map/put_new_single |
| `RadixMap::range` | radix-map/corpus32_range, radix-map/range_seek75_page32 |
| `RadixMap::range_iter` | radix-map/range_iter_seek75_page32 |
| `RadixMap::remove` | radix-map/remove_hit_single, radix-map/remove_miss_single |
| `RadixMap::storage` | radix-map/storage |
| `RadixMap::swap` | radix-map/swap_existing_single, radix-map/swap_new_single |
| `RadixMap::take` | radix-map/take_hit_single, radix-map/take_miss_single |
| `RadixMap::values` | radix-map/values_full, radix-map/values_try_next_full |
| `RadixValues::next` | radix-map/cursor_values_full, radix-map/values_full |
| `RadixValues::try_next` | radix-map/values_try_next_full |
| `SequenceIter::next` | deque/iter_all_false, deque/iter_all_true, deque/iter_any_hit, deque/iter_any_miss, deque/iter_find_middle, deque/iter_find_miss, deque/iter_from_end, deque/iter_from_middle32, deque/iter_full, deque/iter_prefix32, deque/iter_try_fold_full |
| `SequenceIter::read_page` | deque/iter_read_page32 |
| `SequenceIter::remaining` | deque/iter_read_page32, deque/iter_remaining |
| `SequenceIter::size_hint` | deque/iter_size_hint |
| `SequenceIter::try_next` | deque/iter_try_next32 |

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
- Archived raw-file SHA-256: `0f68e3fc2415027ab02eb9dfe6c6366d0af0e88d2fb5f5b1bb3ab5d0425a6ab3` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [deque-retained](artifacts/deque-retained.wasm) | 1,021,966 | `a061226328b7d3ac0c8e290d3f0c3d91436a9f3ceed458c55edb7dea31ac9653` |
| [deque-stable](artifacts/deque-stable.wasm) | 1,022,011 | `2700fcae88cb4b91de575ae55e4f22373833de07ffc7f3415d452acaee55ef0d` |
| [hash-map-retained](artifacts/hash-map-retained.wasm) | 1,073,946 | `2d735a0bda1e321b0cba7013a47f2b13aa63c3f9f81a4639ec949350314026bd` |
| [hash-map-stable](artifacts/hash-map-stable.wasm) | 1,073,999 | `ec7af1fc4e072ef3b95be8f7eeea72e25638ab51e314f54d1e632ce0da5a67f4` |
| [map-retained](artifacts/map-retained.wasm) | 1,238,539 | `47b2a5f009367c4fd5c8936b1e65d44ae4c89acd9a2d1291babb73470566577a` |
| [map-stable](artifacts/map-stable.wasm) | 1,237,563 | `ea4fd8642bcf20edcf4b9c6c61196cb546355b37a50f626cfd1751eeb152764b` |
| [node-store-retained](artifacts/node-store-retained.wasm) | 1,077,604 | `6027cc3739736382c6176394e033f0dc2aa6a22066eb8e732904058f7c400f1e` |
| [node-store-stable](artifacts/node-store-stable.wasm) | 1,077,659 | `5d66071d0e64a6aa0d6c2725f94f37a283bd80dc27b99f123a6e4520e1ed715b` |
| [radix-map-retained](artifacts/radix-map-retained.wasm) | 1,070,459 | `c6cc0e75e754852bfde8676f70b93876040fb764bc23b2b2088afa92f25a9f06` |
| [radix-map-stable](artifacts/radix-map-stable.wasm) | 1,070,512 | `7373fdcca2f96a34c0e9de09cd2ad1aedd9b0e857383554ac52b4bb9a7183e35` |
