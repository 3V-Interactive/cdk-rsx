# cdk-rsx collection API benchmark — 2026-10-17 11:38:24 UTC

Focused configuration (complete for the selected cases): 306 cases, 306 verified samples, 946 measured canister messages; 1 trial(s) per case. Sizes: 100, 10,000, 100,000. Placements: retained, stable.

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
| radix-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 7,177,768 | 7,092,006 | 71,777.68 | 70,920.06 |
| radix-map | retained | 100 | clear_step32 | 32 / entries | 1 | 2,682,084 | 2,596,706 | 83,815.12 | 81,147.06 |
| radix-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 177,041 | 92,151 | 177,041 | 92,151 |
| radix-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 176,313 | 91,423 | 176,313 | 91,423 |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 181,021 | 96,131 | 60,340.33 | 32,043.67 |
| radix-map | retained | 100 | corpus32_longest_prefix | 1 / calls | 1 | 187,128 | 101,854 | 187,128 | 101,854 |
| radix-map | retained | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 412,280 | 326,926 | 15,856.92 | 12,574.08 |
| radix-map | retained | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 388,803 | 303,350 | 19,440.15 | 15,167.50 |
| radix-map | retained | 100 | corpus32_range | 15 / auxiliary entries | 1 | 336,511 | 251,022 | 22,434.07 | 16,734.80 |
| radix-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 433,454 | 348,564 | 4,334.54 | 3,485.64 |
| radix-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 359,073 | 274,183 | 3,590.73 | 2,741.83 |
| radix-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 359,068 | 273,690 | 359,068 | 273,690 |
| radix-map | retained | 100 | first | 1 / calls | 1 | 198,572 | 113,682 | 198,572 | 113,682 |
| radix-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 254,425 | 169,535 | 7,950.78 | 5,297.97 |
| radix-map | retained | 100 | get_hit_single | 1 / calls | 1 | 177,067 | 92,177 | 177,067 | 92,177 |
| radix-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 230,265 | 145,375 | 7,195.78 | 4,542.97 |
| radix-map | retained | 100 | get_miss_single | 1 / calls | 1 | 176,312 | 91,422 | 176,312 | 91,422 |
| radix-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 356,962 | 271,584 | 356,962 | 271,584 |
| radix-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,509,409 | 1,424,031 | 47,169.03 | 44,500.97 |
| radix-map | retained | 100 | insert_new_single | 1 / calls | 1 | 383,034 | 297,656 | 383,034 | 297,656 |
| radix-map | retained | 100 | is_empty | 1 / calls | 1 | 95,166 | 10,276 | 95,166 | 10,276 |
| radix-map | retained | 100 | iter_full | 100 / entries | 1 | 438,101 | 353,211 | 4,381.01 | 3,532.11 |
| radix-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 272,861 | 187,971 | 8,526.91 | 5,874.09 |
| radix-map | retained | 100 | keys_full | 100 / entries | 1 | 433,738 | 348,848 | 4,337.38 | 3,488.48 |
| radix-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 431,213 | 346,323 | 4,312.13 | 3,463.23 |
| radix-map | retained | 100 | last | 1 / calls | 1 | 194,851 | 109,961 | 194,851 | 109,961 |
| radix-map | retained | 100 | len | 1 / calls | 1 | 95,153 | 10,263 | 95,153 | 10,263 |
| radix-map | retained | 100 | longest_prefix_hit | 1 / calls | 1 | 178,574 | 93,684 | 178,574 | 93,684 |
| radix-map | retained | 100 | longest_prefix_miss | 1 / calls | 1 | 175,890 | 91,000 | 175,890 | 91,000 |
| radix-map | retained | 100 | new_empty | 1 / calls | 1 | 244,173 | 156,910 | 244,173 | 156,910 |
| radix-map | retained | 100 | page_first32 | 32 / entries | 1 | 280,579 | 195,689 | 8,768.09 | 6,115.28 |
| radix-map | retained | 100 | page_seek75_next32 | 24 / entries | 1 | 321,301 | 236,411 | 13,387.54 | 9,850.46 |
| radix-map | retained | 100 | populate | 100 / entry | 1 | 2,917,420 | 2,831,819 | 29,174.20 | 28,318.19 |
| radix-map | retained | 100 | prefix_iter_group | 100 / entries | 1 | 554,721 | 469,831 | 5,547.21 | 4,698.31 |
| radix-map | retained | 100 | prefix_miss | 1 / calls | 1 | 214,455 | 129,565 | 214,455 | 129,565 |
| radix-map | retained | 100 | prefix_page32 | 32 / entries | 1 | 320,248 | 235,358 | 10,007.75 | 7,354.94 |
| radix-map | retained | 100 | put_existing_single | 1 / calls | 1 | 356,249 | 270,871 | 356,249 | 270,871 |
| radix-map | retained | 100 | put_new_single | 1 / calls | 1 | 382,321 | 296,943 | 382,321 | 296,943 |
| radix-map | retained | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 357,194 | 272,304 | 14,287.76 | 10,892.16 |
| radix-map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 360,352 | 275,462 | 14,414.08 | 11,018.48 |
| radix-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 387,755 | 302,377 | 387,755 | 302,377 |
| radix-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 192,386 | 107,008 | 192,386 | 107,008 |
| radix-map | retained | 100 | storage | 1 / calls | 1 | 94,344 | 9,454 | 94,344 | 9,454 |
| radix-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 359,055 | 273,677 | 359,055 | 273,677 |
| radix-map | retained | 100 | swap_new_single | 1 / calls | 1 | 384,382 | 299,004 | 384,382 | 299,004 |
| radix-map | retained | 100 | take_hit_single | 1 / calls | 1 | 389,851 | 304,473 | 389,851 | 304,473 |
| radix-map | retained | 100 | take_miss_single | 1 / calls | 1 | 175,794 | 90,416 | 175,794 | 90,416 |
| radix-map | retained | 100 | try_next_full | 100 / entries | 1 | 434,584 | 349,694 | 4,345.84 | 3,496.94 |
| radix-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 430,897 | 346,007 | 4,308.97 | 3,460.07 |
| radix-map | retained | 100 | values_full | 100 / entries | 1 | 359,439 | 274,549 | 3,594.39 | 2,745.49 |
| radix-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 357,997 | 273,107 | 3,579.97 | 2,731.07 |
| radix-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 875,208,148 | 874,350,528 | 87,520.81 | 87,435.05 |
| radix-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 5,410,134 | 5,324,756 | 169,066.69 | 166,398.62 |
| radix-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 257,990 | 173,100 | 257,990 | 173,100 |
| radix-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 97,394 | 12,504 | 97,394 | 12,504 |
| radix-map | retained | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 181,021 | 96,131 | 60,340.33 | 32,043.67 |
| radix-map | retained | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 186,945 | 101,692 | 186,945 | 101,692 |
| radix-map | retained | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 413,155 | 327,647 | 15,890.58 | 12,601.81 |
| radix-map | retained | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 388,615 | 303,107 | 19,430.75 | 15,155.35 |
| radix-map | retained | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 336,076 | 250,947 | 22,405.07 | 16,729.80 |
| radix-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 28,013,397 | 27,928,507 | 2,801.34 | 2,792.85 |
| radix-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 18,336,956 | 18,252,066 | 1,833.70 | 1,825.21 |
| radix-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 449,431 | 364,053 | 449,431 | 364,053 |
| radix-map | retained | 10,000 | first | 1 / calls | 1 | 288,103 | 203,213 | 288,103 | 203,213 |
| radix-map | retained | 10,000 | get_hit_batch32 | 32 / keys | 1 | 1,165,839 | 1,080,949 | 36,432.47 | 33,779.66 |
| radix-map | retained | 10,000 | get_hit_single | 1 / calls | 1 | 258,016 | 173,126 | 258,016 | 173,126 |
| radix-map | retained | 10,000 | get_miss_batch32 | 32 / keys | 1 | 185,738 | 100,848 | 5,804.31 | 3,151.50 |
| radix-map | retained | 10,000 | get_miss_single | 1 / calls | 1 | 97,393 | 12,503 | 97,393 | 12,503 |
| radix-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 446,376 | 360,998 | 446,376 | 360,998 |
| radix-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 1,273,882 | 1,188,126 | 39,808.81 | 37,128.94 |
| radix-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 546,232 | 460,383 | 546,232 | 460,383 |
| radix-map | retained | 10,000 | is_empty | 1 / calls | 1 | 95,286 | 10,396 | 95,286 | 10,396 |
| radix-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 26,236,944 | 26,152,054 | 2,623.69 | 2,615.21 |
| radix-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,162,272 | 1,077,382 | 36,321 | 33,668.19 |
| radix-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 25,767,281 | 25,682,391 | 2,576.73 | 2,568.24 |
| radix-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 27,803,256 | 27,718,366 | 2,780.33 | 2,771.84 |
| radix-map | retained | 10,000 | last | 1 / calls | 1 | 187,450 | 102,560 | 187,450 | 102,560 |
| radix-map | retained | 10,000 | len | 1 / calls | 1 | 95,273 | 10,383 | 95,273 | 10,383 |
| radix-map | retained | 10,000 | longest_prefix_hit | 1 / calls | 1 | 259,414 | 174,524 | 259,414 | 174,524 |
| radix-map | retained | 10,000 | longest_prefix_miss | 1 / calls | 1 | 96,973 | 12,083 | 96,973 | 12,083 |
| radix-map | retained | 10,000 | new_empty | 1 / calls | 1 | 244,173 | 156,910 | 244,173 | 156,910 |
| radix-map | retained | 10,000 | page_first32 | 32 / entries | 1 | 1,170,971 | 1,085,951 | 36,592.84 | 33,935.97 |
| radix-map | retained | 10,000 | page_seek75_next32 | 32 / entries | 1 | 1,170,731 | 1,085,711 | 36,585.34 | 33,928.47 |
| radix-map | retained | 10,000 | populate | 10,000 / entry | 20 | 416,308,504 | 414,598,811 | 41,630.85 | 41,459.88 |
| radix-map | retained | 10,000 | prefix_iter_group | 256 / entries | 1 | 2,093,549 | 2,008,659 | 8,177.93 | 7,846.32 |
| radix-map | retained | 10,000 | prefix_miss | 1 / calls | 1 | 113,217 | 28,327 | 113,217 | 28,327 |
| radix-map | retained | 10,000 | prefix_page32 | 32 / entries | 1 | 1,223,618 | 1,138,598 | 38,238.06 | 35,581.19 |
| radix-map | retained | 10,000 | put_existing_single | 1 / calls | 1 | 445,663 | 360,285 | 445,663 | 360,285 |
| radix-map | retained | 10,000 | put_new_single | 1 / calls | 1 | 545,519 | 459,670 | 545,519 | 459,670 |
| radix-map | retained | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 1,216,179 | 1,131,289 | 38,005.59 | 35,352.78 |
| radix-map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 1,216,890 | 1,131,870 | 38,027.81 | 35,370.94 |
| radix-map | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 566,944 | 481,566 | 566,944 | 481,566 |
| radix-map | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 106,031 | 20,653 | 106,031 | 20,653 |
| radix-map | retained | 10,000 | storage | 1 / calls | 1 | 94,344 | 9,454 | 94,344 | 9,454 |
| radix-map | retained | 10,000 | swap_existing_single | 1 / calls | 1 | 449,418 | 364,040 | 449,418 | 364,040 |
| radix-map | retained | 10,000 | swap_new_single | 1 / calls | 1 | 548,661 | 462,812 | 548,661 | 462,812 |
| radix-map | retained | 10,000 | take_hit_single | 1 / calls | 1 | 569,989 | 484,611 | 569,989 | 484,611 |
| radix-map | retained | 10,000 | take_miss_single | 1 / calls | 1 | 96,875 | 11,497 | 96,875 | 11,497 |
| radix-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 25,926,527 | 25,841,637 | 2,592.65 | 2,584.16 |
| radix-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 27,802,940 | 27,718,050 | 2,780.29 | 2,771.80 |
| radix-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 18,337,322 | 18,252,432 | 1,833.73 | 1,825.24 |
| radix-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 18,276,480 | 18,191,590 | 1,827.65 | 1,819.16 |
| radix-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 13,283,412,819 | 13,275,008,143 | 132,834.13 | 132,750.08 |
| radix-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 8,974,558 | 8,889,180 | 280,454.94 | 277,786.88 |
| radix-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 338,599 | 253,709 | 338,599 | 253,709 |
| radix-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 257,871 | 172,981 | 257,871 | 172,981 |
| radix-map | retained | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 181,021 | 96,131 | 60,340.33 | 32,043.67 |
| radix-map | retained | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 186,945 | 101,692 | 186,945 | 101,692 |
| radix-map | retained | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 413,155 | 327,647 | 15,890.58 | 12,601.81 |
| radix-map | retained | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 388,615 | 303,107 | 19,430.75 | 15,155.35 |
| radix-map | retained | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 336,076 | 250,947 | 22,405.07 | 16,729.80 |
| radix-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 279,007,153 | 278,922,263 | 2,790.07 | 2,789.22 |
| radix-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 182,207,465 | 182,122,575 | 1,822.07 | 1,821.23 |
| radix-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 546,644 | 461,266 | 546,644 | 461,266 |
| radix-map | retained | 100,000 | first | 1 / calls | 1 | 385,169 | 300,279 | 385,169 | 300,279 |
| radix-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 4,065,162 | 3,980,272 | 127,036.31 | 124,383.50 |
| radix-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 338,625 | 253,735 | 338,625 | 253,735 |
| radix-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 361,002 | 276,112 | 11,281.31 | 8,628.50 |
| radix-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 257,870 | 172,980 | 257,870 | 172,980 |
| radix-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 542,980 | 457,602 | 542,980 | 457,602 |
| radix-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 2,817,252 | 2,731,874 | 88,039.12 | 85,371.06 |
| radix-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 642,811 | 557,433 | 642,811 | 557,433 |
| radix-map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,286 | 10,396 | 95,286 | 10,396 |
| radix-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 283,706,894 | 283,622,004 | 2,837.07 | 2,836.22 |
| radix-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,466,436 | 2,381,546 | 77,076.12 | 74,423.31 |
| radix-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 279,007,231 | 278,922,341 | 2,790.07 | 2,789.22 |
| radix-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 276,907,012 | 276,822,122 | 2,769.07 | 2,768.22 |
| radix-map | retained | 100,000 | last | 1 / calls | 1 | 374,396 | 289,506 | 374,396 | 289,506 |
| radix-map | retained | 100,000 | len | 1 / calls | 1 | 95,273 | 10,383 | 95,273 | 10,383 |
| radix-map | retained | 100,000 | longest_prefix_hit | 1 / calls | 1 | 340,025 | 255,135 | 340,025 | 255,135 |
| radix-map | retained | 100,000 | longest_prefix_miss | 1 / calls | 1 | 257,452 | 172,562 | 257,452 | 172,562 |
| radix-map | retained | 100,000 | new_empty | 1 / calls | 1 | 244,173 | 156,910 | 244,173 | 156,910 |
| radix-map | retained | 100,000 | page_first32 | 32 / entries | 1 | 2,467,974 | 2,382,954 | 77,124.19 | 74,467.31 |
| radix-map | retained | 100,000 | page_seek75_next32 | 32 / entries | 1 | 2,913,810 | 2,828,790 | 91,056.56 | 88,399.69 |
| radix-map | retained | 100,000 | populate | 100,000 / entry | 196 | 7,096,466,167 | 7,079,705,009 | 70,964.66 | 70,797.05 |
| radix-map | retained | 100,000 | prefix_iter_group | 256 / entries | 1 | 10,002,961 | 9,918,071 | 39,074.07 | 38,742.46 |
| radix-map | retained | 100,000 | prefix_miss | 1 / calls | 1 | 103,334 | 18,444 | 103,334 | 18,444 |
| radix-map | retained | 100,000 | prefix_page32 | 32 / entries | 1 | 2,653,175 | 2,568,155 | 82,911.72 | 80,254.84 |
| radix-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 542,267 | 456,889 | 542,267 | 456,889 |
| radix-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 642,098 | 556,720 | 642,098 | 556,720 |
| radix-map | retained | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 2,915,815 | 2,830,925 | 91,119.22 | 88,466.41 |
| radix-map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 2,916,780 | 2,831,760 | 91,149.38 | 88,492.50 |
| radix-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 664,457 | 579,079 | 664,457 | 579,079 |
| radix-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 293,355 | 207,977 | 293,355 | 207,977 |
| radix-map | retained | 100,000 | storage | 1 / calls | 1 | 94,344 | 9,454 | 94,344 | 9,454 |
| radix-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 546,631 | 461,253 | 546,631 | 461,253 |
| radix-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 645,717 | 560,339 | 645,717 | 560,339 |
| radix-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 668,111 | 582,733 | 668,111 | 582,733 |
| radix-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 257,352 | 171,974 | 257,352 | 171,974 |
| radix-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 280,606,477 | 280,521,587 | 2,806.06 | 2,805.22 |
| radix-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 276,906,696 | 276,821,806 | 2,769.07 | 2,768.22 |
| radix-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 182,207,625 | 182,122,735 | 1,822.08 | 1,821.23 |
| radix-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 181,606,989 | 181,522,099 | 1,816.07 | 1,815.22 |
| radix-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 7,825,027 | 7,738,915 | 78,250.27 | 77,389.15 |
| radix-map | stable | 100 | clear_step32 | 32 / entries | 1 | 2,894,759 | 2,809,031 | 90,461.22 | 87,782.22 |
| radix-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 103,739 | 18,499 | 103,739 | 18,499 |
| radix-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 102,852 | 17,612 | 102,852 | 17,612 |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 182,772 | 97,660 | 60,924 | 32,553.33 |
| radix-map | stable | 100 | corpus32_longest_prefix | 1 / calls | 1 | 191,892 | 106,396 | 191,892 | 106,396 |
| radix-map | stable | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 507,998 | 422,101 | 19,538.38 | 16,234.65 |
| radix-map | stable | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 481,725 | 396,155 | 24,086.25 | 19,807.75 |
| radix-map | stable | 100 | corpus32_range | 15 / auxiliary entries | 1 | 427,966 | 342,209 | 28,531.07 | 22,813.93 |
| radix-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 455,897 | 370,657 | 4,558.97 | 3,706.57 |
| radix-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 381,516 | 296,276 | 3,815.16 | 2,962.76 |
| radix-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 368,232 | 282,504 | 368,232 | 282,504 |
| radix-map | stable | 100 | first | 1 / calls | 1 | 125,274 | 40,034 | 125,274 | 40,034 |
| radix-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 334,501 | 249,261 | 10,453.16 | 7,789.41 |
| radix-map | stable | 100 | get_hit_single | 1 / calls | 1 | 103,769 | 18,529 | 103,769 | 18,529 |
| radix-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 305,253 | 220,013 | 9,539.16 | 6,875.41 |
| radix-map | stable | 100 | get_miss_single | 1 / calls | 1 | 102,855 | 17,615 | 102,855 | 17,615 |
| radix-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 363,760 | 278,032 | 363,760 | 278,032 |
| radix-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 1,562,067 | 1,476,339 | 48,814.59 | 46,135.59 |
| radix-map | stable | 100 | insert_new_single | 1 / calls | 1 | 388,033 | 302,305 | 388,033 | 302,305 |
| radix-map | stable | 100 | is_empty | 1 / calls | 1 | 96,187 | 10,961 | 96,187 | 10,961 |
| radix-map | stable | 100 | iter_full | 100 / entries | 1 | 460,544 | 375,304 | 4,605.44 | 3,753.04 |
| radix-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 284,492 | 199,252 | 8,890.38 | 6,226.62 |
| radix-map | stable | 100 | keys_full | 100 / entries | 1 | 456,181 | 370,941 | 4,561.81 | 3,709.41 |
| radix-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 453,656 | 368,416 | 4,536.56 | 3,684.16 |
| radix-map | stable | 100 | last | 1 / calls | 1 | 121,553 | 36,313 | 121,553 | 36,313 |
| radix-map | stable | 100 | len | 1 / calls | 1 | 96,174 | 10,948 | 96,174 | 10,948 |
| radix-map | stable | 100 | longest_prefix_hit | 1 / calls | 1 | 105,276 | 20,036 | 105,276 | 20,036 |
| radix-map | stable | 100 | longest_prefix_miss | 1 / calls | 1 | 102,433 | 17,193 | 102,433 | 17,193 |
| radix-map | stable | 100 | new_empty | 1 / calls | 1 | 405,486 | 317,887 | 405,486 | 317,887 |
| radix-map | stable | 100 | page_first32 | 32 / entries | 1 | 292,221 | 206,970 | 9,131.91 | 6,467.81 |
| radix-map | stable | 100 | page_seek75_next32 | 24 / entries | 1 | 331,364 | 246,113 | 13,806.83 | 10,254.71 |
| radix-map | stable | 100 | populate | 100 / entry | 1 | 2,966,851 | 2,880,792 | 29,668.51 | 28,807.92 |
| radix-map | stable | 100 | prefix_iter_group | 100 / entries | 1 | 599,020 | 513,780 | 5,990.20 | 5,137.80 |
| radix-map | stable | 100 | prefix_miss | 1 / calls | 1 | 140,527 | 55,287 | 140,527 | 55,287 |
| radix-map | stable | 100 | prefix_page32 | 32 / entries | 1 | 331,450 | 246,199 | 10,357.81 | 7,693.72 |
| radix-map | stable | 100 | put_existing_single | 1 / calls | 1 | 363,047 | 277,319 | 363,047 | 277,319 |
| radix-map | stable | 100 | put_new_single | 1 / calls | 1 | 387,320 | 301,592 | 387,320 | 301,592 |
| radix-map | stable | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 367,584 | 282,344 | 14,703.36 | 11,293.76 |
| radix-map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 370,556 | 285,305 | 14,822.24 | 11,412.20 |
| radix-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 396,268 | 310,540 | 396,268 | 310,540 |
| radix-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 119,118 | 33,390 | 119,118 | 33,390 |
| radix-map | stable | 100 | storage | 1 / calls | 1 | 95,365 | 10,139 | 95,365 | 10,139 |
| radix-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 368,219 | 282,491 | 368,219 | 282,491 |
| radix-map | stable | 100 | swap_new_single | 1 / calls | 1 | 391,588 | 305,860 | 391,588 | 305,860 |
| radix-map | stable | 100 | take_hit_single | 1 / calls | 1 | 400,730 | 315,002 | 400,730 | 315,002 |
| radix-map | stable | 100 | take_miss_single | 1 / calls | 1 | 102,526 | 16,798 | 102,526 | 16,798 |
| radix-map | stable | 100 | try_next_full | 100 / entries | 1 | 457,027 | 371,787 | 4,570.27 | 3,717.87 |
| radix-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 453,340 | 368,100 | 4,533.40 | 3,681 |
| radix-map | stable | 100 | values_full | 100 / entries | 1 | 381,882 | 296,642 | 3,818.82 | 2,966.42 |
| radix-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 380,440 | 295,200 | 3,804.40 | 2,952 |
| radix-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 955,870,244 | 955,009,124 | 95,587.02 | 95,500.91 |
| radix-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 5,980,945 | 5,895,217 | 186,904.53 | 184,225.53 |
| radix-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 106,483 | 21,260 | 106,483 | 21,260 |
| radix-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 101,561 | 16,304 | 101,561 | 16,304 |
| radix-map | stable | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 182,978 | 97,780 | 60,992.67 | 32,593.33 |
| radix-map | stable | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 271,705 | 186,230 | 271,705 | 186,230 |
| radix-map | stable | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 513,130 | 427,428 | 19,735.77 | 16,439.54 |
| radix-map | stable | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 483,875 | 398,394 | 24,193.75 | 19,919.70 |
| radix-map | stable | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 429,461 | 343,861 | 28,630.73 | 22,924.07 |
| radix-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 29,776,875 | 29,691,635 | 2,977.69 | 2,969.16 |
| radix-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 20,100,434 | 20,015,194 | 2,010.04 | 2,001.52 |
| radix-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 542,173 | 456,445 | 542,173 | 456,445 |
| radix-map | stable | 10,000 | first | 1 / calls | 1 | 137,571 | 52,331 | 137,571 | 52,331 |
| radix-map | stable | 10,000 | get_hit_batch32 | 32 / keys | 1 | 628,382 | 543,260 | 19,636.94 | 16,976.88 |
| radix-map | stable | 10,000 | get_hit_single | 1 / calls | 1 | 107,561 | 22,321 | 107,561 | 22,321 |
| radix-map | stable | 10,000 | get_miss_batch32 | 32 / keys | 1 | 301,938 | 216,826 | 9,435.56 | 6,775.81 |
| radix-map | stable | 10,000 | get_miss_single | 1 / calls | 1 | 101,560 | 16,303 | 101,560 | 16,303 |
| radix-map | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 375,986 | 290,258 | 375,986 | 290,258 |
| radix-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 1,438,834 | 1,352,782 | 44,963.56 | 42,274.44 |
| radix-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 706,478 | 620,262 | 706,478 | 620,262 |
| radix-map | stable | 10,000 | is_empty | 1 / calls | 1 | 96,307 | 11,081 | 96,307 | 11,081 |
| radix-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 28,000,422 | 27,915,182 | 2,800.04 | 2,791.52 |
| radix-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 536,669 | 451,429 | 16,770.91 | 14,107.16 |
| radix-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 27,530,759 | 27,445,519 | 2,753.08 | 2,744.55 |
| radix-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 29,566,734 | 29,481,494 | 2,956.67 | 2,948.15 |
| radix-map | stable | 10,000 | last | 1 / calls | 1 | 111,745 | 26,488 | 111,745 | 26,488 |
| radix-map | stable | 10,000 | len | 1 / calls | 1 | 96,294 | 11,068 | 96,294 | 11,068 |
| radix-map | stable | 10,000 | longest_prefix_hit | 1 / calls | 1 | 107,907 | 22,671 | 107,907 | 22,671 |
| radix-map | stable | 10,000 | longest_prefix_miss | 1 / calls | 1 | 101,136 | 15,879 | 101,136 | 15,879 |
| radix-map | stable | 10,000 | new_empty | 1 / calls | 1 | 405,490 | 317,891 | 405,490 | 317,891 |
| radix-map | stable | 10,000 | page_first32 | 32 / entries | 1 | 544,856 | 459,605 | 17,026.75 | 14,362.66 |
| radix-map | stable | 10,000 | page_seek75_next32 | 32 / entries | 1 | 625,826 | 540,575 | 19,557.06 | 16,892.97 |
| radix-map | stable | 10,000 | populate | 10,000 / entry | 20 | 439,196,116 | 437,481,560 | 43,919.61 | 43,748.16 |
| radix-map | stable | 10,000 | prefix_iter_group | 256 / entries | 1 | 2,143,380 | 2,058,140 | 8,372.58 | 8,039.61 |
| radix-map | stable | 10,000 | prefix_miss | 1 / calls | 1 | 117,050 | 31,793 | 117,050 | 31,793 |
| radix-map | stable | 10,000 | prefix_page32 | 32 / entries | 1 | 518,619 | 433,368 | 16,206.84 | 13,542.75 |
| radix-map | stable | 10,000 | put_existing_single | 1 / calls | 1 | 375,273 | 289,545 | 375,273 | 289,545 |
| radix-map | stable | 10,000 | put_new_single | 1 / calls | 1 | 705,765 | 619,549 | 705,765 | 619,549 |
| radix-map | stable | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 670,380 | 585,140 | 20,949.38 | 18,285.62 |
| radix-map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 672,551 | 587,300 | 21,017.22 | 18,353.12 |
| radix-map | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 737,945 | 652,217 | 737,945 | 652,217 |
| radix-map | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 110,356 | 24,611 | 110,356 | 24,611 |
| radix-map | stable | 10,000 | storage | 1 / calls | 1 | 95,365 | 10,139 | 95,365 | 10,139 |
| radix-map | stable | 10,000 | swap_existing_single | 1 / calls | 1 | 542,160 | 456,432 | 542,160 | 456,432 |
| radix-map | stable | 10,000 | swap_new_single | 1 / calls | 1 | 709,945 | 623,729 | 709,945 | 623,729 |
| radix-map | stable | 10,000 | take_hit_single | 1 / calls | 1 | 744,122 | 658,394 | 744,122 | 658,394 |
| radix-map | stable | 10,000 | take_miss_single | 1 / calls | 1 | 101,231 | 15,486 | 101,231 | 15,486 |
| radix-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 27,690,005 | 27,604,765 | 2,769.00 | 2,760.48 |
| radix-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 29,566,418 | 29,481,178 | 2,956.64 | 2,948.12 |
| radix-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 20,100,800 | 20,015,560 | 2,010.08 | 2,001.56 |
| radix-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 20,039,958 | 19,954,718 | 2,004.00 | 1,995.47 |
| radix-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 14,397,521,641 | 14,389,082,665 | 143,975.22 | 143,890.83 |
| radix-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 9,569,085 | 9,483,357 | 299,033.91 | 296,354.91 |
| radix-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 107,942 | 22,719 | 107,942 | 22,719 |
| radix-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 107,055 | 21,832 | 107,055 | 21,832 |
| radix-map | stable | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 182,978 | 97,780 | 60,992.67 | 32,593.33 |
| radix-map | stable | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 271,705 | 186,230 | 271,705 | 186,230 |
| radix-map | stable | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 593,112 | 507,410 | 22,812 | 19,515.77 |
| radix-map | stable | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 563,857 | 478,376 | 28,192.85 | 23,918.80 |
| radix-map | stable | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 509,452 | 423,852 | 33,963.47 | 28,256.80 |
| radix-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 295,779,039 | 295,693,799 | 2,957.79 | 2,956.94 |
| radix-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 198,979,351 | 198,894,111 | 1,989.79 | 1,988.94 |
| radix-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 560,620 | 474,892 | 560,620 | 474,892 |
| radix-map | stable | 100,000 | first | 1 / calls | 1 | 154,277 | 69,037 | 154,277 | 69,037 |
| radix-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 542,260 | 457,138 | 16,945.62 | 14,285.56 |
| radix-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 107,733 | 22,493 | 107,733 | 22,493 |
| radix-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 593,012 | 507,890 | 18,531.62 | 15,871.56 |
| radix-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 106,819 | 21,579 | 106,819 | 21,579 |
| radix-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 392,184 | 306,456 | 392,184 | 306,456 |
| radix-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 2,853,183 | 2,767,573 | 89,161.97 | 86,486.66 |
| radix-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 650,216 | 564,488 | 650,216 | 564,488 |
| radix-map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,307 | 11,081 | 96,307 | 11,081 |
| radix-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 300,478,780 | 300,393,540 | 3,004.79 | 3,003.94 |
| radix-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 320,473 | 235,233 | 10,014.78 | 7,351.03 |
| radix-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 295,779,117 | 295,693,877 | 2,957.79 | 2,956.94 |
| radix-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 293,678,898 | 293,593,658 | 2,936.79 | 2,935.94 |
| radix-map | stable | 100,000 | last | 1 / calls | 1 | 143,504 | 58,264 | 143,504 | 58,264 |
| radix-map | stable | 100,000 | len | 1 / calls | 1 | 96,294 | 11,068 | 96,294 | 11,068 |
| radix-map | stable | 100,000 | longest_prefix_hit | 1 / calls | 1 | 109,368 | 24,132 | 109,368 | 24,132 |
| radix-map | stable | 100,000 | longest_prefix_miss | 1 / calls | 1 | 106,636 | 21,400 | 106,636 | 21,400 |
| radix-map | stable | 100,000 | new_empty | 1 / calls | 1 | 405,490 | 317,891 | 405,490 | 317,891 |
| radix-map | stable | 100,000 | page_first32 | 32 / entries | 1 | 322,011 | 236,641 | 10,062.84 | 7,395.03 |
| radix-map | stable | 100,000 | page_seek75_next32 | 32 / entries | 1 | 530,012 | 444,642 | 16,562.88 | 13,895.06 |
| radix-map | stable | 100,000 | populate | 100,000 / entry | 196 | 7,498,072,736 | 7,481,268,258 | 74,980.73 | 74,812.68 |
| radix-map | stable | 100,000 | prefix_iter_group | 256 / entries | 1 | 2,532,376 | 2,447,136 | 9,892.09 | 9,559.12 |
| radix-map | stable | 100,000 | prefix_miss | 1 / calls | 1 | 104,554 | 19,328 | 104,554 | 19,328 |
| radix-map | stable | 100,000 | prefix_page32 | 32 / entries | 1 | 426,978 | 341,608 | 13,343.06 | 10,675.25 |
| radix-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 391,471 | 305,743 | 391,471 | 305,743 |
| radix-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 649,503 | 563,775 | 649,503 | 563,775 |
| radix-map | stable | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 604,838 | 519,598 | 18,901.19 | 16,237.44 |
| radix-map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 613,024 | 527,654 | 19,157 | 16,489.19 |
| radix-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 754,812 | 669,084 | 754,812 | 669,084 |
| radix-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 142,253 | 56,525 | 142,253 | 56,525 |
| radix-map | stable | 100,000 | storage | 1 / calls | 1 | 95,365 | 10,139 | 95,365 | 10,139 |
| radix-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 560,607 | 474,879 | 560,607 | 474,879 |
| radix-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 737,735 | 652,007 | 737,735 | 652,007 |
| radix-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 763,478 | 677,750 | 763,478 | 677,750 |
| radix-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 106,490 | 20,762 | 106,490 | 20,762 |
| radix-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 297,378,363 | 297,293,123 | 2,973.78 | 2,972.93 |
| radix-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 293,678,582 | 293,593,342 | 2,936.79 | 2,935.93 |
| radix-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 198,979,511 | 198,894,271 | 1,989.80 | 1,988.94 |
| radix-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 198,378,875 | 198,293,635 | 1,983.79 | 1,982.94 |

## Committed memory

Median before → after (net change) for each case. Full counters, all IC capacities and the median of each trial's maximum observed committed snapshot are in the memory CSVs. Missing counters remain unavailable.

| Collection | Placement | Size | Case | Wasm capacity bytes | Stable capacity bytes | Allocated block bytes |
|---|---|---:|---|---:|---:|---:|
| radix-map | retained | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 41,472 (-4,096) |
| radix-map | retained | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 61,184 → 61,184 (0) |
| radix-map | retained | 100 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 61,184 → 61,184 (0) |
| radix-map | retained | 100 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 61,184 → 61,184 (0) |
| radix-map | retained | 100 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 61,184 → 61,184 (0) |
| radix-map | retained | 100 | corpus32_range | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 61,184 → 61,184 (0) |
| radix-map | retained | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 49,664 (4,096) |
| radix-map | retained | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 46,080 (512) |
| radix-map | retained | 100 | page_first32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,712 → 45,568 (25,856) |
| radix-map | retained | 100 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | prefix_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 10,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 41,472 (-819,200) |
| radix-map | retained | 10,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 876,288 → 876,288 (0) |
| radix-map | retained | 10,000 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 876,288 → 876,288 (0) |
| radix-map | retained | 10,000 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 876,288 → 876,288 (0) |
| radix-map | retained | 10,000 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 876,288 → 876,288 (0) |
| radix-map | retained | 10,000 | corpus32_range | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 876,288 → 876,288 (0) |
| radix-map | retained | 10,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 861,184 (512) |
| radix-map | retained | 10,000 | page_first32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,712 → 860,672 (840,960) |
| radix-map | retained | 10,000 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | prefix_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 100,000 | clear_all_bounded | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 41,472 (-8,212,480) |
| radix-map | retained | 100,000 | clear_step32 | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | contains_key_hit | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | contains_key_miss | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | corpus32_binary_and_empty_keys | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,269,568 → 8,269,568 (0) |
| radix-map | retained | 100,000 | corpus32_longest_prefix | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,269,568 → 8,269,568 (0) |
| radix-map | retained | 100,000 | corpus32_prefix_branching | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,269,568 → 8,269,568 (0) |
| radix-map | retained | 100,000 | corpus32_prefix_continuation | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,269,568 → 8,269,568 (0) |
| radix-map | retained | 100,000 | corpus32_range | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,269,568 → 8,269,568 (0) |
| radix-map | retained | 100,000 | cursor_keys_full | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | cursor_values_full | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | edit_hit_single | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | first | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | get_hit_batch32 | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | get_hit_single | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | get_miss_batch32 | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | get_miss_single | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | insert_existing_single | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | insert_new_batch32 | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,258,048 (4,096) |
| radix-map | retained | 100,000 | insert_new_single | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | is_empty | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | iter_full | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | iter_prefix32 | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | keys_full | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | keys_try_next_full | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | last | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | len | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | longest_prefix_hit | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | longest_prefix_miss | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | new_empty | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,254,464 (512) |
| radix-map | retained | 100,000 | page_first32 | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | page_seek75_next32 | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | populate | 18,153,472 → 25,493,504 (7,340,032) | 65,536 → 65,536 (0) | 19,712 → 8,253,952 (8,234,240) |
| radix-map | retained | 100,000 | prefix_iter_group | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | prefix_miss | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | prefix_page32 | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | put_existing_single | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | put_new_single | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | range_iter_seek75_page32 | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | range_seek75_page32 | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | remove_hit_single | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | remove_miss_single | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | storage | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | swap_existing_single | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | swap_new_single | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | take_hit_single | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | take_miss_single | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | try_next_full | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | try_next_key_full | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | values_full | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | values_try_next_full | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 41,472 (-4,096) |
| radix-map | stable | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 61,184 → 61,184 (0) |
| radix-map | stable | 100 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 61,184 → 61,184 (0) |
| radix-map | stable | 100 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 61,184 → 61,184 (0) |
| radix-map | stable | 100 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 61,184 → 61,184 (0) |
| radix-map | stable | 100 | corpus32_range | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 61,184 → 61,184 (0) |
| radix-map | stable | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 49,664 (4,096) |
| radix-map | stable | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 46,080 (512) |
| radix-map | stable | 100 | page_first32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 45,568 (25,856) |
| radix-map | stable | 100 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | prefix_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 10,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 41,472 (-819,200) |
| radix-map | stable | 10,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 876,288 → 876,288 (0) |
| radix-map | stable | 10,000 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 876,288 → 876,288 (0) |
| radix-map | stable | 10,000 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 876,288 → 876,288 (0) |
| radix-map | stable | 10,000 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 876,288 → 876,288 (0) |
| radix-map | stable | 10,000 | corpus32_range | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 876,288 → 876,288 (0) |
| radix-map | stable | 10,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 861,184 (512) |
| radix-map | stable | 10,000 | page_first32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 860,672 (840,960) |
| radix-map | stable | 10,000 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | prefix_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 100,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 41,472 (-8,212,480) |
| radix-map | stable | 100,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,269,568 → 8,269,568 (0) |
| radix-map | stable | 100,000 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,269,568 → 8,269,568 (0) |
| radix-map | stable | 100,000 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,269,568 → 8,269,568 (0) |
| radix-map | stable | 100,000 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,269,568 → 8,269,568 (0) |
| radix-map | stable | 100,000 | corpus32_range | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,269,568 → 8,269,568 (0) |
| radix-map | stable | 100,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | first | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,258,048 (4,096) |
| radix-map | stable | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | keys_full | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | last | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | new_empty | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,254,464 (512) |
| radix-map | stable | 100,000 | page_first32 | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 8,716,288 (7,340,032) | 19,712 → 8,253,952 (8,234,240) |
| radix-map | stable | 100,000 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | prefix_miss | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | storage | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | values_full | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |

## API coverage

Method names identify the public API exercised by each timed workload. A row can cover collaborating methods; it is not an isolated timing for each method in that row. The mandatory source/catalog check passed with scope **explicit subset/custom configuration**: [coverage.json](coverage.json). The exact authoritative method classifications, case catalog and exclusions are archived in [api-coverage.json](api-coverage.json); the checker is [check-api-coverage.py](check-api-coverage.py). These inputs are hash-bound to the raw run's source manifest.

| Method | Timed case(s) |
|---|---|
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
- Archived raw-file SHA-256: `ad2de73ae4f49c90509f1487ddb2c640b5062af76554ccc0a265f8426972dad1` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [radix-map-retained](artifacts/radix-map-retained.wasm) | 1,081,039 | `0f7109334b200205894d8c7413522ad13bcbab9cc0003095f27dcb6ea0393964` |
| [radix-map-stable](artifacts/radix-map-stable.wasm) | 1,081,092 | `a81d4ec14641d2a7b91f3e58bca324d4deb8f71dc5bbcc3e65919f654647b42d` |
