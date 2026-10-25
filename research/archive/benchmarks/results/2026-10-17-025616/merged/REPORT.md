# cdk-rsx collection API benchmark — 2026-10-17 02:57:21 UTC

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
| hash-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 3,049,606 | 2,963,832 | 30,496.06 | 29,638.32 |
| hash-map | retained | 100 | clear_step32 | 32 / entries | 1 | 1,242,541 | 1,156,767 | 38,829.41 | 36,148.97 |
| hash-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 104,878 | 19,051 | 104,878 | 19,051 |
| hash-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 103,672 | 17,845 | 103,672 | 17,845 |
| hash-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 426,850 | 341,023 | 4,268.50 | 3,410.23 |
| hash-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 465,948 | 380,121 | 4,659.48 | 3,801.21 |
| hash-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 188,877 | 103,103 | 188,877 | 103,103 |
| hash-map | retained | 100 | edit_miss_single | 1 / calls | 1 | 102,218 | 16,444 | 102,218 | 16,444 |
| hash-map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 858,347 | 772,334 | 26,823.34 | 24,135.44 |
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
| hash-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 985,156 | 899,029 | 30,786.12 | 28,094.66 |
| hash-map | retained | 100 | insert_new_single | 1 / calls | 1 | 217,749 | 131,649 | 217,749 | 131,649 |
| hash-map | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 204,660 | 118,886 | 204,660 | 118,886 |
| hash-map | retained | 100 | is_empty | 1 / calls | 1 | 96,852 | 11,409 | 96,852 | 11,409 |
| hash-map | retained | 100 | iter_full | 100 / entries | 1 | 466,740 | 380,913 | 4,667.40 | 3,809.13 |
| hash-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 301,214 | 215,288 | 9,412.94 | 6,727.75 |
| hash-map | retained | 100 | keys_full | 100 / entries | 1 | 427,560 | 341,733 | 4,275.60 | 3,417.33 |
| hash-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 426,672 | 340,845 | 4,266.72 | 3,408.45 |
| hash-map | retained | 100 | len | 1 / calls | 1 | 96,859 | 11,416 | 96,859 | 11,416 |
| hash-map | retained | 100 | new_empty | 1 / calls | 1 | 242,277 | 155,002 | 242,277 | 155,002 |
| hash-map | retained | 100 | populate | 100 / entry | 1 | 2,358,447 | 2,272,256 | 23,584.47 | 22,722.56 |
| hash-map | retained | 100 | put_existing_single | 1 / calls | 1 | 187,168 | 101,394 | 187,168 | 101,394 |
| hash-map | retained | 100 | put_new_single | 1 / calls | 1 | 217,035 | 130,935 | 217,035 | 130,935 |
| hash-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 190,896 | 105,122 | 190,896 | 105,122 |
| hash-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,067 | 16,293 | 102,067 | 16,293 |
| hash-map | retained | 100 | replace_hit_single | 1 / calls | 1 | 188,888 | 103,114 | 188,888 | 103,114 |
| hash-map | retained | 100 | replace_miss_single | 1 / calls | 1 | 102,234 | 16,460 | 102,234 | 16,460 |
| hash-map | retained | 100 | storage | 1 / calls | 1 | 95,475 | 10,032 | 95,475 | 10,032 |
| hash-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 188,249 | 102,475 | 188,249 | 102,475 |
| hash-map | retained | 100 | swap_new_single | 1 / calls | 1 | 217,740 | 131,640 | 217,740 | 131,640 |
| hash-map | retained | 100 | take_hit_single | 1 / calls | 1 | 191,233 | 105,459 | 191,233 | 105,459 |
| hash-map | retained | 100 | take_miss_single | 1 / calls | 1 | 102,023 | 16,249 | 102,023 | 16,249 |
| hash-map | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 858,123 | 772,110 | 26,816.34 | 24,128.44 |
| hash-map | retained | 100 | try_next_full | 100 / entries | 1 | 466,543 | 380,716 | 4,665.43 | 3,807.16 |
| hash-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 426,342 | 340,515 | 4,263.42 | 3,405.15 |
| hash-map | retained | 100 | upsert_existing_single | 1 / calls | 1 | 188,781 | 103,007 | 188,781 | 103,007 |
| hash-map | retained | 100 | upsert_new_single | 1 / calls | 1 | 218,257 | 132,157 | 218,257 | 132,157 |
| hash-map | retained | 100 | values_full | 100 / entries | 1 | 466,358 | 380,531 | 4,663.58 | 3,805.31 |
| hash-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 465,333 | 379,506 | 4,653.33 | 3,795.06 |
| hash-map | retained | 10,000 | all_false | 1 / calls | 1 | 606,875 | 521,048 | 606,875 | 521,048 |
| hash-map | retained | 10,000 | all_true | 1 / calls | 1 | 34,630,153 | 34,544,326 | 34,630,153 | 34,544,326 |
| hash-map | retained | 10,000 | any_false | 1 / calls | 1 | 34,640,105 | 34,554,278 | 34,640,105 | 34,554,278 |
| hash-map | retained | 10,000 | any_true | 1 / calls | 1 | 21,982,516 | 21,896,689 | 21,982,516 | 21,896,689 |
| hash-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 436,841,314 | 435,983,585 | 43,684.13 | 43,598.36 |
| hash-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 4,007,522 | 3,921,748 | 125,235.06 | 122,554.62 |
| hash-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 347,634 | 261,807 | 347,634 | 261,807 |
| hash-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 267,069 | 181,242 | 267,069 | 181,242 |
| hash-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 30,968,804 | 30,882,977 | 3,096.88 | 3,088.30 |
| hash-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 34,878,802 | 34,792,975 | 3,487.88 | 3,479.30 |
| hash-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 511,237 | 425,463 | 511,237 | 425,463 |
| hash-map | retained | 10,000 | edit_miss_single | 1 / calls | 1 | 265,615 | 179,841 | 265,615 | 179,841 |
| hash-map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,733,747 | 3,647,615 | 116,679.59 | 113,987.97 |
| hash-map | retained | 10,000 | find_hit | 1 / calls | 1 | 21,977,538 | 21,891,711 | 21,977,538 | 21,891,711 |
| hash-map | retained | 10,000 | find_miss | 1 / calls | 1 | 34,629,410 | 34,543,583 | 34,629,410 | 34,543,583 |
| hash-map | retained | 10,000 | fold_full | 10,000 / entries | 1 | 35,589,352 | 35,503,525 | 3,558.94 | 3,550.35 |
| hash-map | retained | 10,000 | for_each_full | 10,000 / entries | 1 | 34,859,406 | 34,773,579 | 3,485.94 | 3,477.36 |
| hash-map | retained | 10,000 | get_hit_batch32 | 32 / keys | 1 | 1,783,670 | 1,697,988 | 55,739.69 | 53,062.12 |
| hash-map | retained | 10,000 | get_hit_single | 1 / calls | 1 | 348,053 | 262,226 | 348,053 | 262,226 |
| hash-map | retained | 10,000 | get_key_value_hit | 1 / calls | 1 | 348,968 | 263,141 | 348,968 | 263,141 |
| hash-map | retained | 10,000 | get_key_value_miss | 1 / calls | 1 | 267,650 | 181,823 | 267,650 | 181,823 |
| hash-map | retained | 10,000 | get_miss_batch32 | 32 / keys | 1 | 1,575,831 | 1,490,149 | 49,244.72 | 46,567.16 |
| hash-map | retained | 10,000 | get_miss_single | 1 / calls | 1 | 267,308 | 181,481 | 267,308 | 181,481 |
| hash-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 510,242 | 424,468 | 510,242 | 424,468 |
| hash-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 3,842,226 | 3,756,240 | 120,069.56 | 117,382.50 |
| hash-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 626,113 | 540,013 | 626,113 | 540,013 |
| hash-map | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 951,764 | 865,664 | 951,764 | 865,664 |
| hash-map | retained | 10,000 | is_empty | 1 / calls | 1 | 96,972 | 11,529 | 96,972 | 11,529 |
| hash-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 34,918,573 | 34,832,746 | 3,491.86 | 3,483.27 |
| hash-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,446,496 | 1,360,814 | 45,203 | 42,525.44 |
| hash-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 30,968,893 | 30,883,066 | 3,096.89 | 3,088.31 |
| hash-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 30,919,126 | 30,833,299 | 3,091.91 | 3,083.33 |
| hash-map | retained | 10,000 | len | 1 / calls | 1 | 96,979 | 11,536 | 96,979 | 11,536 |
| hash-map | retained | 10,000 | new_empty | 1 / calls | 1 | 242,277 | 155,002 | 242,277 | 155,002 |
| hash-map | retained | 10,000 | populate | 10,000 / entry | 20 | 277,980,252 | 276,255,544 | 27,798.03 | 27,625.55 |
| hash-map | retained | 10,000 | put_existing_single | 1 / calls | 1 | 509,528 | 423,754 | 509,528 | 423,754 |
| hash-map | retained | 10,000 | put_new_single | 1 / calls | 1 | 625,399 | 539,299 | 625,399 | 539,299 |
| hash-map | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 770,768 | 684,994 | 770,768 | 684,994 |
| hash-map | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 265,464 | 179,690 | 265,464 | 179,690 |
| hash-map | retained | 10,000 | replace_hit_single | 1 / calls | 1 | 511,248 | 425,474 | 511,248 | 425,474 |
| hash-map | retained | 10,000 | replace_miss_single | 1 / calls | 1 | 265,631 | 179,857 | 265,631 | 179,857 |
| hash-map | retained | 10,000 | storage | 1 / calls | 1 | 95,475 | 10,032 | 95,475 | 10,032 |
| hash-map | retained | 10,000 | swap_existing_single | 1 / calls | 1 | 510,609 | 424,835 | 510,609 | 424,835 |
| hash-map | retained | 10,000 | swap_new_single | 1 / calls | 1 | 626,104 | 540,004 | 626,104 | 540,004 |
| hash-map | retained | 10,000 | take_hit_single | 1 / calls | 1 | 771,105 | 685,331 | 771,105 | 685,331 |
| hash-map | retained | 10,000 | take_miss_single | 1 / calls | 1 | 265,420 | 179,646 | 265,420 | 179,646 |
| hash-map | retained | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,732,277 | 3,646,177 | 116,633.66 | 113,943.03 |
| hash-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 34,898,576 | 34,812,749 | 3,489.86 | 3,481.27 |
| hash-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 30,918,796 | 30,832,969 | 3,091.88 | 3,083.30 |
| hash-map | retained | 10,000 | upsert_existing_single | 1 / calls | 1 | 511,141 | 425,367 | 511,141 | 425,367 |
| hash-map | retained | 10,000 | upsert_new_single | 1 / calls | 1 | 626,621 | 540,521 | 626,621 | 540,521 |
| hash-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 34,878,591 | 34,792,764 | 3,487.86 | 3,479.28 |
| hash-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 34,818,787 | 34,732,960 | 3,481.88 | 3,473.30 |
| hash-map | retained | 100,000 | all_false | 1 / calls | 1 | 521,841 | 436,014 | 521,841 | 436,014 |
| hash-map | retained | 100,000 | all_true | 1 / calls | 1 | 375,743,163 | 375,657,336 | 375,743,163 | 375,657,336 |
| hash-map | retained | 100,000 | any_false | 1 / calls | 1 | 375,843,115 | 375,757,288 | 375,843,115 | 375,757,288 |
| hash-map | retained | 100,000 | any_true | 1 / calls | 1 | 105,432,317 | 105,346,490 | 105,432,317 | 105,346,490 |
| hash-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 7,640,046,892 | 7,631,641,051 | 76,400.47 | 76,316.41 |
| hash-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 7,314,694 | 7,228,920 | 228,584.19 | 225,903.75 |
| hash-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 429,400 | 343,573 | 429,400 | 343,573 |
| hash-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 348,607 | 262,780 | 348,607 | 262,780 |
| hash-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 339,142,109 | 339,056,282 | 3,391.42 | 3,390.56 |
| hash-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 378,242,107 | 378,156,280 | 3,782.42 | 3,781.56 |
| hash-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 593,622 | 507,848 | 593,622 | 507,848 |
| hash-map | retained | 100,000 | edit_miss_single | 1 / calls | 1 | 347,155 | 261,381 | 347,155 | 261,381 |
| hash-map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 9,016,521 | 8,930,389 | 281,766.28 | 279,074.66 |
| hash-map | retained | 100,000 | find_hit | 1 / calls | 1 | 105,408,368 | 105,322,541 | 105,408,368 | 105,322,541 |
| hash-map | retained | 100,000 | find_miss | 1 / calls | 1 | 375,742,420 | 375,656,593 | 375,742,420 | 375,656,593 |
| hash-map | retained | 100,000 | fold_full | 100,000 / entries | 1 | 385,342,362 | 385,256,535 | 3,853.42 | 3,852.57 |
| hash-map | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 378,042,416 | 377,956,589 | 3,780.42 | 3,779.57 |
| hash-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 6,476,295 | 6,390,613 | 202,384.22 | 199,706.66 |
| hash-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 430,044 | 344,217 | 430,044 | 344,217 |
| hash-map | retained | 100,000 | get_key_value_hit | 1 / calls | 1 | 430,734 | 344,907 | 430,734 | 344,907 |
| hash-map | retained | 100,000 | get_key_value_miss | 1 / calls | 1 | 349,188 | 263,361 | 349,188 | 263,361 |
| hash-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 3,857,567 | 3,771,885 | 120,548.97 | 117,871.41 |
| hash-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 348,846 | 263,019 | 348,846 | 263,019 |
| hash-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 592,627 | 506,853 | 592,627 | 506,853 |
| hash-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,719,324 | 7,633,338 | 241,228.88 | 238,541.81 |
| hash-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 1,193,454 | 1,107,354 | 1,193,454 | 1,107,354 |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 2,145,036 | 2,058,804 | 2,145,036 | 2,058,804 |
| hash-map | retained | 100,000 | is_empty | 1 / calls | 1 | 96,972 | 11,529 | 96,972 | 11,529 |
| hash-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 378,641,583 | 378,555,756 | 3,786.42 | 3,785.56 |
| hash-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,974,628 | 2,888,681 | 92,957.12 | 90,271.28 |
| hash-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 339,141,903 | 339,056,076 | 3,391.42 | 3,390.56 |
| hash-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 338,642,431 | 338,556,604 | 3,386.42 | 3,385.57 |
| hash-map | retained | 100,000 | len | 1 / calls | 1 | 96,979 | 11,536 | 96,979 | 11,536 |
| hash-map | retained | 100,000 | new_empty | 1 / calls | 1 | 242,277 | 155,002 | 242,277 | 155,002 |
| hash-map | retained | 100,000 | populate | 100,000 / entry | 196 | 5,398,003,512 | 5,381,098,528 | 53,980.04 | 53,810.99 |
| hash-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 591,913 | 506,139 | 591,913 | 506,139 |
| hash-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 1,192,740 | 1,106,640 | 1,192,740 | 1,106,640 |
| hash-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 836,332 | 750,558 | 836,332 | 750,558 |
| hash-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 347,004 | 261,230 | 347,004 | 261,230 |
| hash-map | retained | 100,000 | replace_hit_single | 1 / calls | 1 | 593,633 | 507,859 | 593,633 | 507,859 |
| hash-map | retained | 100,000 | replace_miss_single | 1 / calls | 1 | 347,171 | 261,397 | 347,171 | 261,397 |
| hash-map | retained | 100,000 | storage | 1 / calls | 1 | 95,475 | 10,032 | 95,475 | 10,032 |
| hash-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 592,994 | 507,220 | 592,994 | 507,220 |
| hash-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 1,193,445 | 1,107,345 | 1,193,445 | 1,107,345 |
| hash-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 836,669 | 750,895 | 836,669 | 750,895 |
| hash-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 346,960 | 261,186 | 346,960 | 261,186 |
| hash-map | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 9,019,064 | 8,932,964 | 281,845.75 | 279,155.12 |
| hash-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 378,441,586 | 378,355,759 | 3,784.42 | 3,783.56 |
| hash-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 338,642,101 | 338,556,274 | 3,386.42 | 3,385.56 |
| hash-map | retained | 100,000 | upsert_existing_single | 1 / calls | 1 | 593,526 | 507,752 | 593,526 | 507,752 |
| hash-map | retained | 100,000 | upsert_new_single | 1 / calls | 1 | 1,193,964 | 1,107,864 | 1,193,964 | 1,107,864 |
| hash-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 378,241,601 | 378,155,774 | 3,782.42 | 3,781.56 |
| hash-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 377,642,092 | 377,556,265 | 3,776.42 | 3,775.56 |
| hash-map | stable | 100 | all_false | 1 / calls | 1 | 195,755 | 109,592 | 195,755 | 109,592 |
| hash-map | stable | 100 | all_true | 1 / calls | 1 | 526,672 | 440,509 | 526,672 | 440,509 |
| hash-map | stable | 100 | any_false | 1 / calls | 1 | 526,724 | 440,561 | 526,724 | 440,561 |
| hash-map | stable | 100 | any_true | 1 / calls | 1 | 210,266 | 124,103 | 210,266 | 124,103 |
| hash-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 3,291,167 | 3,205,057 | 32,911.67 | 32,050.57 |
| hash-map | stable | 100 | clear_step32 | 32 / entries | 1 | 1,322,701 | 1,236,591 | 41,334.41 | 38,643.47 |
| hash-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 188,192 | 102,143 | 188,192 | 102,143 |
| hash-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 186,754 | 100,705 | 186,754 | 100,705 |
| hash-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 477,793 | 391,630 | 4,777.93 | 3,916.30 |
| hash-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 527,291 | 441,128 | 5,272.91 | 4,411.28 |
| hash-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 352,395 | 266,285 | 352,395 | 266,285 |
| hash-map | stable | 100 | edit_miss_single | 1 / calls | 1 | 185,493 | 99,383 | 185,493 | 99,383 |
| hash-map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 890,103 | 803,646 | 27,815.72 | 25,113.94 |
| hash-map | stable | 100 | find_hit | 1 / calls | 1 | 211,472 | 125,309 | 211,472 | 125,309 |
| hash-map | stable | 100 | find_miss | 1 / calls | 1 | 526,049 | 439,886 | 526,049 | 439,886 |
| hash-map | stable | 100 | fold_full | 100 / entries | 1 | 535,591 | 449,428 | 5,355.91 | 4,494.28 |
| hash-map | stable | 100 | for_each_full | 100 / entries | 1 | 528,345 | 442,182 | 5,283.45 | 4,421.82 |
| hash-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 459,295 | 373,163 | 14,352.97 | 11,661.34 |
| hash-map | stable | 100 | get_hit_single | 1 / calls | 1 | 188,944 | 102,781 | 188,944 | 102,781 |
| hash-map | stable | 100 | get_key_value_hit | 1 / calls | 1 | 189,741 | 103,692 | 189,741 | 103,692 |
| hash-map | stable | 100 | get_key_value_miss | 1 / calls | 1 | 187,335 | 101,286 | 187,335 | 101,286 |
| hash-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 402,556 | 316,424 | 12,579.88 | 9,888.25 |
| hash-map | stable | 100 | get_miss_single | 1 / calls | 1 | 187,218 | 101,055 | 187,218 | 101,055 |
| hash-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 351,296 | 265,186 | 351,296 | 265,186 |
| hash-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 997,196 | 910,770 | 31,162.38 | 28,461.56 |
| hash-map | stable | 100 | insert_new_single | 1 / calls | 1 | 378,062 | 291,626 | 378,062 | 291,626 |
| hash-map | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 366,511 | 280,401 | 366,511 | 280,401 |
| hash-map | stable | 100 | is_empty | 1 / calls | 1 | 177,795 | 92,130 | 177,795 | 92,130 |
| hash-map | stable | 100 | iter_full | 100 / entries | 1 | 528,112 | 441,949 | 5,281.12 | 4,419.49 |
| hash-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 322,589 | 236,317 | 10,080.91 | 7,384.91 |
| hash-map | stable | 100 | keys_full | 100 / entries | 1 | 478,532 | 392,369 | 4,785.32 | 3,923.69 |
| hash-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 477,615 | 391,452 | 4,776.15 | 3,914.52 |
| hash-map | stable | 100 | len | 1 / calls | 1 | 177,802 | 92,137 | 177,802 | 92,137 |
| hash-map | stable | 100 | new_empty | 1 / calls | 1 | 404,618 | 317,121 | 404,618 | 317,121 |
| hash-map | stable | 100 | populate | 100 / entry | 1 | 2,353,686 | 2,267,165 | 23,536.86 | 22,671.65 |
| hash-map | stable | 100 | put_existing_single | 1 / calls | 1 | 350,582 | 264,472 | 350,582 | 264,472 |
| hash-map | stable | 100 | put_new_single | 1 / calls | 1 | 377,348 | 290,912 | 377,348 | 290,912 |
| hash-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 353,824 | 267,714 | 353,824 | 267,714 |
| hash-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 185,342 | 99,232 | 185,342 | 99,232 |
| hash-map | stable | 100 | replace_hit_single | 1 / calls | 1 | 352,406 | 266,296 | 352,406 | 266,296 |
| hash-map | stable | 100 | replace_miss_single | 1 / calls | 1 | 185,509 | 99,399 | 185,509 | 99,399 |
| hash-map | stable | 100 | storage | 1 / calls | 1 | 176,418 | 90,753 | 176,418 | 90,753 |
| hash-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 351,767 | 265,657 | 351,767 | 265,657 |
| hash-map | stable | 100 | swap_new_single | 1 / calls | 1 | 378,053 | 291,617 | 378,053 | 291,617 |
| hash-map | stable | 100 | take_hit_single | 1 / calls | 1 | 354,265 | 268,155 | 354,265 | 268,155 |
| hash-map | stable | 100 | take_miss_single | 1 / calls | 1 | 185,298 | 99,188 | 185,298 | 99,188 |
| hash-map | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 889,875 | 803,418 | 27,808.59 | 25,106.81 |
| hash-map | stable | 100 | try_next_full | 100 / entries | 1 | 527,915 | 441,752 | 5,279.15 | 4,417.52 |
| hash-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 477,285 | 391,122 | 4,772.85 | 3,911.22 |
| hash-map | stable | 100 | upsert_existing_single | 1 / calls | 1 | 352,299 | 266,189 | 352,299 | 266,189 |
| hash-map | stable | 100 | upsert_new_single | 1 / calls | 1 | 378,570 | 292,134 | 378,570 | 292,134 |
| hash-map | stable | 100 | values_full | 100 / entries | 1 | 527,730 | 441,567 | 5,277.30 | 4,415.67 |
| hash-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 526,676 | 440,513 | 5,266.76 | 4,405.13 |
| hash-map | stable | 10,000 | all_false | 1 / calls | 1 | 371,227 | 285,178 | 371,227 | 285,178 |
| hash-map | stable | 10,000 | all_true | 1 / calls | 1 | 40,659,022 | 40,572,973 | 40,659,022 | 40,572,973 |
| hash-map | stable | 10,000 | any_false | 1 / calls | 1 | 40,668,974 | 40,582,925 | 40,668,974 | 40,582,925 |
| hash-map | stable | 10,000 | any_true | 1 / calls | 1 | 25,739,471 | 25,653,422 | 25,739,471 | 25,653,422 |
| hash-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 470,581,571 | 469,721,642 | 47,058.16 | 46,972.16 |
| hash-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 4,392,798 | 4,306,802 | 137,274.94 | 134,587.56 |
| hash-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 191,544 | 105,350 | 191,544 | 105,350 |
| hash-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 190,891 | 104,697 | 190,891 | 104,697 |
| hash-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 35,960,279 | 35,874,116 | 3,596.03 | 3,587.41 |
| hash-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 40,910,277 | 40,824,114 | 4,091.03 | 4,082.41 |
| hash-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 434,625 | 348,629 | 434,625 | 348,629 |
| hash-map | stable | 10,000 | edit_miss_single | 1 / calls | 1 | 189,129 | 103,133 | 189,129 | 103,133 |
| hash-map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,595,707 | 3,509,229 | 112,365.84 | 109,663.41 |
| hash-map | stable | 10,000 | find_hit | 1 / calls | 1 | 25,734,502 | 25,648,453 | 25,734,502 | 25,648,453 |
| hash-map | stable | 10,000 | find_miss | 1 / calls | 1 | 40,658,513 | 40,572,350 | 40,658,513 | 40,572,350 |
| hash-map | stable | 10,000 | fold_full | 10,000 / entries | 1 | 41,618,455 | 41,532,292 | 4,161.85 | 4,153.23 |
| hash-map | stable | 10,000 | for_each_full | 10,000 / entries | 1 | 40,888,509 | 40,802,346 | 4,088.85 | 4,080.23 |
| hash-map | stable | 10,000 | get_hit_batch32 | 32 / keys | 1 | 1,687,591 | 1,601,563 | 52,737.22 | 50,048.84 |
| hash-map | stable | 10,000 | get_hit_single | 1 / calls | 1 | 271,791 | 185,742 | 271,791 | 185,742 |
| hash-map | stable | 10,000 | get_key_value_hit | 1 / calls | 1 | 272,982 | 186,788 | 272,982 | 186,788 |
| hash-map | stable | 10,000 | get_key_value_miss | 1 / calls | 1 | 191,472 | 105,278 | 191,472 | 105,278 |
| hash-map | stable | 10,000 | get_miss_batch32 | 32 / keys | 1 | 1,147,068 | 1,061,040 | 35,845.88 | 33,157.50 |
| hash-map | stable | 10,000 | get_miss_single | 1 / calls | 1 | 190,854 | 104,805 | 190,854 | 104,805 |
| hash-map | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 433,526 | 347,530 | 433,526 | 347,530 |
| hash-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 3,912,535 | 3,826,171 | 122,266.72 | 119,567.84 |
| hash-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 865,878 | 779,545 | 865,878 | 779,545 |
| hash-map | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,190,400 | 1,104,067 | 1,190,400 | 1,104,067 |
| hash-map | stable | 10,000 | is_empty | 1 / calls | 1 | 177,915 | 92,250 | 177,915 | 92,250 |
| hash-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 40,947,676 | 40,861,513 | 4,094.77 | 4,086.15 |
| hash-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,630,108 | 1,543,804 | 50,940.88 | 48,243.88 |
| hash-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 35,957,996 | 35,871,833 | 3,595.80 | 3,587.18 |
| hash-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 35,910,601 | 35,824,438 | 3,591.06 | 3,582.44 |
| hash-map | stable | 10,000 | len | 1 / calls | 1 | 177,922 | 92,257 | 177,922 | 92,257 |
| hash-map | stable | 10,000 | new_empty | 1 / calls | 1 | 401,466 | 313,969 | 401,466 | 313,969 |
| hash-map | stable | 10,000 | populate | 10,000 / entry | 20 | 282,676,777 | 280,944,255 | 28,267.68 | 28,094.43 |
| hash-map | stable | 10,000 | put_existing_single | 1 / calls | 1 | 433,037 | 346,927 | 433,037 | 346,927 |
| hash-map | stable | 10,000 | put_new_single | 1 / calls | 1 | 865,378 | 778,942 | 865,378 | 778,942 |
| hash-map | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 853,938 | 767,942 | 853,938 | 767,942 |
| hash-map | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 188,978 | 102,982 | 188,978 | 102,982 |
| hash-map | stable | 10,000 | replace_hit_single | 1 / calls | 1 | 434,636 | 348,640 | 434,636 | 348,640 |
| hash-map | stable | 10,000 | replace_miss_single | 1 / calls | 1 | 189,145 | 103,149 | 189,145 | 103,149 |
| hash-map | stable | 10,000 | storage | 1 / calls | 1 | 176,418 | 90,753 | 176,418 | 90,753 |
| hash-map | stable | 10,000 | swap_existing_single | 1 / calls | 1 | 433,997 | 348,001 | 433,997 | 348,001 |
| hash-map | stable | 10,000 | swap_new_single | 1 / calls | 1 | 865,869 | 779,536 | 865,869 | 779,536 |
| hash-map | stable | 10,000 | take_hit_single | 1 / calls | 1 | 854,411 | 768,415 | 854,411 | 768,415 |
| hash-map | stable | 10,000 | take_miss_single | 1 / calls | 1 | 188,934 | 102,938 | 188,934 | 102,938 |
| hash-map | stable | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,584,323 | 3,497,990 | 112,010.09 | 109,312.19 |
| hash-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 40,927,679 | 40,841,516 | 4,092.77 | 4,084.15 |
| hash-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 35,910,271 | 35,824,108 | 3,591.03 | 3,582.41 |
| hash-map | stable | 10,000 | upsert_existing_single | 1 / calls | 1 | 434,529 | 348,533 | 434,529 | 348,533 |
| hash-map | stable | 10,000 | upsert_new_single | 1 / calls | 1 | 866,386 | 780,053 | 866,386 | 780,053 |
| hash-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 40,907,694 | 40,821,531 | 4,090.77 | 4,082.15 |
| hash-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 40,850,262 | 40,764,099 | 4,085.03 | 4,076.41 |
| hash-map | stable | 100,000 | all_false | 1 / calls | 1 | 285,153 | 199,104 | 285,153 | 199,104 |
| hash-map | stable | 100,000 | all_true | 1 / calls | 1 | 437,040,111 | 436,954,062 | 437,040,111 | 436,954,062 |
| hash-map | stable | 100,000 | any_false | 1 / calls | 1 | 437,140,063 | 437,054,014 | 437,140,063 | 437,054,014 |
| hash-map | stable | 100,000 | any_true | 1 / calls | 1 | 120,898,165 | 120,812,116 | 120,898,165 | 120,812,116 |
| hash-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 8,043,897,242 | 8,035,469,665 | 80,438.97 | 80,354.70 |
| hash-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 7,316,729 | 7,230,733 | 228,647.78 | 225,960.41 |
| hash-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 193,542 | 107,348 | 193,542 | 107,348 |
| hash-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 192,613 | 106,419 | 192,613 | 106,419 |
| hash-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 390,071,922 | 389,985,759 | 3,900.72 | 3,899.86 |
| hash-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 439,571,920 | 439,485,757 | 4,395.72 | 4,394.86 |
| hash-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 437,463 | 351,467 | 437,463 | 351,467 |
| hash-map | stable | 100,000 | edit_miss_single | 1 / calls | 1 | 190,853 | 104,857 | 190,853 | 104,857 |
| hash-map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 7,453,764 | 7,367,286 | 232,930.12 | 230,227.69 |
| hash-map | stable | 100,000 | find_hit | 1 / calls | 1 | 120,874,225 | 120,788,176 | 120,874,225 | 120,788,176 |
| hash-map | stable | 100,000 | find_miss | 1 / calls | 1 | 437,039,602 | 436,953,439 | 437,039,602 | 436,953,439 |
| hash-map | stable | 100,000 | fold_full | 100,000 / entries | 1 | 446,639,544 | 446,553,381 | 4,466.40 | 4,465.53 |
| hash-map | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 439,339,598 | 439,253,435 | 4,393.40 | 4,392.53 |
| hash-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 3,506,192 | 3,420,164 | 109,568.50 | 106,880.12 |
| hash-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 274,014 | 187,965 | 274,014 | 187,965 |
| hash-map | stable | 100,000 | get_key_value_hit | 1 / calls | 1 | 274,980 | 188,786 | 274,980 | 188,786 |
| hash-map | stable | 100,000 | get_key_value_miss | 1 / calls | 1 | 193,194 | 107,000 | 193,194 | 107,000 |
| hash-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 1,435,150 | 1,349,122 | 44,848.44 | 42,160.06 |
| hash-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 192,576 | 106,527 | 192,576 | 106,527 |
| hash-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 436,364 | 350,368 | 436,364 | 350,368 |
| hash-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,414,531 | 7,328,167 | 231,704.09 | 229,005.22 |
| hash-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 1,192,322 | 1,105,989 | 1,192,322 | 1,105,989 |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 2,216,344 | 2,129,879 | 2,216,344 | 2,129,879 |
| hash-map | stable | 100,000 | is_empty | 1 / calls | 1 | 177,915 | 92,250 | 177,915 | 92,250 |
| hash-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 439,938,765 | 439,852,602 | 4,399.39 | 4,398.53 |
| hash-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,677,191 | 2,591,022 | 83,662.22 | 80,969.44 |
| hash-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 390,039,085 | 389,952,922 | 3,900.39 | 3,899.53 |
| hash-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 389,572,244 | 389,486,081 | 3,895.72 | 3,894.86 |
| hash-map | stable | 100,000 | len | 1 / calls | 1 | 177,922 | 92,257 | 177,922 | 92,257 |
| hash-map | stable | 100,000 | new_empty | 1 / calls | 1 | 401,466 | 313,969 | 401,466 | 313,969 |
| hash-map | stable | 100,000 | populate | 100,000 / entry | 196 | 5,448,150,524 | 5,431,170,599 | 54,481.51 | 54,311.71 |
| hash-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 435,875 | 349,765 | 435,875 | 349,765 |
| hash-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 1,191,822 | 1,105,386 | 1,191,822 | 1,105,386 |
| hash-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 839,182 | 753,186 | 839,182 | 753,186 |
| hash-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 190,702 | 104,706 | 190,702 | 104,706 |
| hash-map | stable | 100,000 | replace_hit_single | 1 / calls | 1 | 437,474 | 351,478 | 437,474 | 351,478 |
| hash-map | stable | 100,000 | replace_miss_single | 1 / calls | 1 | 190,869 | 104,873 | 190,869 | 104,873 |
| hash-map | stable | 100,000 | storage | 1 / calls | 1 | 176,418 | 90,753 | 176,418 | 90,753 |
| hash-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 436,835 | 350,839 | 436,835 | 350,839 |
| hash-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 1,192,313 | 1,105,980 | 1,192,313 | 1,105,980 |
| hash-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 839,623 | 753,627 | 839,623 | 753,627 |
| hash-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 190,658 | 104,662 | 190,658 | 104,662 |
| hash-map | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 7,448,004 | 7,361,671 | 232,750.12 | 230,052.22 |
| hash-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 439,738,768 | 439,652,605 | 4,397.39 | 4,396.53 |
| hash-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 389,571,914 | 389,485,751 | 3,895.72 | 3,894.86 |
| hash-map | stable | 100,000 | upsert_existing_single | 1 / calls | 1 | 437,367 | 351,371 | 437,367 | 351,371 |
| hash-map | stable | 100,000 | upsert_new_single | 1 / calls | 1 | 1,192,832 | 1,106,499 | 1,192,832 | 1,106,499 |
| hash-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 439,538,783 | 439,452,620 | 4,395.39 | 4,394.53 |
| hash-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 438,971,905 | 438,885,742 | 4,389.72 | 4,388.86 |
| hash-set | retained | 100 | all_false | 1 / calls | 1 | 111,232 | 25,405 | 111,232 | 25,405 |
| hash-set | retained | 100 | all_true | 1 / calls | 1 | 403,000 | 317,173 | 403,000 | 317,173 |
| hash-set | retained | 100 | any_false | 1 / calls | 1 | 403,042 | 317,215 | 403,042 | 317,215 |
| hash-set | retained | 100 | any_true | 1 / calls | 1 | 120,774 | 34,947 | 120,774 | 34,947 |
| hash-set | retained | 100 | clear_all_bounded | 100 / entries | 1 | 3,009,154 | 2,923,380 | 30,091.54 | 29,233.80 |
| hash-set | retained | 100 | clear_step32 | 32 / entries | 1 | 1,229,627 | 1,143,853 | 38,425.84 | 35,745.41 |
| hash-set | retained | 100 | contains_hit_batch32 | 32 / keys | 1 | 390,329 | 304,533 | 12,197.78 | 9,516.66 |
| hash-set | retained | 100 | contains_hit_single | 1 / calls | 1 | 104,792 | 18,965 | 104,792 | 18,965 |
| hash-set | retained | 100 | contains_miss_batch32 | 32 / keys | 1 | 366,782 | 280,986 | 11,461.94 | 8,780.81 |
| hash-set | retained | 100 | contains_miss_single | 1 / calls | 1 | 103,925 | 18,098 | 103,925 | 18,098 |
| hash-set | retained | 100 | extend_mixed32 | 32 / entries | 1 | 768,342 | 682,329 | 24,010.69 | 21,322.78 |
| hash-set | retained | 100 | find_hit | 1 / calls | 1 | 120,779 | 34,952 | 120,779 | 34,952 |
| hash-set | retained | 100 | find_miss | 1 / calls | 1 | 403,050 | 317,223 | 403,050 | 317,223 |
| hash-set | retained | 100 | fold_full | 100 / entries | 1 | 402,311 | 316,484 | 4,023.11 | 3,164.84 |
| hash-set | retained | 100 | for_each_full | 100 / entries | 1 | 403,194 | 317,367 | 4,031.94 | 3,173.67 |
| hash-set | retained | 100 | get_hit_single | 1 / calls | 1 | 105,181 | 19,354 | 105,181 | 19,354 |
| hash-set | retained | 100 | get_miss_single | 1 / calls | 1 | 103,939 | 18,112 | 103,939 | 18,112 |
| hash-set | retained | 100 | insert_existing_single | 1 / calls | 1 | 102,935 | 17,161 | 102,935 | 17,161 |
| hash-set | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 964,178 | 878,051 | 30,130.56 | 27,439.09 |
| hash-set | retained | 100 | insert_new_single | 1 / calls | 1 | 217,112 | 131,012 | 217,112 | 131,012 |
| hash-set | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 204,021 | 118,247 | 204,021 | 118,247 |
| hash-set | retained | 100 | is_empty | 1 / calls | 1 | 96,854 | 11,411 | 96,854 | 11,411 |
| hash-set | retained | 100 | iter_full | 100 / entries | 1 | 403,123 | 317,296 | 4,031.23 | 3,172.96 |
| hash-set | retained | 100 | iter_prefix32 | 32 / entries | 1 | 263,439 | 177,633 | 8,232.47 | 5,551.03 |
| hash-set | retained | 100 | len | 1 / calls | 1 | 96,863 | 11,420 | 96,863 | 11,420 |
| hash-set | retained | 100 | new_empty | 1 / calls | 1 | 242,301 | 155,026 | 242,301 | 155,026 |
| hash-set | retained | 100 | populate | 100 / entry | 1 | 2,298,873 | 2,212,659 | 22,988.73 | 22,126.59 |
| hash-set | retained | 100 | remove_hit_single | 1 / calls | 1 | 190,619 | 104,845 | 190,619 | 104,845 |
| hash-set | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,045 | 16,271 | 102,045 | 16,271 |
| hash-set | retained | 100 | storage | 1 / calls | 1 | 95,495 | 10,052 | 95,495 | 10,052 |
| hash-set | retained | 100 | take_hit_single | 1 / calls | 1 | 197,321 | 111,547 | 197,321 | 111,547 |
| hash-set | retained | 100 | take_miss_single | 1 / calls | 1 | 101,916 | 16,142 | 101,916 | 16,142 |
| hash-set | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 768,272 | 682,259 | 24,008.50 | 21,320.59 |
| hash-set | retained | 100 | try_next_full | 100 / entries | 1 | 402,133 | 316,306 | 4,021.33 | 3,163.06 |
| hash-set | retained | 10,000 | all_false | 1 / calls | 1 | 605,015 | 519,188 | 605,015 | 519,188 |
| hash-set | retained | 10,000 | all_true | 1 / calls | 1 | 28,384,783 | 28,298,956 | 28,384,783 | 28,298,956 |
| hash-set | retained | 10,000 | any_false | 1 / calls | 1 | 28,394,725 | 28,308,898 | 28,394,725 | 28,308,898 |
| hash-set | retained | 10,000 | any_true | 1 / calls | 1 | 18,122,874 | 18,037,047 | 18,122,874 | 18,037,047 |
| hash-set | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 432,791,776 | 431,934,047 | 43,279.18 | 43,193.40 |
| hash-set | retained | 10,000 | clear_step32 | 32 / entries | 1 | 3,994,608 | 3,908,834 | 124,831.50 | 122,151.06 |
| hash-set | retained | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 1,767,177 | 1,681,495 | 55,224.28 | 52,546.72 |
| hash-set | retained | 10,000 | contains_hit_single | 1 / calls | 1 | 347,544 | 261,717 | 347,544 | 261,717 |
| hash-set | retained | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 1,576,074 | 1,490,392 | 49,252.31 | 46,574.75 |
| hash-set | retained | 10,000 | contains_miss_single | 1 / calls | 1 | 267,322 | 181,495 | 267,322 | 181,495 |
| hash-set | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,484,061 | 3,397,929 | 108,876.91 | 106,185.28 |
| hash-set | retained | 10,000 | find_hit | 1 / calls | 1 | 18,122,879 | 18,037,052 | 18,122,879 | 18,037,052 |
| hash-set | retained | 10,000 | find_miss | 1 / calls | 1 | 28,394,733 | 28,308,906 | 28,394,733 | 28,308,906 |
| hash-set | retained | 10,000 | fold_full | 10,000 / entries | 1 | 28,383,974 | 28,298,147 | 2,838.40 | 2,829.81 |
| hash-set | retained | 10,000 | for_each_full | 10,000 / entries | 1 | 28,464,057 | 28,378,230 | 2,846.41 | 2,837.82 |
| hash-set | retained | 10,000 | get_hit_single | 1 / calls | 1 | 347,933 | 262,106 | 347,933 | 262,106 |
| hash-set | retained | 10,000 | get_miss_single | 1 / calls | 1 | 267,336 | 181,509 | 267,336 | 181,509 |
| hash-set | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 345,687 | 259,913 | 345,687 | 259,913 |
| hash-set | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 3,821,403 | 3,735,417 | 119,418.84 | 116,731.78 |
| hash-set | retained | 10,000 | insert_new_single | 1 / calls | 1 | 625,476 | 539,376 | 625,476 | 539,376 |
| hash-set | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 951,129 | 865,029 | 951,129 | 865,029 |
| hash-set | retained | 10,000 | is_empty | 1 / calls | 1 | 96,974 | 11,531 | 96,974 | 11,531 |
| hash-set | retained | 10,000 | iter_full | 10,000 / entries | 1 | 28,533,286 | 28,447,459 | 2,853.33 | 2,844.75 |
| hash-set | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,406,984 | 1,321,157 | 43,968.25 | 41,286.16 |
| hash-set | retained | 10,000 | len | 1 / calls | 1 | 96,983 | 11,540 | 96,983 | 11,540 |
| hash-set | retained | 10,000 | new_empty | 1 / calls | 1 | 242,301 | 155,026 | 242,301 | 155,026 |
| hash-set | retained | 10,000 | populate | 10,000 / entry | 20 | 272,323,754 | 270,600,777 | 27,232.38 | 27,060.08 |
| hash-set | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 770,491 | 684,717 | 770,491 | 684,717 |
| hash-set | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 265,442 | 179,668 | 265,442 | 179,668 |
| hash-set | retained | 10,000 | storage | 1 / calls | 1 | 95,495 | 10,052 | 95,495 | 10,052 |
| hash-set | retained | 10,000 | take_hit_single | 1 / calls | 1 | 779,945 | 694,171 | 779,945 | 694,171 |
| hash-set | retained | 10,000 | take_miss_single | 1 / calls | 1 | 265,313 | 179,539 | 265,313 | 179,539 |
| hash-set | retained | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,482,681 | 3,396,581 | 108,833.78 | 106,143.16 |
| hash-set | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 28,433,296 | 28,347,469 | 2,843.33 | 2,834.75 |
| hash-set | retained | 100,000 | all_false | 1 / calls | 1 | 521,235 | 435,408 | 521,235 | 435,408 |
| hash-set | retained | 100,000 | all_true | 1 / calls | 1 | 313,164,469 | 313,078,642 | 313,164,469 | 313,078,642 |
| hash-set | retained | 100,000 | any_false | 1 / calls | 1 | 313,264,411 | 313,178,584 | 313,264,411 | 313,178,584 |
| hash-set | retained | 100,000 | any_true | 1 / calls | 1 | 89,692,806 | 89,606,979 | 89,692,806 | 89,606,979 |
| hash-set | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 7,599,551,402 | 7,591,145,561 | 75,995.51 | 75,911.46 |
| hash-set | retained | 100,000 | clear_step32 | 32 / entries | 1 | 7,301,780 | 7,216,006 | 228,180.62 | 225,500.19 |
| hash-set | retained | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 6,459,802 | 6,374,120 | 201,868.81 | 199,191.25 |
| hash-set | retained | 100,000 | contains_hit_single | 1 / calls | 1 | 429,535 | 343,708 | 429,535 | 343,708 |
| hash-set | retained | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 3,857,810 | 3,772,128 | 120,556.56 | 117,879 |
| hash-set | retained | 100,000 | contains_miss_single | 1 / calls | 1 | 348,860 | 263,033 | 348,860 | 263,033 |
| hash-set | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 7,888,179 | 7,802,047 | 246,505.59 | 243,813.97 |
| hash-set | retained | 100,000 | find_hit | 1 / calls | 1 | 89,692,811 | 89,606,984 | 89,692,811 | 89,606,984 |
| hash-set | retained | 100,000 | find_miss | 1 / calls | 1 | 313,264,419 | 313,178,592 | 313,264,419 | 313,178,592 |
| hash-set | retained | 100,000 | fold_full | 100,000 / entries | 1 | 313,163,660 | 313,077,833 | 3,131.64 | 3,130.78 |
| hash-set | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 313,963,743 | 313,877,916 | 3,139.64 | 3,138.78 |
| hash-set | retained | 100,000 | get_hit_single | 1 / calls | 1 | 429,924 | 344,097 | 429,924 | 344,097 |
| hash-set | retained | 100,000 | get_miss_single | 1 / calls | 1 | 348,874 | 263,047 | 348,874 | 263,047 |
| hash-set | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 427,680 | 341,906 | 427,680 | 341,906 |
| hash-set | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,698,522 | 7,612,536 | 240,578.81 | 237,891.75 |
| hash-set | retained | 100,000 | insert_new_single | 1 / calls | 1 | 1,192,819 | 1,106,719 | 1,192,819 | 1,106,719 |
| hash-set | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 2,144,392 | 2,058,160 | 2,144,392 | 2,058,160 |
| hash-set | retained | 100,000 | is_empty | 1 / calls | 1 | 96,974 | 11,531 | 96,974 | 11,531 |
| hash-set | retained | 100,000 | iter_full | 100,000 / entries | 1 | 314,662,972 | 314,577,145 | 3,146.63 | 3,145.77 |
| hash-set | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,935,276 | 2,849,449 | 91,727.38 | 89,045.28 |
| hash-set | retained | 100,000 | len | 1 / calls | 1 | 96,983 | 11,540 | 96,983 | 11,540 |
| hash-set | retained | 100,000 | new_empty | 1 / calls | 1 | 242,301 | 155,026 | 242,301 | 155,026 |
| hash-set | retained | 100,000 | populate | 100,000 / entry | 196 | 5,339,962,509 | 5,323,076,495 | 53,399.63 | 53,230.76 |
| hash-set | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 836,055 | 750,281 | 836,055 | 750,281 |
| hash-set | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 346,982 | 261,208 | 346,982 | 261,208 |
| hash-set | retained | 100,000 | storage | 1 / calls | 1 | 95,495 | 10,052 | 95,495 | 10,052 |
| hash-set | retained | 100,000 | take_hit_single | 1 / calls | 1 | 847,502 | 761,728 | 847,502 | 761,728 |
| hash-set | retained | 100,000 | take_miss_single | 1 / calls | 1 | 346,853 | 261,079 | 346,853 | 261,079 |
| hash-set | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 7,889,244 | 7,803,144 | 246,538.88 | 243,848.25 |
| hash-set | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 313,662,982 | 313,577,155 | 3,136.63 | 3,135.77 |
| hash-set | stable | 100 | all_false | 1 / calls | 1 | 195,027 | 108,864 | 195,027 | 108,864 |
| hash-set | stable | 100 | all_true | 1 / calls | 1 | 453,972 | 367,809 | 453,972 | 367,809 |
| hash-set | stable | 100 | any_false | 1 / calls | 1 | 454,014 | 367,851 | 454,014 | 367,851 |
| hash-set | stable | 100 | any_true | 1 / calls | 1 | 206,619 | 120,456 | 206,619 | 120,456 |
| hash-set | stable | 100 | clear_all_bounded | 100 / entries | 1 | 3,250,715 | 3,164,605 | 32,507.15 | 31,646.05 |
| hash-set | stable | 100 | clear_step32 | 32 / entries | 1 | 1,309,787 | 1,223,677 | 40,930.84 | 38,239.91 |
| hash-set | stable | 100 | contains_hit_batch32 | 32 / keys | 1 | 438,482 | 352,350 | 13,702.56 | 11,010.94 |
| hash-set | stable | 100 | contains_hit_single | 1 / calls | 1 | 188,331 | 102,168 | 188,331 | 102,168 |
| hash-set | stable | 100 | contains_miss_batch32 | 32 / keys | 1 | 402,799 | 316,667 | 12,587.47 | 9,895.84 |
| hash-set | stable | 100 | contains_miss_single | 1 / calls | 1 | 187,232 | 101,069 | 187,232 | 101,069 |
| hash-set | stable | 100 | extend_mixed32 | 32 / entries | 1 | 801,564 | 715,107 | 25,048.88 | 22,347.09 |
| hash-set | stable | 100 | find_hit | 1 / calls | 1 | 206,624 | 120,461 | 206,624 | 120,461 |
| hash-set | stable | 100 | find_miss | 1 / calls | 1 | 454,022 | 367,859 | 454,022 | 367,859 |
| hash-set | stable | 100 | fold_full | 100 / entries | 1 | 453,283 | 367,120 | 4,532.83 | 3,671.20 |
| hash-set | stable | 100 | for_each_full | 100 / entries | 1 | 454,166 | 368,003 | 4,541.66 | 3,680.03 |
| hash-set | stable | 100 | get_hit_single | 1 / calls | 1 | 188,818 | 102,655 | 188,818 | 102,655 |
| hash-set | stable | 100 | get_miss_single | 1 / calls | 1 | 187,246 | 101,083 | 187,246 | 101,083 |
| hash-set | stable | 100 | insert_existing_single | 1 / calls | 1 | 186,442 | 100,332 | 186,442 | 100,332 |
| hash-set | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 976,218 | 889,792 | 30,506.81 | 27,806 |
| hash-set | stable | 100 | insert_new_single | 1 / calls | 1 | 377,425 | 290,989 | 377,425 | 290,989 |
| hash-set | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 365,872 | 279,762 | 365,872 | 279,762 |
| hash-set | stable | 100 | is_empty | 1 / calls | 1 | 177,797 | 92,132 | 177,797 | 92,132 |
| hash-set | stable | 100 | iter_full | 100 / entries | 1 | 454,095 | 367,932 | 4,540.95 | 3,679.32 |
| hash-set | stable | 100 | iter_prefix32 | 32 / entries | 1 | 280,808 | 194,526 | 8,775.25 | 6,078.94 |
| hash-set | stable | 100 | len | 1 / calls | 1 | 177,806 | 92,141 | 177,806 | 92,141 |
| hash-set | stable | 100 | new_empty | 1 / calls | 1 | 404,642 | 317,145 | 404,642 | 317,145 |
| hash-set | stable | 100 | populate | 100 / entry | 1 | 2,309,102 | 2,222,664 | 23,091.02 | 22,226.64 |
| hash-set | stable | 100 | remove_hit_single | 1 / calls | 1 | 353,547 | 267,437 | 353,547 | 267,437 |
| hash-set | stable | 100 | remove_miss_single | 1 / calls | 1 | 185,320 | 99,210 | 185,320 | 99,210 |
| hash-set | stable | 100 | storage | 1 / calls | 1 | 176,438 | 90,773 | 176,438 | 90,773 |
| hash-set | stable | 100 | take_hit_single | 1 / calls | 1 | 361,739 | 275,629 | 361,739 | 275,629 |
| hash-set | stable | 100 | take_miss_single | 1 / calls | 1 | 185,191 | 99,081 | 185,191 | 99,081 |
| hash-set | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 801,512 | 715,055 | 25,047.25 | 22,345.47 |
| hash-set | stable | 100 | try_next_full | 100 / entries | 1 | 453,105 | 366,942 | 4,531.05 | 3,669.42 |
| hash-set | stable | 10,000 | all_false | 1 / calls | 1 | 369,055 | 283,006 | 369,055 | 283,006 |
| hash-set | stable | 10,000 | all_true | 1 / calls | 1 | 33,373,652 | 33,287,603 | 33,373,652 | 33,287,603 |
| hash-set | stable | 10,000 | any_false | 1 / calls | 1 | 33,383,594 | 33,297,545 | 33,383,594 | 33,297,545 |
| hash-set | stable | 10,000 | any_true | 1 / calls | 1 | 21,237,109 | 21,151,060 | 21,237,109 | 21,151,060 |
| hash-set | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 466,532,033 | 465,672,104 | 46,653.20 | 46,567.21 |
| hash-set | stable | 10,000 | clear_step32 | 32 / entries | 1 | 4,379,884 | 4,293,888 | 136,871.38 | 134,184 |
| hash-set | stable | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 1,426,778 | 1,340,750 | 44,586.81 | 41,898.44 |
| hash-set | stable | 10,000 | contains_hit_single | 1 / calls | 1 | 191,178 | 105,129 | 191,178 | 105,129 |
| hash-set | stable | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 1,147,311 | 1,061,283 | 35,853.47 | 33,165.09 |
| hash-set | stable | 10,000 | contains_miss_single | 1 / calls | 1 | 190,868 | 104,819 | 190,868 | 104,819 |
| hash-set | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,347,509 | 3,261,031 | 104,609.66 | 101,907.22 |
| hash-set | stable | 10,000 | find_hit | 1 / calls | 1 | 21,237,114 | 21,151,065 | 21,237,114 | 21,151,065 |
| hash-set | stable | 10,000 | find_miss | 1 / calls | 1 | 33,383,602 | 33,297,553 | 33,383,602 | 33,297,553 |
| hash-set | stable | 10,000 | fold_full | 10,000 / entries | 1 | 33,373,077 | 33,286,914 | 3,337.31 | 3,328.69 |
| hash-set | stable | 10,000 | for_each_full | 10,000 / entries | 1 | 33,453,160 | 33,366,997 | 3,345.32 | 3,336.70 |
| hash-set | stable | 10,000 | get_hit_single | 1 / calls | 1 | 191,665 | 105,616 | 191,665 | 105,616 |
| hash-set | stable | 10,000 | get_miss_single | 1 / calls | 1 | 190,882 | 104,833 | 190,882 | 104,833 |
| hash-set | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 189,289 | 103,293 | 189,289 | 103,293 |
| hash-set | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 3,891,712 | 3,805,348 | 121,616 | 118,917.12 |
| hash-set | stable | 10,000 | insert_new_single | 1 / calls | 1 | 865,241 | 778,908 | 865,241 | 778,908 |
| hash-set | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,189,765 | 1,103,432 | 1,189,765 | 1,103,432 |
| hash-set | stable | 10,000 | is_empty | 1 / calls | 1 | 177,917 | 92,252 | 177,917 | 92,252 |
| hash-set | stable | 10,000 | iter_full | 10,000 / entries | 1 | 33,522,389 | 33,436,226 | 3,352.24 | 3,343.62 |
| hash-set | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,586,428 | 1,500,410 | 49,575.88 | 46,887.81 |
| hash-set | stable | 10,000 | len | 1 / calls | 1 | 177,926 | 92,261 | 177,926 | 92,261 |
| hash-set | stable | 10,000 | new_empty | 1 / calls | 1 | 401,490 | 313,993 | 401,490 | 313,993 |
| hash-set | stable | 10,000 | populate | 10,000 / entry | 20 | 276,450,717 | 274,720,333 | 27,645.07 | 27,472.03 |
| hash-set | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 853,661 | 767,665 | 853,661 | 767,665 |
| hash-set | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 188,956 | 102,960 | 188,956 | 102,960 |
| hash-set | stable | 10,000 | storage | 1 / calls | 1 | 176,438 | 90,773 | 176,438 | 90,773 |
| hash-set | stable | 10,000 | take_hit_single | 1 / calls | 1 | 864,925 | 778,929 | 864,925 | 778,929 |
| hash-set | stable | 10,000 | take_miss_single | 1 / calls | 1 | 188,827 | 102,831 | 188,827 | 102,831 |
| hash-set | stable | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,339,121 | 3,252,788 | 104,347.53 | 101,649.62 |
| hash-set | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 33,422,399 | 33,336,236 | 3,342.24 | 3,333.62 |
| hash-set | stable | 100,000 | all_false | 1 / calls | 1 | 284,443 | 198,394 | 284,443 | 198,394 |
| hash-set | stable | 100,000 | all_true | 1 / calls | 1 | 364,061,417 | 363,975,368 | 364,061,417 | 363,975,368 |
| hash-set | stable | 100,000 | any_false | 1 / calls | 1 | 364,161,359 | 364,075,310 | 364,161,359 | 364,075,310 |
| hash-set | stable | 100,000 | any_true | 1 / calls | 1 | 102,542,950 | 102,456,901 | 102,542,950 | 102,456,901 |
| hash-set | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 8,003,401,752 | 7,994,974,175 | 80,034.02 | 79,949.74 |
| hash-set | stable | 100,000 | clear_step32 | 32 / entries | 1 | 7,303,815 | 7,217,819 | 228,244.22 | 225,556.84 |
| hash-set | stable | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 1,245,379 | 1,159,351 | 38,918.09 | 36,229.72 |
| hash-set | stable | 100,000 | contains_hit_single | 1 / calls | 1 | 193,401 | 107,352 | 193,401 | 107,352 |
| hash-set | stable | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 1,435,393 | 1,349,365 | 44,856.03 | 42,167.66 |
| hash-set | stable | 100,000 | contains_miss_single | 1 / calls | 1 | 192,590 | 106,541 | 192,590 | 106,541 |
| hash-set | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 5,526,910 | 5,440,432 | 172,715.94 | 170,013.50 |
| hash-set | stable | 100,000 | find_hit | 1 / calls | 1 | 102,542,955 | 102,456,906 | 102,542,955 | 102,456,906 |
| hash-set | stable | 100,000 | find_miss | 1 / calls | 1 | 364,161,367 | 364,075,318 | 364,161,367 | 364,075,318 |
| hash-set | stable | 100,000 | fold_full | 100,000 / entries | 1 | 364,060,842 | 363,974,679 | 3,640.61 | 3,639.75 |
| hash-set | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 364,860,925 | 364,774,762 | 3,648.61 | 3,647.75 |
| hash-set | stable | 100,000 | get_hit_single | 1 / calls | 1 | 193,888 | 107,839 | 193,888 | 107,839 |
| hash-set | stable | 100,000 | get_miss_single | 1 / calls | 1 | 192,604 | 106,555 | 192,604 | 106,555 |
| hash-set | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 191,514 | 105,518 | 191,514 | 105,518 |
| hash-set | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,393,729 | 7,307,365 | 231,054.03 | 228,355.16 |
| hash-set | stable | 100,000 | insert_new_single | 1 / calls | 1 | 1,191,687 | 1,105,354 | 1,191,687 | 1,105,354 |
| hash-set | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 2,215,700 | 2,129,235 | 2,215,700 | 2,129,235 |
| hash-set | stable | 100,000 | is_empty | 1 / calls | 1 | 177,917 | 92,252 | 177,917 | 92,252 |
| hash-set | stable | 100,000 | iter_full | 100,000 / entries | 1 | 365,560,154 | 365,473,991 | 3,655.60 | 3,654.74 |
| hash-set | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,633,610 | 2,547,592 | 82,300.31 | 79,612.25 |
| hash-set | stable | 100,000 | len | 1 / calls | 1 | 177,926 | 92,261 | 177,926 | 92,261 |
| hash-set | stable | 100,000 | new_empty | 1 / calls | 1 | 401,490 | 313,993 | 401,490 | 313,993 |
| hash-set | stable | 100,000 | populate | 100,000 / entry | 196 | 5,384,887,427 | 5,367,926,665 | 53,848.87 | 53,679.27 |
| hash-set | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 838,905 | 752,909 | 838,905 | 752,909 |
| hash-set | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 190,680 | 104,684 | 190,680 | 104,684 |
| hash-set | stable | 100,000 | storage | 1 / calls | 1 | 176,438 | 90,773 | 176,438 | 90,773 |
| hash-set | stable | 100,000 | take_hit_single | 1 / calls | 1 | 932,394 | 846,398 | 932,394 | 846,398 |
| hash-set | stable | 100,000 | take_miss_single | 1 / calls | 1 | 190,551 | 104,555 | 190,551 | 104,555 |
| hash-set | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 5,523,028 | 5,436,695 | 172,594.62 | 169,896.72 |
| hash-set | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 364,560,164 | 364,474,001 | 3,645.60 | 3,644.74 |

## Committed memory

Median before → after (net change) for each case. Full counters, all IC capacities and the median of each trial's maximum observed committed snapshot are in the memory CSVs. Missing counters remain unavailable.

| Collection | Placement | Size | Case | Wasm capacity bytes | Stable capacity bytes | Allocated block bytes |
|---|---|---:|---|---:|---:|---:|
| hash-map | retained | 100 | all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | any_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | any_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 36,608 (-4,608) |
| hash-map | retained | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 45,312 (4,096) |
| hash-map | retained | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,728 (512) |
| hash-map | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,200 → 41,216 (22,016) |
| hash-map | retained | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-map | retained | 10,000 | all_false | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | all_true | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | any_false | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | any_true | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | clear_all_bounded | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 40,960 (-1,053,184) |
| hash-map | retained | 10,000 | clear_step32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | contains_key_hit | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | contains_key_miss | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | cursor_keys_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | cursor_values_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | edit_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | edit_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | extend_mixed32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,098,240 (4,096) |
| hash-map | retained | 10,000 | find_hit | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | find_miss | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | fold_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | for_each_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | get_hit_batch32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | get_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | get_key_value_hit | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | get_key_value_miss | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | get_miss_batch32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | get_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | insert_existing_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | insert_new_batch32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,102,336 (8,192) |
| hash-map | retained | 10,000 | insert_new_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | insert_partition_boundary_probe | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | is_empty | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | iter_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | iter_prefix32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | keys_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | keys_try_next_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | len | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | new_empty | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,656 (512) |
| hash-map | retained | 10,000 | populate | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 19,200 → 1,094,144 (1,074,944) |
| hash-map | retained | 10,000 | put_existing_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | put_new_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | remove_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | remove_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | replace_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | replace_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | storage | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | swap_existing_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | swap_new_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | take_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | take_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | try_extend_mixed32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,098,240 (4,096) |
| hash-map | retained | 10,000 | try_next_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | try_next_key_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | upsert_existing_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | upsert_new_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | values_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 10,000 | values_try_next_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | retained | 100,000 | all_false | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | all_true | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | any_false | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | any_true | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | clear_all_bounded | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 40,960 (-11,641,344) |
| hash-map | retained | 100,000 | clear_step32 | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | contains_key_hit | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | contains_key_miss | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | cursor_keys_full | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | cursor_values_full | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | edit_hit_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | edit_miss_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | extend_mixed32 | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,686,400 (4,096) |
| hash-map | retained | 100,000 | find_hit | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | find_miss | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | fold_full | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | for_each_full | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | get_hit_batch32 | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | get_hit_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | get_key_value_hit | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | get_key_value_miss | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | get_miss_batch32 | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | get_miss_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | insert_existing_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | insert_new_batch32 | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,686,400 (4,096) |
| hash-map | retained | 100,000 | insert_new_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,678,208 (-4,096) |
| hash-map | retained | 100,000 | is_empty | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | iter_full | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | iter_prefix32 | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | keys_full | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | keys_try_next_full | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | len | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | new_empty | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,816 (512) |
| hash-map | retained | 100,000 | populate | 18,153,472 → 29,687,808 (11,534,336) | 65,536 → 65,536 (0) | 19,200 → 11,682,304 (11,663,104) |
| hash-map | retained | 100,000 | put_existing_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | put_new_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | remove_hit_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | remove_miss_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | replace_hit_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | replace_miss_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | storage | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | swap_existing_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | swap_new_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | take_hit_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | take_miss_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | try_extend_mixed32 | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,686,400 (4,096) |
| hash-map | retained | 100,000 | try_next_full | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | try_next_key_full | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | upsert_existing_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | upsert_new_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | values_full | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | retained | 100,000 | values_try_next_full | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100 | all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | any_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | any_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 36,608 (-4,608) |
| hash-map | stable | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 45,312 (4,096) |
| hash-map | stable | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,728 (512) |
| hash-map | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 41,216 (22,016) |
| hash-map | stable | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-map | stable | 10,000 | all_false | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | all_true | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | any_false | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | any_true | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 40,960 (-1,053,184) |
| hash-map | stable | 10,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,098,240 (4,096) |
| hash-map | stable | 10,000 | find_hit | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | find_miss | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | fold_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,102,336 (8,192) |
| hash-map | stable | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | keys_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | new_empty | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,656 (512) |
| hash-map | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 19,200 → 1,094,144 (1,074,944) |
| hash-map | stable | 10,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | storage | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,098,240 (4,096) |
| hash-map | stable | 10,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | values_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 10,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-map | stable | 100,000 | all_false | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | all_true | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | any_false | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | any_true | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 40,960 (-11,641,344) |
| hash-map | stable | 100,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,686,400 (4,096) |
| hash-map | stable | 100,000 | find_hit | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | find_miss | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | fold_full | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,686,400 (4,096) |
| hash-map | stable | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,678,208 (-4,096) |
| hash-map | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | keys_full | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | new_empty | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,816 (512) |
| hash-map | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 12,910,592 (11,534,336) | 19,200 → 11,682,304 (11,663,104) |
| hash-map | stable | 100,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | storage | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,686,400 (4,096) |
| hash-map | stable | 100,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | values_full | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-map | stable | 100,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | retained | 100 | all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | any_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | any_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 36,608 (-4,608) |
| hash-set | retained | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 45,312 (4,096) |
| hash-set | retained | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,728 (512) |
| hash-set | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,200 → 41,216 (22,016) |
| hash-set | retained | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 41,216 → 41,216 (0) |
| hash-set | retained | 10,000 | all_false | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 10,000 | all_true | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 10,000 | any_false | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 10,000 | any_true | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 10,000 | clear_all_bounded | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 40,960 (-1,053,184) |
| hash-set | retained | 10,000 | clear_step32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 10,000 | contains_hit_batch32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 10,000 | contains_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 10,000 | contains_miss_batch32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 10,000 | contains_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 10,000 | extend_mixed32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,098,240 (4,096) |
| hash-set | retained | 10,000 | find_hit | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 10,000 | find_miss | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 10,000 | fold_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 10,000 | for_each_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 10,000 | get_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 10,000 | get_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 10,000 | insert_existing_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 10,000 | insert_new_batch32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,102,336 (8,192) |
| hash-set | retained | 10,000 | insert_new_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 10,000 | insert_partition_boundary_probe | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 10,000 | is_empty | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 10,000 | iter_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 10,000 | iter_prefix32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 10,000 | len | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 10,000 | new_empty | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,656 (512) |
| hash-set | retained | 10,000 | populate | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 19,200 → 1,094,144 (1,074,944) |
| hash-set | retained | 10,000 | remove_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 10,000 | remove_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 10,000 | storage | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 10,000 | take_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 10,000 | take_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 10,000 | try_extend_mixed32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,098,240 (4,096) |
| hash-set | retained | 10,000 | try_next_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | retained | 100,000 | all_false | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | retained | 100,000 | all_true | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | retained | 100,000 | any_false | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | retained | 100,000 | any_true | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | retained | 100,000 | clear_all_bounded | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 40,960 (-11,641,344) |
| hash-set | retained | 100,000 | clear_step32 | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | retained | 100,000 | contains_hit_batch32 | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | retained | 100,000 | contains_hit_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | retained | 100,000 | contains_miss_batch32 | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | retained | 100,000 | contains_miss_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | retained | 100,000 | extend_mixed32 | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,686,400 (4,096) |
| hash-set | retained | 100,000 | find_hit | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | retained | 100,000 | find_miss | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | retained | 100,000 | fold_full | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | retained | 100,000 | for_each_full | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | retained | 100,000 | get_hit_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | retained | 100,000 | get_miss_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | retained | 100,000 | insert_existing_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | retained | 100,000 | insert_new_batch32 | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,686,400 (4,096) |
| hash-set | retained | 100,000 | insert_new_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | retained | 100,000 | insert_partition_boundary_probe | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,678,208 (-4,096) |
| hash-set | retained | 100,000 | is_empty | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | retained | 100,000 | iter_full | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | retained | 100,000 | iter_prefix32 | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | retained | 100,000 | len | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | retained | 100,000 | new_empty | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,816 (512) |
| hash-set | retained | 100,000 | populate | 18,153,472 → 29,687,808 (11,534,336) | 65,536 → 65,536 (0) | 19,200 → 11,682,304 (11,663,104) |
| hash-set | retained | 100,000 | remove_hit_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | retained | 100,000 | remove_miss_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | retained | 100,000 | storage | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | retained | 100,000 | take_hit_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | retained | 100,000 | take_miss_single | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | retained | 100,000 | try_extend_mixed32 | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,686,400 (4,096) |
| hash-set | retained | 100,000 | try_next_full | 29,687,808 → 29,687,808 (0) | 65,536 → 65,536 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | stable | 100 | all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | any_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | any_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 36,608 (-4,608) |
| hash-set | stable | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 45,312 (4,096) |
| hash-set | stable | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,728 (512) |
| hash-set | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 41,216 (22,016) |
| hash-set | stable | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 41,216 → 41,216 (0) |
| hash-set | stable | 10,000 | all_false | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 10,000 | all_true | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 10,000 | any_false | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 10,000 | any_true | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 10,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 40,960 (-1,053,184) |
| hash-set | stable | 10,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 10,000 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 10,000 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 10,000 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 10,000 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 10,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,098,240 (4,096) |
| hash-set | stable | 10,000 | find_hit | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 10,000 | find_miss | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 10,000 | fold_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 10,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 10,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 10,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,102,336 (8,192) |
| hash-set | stable | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 10,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 10,000 | new_empty | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,656 (512) |
| hash-set | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 19,200 → 1,094,144 (1,074,944) |
| hash-set | stable | 10,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 10,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 10,000 | storage | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 10,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 10,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 10,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,098,240 (4,096) |
| hash-set | stable | 10,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,094,144 → 1,094,144 (0) |
| hash-set | stable | 100,000 | all_false | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | stable | 100,000 | all_true | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | stable | 100,000 | any_false | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | stable | 100,000 | any_true | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | stable | 100,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 40,960 (-11,641,344) |
| hash-set | stable | 100,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | stable | 100,000 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | stable | 100,000 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | stable | 100,000 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | stable | 100,000 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | stable | 100,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,686,400 (4,096) |
| hash-set | stable | 100,000 | find_hit | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | stable | 100,000 | find_miss | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | stable | 100,000 | fold_full | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | stable | 100,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | stable | 100,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | stable | 100,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,686,400 (4,096) |
| hash-set | stable | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | stable | 100,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,678,208 (-4,096) |
| hash-set | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | stable | 100,000 | new_empty | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,816 (512) |
| hash-set | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 12,910,592 (11,534,336) | 19,200 → 11,682,304 (11,663,104) |
| hash-set | stable | 100,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | stable | 100,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | stable | 100,000 | storage | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | stable | 100,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | stable | 100,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |
| hash-set | stable | 100,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,686,400 (4,096) |
| hash-set | stable | 100,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 12,910,592 → 12,910,592 (0) | 11,682,304 → 11,682,304 (0) |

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
- Archived raw-file SHA-256: `a9c00bff0c0347d9fa55d65c5eae2063e8e129e00814081c434cc6259a7c23a0` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [hash-map-retained](artifacts/hash-map-retained.wasm) | 1,075,322 | `5c059a95b7db72e590925e303efa8b43caceb24dd5e07dd7acf189b78f60e7cc` |
| [hash-map-stable](artifacts/hash-map-stable.wasm) | 1,075,375 | `c251e0b7b1e1f24f0d2e996a9d8adbbb95d222afa4a43c13a9e8ffabb7e92f5d` |
| [hash-set-retained](artifacts/hash-set-retained.wasm) | 1,056,263 | `49ece6aa831589e7a243298ff64c0fb10c9952f7dbb7b685bab053781ac01151` |
| [hash-set-stable](artifacts/hash-set-stable.wasm) | 1,056,316 | `6573d1ce0b16910a66014cdcee8fd2b34360ab218f4fb5aef55e6a23626762f5` |
