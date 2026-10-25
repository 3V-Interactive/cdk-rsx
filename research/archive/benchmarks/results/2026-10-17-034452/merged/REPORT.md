# cdk-rsx collection API benchmark — 2026-10-17 03:45:38 UTC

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
| radix-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 7,663,362 | 7,577,972 | 76,633.62 | 75,779.72 |
| radix-map | retained | 100 | clear_step32 | 32 / entries | 1 | 2,831,496 | 2,746,106 | 88,484.25 | 85,815.81 |
| radix-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 177,208 | 92,318 | 177,208 | 92,318 |
| radix-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 176,485 | 91,595 | 176,485 | 91,595 |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 182,089 | 97,199 | 60,696.33 | 32,399.67 |
| radix-map | retained | 100 | corpus32_longest_prefix | 1 / calls | 1 | 187,563 | 102,289 | 187,563 | 102,289 |
| radix-map | retained | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 424,848 | 339,494 | 16,340.31 | 13,057.46 |
| radix-map | retained | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 398,353 | 312,900 | 19,917.65 | 15,645 |
| radix-map | retained | 100 | corpus32_range | 15 / auxiliary entries | 1 | 343,601 | 258,112 | 22,906.73 | 17,207.47 |
| radix-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 440,024 | 355,134 | 4,400.24 | 3,551.34 |
| radix-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 405,947 | 321,057 | 4,059.47 | 3,210.57 |
| radix-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 381,995 | 296,605 | 381,995 | 296,605 |
| radix-map | retained | 100 | first | 1 / calls | 1 | 199,228 | 114,338 | 199,228 | 114,338 |
| radix-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 269,251 | 184,361 | 8,414.09 | 5,761.28 |
| radix-map | retained | 100 | get_hit_single | 1 / calls | 1 | 177,695 | 92,805 | 177,695 | 92,805 |
| radix-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 230,595 | 145,705 | 7,206.09 | 4,553.28 |
| radix-map | retained | 100 | get_miss_single | 1 / calls | 1 | 176,487 | 91,597 | 176,487 | 91,597 |
| radix-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 379,461 | 294,071 | 379,461 | 294,071 |
| radix-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,644,261 | 1,558,871 | 51,383.16 | 48,714.72 |
| radix-map | retained | 100 | insert_new_single | 1 / calls | 1 | 388,359 | 302,969 | 388,359 | 302,969 |
| radix-map | retained | 100 | is_empty | 1 / calls | 1 | 95,336 | 10,446 | 95,336 | 10,446 |
| radix-map | retained | 100 | iter_full | 100 / entries | 1 | 488,287 | 403,397 | 4,882.87 | 4,033.97 |
| radix-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 289,047 | 204,157 | 9,032.72 | 6,379.91 |
| radix-map | retained | 100 | keys_full | 100 / entries | 1 | 440,308 | 355,418 | 4,403.08 | 3,554.18 |
| radix-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 437,785 | 352,895 | 4,377.85 | 3,528.95 |
| radix-map | retained | 100 | last | 1 / calls | 1 | 195,485 | 110,595 | 195,485 | 110,595 |
| radix-map | retained | 100 | len | 1 / calls | 1 | 95,323 | 10,433 | 95,323 | 10,433 |
| radix-map | retained | 100 | longest_prefix_hit | 1 / calls | 1 | 179,208 | 94,318 | 179,208 | 94,318 |
| radix-map | retained | 100 | longest_prefix_miss | 1 / calls | 1 | 176,063 | 91,173 | 176,063 | 91,173 |
| radix-map | retained | 100 | new_empty | 1 / calls | 1 | 245,140 | 157,865 | 245,140 | 157,865 |
| radix-map | retained | 100 | page_first32 | 32 / entries | 1 | 297,521 | 212,631 | 9,297.53 | 6,644.72 |
| radix-map | retained | 100 | page_seek75_next32 | 24 / entries | 1 | 334,210 | 249,320 | 13,925.42 | 10,388.33 |
| radix-map | retained | 100 | populate | 100 / entry | 1 | 3,387,623 | 3,302,010 | 33,876.23 | 33,020.10 |
| radix-map | retained | 100 | prefix_iter_group | 100 / entries | 1 | 605,437 | 520,547 | 6,054.37 | 5,205.47 |
| radix-map | retained | 100 | prefix_miss | 1 / calls | 1 | 214,676 | 129,786 | 214,676 | 129,786 |
| radix-map | retained | 100 | prefix_page32 | 32 / entries | 1 | 337,350 | 252,460 | 10,542.19 | 7,889.38 |
| radix-map | retained | 100 | put_existing_single | 1 / calls | 1 | 378,748 | 293,358 | 378,748 | 293,358 |
| radix-map | retained | 100 | put_new_single | 1 / calls | 1 | 387,646 | 302,256 | 387,646 | 302,256 |
| radix-map | retained | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 370,035 | 285,145 | 14,801.40 | 11,405.80 |
| radix-map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 373,798 | 288,908 | 14,951.92 | 11,556.32 |
| radix-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 391,810 | 306,420 | 391,810 | 306,420 |
| radix-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 192,812 | 107,422 | 192,812 | 107,422 |
| radix-map | retained | 100 | storage | 1 / calls | 1 | 94,514 | 9,624 | 94,514 | 9,624 |
| radix-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 381,982 | 296,592 | 381,982 | 296,592 |
| radix-map | retained | 100 | swap_new_single | 1 / calls | 1 | 389,709 | 304,319 | 389,709 | 304,319 |
| radix-map | retained | 100 | take_hit_single | 1 / calls | 1 | 394,334 | 308,944 | 394,334 | 308,944 |
| radix-map | retained | 100 | take_miss_single | 1 / calls | 1 | 176,221 | 90,831 | 176,221 | 90,831 |
| radix-map | retained | 100 | try_next_full | 100 / entries | 1 | 486,250 | 401,360 | 4,862.50 | 4,013.60 |
| radix-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 437,467 | 352,577 | 4,374.67 | 3,525.77 |
| radix-map | retained | 100 | values_full | 100 / entries | 1 | 406,313 | 321,423 | 4,063.13 | 3,214.23 |
| radix-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 404,473 | 319,583 | 4,044.73 | 3,195.83 |
| radix-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 1,029,224,430 | 1,028,370,530 | 102,922.44 | 102,837.05 |
| radix-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 7,178,899 | 7,093,509 | 224,340.59 | 221,672.16 |
| radix-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 258,159 | 173,269 | 258,159 | 173,269 |
| radix-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 97,568 | 12,678 | 97,568 | 12,678 |
| radix-map | retained | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 182,089 | 97,199 | 60,696.33 | 32,399.67 |
| radix-map | retained | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 187,380 | 102,127 | 187,380 | 102,127 |
| radix-map | retained | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 425,723 | 340,215 | 16,373.96 | 13,085.19 |
| radix-map | retained | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 398,165 | 312,657 | 19,908.25 | 15,632.85 |
| radix-map | retained | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 343,166 | 258,037 | 22,877.73 | 17,202.47 |
| radix-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 29,533,647 | 29,448,757 | 2,953.36 | 2,944.88 |
| radix-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 23,887,170 | 23,802,280 | 2,388.72 | 2,380.23 |
| radix-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 633,093 | 547,703 | 633,093 | 547,703 |
| radix-map | retained | 10,000 | first | 1 / calls | 1 | 288,761 | 203,871 | 288,761 | 203,871 |
| radix-map | retained | 10,000 | get_hit_batch32 | 32 / keys | 1 | 1,820,729 | 1,735,839 | 56,897.78 | 54,244.97 |
| radix-map | retained | 10,000 | get_hit_single | 1 / calls | 1 | 258,646 | 173,756 | 258,646 | 173,756 |
| radix-map | retained | 10,000 | get_miss_batch32 | 32 / keys | 1 | 186,132 | 101,242 | 5,816.62 | 3,163.81 |
| radix-map | retained | 10,000 | get_miss_single | 1 / calls | 1 | 97,570 | 12,680 | 97,570 | 12,680 |
| radix-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 629,608 | 544,218 | 629,608 | 544,218 |
| radix-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 1,901,950 | 1,816,182 | 59,435.94 | 56,755.69 |
| radix-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 559,727 | 473,866 | 559,727 | 473,866 |
| radix-map | retained | 10,000 | is_empty | 1 / calls | 1 | 95,456 | 10,566 | 95,456 | 10,566 |
| radix-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 32,117,210 | 32,032,320 | 3,211.72 | 3,203.23 |
| radix-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,818,460 | 1,733,570 | 56,826.88 | 54,174.06 |
| radix-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 27,287,531 | 27,202,641 | 2,728.75 | 2,720.26 |
| radix-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 29,323,508 | 29,238,618 | 2,932.35 | 2,923.86 |
| radix-map | retained | 10,000 | last | 1 / calls | 1 | 188,086 | 103,196 | 188,086 | 103,196 |
| radix-map | retained | 10,000 | len | 1 / calls | 1 | 95,443 | 10,553 | 95,443 | 10,553 |
| radix-map | retained | 10,000 | longest_prefix_hit | 1 / calls | 1 | 260,050 | 175,160 | 260,050 | 175,160 |
| radix-map | retained | 10,000 | longest_prefix_miss | 1 / calls | 1 | 97,148 | 12,258 | 97,148 | 12,258 |
| radix-map | retained | 10,000 | new_empty | 1 / calls | 1 | 245,140 | 157,865 | 245,140 | 157,865 |
| radix-map | retained | 10,000 | page_first32 | 32 / entries | 1 | 1,827,915 | 1,742,895 | 57,122.34 | 54,465.47 |
| radix-map | retained | 10,000 | page_seek75_next32 | 32 / entries | 1 | 1,747,827 | 1,662,807 | 54,619.59 | 51,962.72 |
| radix-map | retained | 10,000 | populate | 10,000 / entry | 20 | 576,322,887 | 574,612,954 | 57,632.29 | 57,461.30 |
| radix-map | retained | 10,000 | prefix_iter_group | 256 / entries | 1 | 3,103,017 | 3,018,127 | 12,121.16 | 11,789.56 |
| radix-map | retained | 10,000 | prefix_miss | 1 / calls | 1 | 113,438 | 28,548 | 113,438 | 28,548 |
| radix-map | retained | 10,000 | prefix_page32 | 32 / entries | 1 | 1,640,722 | 1,555,702 | 51,272.56 | 48,615.69 |
| radix-map | retained | 10,000 | put_existing_single | 1 / calls | 1 | 628,895 | 543,505 | 628,895 | 543,505 |
| radix-map | retained | 10,000 | put_new_single | 1 / calls | 1 | 559,014 | 473,153 | 559,014 | 473,153 |
| radix-map | retained | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 1,792,527 | 1,707,637 | 56,016.47 | 53,363.66 |
| radix-map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 1,793,994 | 1,708,974 | 56,062.31 | 53,405.44 |
| radix-map | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 581,649 | 496,259 | 581,649 | 496,259 |
| radix-map | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 106,423 | 21,033 | 106,423 | 21,033 |
| radix-map | retained | 10,000 | storage | 1 / calls | 1 | 94,514 | 9,624 | 94,514 | 9,624 |
| radix-map | retained | 10,000 | swap_existing_single | 1 / calls | 1 | 633,080 | 547,690 | 633,080 | 547,690 |
| radix-map | retained | 10,000 | swap_new_single | 1 / calls | 1 | 562,160 | 476,299 | 562,160 | 476,299 |
| radix-map | retained | 10,000 | take_hit_single | 1 / calls | 1 | 585,124 | 499,734 | 585,124 | 499,734 |
| radix-map | retained | 10,000 | take_miss_single | 1 / calls | 1 | 97,304 | 11,914 | 97,304 | 11,914 |
| radix-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 31,956,773 | 31,871,883 | 3,195.68 | 3,187.19 |
| radix-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 29,323,190 | 29,238,300 | 2,932.32 | 2,923.83 |
| radix-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 23,887,536 | 23,802,646 | 2,388.75 | 2,380.26 |
| radix-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 23,786,696 | 23,701,806 | 2,378.67 | 2,370.18 |
| radix-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 17,883,290,808 | 17,874,922,588 | 178,832.91 | 178,749.23 |
| radix-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 10,449,284 | 10,363,894 | 326,540.12 | 323,871.69 |
| radix-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 338,770 | 253,880 | 338,770 | 253,880 |
| radix-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 258,047 | 173,157 | 258,047 | 173,157 |
| radix-map | retained | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 182,089 | 97,199 | 60,696.33 | 32,399.67 |
| radix-map | retained | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 187,380 | 102,127 | 187,380 | 102,127 |
| radix-map | retained | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 425,723 | 340,215 | 16,373.96 | 13,085.19 |
| radix-map | retained | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 398,165 | 312,657 | 19,908.25 | 15,632.85 |
| radix-map | retained | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 343,166 | 258,037 | 22,877.73 | 17,202.47 |
| radix-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 293,488,109 | 293,403,219 | 2,934.88 | 2,934.03 |
| radix-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 236,988,032 | 236,903,142 | 2,369.88 | 2,369.03 |
| radix-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 730,496 | 645,106 | 730,496 | 645,106 |
| radix-map | retained | 100,000 | first | 1 / calls | 1 | 385,829 | 300,939 | 385,829 | 300,939 |
| radix-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 4,640,116 | 4,555,226 | 145,003.62 | 142,350.81 |
| radix-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 339,257 | 254,367 | 339,257 | 254,367 |
| radix-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 361,460 | 276,570 | 11,295.62 | 8,642.81 |
| radix-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 258,049 | 173,159 | 258,049 | 173,159 |
| radix-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 726,400 | 641,010 | 726,400 | 641,010 |
| radix-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 3,741,479 | 3,656,089 | 116,921.22 | 114,252.78 |
| radix-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 754,930 | 669,540 | 754,930 | 669,540 |
| radix-map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,456 | 10,566 | 95,456 | 10,566 |
| radix-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 341,787,866 | 341,702,976 | 3,417.88 | 3,417.03 |
| radix-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,562,626 | 2,477,736 | 80,082.06 | 77,429.25 |
| radix-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 293,488,187 | 293,403,297 | 2,934.88 | 2,934.03 |
| radix-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 291,387,970 | 291,303,080 | 2,913.88 | 2,913.03 |
| radix-map | retained | 100,000 | last | 1 / calls | 1 | 375,034 | 290,144 | 375,034 | 290,144 |
| radix-map | retained | 100,000 | len | 1 / calls | 1 | 95,443 | 10,553 | 95,443 | 10,553 |
| radix-map | retained | 100,000 | longest_prefix_hit | 1 / calls | 1 | 340,663 | 255,773 | 340,663 | 255,773 |
| radix-map | retained | 100,000 | longest_prefix_miss | 1 / calls | 1 | 257,629 | 172,739 | 257,629 | 172,739 |
| radix-map | retained | 100,000 | new_empty | 1 / calls | 1 | 245,140 | 157,865 | 245,140 | 157,865 |
| radix-map | retained | 100,000 | page_first32 | 32 / entries | 1 | 2,564,920 | 2,479,900 | 80,153.75 | 77,496.88 |
| radix-map | retained | 100,000 | page_seek75_next32 | 32 / entries | 1 | 3,090,910 | 3,005,890 | 96,590.94 | 93,934.06 |
| radix-map | retained | 100,000 | populate | 100,000 / entry | 196 | 11,432,487,335 | 11,415,723,825 | 114,324.87 | 114,157.24 |
| radix-map | retained | 100,000 | prefix_iter_group | 256 / entries | 1 | 13,812,431 | 13,727,541 | 53,954.81 | 53,623.21 |
| radix-map | retained | 100,000 | prefix_miss | 1 / calls | 1 | 103,555 | 18,665 | 103,555 | 18,665 |
| radix-map | retained | 100,000 | prefix_page32 | 32 / entries | 1 | 2,910,281 | 2,825,261 | 90,946.28 | 88,289.41 |
| radix-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 725,687 | 640,297 | 725,687 | 640,297 |
| radix-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 754,217 | 668,827 | 754,217 | 668,827 |
| radix-map | retained | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 3,092,167 | 3,007,277 | 96,630.22 | 93,977.41 |
| radix-map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 3,093,888 | 3,008,868 | 96,684 | 94,027.12 |
| radix-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 782,274 | 696,884 | 782,274 | 696,884 |
| radix-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 293,497 | 208,107 | 293,497 | 208,107 |
| radix-map | retained | 100,000 | storage | 1 / calls | 1 | 94,514 | 9,624 | 94,514 | 9,624 |
| radix-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 730,483 | 645,093 | 730,483 | 645,093 |
| radix-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 757,842 | 672,452 | 757,842 | 672,452 |
| radix-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 786,360 | 700,970 | 786,360 | 700,970 |
| radix-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 257,783 | 172,393 | 257,783 | 172,393 |
| radix-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 340,187,429 | 340,102,539 | 3,401.87 | 3,401.03 |
| radix-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 291,387,652 | 291,302,762 | 2,913.88 | 2,913.03 |
| radix-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 236,988,192 | 236,903,302 | 2,369.88 | 2,369.03 |
| radix-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 235,987,558 | 235,902,668 | 2,359.88 | 2,359.03 |
| radix-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 8,689,581 | 8,603,841 | 86,895.81 | 86,038.41 |
| radix-map | stable | 100 | clear_step32 | 32 / entries | 1 | 3,168,080 | 3,082,340 | 99,002.50 | 96,323.12 |
| radix-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 103,868 | 18,628 | 103,868 | 18,628 |
| radix-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 102,985 | 17,745 | 102,985 | 17,745 |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 184,492 | 99,380 | 61,497.33 | 33,126.67 |
| radix-map | stable | 100 | corpus32_longest_prefix | 1 / calls | 1 | 272,436 | 186,940 | 272,436 | 186,940 |
| radix-map | stable | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 528,832 | 442,935 | 20,339.69 | 17,035.96 |
| radix-map | stable | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 497,606 | 412,036 | 24,880.30 | 20,601.80 |
| radix-map | stable | 100 | corpus32_range | 15 / auxiliary entries | 1 | 439,791 | 354,034 | 29,319.40 | 23,602.27 |
| radix-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 462,528 | 377,288 | 4,625.28 | 3,772.88 |
| radix-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 458,461 | 373,221 | 4,584.61 | 3,732.21 |
| radix-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 391,139 | 305,399 | 391,139 | 305,399 |
| radix-map | stable | 100 | first | 1 / calls | 1 | 206,004 | 120,764 | 206,004 | 120,764 |
| radix-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 422,313 | 337,073 | 13,197.28 | 10,533.53 |
| radix-map | stable | 100 | get_hit_single | 1 / calls | 1 | 184,471 | 99,231 | 184,471 | 99,231 |
| radix-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 305,575 | 220,335 | 9,549.22 | 6,885.47 |
| radix-map | stable | 100 | get_miss_single | 1 / calls | 1 | 102,991 | 17,751 | 102,991 | 17,751 |
| radix-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 384,116 | 298,376 | 384,116 | 298,376 |
| radix-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 1,682,904 | 1,597,164 | 52,590.75 | 49,911.38 |
| radix-map | stable | 100 | insert_new_single | 1 / calls | 1 | 392,809 | 307,069 | 392,809 | 307,069 |
| radix-map | stable | 100 | is_empty | 1 / calls | 1 | 96,320 | 11,094 | 96,320 | 11,094 |
| radix-map | stable | 100 | iter_full | 100 / entries | 1 | 540,801 | 455,561 | 5,408.01 | 4,555.61 |
| radix-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 310,145 | 224,905 | 9,692.03 | 7,028.28 |
| radix-map | stable | 100 | keys_full | 100 / entries | 1 | 462,812 | 377,572 | 4,628.12 | 3,775.72 |
| radix-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 460,289 | 375,049 | 4,602.89 | 3,750.49 |
| radix-map | stable | 100 | last | 1 / calls | 1 | 202,261 | 117,021 | 202,261 | 117,021 |
| radix-map | stable | 100 | len | 1 / calls | 1 | 96,307 | 11,081 | 96,307 | 11,081 |
| radix-map | stable | 100 | longest_prefix_hit | 1 / calls | 1 | 185,984 | 100,744 | 185,984 | 100,744 |
| radix-map | stable | 100 | longest_prefix_miss | 1 / calls | 1 | 102,567 | 17,327 | 102,567 | 17,327 |
| radix-map | stable | 100 | new_empty | 1 / calls | 1 | 407,481 | 319,984 | 407,481 | 319,984 |
| radix-map | stable | 100 | page_first32 | 32 / entries | 1 | 318,630 | 233,379 | 9,957.19 | 7,293.09 |
| radix-map | stable | 100 | page_seek75_next32 | 24 / entries | 1 | 351,317 | 266,066 | 14,638.21 | 11,086.08 |
| radix-map | stable | 100 | populate | 100 / entry | 1 | 3,535,243 | 3,449,172 | 35,352.43 | 34,491.72 |
| radix-map | stable | 100 | prefix_iter_group | 100 / entries | 1 | 679,807 | 594,567 | 6,798.07 | 5,945.67 |
| radix-map | stable | 100 | prefix_miss | 1 / calls | 1 | 140,709 | 55,469 | 140,709 | 55,469 |
| radix-map | stable | 100 | prefix_page32 | 32 / entries | 1 | 358,019 | 272,768 | 11,188.09 | 8,524 |
| radix-map | stable | 100 | put_existing_single | 1 / calls | 1 | 383,403 | 297,663 | 383,403 | 297,663 |
| radix-map | stable | 100 | put_new_single | 1 / calls | 1 | 392,096 | 306,356 | 392,096 | 306,356 |
| radix-map | stable | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 387,771 | 302,531 | 15,510.84 | 12,101.24 |
| radix-map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 391,348 | 306,097 | 15,653.92 | 12,243.88 |
| radix-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 401,919 | 316,179 | 401,919 | 316,179 |
| radix-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 199,266 | 113,526 | 199,266 | 113,526 |
| radix-map | stable | 100 | storage | 1 / calls | 1 | 95,498 | 10,272 | 95,498 | 10,272 |
| radix-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 391,126 | 305,386 | 391,126 | 305,386 |
| radix-map | stable | 100 | swap_new_single | 1 / calls | 1 | 396,142 | 310,402 | 396,142 | 310,402 |
| radix-map | stable | 100 | take_hit_single | 1 / calls | 1 | 409,161 | 323,421 | 409,161 | 323,421 |
| radix-map | stable | 100 | take_miss_single | 1 / calls | 1 | 182,675 | 96,935 | 182,675 | 96,935 |
| radix-map | stable | 100 | try_next_full | 100 / entries | 1 | 538,764 | 453,524 | 5,387.64 | 4,535.24 |
| radix-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 459,971 | 374,731 | 4,599.71 | 3,747.31 |
| radix-map | stable | 100 | values_full | 100 / entries | 1 | 458,827 | 373,587 | 4,588.27 | 3,735.87 |
| radix-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 456,987 | 371,747 | 4,569.87 | 3,717.47 |
| radix-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 1,172,193,033 | 1,171,335,633 | 117,219.30 | 117,133.56 |
| radix-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 7,308,934 | 7,223,194 | 228,404.19 | 225,724.81 |
| radix-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 106,612 | 21,389 | 106,612 | 21,389 |
| radix-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 101,697 | 16,440 | 101,697 | 16,440 |
| radix-map | stable | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 184,698 | 99,500 | 61,566 | 33,166.67 |
| radix-map | stable | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 272,249 | 186,774 | 272,249 | 186,774 |
| radix-map | stable | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 533,946 | 448,244 | 20,536.38 | 17,240.15 |
| radix-map | stable | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 499,738 | 414,257 | 24,986.90 | 20,712.85 |
| radix-map | stable | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 441,277 | 355,677 | 29,418.47 | 23,711.80 |
| radix-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 31,390,629 | 31,305,389 | 3,139.06 | 3,130.54 |
| radix-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 28,758,424 | 28,673,184 | 2,875.84 | 2,867.32 |
| radix-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 805,632 | 719,892 | 805,632 | 719,892 |
| radix-map | stable | 10,000 | first | 1 / calls | 1 | 218,301 | 133,061 | 218,301 | 133,061 |
| radix-map | stable | 10,000 | get_hit_batch32 | 32 / keys | 1 | 1,679,075 | 1,593,953 | 52,471.09 | 49,811.03 |
| radix-map | stable | 10,000 | get_hit_single | 1 / calls | 1 | 188,263 | 103,023 | 188,263 | 103,023 |
| radix-map | stable | 10,000 | get_miss_batch32 | 32 / keys | 1 | 320,150 | 235,038 | 10,004.69 | 7,344.94 |
| radix-map | stable | 10,000 | get_miss_single | 1 / calls | 1 | 101,699 | 16,442 | 101,699 | 16,442 |
| radix-map | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 716,749 | 631,009 | 716,749 | 631,009 |
| radix-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 2,055,385 | 1,969,321 | 64,230.78 | 61,541.28 |
| radix-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 720,288 | 634,060 | 720,288 | 634,060 |
| radix-map | stable | 10,000 | is_empty | 1 / calls | 1 | 96,440 | 11,214 | 96,440 | 11,214 |
| radix-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 36,988,464 | 36,903,224 | 3,698.85 | 3,690.32 |
| radix-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,682,322 | 1,597,082 | 52,572.56 | 49,908.81 |
| radix-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 29,144,513 | 29,059,273 | 2,914.45 | 2,905.93 |
| radix-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 31,180,490 | 31,095,250 | 3,118.05 | 3,109.53 |
| radix-map | stable | 10,000 | last | 1 / calls | 1 | 192,456 | 107,199 | 192,456 | 107,199 |
| radix-map | stable | 10,000 | len | 1 / calls | 1 | 96,427 | 11,201 | 96,427 | 11,201 |
| radix-map | stable | 10,000 | longest_prefix_hit | 1 / calls | 1 | 188,615 | 103,379 | 188,615 | 103,379 |
| radix-map | stable | 10,000 | longest_prefix_miss | 1 / calls | 1 | 101,273 | 16,016 | 101,273 | 16,016 |
| radix-map | stable | 10,000 | new_empty | 1 / calls | 1 | 407,481 | 319,984 | 407,481 | 319,984 |
| radix-map | stable | 10,000 | page_first32 | 32 / entries | 1 | 1,691,265 | 1,606,014 | 52,852.03 | 50,187.94 |
| radix-map | stable | 10,000 | page_seek75_next32 | 32 / entries | 1 | 1,692,388 | 1,607,137 | 52,887.12 | 50,223.03 |
| radix-map | stable | 10,000 | populate | 10,000 / entry | 20 | 613,171,330 | 611,456,534 | 61,317.13 | 61,145.65 |
| radix-map | stable | 10,000 | prefix_iter_group | 256 / entries | 1 | 3,310,185 | 3,224,945 | 12,930.41 | 12,597.44 |
| radix-map | stable | 10,000 | prefix_miss | 1 / calls | 1 | 117,232 | 31,975 | 117,232 | 31,975 |
| radix-map | stable | 10,000 | prefix_page32 | 32 / entries | 1 | 1,745,188 | 1,659,937 | 54,537.12 | 51,873.03 |
| radix-map | stable | 10,000 | put_existing_single | 1 / calls | 1 | 716,036 | 630,296 | 716,036 | 630,296 |
| radix-map | stable | 10,000 | put_new_single | 1 / calls | 1 | 719,575 | 633,347 | 719,575 | 633,347 |
| radix-map | stable | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 1,736,193 | 1,650,953 | 54,256.03 | 51,592.28 |
| radix-map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 1,739,120 | 1,653,869 | 54,347.50 | 51,683.41 |
| radix-map | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 754,889 | 669,149 | 754,889 | 669,149 |
| radix-map | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 190,471 | 104,714 | 190,471 | 104,714 |
| radix-map | stable | 10,000 | storage | 1 / calls | 1 | 95,498 | 10,272 | 95,498 | 10,272 |
| radix-map | stable | 10,000 | swap_existing_single | 1 / calls | 1 | 805,619 | 719,879 | 805,619 | 719,879 |
| radix-map | stable | 10,000 | swap_new_single | 1 / calls | 1 | 724,106 | 637,878 | 724,106 | 637,878 |
| radix-map | stable | 10,000 | take_hit_single | 1 / calls | 1 | 763,991 | 678,251 | 763,991 | 678,251 |
| radix-map | stable | 10,000 | take_miss_single | 1 / calls | 1 | 181,383 | 95,626 | 181,383 | 95,626 |
| radix-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 36,828,027 | 36,742,787 | 3,682.80 | 3,674.28 |
| radix-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 31,180,172 | 31,094,932 | 3,118.02 | 3,109.49 |
| radix-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 28,758,790 | 28,673,550 | 2,875.88 | 2,867.36 |
| radix-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 28,657,950 | 28,572,710 | 2,865.80 | 2,857.27 |
| radix-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 19,757,261,806 | 19,748,859,286 | 197,572.62 | 197,488.59 |
| radix-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 11,389,057 | 11,303,317 | 355,908.03 | 353,228.66 |
| radix-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 108,109 | 22,886 | 108,109 | 22,886 |
| radix-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 107,226 | 22,003 | 107,226 | 22,003 |
| radix-map | stable | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 184,698 | 99,500 | 61,566 | 33,166.67 |
| radix-map | stable | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 272,249 | 186,774 | 272,249 | 186,774 |
| radix-map | stable | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 533,946 | 448,244 | 20,536.38 | 17,240.15 |
| radix-map | stable | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 499,738 | 414,257 | 24,986.90 | 20,712.85 |
| radix-map | stable | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 441,277 | 355,677 | 29,418.47 | 23,711.80 |
| radix-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 311,214,481 | 311,129,241 | 3,112.14 | 3,111.29 |
| radix-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 284,858,834 | 284,773,594 | 2,848.59 | 2,847.74 |
| radix-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 825,753 | 740,013 | 825,753 | 740,013 |
| radix-map | stable | 100,000 | first | 1 / calls | 1 | 235,045 | 149,805 | 235,045 | 149,805 |
| radix-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 3,034,698 | 2,949,576 | 94,834.31 | 92,174.25 |
| radix-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 188,473 | 103,233 | 188,473 | 103,233 |
| radix-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 660,208 | 575,086 | 20,631.50 | 17,971.44 |
| radix-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 106,993 | 21,753 | 106,993 | 21,753 |
| radix-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 734,393 | 648,653 | 734,393 | 648,653 |
| radix-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 4,208,704 | 4,123,082 | 131,522 | 128,846.31 |
| radix-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 845,163 | 759,423 | 845,163 | 759,423 |
| radix-map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,440 | 11,214 | 96,440 | 11,214 |
| radix-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 389,658,668 | 389,573,428 | 3,896.59 | 3,895.73 |
| radix-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,586,164 | 2,500,924 | 80,817.62 | 78,153.88 |
| radix-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 311,214,559 | 311,129,319 | 3,112.15 | 3,111.29 |
| radix-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 309,114,342 | 309,029,102 | 3,091.14 | 3,090.29 |
| radix-map | stable | 100,000 | last | 1 / calls | 1 | 224,250 | 139,010 | 224,250 | 139,010 |
| radix-map | stable | 100,000 | len | 1 / calls | 1 | 96,427 | 11,201 | 96,427 | 11,201 |
| radix-map | stable | 100,000 | longest_prefix_hit | 1 / calls | 1 | 190,114 | 104,878 | 190,114 | 104,878 |
| radix-map | stable | 100,000 | longest_prefix_miss | 1 / calls | 1 | 106,808 | 21,572 | 106,808 | 21,572 |
| radix-map | stable | 100,000 | new_empty | 1 / calls | 1 | 407,481 | 319,984 | 407,481 | 319,984 |
| radix-map | stable | 100,000 | page_first32 | 32 / entries | 1 | 2,588,458 | 2,503,088 | 80,889.31 | 78,221.50 |
| radix-map | stable | 100,000 | page_seek75_next32 | 32 / entries | 1 | 2,718,663 | 2,633,293 | 84,958.22 | 82,290.41 |
| radix-map | stable | 100,000 | populate | 100,000 / entry | 196 | 12,219,367,522 | 12,202,560,692 | 122,193.68 | 122,025.61 |
| radix-map | stable | 100,000 | prefix_iter_group | 256 / entries | 1 | 13,299,219 | 13,213,979 | 51,950.07 | 51,617.11 |
| radix-map | stable | 100,000 | prefix_miss | 1 / calls | 1 | 104,739 | 19,513 | 104,739 | 19,513 |
| radix-map | stable | 100,000 | prefix_page32 | 32 / entries | 1 | 3,013,585 | 2,928,215 | 94,174.53 | 91,506.72 |
| radix-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 733,680 | 647,940 | 733,680 | 647,940 |
| radix-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 844,450 | 758,710 | 844,450 | 758,710 |
| radix-map | stable | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 2,792,740 | 2,707,500 | 87,273.12 | 84,609.38 |
| radix-map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 2,801,682 | 2,716,312 | 87,552.56 | 84,884.75 |
| radix-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 798,063 | 712,323 | 798,063 | 712,323 |
| radix-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 223,838 | 138,098 | 223,838 | 138,098 |
| radix-map | stable | 100,000 | storage | 1 / calls | 1 | 95,498 | 10,272 | 95,498 | 10,272 |
| radix-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 825,740 | 740,000 | 825,740 | 740,000 |
| radix-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 854,837 | 769,097 | 854,837 | 769,097 |
| radix-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 809,417 | 723,677 | 809,417 | 723,677 |
| radix-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 188,124 | 102,384 | 188,124 | 102,384 |
| radix-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 388,058,231 | 387,972,991 | 3,880.58 | 3,879.73 |
| radix-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 309,114,024 | 309,028,784 | 3,091.14 | 3,090.29 |
| radix-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 284,858,994 | 284,773,754 | 2,848.59 | 2,847.74 |
| radix-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 283,858,360 | 283,773,120 | 2,838.58 | 2,837.73 |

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
- Archived raw-file SHA-256: `a034af7bd7f8d7bff9a8d1e98168b04940c1f006b4d658757a3d7cee576a4e6a` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [radix-map-retained](artifacts/radix-map-retained.wasm) | 1,081,127 | `43a2510034144d834896b7fe27b90c6e2c1134edaf7e04d213b5df19d8313af8` |
| [radix-map-stable](artifacts/radix-map-stable.wasm) | 1,081,180 | `a2877a964abbd5a1d80898f5262b2ccad95973077422af2d018efffd3da77a07` |
