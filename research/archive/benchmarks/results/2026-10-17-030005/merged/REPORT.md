# cdk-rsx collection API benchmark — 2026-10-17 03:01:06 UTC

Focused configuration (complete for the selected cases): 522 cases, 522 verified samples, 1,802 measured canister messages; 1 trial(s) per case. Sizes: 100, 10,000, 100,000. Placements: retained, stable.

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
| hash-map | retained | 100 | all_false | 1 / calls | 1 | 111,856 | 26,029 | 111,856 | 26,029 |
| hash-map | retained | 100 | all_true | 1 / calls | 1 | 465,300 | 379,473 | 465,300 | 379,473 |
| hash-map | retained | 100 | any_false | 1 / calls | 1 | 465,352 | 379,525 | 465,352 | 379,525 |
| hash-map | retained | 100 | any_true | 1 / calls | 1 | 123,901 | 38,074 | 123,901 | 38,074 |
| hash-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 3,434,382 | 3,348,608 | 34,343.82 | 33,486.08 |
| hash-map | retained | 100 | clear_step32 | 32 / entries | 1 | 1,366,290 | 1,280,516 | 42,696.56 | 40,016.12 |
| hash-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 104,878 | 19,051 | 104,878 | 19,051 |
| hash-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 103,672 | 17,845 | 103,672 | 17,845 |
| hash-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 426,850 | 341,023 | 4,268.50 | 3,410.23 |
| hash-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 465,948 | 380,121 | 4,659.48 | 3,801.21 |
| hash-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 188,877 | 103,103 | 188,877 | 103,103 |
| hash-map | retained | 100 | edit_miss_single | 1 / calls | 1 | 102,218 | 16,444 | 102,218 | 16,444 |
| hash-map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 912,726 | 826,713 | 28,522.69 | 25,834.78 |
| hash-map | retained | 100 | find_hit | 1 / calls | 1 | 125,107 | 39,280 | 125,107 | 39,280 |
| hash-map | retained | 100 | find_miss | 1 / calls | 1 | 464,677 | 378,850 | 464,677 | 378,850 |
| hash-map | retained | 100 | fold_full | 100 / entries | 1 | 474,219 | 388,392 | 4,742.19 | 3,883.92 |
| hash-map | retained | 100 | for_each_full | 100 / entries | 1 | 466,973 | 381,146 | 4,669.73 | 3,811.46 |
| hash-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 406,822 | 321,026 | 12,713.19 | 10,032.06 |
| hash-map | retained | 100 | get_hit_single | 1 / calls | 1 | 105,301 | 19,474 | 105,301 | 19,474 |
| hash-map | retained | 100 | get_key_value_hit | 1 / calls | 1 | 106,310 | 20,483 | 106,310 | 20,483 |
| hash-map | retained | 100 | get_key_value_miss | 1 / calls | 1 | 104,240 | 18,413 | 104,240 | 18,413 |
| hash-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 366,539 | 280,743 | 11,454.34 | 8,773.22 |
| hash-map | retained | 100 | get_miss_single | 1 / calls | 1 | 103,911 | 18,084 | 103,911 | 18,084 |
| hash-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 187,882 | 102,108 | 187,882 | 102,108 |
| hash-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,092,744 | 1,006,617 | 34,148.25 | 31,456.78 |
| hash-map | retained | 100 | insert_new_single | 1 / calls | 1 | 221,011 | 134,911 | 221,011 | 134,911 |
| hash-map | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 208,018 | 122,244 | 208,018 | 122,244 |
| hash-map | retained | 100 | is_empty | 1 / calls | 1 | 96,852 | 11,409 | 96,852 | 11,409 |
| hash-map | retained | 100 | iter_full | 100 / entries | 1 | 466,740 | 380,913 | 4,667.40 | 3,809.13 |
| hash-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 301,214 | 215,288 | 9,412.94 | 6,727.75 |
| hash-map | retained | 100 | keys_full | 100 / entries | 1 | 427,560 | 341,733 | 4,275.60 | 3,417.33 |
| hash-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 426,672 | 340,845 | 4,266.72 | 3,408.45 |
| hash-map | retained | 100 | len | 1 / calls | 1 | 96,859 | 11,416 | 96,859 | 11,416 |
| hash-map | retained | 100 | new_empty | 1 / calls | 1 | 246,089 | 158,814 | 246,089 | 158,814 |
| hash-map | retained | 100 | populate | 100 / entry | 1 | 3,073,364 | 2,987,281 | 30,733.64 | 29,872.81 |
| hash-map | retained | 100 | put_existing_single | 1 / calls | 1 | 187,168 | 101,394 | 187,168 | 101,394 |
| hash-map | retained | 100 | put_new_single | 1 / calls | 1 | 220,297 | 134,197 | 220,297 | 134,197 |
| hash-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 194,150 | 108,376 | 194,150 | 108,376 |
| hash-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,067 | 16,293 | 102,067 | 16,293 |
| hash-map | retained | 100 | replace_hit_single | 1 / calls | 1 | 188,888 | 103,114 | 188,888 | 103,114 |
| hash-map | retained | 100 | replace_miss_single | 1 / calls | 1 | 102,234 | 16,460 | 102,234 | 16,460 |
| hash-map | retained | 100 | storage | 1 / calls | 1 | 95,475 | 10,032 | 95,475 | 10,032 |
| hash-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 188,249 | 102,475 | 188,249 | 102,475 |
| hash-map | retained | 100 | swap_new_single | 1 / calls | 1 | 221,002 | 134,902 | 221,002 | 134,902 |
| hash-map | retained | 100 | take_hit_single | 1 / calls | 1 | 194,487 | 108,713 | 194,487 | 108,713 |
| hash-map | retained | 100 | take_miss_single | 1 / calls | 1 | 102,023 | 16,249 | 102,023 | 16,249 |
| hash-map | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 912,502 | 826,489 | 28,515.69 | 25,827.78 |
| hash-map | retained | 100 | try_next_full | 100 / entries | 1 | 466,543 | 380,716 | 4,665.43 | 3,807.16 |
| hash-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 426,342 | 340,515 | 4,263.42 | 3,405.15 |
| hash-map | retained | 100 | upsert_existing_single | 1 / calls | 1 | 188,781 | 103,007 | 188,781 | 103,007 |
| hash-map | retained | 100 | upsert_new_single | 1 / calls | 1 | 221,519 | 135,419 | 221,519 | 135,419 |
| hash-map | retained | 100 | values_full | 100 / entries | 1 | 466,358 | 380,531 | 4,663.58 | 3,805.31 |
| hash-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 465,333 | 379,506 | 4,653.33 | 3,795.06 |
| hash-map | retained | 10,000 | all_false | 1 / calls | 1 | 441,530 | 355,703 | 441,530 | 355,703 |
| hash-map | retained | 10,000 | all_true | 1 / calls | 1 | 26,407,314 | 26,321,487 | 26,407,314 | 26,321,487 |
| hash-map | retained | 10,000 | any_false | 1 / calls | 1 | 26,417,266 | 26,331,439 | 26,417,266 | 26,331,439 |
| hash-map | retained | 10,000 | any_true | 1 / calls | 1 | 17,033,112 | 16,947,285 | 17,033,112 | 16,947,285 |
| hash-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 419,595,143 | 418,737,414 | 41,959.51 | 41,873.74 |
| hash-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 3,672,781 | 3,587,007 | 114,774.41 | 112,093.97 |
| hash-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 348,499 | 262,672 | 348,499 | 262,672 |
| hash-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 268,682 | 182,855 | 268,682 | 182,855 |
| hash-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 22,745,782 | 22,659,955 | 2,274.58 | 2,266.00 |
| hash-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 26,655,780 | 26,569,953 | 2,665.58 | 2,657.00 |
| hash-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 512,461 | 426,687 | 512,461 | 426,687 |
| hash-map | retained | 10,000 | edit_miss_single | 1 / calls | 1 | 266,990 | 181,216 | 266,990 | 181,216 |
| hash-map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,870,540 | 3,784,766 | 120,954.38 | 118,273.94 |
| hash-map | retained | 10,000 | find_hit | 1 / calls | 1 | 17,028,112 | 16,942,285 | 17,028,112 | 16,942,285 |
| hash-map | retained | 10,000 | find_miss | 1 / calls | 1 | 26,406,571 | 26,320,744 | 26,406,571 | 26,320,744 |
| hash-map | retained | 10,000 | fold_full | 10,000 / entries | 1 | 27,366,513 | 27,280,686 | 2,736.65 | 2,728.07 |
| hash-map | retained | 10,000 | for_each_full | 10,000 / entries | 1 | 26,636,567 | 26,550,740 | 2,663.66 | 2,655.07 |
| hash-map | retained | 10,000 | get_hit_batch32 | 32 / keys | 1 | 1,977,375 | 1,891,693 | 61,792.97 | 59,115.41 |
| hash-map | retained | 10,000 | get_hit_single | 1 / calls | 1 | 348,887 | 263,060 | 348,887 | 263,060 |
| hash-map | retained | 10,000 | get_key_value_hit | 1 / calls | 1 | 349,833 | 264,006 | 349,833 | 264,006 |
| hash-map | retained | 10,000 | get_key_value_miss | 1 / calls | 1 | 269,263 | 183,436 | 269,263 | 183,436 |
| hash-map | retained | 10,000 | get_miss_batch32 | 32 / keys | 1 | 1,546,109 | 1,460,427 | 48,315.91 | 45,638.34 |
| hash-map | retained | 10,000 | get_miss_single | 1 / calls | 1 | 268,685 | 182,858 | 268,685 | 182,858 |
| hash-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 511,466 | 425,692 | 511,466 | 425,692 |
| hash-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 3,303,516 | 3,217,887 | 103,234.88 | 100,558.97 |
| hash-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 626,070 | 540,296 | 626,070 | 540,296 |
| hash-map | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 625,857 | 540,083 | 625,857 | 540,083 |
| hash-map | retained | 10,000 | is_empty | 1 / calls | 1 | 96,972 | 11,529 | 96,972 | 11,529 |
| hash-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 26,695,734 | 26,609,907 | 2,669.57 | 2,660.99 |
| hash-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,334,071 | 1,248,034 | 41,689.72 | 39,001.06 |
| hash-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 22,746,054 | 22,660,227 | 2,274.61 | 2,266.02 |
| hash-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 22,696,104 | 22,610,277 | 2,269.61 | 2,261.03 |
| hash-map | retained | 10,000 | len | 1 / calls | 1 | 96,979 | 11,536 | 96,979 | 11,536 |
| hash-map | retained | 10,000 | new_empty | 1 / calls | 1 | 242,277 | 155,002 | 242,277 | 155,002 |
| hash-map | retained | 10,000 | populate | 10,000 / entry | 20 | 310,142,478 | 308,418,445 | 31,014.25 | 30,841.84 |
| hash-map | retained | 10,000 | put_existing_single | 1 / calls | 1 | 510,752 | 424,978 | 510,752 | 424,978 |
| hash-map | retained | 10,000 | put_new_single | 1 / calls | 1 | 625,356 | 539,582 | 625,356 | 539,582 |
| hash-map | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 601,596 | 515,822 | 601,596 | 515,822 |
| hash-map | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 266,839 | 181,065 | 266,839 | 181,065 |
| hash-map | retained | 10,000 | replace_hit_single | 1 / calls | 1 | 512,472 | 426,698 | 512,472 | 426,698 |
| hash-map | retained | 10,000 | replace_miss_single | 1 / calls | 1 | 267,006 | 181,232 | 267,006 | 181,232 |
| hash-map | retained | 10,000 | storage | 1 / calls | 1 | 95,475 | 10,032 | 95,475 | 10,032 |
| hash-map | retained | 10,000 | swap_existing_single | 1 / calls | 1 | 511,833 | 426,059 | 511,833 | 426,059 |
| hash-map | retained | 10,000 | swap_new_single | 1 / calls | 1 | 626,061 | 540,287 | 626,061 | 540,287 |
| hash-map | retained | 10,000 | take_hit_single | 1 / calls | 1 | 601,933 | 516,159 | 601,933 | 516,159 |
| hash-map | retained | 10,000 | take_miss_single | 1 / calls | 1 | 266,795 | 181,021 | 266,795 | 181,021 |
| hash-map | retained | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,879,787 | 3,794,013 | 121,243.34 | 118,562.91 |
| hash-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 26,675,737 | 26,589,910 | 2,667.57 | 2,658.99 |
| hash-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 22,695,774 | 22,609,947 | 2,269.58 | 2,260.99 |
| hash-map | retained | 10,000 | upsert_existing_single | 1 / calls | 1 | 512,365 | 426,591 | 512,365 | 426,591 |
| hash-map | retained | 10,000 | upsert_new_single | 1 / calls | 1 | 626,542 | 540,768 | 626,542 | 540,768 |
| hash-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 26,655,752 | 26,569,925 | 2,665.58 | 2,656.99 |
| hash-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 26,595,765 | 26,509,938 | 2,659.58 | 2,650.99 |
| hash-map | retained | 100,000 | all_false | 1 / calls | 1 | 523,037 | 437,210 | 523,037 | 437,210 |
| hash-map | retained | 100,000 | all_true | 1 / calls | 1 | 264,434,371 | 264,348,544 | 264,434,371 | 264,348,544 |
| hash-map | retained | 100,000 | any_false | 1 / calls | 1 | 264,534,323 | 264,448,496 | 264,534,323 | 264,448,496 |
| hash-map | retained | 100,000 | any_true | 1 / calls | 1 | 76,453,215 | 76,367,388 | 76,453,215 | 76,367,388 |
| hash-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 6,760,318,618 | 6,751,912,777 | 67,603.19 | 67,519.13 |
| hash-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 7,226,541 | 7,140,767 | 225,829.41 | 223,148.97 |
| hash-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 429,713 | 343,886 | 429,713 | 343,886 |
| hash-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 348,896 | 263,069 | 348,896 | 263,069 |
| hash-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 227,833,083 | 227,747,256 | 2,278.33 | 2,277.47 |
| hash-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 266,933,081 | 266,847,254 | 2,669.33 | 2,668.47 |
| hash-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 593,677 | 507,903 | 593,677 | 507,903 |
| hash-map | retained | 100,000 | edit_miss_single | 1 / calls | 1 | 346,913 | 261,139 | 346,913 | 261,139 |
| hash-map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 7,796,059 | 7,709,929 | 243,626.84 | 240,935.28 |
| hash-map | retained | 100,000 | find_hit | 1 / calls | 1 | 76,429,268 | 76,343,441 | 76,429,268 | 76,343,441 |
| hash-map | retained | 100,000 | find_miss | 1 / calls | 1 | 264,433,628 | 264,347,801 | 264,433,628 | 264,347,801 |
| hash-map | retained | 100,000 | fold_full | 100,000 / entries | 1 | 274,033,570 | 273,947,743 | 2,740.34 | 2,739.48 |
| hash-map | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 266,733,624 | 266,647,797 | 2,667.34 | 2,666.48 |
| hash-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 4,796,954 | 4,711,272 | 149,904.81 | 147,227.25 |
| hash-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 430,101 | 344,274 | 430,101 | 344,274 |
| hash-map | retained | 100,000 | get_key_value_hit | 1 / calls | 1 | 431,047 | 345,220 | 431,047 | 345,220 |
| hash-map | retained | 100,000 | get_key_value_miss | 1 / calls | 1 | 349,477 | 263,650 | 349,477 | 263,650 |
| hash-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 3,325,442 | 3,239,760 | 103,920.06 | 101,242.50 |
| hash-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 348,606 | 262,779 | 348,606 | 262,779 |
| hash-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 592,682 | 506,908 | 592,682 | 506,908 |
| hash-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,362,866 | 7,276,870 | 230,089.56 | 227,402.19 |
| hash-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 703,381 | 617,607 | 703,381 | 617,607 |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,771,505 | 1,685,273 | 1,771,505 | 1,685,273 |
| hash-map | retained | 100,000 | is_empty | 1 / calls | 1 | 96,972 | 11,529 | 96,972 | 11,529 |
| hash-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 267,332,791 | 267,246,964 | 2,673.33 | 2,672.47 |
| hash-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 3,020,284 | 2,934,602 | 94,383.88 | 91,706.31 |
| hash-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 227,833,111 | 227,747,284 | 2,278.33 | 2,277.47 |
| hash-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 227,333,405 | 227,247,578 | 2,273.33 | 2,272.48 |
| hash-map | retained | 100,000 | len | 1 / calls | 1 | 96,979 | 11,536 | 96,979 | 11,536 |
| hash-map | retained | 100,000 | new_empty | 1 / calls | 1 | 242,277 | 155,002 | 242,277 | 155,002 |
| hash-map | retained | 100,000 | populate | 100,000 / entry | 196 | 5,348,656,684 | 5,331,758,805 | 53,486.57 | 53,317.59 |
| hash-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 591,968 | 506,194 | 591,968 | 506,194 |
| hash-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 702,667 | 616,893 | 702,667 | 616,893 |
| hash-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 681,599 | 595,825 | 681,599 | 595,825 |
| hash-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 346,762 | 260,988 | 346,762 | 260,988 |
| hash-map | retained | 100,000 | replace_hit_single | 1 / calls | 1 | 593,688 | 507,914 | 593,688 | 507,914 |
| hash-map | retained | 100,000 | replace_miss_single | 1 / calls | 1 | 346,929 | 261,155 | 346,929 | 261,155 |
| hash-map | retained | 100,000 | storage | 1 / calls | 1 | 95,475 | 10,032 | 95,475 | 10,032 |
| hash-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 593,049 | 507,275 | 593,049 | 507,275 |
| hash-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 703,372 | 617,598 | 703,372 | 617,598 |
| hash-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 681,936 | 596,162 | 681,936 | 596,162 |
| hash-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 346,718 | 260,944 | 346,718 | 260,944 |
| hash-map | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 7,802,841 | 7,716,741 | 243,838.78 | 241,148.16 |
| hash-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 267,132,794 | 267,046,967 | 2,671.33 | 2,670.47 |
| hash-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 227,333,075 | 227,247,248 | 2,273.33 | 2,272.47 |
| hash-map | retained | 100,000 | upsert_existing_single | 1 / calls | 1 | 593,581 | 507,807 | 593,581 | 507,807 |
| hash-map | retained | 100,000 | upsert_new_single | 1 / calls | 1 | 703,871 | 618,097 | 703,871 | 618,097 |
| hash-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 266,932,809 | 266,846,982 | 2,669.33 | 2,668.47 |
| hash-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 266,333,066 | 266,247,239 | 2,663.33 | 2,662.47 |
| hash-map | stable | 100 | all_false | 1 / calls | 1 | 197,727 | 111,560 | 197,727 | 111,560 |
| hash-map | stable | 100 | all_true | 1 / calls | 1 | 528,628 | 442,461 | 528,628 | 442,461 |
| hash-map | stable | 100 | any_false | 1 / calls | 1 | 528,680 | 442,513 | 528,680 | 442,513 |
| hash-map | stable | 100 | any_true | 1 / calls | 1 | 212,238 | 126,071 | 212,238 | 126,071 |
| hash-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 4,165,938 | 4,079,824 | 41,659.38 | 40,798.24 |
| hash-map | stable | 100 | clear_step32 | 32 / entries | 1 | 1,602,164 | 1,516,050 | 50,067.62 | 47,376.56 |
| hash-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 190,459 | 104,292 | 190,459 | 104,292 |
| hash-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 189,021 | 102,854 | 189,021 | 102,854 |
| hash-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 479,768 | 393,601 | 4,797.68 | 3,936.01 |
| hash-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 529,266 | 443,099 | 5,292.66 | 4,430.99 |
| hash-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 354,437 | 268,323 | 354,437 | 268,323 |
| hash-map | stable | 100 | edit_miss_single | 1 / calls | 1 | 187,535 | 101,421 | 187,535 | 101,421 |
| hash-map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,010,795 | 924,453 | 31,587.34 | 28,889.16 |
| hash-map | stable | 100 | find_hit | 1 / calls | 1 | 213,444 | 127,277 | 213,444 | 127,277 |
| hash-map | stable | 100 | find_miss | 1 / calls | 1 | 528,005 | 441,838 | 528,005 | 441,838 |
| hash-map | stable | 100 | fold_full | 100 / entries | 1 | 537,547 | 451,380 | 5,375.47 | 4,513.80 |
| hash-map | stable | 100 | for_each_full | 100 / entries | 1 | 530,301 | 444,134 | 5,303.01 | 4,441.34 |
| hash-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 532,519 | 446,377 | 16,641.22 | 13,949.28 |
| hash-map | stable | 100 | get_hit_single | 1 / calls | 1 | 190,986 | 104,819 | 190,986 | 104,819 |
| hash-map | stable | 100 | get_key_value_hit | 1 / calls | 1 | 191,995 | 105,828 | 191,995 | 105,828 |
| hash-map | stable | 100 | get_key_value_miss | 1 / calls | 1 | 189,589 | 103,422 | 189,589 | 103,422 |
| hash-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 477,119 | 390,977 | 14,909.97 | 12,218.03 |
| hash-map | stable | 100 | get_miss_single | 1 / calls | 1 | 189,260 | 103,093 | 189,260 | 103,093 |
| hash-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 353,338 | 267,224 | 353,338 | 267,224 |
| hash-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 1,171,594 | 1,085,138 | 36,612.31 | 33,910.56 |
| hash-map | stable | 100 | insert_new_single | 1 / calls | 1 | 383,136 | 296,655 | 383,136 | 296,655 |
| hash-map | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 371,821 | 285,707 | 371,821 | 285,707 |
| hash-map | stable | 100 | is_empty | 1 / calls | 1 | 177,795 | 92,130 | 177,795 | 92,130 |
| hash-map | stable | 100 | iter_full | 100 / entries | 1 | 530,068 | 443,901 | 5,300.68 | 4,439.01 |
| hash-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 324,170 | 237,748 | 10,130.31 | 7,429.62 |
| hash-map | stable | 100 | keys_full | 100 / entries | 1 | 480,488 | 394,321 | 4,804.88 | 3,943.21 |
| hash-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 479,590 | 393,423 | 4,795.90 | 3,934.23 |
| hash-map | stable | 100 | len | 1 / calls | 1 | 177,802 | 92,137 | 177,802 | 92,137 |
| hash-map | stable | 100 | new_empty | 1 / calls | 1 | 401,466 | 313,969 | 401,466 | 313,969 |
| hash-map | stable | 100 | populate | 100 / entry | 1 | 3,179,264 | 3,092,835 | 31,792.64 | 30,928.35 |
| hash-map | stable | 100 | put_existing_single | 1 / calls | 1 | 352,624 | 266,510 | 352,624 | 266,510 |
| hash-map | stable | 100 | put_new_single | 1 / calls | 1 | 382,422 | 295,941 | 382,422 | 295,941 |
| hash-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 359,120 | 273,006 | 359,120 | 273,006 |
| hash-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 187,384 | 101,270 | 187,384 | 101,270 |
| hash-map | stable | 100 | replace_hit_single | 1 / calls | 1 | 354,448 | 268,334 | 354,448 | 268,334 |
| hash-map | stable | 100 | replace_miss_single | 1 / calls | 1 | 187,551 | 101,437 | 187,551 | 101,437 |
| hash-map | stable | 100 | storage | 1 / calls | 1 | 176,418 | 90,753 | 176,418 | 90,753 |
| hash-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 353,809 | 267,695 | 353,809 | 267,695 |
| hash-map | stable | 100 | swap_new_single | 1 / calls | 1 | 383,127 | 296,646 | 383,127 | 296,646 |
| hash-map | stable | 100 | take_hit_single | 1 / calls | 1 | 359,561 | 273,447 | 359,561 | 273,447 |
| hash-map | stable | 100 | take_miss_single | 1 / calls | 1 | 187,340 | 101,226 | 187,340 | 101,226 |
| hash-map | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 1,010,564 | 924,222 | 31,580.12 | 28,881.94 |
| hash-map | stable | 100 | try_next_full | 100 / entries | 1 | 529,871 | 443,704 | 5,298.71 | 4,437.04 |
| hash-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 479,260 | 393,093 | 4,792.60 | 3,930.93 |
| hash-map | stable | 100 | upsert_existing_single | 1 / calls | 1 | 354,341 | 268,227 | 354,341 | 268,227 |
| hash-map | stable | 100 | upsert_new_single | 1 / calls | 1 | 383,644 | 297,163 | 383,644 | 297,163 |
| hash-map | stable | 100 | values_full | 100 / entries | 1 | 529,686 | 443,519 | 5,296.86 | 4,435.19 |
| hash-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 528,651 | 442,484 | 5,286.51 | 4,424.84 |
| hash-map | stable | 10,000 | all_false | 1 / calls | 1 | 369,833 | 283,679 | 369,833 | 283,679 |
| hash-map | stable | 10,000 | all_true | 1 / calls | 1 | 32,266,272 | 32,180,118 | 32,266,272 | 32,180,118 |
| hash-map | stable | 10,000 | any_false | 1 / calls | 1 | 32,276,224 | 32,190,070 | 32,276,224 | 32,190,070 |
| hash-map | stable | 10,000 | any_true | 1 / calls | 1 | 20,696,758 | 20,610,604 | 20,696,758 | 20,610,604 |
| hash-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 544,088,338 | 543,227,224 | 54,408.83 | 54,322.72 |
| hash-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 4,131,948 | 4,045,847 | 129,123.38 | 126,432.72 |
| hash-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 196,879 | 110,726 | 196,879 | 110,726 |
| hash-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 196,946 | 110,793 | 196,946 | 110,793 |
| hash-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 27,564,744 | 27,478,590 | 2,756.47 | 2,747.86 |
| hash-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 32,514,742 | 32,428,588 | 3,251.47 | 3,242.86 |
| hash-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 440,628 | 354,527 | 440,628 | 354,527 |
| hash-map | stable | 10,000 | edit_miss_single | 1 / calls | 1 | 195,010 | 108,909 | 195,010 | 108,909 |
| hash-map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,932,823 | 3,846,703 | 122,900.72 | 120,209.47 |
| hash-map | stable | 10,000 | find_hit | 1 / calls | 1 | 20,691,758 | 20,605,604 | 20,691,758 | 20,605,604 |
| hash-map | stable | 10,000 | find_miss | 1 / calls | 1 | 32,265,529 | 32,179,375 | 32,265,529 | 32,179,375 |
| hash-map | stable | 10,000 | fold_full | 10,000 / entries | 1 | 33,225,471 | 33,139,317 | 3,322.55 | 3,313.93 |
| hash-map | stable | 10,000 | for_each_full | 10,000 / entries | 1 | 32,495,525 | 32,409,371 | 3,249.55 | 3,240.94 |
| hash-map | stable | 10,000 | get_hit_batch32 | 32 / keys | 1 | 1,778,869 | 1,692,577 | 55,589.66 | 52,893.03 |
| hash-map | stable | 10,000 | get_hit_single | 1 / calls | 1 | 277,179 | 191,025 | 277,179 | 191,025 |
| hash-map | stable | 10,000 | get_key_value_hit | 1 / calls | 1 | 278,317 | 192,164 | 278,317 | 192,164 |
| hash-map | stable | 10,000 | get_key_value_miss | 1 / calls | 1 | 197,527 | 111,374 | 197,527 | 111,374 |
| hash-map | stable | 10,000 | get_miss_batch32 | 32 / keys | 1 | 970,137 | 883,845 | 30,316.78 | 27,620.16 |
| hash-map | stable | 10,000 | get_miss_single | 1 / calls | 1 | 196,737 | 110,583 | 196,737 | 110,583 |
| hash-map | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 439,529 | 353,428 | 439,529 | 353,428 |
| hash-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 3,479,931 | 3,393,692 | 108,747.84 | 106,052.88 |
| hash-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 710,452 | 624,351 | 710,452 | 624,351 |
| hash-map | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 710,263 | 624,162 | 710,263 | 624,162 |
| hash-map | stable | 10,000 | is_empty | 1 / calls | 1 | 177,915 | 92,250 | 177,915 | 92,250 |
| hash-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 32,554,692 | 32,468,538 | 3,255.47 | 3,246.85 |
| hash-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,437,067 | 1,350,635 | 44,908.34 | 42,207.34 |
| hash-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 27,565,012 | 27,478,858 | 2,756.50 | 2,747.89 |
| hash-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 27,515,066 | 27,428,912 | 2,751.51 | 2,742.89 |
| hash-map | stable | 10,000 | len | 1 / calls | 1 | 177,922 | 92,257 | 177,922 | 92,257 |
| hash-map | stable | 10,000 | new_empty | 1 / calls | 1 | 561,466 | 473,969 | 561,466 | 473,969 |
| hash-map | stable | 10,000 | populate | 10,000 / entry | 20 | 346,438,401 | 344,707,484 | 34,643.84 | 34,470.75 |
| hash-map | stable | 10,000 | put_existing_single | 1 / calls | 1 | 438,815 | 352,714 | 438,815 | 352,714 |
| hash-map | stable | 10,000 | put_new_single | 1 / calls | 1 | 709,738 | 623,637 | 709,738 | 623,637 |
| hash-map | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 688,849 | 602,748 | 688,849 | 602,748 |
| hash-map | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 194,859 | 108,758 | 194,859 | 108,758 |
| hash-map | stable | 10,000 | replace_hit_single | 1 / calls | 1 | 440,639 | 354,538 | 440,639 | 354,538 |
| hash-map | stable | 10,000 | replace_miss_single | 1 / calls | 1 | 195,026 | 108,925 | 195,026 | 108,925 |
| hash-map | stable | 10,000 | storage | 1 / calls | 1 | 176,418 | 90,753 | 176,418 | 90,753 |
| hash-map | stable | 10,000 | swap_existing_single | 1 / calls | 1 | 440,000 | 353,899 | 440,000 | 353,899 |
| hash-map | stable | 10,000 | swap_new_single | 1 / calls | 1 | 710,443 | 624,342 | 710,443 | 624,342 |
| hash-map | stable | 10,000 | take_hit_single | 1 / calls | 1 | 689,290 | 603,189 | 689,290 | 603,189 |
| hash-map | stable | 10,000 | take_miss_single | 1 / calls | 1 | 194,815 | 108,714 | 194,815 | 108,714 |
| hash-map | stable | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,932,435 | 3,846,321 | 122,888.59 | 120,197.53 |
| hash-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 32,534,695 | 32,448,541 | 3,253.47 | 3,244.85 |
| hash-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 27,514,736 | 27,428,582 | 2,751.47 | 2,742.86 |
| hash-map | stable | 10,000 | upsert_existing_single | 1 / calls | 1 | 440,532 | 354,431 | 440,532 | 354,431 |
| hash-map | stable | 10,000 | upsert_new_single | 1 / calls | 1 | 710,924 | 624,823 | 710,924 | 624,823 |
| hash-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 32,514,710 | 32,428,556 | 3,251.47 | 3,242.86 |
| hash-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 32,454,727 | 32,368,573 | 3,245.47 | 3,236.86 |
| hash-map | stable | 100,000 | all_false | 1 / calls | 1 | 369,687 | 283,533 | 369,687 | 283,533 |
| hash-map | stable | 100,000 | all_true | 1 / calls | 1 | 320,983,536 | 320,897,382 | 320,983,536 | 320,897,382 |
| hash-map | stable | 100,000 | any_false | 1 / calls | 1 | 321,083,488 | 320,997,334 | 321,083,488 | 320,997,334 |
| hash-map | stable | 100,000 | any_true | 1 / calls | 1 | 90,733,755 | 90,647,616 | 90,733,755 | 90,647,616 |
| hash-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 7,784,580,956 | 7,776,141,810 | 77,845.81 | 77,761.42 |
| hash-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 7,416,135 | 7,330,034 | 231,754.22 | 229,063.56 |
| hash-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 196,789 | 110,636 | 196,789 | 110,636 |
| hash-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 195,836 | 109,683 | 195,836 | 109,683 |
| hash-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 273,982,200 | 273,896,046 | 2,739.82 | 2,738.96 |
| hash-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 323,482,198 | 323,396,044 | 3,234.82 | 3,233.96 |
| hash-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 440,540 | 354,439 | 440,540 | 354,439 |
| hash-map | stable | 100,000 | edit_miss_single | 1 / calls | 1 | 194,129 | 108,028 | 194,129 | 108,028 |
| hash-map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 7,128,169 | 7,041,558 | 222,755.28 | 220,048.69 |
| hash-map | stable | 100,000 | find_hit | 1 / calls | 1 | 90,709,808 | 90,623,669 | 90,709,808 | 90,623,669 |
| hash-map | stable | 100,000 | find_miss | 1 / calls | 1 | 320,982,793 | 320,896,639 | 320,982,793 | 320,896,639 |
| hash-map | stable | 100,000 | fold_full | 100,000 / entries | 1 | 330,582,735 | 330,496,581 | 3,305.83 | 3,304.97 |
| hash-map | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 323,282,789 | 323,196,635 | 3,232.83 | 3,231.97 |
| hash-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 3,526,496 | 3,440,204 | 110,203 | 107,506.38 |
| hash-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 277,089 | 190,935 | 277,089 | 190,935 |
| hash-map | stable | 100,000 | get_key_value_hit | 1 / calls | 1 | 278,227 | 192,074 | 278,227 | 192,074 |
| hash-map | stable | 100,000 | get_key_value_miss | 1 / calls | 1 | 196,417 | 110,264 | 196,417 | 110,264 |
| hash-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 1,539,957 | 1,453,665 | 48,123.66 | 45,427.03 |
| hash-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 195,854 | 109,700 | 195,854 | 109,700 |
| hash-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 439,441 | 353,340 | 439,441 | 353,340 |
| hash-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,881,687 | 7,795,200 | 246,302.72 | 243,600 |
| hash-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 867,804 | 781,703 | 867,804 | 781,703 |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,931,324 | 1,844,742 | 1,931,324 | 1,844,742 |
| hash-map | stable | 100,000 | is_empty | 1 / calls | 1 | 177,915 | 92,250 | 177,915 | 92,250 |
| hash-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 323,881,956 | 323,795,802 | 3,238.82 | 3,237.96 |
| hash-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,804,232 | 2,717,811 | 87,632.25 | 84,931.59 |
| hash-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 273,982,276 | 273,896,122 | 2,739.82 | 2,738.96 |
| hash-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 273,482,522 | 273,396,368 | 2,734.83 | 2,733.96 |
| hash-map | stable | 100,000 | len | 1 / calls | 1 | 177,922 | 92,257 | 177,922 | 92,257 |
| hash-map | stable | 100,000 | new_empty | 1 / calls | 1 | 561,466 | 473,969 | 561,466 | 473,969 |
| hash-map | stable | 100,000 | populate | 100,000 / entry | 196 | 5,746,046,016 | 5,729,080,643 | 57,460.46 | 57,290.81 |
| hash-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 438,727 | 352,626 | 438,727 | 352,626 |
| hash-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 867,090 | 780,989 | 867,090 | 780,989 |
| hash-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 687,548 | 601,447 | 687,548 | 601,447 |
| hash-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 193,978 | 107,877 | 193,978 | 107,877 |
| hash-map | stable | 100,000 | replace_hit_single | 1 / calls | 1 | 440,551 | 354,450 | 440,551 | 354,450 |
| hash-map | stable | 100,000 | replace_miss_single | 1 / calls | 1 | 194,145 | 108,044 | 194,145 | 108,044 |
| hash-map | stable | 100,000 | storage | 1 / calls | 1 | 176,418 | 90,753 | 176,418 | 90,753 |
| hash-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 439,912 | 353,811 | 439,912 | 353,811 |
| hash-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 867,795 | 781,694 | 867,795 | 781,694 |
| hash-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 687,989 | 601,888 | 687,989 | 601,888 |
| hash-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 193,934 | 107,833 | 193,934 | 107,833 |
| hash-map | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 7,137,493 | 7,050,888 | 223,046.66 | 220,340.25 |
| hash-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 323,681,959 | 323,595,805 | 3,236.82 | 3,235.96 |
| hash-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 273,482,192 | 273,396,038 | 2,734.82 | 2,733.96 |
| hash-map | stable | 100,000 | upsert_existing_single | 1 / calls | 1 | 440,444 | 354,343 | 440,444 | 354,343 |
| hash-map | stable | 100,000 | upsert_new_single | 1 / calls | 1 | 868,294 | 782,193 | 868,294 | 782,193 |
| hash-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 323,481,974 | 323,395,820 | 3,234.82 | 3,233.96 |
| hash-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 322,882,183 | 322,796,029 | 3,228.82 | 3,227.96 |
| hash-set | retained | 100 | all_false | 1 / calls | 1 | 111,232 | 25,405 | 111,232 | 25,405 |
| hash-set | retained | 100 | all_true | 1 / calls | 1 | 403,000 | 317,173 | 403,000 | 317,173 |
| hash-set | retained | 100 | any_false | 1 / calls | 1 | 403,042 | 317,215 | 403,042 | 317,215 |
| hash-set | retained | 100 | any_true | 1 / calls | 1 | 120,774 | 34,947 | 120,774 | 34,947 |
| hash-set | retained | 100 | clear_all_bounded | 100 / entries | 1 | 3,393,930 | 3,308,156 | 33,939.30 | 33,081.56 |
| hash-set | retained | 100 | clear_step32 | 32 / entries | 1 | 1,353,376 | 1,267,602 | 42,293 | 39,612.56 |
| hash-set | retained | 100 | contains_hit_batch32 | 32 / keys | 1 | 390,329 | 304,533 | 12,197.78 | 9,516.66 |
| hash-set | retained | 100 | contains_hit_single | 1 / calls | 1 | 104,792 | 18,965 | 104,792 | 18,965 |
| hash-set | retained | 100 | contains_miss_batch32 | 32 / keys | 1 | 366,782 | 280,986 | 11,461.94 | 8,780.81 |
| hash-set | retained | 100 | contains_miss_single | 1 / calls | 1 | 103,925 | 18,098 | 103,925 | 18,098 |
| hash-set | retained | 100 | extend_mixed32 | 32 / entries | 1 | 822,721 | 736,708 | 25,710.03 | 23,022.12 |
| hash-set | retained | 100 | find_hit | 1 / calls | 1 | 120,779 | 34,952 | 120,779 | 34,952 |
| hash-set | retained | 100 | find_miss | 1 / calls | 1 | 403,050 | 317,223 | 403,050 | 317,223 |
| hash-set | retained | 100 | fold_full | 100 / entries | 1 | 402,311 | 316,484 | 4,023.11 | 3,164.84 |
| hash-set | retained | 100 | for_each_full | 100 / entries | 1 | 403,194 | 317,367 | 4,031.94 | 3,173.67 |
| hash-set | retained | 100 | get_hit_single | 1 / calls | 1 | 105,181 | 19,354 | 105,181 | 19,354 |
| hash-set | retained | 100 | get_miss_single | 1 / calls | 1 | 103,939 | 18,112 | 103,939 | 18,112 |
| hash-set | retained | 100 | insert_existing_single | 1 / calls | 1 | 102,935 | 17,161 | 102,935 | 17,161 |
| hash-set | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,071,766 | 985,639 | 33,492.69 | 30,801.22 |
| hash-set | retained | 100 | insert_new_single | 1 / calls | 1 | 220,374 | 134,274 | 220,374 | 134,274 |
| hash-set | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 207,379 | 121,605 | 207,379 | 121,605 |
| hash-set | retained | 100 | is_empty | 1 / calls | 1 | 96,854 | 11,411 | 96,854 | 11,411 |
| hash-set | retained | 100 | iter_full | 100 / entries | 1 | 403,123 | 317,296 | 4,031.23 | 3,172.96 |
| hash-set | retained | 100 | iter_prefix32 | 32 / entries | 1 | 263,439 | 177,633 | 8,232.47 | 5,551.03 |
| hash-set | retained | 100 | len | 1 / calls | 1 | 96,863 | 11,420 | 96,863 | 11,420 |
| hash-set | retained | 100 | new_empty | 1 / calls | 1 | 246,113 | 158,838 | 246,113 | 158,838 |
| hash-set | retained | 100 | populate | 100 / entry | 1 | 2,997,800 | 2,911,703 | 29,978 | 29,117.03 |
| hash-set | retained | 100 | remove_hit_single | 1 / calls | 1 | 193,873 | 108,099 | 193,873 | 108,099 |
| hash-set | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,045 | 16,271 | 102,045 | 16,271 |
| hash-set | retained | 100 | storage | 1 / calls | 1 | 95,495 | 10,052 | 95,495 | 10,052 |
| hash-set | retained | 100 | take_hit_single | 1 / calls | 1 | 200,575 | 114,801 | 200,575 | 114,801 |
| hash-set | retained | 100 | take_miss_single | 1 / calls | 1 | 101,916 | 16,142 | 101,916 | 16,142 |
| hash-set | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 822,651 | 736,638 | 25,707.84 | 23,019.94 |
| hash-set | retained | 100 | try_next_full | 100 / entries | 1 | 402,133 | 316,306 | 4,021.33 | 3,163.06 |
| hash-set | retained | 10,000 | all_false | 1 / calls | 1 | 439,674 | 353,847 | 439,674 | 353,847 |
| hash-set | retained | 10,000 | all_true | 1 / calls | 1 | 20,194,874 | 20,109,047 | 20,194,874 | 20,109,047 |
| hash-set | retained | 10,000 | any_false | 1 / calls | 1 | 20,204,816 | 20,118,989 | 20,204,816 | 20,118,989 |
| hash-set | retained | 10,000 | any_true | 1 / calls | 1 | 13,180,178 | 13,094,351 | 13,180,178 | 13,094,351 |
| hash-set | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 415,545,605 | 414,687,876 | 41,554.56 | 41,468.79 |
| hash-set | retained | 10,000 | clear_step32 | 32 / entries | 1 | 3,659,867 | 3,574,093 | 114,370.84 | 111,690.41 |
| hash-set | retained | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 1,960,882 | 1,875,200 | 61,277.56 | 58,600 |
| hash-set | retained | 10,000 | contains_hit_single | 1 / calls | 1 | 348,378 | 262,551 | 348,378 | 262,551 |
| hash-set | retained | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 1,546,352 | 1,460,670 | 48,323.50 | 45,645.94 |
| hash-set | retained | 10,000 | contains_miss_single | 1 / calls | 1 | 268,699 | 182,872 | 268,699 | 182,872 |
| hash-set | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,380,040 | 3,294,266 | 105,626.25 | 102,945.81 |
| hash-set | retained | 10,000 | find_hit | 1 / calls | 1 | 13,180,183 | 13,094,356 | 13,180,183 | 13,094,356 |
| hash-set | retained | 10,000 | find_miss | 1 / calls | 1 | 20,204,824 | 20,118,997 | 20,204,824 | 20,118,997 |
| hash-set | retained | 10,000 | fold_full | 10,000 / entries | 1 | 20,194,065 | 20,108,238 | 2,019.41 | 2,010.82 |
| hash-set | retained | 10,000 | for_each_full | 10,000 / entries | 1 | 20,274,148 | 20,188,321 | 2,027.41 | 2,018.83 |
| hash-set | retained | 10,000 | get_hit_single | 1 / calls | 1 | 348,767 | 262,940 | 348,767 | 262,940 |
| hash-set | retained | 10,000 | get_miss_single | 1 / calls | 1 | 268,713 | 182,886 | 268,713 | 182,886 |
| hash-set | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 346,519 | 260,745 | 346,519 | 260,745 |
| hash-set | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 3,281,567 | 3,195,938 | 102,548.97 | 99,873.06 |
| hash-set | retained | 10,000 | insert_new_single | 1 / calls | 1 | 625,397 | 539,623 | 625,397 | 539,623 |
| hash-set | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 625,185 | 539,411 | 625,185 | 539,411 |
| hash-set | retained | 10,000 | is_empty | 1 / calls | 1 | 96,974 | 11,531 | 96,974 | 11,531 |
| hash-set | retained | 10,000 | iter_full | 10,000 / entries | 1 | 20,343,377 | 20,257,550 | 2,034.34 | 2,025.76 |
| hash-set | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,294,473 | 1,208,646 | 40,452.28 | 37,770.19 |
| hash-set | retained | 10,000 | len | 1 / calls | 1 | 96,983 | 11,540 | 96,983 | 11,540 |
| hash-set | retained | 10,000 | new_empty | 1 / calls | 1 | 242,301 | 155,026 | 242,301 | 155,026 |
| hash-set | retained | 10,000 | populate | 10,000 / entry | 20 | 309,109,026 | 307,385,921 | 30,910.90 | 30,738.59 |
| hash-set | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 601,319 | 515,545 | 601,319 | 515,545 |
| hash-set | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 266,817 | 181,043 | 266,817 | 181,043 |
| hash-set | retained | 10,000 | storage | 1 / calls | 1 | 95,495 | 10,052 | 95,495 | 10,052 |
| hash-set | retained | 10,000 | take_hit_single | 1 / calls | 1 | 611,605 | 525,831 | 611,605 | 525,831 |
| hash-set | retained | 10,000 | take_miss_single | 1 / calls | 1 | 266,688 | 180,914 | 266,688 | 180,914 |
| hash-set | retained | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,389,377 | 3,303,603 | 105,918.03 | 103,237.59 |
| hash-set | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 20,243,387 | 20,157,560 | 2,024.34 | 2,015.76 |
| hash-set | retained | 100,000 | all_false | 1 / calls | 1 | 521,812 | 435,985 | 521,812 | 435,985 |
| hash-set | retained | 100,000 | all_true | 1 / calls | 1 | 202,296,091 | 202,210,264 | 202,296,091 | 202,210,264 |
| hash-set | retained | 100,000 | any_false | 1 / calls | 1 | 202,396,033 | 202,310,206 | 202,396,033 | 202,310,206 |
| hash-set | retained | 100,000 | any_true | 1 / calls | 1 | 60,826,034 | 60,740,207 | 60,826,034 | 60,740,207 |
| hash-set | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 6,719,823,128 | 6,711,417,287 | 67,198.23 | 67,114.17 |
| hash-set | retained | 100,000 | clear_step32 | 32 / entries | 1 | 7,213,627 | 7,127,853 | 225,425.84 | 222,745.41 |
| hash-set | retained | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 4,780,461 | 4,694,779 | 149,389.41 | 146,711.84 |
| hash-set | retained | 100,000 | contains_hit_single | 1 / calls | 1 | 429,592 | 343,765 | 429,592 | 343,765 |
| hash-set | retained | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 3,325,685 | 3,240,003 | 103,927.66 | 101,250.09 |
| hash-set | retained | 100,000 | contains_miss_single | 1 / calls | 1 | 348,620 | 262,793 | 348,620 | 262,793 |
| hash-set | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 6,825,792 | 6,739,662 | 213,306 | 210,614.44 |
| hash-set | retained | 100,000 | find_hit | 1 / calls | 1 | 60,826,039 | 60,740,212 | 60,826,039 | 60,740,212 |
| hash-set | retained | 100,000 | find_miss | 1 / calls | 1 | 202,396,041 | 202,310,214 | 202,396,041 | 202,310,214 |
| hash-set | retained | 100,000 | fold_full | 100,000 / entries | 1 | 202,295,282 | 202,209,455 | 2,022.95 | 2,022.09 |
| hash-set | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 203,095,365 | 203,009,538 | 2,030.95 | 2,030.10 |
| hash-set | retained | 100,000 | get_hit_single | 1 / calls | 1 | 429,981 | 344,154 | 429,981 | 344,154 |
| hash-set | retained | 100,000 | get_miss_single | 1 / calls | 1 | 348,634 | 262,807 | 348,634 | 262,807 |
| hash-set | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 427,735 | 341,961 | 427,735 | 341,961 |
| hash-set | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,341,342 | 7,255,346 | 229,416.94 | 226,729.56 |
| hash-set | retained | 100,000 | insert_new_single | 1 / calls | 1 | 702,726 | 616,952 | 702,726 | 616,952 |
| hash-set | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,770,856 | 1,684,624 | 1,770,856 | 1,684,624 |
| hash-set | retained | 100,000 | is_empty | 1 / calls | 1 | 96,974 | 11,531 | 96,974 | 11,531 |
| hash-set | retained | 100,000 | iter_full | 100,000 / entries | 1 | 203,794,594 | 203,708,767 | 2,037.95 | 2,037.09 |
| hash-set | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,982,291 | 2,896,609 | 93,196.59 | 90,519.03 |
| hash-set | retained | 100,000 | len | 1 / calls | 1 | 96,983 | 11,540 | 96,983 | 11,540 |
| hash-set | retained | 100,000 | new_empty | 1 / calls | 1 | 242,301 | 155,026 | 242,301 | 155,026 |
| hash-set | retained | 100,000 | populate | 100,000 / entry | 196 | 5,326,965,405 | 5,310,075,815 | 53,269.65 | 53,100.76 |
| hash-set | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 681,322 | 595,548 | 681,322 | 595,548 |
| hash-set | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 346,740 | 260,966 | 346,740 | 260,966 |
| hash-set | retained | 100,000 | storage | 1 / calls | 1 | 95,495 | 10,052 | 95,495 | 10,052 |
| hash-set | retained | 100,000 | take_hit_single | 1 / calls | 1 | 692,824 | 607,050 | 692,824 | 607,050 |
| hash-set | retained | 100,000 | take_miss_single | 1 / calls | 1 | 346,611 | 260,837 | 346,611 | 260,837 |
| hash-set | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 6,832,905 | 6,746,805 | 213,528.28 | 210,837.66 |
| hash-set | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 202,794,604 | 202,708,777 | 2,027.95 | 2,027.09 |
| hash-set | stable | 100 | all_false | 1 / calls | 1 | 196,999 | 110,832 | 196,999 | 110,832 |
| hash-set | stable | 100 | all_true | 1 / calls | 1 | 455,928 | 369,761 | 455,928 | 369,761 |
| hash-set | stable | 100 | any_false | 1 / calls | 1 | 455,970 | 369,803 | 455,970 | 369,803 |
| hash-set | stable | 100 | any_true | 1 / calls | 1 | 208,591 | 122,424 | 208,591 | 122,424 |
| hash-set | stable | 100 | clear_all_bounded | 100 / entries | 1 | 4,125,486 | 4,039,372 | 41,254.86 | 40,393.72 |
| hash-set | stable | 100 | clear_step32 | 32 / entries | 1 | 1,589,250 | 1,503,136 | 49,664.06 | 46,973 |
| hash-set | stable | 100 | contains_hit_batch32 | 32 / keys | 1 | 511,706 | 425,564 | 15,990.81 | 13,298.88 |
| hash-set | stable | 100 | contains_hit_single | 1 / calls | 1 | 190,373 | 104,206 | 190,373 | 104,206 |
| hash-set | stable | 100 | contains_miss_batch32 | 32 / keys | 1 | 477,362 | 391,220 | 14,917.56 | 12,225.62 |
| hash-set | stable | 100 | contains_miss_single | 1 / calls | 1 | 189,274 | 103,107 | 189,274 | 103,107 |
| hash-set | stable | 100 | extend_mixed32 | 32 / entries | 1 | 922,503 | 836,161 | 28,828.22 | 26,130.03 |
| hash-set | stable | 100 | find_hit | 1 / calls | 1 | 208,596 | 122,429 | 208,596 | 122,429 |
| hash-set | stable | 100 | find_miss | 1 / calls | 1 | 455,978 | 369,811 | 455,978 | 369,811 |
| hash-set | stable | 100 | fold_full | 100 / entries | 1 | 455,239 | 369,072 | 4,552.39 | 3,690.72 |
| hash-set | stable | 100 | for_each_full | 100 / entries | 1 | 456,122 | 369,955 | 4,561.22 | 3,699.55 |
| hash-set | stable | 100 | get_hit_single | 1 / calls | 1 | 190,860 | 104,693 | 190,860 | 104,693 |
| hash-set | stable | 100 | get_miss_single | 1 / calls | 1 | 189,288 | 103,121 | 189,288 | 103,121 |
| hash-set | stable | 100 | insert_existing_single | 1 / calls | 1 | 188,484 | 102,370 | 188,484 | 102,370 |
| hash-set | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 1,150,616 | 1,064,160 | 35,956.75 | 33,255 |
| hash-set | stable | 100 | insert_new_single | 1 / calls | 1 | 382,499 | 296,018 | 382,499 | 296,018 |
| hash-set | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 371,182 | 285,068 | 371,182 | 285,068 |
| hash-set | stable | 100 | is_empty | 1 / calls | 1 | 177,797 | 92,132 | 177,797 | 92,132 |
| hash-set | stable | 100 | iter_full | 100 / entries | 1 | 456,051 | 369,884 | 4,560.51 | 3,698.84 |
| hash-set | stable | 100 | iter_prefix32 | 32 / entries | 1 | 281,450 | 195,283 | 8,795.31 | 6,102.59 |
| hash-set | stable | 100 | len | 1 / calls | 1 | 177,806 | 92,141 | 177,806 | 92,141 |
| hash-set | stable | 100 | new_empty | 1 / calls | 1 | 401,490 | 313,993 | 401,490 | 313,993 |
| hash-set | stable | 100 | populate | 100 / entry | 1 | 3,066,380 | 2,980,054 | 30,663.80 | 29,800.54 |
| hash-set | stable | 100 | remove_hit_single | 1 / calls | 1 | 358,843 | 272,729 | 358,843 | 272,729 |
| hash-set | stable | 100 | remove_miss_single | 1 / calls | 1 | 187,362 | 101,248 | 187,362 | 101,248 |
| hash-set | stable | 100 | storage | 1 / calls | 1 | 176,438 | 90,773 | 176,438 | 90,773 |
| hash-set | stable | 100 | take_hit_single | 1 / calls | 1 | 369,339 | 283,225 | 369,339 | 283,225 |
| hash-set | stable | 100 | take_miss_single | 1 / calls | 1 | 187,233 | 101,119 | 187,233 | 101,119 |
| hash-set | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 922,422 | 836,080 | 28,825.69 | 26,127.50 |
| hash-set | stable | 100 | try_next_full | 100 / entries | 1 | 455,061 | 368,894 | 4,550.61 | 3,688.94 |
| hash-set | stable | 10,000 | all_false | 1 / calls | 1 | 367,665 | 281,511 | 367,665 | 281,511 |
| hash-set | stable | 10,000 | all_true | 1 / calls | 1 | 25,013,832 | 24,927,678 | 25,013,832 | 24,927,678 |
| hash-set | stable | 10,000 | any_false | 1 / calls | 1 | 25,023,774 | 24,937,620 | 25,023,774 | 24,937,620 |
| hash-set | stable | 10,000 | any_true | 1 / calls | 1 | 16,198,816 | 16,112,662 | 16,198,816 | 16,112,662 |
| hash-set | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 540,038,800 | 539,177,686 | 54,003.88 | 53,917.77 |
| hash-set | stable | 10,000 | clear_step32 | 32 / entries | 1 | 4,119,034 | 4,032,933 | 128,719.81 | 126,029.16 |
| hash-set | stable | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 1,038,056 | 951,764 | 32,439.25 | 29,742.62 |
| hash-set | stable | 10,000 | contains_hit_single | 1 / calls | 1 | 196,566 | 110,412 | 196,566 | 110,412 |
| hash-set | stable | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 970,380 | 884,088 | 30,324.38 | 27,627.75 |
| hash-set | stable | 10,000 | contains_miss_single | 1 / calls | 1 | 196,751 | 110,597 | 196,751 | 110,597 |
| hash-set | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,043,811 | 2,957,691 | 95,119.09 | 92,427.84 |
| hash-set | stable | 10,000 | find_hit | 1 / calls | 1 | 16,198,821 | 16,112,667 | 16,198,821 | 16,112,667 |
| hash-set | stable | 10,000 | find_miss | 1 / calls | 1 | 25,023,782 | 24,937,628 | 25,023,782 | 24,937,628 |
| hash-set | stable | 10,000 | fold_full | 10,000 / entries | 1 | 25,013,023 | 24,926,869 | 2,501.30 | 2,492.69 |
| hash-set | stable | 10,000 | for_each_full | 10,000 / entries | 1 | 25,093,106 | 25,006,952 | 2,509.31 | 2,500.70 |
| hash-set | stable | 10,000 | get_hit_single | 1 / calls | 1 | 197,053 | 110,899 | 197,053 | 110,899 |
| hash-set | stable | 10,000 | get_miss_single | 1 / calls | 1 | 196,765 | 110,611 | 196,765 | 110,611 |
| hash-set | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 194,675 | 108,574 | 194,675 | 108,574 |
| hash-set | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 3,457,982 | 3,371,743 | 108,061.94 | 105,366.97 |
| hash-set | stable | 10,000 | insert_new_single | 1 / calls | 1 | 709,779 | 623,678 | 709,779 | 623,678 |
| hash-set | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 709,591 | 623,490 | 709,591 | 623,490 |
| hash-set | stable | 10,000 | is_empty | 1 / calls | 1 | 177,917 | 92,252 | 177,917 | 92,252 |
| hash-set | stable | 10,000 | iter_full | 10,000 / entries | 1 | 25,162,335 | 25,076,181 | 2,516.23 | 2,507.62 |
| hash-set | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,393,881 | 1,307,828 | 43,558.78 | 40,869.62 |
| hash-set | stable | 10,000 | len | 1 / calls | 1 | 177,926 | 92,261 | 177,926 | 92,261 |
| hash-set | stable | 10,000 | new_empty | 1 / calls | 1 | 561,490 | 473,993 | 561,490 | 473,993 |
| hash-set | stable | 10,000 | populate | 10,000 / entry | 20 | 342,190,563 | 340,461,083 | 34,219.06 | 34,046.11 |
| hash-set | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 688,572 | 602,471 | 688,572 | 602,471 |
| hash-set | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 194,837 | 108,736 | 194,837 | 108,736 |
| hash-set | stable | 10,000 | storage | 1 / calls | 1 | 176,438 | 90,773 | 176,438 | 90,773 |
| hash-set | stable | 10,000 | take_hit_single | 1 / calls | 1 | 785,263 | 699,162 | 785,263 | 699,162 |
| hash-set | stable | 10,000 | take_miss_single | 1 / calls | 1 | 194,708 | 108,607 | 194,708 | 108,607 |
| hash-set | stable | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,043,513 | 2,957,399 | 95,109.78 | 92,418.72 |
| hash-set | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 25,062,345 | 24,976,191 | 2,506.23 | 2,497.62 |
| hash-set | stable | 100,000 | all_false | 1 / calls | 1 | 368,254 | 282,100 | 368,254 | 282,100 |
| hash-set | stable | 100,000 | all_true | 1 / calls | 1 | 248,445,256 | 248,359,102 | 248,445,256 | 248,359,102 |
| hash-set | stable | 100,000 | any_false | 1 / calls | 1 | 248,545,198 | 248,459,044 | 248,545,198 | 248,459,044 |
| hash-set | stable | 100,000 | any_true | 1 / calls | 1 | 72,491,078 | 72,404,939 | 72,491,078 | 72,404,939 |
| hash-set | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 7,744,085,466 | 7,735,646,320 | 77,440.85 | 77,356.46 |
| hash-set | stable | 100,000 | clear_step32 | 32 / entries | 1 | 7,403,221 | 7,317,120 | 231,350.66 | 228,660 |
| hash-set | stable | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 1,505,683 | 1,419,391 | 47,052.59 | 44,355.97 |
| hash-set | stable | 100,000 | contains_hit_single | 1 / calls | 1 | 196,476 | 110,322 | 196,476 | 110,322 |
| hash-set | stable | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 1,540,200 | 1,453,908 | 48,131.25 | 45,434.62 |
| hash-set | stable | 100,000 | contains_miss_single | 1 / calls | 1 | 195,868 | 109,714 | 195,868 | 109,714 |
| hash-set | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 5,439,390 | 5,352,779 | 169,980.94 | 167,274.34 |
| hash-set | stable | 100,000 | find_hit | 1 / calls | 1 | 72,491,083 | 72,404,944 | 72,491,083 | 72,404,944 |
| hash-set | stable | 100,000 | find_miss | 1 / calls | 1 | 248,545,206 | 248,459,052 | 248,545,206 | 248,459,052 |
| hash-set | stable | 100,000 | fold_full | 100,000 / entries | 1 | 248,444,447 | 248,358,293 | 2,484.44 | 2,483.58 |
| hash-set | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 249,244,530 | 249,158,376 | 2,492.45 | 2,491.58 |
| hash-set | stable | 100,000 | get_hit_single | 1 / calls | 1 | 196,963 | 110,809 | 196,963 | 110,809 |
| hash-set | stable | 100,000 | get_miss_single | 1 / calls | 1 | 195,882 | 109,728 | 195,882 | 109,728 |
| hash-set | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 194,587 | 108,486 | 194,587 | 108,486 |
| hash-set | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,860,163 | 7,773,676 | 245,630.09 | 242,927.38 |
| hash-set | stable | 100,000 | insert_new_single | 1 / calls | 1 | 867,149 | 781,048 | 867,149 | 781,048 |
| hash-set | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,930,675 | 1,844,093 | 1,930,675 | 1,844,093 |
| hash-set | stable | 100,000 | is_empty | 1 / calls | 1 | 177,917 | 92,252 | 177,917 | 92,252 |
| hash-set | stable | 100,000 | iter_full | 100,000 / entries | 1 | 249,943,759 | 249,857,605 | 2,499.44 | 2,498.58 |
| hash-set | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,762,203 | 2,676,025 | 86,318.84 | 83,625.78 |
| hash-set | stable | 100,000 | len | 1 / calls | 1 | 177,926 | 92,261 | 177,926 | 92,261 |
| hash-set | stable | 100,000 | new_empty | 1 / calls | 1 | 561,490 | 473,993 | 561,490 | 473,993 |
| hash-set | stable | 100,000 | populate | 100,000 / entry | 196 | 5,691,968,742 | 5,675,019,258 | 56,919.69 | 56,750.19 |
| hash-set | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 687,271 | 601,170 | 687,271 | 601,170 |
| hash-set | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 193,956 | 107,855 | 193,956 | 107,855 |
| hash-set | stable | 100,000 | storage | 1 / calls | 1 | 176,438 | 90,773 | 176,438 | 90,773 |
| hash-set | stable | 100,000 | take_hit_single | 1 / calls | 1 | 863,874 | 777,773 | 863,874 | 777,773 |
| hash-set | stable | 100,000 | take_miss_single | 1 / calls | 1 | 193,827 | 107,726 | 193,827 | 107,726 |
| hash-set | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 5,449,708 | 5,363,103 | 170,303.38 | 167,596.97 |
| hash-set | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 248,943,769 | 248,857,615 | 2,489.44 | 2,488.58 |

## Committed memory

Median before → after (net change) for each case. Full counters, all IC capacities and the median of each trial's maximum observed committed snapshot are in the memory CSVs. Missing counters remain unavailable.

| Collection | Placement | Size | Case | Wasm capacity bytes | Stable capacity bytes | Allocated block bytes |
|---|---|---:|---|---:|---:|---:|
| hash-map | retained | 100 | all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | any_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | any_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 36,608 (-6,144) |
| hash-map | retained | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 46,848 (4,096) |
| hash-map | retained | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 43,264 (512) |
| hash-map | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,200 → 42,752 (23,552) |
| hash-map | retained | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-map | retained | 10,000 | all_false | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | all_true | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | any_false | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | any_true | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | clear_all_bounded | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 49,664 (-1,210,368) |
| hash-map | retained | 10,000 | clear_step32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | contains_key_hit | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | contains_key_miss | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | cursor_keys_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | cursor_values_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | edit_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | edit_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | extend_mixed32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | find_hit | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | find_miss | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | fold_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | for_each_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | get_hit_batch32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | get_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | get_key_value_hit | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | get_key_value_miss | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | get_miss_batch32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | get_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | insert_existing_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | insert_new_batch32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | insert_new_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | insert_partition_boundary_probe | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | is_empty | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | iter_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | iter_prefix32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | keys_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | keys_try_next_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | len | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | new_empty | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,544 (512) |
| hash-map | retained | 10,000 | populate | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 19,200 → 1,260,032 (1,240,832) |
| hash-map | retained | 10,000 | put_existing_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | put_new_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | remove_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | remove_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | replace_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | replace_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | storage | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | swap_existing_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | swap_new_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | take_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | take_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | try_extend_mixed32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | try_next_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | try_next_key_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | upsert_existing_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | upsert_new_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | values_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 10,000 | values_try_next_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | retained | 100,000 | all_false | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | all_true | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | any_false | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | any_true | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | clear_all_bounded | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 49,664 (-10,647,552) |
| hash-map | retained | 100,000 | clear_step32 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | contains_key_hit | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | contains_key_miss | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | cursor_keys_full | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | cursor_values_full | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | edit_hit_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | edit_miss_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | extend_mixed32 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,701,312 (4,096) |
| hash-map | retained | 100,000 | find_hit | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | find_miss | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | fold_full | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | for_each_full | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | get_hit_batch32 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | get_hit_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | get_key_value_hit | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | get_key_value_miss | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | get_miss_batch32 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | get_miss_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | insert_existing_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | insert_new_batch32 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,705,408 (8,192) |
| hash-map | retained | 100,000 | insert_new_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,693,120 (-4,096) |
| hash-map | retained | 100,000 | is_empty | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | iter_full | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | iter_prefix32 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | keys_full | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | keys_try_next_full | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | len | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | new_empty | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,728 (512) |
| hash-map | retained | 100,000 | populate | 18,153,472 → 28,639,232 (10,485,760) | 65,536 → 65,536 (0) | 19,200 → 10,697,216 (10,678,016) |
| hash-map | retained | 100,000 | put_existing_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | put_new_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | remove_hit_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | remove_miss_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | replace_hit_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | replace_miss_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | storage | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | swap_existing_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | swap_new_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | take_hit_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | take_miss_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | try_extend_mixed32 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,701,312 (4,096) |
| hash-map | retained | 100,000 | try_next_full | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | try_next_key_full | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | upsert_existing_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | upsert_new_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | values_full | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | retained | 100,000 | values_try_next_full | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100 | all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | any_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | any_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 36,608 (-6,144) |
| hash-map | stable | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 46,848 (4,096) |
| hash-map | stable | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 43,264 (512) |
| hash-map | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 42,752 (23,552) |
| hash-map | stable | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-map | stable | 10,000 | all_false | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | all_true | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | any_false | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | any_true | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 49,664 (-1,210,368) |
| hash-map | stable | 10,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | find_hit | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | find_miss | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | fold_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | keys_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | new_empty | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,544 (512) |
| hash-map | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 19,200 → 1,260,032 (1,240,832) |
| hash-map | stable | 10,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | storage | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | values_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 10,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-map | stable | 100,000 | all_false | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | all_true | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | any_false | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | any_true | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 49,664 (-10,647,552) |
| hash-map | stable | 100,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,701,312 (4,096) |
| hash-map | stable | 100,000 | find_hit | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | find_miss | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | fold_full | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,705,408 (8,192) |
| hash-map | stable | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,693,120 (-4,096) |
| hash-map | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | keys_full | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | new_empty | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,728 (512) |
| hash-map | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 11,862,016 (10,485,760) | 19,200 → 10,697,216 (10,678,016) |
| hash-map | stable | 100,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | storage | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,701,312 (4,096) |
| hash-map | stable | 100,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | values_full | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-map | stable | 100,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | retained | 100 | all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | any_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | any_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 36,608 (-6,144) |
| hash-set | retained | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 46,848 (4,096) |
| hash-set | retained | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 43,264 (512) |
| hash-set | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,200 → 42,752 (23,552) |
| hash-set | retained | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 42,752 → 42,752 (0) |
| hash-set | retained | 10,000 | all_false | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | all_true | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | any_false | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | any_true | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | clear_all_bounded | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 49,664 (-1,210,368) |
| hash-set | retained | 10,000 | clear_step32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | contains_hit_batch32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | contains_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | contains_miss_batch32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | contains_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | extend_mixed32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | find_hit | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | find_miss | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | fold_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | for_each_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | get_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | get_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | insert_existing_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | insert_new_batch32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | insert_new_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | insert_partition_boundary_probe | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | is_empty | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | iter_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | iter_prefix32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | len | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | new_empty | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,544 (512) |
| hash-set | retained | 10,000 | populate | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 19,200 → 1,260,032 (1,240,832) |
| hash-set | retained | 10,000 | remove_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | remove_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | storage | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | take_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | take_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | try_extend_mixed32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 10,000 | try_next_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | retained | 100,000 | all_false | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | retained | 100,000 | all_true | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | retained | 100,000 | any_false | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | retained | 100,000 | any_true | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | retained | 100,000 | clear_all_bounded | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 49,664 (-10,647,552) |
| hash-set | retained | 100,000 | clear_step32 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | retained | 100,000 | contains_hit_batch32 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | retained | 100,000 | contains_hit_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | retained | 100,000 | contains_miss_batch32 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | retained | 100,000 | contains_miss_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | retained | 100,000 | extend_mixed32 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,701,312 (4,096) |
| hash-set | retained | 100,000 | find_hit | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | retained | 100,000 | find_miss | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | retained | 100,000 | fold_full | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | retained | 100,000 | for_each_full | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | retained | 100,000 | get_hit_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | retained | 100,000 | get_miss_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | retained | 100,000 | insert_existing_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | retained | 100,000 | insert_new_batch32 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,705,408 (8,192) |
| hash-set | retained | 100,000 | insert_new_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | retained | 100,000 | insert_partition_boundary_probe | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,693,120 (-4,096) |
| hash-set | retained | 100,000 | is_empty | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | retained | 100,000 | iter_full | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | retained | 100,000 | iter_prefix32 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | retained | 100,000 | len | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | retained | 100,000 | new_empty | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,728 (512) |
| hash-set | retained | 100,000 | populate | 18,153,472 → 28,639,232 (10,485,760) | 65,536 → 65,536 (0) | 19,200 → 10,697,216 (10,678,016) |
| hash-set | retained | 100,000 | remove_hit_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | retained | 100,000 | remove_miss_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | retained | 100,000 | storage | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | retained | 100,000 | take_hit_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | retained | 100,000 | take_miss_single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | retained | 100,000 | try_extend_mixed32 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,701,312 (4,096) |
| hash-set | retained | 100,000 | try_next_full | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | stable | 100 | all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | any_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | any_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 36,608 (-6,144) |
| hash-set | stable | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 46,848 (4,096) |
| hash-set | stable | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 43,264 (512) |
| hash-set | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 42,752 (23,552) |
| hash-set | stable | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 42,752 → 42,752 (0) |
| hash-set | stable | 10,000 | all_false | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | all_true | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | any_false | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | any_true | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 49,664 (-1,210,368) |
| hash-set | stable | 10,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | find_hit | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | find_miss | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | fold_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | new_empty | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,544 (512) |
| hash-set | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 19,200 → 1,260,032 (1,240,832) |
| hash-set | stable | 10,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | storage | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 10,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,260,032 → 1,260,032 (0) |
| hash-set | stable | 100,000 | all_false | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | stable | 100,000 | all_true | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | stable | 100,000 | any_false | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | stable | 100,000 | any_true | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | stable | 100,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 49,664 (-10,647,552) |
| hash-set | stable | 100,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | stable | 100,000 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | stable | 100,000 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | stable | 100,000 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | stable | 100,000 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | stable | 100,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,701,312 (4,096) |
| hash-set | stable | 100,000 | find_hit | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | stable | 100,000 | find_miss | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | stable | 100,000 | fold_full | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | stable | 100,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | stable | 100,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | stable | 100,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,705,408 (8,192) |
| hash-set | stable | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | stable | 100,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,693,120 (-4,096) |
| hash-set | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | stable | 100,000 | new_empty | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,728 (512) |
| hash-set | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 11,862,016 (10,485,760) | 19,200 → 10,697,216 (10,678,016) |
| hash-set | stable | 100,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | stable | 100,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | stable | 100,000 | storage | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | stable | 100,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | stable | 100,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |
| hash-set | stable | 100,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,701,312 (4,096) |
| hash-set | stable | 100,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,697,216 → 10,697,216 (0) |

## API coverage

Method names identify the public API exercised by each timed workload. A row can cover collaborating methods; it is not an isolated timing for each method in that row. The mandatory source/catalog check passed with scope **explicit subset/custom configuration**: [coverage.json](coverage.json). The exact authoritative method classifications, case catalog and exclusions are archived in [api-coverage.json](api-coverage.json); the checker is [check-api-coverage.py](check-api-coverage.py). These inputs are hash-bound to the raw run's source manifest.

| Method | Timed case(s) |
|---|---|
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
| `HashSet::all` | hash-set/all_false, hash-set/all_true |
| `HashSet::any` | hash-set/any_false, hash-set/any_true |
| `HashSet::clear` | hash-set/clear_all_bounded, hash-set/clear_step32 |
| `HashSet::contains` | hash-set/contains_hit_batch32, hash-set/contains_hit_single, hash-set/contains_miss_batch32, hash-set/contains_miss_single |
| `HashSet::extend` | hash-set/extend_mixed32 |
| `HashSet::find` | hash-set/find_hit, hash-set/find_miss |
| `HashSet::fold` | hash-set/fold_full |
| `HashSet::for_each` | hash-set/for_each_full |
| `HashSet::get` | hash-set/get_hit_single, hash-set/get_miss_single |
| `HashSet::insert` | hash-set/insert_existing_single, hash-set/insert_new_batch32, hash-set/insert_new_single, hash-set/insert_partition_boundary_probe |
| `HashSet::is_empty` | hash-set/is_empty |
| `HashSet::iter` | hash-set/iter_full, hash-set/iter_prefix32, hash-set/try_next_full |
| `HashSet::len` | hash-set/len |
| `HashSet::new` | hash-set/new_empty |
| `HashSet::remove` | hash-set/remove_hit_single, hash-set/remove_miss_single |
| `HashSet::storage` | hash-set/storage |
| `HashSet::take` | hash-set/take_hit_single, hash-set/take_miss_single |
| `HashSet::try_extend` | hash-set/try_extend_mixed32 |
| `HashSetIter::next` | hash-set/iter_full, hash-set/iter_prefix32 |
| `HashSetIter::try_next` | hash-set/try_next_full |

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
- Archived raw-file SHA-256: `9dabdf393a3e68df53d0294934dc34f989d8b9bffe0bef22f7b4edf31dbb09f8` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [hash-map-retained](artifacts/hash-map-retained.wasm) | 1,074,018 | `21465b32d50fa914695c5f6e27a4dce02e628a4c5df86877addf5c16a8d96708` |
| [hash-map-stable](artifacts/hash-map-stable.wasm) | 1,074,071 | `c87031c6f4eb461764332072864534a92d42da3ffdd9245ab4c62a5c124b4e1a` |
| [hash-set-retained](artifacts/hash-set-retained.wasm) | 1,054,942 | `834bf19ceb59a8ad53412aa4aa8cc2c6154abe2448a23d8a5c1eef219d8fb1da` |
| [hash-set-stable](artifacts/hash-set-stable.wasm) | 1,054,995 | `ea4f67135eb08cc47461e90165b86e25dd30dc9e3109e97dace43bd45189e8c2` |
