# cdk-rsx collection API benchmark — 2026-10-17 03:02:42 UTC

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
| radix-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 7,723,869 | 7,638,479 | 77,238.69 | 76,384.79 |
| radix-map | retained | 100 | clear_step32 | 32 / entries | 1 | 2,849,064 | 2,763,674 | 89,033.25 | 86,364.81 |
| radix-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 178,795 | 93,352 | 178,795 | 93,352 |
| radix-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 178,072 | 92,629 | 178,072 | 92,629 |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 183,676 | 98,233 | 61,225.33 | 32,744.33 |
| radix-map | retained | 100 | corpus32_longest_prefix | 1 / calls | 1 | 189,150 | 103,323 | 189,150 | 103,323 |
| radix-map | retained | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 424,579 | 338,672 | 16,329.96 | 13,025.85 |
| radix-map | retained | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 398,510 | 312,504 | 19,925.50 | 15,625.20 |
| radix-map | retained | 100 | corpus32_range | 15 / auxiliary entries | 1 | 344,105 | 258,063 | 22,940.33 | 17,204.20 |
| radix-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 434,713 | 349,270 | 4,347.13 | 3,492.70 |
| radix-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 483,532 | 398,089 | 4,835.32 | 3,980.89 |
| radix-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 382,544 | 297,154 | 382,544 | 297,154 |
| radix-map | retained | 100 | first | 1 / calls | 1 | 200,822 | 115,379 | 200,822 | 115,379 |
| radix-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 270,838 | 185,395 | 8,463.69 | 5,793.59 |
| radix-map | retained | 100 | get_hit_single | 1 / calls | 1 | 179,282 | 93,839 | 179,282 | 93,839 |
| radix-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 232,182 | 146,739 | 7,255.69 | 4,585.59 |
| radix-map | retained | 100 | get_miss_single | 1 / calls | 1 | 178,074 | 92,631 | 178,074 | 92,631 |
| radix-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 380,010 | 294,620 | 380,010 | 294,620 |
| radix-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,662,367 | 1,576,977 | 51,948.97 | 49,280.53 |
| radix-map | retained | 100 | insert_new_single | 1 / calls | 1 | 388,917 | 303,527 | 388,917 | 303,527 |
| radix-map | retained | 100 | is_empty | 1 / calls | 1 | 96,923 | 11,480 | 96,923 | 11,480 |
| radix-map | retained | 100 | iter_full | 100 / entries | 1 | 485,380 | 399,937 | 4,853.80 | 3,999.37 |
| radix-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 289,200 | 203,757 | 9,037.50 | 6,367.41 |
| radix-map | retained | 100 | keys_full | 100 / entries | 1 | 434,997 | 349,554 | 4,349.97 | 3,495.54 |
| radix-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 432,472 | 347,029 | 4,324.72 | 3,470.29 |
| radix-map | retained | 100 | last | 1 / calls | 1 | 197,072 | 111,629 | 197,072 | 111,629 |
| radix-map | retained | 100 | len | 1 / calls | 1 | 96,910 | 11,467 | 96,910 | 11,467 |
| radix-map | retained | 100 | longest_prefix_hit | 1 / calls | 1 | 180,795 | 95,352 | 180,795 | 95,352 |
| radix-map | retained | 100 | longest_prefix_miss | 1 / calls | 1 | 177,650 | 92,207 | 177,650 | 92,207 |
| radix-map | retained | 100 | new_empty | 1 / calls | 1 | 245,640 | 158,365 | 245,640 | 158,365 |
| radix-map | retained | 100 | page_first32 | 32 / entries | 1 | 297,032 | 211,589 | 9,282.25 | 6,612.16 |
| radix-map | retained | 100 | page_seek75_next32 | 24 / entries | 1 | 334,075 | 248,632 | 13,919.79 | 10,359.67 |
| radix-map | retained | 100 | populate | 100 / entry | 1 | 3,448,601 | 3,362,988 | 34,486.01 | 33,629.88 |
| radix-map | retained | 100 | prefix_iter_group | 100 / entries | 1 | 602,001 | 516,558 | 6,020.01 | 5,165.58 |
| radix-map | retained | 100 | prefix_miss | 1 / calls | 1 | 216,218 | 130,775 | 216,218 | 130,775 |
| radix-map | retained | 100 | prefix_page32 | 32 / entries | 1 | 336,701 | 251,258 | 10,521.91 | 7,851.81 |
| radix-map | retained | 100 | put_existing_single | 1 / calls | 1 | 379,297 | 293,907 | 379,297 | 293,907 |
| radix-map | retained | 100 | put_new_single | 1 / calls | 1 | 388,204 | 302,814 | 388,204 | 302,814 |
| radix-map | retained | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 370,349 | 284,906 | 14,813.96 | 11,396.24 |
| radix-map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 373,590 | 288,147 | 14,943.60 | 11,525.88 |
| radix-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 392,350 | 306,960 | 392,350 | 306,960 |
| radix-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 192,812 | 107,422 | 192,812 | 107,422 |
| radix-map | retained | 100 | storage | 1 / calls | 1 | 95,548 | 10,105 | 95,548 | 10,105 |
| radix-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 382,531 | 297,141 | 382,531 | 297,141 |
| radix-map | retained | 100 | swap_new_single | 1 / calls | 1 | 390,267 | 304,877 | 390,267 | 304,877 |
| radix-map | retained | 100 | take_hit_single | 1 / calls | 1 | 394,874 | 309,484 | 394,874 | 309,484 |
| radix-map | retained | 100 | take_miss_single | 1 / calls | 1 | 176,221 | 90,831 | 176,221 | 90,831 |
| radix-map | retained | 100 | try_next_full | 100 / entries | 1 | 482,347 | 396,904 | 4,823.47 | 3,969.04 |
| radix-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 432,156 | 346,713 | 4,321.56 | 3,467.13 |
| radix-map | retained | 100 | values_full | 100 / entries | 1 | 483,898 | 398,455 | 4,838.98 | 3,984.55 |
| radix-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 482,256 | 396,813 | 4,822.56 | 3,968.13 |
| radix-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 1,035,367,731 | 1,034,513,831 | 103,536.77 | 103,451.38 |
| radix-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 7,196,467 | 7,111,077 | 224,889.59 | 222,221.16 |
| radix-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 259,746 | 174,303 | 259,746 | 174,303 |
| radix-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 99,155 | 13,712 | 99,155 | 13,712 |
| radix-map | retained | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 183,676 | 98,233 | 61,225.33 | 32,744.33 |
| radix-map | retained | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 188,967 | 103,161 | 188,967 | 103,161 |
| radix-map | retained | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 425,454 | 339,393 | 16,363.62 | 13,053.58 |
| radix-map | retained | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 398,322 | 312,261 | 19,916.10 | 15,613.05 |
| radix-map | retained | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 343,670 | 257,988 | 22,911.33 | 17,199.20 |
| radix-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 28,845,236 | 28,759,793 | 2,884.52 | 2,875.98 |
| radix-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 33,735,155 | 33,649,712 | 3,373.52 | 3,364.97 |
| radix-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 633,642 | 548,252 | 633,642 | 548,252 |
| radix-map | retained | 10,000 | first | 1 / calls | 1 | 290,355 | 204,912 | 290,355 | 204,912 |
| radix-map | retained | 10,000 | get_hit_batch32 | 32 / keys | 1 | 1,822,316 | 1,736,873 | 56,947.38 | 54,277.28 |
| radix-map | retained | 10,000 | get_hit_single | 1 / calls | 1 | 260,233 | 174,790 | 260,233 | 174,790 |
| radix-map | retained | 10,000 | get_miss_batch32 | 32 / keys | 1 | 187,719 | 102,276 | 5,866.22 | 3,196.12 |
| radix-map | retained | 10,000 | get_miss_single | 1 / calls | 1 | 99,157 | 13,714 | 99,157 | 13,714 |
| radix-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 630,157 | 544,767 | 630,157 | 544,767 |
| radix-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 1,920,605 | 1,834,837 | 60,018.91 | 57,338.66 |
| radix-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 560,834 | 474,973 | 560,834 | 474,973 |
| radix-map | retained | 10,000 | is_empty | 1 / calls | 1 | 97,043 | 11,600 | 97,043 | 11,600 |
| radix-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 31,668,803 | 31,583,360 | 3,166.88 | 3,158.34 |
| radix-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,818,613 | 1,733,170 | 56,831.66 | 54,161.56 |
| radix-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 26,599,120 | 26,513,677 | 2,659.91 | 2,651.37 |
| radix-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 28,635,095 | 28,549,652 | 2,863.51 | 2,854.97 |
| radix-map | retained | 10,000 | last | 1 / calls | 1 | 189,673 | 104,230 | 189,673 | 104,230 |
| radix-map | retained | 10,000 | len | 1 / calls | 1 | 97,030 | 11,587 | 97,030 | 11,587 |
| radix-map | retained | 10,000 | longest_prefix_hit | 1 / calls | 1 | 261,637 | 176,194 | 261,637 | 176,194 |
| radix-map | retained | 10,000 | longest_prefix_miss | 1 / calls | 1 | 98,735 | 13,292 | 98,735 | 13,292 |
| radix-map | retained | 10,000 | new_empty | 1 / calls | 1 | 245,640 | 158,365 | 245,640 | 158,365 |
| radix-map | retained | 10,000 | page_first32 | 32 / entries | 1 | 1,827,426 | 1,741,853 | 57,107.06 | 54,432.91 |
| radix-map | retained | 10,000 | page_seek75_next32 | 32 / entries | 1 | 1,747,181 | 1,661,608 | 54,599.41 | 51,925.25 |
| radix-map | retained | 10,000 | populate | 10,000 / entry | 20 | 582,085,132 | 580,375,199 | 58,208.51 | 58,037.52 |
| radix-map | retained | 10,000 | prefix_iter_group | 256 / entries | 1 | 3,091,810 | 3,006,367 | 12,077.38 | 11,743.62 |
| radix-map | retained | 10,000 | prefix_miss | 1 / calls | 1 | 114,980 | 29,537 | 114,980 | 29,537 |
| radix-map | retained | 10,000 | prefix_page32 | 32 / entries | 1 | 1,640,073 | 1,554,500 | 51,252.28 | 48,578.12 |
| radix-map | retained | 10,000 | put_existing_single | 1 / calls | 1 | 629,444 | 544,054 | 629,444 | 544,054 |
| radix-map | retained | 10,000 | put_new_single | 1 / calls | 1 | 560,121 | 474,260 | 560,121 | 474,260 |
| radix-map | retained | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 1,792,520 | 1,707,077 | 56,016.25 | 53,346.16 |
| radix-map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 1,793,345 | 1,707,772 | 56,042.03 | 53,367.88 |
| radix-map | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 582,189 | 496,799 | 582,189 | 496,799 |
| radix-map | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 106,423 | 21,033 | 106,423 | 21,033 |
| radix-map | retained | 10,000 | storage | 1 / calls | 1 | 95,548 | 10,105 | 95,548 | 10,105 |
| radix-map | retained | 10,000 | swap_existing_single | 1 / calls | 1 | 633,629 | 548,239 | 633,629 | 548,239 |
| radix-map | retained | 10,000 | swap_new_single | 1 / calls | 1 | 563,267 | 477,406 | 563,267 | 477,406 |
| radix-map | retained | 10,000 | take_hit_single | 1 / calls | 1 | 585,664 | 500,274 | 585,664 | 500,274 |
| radix-map | retained | 10,000 | take_miss_single | 1 / calls | 1 | 97,304 | 11,914 | 97,304 | 11,914 |
| radix-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 31,408,370 | 31,322,927 | 3,140.84 | 3,132.29 |
| radix-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 28,634,779 | 28,549,336 | 2,863.48 | 2,854.93 |
| radix-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 31,489,121 | 31,403,678 | 3,148.91 | 3,140.37 |
| radix-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 33,654,679 | 33,569,236 | 3,365.47 | 3,356.92 |
| radix-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 17,944,733,622 | 17,936,365,402 | 179,447.34 | 179,363.65 |
| radix-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 10,466,852 | 10,381,462 | 327,089.12 | 324,420.69 |
| radix-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 340,357 | 254,914 | 340,357 | 254,914 |
| radix-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 259,634 | 174,191 | 259,634 | 174,191 |
| radix-map | retained | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 183,676 | 98,233 | 61,225.33 | 32,744.33 |
| radix-map | retained | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 188,967 | 103,161 | 188,967 | 103,161 |
| radix-map | retained | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 425,454 | 339,393 | 16,363.62 | 13,053.58 |
| radix-map | retained | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 398,322 | 312,261 | 19,916.10 | 15,613.05 |
| radix-map | retained | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 343,670 | 257,988 | 22,911.33 | 17,199.20 |
| radix-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 286,589,698 | 286,504,255 | 2,865.90 | 2,865.04 |
| radix-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 335,489,617 | 335,404,174 | 3,354.90 | 3,354.04 |
| radix-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 731,045 | 645,655 | 731,045 | 645,655 |
| radix-map | retained | 100,000 | first | 1 / calls | 1 | 387,423 | 301,980 | 387,423 | 301,980 |
| radix-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 4,641,703 | 4,556,260 | 145,053.22 | 142,383.12 |
| radix-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 340,844 | 255,401 | 340,844 | 255,401 |
| radix-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 363,047 | 277,604 | 11,345.22 | 8,675.12 |
| radix-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 259,636 | 174,193 | 259,636 | 174,193 |
| radix-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 726,949 | 641,559 | 726,949 | 641,559 |
| radix-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 3,759,585 | 3,674,195 | 117,487.03 | 114,818.59 |
| radix-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 755,488 | 670,098 | 755,488 | 670,098 |
| radix-map | retained | 100,000 | is_empty | 1 / calls | 1 | 97,043 | 11,600 | 97,043 | 11,600 |
| radix-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 337,289,459 | 337,204,016 | 3,372.89 | 3,372.04 |
| radix-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,562,779 | 2,477,336 | 80,086.84 | 77,416.75 |
| radix-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 286,589,776 | 286,504,333 | 2,865.90 | 2,865.04 |
| radix-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 284,489,557 | 284,404,114 | 2,844.90 | 2,844.04 |
| radix-map | retained | 100,000 | last | 1 / calls | 1 | 376,621 | 291,178 | 376,621 | 291,178 |
| radix-map | retained | 100,000 | len | 1 / calls | 1 | 97,030 | 11,587 | 97,030 | 11,587 |
| radix-map | retained | 100,000 | longest_prefix_hit | 1 / calls | 1 | 342,250 | 256,807 | 342,250 | 256,807 |
| radix-map | retained | 100,000 | longest_prefix_miss | 1 / calls | 1 | 259,216 | 173,773 | 259,216 | 173,773 |
| radix-map | retained | 100,000 | new_empty | 1 / calls | 1 | 245,640 | 158,365 | 245,640 | 158,365 |
| radix-map | retained | 100,000 | page_first32 | 32 / entries | 1 | 2,564,431 | 2,478,858 | 80,138.47 | 77,464.31 |
| radix-map | retained | 100,000 | page_seek75_next32 | 32 / entries | 1 | 3,090,264 | 3,004,691 | 96,570.75 | 93,896.59 |
| radix-map | retained | 100,000 | populate | 100,000 / entry | 196 | 11,490,119,941 | 11,473,356,431 | 114,901.20 | 114,733.56 |
| radix-map | retained | 100,000 | prefix_iter_group | 256 / entries | 1 | 13,801,224 | 13,715,781 | 53,911.03 | 53,577.27 |
| radix-map | retained | 100,000 | prefix_miss | 1 / calls | 1 | 105,097 | 19,654 | 105,097 | 19,654 |
| radix-map | retained | 100,000 | prefix_page32 | 32 / entries | 1 | 2,909,632 | 2,824,059 | 90,926 | 88,251.84 |
| radix-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 726,236 | 640,846 | 726,236 | 640,846 |
| radix-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 754,775 | 669,385 | 754,775 | 669,385 |
| radix-map | retained | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 3,092,160 | 3,006,717 | 96,630 | 93,959.91 |
| radix-map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 3,093,239 | 3,007,666 | 96,663.72 | 93,989.56 |
| radix-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 782,814 | 697,424 | 782,814 | 697,424 |
| radix-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 293,497 | 208,107 | 293,497 | 208,107 |
| radix-map | retained | 100,000 | storage | 1 / calls | 1 | 95,548 | 10,105 | 95,548 | 10,105 |
| radix-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 731,032 | 645,642 | 731,032 | 645,642 |
| radix-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 758,400 | 673,010 | 758,400 | 673,010 |
| radix-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 786,900 | 701,510 | 786,900 | 701,510 |
| radix-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 257,783 | 172,393 | 257,783 | 172,393 |
| radix-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 334,689,026 | 334,603,583 | 3,346.89 | 3,346.04 |
| radix-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 284,489,241 | 284,403,798 | 2,844.89 | 2,844.04 |
| radix-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 335,489,777 | 335,404,334 | 3,354.90 | 3,354.04 |
| radix-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 334,689,141 | 334,603,698 | 3,346.89 | 3,346.04 |
| radix-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 8,750,088 | 8,664,348 | 87,500.88 | 86,643.48 |
| radix-map | stable | 100 | clear_step32 | 32 / entries | 1 | 3,185,648 | 3,099,908 | 99,551.50 | 96,872.12 |
| radix-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 185,409 | 99,616 | 185,409 | 99,616 |
| radix-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 184,526 | 98,733 | 184,526 | 98,733 |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 267,156 | 181,491 | 89,052 | 60,497 |
| radix-map | stable | 100 | corpus32_longest_prefix | 1 / calls | 1 | 275,540 | 189,491 | 275,540 | 189,491 |
| radix-map | stable | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 527,560 | 441,237 | 20,290.77 | 16,970.65 |
| radix-map | stable | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 501,149 | 414,792 | 25,057.45 | 20,739.60 |
| radix-map | stable | 100 | corpus32_range | 15 / auxiliary entries | 1 | 441,240 | 354,868 | 29,416 | 23,657.87 |
| radix-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 457,167 | 371,374 | 4,571.67 | 3,713.74 |
| radix-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 535,996 | 450,203 | 5,359.96 | 4,502.03 |
| radix-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 391,688 | 305,948 | 391,688 | 305,948 |
| radix-map | stable | 100 | first | 1 / calls | 1 | 207,548 | 121,755 | 207,548 | 121,755 |
| radix-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 423,833 | 338,040 | 13,244.78 | 10,563.75 |
| radix-map | stable | 100 | get_hit_single | 1 / calls | 1 | 186,008 | 100,215 | 186,008 | 100,215 |
| radix-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 307,095 | 221,302 | 9,596.72 | 6,915.69 |
| radix-map | stable | 100 | get_miss_single | 1 / calls | 1 | 184,528 | 98,735 | 184,528 | 98,735 |
| radix-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 384,665 | 298,925 | 384,665 | 298,925 |
| radix-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 1,701,010 | 1,615,270 | 53,156.56 | 50,477.19 |
| radix-map | stable | 100 | insert_new_single | 1 / calls | 1 | 393,367 | 307,627 | 393,367 | 307,627 |
| radix-map | stable | 100 | is_empty | 1 / calls | 1 | 177,866 | 92,201 | 177,866 | 92,201 |
| radix-map | stable | 100 | iter_full | 100 / entries | 1 | 537,844 | 452,051 | 5,378.44 | 4,520.51 |
| radix-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 310,248 | 224,455 | 9,695.25 | 7,014.22 |
| radix-map | stable | 100 | keys_full | 100 / entries | 1 | 457,451 | 371,658 | 4,574.51 | 3,716.58 |
| radix-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 454,926 | 369,133 | 4,549.26 | 3,691.33 |
| radix-map | stable | 100 | last | 1 / calls | 1 | 203,798 | 118,005 | 203,798 | 118,005 |
| radix-map | stable | 100 | len | 1 / calls | 1 | 177,853 | 92,188 | 177,853 | 92,188 |
| radix-map | stable | 100 | longest_prefix_hit | 1 / calls | 1 | 187,521 | 101,728 | 187,521 | 101,728 |
| radix-map | stable | 100 | longest_prefix_miss | 1 / calls | 1 | 184,104 | 98,311 | 184,104 | 98,311 |
| radix-map | stable | 100 | new_empty | 1 / calls | 1 | 407,981 | 320,484 | 407,981 | 320,484 |
| radix-map | stable | 100 | page_first32 | 32 / entries | 1 | 318,091 | 232,287 | 9,940.34 | 7,258.97 |
| radix-map | stable | 100 | page_seek75_next32 | 24 / entries | 1 | 351,598 | 265,794 | 14,649.92 | 11,074.75 |
| radix-map | stable | 100 | populate | 100 / entry | 1 | 3,596,221 | 3,510,150 | 35,962.21 | 35,101.50 |
| radix-map | stable | 100 | prefix_iter_group | 100 / entries | 1 | 654,469 | 568,676 | 6,544.69 | 5,686.76 |
| radix-map | stable | 100 | prefix_miss | 1 / calls | 1 | 222,666 | 136,873 | 222,666 | 136,873 |
| radix-map | stable | 100 | prefix_page32 | 32 / entries | 1 | 358,001 | 272,197 | 11,187.53 | 8,506.16 |
| radix-map | stable | 100 | put_existing_single | 1 / calls | 1 | 383,952 | 298,212 | 383,952 | 298,212 |
| radix-map | stable | 100 | put_new_single | 1 / calls | 1 | 392,654 | 306,914 | 392,654 | 306,914 |
| radix-map | stable | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 388,163 | 302,370 | 15,526.52 | 12,094.80 |
| radix-map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 391,411 | 305,607 | 15,656.44 | 12,224.28 |
| radix-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 402,459 | 316,719 | 402,459 | 316,719 |
| radix-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 199,266 | 113,526 | 199,266 | 113,526 |
| radix-map | stable | 100 | storage | 1 / calls | 1 | 176,491 | 90,826 | 176,491 | 90,826 |
| radix-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 391,675 | 305,935 | 391,675 | 305,935 |
| radix-map | stable | 100 | swap_new_single | 1 / calls | 1 | 396,700 | 310,960 | 396,700 | 310,960 |
| radix-map | stable | 100 | take_hit_single | 1 / calls | 1 | 409,701 | 323,961 | 409,701 | 323,961 |
| radix-map | stable | 100 | take_miss_single | 1 / calls | 1 | 182,675 | 96,935 | 182,675 | 96,935 |
| radix-map | stable | 100 | try_next_full | 100 / entries | 1 | 534,811 | 449,018 | 5,348.11 | 4,490.18 |
| radix-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 454,610 | 368,817 | 4,546.10 | 3,688.17 |
| radix-map | stable | 100 | values_full | 100 / entries | 1 | 536,362 | 450,569 | 5,363.62 | 4,505.69 |
| radix-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 534,720 | 448,927 | 5,347.20 | 4,489.27 |
| radix-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 1,178,336,334 | 1,177,478,934 | 117,833.63 | 117,747.89 |
| radix-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 7,326,502 | 7,240,762 | 228,953.19 | 226,273.81 |
| radix-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 188,149 | 102,373 | 188,149 | 102,373 |
| radix-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 183,234 | 97,424 | 183,234 | 97,424 |
| radix-map | stable | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 268,028 | 182,249 | 89,342.67 | 60,749.67 |
| radix-map | stable | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 275,403 | 189,364 | 275,403 | 189,364 |
| radix-map | stable | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 530,684 | 444,429 | 20,410.92 | 17,093.42 |
| radix-map | stable | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 501,532 | 415,498 | 25,076.60 | 20,774.90 |
| radix-map | stable | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 444,263 | 358,258 | 29,617.53 | 23,883.87 |
| radix-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 30,702,168 | 30,616,375 | 3,070.22 | 3,061.64 |
| radix-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 38,606,359 | 38,520,566 | 3,860.64 | 3,852.06 |
| radix-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 806,181 | 720,441 | 806,181 | 720,441 |
| radix-map | stable | 10,000 | first | 1 / calls | 1 | 299,845 | 214,052 | 299,845 | 214,052 |
| radix-map | stable | 10,000 | get_hit_batch32 | 32 / keys | 1 | 1,680,612 | 1,594,937 | 52,519.12 | 49,841.78 |
| radix-map | stable | 10,000 | get_hit_single | 1 / calls | 1 | 269,800 | 184,007 | 269,800 | 184,007 |
| radix-map | stable | 10,000 | get_miss_batch32 | 32 / keys | 1 | 321,687 | 236,022 | 10,052.72 | 7,375.69 |
| radix-map | stable | 10,000 | get_miss_single | 1 / calls | 1 | 183,236 | 97,426 | 183,236 | 97,426 |
| radix-map | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 717,298 | 631,558 | 717,298 | 631,558 |
| radix-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 2,074,040 | 1,987,976 | 64,813.75 | 62,124.25 |
| radix-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 721,395 | 635,167 | 721,395 | 635,167 |
| radix-map | stable | 10,000 | is_empty | 1 / calls | 1 | 177,986 | 92,321 | 177,986 | 92,321 |
| radix-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 36,540,007 | 36,454,214 | 3,654.00 | 3,645.42 |
| radix-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,682,425 | 1,596,632 | 52,575.78 | 49,894.75 |
| radix-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 28,456,052 | 28,370,259 | 2,845.61 | 2,837.03 |
| radix-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 30,492,027 | 30,406,234 | 3,049.20 | 3,040.62 |
| radix-map | stable | 10,000 | last | 1 / calls | 1 | 273,993 | 188,183 | 273,993 | 188,183 |
| radix-map | stable | 10,000 | len | 1 / calls | 1 | 177,973 | 92,308 | 177,973 | 92,308 |
| radix-map | stable | 10,000 | longest_prefix_hit | 1 / calls | 1 | 270,156 | 184,367 | 270,156 | 184,367 |
| radix-map | stable | 10,000 | longest_prefix_miss | 1 / calls | 1 | 182,814 | 97,004 | 182,814 | 97,004 |
| radix-map | stable | 10,000 | new_empty | 1 / calls | 1 | 407,981 | 320,484 | 407,981 | 320,484 |
| radix-map | stable | 10,000 | page_first32 | 32 / entries | 1 | 1,690,726 | 1,604,922 | 52,835.19 | 50,153.81 |
| radix-map | stable | 10,000 | page_seek75_next32 | 32 / entries | 1 | 1,772,151 | 1,686,347 | 55,379.72 | 52,698.34 |
| radix-map | stable | 10,000 | populate | 10,000 / entry | 20 | 618,933,575 | 617,218,779 | 61,893.36 | 61,721.88 |
| radix-map | stable | 10,000 | prefix_iter_group | 256 / entries | 1 | 3,298,104 | 3,212,311 | 12,883.22 | 12,548.09 |
| radix-map | stable | 10,000 | prefix_miss | 1 / calls | 1 | 198,718 | 112,908 | 198,718 | 112,908 |
| radix-map | stable | 10,000 | prefix_page32 | 32 / entries | 1 | 1,825,371 | 1,739,567 | 57,042.84 | 54,361.47 |
| radix-map | stable | 10,000 | put_existing_single | 1 / calls | 1 | 716,585 | 630,845 | 716,585 | 630,845 |
| radix-map | stable | 10,000 | put_new_single | 1 / calls | 1 | 720,682 | 634,454 | 720,682 | 634,454 |
| radix-map | stable | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 1,816,376 | 1,730,583 | 56,761.75 | 54,080.72 |
| radix-map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 1,818,417 | 1,732,613 | 56,825.53 | 54,144.16 |
| radix-map | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 755,429 | 669,689 | 755,429 | 669,689 |
| radix-map | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 190,471 | 104,714 | 190,471 | 104,714 |
| radix-map | stable | 10,000 | storage | 1 / calls | 1 | 176,491 | 90,826 | 176,491 | 90,826 |
| radix-map | stable | 10,000 | swap_existing_single | 1 / calls | 1 | 806,168 | 720,428 | 806,168 | 720,428 |
| radix-map | stable | 10,000 | swap_new_single | 1 / calls | 1 | 725,213 | 638,985 | 725,213 | 638,985 |
| radix-map | stable | 10,000 | take_hit_single | 1 / calls | 1 | 764,531 | 678,791 | 764,531 | 678,791 |
| radix-map | stable | 10,000 | take_miss_single | 1 / calls | 1 | 181,383 | 95,626 | 181,383 | 95,626 |
| radix-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 36,279,574 | 36,193,781 | 3,627.96 | 3,619.38 |
| radix-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 30,491,711 | 30,405,918 | 3,049.17 | 3,040.59 |
| radix-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 36,360,325 | 36,274,532 | 3,636.03 | 3,627.45 |
| radix-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 38,525,883 | 38,440,090 | 3,852.59 | 3,844.01 |
| radix-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 19,818,704,620 | 19,810,302,100 | 198,187.05 | 198,103.02 |
| radix-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 11,406,625 | 11,320,885 | 356,457.03 | 353,777.66 |
| radix-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 191,089 | 105,313 | 191,089 | 105,313 |
| radix-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 190,206 | 104,430 | 190,206 | 104,430 |
| radix-map | stable | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 268,028 | 182,249 | 89,342.67 | 60,749.67 |
| radix-map | stable | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 275,403 | 189,364 | 275,403 | 189,364 |
| radix-map | stable | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 530,684 | 444,429 | 20,410.92 | 17,093.42 |
| radix-map | stable | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 501,532 | 415,498 | 25,076.60 | 20,774.90 |
| radix-map | stable | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 444,263 | 358,258 | 29,617.53 | 23,883.87 |
| radix-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 304,317,467 | 304,231,674 | 3,043.17 | 3,042.32 |
| radix-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 383,361,816 | 383,276,023 | 3,833.62 | 3,832.76 |
| radix-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 826,302 | 740,562 | 826,302 | 740,562 |
| radix-map | stable | 100,000 | first | 1 / calls | 1 | 318,036 | 232,243 | 318,036 | 232,243 |
| radix-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 3,037,682 | 2,952,007 | 94,927.56 | 92,250.22 |
| radix-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 271,457 | 185,664 | 271,457 | 185,664 |
| radix-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 663,192 | 577,517 | 20,724.75 | 18,047.41 |
| radix-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 189,977 | 104,184 | 189,977 | 104,184 |
| radix-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 734,942 | 649,202 | 734,942 | 649,202 |
| radix-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 4,226,810 | 4,141,188 | 132,087.81 | 129,412.12 |
| radix-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 845,721 | 759,981 | 845,721 | 759,981 |
| radix-map | stable | 100,000 | is_empty | 1 / calls | 1 | 177,986 | 92,321 | 177,986 | 92,321 |
| radix-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 385,161,658 | 385,075,865 | 3,851.62 | 3,850.76 |
| radix-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,667,714 | 2,581,921 | 83,366.06 | 80,685.03 |
| radix-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 304,317,545 | 304,231,752 | 3,043.18 | 3,042.32 |
| radix-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 302,217,326 | 302,131,533 | 3,022.17 | 3,021.32 |
| radix-map | stable | 100,000 | last | 1 / calls | 1 | 307,234 | 221,441 | 307,234 | 221,441 |
| radix-map | stable | 100,000 | len | 1 / calls | 1 | 177,973 | 92,308 | 177,973 | 92,308 |
| radix-map | stable | 100,000 | longest_prefix_hit | 1 / calls | 1 | 272,868 | 187,079 | 272,868 | 187,079 |
| radix-map | stable | 100,000 | longest_prefix_miss | 1 / calls | 1 | 189,562 | 103,773 | 189,562 | 103,773 |
| radix-map | stable | 100,000 | new_empty | 1 / calls | 1 | 407,981 | 320,484 | 407,981 | 320,484 |
| radix-map | stable | 100,000 | page_first32 | 32 / entries | 1 | 2,669,366 | 2,583,443 | 83,417.69 | 80,732.59 |
| radix-map | stable | 100,000 | page_seek75_next32 | 32 / entries | 1 | 2,798,893 | 2,712,970 | 87,465.41 | 84,780.31 |
| radix-map | stable | 100,000 | populate | 100,000 / entry | 196 | 12,277,000,128 | 12,260,193,298 | 122,770.00 | 122,601.93 |
| radix-map | stable | 100,000 | prefix_iter_group | 256 / entries | 1 | 13,369,613 | 13,283,820 | 52,225.05 | 51,889.92 |
| radix-map | stable | 100,000 | prefix_miss | 1 / calls | 1 | 187,729 | 101,950 | 187,729 | 101,950 |
| radix-map | stable | 100,000 | prefix_page32 | 32 / entries | 1 | 3,094,312 | 3,008,389 | 96,697.25 | 94,012.16 |
| radix-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 734,229 | 648,489 | 734,229 | 648,489 |
| radix-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 845,008 | 759,268 | 845,008 | 759,268 |
| radix-map | stable | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 2,881,364 | 2,795,571 | 90,042.62 | 87,361.59 |
| radix-map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 2,882,411 | 2,796,488 | 90,075.34 | 87,390.25 |
| radix-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 798,603 | 712,863 | 798,603 | 712,863 |
| radix-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 223,838 | 138,098 | 223,838 | 138,098 |
| radix-map | stable | 100,000 | storage | 1 / calls | 1 | 176,491 | 90,826 | 176,491 | 90,826 |
| radix-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 826,289 | 740,549 | 826,289 | 740,549 |
| radix-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 855,395 | 769,655 | 855,395 | 769,655 |
| radix-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 809,957 | 724,217 | 809,957 | 724,217 |
| radix-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 188,124 | 102,384 | 188,124 | 102,384 |
| radix-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 382,561,225 | 382,475,432 | 3,825.61 | 3,824.75 |
| radix-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 302,217,010 | 302,131,217 | 3,022.17 | 3,021.31 |
| radix-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 383,361,976 | 383,276,183 | 3,833.62 | 3,832.76 |
| radix-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 382,561,340 | 382,475,547 | 3,825.61 | 3,824.76 |

## Committed memory

Median before → after (net change) for each case. Full counters, all IC capacities and the median of each trial's maximum observed committed snapshot are in the memory CSVs. Missing counters remain unavailable.

| Collection | Placement | Size | Case | Wasm capacity bytes | Stable capacity bytes | Allocated block bytes |
|---|---|---:|---|---:|---:|---:|
| radix-map | retained | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 41,472 (-12,288) |
| radix-map | retained | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 69,376 → 69,376 (0) |
| radix-map | retained | 100 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 69,376 → 69,376 (0) |
| radix-map | retained | 100 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 69,376 → 69,376 (0) |
| radix-map | retained | 100 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 69,376 → 69,376 (0) |
| radix-map | retained | 100 | corpus32_range | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 69,376 → 69,376 (0) |
| radix-map | retained | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 57,856 (4,096) |
| radix-map | retained | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 54,272 (512) |
| radix-map | retained | 100 | page_first32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,712 → 53,760 (34,048) |
| radix-map | retained | 100 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | prefix_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 10,000 | clear_all_bounded | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 41,472 (-1,478,656) |
| radix-map | retained | 10,000 | clear_step32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | contains_key_hit | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | contains_key_miss | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | corpus32_binary_and_empty_keys | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,535,744 → 1,535,744 (0) |
| radix-map | retained | 10,000 | corpus32_longest_prefix | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,535,744 → 1,535,744 (0) |
| radix-map | retained | 10,000 | corpus32_prefix_branching | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,535,744 → 1,535,744 (0) |
| radix-map | retained | 10,000 | corpus32_prefix_continuation | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,535,744 → 1,535,744 (0) |
| radix-map | retained | 10,000 | corpus32_range | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,535,744 → 1,535,744 (0) |
| radix-map | retained | 10,000 | cursor_keys_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | cursor_values_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | edit_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | first | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | get_hit_batch32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | get_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | get_miss_batch32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | get_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | insert_existing_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | insert_new_batch32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,524,224 (4,096) |
| radix-map | retained | 10,000 | insert_new_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | is_empty | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | iter_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | iter_prefix32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | keys_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | keys_try_next_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | last | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | len | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | longest_prefix_hit | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | longest_prefix_miss | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | new_empty | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,640 (512) |
| radix-map | retained | 10,000 | page_first32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | page_seek75_next32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | populate | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 19,712 → 1,520,128 (1,500,416) |
| radix-map | retained | 10,000 | prefix_iter_group | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | prefix_miss | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | prefix_page32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | put_existing_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | put_new_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | range_iter_seek75_page32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | range_seek75_page32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | remove_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | remove_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | storage | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | swap_existing_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | swap_new_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | take_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | take_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | try_next_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | try_next_key_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | values_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | values_try_next_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 100,000 | clear_all_bounded | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 41,472 (-14,819,328) |
| radix-map | retained | 100,000 | clear_step32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | contains_key_hit | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | contains_key_miss | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | corpus32_binary_and_empty_keys | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | retained | 100,000 | corpus32_longest_prefix | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | retained | 100,000 | corpus32_prefix_branching | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | retained | 100,000 | corpus32_prefix_continuation | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | retained | 100,000 | corpus32_range | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | retained | 100,000 | cursor_keys_full | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | cursor_values_full | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | edit_hit_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | first | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | get_hit_batch32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | get_hit_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | get_miss_batch32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | get_miss_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | insert_existing_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | insert_new_batch32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,864,896 (4,096) |
| radix-map | retained | 100,000 | insert_new_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | is_empty | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | iter_full | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | iter_prefix32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | keys_full | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | keys_try_next_full | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | last | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | len | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | longest_prefix_hit | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | longest_prefix_miss | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | new_empty | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,861,312 (512) |
| radix-map | retained | 100,000 | page_first32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | page_seek75_next32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | populate | 18,153,472 → 32,833,536 (14,680,064) | 65,536 → 65,536 (0) | 19,712 → 14,860,800 (14,841,088) |
| radix-map | retained | 100,000 | prefix_iter_group | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | prefix_miss | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | prefix_page32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | put_existing_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | put_new_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | range_iter_seek75_page32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | range_seek75_page32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | remove_hit_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | remove_miss_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | storage | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | swap_existing_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | swap_new_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | take_hit_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | take_miss_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | try_next_full | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | try_next_key_full | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | values_full | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | values_try_next_full | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 41,472 (-12,288) |
| radix-map | stable | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 69,376 → 69,376 (0) |
| radix-map | stable | 100 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 69,376 → 69,376 (0) |
| radix-map | stable | 100 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 69,376 → 69,376 (0) |
| radix-map | stable | 100 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 69,376 → 69,376 (0) |
| radix-map | stable | 100 | corpus32_range | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 69,376 → 69,376 (0) |
| radix-map | stable | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 57,856 (4,096) |
| radix-map | stable | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 54,272 (512) |
| radix-map | stable | 100 | page_first32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 53,760 (34,048) |
| radix-map | stable | 100 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | prefix_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 10,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 41,472 (-1,478,656) |
| radix-map | stable | 10,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,535,744 → 1,535,744 (0) |
| radix-map | stable | 10,000 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,535,744 → 1,535,744 (0) |
| radix-map | stable | 10,000 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,535,744 → 1,535,744 (0) |
| radix-map | stable | 10,000 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,535,744 → 1,535,744 (0) |
| radix-map | stable | 10,000 | corpus32_range | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,535,744 → 1,535,744 (0) |
| radix-map | stable | 10,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | first | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,524,224 (4,096) |
| radix-map | stable | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | keys_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | last | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | new_empty | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,640 (512) |
| radix-map | stable | 10,000 | page_first32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 19,712 → 1,520,128 (1,500,416) |
| radix-map | stable | 10,000 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | prefix_miss | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | storage | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | values_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 100,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 41,472 (-14,819,328) |
| radix-map | stable | 100,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | stable | 100,000 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | stable | 100,000 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | stable | 100,000 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | stable | 100,000 | corpus32_range | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | stable | 100,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | first | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,864,896 (4,096) |
| radix-map | stable | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | keys_full | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | last | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | new_empty | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,861,312 (512) |
| radix-map | stable | 100,000 | page_first32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 16,056,320 (14,680,064) | 19,712 → 14,860,800 (14,841,088) |
| radix-map | stable | 100,000 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | prefix_miss | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | storage | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | values_full | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |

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
- Archived raw-file SHA-256: `342c9c9783cd0c5ab3c9b0f54add776e91ede0c808f6dcf21ee5ec1627c05db2` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [radix-map-retained](artifacts/radix-map-retained.wasm) | 1,072,276 | `0d77bdcec708495a588694eaf0ba0741a97dda3408a3df710206097de8b3773b` |
| [radix-map-stable](artifacts/radix-map-stable.wasm) | 1,072,329 | `fb0577bdc4272ac3f037a9fb16222a5ad4fe1436ce47b1effa18816f3cddc597` |
