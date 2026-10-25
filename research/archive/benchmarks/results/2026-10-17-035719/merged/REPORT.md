# cdk-rsx collection API benchmark — 2026-10-17 03:58:08 UTC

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
| radix-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 7,213,562 | 7,128,172 | 72,135.62 | 71,281.72 |
| radix-map | retained | 100 | clear_step32 | 32 / entries | 1 | 2,692,930 | 2,607,540 | 84,154.06 | 81,485.62 |
| radix-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 177,209 | 92,319 | 177,209 | 92,319 |
| radix-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 176,482 | 91,592 | 176,482 | 91,592 |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 181,186 | 96,296 | 60,395.33 | 32,098.67 |
| radix-map | retained | 100 | corpus32_longest_prefix | 1 / calls | 1 | 187,117 | 101,843 | 187,117 | 101,843 |
| radix-map | retained | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 411,020 | 325,666 | 15,808.46 | 12,525.62 |
| radix-map | retained | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 387,722 | 302,269 | 19,386.10 | 15,113.45 |
| radix-map | retained | 100 | corpus32_range | 15 / auxiliary entries | 1 | 335,612 | 250,123 | 22,374.13 | 16,674.87 |
| radix-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 433,523 | 348,633 | 4,335.23 | 3,486.33 |
| radix-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 430,242 | 345,352 | 4,302.42 | 3,453.52 |
| radix-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 359,170 | 273,780 | 359,170 | 273,780 |
| radix-map | retained | 100 | first | 1 / calls | 1 | 198,740 | 113,850 | 198,740 | 113,850 |
| radix-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 254,531 | 169,641 | 7,954.09 | 5,301.28 |
| radix-map | retained | 100 | get_hit_single | 1 / calls | 1 | 177,235 | 92,345 | 177,235 | 92,345 |
| radix-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 230,403 | 145,513 | 7,200.09 | 4,547.28 |
| radix-map | retained | 100 | get_miss_single | 1 / calls | 1 | 176,481 | 91,591 | 176,481 | 91,591 |
| radix-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 357,066 | 271,676 | 357,066 | 271,676 |
| radix-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,500,032 | 1,414,642 | 46,876 | 44,207.56 |
| radix-map | retained | 100 | insert_new_single | 1 / calls | 1 | 383,794 | 298,404 | 383,794 | 298,404 |
| radix-map | retained | 100 | is_empty | 1 / calls | 1 | 95,336 | 10,446 | 95,336 | 10,446 |
| radix-map | retained | 100 | iter_full | 100 / entries | 1 | 438,170 | 353,280 | 4,381.70 | 3,532.80 |
| radix-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 272,998 | 188,108 | 8,531.19 | 5,878.38 |
| radix-map | retained | 100 | keys_full | 100 / entries | 1 | 433,807 | 348,917 | 4,338.07 | 3,489.17 |
| radix-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 431,282 | 346,392 | 4,312.82 | 3,463.92 |
| radix-map | retained | 100 | last | 1 / calls | 1 | 195,019 | 110,129 | 195,019 | 110,129 |
| radix-map | retained | 100 | len | 1 / calls | 1 | 95,323 | 10,433 | 95,323 | 10,433 |
| radix-map | retained | 100 | longest_prefix_hit | 1 / calls | 1 | 178,742 | 93,852 | 178,742 | 93,852 |
| radix-map | retained | 100 | longest_prefix_miss | 1 / calls | 1 | 176,059 | 91,169 | 176,059 | 91,169 |
| radix-map | retained | 100 | new_empty | 1 / calls | 1 | 245,140 | 157,865 | 245,140 | 157,865 |
| radix-map | retained | 100 | page_first32 | 32 / entries | 1 | 280,716 | 195,826 | 8,772.38 | 6,119.56 |
| radix-map | retained | 100 | page_seek75_next32 | 24 / entries | 1 | 321,445 | 236,555 | 13,393.54 | 9,856.46 |
| radix-map | retained | 100 | populate | 100 / entry | 1 | 2,888,227 | 2,802,614 | 28,882.27 | 28,026.14 |
| radix-map | retained | 100 | prefix_iter_group | 100 / entries | 1 | 554,790 | 469,900 | 5,547.90 | 4,699 |
| radix-map | retained | 100 | prefix_miss | 1 / calls | 1 | 214,624 | 129,734 | 214,624 | 129,734 |
| radix-map | retained | 100 | prefix_page32 | 32 / entries | 1 | 320,385 | 235,495 | 10,012.03 | 7,359.22 |
| radix-map | retained | 100 | put_existing_single | 1 / calls | 1 | 356,353 | 270,963 | 356,353 | 270,963 |
| radix-map | retained | 100 | put_new_single | 1 / calls | 1 | 383,081 | 297,691 | 383,081 | 297,691 |
| radix-map | retained | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 357,338 | 272,448 | 14,293.52 | 10,897.92 |
| radix-map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 360,496 | 275,606 | 14,419.84 | 11,024.24 |
| radix-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 387,546 | 302,156 | 387,546 | 302,156 |
| radix-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 192,809 | 107,419 | 192,809 | 107,419 |
| radix-map | retained | 100 | storage | 1 / calls | 1 | 94,514 | 9,624 | 94,514 | 9,624 |
| radix-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 359,157 | 273,767 | 359,157 | 273,767 |
| radix-map | retained | 100 | swap_new_single | 1 / calls | 1 | 385,141 | 299,751 | 385,141 | 299,751 |
| radix-map | retained | 100 | take_hit_single | 1 / calls | 1 | 389,640 | 304,250 | 389,640 | 304,250 |
| radix-map | retained | 100 | take_miss_single | 1 / calls | 1 | 176,218 | 90,828 | 176,218 | 90,828 |
| radix-map | retained | 100 | try_next_full | 100 / entries | 1 | 434,653 | 349,763 | 4,346.53 | 3,497.63 |
| radix-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 430,966 | 346,076 | 4,309.66 | 3,460.76 |
| radix-map | retained | 100 | values_full | 100 / entries | 1 | 430,608 | 345,718 | 4,306.08 | 3,457.18 |
| radix-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 428,766 | 343,876 | 4,287.66 | 3,438.76 |
| radix-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 966,950,520 | 966,096,620 | 96,695.05 | 96,609.66 |
| radix-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 5,760,309 | 5,674,919 | 180,009.66 | 177,341.22 |
| radix-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 258,157 | 173,267 | 258,157 | 173,267 |
| radix-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 97,562 | 12,672 | 97,562 | 12,672 |
| radix-map | retained | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 181,186 | 96,296 | 60,395.33 | 32,098.67 |
| radix-map | retained | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 186,934 | 101,681 | 186,934 | 101,681 |
| radix-map | retained | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 411,895 | 326,387 | 15,842.12 | 12,553.35 |
| radix-map | retained | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 387,534 | 302,026 | 19,376.70 | 15,101.30 |
| radix-map | retained | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 335,177 | 250,048 | 22,345.13 | 16,669.87 |
| radix-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 28,003,526 | 27,918,636 | 2,800.35 | 2,791.86 |
| radix-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 27,683,445 | 27,598,555 | 2,768.34 | 2,759.86 |
| radix-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 449,503 | 364,113 | 449,503 | 364,113 |
| radix-map | retained | 10,000 | first | 1 / calls | 1 | 288,270 | 203,380 | 288,270 | 203,380 |
| radix-map | retained | 10,000 | get_hit_batch32 | 32 / keys | 1 | 1,165,913 | 1,081,023 | 36,434.78 | 33,781.97 |
| radix-map | retained | 10,000 | get_hit_single | 1 / calls | 1 | 258,183 | 173,293 | 258,183 | 173,293 |
| radix-map | retained | 10,000 | get_miss_batch32 | 32 / keys | 1 | 185,844 | 100,954 | 5,807.62 | 3,154.81 |
| radix-map | retained | 10,000 | get_miss_single | 1 / calls | 1 | 97,561 | 12,671 | 97,561 | 12,671 |
| radix-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 446,451 | 361,061 | 446,451 | 361,061 |
| radix-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 1,578,336 | 1,492,568 | 49,323 | 46,642.75 |
| radix-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 555,160 | 469,299 | 555,160 | 469,299 |
| radix-map | retained | 10,000 | is_empty | 1 / calls | 1 | 95,456 | 10,566 | 95,456 | 10,566 |
| radix-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 26,227,073 | 26,142,183 | 2,622.71 | 2,614.22 |
| radix-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,162,408 | 1,077,518 | 36,325.25 | 33,672.44 |
| radix-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 25,757,410 | 25,672,520 | 2,575.74 | 2,567.25 |
| radix-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 27,793,385 | 27,708,495 | 2,779.34 | 2,770.85 |
| radix-map | retained | 10,000 | last | 1 / calls | 1 | 187,617 | 102,727 | 187,617 | 102,727 |
| radix-map | retained | 10,000 | len | 1 / calls | 1 | 95,443 | 10,553 | 95,443 | 10,553 |
| radix-map | retained | 10,000 | longest_prefix_hit | 1 / calls | 1 | 259,581 | 174,691 | 259,581 | 174,691 |
| radix-map | retained | 10,000 | longest_prefix_miss | 1 / calls | 1 | 97,141 | 12,251 | 97,141 | 12,251 |
| radix-map | retained | 10,000 | new_empty | 1 / calls | 1 | 245,140 | 157,865 | 245,140 | 157,865 |
| radix-map | retained | 10,000 | page_first32 | 32 / entries | 1 | 1,171,107 | 1,086,087 | 36,597.09 | 33,940.22 |
| radix-map | retained | 10,000 | page_seek75_next32 | 32 / entries | 1 | 1,170,866 | 1,085,846 | 36,589.56 | 33,932.69 |
| radix-map | retained | 10,000 | populate | 10,000 / entry | 20 | 515,937,227 | 514,227,294 | 51,593.72 | 51,422.73 |
| radix-map | retained | 10,000 | prefix_iter_group | 256 / entries | 1 | 2,093,461 | 2,008,571 | 8,177.58 | 7,845.98 |
| radix-map | retained | 10,000 | prefix_miss | 1 / calls | 1 | 113,386 | 28,496 | 113,386 | 28,496 |
| radix-map | retained | 10,000 | prefix_page32 | 32 / entries | 1 | 1,223,754 | 1,138,734 | 38,242.31 | 35,585.44 |
| radix-map | retained | 10,000 | put_existing_single | 1 / calls | 1 | 445,738 | 360,348 | 445,738 | 360,348 |
| radix-map | retained | 10,000 | put_new_single | 1 / calls | 1 | 554,447 | 468,586 | 554,447 | 468,586 |
| radix-map | retained | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 1,216,315 | 1,131,425 | 38,009.84 | 35,357.03 |
| radix-map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 1,217,026 | 1,132,006 | 38,032.06 | 35,375.19 |
| radix-map | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 577,359 | 491,969 | 577,359 | 491,969 |
| radix-map | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 106,417 | 21,027 | 106,417 | 21,027 |
| radix-map | retained | 10,000 | storage | 1 / calls | 1 | 94,514 | 9,624 | 94,514 | 9,624 |
| radix-map | retained | 10,000 | swap_existing_single | 1 / calls | 1 | 449,490 | 364,100 | 449,490 | 364,100 |
| radix-map | retained | 10,000 | swap_new_single | 1 / calls | 1 | 557,587 | 471,726 | 557,587 | 471,726 |
| radix-map | retained | 10,000 | take_hit_single | 1 / calls | 1 | 580,401 | 495,011 | 580,401 | 495,011 |
| radix-map | retained | 10,000 | take_miss_single | 1 / calls | 1 | 97,298 | 11,908 | 97,298 | 11,908 |
| radix-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 25,916,656 | 25,831,766 | 2,591.67 | 2,583.18 |
| radix-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 27,793,069 | 27,708,179 | 2,779.31 | 2,770.82 |
| radix-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 25,437,411 | 25,352,521 | 2,543.74 | 2,535.25 |
| radix-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 27,582,969 | 27,498,079 | 2,758.30 | 2,749.81 |
| radix-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 15,912,281,529 | 15,903,913,309 | 159,122.82 | 159,039.13 |
| radix-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 10,072,630 | 9,987,240 | 314,769.69 | 312,101.25 |
| radix-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 338,765 | 253,875 | 338,765 | 253,875 |
| radix-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 258,038 | 173,148 | 258,038 | 173,148 |
| radix-map | retained | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 181,186 | 96,296 | 60,395.33 | 32,098.67 |
| radix-map | retained | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 186,934 | 101,681 | 186,934 | 101,681 |
| radix-map | retained | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 411,895 | 326,387 | 15,842.12 | 12,553.35 |
| radix-map | retained | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 387,534 | 302,026 | 19,376.70 | 15,101.30 |
| radix-map | retained | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 335,177 | 250,048 | 22,345.13 | 16,669.87 |
| radix-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 278,906,929 | 278,822,039 | 2,789.07 | 2,788.22 |
| radix-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 275,706,848 | 275,621,958 | 2,757.07 | 2,756.22 |
| radix-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 546,693 | 461,303 | 546,693 | 461,303 |
| radix-map | retained | 100,000 | first | 1 / calls | 1 | 385,335 | 300,445 | 385,335 | 300,445 |
| radix-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 4,065,204 | 3,980,314 | 127,037.62 | 124,384.81 |
| radix-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 338,791 | 253,901 | 338,791 | 253,901 |
| radix-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 361,076 | 276,186 | 11,283.62 | 8,630.81 |
| radix-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 258,037 | 173,147 | 258,037 | 173,147 |
| radix-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 543,033 | 457,643 | 543,033 | 457,643 |
| radix-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 3,753,694 | 3,668,304 | 117,302.94 | 114,634.50 |
| radix-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 750,135 | 664,745 | 750,135 | 664,745 |
| radix-map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,456 | 10,566 | 95,456 | 10,566 |
| radix-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 283,606,670 | 283,521,780 | 2,836.07 | 2,835.22 |
| radix-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,466,571 | 2,381,681 | 77,080.34 | 74,427.53 |
| radix-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 278,907,007 | 278,822,117 | 2,789.07 | 2,788.22 |
| radix-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 276,806,788 | 276,721,898 | 2,768.07 | 2,767.22 |
| radix-map | retained | 100,000 | last | 1 / calls | 1 | 374,562 | 289,672 | 374,562 | 289,672 |
| radix-map | retained | 100,000 | len | 1 / calls | 1 | 95,443 | 10,553 | 95,443 | 10,553 |
| radix-map | retained | 100,000 | longest_prefix_hit | 1 / calls | 1 | 340,191 | 255,301 | 340,191 | 255,301 |
| radix-map | retained | 100,000 | longest_prefix_miss | 1 / calls | 1 | 257,619 | 172,729 | 257,619 | 172,729 |
| radix-map | retained | 100,000 | new_empty | 1 / calls | 1 | 245,140 | 157,865 | 245,140 | 157,865 |
| radix-map | retained | 100,000 | page_first32 | 32 / entries | 1 | 2,468,109 | 2,383,089 | 77,128.41 | 74,471.53 |
| radix-map | retained | 100,000 | page_seek75_next32 | 32 / entries | 1 | 2,913,943 | 2,828,923 | 91,060.72 | 88,403.84 |
| radix-map | retained | 100,000 | populate | 100,000 / entry | 196 | 10,190,321,578 | 10,173,558,068 | 101,903.22 | 101,735.58 |
| radix-map | retained | 100,000 | prefix_iter_group | 256 / entries | 1 | 10,002,872 | 9,917,982 | 39,073.72 | 38,742.12 |
| radix-map | retained | 100,000 | prefix_miss | 1 / calls | 1 | 103,503 | 18,613 | 103,503 | 18,613 |
| radix-map | retained | 100,000 | prefix_page32 | 32 / entries | 1 | 2,653,310 | 2,568,290 | 82,915.94 | 80,259.06 |
| radix-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 542,320 | 456,930 | 542,320 | 456,930 |
| radix-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 749,422 | 664,032 | 749,422 | 664,032 |
| radix-map | retained | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 2,915,949 | 2,831,059 | 91,123.41 | 88,470.59 |
| radix-map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 2,916,914 | 2,831,894 | 91,153.56 | 88,496.69 |
| radix-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 778,017 | 692,627 | 778,017 | 692,627 |
| radix-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 293,488 | 208,098 | 293,488 | 208,098 |
| radix-map | retained | 100,000 | storage | 1 / calls | 1 | 94,514 | 9,624 | 94,514 | 9,624 |
| radix-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 546,680 | 461,290 | 546,680 | 461,290 |
| radix-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 753,038 | 667,648 | 753,038 | 667,648 |
| radix-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 781,667 | 696,277 | 781,667 | 696,277 |
| radix-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 257,774 | 172,384 | 257,774 | 172,384 |
| radix-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 280,506,253 | 280,421,363 | 2,805.06 | 2,804.21 |
| radix-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 276,806,472 | 276,721,582 | 2,768.06 | 2,767.22 |
| radix-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 275,707,008 | 275,622,118 | 2,757.07 | 2,756.22 |
| radix-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 274,706,372 | 274,621,482 | 2,747.06 | 2,746.21 |
| radix-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 8,279,022 | 8,193,282 | 82,790.22 | 81,932.82 |
| radix-map | stable | 100 | clear_step32 | 32 / entries | 1 | 3,040,756 | 2,955,016 | 95,023.62 | 92,344.25 |
| radix-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 103,869 | 18,629 | 103,869 | 18,629 |
| radix-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 102,982 | 17,742 | 102,982 | 17,742 |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 183,087 | 97,975 | 61,029 | 32,658.33 |
| radix-map | stable | 100 | corpus32_longest_prefix | 1 / calls | 1 | 191,878 | 106,382 | 191,878 | 106,382 |
| radix-map | stable | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 508,208 | 422,311 | 19,546.46 | 16,242.73 |
| radix-map | stable | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 481,929 | 396,359 | 24,096.45 | 19,817.95 |
| radix-map | stable | 100 | corpus32_range | 15 / auxiliary entries | 1 | 427,982 | 342,225 | 28,532.13 | 22,815 |
| radix-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 456,027 | 370,787 | 4,560.27 | 3,707.87 |
| radix-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 452,746 | 367,506 | 4,527.46 | 3,675.06 |
| radix-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 370,251 | 284,511 | 370,251 | 284,511 |
| radix-map | stable | 100 | first | 1 / calls | 1 | 125,404 | 40,164 | 125,404 | 40,164 |
| radix-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 402,521 | 317,281 | 12,578.78 | 9,915.03 |
| radix-map | stable | 100 | get_hit_single | 1 / calls | 1 | 103,899 | 18,659 | 103,899 | 18,659 |
| radix-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 305,383 | 220,143 | 9,543.22 | 6,879.47 |
| radix-map | stable | 100 | get_miss_single | 1 / calls | 1 | 102,985 | 17,745 | 102,985 | 17,745 |
| radix-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 363,589 | 277,849 | 363,589 | 277,849 |
| radix-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 1,552,490 | 1,466,750 | 48,515.31 | 45,835.94 |
| radix-map | stable | 100 | insert_new_single | 1 / calls | 1 | 388,517 | 302,777 | 388,517 | 302,777 |
| radix-map | stable | 100 | is_empty | 1 / calls | 1 | 96,320 | 11,094 | 96,320 | 11,094 |
| radix-map | stable | 100 | iter_full | 100 / entries | 1 | 460,674 | 375,434 | 4,606.74 | 3,754.34 |
| radix-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 284,622 | 199,382 | 8,894.44 | 6,230.69 |
| radix-map | stable | 100 | keys_full | 100 / entries | 1 | 456,311 | 371,071 | 4,563.11 | 3,710.71 |
| radix-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 453,786 | 368,546 | 4,537.86 | 3,685.46 |
| radix-map | stable | 100 | last | 1 / calls | 1 | 121,683 | 36,443 | 121,683 | 36,443 |
| radix-map | stable | 100 | len | 1 / calls | 1 | 96,307 | 11,081 | 96,307 | 11,081 |
| radix-map | stable | 100 | longest_prefix_hit | 1 / calls | 1 | 105,406 | 20,166 | 105,406 | 20,166 |
| radix-map | stable | 100 | longest_prefix_miss | 1 / calls | 1 | 102,563 | 17,323 | 102,563 | 17,323 |
| radix-map | stable | 100 | new_empty | 1 / calls | 1 | 407,481 | 319,984 | 407,481 | 319,984 |
| radix-map | stable | 100 | page_first32 | 32 / entries | 1 | 292,351 | 207,100 | 9,135.97 | 6,471.88 |
| radix-map | stable | 100 | page_seek75_next32 | 24 / entries | 1 | 331,494 | 246,243 | 13,812.25 | 10,260.12 |
| radix-map | stable | 100 | populate | 100 / entry | 1 | 2,939,450 | 2,853,379 | 29,394.50 | 28,533.79 |
| radix-map | stable | 100 | prefix_iter_group | 100 / entries | 1 | 599,150 | 513,910 | 5,991.50 | 5,139.10 |
| radix-map | stable | 100 | prefix_miss | 1 / calls | 1 | 140,657 | 55,417 | 140,657 | 55,417 |
| radix-map | stable | 100 | prefix_page32 | 32 / entries | 1 | 331,580 | 246,329 | 10,361.88 | 7,697.78 |
| radix-map | stable | 100 | put_existing_single | 1 / calls | 1 | 362,876 | 277,136 | 362,876 | 277,136 |
| radix-map | stable | 100 | put_new_single | 1 / calls | 1 | 387,804 | 302,064 | 387,804 | 302,064 |
| radix-map | stable | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 367,714 | 282,474 | 14,708.56 | 11,298.96 |
| radix-map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 370,686 | 285,435 | 14,827.44 | 11,417.40 |
| radix-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 397,981 | 312,241 | 397,981 | 312,241 |
| radix-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 199,263 | 113,523 | 199,263 | 113,523 |
| radix-map | stable | 100 | storage | 1 / calls | 1 | 95,498 | 10,272 | 95,498 | 10,272 |
| radix-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 370,238 | 284,498 | 370,238 | 284,498 |
| radix-map | stable | 100 | swap_new_single | 1 / calls | 1 | 392,072 | 306,332 | 392,072 | 306,332 |
| radix-map | stable | 100 | take_hit_single | 1 / calls | 1 | 404,633 | 318,893 | 404,633 | 318,893 |
| radix-map | stable | 100 | take_miss_single | 1 / calls | 1 | 182,672 | 96,932 | 182,672 | 96,932 |
| radix-map | stable | 100 | try_next_full | 100 / entries | 1 | 457,157 | 371,917 | 4,571.57 | 3,719.17 |
| radix-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 453,470 | 368,230 | 4,534.70 | 3,682.30 |
| radix-map | stable | 100 | values_full | 100 / entries | 1 | 453,112 | 367,872 | 4,531.12 | 3,678.72 |
| radix-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 451,270 | 366,030 | 4,512.70 | 3,660.30 |
| radix-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 1,113,614,874 | 1,112,757,474 | 111,361.49 | 111,275.75 |
| radix-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 6,541,550 | 6,455,810 | 204,423.44 | 201,744.06 |
| radix-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 106,610 | 21,387 | 106,610 | 21,387 |
| radix-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 101,691 | 16,434 | 101,691 | 16,434 |
| radix-map | stable | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 183,293 | 98,095 | 61,097.67 | 32,698.33 |
| radix-map | stable | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 271,691 | 186,216 | 271,691 | 186,216 |
| radix-map | stable | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 513,340 | 427,638 | 19,743.85 | 16,447.62 |
| radix-map | stable | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 484,079 | 398,598 | 24,203.95 | 19,929.90 |
| radix-map | stable | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 429,477 | 343,877 | 28,631.80 | 22,925.13 |
| radix-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 29,860,508 | 29,775,268 | 2,986.05 | 2,977.53 |
| radix-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 29,540,427 | 29,455,187 | 2,954.04 | 2,945.52 |
| radix-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 544,303 | 458,563 | 544,303 | 458,563 |
| radix-map | stable | 10,000 | first | 1 / calls | 1 | 137,698 | 52,458 | 137,698 | 52,458 |
| radix-map | stable | 10,000 | get_hit_batch32 | 32 / keys | 1 | 699,187 | 614,065 | 21,849.59 | 19,189.53 |
| radix-map | stable | 10,000 | get_hit_single | 1 / calls | 1 | 107,688 | 22,448 | 107,688 | 22,448 |
| radix-map | stable | 10,000 | get_miss_batch32 | 32 / keys | 1 | 319,862 | 234,750 | 9,995.69 | 7,335.94 |
| radix-map | stable | 10,000 | get_miss_single | 1 / calls | 1 | 101,690 | 16,433 | 101,690 | 16,433 |
| radix-map | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 455,784 | 370,044 | 455,784 | 370,044 |
| radix-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 1,752,924 | 1,666,860 | 54,778.88 | 52,089.38 |
| radix-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 715,990 | 629,762 | 715,990 | 629,762 |
| radix-map | stable | 10,000 | is_empty | 1 / calls | 1 | 96,440 | 11,214 | 96,440 | 11,214 |
| radix-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 28,084,055 | 27,998,815 | 2,808.41 | 2,799.88 |
| radix-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 536,796 | 451,556 | 16,774.88 | 14,111.12 |
| radix-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 27,614,392 | 27,529,152 | 2,761.44 | 2,752.92 |
| radix-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 29,650,367 | 29,565,127 | 2,965.04 | 2,956.51 |
| radix-map | stable | 10,000 | last | 1 / calls | 1 | 111,875 | 26,618 | 111,875 | 26,618 |
| radix-map | stable | 10,000 | len | 1 / calls | 1 | 96,427 | 11,201 | 96,427 | 11,201 |
| radix-map | stable | 10,000 | longest_prefix_hit | 1 / calls | 1 | 108,034 | 22,798 | 108,034 | 22,798 |
| radix-map | stable | 10,000 | longest_prefix_miss | 1 / calls | 1 | 101,266 | 16,009 | 101,266 | 16,009 |
| radix-map | stable | 10,000 | new_empty | 1 / calls | 1 | 407,481 | 319,984 | 407,481 | 319,984 |
| radix-map | stable | 10,000 | page_first32 | 32 / entries | 1 | 544,983 | 459,732 | 17,030.72 | 14,366.62 |
| radix-map | stable | 10,000 | page_seek75_next32 | 32 / entries | 1 | 625,953 | 540,702 | 19,561.03 | 16,896.94 |
| radix-map | stable | 10,000 | populate | 10,000 / entry | 20 | 557,304,217 | 555,589,421 | 55,730.42 | 55,558.94 |
| radix-map | stable | 10,000 | prefix_iter_group | 256 / entries | 1 | 2,143,507 | 2,058,267 | 8,373.07 | 8,040.11 |
| radix-map | stable | 10,000 | prefix_miss | 1 / calls | 1 | 117,180 | 31,923 | 117,180 | 31,923 |
| radix-map | stable | 10,000 | prefix_page32 | 32 / entries | 1 | 518,746 | 433,495 | 16,210.81 | 13,546.72 |
| radix-map | stable | 10,000 | put_existing_single | 1 / calls | 1 | 455,071 | 369,331 | 455,071 | 369,331 |
| radix-map | stable | 10,000 | put_new_single | 1 / calls | 1 | 715,277 | 629,049 | 715,277 | 629,049 |
| radix-map | stable | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 670,507 | 585,267 | 20,953.34 | 18,289.59 |
| radix-map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 672,678 | 587,427 | 21,021.19 | 18,357.09 |
| radix-map | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 750,925 | 665,185 | 750,925 | 665,185 |
| radix-map | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 190,465 | 104,708 | 190,465 | 104,708 |
| radix-map | stable | 10,000 | storage | 1 / calls | 1 | 95,498 | 10,272 | 95,498 | 10,272 |
| radix-map | stable | 10,000 | swap_existing_single | 1 / calls | 1 | 544,290 | 458,550 | 544,290 | 458,550 |
| radix-map | stable | 10,000 | swap_new_single | 1 / calls | 1 | 720,031 | 633,803 | 720,031 | 633,803 |
| radix-map | stable | 10,000 | take_hit_single | 1 / calls | 1 | 759,434 | 673,694 | 759,434 | 673,694 |
| radix-map | stable | 10,000 | take_miss_single | 1 / calls | 1 | 181,377 | 95,620 | 181,377 | 95,620 |
| radix-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 27,773,638 | 27,688,398 | 2,777.36 | 2,768.84 |
| radix-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 29,650,051 | 29,564,811 | 2,965.01 | 2,956.48 |
| radix-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 27,294,393 | 27,209,153 | 2,729.44 | 2,720.92 |
| radix-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 29,439,951 | 29,354,711 | 2,944.00 | 2,935.47 |
| radix-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 17,810,455,517 | 17,802,052,997 | 178,104.56 | 178,020.53 |
| radix-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 10,942,853 | 10,857,113 | 341,964.16 | 339,284.78 |
| radix-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 108,104 | 22,881 | 108,104 | 22,881 |
| radix-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 107,217 | 21,994 | 107,217 | 21,994 |
| radix-map | stable | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 183,293 | 98,095 | 61,097.67 | 32,698.33 |
| radix-map | stable | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 271,691 | 186,216 | 271,691 | 186,216 |
| radix-map | stable | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 593,322 | 507,620 | 22,820.08 | 19,523.85 |
| radix-map | stable | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 564,061 | 478,580 | 28,203.05 | 23,929 |
| radix-map | stable | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 509,468 | 423,868 | 33,964.53 | 28,257.87 |
| radix-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 296,633,301 | 296,548,061 | 2,966.33 | 2,965.48 |
| radix-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 293,433,220 | 293,347,980 | 2,934.33 | 2,933.48 |
| radix-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 564,211 | 478,471 | 564,211 | 478,471 |
| radix-map | stable | 100,000 | first | 1 / calls | 1 | 154,439 | 69,199 | 154,439 | 69,199 |
| radix-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 614,714 | 529,592 | 19,209.81 | 16,549.75 |
| radix-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 107,895 | 22,655 | 107,895 | 22,655 |
| radix-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 659,824 | 574,702 | 20,619.50 | 17,959.44 |
| radix-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 106,981 | 21,741 | 106,981 | 21,741 |
| radix-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 473,443 | 387,703 | 473,443 | 387,703 |
| radix-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 3,909,608 | 3,823,986 | 122,175.25 | 119,499.56 |
| radix-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 840,862 | 755,122 | 840,862 | 755,122 |
| radix-map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,440 | 11,214 | 96,440 | 11,214 |
| radix-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 301,333,042 | 301,247,802 | 3,013.33 | 3,012.48 |
| radix-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 320,635 | 235,395 | 10,019.84 | 7,356.09 |
| radix-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 296,633,379 | 296,548,139 | 2,966.33 | 2,965.48 |
| radix-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 294,533,160 | 294,447,920 | 2,945.33 | 2,944.48 |
| radix-map | stable | 100,000 | last | 1 / calls | 1 | 143,666 | 58,426 | 143,666 | 58,426 |
| radix-map | stable | 100,000 | len | 1 / calls | 1 | 96,427 | 11,201 | 96,427 | 11,201 |
| radix-map | stable | 100,000 | longest_prefix_hit | 1 / calls | 1 | 109,530 | 24,294 | 109,530 | 24,294 |
| radix-map | stable | 100,000 | longest_prefix_miss | 1 / calls | 1 | 106,798 | 21,562 | 106,798 | 21,562 |
| radix-map | stable | 100,000 | new_empty | 1 / calls | 1 | 407,481 | 319,984 | 407,481 | 319,984 |
| radix-map | stable | 100,000 | page_first32 | 32 / entries | 1 | 322,173 | 236,803 | 10,067.91 | 7,400.09 |
| radix-map | stable | 100,000 | page_seek75_next32 | 32 / entries | 1 | 532,364 | 446,994 | 16,636.38 | 13,968.56 |
| radix-map | stable | 100,000 | populate | 100,000 / entry | 196 | 11,053,497,769 | 11,036,690,939 | 110,534.98 | 110,366.91 |
| radix-map | stable | 100,000 | prefix_iter_group | 256 / entries | 1 | 2,532,538 | 2,447,298 | 9,892.73 | 9,559.76 |
| radix-map | stable | 100,000 | prefix_miss | 1 / calls | 1 | 104,687 | 19,461 | 104,687 | 19,461 |
| radix-map | stable | 100,000 | prefix_page32 | 32 / entries | 1 | 427,140 | 341,770 | 13,348.12 | 10,680.31 |
| radix-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 472,730 | 386,990 | 472,730 | 386,990 |
| radix-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 840,149 | 754,409 | 840,149 | 754,409 |
| radix-map | stable | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 607,190 | 521,950 | 18,974.69 | 16,310.94 |
| radix-map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 615,376 | 530,006 | 19,230.50 | 16,562.69 |
| radix-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 794,132 | 708,392 | 794,132 | 708,392 |
| radix-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 223,829 | 138,089 | 223,829 | 138,089 |
| radix-map | stable | 100,000 | storage | 1 / calls | 1 | 95,498 | 10,272 | 95,498 | 10,272 |
| radix-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 564,198 | 478,458 | 564,198 | 478,458 |
| radix-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 850,531 | 764,791 | 850,531 | 764,791 |
| radix-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 804,890 | 719,150 | 804,890 | 719,150 |
| radix-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 188,115 | 102,375 | 188,115 | 102,375 |
| radix-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 298,232,625 | 298,147,385 | 2,982.33 | 2,981.47 |
| radix-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 294,532,844 | 294,447,604 | 2,945.33 | 2,944.48 |
| radix-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 293,433,380 | 293,348,140 | 2,934.33 | 2,933.48 |
| radix-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 292,432,744 | 292,347,504 | 2,924.33 | 2,923.48 |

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
- Archived raw-file SHA-256: `86fa93bc75f0aa14bfd08b6a7f773fb515ec6bbee3b1566012ae1fb3fbf881ad` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [radix-map-retained](artifacts/radix-map-retained.wasm) | 1,075,336 | `16d91fa2be4fd18e81250f389ea1c349a644535b41f0c1cc1eac6dafa2fbbd2c` |
| [radix-map-stable](artifacts/radix-map-stable.wasm) | 1,075,389 | `dcf0ccd00071f14dd5fbbeb761c0447b276c6818f0f00063c97652a428dfe1be` |
