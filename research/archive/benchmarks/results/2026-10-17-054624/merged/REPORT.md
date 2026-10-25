# cdk-rsx collection API benchmark — 2026-10-17 05:47:10 UTC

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
| radix-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 7,177,500 | 7,091,726 | 71,775 | 70,917.26 |
| radix-map | retained | 100 | clear_step32 | 32 / entries | 1 | 2,682,052 | 2,596,662 | 83,814.12 | 81,145.69 |
| radix-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 177,209 | 92,319 | 177,209 | 92,319 |
| radix-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 176,482 | 91,592 | 176,482 | 91,592 |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 181,186 | 96,296 | 60,395.33 | 32,098.67 |
| radix-map | retained | 100 | corpus32_longest_prefix | 1 / calls | 1 | 187,117 | 101,843 | 187,117 | 101,843 |
| radix-map | retained | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 411,020 | 325,666 | 15,808.46 | 12,525.62 |
| radix-map | retained | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 387,722 | 302,269 | 19,386.10 | 15,113.45 |
| radix-map | retained | 100 | corpus32_range | 15 / auxiliary entries | 1 | 335,612 | 250,123 | 22,374.13 | 16,674.87 |
| radix-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 433,523 | 348,633 | 4,335.23 | 3,486.33 |
| radix-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 359,142 | 274,252 | 3,591.42 | 2,742.52 |
| radix-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 359,251 | 273,861 | 359,251 | 273,861 |
| radix-map | retained | 100 | first | 1 / calls | 1 | 198,740 | 113,850 | 198,740 | 113,850 |
| radix-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 254,531 | 169,641 | 7,954.09 | 5,301.28 |
| radix-map | retained | 100 | get_hit_single | 1 / calls | 1 | 177,235 | 92,345 | 177,235 | 92,345 |
| radix-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 230,403 | 145,513 | 7,200.09 | 4,547.28 |
| radix-map | retained | 100 | get_miss_single | 1 / calls | 1 | 176,481 | 91,591 | 176,481 | 91,591 |
| radix-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 357,147 | 271,757 | 357,147 | 271,757 |
| radix-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,510,004 | 1,424,614 | 47,187.62 | 44,519.19 |
| radix-map | retained | 100 | insert_new_single | 1 / calls | 1 | 383,877 | 298,487 | 383,877 | 298,487 |
| radix-map | retained | 100 | is_empty | 1 / calls | 1 | 95,336 | 10,446 | 95,336 | 10,446 |
| radix-map | retained | 100 | iter_full | 100 / entries | 1 | 438,170 | 353,280 | 4,381.70 | 3,532.80 |
| radix-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 272,998 | 188,108 | 8,531.19 | 5,878.38 |
| radix-map | retained | 100 | keys_full | 100 / entries | 1 | 433,807 | 348,917 | 4,338.07 | 3,489.17 |
| radix-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 431,282 | 346,392 | 4,312.82 | 3,463.92 |
| radix-map | retained | 100 | last | 1 / calls | 1 | 195,019 | 110,129 | 195,019 | 110,129 |
| radix-map | retained | 100 | len | 1 / calls | 1 | 95,323 | 10,433 | 95,323 | 10,433 |
| radix-map | retained | 100 | longest_prefix_hit | 1 / calls | 1 | 178,742 | 93,852 | 178,742 | 93,852 |
| radix-map | retained | 100 | longest_prefix_miss | 1 / calls | 1 | 176,059 | 91,169 | 176,059 | 91,169 |
| radix-map | retained | 100 | new_empty | 1 / calls | 1 | 244,843 | 157,568 | 244,843 | 157,568 |
| radix-map | retained | 100 | page_first32 | 32 / entries | 1 | 280,716 | 195,826 | 8,772.38 | 6,119.56 |
| radix-map | retained | 100 | page_seek75_next32 | 24 / entries | 1 | 321,445 | 236,555 | 13,393.54 | 9,856.46 |
| radix-map | retained | 100 | populate | 100 / entry | 1 | 2,918,253 | 2,832,640 | 29,182.53 | 28,326.40 |
| radix-map | retained | 100 | prefix_iter_group | 100 / entries | 1 | 554,790 | 469,900 | 5,547.90 | 4,699 |
| radix-map | retained | 100 | prefix_miss | 1 / calls | 1 | 214,624 | 129,734 | 214,624 | 129,734 |
| radix-map | retained | 100 | prefix_page32 | 32 / entries | 1 | 320,385 | 235,495 | 10,012.03 | 7,359.22 |
| radix-map | retained | 100 | put_existing_single | 1 / calls | 1 | 356,434 | 271,044 | 356,434 | 271,044 |
| radix-map | retained | 100 | put_new_single | 1 / calls | 1 | 383,164 | 297,774 | 383,164 | 297,774 |
| radix-map | retained | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 357,338 | 272,448 | 14,293.52 | 10,897.92 |
| radix-map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 360,496 | 275,606 | 14,419.84 | 11,024.24 |
| radix-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 387,921 | 302,531 | 387,921 | 302,531 |
| radix-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 192,572 | 107,182 | 192,572 | 107,182 |
| radix-map | retained | 100 | storage | 1 / calls | 1 | 94,514 | 9,624 | 94,514 | 9,624 |
| radix-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 359,238 | 273,848 | 359,238 | 273,848 |
| radix-map | retained | 100 | swap_new_single | 1 / calls | 1 | 385,224 | 299,834 | 385,224 | 299,834 |
| radix-map | retained | 100 | take_hit_single | 1 / calls | 1 | 390,015 | 304,625 | 390,015 | 304,625 |
| radix-map | retained | 100 | take_miss_single | 1 / calls | 1 | 175,980 | 90,590 | 175,980 | 90,590 |
| radix-map | retained | 100 | try_next_full | 100 / entries | 1 | 434,653 | 349,763 | 4,346.53 | 3,497.63 |
| radix-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 430,966 | 346,076 | 4,309.66 | 3,460.76 |
| radix-map | retained | 100 | values_full | 100 / entries | 1 | 359,508 | 274,618 | 3,595.08 | 2,746.18 |
| radix-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 358,066 | 273,176 | 3,580.66 | 2,731.76 |
| radix-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 875,149,028 | 874,291,288 | 87,514.90 | 87,429.13 |
| radix-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 5,410,551 | 5,325,161 | 169,079.72 | 166,411.28 |
| radix-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 258,157 | 173,267 | 258,157 | 173,267 |
| radix-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 97,562 | 12,672 | 97,562 | 12,672 |
| radix-map | retained | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 181,186 | 96,296 | 60,395.33 | 32,098.67 |
| radix-map | retained | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 186,934 | 101,681 | 186,934 | 101,681 |
| radix-map | retained | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 411,895 | 326,387 | 15,842.12 | 12,553.35 |
| radix-map | retained | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 387,534 | 302,026 | 19,376.70 | 15,101.30 |
| radix-map | retained | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 335,177 | 250,048 | 22,345.13 | 16,669.87 |
| radix-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 28,003,526 | 27,918,636 | 2,800.35 | 2,791.86 |
| radix-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 18,327,085 | 18,242,195 | 1,832.71 | 1,824.22 |
| radix-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 449,612 | 364,222 | 449,612 | 364,222 |
| radix-map | retained | 10,000 | first | 1 / calls | 1 | 288,270 | 203,380 | 288,270 | 203,380 |
| radix-map | retained | 10,000 | get_hit_batch32 | 32 / keys | 1 | 1,165,913 | 1,081,023 | 36,434.78 | 33,781.97 |
| radix-map | retained | 10,000 | get_hit_single | 1 / calls | 1 | 258,183 | 173,293 | 258,183 | 173,293 |
| radix-map | retained | 10,000 | get_miss_batch32 | 32 / keys | 1 | 185,844 | 100,954 | 5,807.62 | 3,154.81 |
| radix-map | retained | 10,000 | get_miss_single | 1 / calls | 1 | 97,561 | 12,671 | 97,561 | 12,671 |
| radix-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 446,560 | 361,170 | 446,560 | 361,170 |
| radix-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 1,274,743 | 1,188,975 | 39,835.72 | 37,155.47 |
| radix-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 547,372 | 461,511 | 547,372 | 461,511 |
| radix-map | retained | 10,000 | is_empty | 1 / calls | 1 | 95,456 | 10,566 | 95,456 | 10,566 |
| radix-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 26,227,073 | 26,142,183 | 2,622.71 | 2,614.22 |
| radix-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,162,408 | 1,077,518 | 36,325.25 | 33,672.44 |
| radix-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 25,757,410 | 25,672,520 | 2,575.74 | 2,567.25 |
| radix-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 27,793,385 | 27,708,495 | 2,779.34 | 2,770.85 |
| radix-map | retained | 10,000 | last | 1 / calls | 1 | 187,617 | 102,727 | 187,617 | 102,727 |
| radix-map | retained | 10,000 | len | 1 / calls | 1 | 95,443 | 10,553 | 95,443 | 10,553 |
| radix-map | retained | 10,000 | longest_prefix_hit | 1 / calls | 1 | 259,581 | 174,691 | 259,581 | 174,691 |
| radix-map | retained | 10,000 | longest_prefix_miss | 1 / calls | 1 | 97,141 | 12,251 | 97,141 | 12,251 |
| radix-map | retained | 10,000 | new_empty | 1 / calls | 1 | 244,843 | 157,568 | 244,843 | 157,568 |
| radix-map | retained | 10,000 | page_first32 | 32 / entries | 1 | 1,171,107 | 1,086,087 | 36,597.09 | 33,940.22 |
| radix-map | retained | 10,000 | page_seek75_next32 | 32 / entries | 1 | 1,170,866 | 1,085,846 | 36,589.56 | 33,932.69 |
| radix-map | retained | 10,000 | populate | 10,000 / entry | 20 | 416,238,030 | 414,528,097 | 41,623.80 | 41,452.81 |
| radix-map | retained | 10,000 | prefix_iter_group | 256 / entries | 1 | 2,093,461 | 2,008,571 | 8,177.58 | 7,845.98 |
| radix-map | retained | 10,000 | prefix_miss | 1 / calls | 1 | 113,386 | 28,496 | 113,386 | 28,496 |
| radix-map | retained | 10,000 | prefix_page32 | 32 / entries | 1 | 1,223,754 | 1,138,734 | 38,242.31 | 35,585.44 |
| radix-map | retained | 10,000 | put_existing_single | 1 / calls | 1 | 445,847 | 360,457 | 445,847 | 360,457 |
| radix-map | retained | 10,000 | put_new_single | 1 / calls | 1 | 546,659 | 460,798 | 546,659 | 460,798 |
| radix-map | retained | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 1,216,315 | 1,131,425 | 38,009.84 | 35,357.03 |
| radix-map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 1,217,026 | 1,132,006 | 38,032.06 | 35,375.19 |
| radix-map | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 567,130 | 481,740 | 567,130 | 481,740 |
| radix-map | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 106,216 | 20,826 | 106,216 | 20,826 |
| radix-map | retained | 10,000 | storage | 1 / calls | 1 | 94,514 | 9,624 | 94,514 | 9,624 |
| radix-map | retained | 10,000 | swap_existing_single | 1 / calls | 1 | 449,599 | 364,209 | 449,599 | 364,209 |
| radix-map | retained | 10,000 | swap_new_single | 1 / calls | 1 | 549,799 | 463,938 | 549,799 | 463,938 |
| radix-map | retained | 10,000 | take_hit_single | 1 / calls | 1 | 570,172 | 484,782 | 570,172 | 484,782 |
| radix-map | retained | 10,000 | take_miss_single | 1 / calls | 1 | 97,060 | 11,670 | 97,060 | 11,670 |
| radix-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 25,916,656 | 25,831,766 | 2,591.67 | 2,583.18 |
| radix-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 27,793,069 | 27,708,179 | 2,779.31 | 2,770.82 |
| radix-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 18,327,451 | 18,242,561 | 1,832.75 | 1,824.26 |
| radix-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 18,266,609 | 18,181,719 | 1,826.66 | 1,818.17 |
| radix-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 13,282,690,377 | 13,274,284,525 | 132,826.90 | 132,742.85 |
| radix-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 8,974,968 | 8,889,578 | 280,467.75 | 277,799.31 |
| radix-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 338,765 | 253,875 | 338,765 | 253,875 |
| radix-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 258,038 | 173,148 | 258,038 | 173,148 |
| radix-map | retained | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 181,186 | 96,296 | 60,395.33 | 32,098.67 |
| radix-map | retained | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 186,934 | 101,681 | 186,934 | 101,681 |
| radix-map | retained | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 411,895 | 326,387 | 15,842.12 | 12,553.35 |
| radix-map | retained | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 387,534 | 302,026 | 19,376.70 | 15,101.30 |
| radix-map | retained | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 335,177 | 250,048 | 22,345.13 | 16,669.87 |
| radix-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 278,906,929 | 278,822,039 | 2,789.07 | 2,788.22 |
| radix-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 182,107,241 | 182,022,351 | 1,821.07 | 1,820.22 |
| radix-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 546,823 | 461,433 | 546,823 | 461,433 |
| radix-map | retained | 100,000 | first | 1 / calls | 1 | 385,335 | 300,445 | 385,335 | 300,445 |
| radix-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 4,065,204 | 3,980,314 | 127,037.62 | 124,384.81 |
| radix-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 338,791 | 253,901 | 338,791 | 253,901 |
| radix-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 361,076 | 276,186 | 11,283.62 | 8,630.81 |
| radix-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 258,037 | 173,147 | 258,037 | 173,147 |
| radix-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 543,163 | 457,773 | 543,163 | 457,773 |
| radix-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 2,817,783 | 2,732,393 | 88,055.72 | 85,387.28 |
| radix-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 643,652 | 558,262 | 643,652 | 558,262 |
| radix-map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,456 | 10,566 | 95,456 | 10,566 |
| radix-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 283,606,670 | 283,521,780 | 2,836.07 | 2,835.22 |
| radix-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,466,571 | 2,381,681 | 77,080.34 | 74,427.53 |
| radix-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 278,907,007 | 278,822,117 | 2,789.07 | 2,788.22 |
| radix-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 276,806,788 | 276,721,898 | 2,768.07 | 2,767.22 |
| radix-map | retained | 100,000 | last | 1 / calls | 1 | 374,562 | 289,672 | 374,562 | 289,672 |
| radix-map | retained | 100,000 | len | 1 / calls | 1 | 95,443 | 10,553 | 95,443 | 10,553 |
| radix-map | retained | 100,000 | longest_prefix_hit | 1 / calls | 1 | 340,191 | 255,301 | 340,191 | 255,301 |
| radix-map | retained | 100,000 | longest_prefix_miss | 1 / calls | 1 | 257,619 | 172,729 | 257,619 | 172,729 |
| radix-map | retained | 100,000 | new_empty | 1 / calls | 1 | 244,843 | 157,568 | 244,843 | 157,568 |
| radix-map | retained | 100,000 | page_first32 | 32 / entries | 1 | 2,468,109 | 2,383,089 | 77,128.41 | 74,471.53 |
| radix-map | retained | 100,000 | page_seek75_next32 | 32 / entries | 1 | 2,913,943 | 2,828,923 | 91,060.72 | 88,403.84 |
| radix-map | retained | 100,000 | populate | 100,000 / entry | 196 | 7,095,653,397 | 7,078,889,887 | 70,956.53 | 70,788.90 |
| radix-map | retained | 100,000 | prefix_iter_group | 256 / entries | 1 | 10,002,872 | 9,917,982 | 39,073.72 | 38,742.12 |
| radix-map | retained | 100,000 | prefix_miss | 1 / calls | 1 | 103,503 | 18,613 | 103,503 | 18,613 |
| radix-map | retained | 100,000 | prefix_page32 | 32 / entries | 1 | 2,653,310 | 2,568,290 | 82,915.94 | 80,259.06 |
| radix-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 542,450 | 457,060 | 542,450 | 457,060 |
| radix-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 642,939 | 557,549 | 642,939 | 557,549 |
| radix-map | retained | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 2,915,949 | 2,831,059 | 91,123.41 | 88,470.59 |
| radix-map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 2,916,914 | 2,831,894 | 91,153.56 | 88,496.69 |
| radix-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 664,642 | 579,252 | 664,642 | 579,252 |
| radix-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 293,539 | 208,149 | 293,539 | 208,149 |
| radix-map | retained | 100,000 | storage | 1 / calls | 1 | 94,514 | 9,624 | 94,514 | 9,624 |
| radix-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 546,810 | 461,420 | 546,810 | 461,420 |
| radix-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 646,555 | 561,165 | 646,555 | 561,165 |
| radix-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 668,292 | 582,902 | 668,292 | 582,902 |
| radix-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 257,536 | 172,146 | 257,536 | 172,146 |
| radix-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 280,506,253 | 280,421,363 | 2,805.06 | 2,804.21 |
| radix-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 276,806,472 | 276,721,582 | 2,768.06 | 2,767.22 |
| radix-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 182,107,401 | 182,022,511 | 1,821.07 | 1,820.23 |
| radix-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 181,506,765 | 181,421,875 | 1,815.07 | 1,814.22 |
| radix-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 8,259,034 | 8,172,910 | 82,590.34 | 81,729.10 |
| radix-map | stable | 100 | clear_step32 | 32 / entries | 1 | 3,035,070 | 2,949,330 | 94,845.94 | 92,166.56 |
| radix-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 103,869 | 18,629 | 103,869 | 18,629 |
| radix-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 102,982 | 17,742 | 102,982 | 17,742 |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 183,087 | 97,975 | 61,029 | 32,658.33 |
| radix-map | stable | 100 | corpus32_longest_prefix | 1 / calls | 1 | 191,878 | 106,382 | 191,878 | 106,382 |
| radix-map | stable | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 508,208 | 422,311 | 19,546.46 | 16,242.73 |
| radix-map | stable | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 481,929 | 396,359 | 24,096.45 | 19,817.95 |
| radix-map | stable | 100 | corpus32_range | 15 / auxiliary entries | 1 | 427,982 | 342,225 | 28,532.13 | 22,815 |
| radix-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 456,027 | 370,787 | 4,560.27 | 3,707.87 |
| radix-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 381,646 | 296,406 | 3,816.46 | 2,964.06 |
| radix-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 370,564 | 284,824 | 370,564 | 284,824 |
| radix-map | stable | 100 | first | 1 / calls | 1 | 125,404 | 40,164 | 125,404 | 40,164 |
| radix-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 402,521 | 317,281 | 12,578.78 | 9,915.03 |
| radix-map | stable | 100 | get_hit_single | 1 / calls | 1 | 103,899 | 18,659 | 103,899 | 18,659 |
| radix-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 305,383 | 220,143 | 9,543.22 | 6,879.47 |
| radix-map | stable | 100 | get_miss_single | 1 / calls | 1 | 102,985 | 17,745 | 102,985 | 17,745 |
| radix-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 363,902 | 278,162 | 363,902 | 278,162 |
| radix-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 1,562,649 | 1,476,909 | 48,832.78 | 46,153.41 |
| radix-map | stable | 100 | insert_new_single | 1 / calls | 1 | 388,832 | 303,092 | 388,832 | 303,092 |
| radix-map | stable | 100 | is_empty | 1 / calls | 1 | 96,320 | 11,094 | 96,320 | 11,094 |
| radix-map | stable | 100 | iter_full | 100 / entries | 1 | 460,674 | 375,434 | 4,606.74 | 3,754.34 |
| radix-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 284,622 | 199,382 | 8,894.44 | 6,230.69 |
| radix-map | stable | 100 | keys_full | 100 / entries | 1 | 456,311 | 371,071 | 4,563.11 | 3,710.71 |
| radix-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 453,786 | 368,546 | 4,537.86 | 3,685.46 |
| radix-map | stable | 100 | last | 1 / calls | 1 | 121,683 | 36,443 | 121,683 | 36,443 |
| radix-map | stable | 100 | len | 1 / calls | 1 | 96,307 | 11,081 | 96,307 | 11,081 |
| radix-map | stable | 100 | longest_prefix_hit | 1 / calls | 1 | 105,406 | 20,166 | 105,406 | 20,166 |
| radix-map | stable | 100 | longest_prefix_miss | 1 / calls | 1 | 102,563 | 17,323 | 102,563 | 17,323 |
| radix-map | stable | 100 | new_empty | 1 / calls | 1 | 406,113 | 318,502 | 406,113 | 318,502 |
| radix-map | stable | 100 | page_first32 | 32 / entries | 1 | 292,351 | 207,100 | 9,135.97 | 6,471.88 |
| radix-map | stable | 100 | page_seek75_next32 | 24 / entries | 1 | 331,494 | 246,243 | 13,812.25 | 10,260.12 |
| radix-map | stable | 100 | populate | 100 / entry | 1 | 2,967,949 | 2,881,878 | 29,679.49 | 28,818.78 |
| radix-map | stable | 100 | prefix_iter_group | 100 / entries | 1 | 599,150 | 513,910 | 5,991.50 | 5,139.10 |
| radix-map | stable | 100 | prefix_miss | 1 / calls | 1 | 140,657 | 55,417 | 140,657 | 55,417 |
| radix-map | stable | 100 | prefix_page32 | 32 / entries | 1 | 331,580 | 246,329 | 10,361.88 | 7,697.78 |
| radix-map | stable | 100 | put_existing_single | 1 / calls | 1 | 363,189 | 277,449 | 363,189 | 277,449 |
| radix-map | stable | 100 | put_new_single | 1 / calls | 1 | 388,119 | 302,379 | 388,119 | 302,379 |
| radix-map | stable | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 367,714 | 282,474 | 14,708.56 | 11,298.96 |
| radix-map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 370,686 | 285,435 | 14,827.44 | 11,417.40 |
| radix-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 398,588 | 312,848 | 398,588 | 312,848 |
| radix-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 119,260 | 33,520 | 119,260 | 33,520 |
| radix-map | stable | 100 | storage | 1 / calls | 1 | 95,498 | 10,272 | 95,498 | 10,272 |
| radix-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 370,551 | 284,811 | 370,551 | 284,811 |
| radix-map | stable | 100 | swap_new_single | 1 / calls | 1 | 392,387 | 306,647 | 392,387 | 306,647 |
| radix-map | stable | 100 | take_hit_single | 1 / calls | 1 | 405,240 | 319,500 | 405,240 | 319,500 |
| radix-map | stable | 100 | take_miss_single | 1 / calls | 1 | 102,668 | 16,928 | 102,668 | 16,928 |
| radix-map | stable | 100 | try_next_full | 100 / entries | 1 | 457,157 | 371,917 | 4,571.57 | 3,719.17 |
| radix-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 453,470 | 368,230 | 4,534.70 | 3,682.30 |
| radix-map | stable | 100 | values_full | 100 / entries | 1 | 382,012 | 296,772 | 3,820.12 | 2,967.72 |
| radix-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 380,570 | 295,330 | 3,805.70 | 2,953.30 |
| radix-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 1,016,998,508 | 1,016,137,268 | 101,699.85 | 101,613.73 |
| radix-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 6,176,344 | 6,090,604 | 193,010.75 | 190,331.38 |
| radix-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 106,610 | 21,387 | 106,610 | 21,387 |
| radix-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 101,691 | 16,434 | 101,691 | 16,434 |
| radix-map | stable | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 183,293 | 98,095 | 61,097.67 | 32,698.33 |
| radix-map | stable | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 271,691 | 186,216 | 271,691 | 186,216 |
| radix-map | stable | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 513,340 | 427,638 | 19,743.85 | 16,447.62 |
| radix-map | stable | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 484,079 | 398,598 | 24,203.95 | 19,929.90 |
| radix-map | stable | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 429,477 | 343,877 | 28,631.80 | 22,925.13 |
| radix-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 29,860,508 | 29,775,268 | 2,986.05 | 2,977.53 |
| radix-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 20,184,067 | 20,098,827 | 2,018.41 | 2,009.88 |
| radix-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 544,644 | 458,904 | 544,644 | 458,904 |
| radix-map | stable | 10,000 | first | 1 / calls | 1 | 137,698 | 52,458 | 137,698 | 52,458 |
| radix-map | stable | 10,000 | get_hit_batch32 | 32 / keys | 1 | 699,187 | 614,065 | 21,849.59 | 19,189.53 |
| radix-map | stable | 10,000 | get_hit_single | 1 / calls | 1 | 107,688 | 22,448 | 107,688 | 22,448 |
| radix-map | stable | 10,000 | get_miss_batch32 | 32 / keys | 1 | 319,862 | 234,750 | 9,995.69 | 7,335.94 |
| radix-map | stable | 10,000 | get_miss_single | 1 / calls | 1 | 101,690 | 16,433 | 101,690 | 16,433 |
| radix-map | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 376,125 | 290,385 | 376,125 | 290,385 |
| radix-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 1,440,293 | 1,354,229 | 45,009.16 | 42,319.66 |
| radix-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 707,580 | 621,352 | 707,580 | 621,352 |
| radix-map | stable | 10,000 | is_empty | 1 / calls | 1 | 96,440 | 11,214 | 96,440 | 11,214 |
| radix-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 28,084,055 | 27,998,815 | 2,808.41 | 2,799.88 |
| radix-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 536,796 | 451,556 | 16,774.88 | 14,111.12 |
| radix-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 27,614,392 | 27,529,152 | 2,761.44 | 2,752.92 |
| radix-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 29,650,367 | 29,565,127 | 2,965.04 | 2,956.51 |
| radix-map | stable | 10,000 | last | 1 / calls | 1 | 111,875 | 26,618 | 111,875 | 26,618 |
| radix-map | stable | 10,000 | len | 1 / calls | 1 | 96,427 | 11,201 | 96,427 | 11,201 |
| radix-map | stable | 10,000 | longest_prefix_hit | 1 / calls | 1 | 108,034 | 22,798 | 108,034 | 22,798 |
| radix-map | stable | 10,000 | longest_prefix_miss | 1 / calls | 1 | 101,266 | 16,009 | 101,266 | 16,009 |
| radix-map | stable | 10,000 | new_empty | 1 / calls | 1 | 406,117 | 318,506 | 406,117 | 318,506 |
| radix-map | stable | 10,000 | page_first32 | 32 / entries | 1 | 544,983 | 459,732 | 17,030.72 | 14,366.62 |
| radix-map | stable | 10,000 | page_seek75_next32 | 32 / entries | 1 | 625,953 | 540,702 | 19,561.03 | 16,896.94 |
| radix-map | stable | 10,000 | populate | 10,000 / entry | 20 | 451,515,706 | 449,800,910 | 45,151.57 | 44,980.09 |
| radix-map | stable | 10,000 | prefix_iter_group | 256 / entries | 1 | 2,143,507 | 2,058,267 | 8,373.07 | 8,040.11 |
| radix-map | stable | 10,000 | prefix_miss | 1 / calls | 1 | 117,180 | 31,923 | 117,180 | 31,923 |
| radix-map | stable | 10,000 | prefix_page32 | 32 / entries | 1 | 518,746 | 433,495 | 16,210.81 | 13,546.72 |
| radix-map | stable | 10,000 | put_existing_single | 1 / calls | 1 | 375,412 | 289,672 | 375,412 | 289,672 |
| radix-map | stable | 10,000 | put_new_single | 1 / calls | 1 | 706,867 | 620,639 | 706,867 | 620,639 |
| radix-map | stable | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 670,507 | 585,267 | 20,953.34 | 18,289.59 |
| radix-map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 672,678 | 587,427 | 21,021.19 | 18,357.09 |
| radix-map | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 740,283 | 654,543 | 740,283 | 654,543 |
| radix-map | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 110,498 | 24,741 | 110,498 | 24,741 |
| radix-map | stable | 10,000 | storage | 1 / calls | 1 | 95,498 | 10,272 | 95,498 | 10,272 |
| radix-map | stable | 10,000 | swap_existing_single | 1 / calls | 1 | 544,631 | 458,891 | 544,631 | 458,891 |
| radix-map | stable | 10,000 | swap_new_single | 1 / calls | 1 | 711,621 | 625,393 | 711,621 | 625,393 |
| radix-map | stable | 10,000 | take_hit_single | 1 / calls | 1 | 748,792 | 663,052 | 748,792 | 663,052 |
| radix-map | stable | 10,000 | take_miss_single | 1 / calls | 1 | 101,373 | 15,616 | 101,373 | 15,616 |
| radix-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 27,773,638 | 27,688,398 | 2,777.36 | 2,768.84 |
| radix-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 29,650,051 | 29,564,811 | 2,965.01 | 2,956.48 |
| radix-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 20,184,433 | 20,099,193 | 2,018.44 | 2,009.92 |
| radix-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 20,123,591 | 20,038,351 | 2,012.36 | 2,003.84 |
| radix-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 14,986,218,661 | 14,977,778,509 | 149,862.19 | 149,777.79 |
| radix-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 9,781,192 | 9,695,452 | 305,662.25 | 302,982.88 |
| radix-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 108,104 | 22,881 | 108,104 | 22,881 |
| radix-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 107,217 | 21,994 | 107,217 | 21,994 |
| radix-map | stable | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 183,293 | 98,095 | 61,097.67 | 32,698.33 |
| radix-map | stable | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 271,691 | 186,216 | 271,691 | 186,216 |
| radix-map | stable | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 593,322 | 507,620 | 22,820.08 | 19,523.85 |
| radix-map | stable | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 564,061 | 478,580 | 28,203.05 | 23,929 |
| radix-map | stable | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 509,468 | 423,868 | 33,964.53 | 28,257.87 |
| radix-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 296,633,301 | 296,548,061 | 2,966.33 | 2,965.48 |
| radix-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 199,833,613 | 199,748,373 | 1,998.34 | 1,997.48 |
| radix-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 563,126 | 477,386 | 563,126 | 477,386 |
| radix-map | stable | 100,000 | first | 1 / calls | 1 | 154,439 | 69,199 | 154,439 | 69,199 |
| radix-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 614,714 | 529,592 | 19,209.81 | 16,549.75 |
| radix-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 107,895 | 22,655 | 107,895 | 22,655 |
| radix-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 659,824 | 574,702 | 20,619.50 | 17,959.44 |
| radix-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 106,981 | 21,741 | 106,981 | 21,741 |
| radix-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 392,358 | 306,618 | 392,358 | 306,618 |
| radix-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 2,920,447 | 2,834,825 | 91,263.97 | 88,588.28 |
| radix-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 651,047 | 565,307 | 651,047 | 565,307 |
| radix-map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,440 | 11,214 | 96,440 | 11,214 |
| radix-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 301,333,042 | 301,247,802 | 3,013.33 | 3,012.48 |
| radix-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 320,635 | 235,395 | 10,019.84 | 7,356.09 |
| radix-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 296,633,379 | 296,548,139 | 2,966.33 | 2,965.48 |
| radix-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 294,533,160 | 294,447,920 | 2,945.33 | 2,944.48 |
| radix-map | stable | 100,000 | last | 1 / calls | 1 | 143,666 | 58,426 | 143,666 | 58,426 |
| radix-map | stable | 100,000 | len | 1 / calls | 1 | 96,427 | 11,201 | 96,427 | 11,201 |
| radix-map | stable | 100,000 | longest_prefix_hit | 1 / calls | 1 | 109,530 | 24,294 | 109,530 | 24,294 |
| radix-map | stable | 100,000 | longest_prefix_miss | 1 / calls | 1 | 106,798 | 21,562 | 106,798 | 21,562 |
| radix-map | stable | 100,000 | new_empty | 1 / calls | 1 | 406,117 | 318,506 | 406,117 | 318,506 |
| radix-map | stable | 100,000 | page_first32 | 32 / entries | 1 | 322,173 | 236,803 | 10,067.91 | 7,400.09 |
| radix-map | stable | 100,000 | page_seek75_next32 | 32 / entries | 1 | 532,364 | 446,994 | 16,636.38 | 13,968.56 |
| radix-map | stable | 100,000 | populate | 100,000 / entry | 196 | 7,711,961,292 | 7,695,154,462 | 77,119.61 | 76,951.54 |
| radix-map | stable | 100,000 | prefix_iter_group | 256 / entries | 1 | 2,532,538 | 2,447,298 | 9,892.73 | 9,559.76 |
| radix-map | stable | 100,000 | prefix_miss | 1 / calls | 1 | 104,687 | 19,461 | 104,687 | 19,461 |
| radix-map | stable | 100,000 | prefix_page32 | 32 / entries | 1 | 427,140 | 341,770 | 13,348.12 | 10,680.31 |
| radix-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 391,645 | 305,905 | 391,645 | 305,905 |
| radix-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 650,334 | 564,594 | 650,334 | 564,594 |
| radix-map | stable | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 607,190 | 521,950 | 18,974.69 | 16,310.94 |
| radix-map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 615,376 | 530,006 | 19,230.50 | 16,562.69 |
| radix-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 757,185 | 671,445 | 757,185 | 671,445 |
| radix-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 142,427 | 56,687 | 142,427 | 56,687 |
| radix-map | stable | 100,000 | storage | 1 / calls | 1 | 95,498 | 10,272 | 95,498 | 10,272 |
| radix-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 563,113 | 477,373 | 563,113 | 477,373 |
| radix-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 740,716 | 654,976 | 740,716 | 654,976 |
| radix-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 768,183 | 682,443 | 768,183 | 682,443 |
| radix-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 106,664 | 20,924 | 106,664 | 20,924 |
| radix-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 298,232,625 | 298,147,385 | 2,982.33 | 2,981.47 |
| radix-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 294,532,844 | 294,447,604 | 2,945.33 | 2,944.48 |
| radix-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 199,833,773 | 199,748,533 | 1,998.34 | 1,997.49 |
| radix-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 199,233,137 | 199,147,897 | 1,992.33 | 1,991.48 |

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
- Archived raw-file SHA-256: `26ffdd138c1a23fd2dba325d8f9efc80ff104370bbb724bc2b3ca32f9c277000` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [radix-map-retained](artifacts/radix-map-retained.wasm) | 1,080,296 | `0fabf27067bec1874545d8ffb775fda6c83e074bb2cce04cb79ba93b6069e96d` |
| [radix-map-stable](artifacts/radix-map-stable.wasm) | 1,080,349 | `b8f8c314ba47da8a23682d9121726d1e568b8ee72bdf628e5b4516860d61ce78` |
