# cdk-rsx collection API benchmark — 2026-10-17 13:59:19 UTC

Focused configuration (complete for the selected cases): 1,098 cases, 1,098 verified samples, 4,720 measured canister messages; 1 trial(s) per case. Sizes: 100, 10,000, 100,000. Placements: retained, stable.

Raw verified outputs and per-message snapshots: [api.json.gz](api.json.gz). All instruction summaries: [summary.csv](summary.csv); per-trial totals: [samples.csv](samples.csv); per-message counters: [steps.csv](steps.csv); all memory summaries: [memory-summary.csv](memory-summary.csv); all per-trial memory measurements: [memory.csv](memory.csv).

## Measurement boundaries

performance_counter(0). Body includes root scope admission/finalization; inner includes module field access, collection operation, output allocation/checksum. Candid decoding/encoding, request construction, snapshot control, preparation, verification and memory queries excluded. Read workloads execute as updates with immutable scoped access.

Each row reports the median of measured totals, and divides that median by the declared number of units. Operations that stream or clear in several bounded messages sum those measured messages. Setup and verification are outside the timed samples. `populate` measures construction of the initial population; it does not imply separate timing of every constructor. The raw run records its setup and output checks. Cell and Blob sizes denote bytes; Bloom filter sizes denote configured capacity; other collection sizes denote entries unless the case unit says otherwise. Bloom filters have no exact cardinality: `state.entries` is null, never a capacity or insertion count disguised as cardinality.

Wasm/stable figures are committed IC capacities. Store counters are separately named and may overlap; do not add allocated, reserved and pooled bytes. Net means after minus before, including negative changes. The maximum observed committed snapshot samples message boundaries; it is **not an intra-call memory peak**. Allocation traffic, temporary peak heap, dirty pages and billed cycles are **unavailable** unless explicitly recorded by the runner. No absent metric is zero-filled. One trial supplies no repeatability evidence; repeated deterministic trials do not cover other payload types or key distributions.

This is the current RSX API suite. It does not establish a comparison with mo:fast or upstream stable structures; such comparisons require matched workloads and recorded reference runs.

All canonical workloads use module-owned persistent memory and ordinary scoped field access. Fixture composition changed from historical direct collection bindings; body deltas are not isolated algorithm changes.

**New collection trace:** hash-map/hash-set/radix-map/bloom-filter use shuffled integer ordinals 0..size; map values equal keys, radix keys are BE8; differs from BTreeMap full-width alternating-key trace

**Radix auxiliary corpus:** corpus32_* uses a fixed separate 32-key long-prefix/branching/binary-key corpus; size remains the main numeric population, not the auxiliary corpus size

**Hash partition probe:** insert_partition_boundary_probe inserts key100123 at every size; historical baseline16 leaf-partition probe, not a selected32 split-boundary guarantee

## Instructions

Body/inner columns are total instructions for the case; `/unit` columns use the declared normalization. Min/max over trials are retained in CSV.

| Collection | Placement | Size | Case | Count / unit | Messages | Body total | Inner total | Body/unit | Inner/unit |
|---|---|---:|---|---|---:|---:|---:|---:|---:|
| map | retained | 100 | all_false_first | 1 / entries | 1 | 112,143 | 27,685 | 112,143 | 27,685 |
| map | retained | 100 | all_true_full | 100 / entries | 1 | 186,665 | 102,207 | 1,866.65 | 1,022.07 |
| map | retained | 100 | any_first | 1 / entries | 1 | 112,172 | 27,714 | 112,172 | 27,714 |
| map | retained | 100 | any_miss_full | 100 / entries | 1 | 187,586 | 103,128 | 1,875.86 | 1,031.28 |
| map | retained | 100 | clear_all_bounded1024 | 100 / entries | 1 | 1,342,585 | 1,256,823 | 13,425.85 | 12,568.23 |
| map | retained | 100 | clear_budget32 | 32 / entries | 1 | 640,027 | 554,265 | 20,000.84 | 17,320.78 |
| map | retained | 100 | collect_seek75_page32 | 25 / entries | 1 | 137,936 | 53,493 | 5,517.44 | 2,139.72 |
| map | retained | 100 | contains_key_hit | 1 / entries | 1 | 97,571 | 13,113 | 97,571 | 13,113 |
| map | retained | 100 | contains_key_miss | 1 / entries | 1 | 97,467 | 13,009 | 97,467 | 13,009 |
| map | retained | 100 | copied | 100 / entries | 1 | 2,488,658 | 2,400,997 | 24,886.58 | 24,009.97 |
| map | retained | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 2,431,183 | 2,345,421 | 24,311.83 | 23,454.21 |
| map | retained | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 122,219 | 37,761 | 4,888.76 | 1,510.44 |
| map | retained | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 131,923 | 47,465 | 5,276.92 | 1,898.60 |
| map | retained | 100 | edit_hit_single | 1 / entries | 1 | 211,365 | 125,603 | 211,365 | 125,603 |
| map | retained | 100 | edit_miss_single | 1 / entries | 1 | 114,603 | 28,841 | 114,603 | 28,841 |
| map | retained | 100 | extend_existing32 | 32 / entries | 1 | 544,138 | 458,376 | 17,004.31 | 14,324.25 |
| map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 578,530 | 492,768 | 18,079.06 | 15,399 |
| map | retained | 100 | extend_new32 | 32 / entries | 1 | 808,920 | 723,158 | 25,278.75 | 22,598.69 |
| map | retained | 100 | filter_map_half | 100 / entries | 1 | 1,484,063 | 1,396,402 | 14,840.63 | 13,964.02 |
| map | retained | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 1,427,325 | 1,341,563 | 14,273.25 | 13,415.63 |
| map | retained | 100 | find_first | 1 / entries | 1 | 112,162 | 27,704 | 112,162 | 27,704 |
| map | retained | 100 | find_last | 100 / entries | 1 | 187,322 | 102,864 | 1,873.22 | 1,028.64 |
| map | retained | 100 | find_middle | 51 / entries | 1 | 147,233 | 62,775 | 2,886.92 | 1,230.88 |
| map | retained | 100 | find_miss_full | 100 / entries | 1 | 187,469 | 103,011 | 1,874.69 | 1,030.11 |
| map | retained | 100 | first | 1 / calls | 1 | 112,643 | 28,185 | 112,643 | 28,185 |
| map | retained | 100 | fold | 100 / entries | 1 | 195,493 | 111,035 | 1,954.93 | 1,110.35 |
| map | retained | 100 | for_each | 100 / entries | 1 | 187,653 | 103,195 | 1,876.53 | 1,031.95 |
| map | retained | 100 | from_iter | 100 / entries | 1 | 2,296,613 | 2,208,965 | 22,966.13 | 22,089.65 |
| map | retained | 100 | get_hit_batch32 | 32 / entries | 1 | 221,932 | 137,575 | 6,935.38 | 4,299.22 |
| map | retained | 100 | get_hit_single | 1 / entries | 1 | 98,030 | 13,572 | 98,030 | 13,572 |
| map | retained | 100 | get_key_value_hit | 1 / entries | 1 | 97,885 | 13,427 | 97,885 | 13,427 |
| map | retained | 100 | get_key_value_miss | 1 / entries | 1 | 97,395 | 12,937 | 97,395 | 12,937 |
| map | retained | 100 | get_miss_single | 1 / entries | 1 | 97,532 | 13,074 | 97,532 | 13,074 |
| map | retained | 100 | insert_existing_single | 1 / entries | 1 | 187,284 | 101,522 | 187,284 | 101,522 |
| map | retained | 100 | insert_new_single | 1 / entries | 1 | 189,090 | 103,328 | 189,090 | 103,328 |
| map | retained | 100 | is_empty | 1 / calls | 1 | 93,477 | 9,138 | 93,477 | 9,138 |
| map | retained | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 132,090 | 47,632 | 5,283.60 | 1,905.28 |
| map | retained | 100 | iter_full | 100 / entries | 1 | 189,411 | 104,953 | 1,894.11 | 1,049.53 |
| map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 132,162 | 47,704 | 4,130.06 | 1,490.75 |
| map | retained | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 137,885 | 53,442 | 4,308.91 | 1,670.06 |
| map | retained | 100 | iter_rev_full | 100 / entries | 1 | 198,578 | 114,120 | 1,985.78 | 1,141.20 |
| map | retained | 100 | iter_rev_prefix32 | 32 / entries | 1 | 141,607 | 57,149 | 4,425.22 | 1,785.91 |
| map | retained | 100 | keys_full | 100 / entries | 1 | 156,673 | 72,215 | 1,566.73 | 722.15 |
| map | retained | 100 | keys_prefix32 | 32 / entries | 1 | 120,280 | 35,822 | 3,758.75 | 1,119.44 |
| map | retained | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 128,129 | 43,671 | 5,125.16 | 1,746.84 |
| map | retained | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 123,304 | 38,846 | 4,932.16 | 1,553.84 |
| map | retained | 100 | keys_rev_full | 100 / entries | 1 | 164,017 | 79,559 | 1,640.17 | 795.59 |
| map | retained | 100 | keys_rev_prefix32 | 32 / entries | 1 | 127,984 | 43,526 | 3,999.50 | 1,360.19 |
| map | retained | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 123,248 | 38,790 | 4,929.92 | 1,551.60 |
| map | retained | 100 | last | 1 / calls | 1 | 115,018 | 30,560 | 115,018 | 30,560 |
| map | retained | 100 | len | 1 / calls | 1 | 93,475 | 9,136 | 93,475 | 9,136 |
| map | retained | 100 | new | 1 / calls | 1 | 243,250 | 156,000 | 243,250 | 156,000 |
| map | retained | 100 | pop_first | 1 / entries | 1 | 217,200 | 131,438 | 217,200 | 131,438 |
| map | retained | 100 | pop_last | 1 / entries | 1 | 210,094 | 124,332 | 210,094 | 124,332 |
| map | retained | 100 | populate | 100 / entry | 1 | 2,310,269 | 2,224,835 | 23,102.69 | 22,248.35 |
| map | retained | 100 | put_existing_single | 1 / entries | 1 | 186,594 | 100,832 | 186,594 | 100,832 |
| map | retained | 100 | put_new_single | 1 / entries | 1 | 188,400 | 102,638 | 188,400 | 102,638 |
| map | retained | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 142,514 | 58,056 | 5,700.56 | 2,322.24 |
| map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 136,959 | 52,501 | 5,478.36 | 2,100.04 |
| map | retained | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 128,330 | 43,887 | 5,133.20 | 1,755.48 |
| map | retained | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 123,059 | 38,601 | 4,922.36 | 1,544.04 |
| map | retained | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 141,293 | 56,850 | 5,651.72 | 2,274 |
| map | retained | 100 | read_page_seek75_page32 | 25 / entries | 1 | 135,985 | 51,527 | 5,439.40 | 2,061.08 |
| map | retained | 100 | remove_hit_single | 1 / entries | 1 | 290,455 | 204,693 | 290,455 | 204,693 |
| map | retained | 100 | remove_miss_single | 1 / entries | 1 | 114,590 | 28,828 | 114,590 | 28,828 |
| map | retained | 100 | replace_hit_single | 1 / entries | 1 | 211,318 | 125,556 | 211,318 | 125,556 |
| map | retained | 100 | replace_miss_single | 1 / entries | 1 | 114,548 | 28,786 | 114,548 | 28,786 |
| map | retained | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,174,255 | 4,088,493 | 41,742.55 | 40,884.93 |
| map | retained | 100 | retain_budget32 | 32 / entries | 1 | 963,078 | 877,316 | 30,096.19 | 27,416.12 |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 125,600 | 41,142 | 3,925 | 1,285.69 |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 137,661 | 53,218 | 4,301.91 | 1,663.06 |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 125,114 | 40,656 | 3,909.81 | 1,270.50 |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 125,104 | 40,646 | 3,909.50 | 1,270.19 |
| map | retained | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 136,763 | 52,320 | 4,273.84 | 1,635 |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 136,630 | 52,187 | 4,269.69 | 1,630.84 |
| map | retained | 100 | storage | 1 / calls | 1 | 92,711 | 8,372 | 92,711 | 8,372 |
| map | retained | 100 | swap_existing_single | 1 / entries | 1 | 187,701 | 101,939 | 187,701 | 101,939 |
| map | retained | 100 | swap_new_single | 1 / entries | 1 | 189,127 | 103,365 | 189,127 | 103,365 |
| map | retained | 100 | take_entry_hit_single | 1 / entries | 1 | 291,071 | 205,309 | 291,071 | 205,309 |
| map | retained | 100 | take_entry_miss_single | 1 / entries | 1 | 114,564 | 28,802 | 114,564 | 28,802 |
| map | retained | 100 | take_hit_single | 1 / entries | 1 | 290,845 | 205,083 | 290,845 | 205,083 |
| map | retained | 100 | take_miss_single | 1 / entries | 1 | 114,573 | 28,811 | 114,573 | 28,811 |
| map | retained | 100 | try_extend_new32 | 32 / entries | 1 | 808,192 | 722,430 | 25,256 | 22,575.94 |
| map | retained | 100 | try_fold_full | 100 / entries | 1 | 287,559 | 203,101 | 2,875.59 | 2,031.01 |
| map | retained | 100 | try_fold_prefix32 | 32 / entries | 1 | 163,806 | 79,348 | 5,118.94 | 2,479.62 |
| map | retained | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 121,740 | 37,282 | 4,869.60 | 1,491.28 |
| map | retained | 100 | try_next_seek75_page32 | 25 / entries | 1 | 131,597 | 47,139 | 5,263.88 | 1,885.56 |
| map | retained | 100 | upsert_existing_single | 1 / entries | 1 | 211,369 | 125,607 | 211,369 | 125,607 |
| map | retained | 100 | upsert_new_single | 1 / entries | 1 | 207,712 | 121,950 | 207,712 | 121,950 |
| map | retained | 100 | values_full | 100 / entries | 1 | 188,477 | 104,019 | 1,884.77 | 1,040.19 |
| map | retained | 100 | values_prefix32 | 32 / entries | 1 | 131,568 | 47,110 | 4,111.50 | 1,472.19 |
| map | retained | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 131,450 | 46,992 | 5,258 | 1,879.68 |
| map | retained | 10,000 | all_false_first | 1 / entries | 1 | 191,515 | 107,033 | 191,515 | 107,033 |
| map | retained | 10,000 | all_true_full | 10,000 / entries | 1 | 9,716,737 | 9,632,255 | 971.67 | 963.23 |
| map | retained | 10,000 | any_first | 1 / entries | 1 | 191,544 | 107,062 | 191,544 | 107,062 |
| map | retained | 10,000 | any_miss_full | 10,000 / entries | 1 | 9,806,758 | 9,722,276 | 980.68 | 972.23 |
| map | retained | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 155,694,265 | 154,836,645 | 15,569.43 | 15,483.66 |
| map | retained | 10,000 | clear_budget32 | 32 / entries | 1 | 1,174,258 | 1,088,496 | 36,695.56 | 34,015.50 |
| map | retained | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 630,250 | 545,768 | 19,695.31 | 17,055.25 |
| map | retained | 10,000 | contains_key_hit | 1 / entries | 1 | 339,170 | 254,440 | 339,170 | 254,440 |
| map | retained | 10,000 | contains_key_miss | 1 / entries | 1 | 339,160 | 254,430 | 339,160 | 254,430 |
| map | retained | 10,000 | copied | 10,000 / entries | 1 | 235,157,407 | 235,069,752 | 23,515.74 | 23,506.98 |
| map | retained | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 254,915,229 | 254,057,609 | 25,491.52 | 25,405.76 |
| map | retained | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 450,971 | 366,489 | 14,092.84 | 11,452.78 |
| map | retained | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 624,048 | 539,566 | 19,501.50 | 16,861.44 |
| map | retained | 10,000 | edit_hit_single | 1 / entries | 1 | 692,601 | 606,839 | 692,601 | 606,839 |
| map | retained | 10,000 | edit_miss_single | 1 / entries | 1 | 358,512 | 272,750 | 358,512 | 272,750 |
| map | retained | 10,000 | extend_existing32 | 32 / entries | 1 | 2,547,227 | 2,461,465 | 79,600.84 | 76,920.78 |
| map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 1,303,695 | 1,217,933 | 40,740.47 | 38,060.41 |
| map | retained | 10,000 | extend_new32 | 32 / entries | 1 | 1,449,525 | 1,363,763 | 45,297.66 | 42,617.59 |
| map | retained | 10,000 | filter_map_half | 10,000 / entries | 1 | 119,976,725 | 119,889,070 | 11,997.67 | 11,988.91 |
| map | retained | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 134,458,980 | 133,601,360 | 13,445.90 | 13,360.14 |
| map | retained | 10,000 | find_first | 1 / entries | 1 | 191,534 | 107,052 | 191,534 | 107,052 |
| map | retained | 10,000 | find_last | 10,000 / entries | 1 | 9,796,594 | 9,712,112 | 979.66 | 971.21 |
| map | retained | 10,000 | find_middle | 5,001 / entries | 1 | 5,434,874 | 5,350,392 | 1,086.76 | 1,069.86 |
| map | retained | 10,000 | find_miss_full | 10,000 / entries | 1 | 9,796,741 | 9,712,259 | 979.67 | 971.23 |
| map | retained | 10,000 | first | 1 / calls | 1 | 192,015 | 107,533 | 192,015 | 107,533 |
| map | retained | 10,000 | fold | 10,000 / entries | 1 | 10,616,556 | 10,532,074 | 1,061.66 | 1,053.21 |
| map | retained | 10,000 | for_each | 10,000 / entries | 1 | 9,886,016 | 9,801,534 | 988.60 | 980.15 |
| map | retained | 10,000 | from_iter | 10,000 / entries | 1 | 232,864,849 | 232,777,157 | 23,286.48 | 23,277.72 |
| map | retained | 10,000 | get_hit_batch32 | 32 / entries | 1 | 1,219,773 | 1,135,416 | 38,117.91 | 35,481.75 |
| map | retained | 10,000 | get_hit_single | 1 / entries | 1 | 419,139 | 334,657 | 419,139 | 334,657 |
| map | retained | 10,000 | get_key_value_hit | 1 / entries | 1 | 419,479 | 334,749 | 419,479 | 334,749 |
| map | retained | 10,000 | get_key_value_miss | 1 / entries | 1 | 339,083 | 254,353 | 339,083 | 254,353 |
| map | retained | 10,000 | get_miss_single | 1 / entries | 1 | 338,735 | 254,253 | 338,735 | 254,253 |
| map | retained | 10,000 | insert_existing_single | 1 / entries | 1 | 670,014 | 584,252 | 670,014 | 584,252 |
| map | retained | 10,000 | insert_new_single | 1 / entries | 1 | 672,518 | 586,756 | 672,518 | 586,756 |
| map | retained | 10,000 | is_empty | 1 / calls | 1 | 93,501 | 9,138 | 93,501 | 9,138 |
| map | retained | 10,000 | iter_from_seek75_page32 | 32 / entries | 1 | 624,271 | 539,789 | 19,508.47 | 16,868.41 |
| map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 10,006,574 | 9,922,092 | 1,000.66 | 992.21 |
| map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 300,778 | 216,296 | 9,399.31 | 6,759.25 |
| map | retained | 10,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 567,719 | 483,237 | 17,741.22 | 15,101.16 |
| map | retained | 10,000 | iter_rev_full | 10,000 / entries | 1 | 10,388,040 | 10,303,558 | 1,038.80 | 1,030.36 |
| map | retained | 10,000 | iter_rev_prefix32 | 32 / entries | 1 | 565,422 | 480,940 | 17,669.44 | 15,029.38 |
| map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 6,918,864 | 6,834,382 | 691.89 | 683.44 |
| map | retained | 10,000 | keys_prefix32 | 32 / entries | 1 | 287,589 | 203,107 | 8,987.16 | 6,347.09 |
| map | retained | 10,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 480,004 | 395,274 | 15,000.12 | 12,352.31 |
| map | retained | 10,000 | keys_range_seek75_page32 | 32 / entries | 1 | 452,126 | 367,396 | 14,128.94 | 11,481.12 |
| map | retained | 10,000 | keys_rev_full | 10,000 / entries | 1 | 7,198,360 | 7,113,878 | 719.84 | 711.39 |
| map | retained | 10,000 | keys_rev_prefix32 | 32 / entries | 1 | 392,813 | 308,331 | 12,275.41 | 9,635.34 |
| map | retained | 10,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 452,317 | 367,835 | 14,134.91 | 11,494.84 |
| map | retained | 10,000 | last | 1 / calls | 1 | 360,102 | 275,620 | 360,102 | 275,620 |
| map | retained | 10,000 | len | 1 / calls | 1 | 93,499 | 9,136 | 93,499 | 9,136 |
| map | retained | 10,000 | new | 1 / calls | 1 | 243,305 | 156,011 | 243,305 | 156,011 |
| map | retained | 10,000 | pop_first | 1 / entries | 1 | 294,508 | 208,746 | 294,508 | 208,746 |
| map | retained | 10,000 | pop_last | 1 / entries | 1 | 532,700 | 446,938 | 532,700 | 446,938 |
| map | retained | 10,000 | populate | 10,000 / entry | 20 | 241,858,977 | 240,119,480 | 24,185.90 | 24,011.95 |
| map | retained | 10,000 | put_existing_single | 1 / entries | 1 | 669,324 | 583,562 | 669,324 | 583,562 |
| map | retained | 10,000 | put_new_single | 1 / entries | 1 | 671,828 | 586,066 | 671,828 | 586,066 |
| map | retained | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 658,216 | 573,486 | 20,569.25 | 17,921.44 |
| map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 629,679 | 545,197 | 19,677.47 | 17,037.41 |
| map | retained | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 480,371 | 395,641 | 15,011.59 | 12,363.78 |
| map | retained | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 451,749 | 367,019 | 14,117.16 | 11,469.34 |
| map | retained | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 657,032 | 572,302 | 20,532.25 | 17,884.44 |
| map | retained | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 628,365 | 543,635 | 19,636.41 | 16,988.59 |
| map | retained | 10,000 | remove_hit_single | 1 / entries | 1 | 529,322 | 443,560 | 529,322 | 443,560 |
| map | retained | 10,000 | remove_miss_single | 1 / entries | 1 | 358,791 | 273,029 | 358,791 | 273,029 |
| map | retained | 10,000 | replace_hit_single | 1 / entries | 1 | 692,554 | 606,792 | 692,554 | 606,792 |
| map | retained | 10,000 | replace_miss_single | 1 / entries | 1 | 358,457 | 272,695 | 358,457 | 272,695 |
| map | retained | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 497,384,934 | 496,527,314 | 49,738.49 | 49,652.73 |
| map | retained | 10,000 | retain_budget32 | 32 / entries | 1 | 1,936,542 | 1,850,780 | 60,516.94 | 57,836.88 |
| map | retained | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 394,320 | 309,838 | 12,322.50 | 9,682.44 |
| map | retained | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 567,237 | 482,755 | 17,726.16 | 15,086.09 |
| map | retained | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 393,834 | 309,352 | 12,307.31 | 9,667.25 |
| map | retained | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 393,824 | 309,342 | 12,307 | 9,666.94 |
| map | retained | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 566,597 | 482,115 | 17,706.16 | 15,066.09 |
| map | retained | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 566,206 | 481,724 | 17,693.94 | 15,053.88 |
| map | retained | 10,000 | storage | 1 / calls | 1 | 92,726 | 8,363 | 92,726 | 8,363 |
| map | retained | 10,000 | swap_existing_single | 1 / entries | 1 | 670,432 | 584,670 | 670,432 | 584,670 |
| map | retained | 10,000 | swap_new_single | 1 / entries | 1 | 672,556 | 586,794 | 672,556 | 586,794 |
| map | retained | 10,000 | take_entry_hit_single | 1 / entries | 1 | 609,936 | 524,174 | 609,936 | 524,174 |
| map | retained | 10,000 | take_entry_miss_single | 1 / entries | 1 | 358,777 | 273,015 | 358,777 | 273,015 |
| map | retained | 10,000 | take_hit_single | 1 / entries | 1 | 609,713 | 523,951 | 609,713 | 523,951 |
| map | retained | 10,000 | take_miss_single | 1 / entries | 1 | 358,775 | 273,013 | 358,775 | 273,013 |
| map | retained | 10,000 | try_extend_new32 | 32 / entries | 1 | 1,456,223 | 1,370,461 | 45,506.97 | 42,826.91 |
| map | retained | 10,000 | try_fold_full | 10,000 / entries | 1 | 19,786,922 | 19,702,440 | 1,978.69 | 1,970.24 |
| map | retained | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 332,422 | 247,940 | 10,388.19 | 7,748.12 |
| map | retained | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 450,463 | 365,981 | 14,076.97 | 11,436.91 |
| map | retained | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 623,495 | 539,013 | 19,484.22 | 16,844.16 |
| map | retained | 10,000 | upsert_existing_single | 1 / entries | 1 | 692,605 | 606,843 | 692,605 | 606,843 |
| map | retained | 10,000 | upsert_new_single | 1 / entries | 1 | 695,049 | 609,287 | 695,049 | 609,287 |
| map | retained | 10,000 | values_full | 10,000 / entries | 1 | 9,956,140 | 9,871,658 | 995.61 | 987.17 |
| map | retained | 10,000 | values_prefix32 | 32 / entries | 1 | 300,184 | 215,702 | 9,380.75 | 6,740.69 |
| map | retained | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 623,558 | 539,076 | 19,486.19 | 16,846.12 |
| map | retained | 100,000 | all_false_first | 1 / entries | 1 | 190,345 | 105,863 | 190,345 | 105,863 |
| map | retained | 100,000 | all_true_full | 100,000 / entries | 1 | 95,313,067 | 95,228,585 | 953.13 | 952.29 |
| map | retained | 100,000 | any_first | 1 / entries | 1 | 190,374 | 105,892 | 190,374 | 105,892 |
| map | retained | 100,000 | any_miss_full | 100,000 / entries | 1 | 96,213,088 | 96,128,606 | 962.13 | 961.29 |
| map | retained | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 2,785,463,719 | 2,777,059,043 | 27,854.64 | 27,770.59 |
| map | retained | 100,000 | clear_budget32 | 32 / entries | 1 | 1,943,571 | 1,857,809 | 60,736.59 | 58,056.53 |
| map | retained | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 795,283 | 710,801 | 24,852.59 | 22,212.53 |
| map | retained | 100,000 | contains_key_hit | 1 / entries | 1 | 339,430 | 254,700 | 339,430 | 254,700 |
| map | retained | 100,000 | contains_key_miss | 1 / entries | 1 | 339,306 | 254,576 | 339,306 | 254,576 |
| map | retained | 100,000 | copied | 100,000 / entries | 1 | 2,417,550,446 | 2,417,462,791 | 24,175.50 | 24,174.63 |
| map | retained | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 2,986,567,214 | 2,978,162,538 | 29,865.67 | 29,781.63 |
| map | retained | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 535,514 | 451,032 | 16,734.81 | 14,094.75 |
| map | retained | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 788,715 | 704,233 | 24,647.34 | 22,007.28 |
| map | retained | 100,000 | edit_hit_single | 1 / entries | 1 | 707,681 | 621,919 | 707,681 | 621,919 |
| map | retained | 100,000 | edit_miss_single | 1 / entries | 1 | 355,515 | 269,753 | 355,515 | 269,753 |
| map | retained | 100,000 | extend_existing32 | 32 / entries | 1 | 8,153,518 | 8,067,756 | 254,797.44 | 252,117.38 |
| map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 1,466,311 | 1,380,549 | 45,822.22 | 43,142.16 |
| map | retained | 100,000 | extend_new32 | 32 / entries | 1 | 2,074,901 | 1,989,139 | 64,840.66 | 62,160.59 |
| map | retained | 100,000 | filter_map_half | 100,000 / entries | 1 | 1,248,608,518 | 1,248,520,863 | 12,486.09 | 12,485.21 |
| map | retained | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 1,777,743,206 | 1,769,338,530 | 17,777.43 | 17,693.39 |
| map | retained | 100,000 | find_first | 1 / entries | 1 | 190,364 | 105,882 | 190,364 | 105,882 |
| map | retained | 100,000 | find_last | 100,000 / entries | 1 | 96,112,924 | 96,028,442 | 961.13 | 960.28 |
| map | retained | 100,000 | find_middle | 50,001 / entries | 1 | 52,514,332 | 52,429,850 | 1,050.27 | 1,048.58 |
| map | retained | 100,000 | find_miss_full | 100,000 / entries | 1 | 96,113,071 | 96,028,589 | 961.13 | 960.29 |
| map | retained | 100,000 | first | 1 / calls | 1 | 190,845 | 106,363 | 190,845 | 106,363 |
| map | retained | 100,000 | fold | 100,000 / entries | 1 | 104,312,886 | 104,228,404 | 1,043.13 | 1,042.28 |
| map | retained | 100,000 | for_each | 100,000 / entries | 1 | 97,012,346 | 96,927,864 | 970.12 | 969.28 |
| map | retained | 100,000 | from_iter | 100,000 / entries | 1 | 2,380,447,752 | 2,380,360,060 | 23,804.48 | 23,803.60 |
| map | retained | 100,000 | get_hit_batch32 | 32 / entries | 1 | 4,425,371 | 4,341,014 | 138,292.84 | 135,656.69 |
| map | retained | 100,000 | get_hit_single | 1 / entries | 1 | 419,399 | 334,917 | 419,399 | 334,917 |
| map | retained | 100,000 | get_key_value_hit | 1 / entries | 1 | 419,739 | 335,009 | 419,739 | 335,009 |
| map | retained | 100,000 | get_key_value_miss | 1 / entries | 1 | 339,229 | 254,499 | 339,229 | 254,499 |
| map | retained | 100,000 | get_miss_single | 1 / entries | 1 | 338,881 | 254,399 | 338,881 | 254,399 |
| map | retained | 100,000 | insert_existing_single | 1 / entries | 1 | 670,772 | 585,010 | 670,772 | 585,010 |
| map | retained | 100,000 | insert_new_single | 1 / entries | 1 | 672,153 | 586,391 | 672,153 | 586,391 |
| map | retained | 100,000 | is_empty | 1 / calls | 1 | 93,501 | 9,138 | 93,501 | 9,138 |
| map | retained | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 788,938 | 704,456 | 24,654.31 | 22,014.25 |
| map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 98,212,904 | 98,128,422 | 982.13 | 981.28 |
| map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 371,133 | 286,651 | 11,597.91 | 8,957.84 |
| map | retained | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 664,347 | 579,865 | 20,760.84 | 18,120.78 |
| map | retained | 100,000 | iter_rev_full | 100,000 / entries | 1 | 101,898,244 | 101,813,762 | 1,018.98 | 1,018.14 |
| map | retained | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 588,351 | 503,869 | 18,385.97 | 15,745.91 |
| map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 67,418,826 | 67,334,344 | 674.19 | 673.34 |
| map | retained | 100,000 | keys_prefix32 | 32 / entries | 1 | 279,595 | 195,113 | 8,737.34 | 6,097.28 |
| map | retained | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 575,974 | 491,244 | 17,999.19 | 15,351.38 |
| map | retained | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 536,630 | 451,900 | 16,769.69 | 14,121.88 |
| map | retained | 100,000 | keys_rev_full | 100,000 / entries | 1 | 70,017,124 | 69,932,642 | 700.17 | 699.33 |
| map | retained | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 494,938 | 410,456 | 15,466.81 | 12,826.75 |
| map | retained | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 536,860 | 452,378 | 16,776.88 | 14,136.81 |
| map | retained | 100,000 | last | 1 / calls | 1 | 363,156 | 278,674 | 363,156 | 278,674 |
| map | retained | 100,000 | len | 1 / calls | 1 | 93,499 | 9,136 | 93,499 | 9,136 |
| map | retained | 100,000 | new | 1 / calls | 1 | 243,305 | 156,011 | 243,305 | 156,011 |
| map | retained | 100,000 | pop_first | 1 / entries | 1 | 290,596 | 204,834 | 290,596 | 204,834 |
| map | retained | 100,000 | pop_last | 1 / entries | 1 | 536,324 | 450,562 | 536,324 | 450,562 |
| map | retained | 100,000 | populate | 100,000 / entry | 196 | 4,046,122,994 | 4,029,068,238 | 40,461.23 | 40,290.68 |
| map | retained | 100,000 | put_existing_single | 1 / entries | 1 | 670,082 | 584,320 | 670,082 | 584,320 |
| map | retained | 100,000 | put_new_single | 1 / entries | 1 | 671,463 | 585,701 | 671,463 | 585,701 |
| map | retained | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 834,186 | 749,456 | 26,068.31 | 23,420.50 |
| map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 794,222 | 709,740 | 24,819.44 | 22,179.38 |
| map | retained | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 576,063 | 491,333 | 18,001.97 | 15,354.16 |
| map | retained | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 536,253 | 451,523 | 16,757.91 | 14,110.09 |
| map | retained | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 833,640 | 748,910 | 26,051.25 | 23,403.44 |
| map | retained | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 792,869 | 708,139 | 24,777.16 | 22,129.34 |
| map | retained | 100,000 | remove_hit_single | 1 / entries | 1 | 544,786 | 459,024 | 544,786 | 459,024 |
| map | retained | 100,000 | remove_miss_single | 1 / entries | 1 | 355,794 | 270,032 | 355,794 | 270,032 |
| map | retained | 100,000 | replace_hit_single | 1 / entries | 1 | 707,634 | 621,872 | 707,634 | 621,872 |
| map | retained | 100,000 | replace_miss_single | 1 / entries | 1 | 355,460 | 269,698 | 355,460 | 269,698 |
| map | retained | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 5,884,443,046 | 5,876,038,370 | 58,844.43 | 58,760.38 |
| map | retained | 100,000 | retain_budget32 | 32 / entries | 1 | 2,026,234 | 1,940,472 | 63,319.81 | 60,639.75 |
| map | retained | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 491,905 | 407,423 | 15,372.03 | 12,731.97 |
| map | retained | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 664,860 | 580,378 | 20,776.88 | 18,136.81 |
| map | retained | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 491,419 | 406,937 | 15,356.84 | 12,716.78 |
| map | retained | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 491,409 | 406,927 | 15,356.53 | 12,716.47 |
| map | retained | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 663,225 | 578,743 | 20,725.78 | 18,085.72 |
| map | retained | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 663,829 | 579,347 | 20,744.66 | 18,104.59 |
| map | retained | 100,000 | storage | 1 / calls | 1 | 92,726 | 8,363 | 92,726 | 8,363 |
| map | retained | 100,000 | swap_existing_single | 1 / entries | 1 | 671,190 | 585,428 | 671,190 | 585,428 |
| map | retained | 100,000 | swap_new_single | 1 / entries | 1 | 672,191 | 586,429 | 672,191 | 586,429 |
| map | retained | 100,000 | take_entry_hit_single | 1 / entries | 1 | 625,459 | 539,697 | 625,459 | 539,697 |
| map | retained | 100,000 | take_entry_miss_single | 1 / entries | 1 | 356,267 | 270,505 | 356,267 | 270,505 |
| map | retained | 100,000 | take_hit_single | 1 / entries | 1 | 625,177 | 539,415 | 625,177 | 539,415 |
| map | retained | 100,000 | take_miss_single | 1 / entries | 1 | 355,778 | 270,016 | 355,778 | 270,016 |
| map | retained | 100,000 | try_extend_new32 | 32 / entries | 1 | 2,081,622 | 1,995,860 | 65,050.69 | 62,370.62 |
| map | retained | 100,000 | try_fold_full | 100,000 / entries | 1 | 196,013,252 | 195,928,770 | 1,960.13 | 1,959.29 |
| map | retained | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 402,777 | 318,295 | 12,586.78 | 9,946.72 |
| map | retained | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 535,006 | 450,524 | 16,718.94 | 14,078.88 |
| map | retained | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 788,392 | 703,910 | 24,637.25 | 21,997.19 |
| map | retained | 100,000 | upsert_existing_single | 1 / entries | 1 | 707,685 | 621,923 | 707,685 | 621,923 |
| map | retained | 100,000 | upsert_new_single | 1 / entries | 1 | 691,687 | 605,925 | 691,687 | 605,925 |
| map | retained | 100,000 | values_full | 100,000 / entries | 1 | 97,712,470 | 97,627,988 | 977.12 | 976.28 |
| map | retained | 100,000 | values_prefix32 | 32 / entries | 1 | 370,539 | 286,057 | 11,579.34 | 8,939.28 |
| map | retained | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 788,225 | 703,743 | 24,632.03 | 21,991.97 |
| map | stable | 100 | all_false_first | 1 / entries | 1 | 201,688 | 117,128 | 201,688 | 117,128 |
| map | stable | 100 | all_true_full | 100 / entries | 1 | 278,990 | 194,430 | 2,789.90 | 1,944.30 |
| map | stable | 100 | any_first | 1 / entries | 1 | 201,717 | 117,157 | 201,717 | 117,157 |
| map | stable | 100 | any_miss_full | 100 / entries | 1 | 279,911 | 195,351 | 2,799.11 | 1,953.51 |
| map | stable | 100 | clear_all_bounded1024 | 100 / entries | 1 | 1,450,506 | 1,364,405 | 14,505.06 | 13,644.05 |
| map | stable | 100 | clear_budget32 | 32 / entries | 1 | 829,806 | 743,705 | 25,931.44 | 23,240.78 |
| map | stable | 100 | collect_seek75_page32 | 25 / entries | 1 | 228,176 | 143,631 | 9,127.04 | 5,745.24 |
| map | stable | 100 | contains_key_hit | 1 / entries | 1 | 107,204 | 22,644 | 107,204 | 22,644 |
| map | stable | 100 | contains_key_miss | 1 / entries | 1 | 107,100 | 22,540 | 107,100 | 22,540 |
| map | stable | 100 | copied | 100 / entries | 1 | 2,761,656 | 2,673,656 | 27,616.56 | 26,736.56 |
| map | stable | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 2,708,264 | 2,622,163 | 27,082.64 | 26,221.63 |
| map | stable | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 212,635 | 128,075 | 8,505.40 | 5,123 |
| map | stable | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 222,163 | 137,603 | 8,886.52 | 5,504.12 |
| map | stable | 100 | edit_hit_single | 1 / entries | 1 | 381,294 | 295,193 | 381,294 | 295,193 |
| map | stable | 100 | edit_miss_single | 1 / entries | 1 | 124,615 | 38,514 | 124,615 | 38,514 |
| map | stable | 100 | extend_existing32 | 32 / entries | 1 | 838,553 | 752,452 | 26,204.78 | 23,514.12 |
| map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 872,945 | 786,844 | 27,279.53 | 24,588.88 |
| map | stable | 100 | extend_new32 | 32 / entries | 1 | 1,101,014 | 1,014,913 | 34,406.69 | 31,716.03 |
| map | stable | 100 | filter_map_half | 100 / entries | 1 | 1,558,203 | 1,470,203 | 15,582.03 | 14,702.03 |
| map | stable | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 1,503,642 | 1,417,541 | 15,036.42 | 14,175.41 |
| map | stable | 100 | find_first | 1 / entries | 1 | 201,707 | 117,147 | 201,707 | 117,147 |
| map | stable | 100 | find_last | 100 / entries | 1 | 279,647 | 195,087 | 2,796.47 | 1,950.87 |
| map | stable | 100 | find_middle | 51 / entries | 1 | 238,168 | 153,608 | 4,669.96 | 3,011.92 |
| map | stable | 100 | find_miss_full | 100 / entries | 1 | 279,794 | 195,234 | 2,797.94 | 1,952.34 |
| map | stable | 100 | first | 1 / calls | 1 | 202,188 | 117,628 | 202,188 | 117,628 |
| map | stable | 100 | fold | 100 / entries | 1 | 287,818 | 203,258 | 2,878.18 | 2,032.58 |
| map | stable | 100 | for_each | 100 / entries | 1 | 279,978 | 195,418 | 2,799.78 | 1,954.18 |
| map | stable | 100 | from_iter | 100 / entries | 1 | 2,564,363 | 2,476,363 | 25,643.63 | 24,763.63 |
| map | stable | 100 | get_hit_batch32 | 32 / entries | 1 | 446,053 | 361,594 | 13,939.16 | 11,299.81 |
| map | stable | 100 | get_hit_single | 1 / entries | 1 | 187,766 | 103,206 | 187,766 | 103,206 |
| map | stable | 100 | get_key_value_hit | 1 / entries | 1 | 187,621 | 103,061 | 187,621 | 103,061 |
| map | stable | 100 | get_key_value_miss | 1 / entries | 1 | 107,028 | 22,468 | 107,028 | 22,468 |
| map | stable | 100 | get_miss_single | 1 / entries | 1 | 107,165 | 22,605 | 107,165 | 22,605 |
| map | stable | 100 | insert_existing_single | 1 / entries | 1 | 357,110 | 271,009 | 357,110 | 271,009 |
| map | stable | 100 | insert_new_single | 1 / entries | 1 | 358,916 | 272,815 | 358,916 | 272,815 |
| map | stable | 100 | is_empty | 1 / calls | 1 | 94,406 | 9,845 | 94,406 | 9,845 |
| map | stable | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 222,330 | 137,770 | 8,893.20 | 5,510.80 |
| map | stable | 100 | iter_full | 100 / entries | 1 | 281,736 | 197,176 | 2,817.36 | 1,971.76 |
| map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 222,402 | 137,842 | 6,950.06 | 4,307.56 |
| map | stable | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 228,125 | 143,580 | 7,128.91 | 4,486.88 |
| map | stable | 100 | iter_rev_full | 100 / entries | 1 | 290,903 | 206,343 | 2,909.03 | 2,063.43 |
| map | stable | 100 | iter_rev_prefix32 | 32 / entries | 1 | 231,847 | 147,287 | 7,245.22 | 4,602.72 |
| map | stable | 100 | keys_full | 100 / entries | 1 | 249,438 | 164,878 | 2,494.38 | 1,648.78 |
| map | stable | 100 | keys_prefix32 | 32 / entries | 1 | 210,696 | 126,136 | 6,584.25 | 3,941.75 |
| map | stable | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 218,545 | 133,985 | 8,741.80 | 5,359.40 |
| map | stable | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 213,720 | 129,160 | 8,548.80 | 5,166.40 |
| map | stable | 100 | keys_rev_full | 100 / entries | 1 | 256,782 | 172,222 | 2,567.82 | 1,722.22 |
| map | stable | 100 | keys_rev_prefix32 | 32 / entries | 1 | 218,400 | 133,840 | 6,825 | 4,182.50 |
| map | stable | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 213,664 | 129,104 | 8,546.56 | 5,164.16 |
| map | stable | 100 | last | 1 / calls | 1 | 124,754 | 40,194 | 124,754 | 40,194 |
| map | stable | 100 | len | 1 / calls | 1 | 94,404 | 9,843 | 94,404 | 9,843 |
| map | stable | 100 | new | 1 / calls | 1 | 399,763 | 312,164 | 399,763 | 312,164 |
| map | stable | 100 | pop_first | 1 / entries | 1 | 387,222 | 301,121 | 387,222 | 301,121 |
| map | stable | 100 | pop_last | 1 / entries | 1 | 380,116 | 294,015 | 380,116 | 294,015 |
| map | stable | 100 | populate | 100 / entry | 1 | 2,571,187 | 2,485,295 | 25,711.87 | 24,852.95 |
| map | stable | 100 | put_existing_single | 1 / entries | 1 | 356,420 | 270,319 | 356,420 | 270,319 |
| map | stable | 100 | put_new_single | 1 / entries | 1 | 358,226 | 272,125 | 358,226 | 272,125 |
| map | stable | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 235,505 | 150,945 | 9,420.20 | 6,037.80 |
| map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 229,950 | 145,390 | 9,198 | 5,815.60 |
| map | stable | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 218,746 | 134,201 | 8,749.84 | 5,368.04 |
| map | stable | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 213,475 | 128,915 | 8,539 | 5,156.60 |
| map | stable | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 234,284 | 149,739 | 9,371.36 | 5,989.56 |
| map | stable | 100 | read_page_seek75_page32 | 25 / entries | 1 | 228,976 | 144,416 | 9,159.04 | 5,776.64 |
| map | stable | 100 | remove_hit_single | 1 / entries | 1 | 464,638 | 378,537 | 464,638 | 378,537 |
| map | stable | 100 | remove_miss_single | 1 / entries | 1 | 124,602 | 38,501 | 124,602 | 38,501 |
| map | stable | 100 | replace_hit_single | 1 / entries | 1 | 381,247 | 295,146 | 381,247 | 295,146 |
| map | stable | 100 | replace_miss_single | 1 / entries | 1 | 124,560 | 38,459 | 124,560 | 38,459 |
| map | stable | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,663,052 | 4,576,951 | 46,630.52 | 45,769.51 |
| map | stable | 100 | retain_budget32 | 32 / entries | 1 | 1,201,865 | 1,115,764 | 37,558.28 | 34,867.62 |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 216,016 | 131,456 | 6,750.50 | 4,108 |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 227,901 | 143,356 | 7,121.91 | 4,479.88 |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 215,530 | 130,970 | 6,735.31 | 4,092.81 |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 215,520 | 130,960 | 6,735 | 4,092.50 |
| map | stable | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 227,003 | 142,458 | 7,093.84 | 4,451.81 |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 226,870 | 142,325 | 7,089.69 | 4,447.66 |
| map | stable | 100 | storage | 1 / calls | 1 | 93,754 | 9,079 | 93,754 | 9,079 |
| map | stable | 100 | swap_existing_single | 1 / entries | 1 | 357,630 | 271,529 | 357,630 | 271,529 |
| map | stable | 100 | swap_new_single | 1 / entries | 1 | 358,953 | 272,852 | 358,953 | 272,852 |
| map | stable | 100 | take_entry_hit_single | 1 / entries | 1 | 465,357 | 379,256 | 465,357 | 379,256 |
| map | stable | 100 | take_entry_miss_single | 1 / entries | 1 | 124,576 | 38,475 | 124,576 | 38,475 |
| map | stable | 100 | take_hit_single | 1 / entries | 1 | 465,131 | 379,030 | 465,131 | 379,030 |
| map | stable | 100 | take_miss_single | 1 / entries | 1 | 124,585 | 38,484 | 124,585 | 38,484 |
| map | stable | 100 | try_extend_new32 | 32 / entries | 1 | 1,100,286 | 1,014,185 | 34,383.94 | 31,693.28 |
| map | stable | 100 | try_fold_full | 100 / entries | 1 | 379,884 | 295,324 | 3,798.84 | 2,953.24 |
| map | stable | 100 | try_fold_prefix32 | 32 / entries | 1 | 254,046 | 169,486 | 7,938.94 | 5,296.44 |
| map | stable | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 212,156 | 127,596 | 8,486.24 | 5,103.84 |
| map | stable | 100 | try_next_seek75_page32 | 25 / entries | 1 | 221,837 | 137,277 | 8,873.48 | 5,491.08 |
| map | stable | 100 | upsert_existing_single | 1 / entries | 1 | 381,298 | 295,197 | 381,298 | 295,197 |
| map | stable | 100 | upsert_new_single | 1 / entries | 1 | 381,743 | 295,642 | 381,743 | 295,642 |
| map | stable | 100 | values_full | 100 / entries | 1 | 280,802 | 196,242 | 2,808.02 | 1,962.42 |
| map | stable | 100 | values_prefix32 | 32 / entries | 1 | 221,808 | 137,248 | 6,931.50 | 4,289 |
| map | stable | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 221,690 | 137,130 | 8,867.60 | 5,485.20 |
| map | stable | 10,000 | all_false_first | 1 / entries | 1 | 204,543 | 119,959 | 204,543 | 119,959 |
| map | stable | 10,000 | all_true_full | 10,000 / entries | 1 | 10,126,685 | 10,042,101 | 1,012.67 | 1,004.21 |
| map | stable | 10,000 | any_first | 1 / entries | 1 | 204,572 | 119,988 | 204,572 | 119,988 |
| map | stable | 10,000 | any_miss_full | 10,000 / entries | 1 | 10,216,706 | 10,132,122 | 1,021.67 | 1,013.21 |
| map | stable | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 166,162,016 | 165,301,006 | 16,616.20 | 16,530.10 |
| map | stable | 10,000 | clear_budget32 | 32 / entries | 1 | 1,369,628 | 1,283,527 | 42,800.88 | 40,110.22 |
| map | stable | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 164,668 | 80,084 | 5,145.88 | 2,502.62 |
| map | stable | 10,000 | contains_key_hit | 1 / entries | 1 | 112,290 | 27,458 | 112,290 | 27,458 |
| map | stable | 10,000 | contains_key_miss | 1 / entries | 1 | 112,280 | 27,448 | 112,280 | 27,448 |
| map | stable | 10,000 | copied | 10,000 / entries | 1 | 302,294,008 | 302,205,992 | 30,229.40 | 30,220.60 |
| map | stable | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 322,099,116 | 321,238,106 | 32,209.91 | 32,123.81 |
| map | stable | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 145,653 | 61,069 | 4,551.66 | 1,908.41 |
| map | stable | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 158,466 | 73,882 | 4,952.06 | 2,308.81 |
| map | stable | 10,000 | edit_hit_single | 1 / entries | 1 | 546,013 | 459,912 | 546,013 | 459,912 |
| map | stable | 10,000 | edit_miss_single | 1 / entries | 1 | 132,007 | 45,906 | 132,007 | 45,906 |
| map | stable | 10,000 | extend_existing32 | 32 / entries | 1 | 2,953,226 | 2,867,125 | 92,288.31 | 89,597.66 |
| map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 1,549,694 | 1,463,593 | 48,427.94 | 45,737.28 |
| map | stable | 10,000 | extend_new32 | 32 / entries | 1 | 1,852,745 | 1,766,644 | 57,898.28 | 55,207.62 |
| map | stable | 10,000 | filter_map_half | 10,000 / entries | 1 | 150,100,373 | 150,012,357 | 15,010.04 | 15,001.24 |
| map | stable | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 163,510,184 | 162,649,174 | 16,351.02 | 16,264.92 |
| map | stable | 10,000 | find_first | 1 / entries | 1 | 204,562 | 119,978 | 204,562 | 119,978 |
| map | stable | 10,000 | find_last | 10,000 / entries | 1 | 10,206,542 | 10,121,958 | 1,020.65 | 1,012.20 |
| map | stable | 10,000 | find_middle | 5,001 / entries | 1 | 5,684,972 | 5,600,388 | 1,136.77 | 1,119.85 |
| map | stable | 10,000 | find_miss_full | 10,000 / entries | 1 | 10,206,689 | 10,122,105 | 1,020.67 | 1,012.21 |
| map | stable | 10,000 | first | 1 / calls | 1 | 205,043 | 120,459 | 205,043 | 120,459 |
| map | stable | 10,000 | fold | 10,000 / entries | 1 | 11,026,504 | 10,941,920 | 1,102.65 | 1,094.19 |
| map | stable | 10,000 | for_each | 10,000 / entries | 1 | 10,295,964 | 10,211,380 | 1,029.60 | 1,021.14 |
| map | stable | 10,000 | from_iter | 10,000 / entries | 1 | 299,696,880 | 299,608,838 | 29,969.69 | 29,960.88 |
| map | stable | 10,000 | get_hit_batch32 | 32 / entries | 1 | 1,395,478 | 1,311,019 | 43,608.69 | 40,969.34 |
| map | stable | 10,000 | get_hit_single | 1 / entries | 1 | 112,358 | 27,774 | 112,358 | 27,774 |
| map | stable | 10,000 | get_key_value_hit | 1 / entries | 1 | 112,702 | 27,870 | 112,702 | 27,870 |
| map | stable | 10,000 | get_key_value_miss | 1 / entries | 1 | 112,203 | 27,371 | 112,203 | 27,371 |
| map | stable | 10,000 | get_miss_single | 1 / entries | 1 | 111,851 | 27,267 | 111,851 | 27,267 |
| map | stable | 10,000 | insert_existing_single | 1 / entries | 1 | 523,308 | 437,207 | 523,308 | 437,207 |
| map | stable | 10,000 | insert_new_single | 1 / entries | 1 | 525,812 | 439,711 | 525,812 | 439,711 |
| map | stable | 10,000 | is_empty | 1 / calls | 1 | 94,540 | 9,854 | 94,540 | 9,854 |
| map | stable | 10,000 | iter_from_seek75_page32 | 32 / entries | 1 | 158,689 | 74,105 | 4,959.03 | 2,315.78 |
| map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 10,416,522 | 10,331,938 | 1,041.65 | 1,033.19 |
| map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 234,501 | 149,917 | 7,328.16 | 4,684.91 |
| map | stable | 10,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 181,442 | 96,858 | 5,670.06 | 3,026.81 |
| map | stable | 10,000 | iter_rev_full | 10,000 / entries | 1 | 10,815,423 | 10,730,839 | 1,081.54 | 1,073.08 |
| map | stable | 10,000 | iter_rev_prefix32 | 32 / entries | 1 | 179,145 | 94,561 | 5,598.28 | 2,955.03 |
| map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 7,369,028 | 7,284,444 | 736.90 | 728.44 |
| map | stable | 10,000 | keys_prefix32 | 32 / entries | 1 | 221,488 | 136,904 | 6,921.50 | 4,278.25 |
| map | stable | 10,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 174,779 | 89,833 | 5,461.84 | 2,807.28 |
| map | stable | 10,000 | keys_range_seek75_page32 | 32 / entries | 1 | 146,812 | 61,980 | 4,587.88 | 1,936.88 |
| map | stable | 10,000 | keys_rev_full | 10,000 / entries | 1 | 7,665,959 | 7,581,375 | 766.60 | 758.14 |
| map | stable | 10,000 | keys_rev_prefix32 | 32 / entries | 1 | 166,712 | 82,128 | 5,209.75 | 2,566.50 |
| map | stable | 10,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 146,999 | 62,415 | 4,593.72 | 1,950.47 |
| map | stable | 10,000 | last | 1 / calls | 1 | 133,321 | 48,737 | 133,321 | 48,737 |
| map | stable | 10,000 | len | 1 / calls | 1 | 94,538 | 9,852 | 94,538 | 9,852 |
| map | stable | 10,000 | new | 1 / calls | 1 | 399,810 | 312,193 | 399,810 | 312,193 |
| map | stable | 10,000 | pop_first | 1 / entries | 1 | 388,013 | 301,912 | 388,013 | 301,912 |
| map | stable | 10,000 | pop_last | 1 / entries | 1 | 386,205 | 300,104 | 386,205 | 300,104 |
| map | stable | 10,000 | populate | 10,000 / entry | 20 | 301,356,147 | 299,609,645 | 30,135.61 | 29,960.96 |
| map | stable | 10,000 | put_existing_single | 1 / entries | 1 | 522,618 | 436,517 | 522,618 | 436,517 |
| map | stable | 10,000 | put_new_single | 1 / entries | 1 | 525,122 | 439,021 | 525,122 | 439,021 |
| map | stable | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 356,287 | 271,341 | 11,133.97 | 8,479.41 |
| map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 327,653 | 243,069 | 10,239.16 | 7,595.91 |
| map | stable | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 175,146 | 90,200 | 5,473.31 | 2,818.75 |
| map | stable | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 146,435 | 61,603 | 4,576.09 | 1,925.09 |
| map | stable | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 355,103 | 270,157 | 11,096.97 | 8,442.41 |
| map | stable | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 326,347 | 241,515 | 10,198.34 | 7,547.34 |
| map | stable | 10,000 | remove_hit_single | 1 / entries | 1 | 382,724 | 296,623 | 382,724 | 296,623 |
| map | stable | 10,000 | remove_miss_single | 1 / entries | 1 | 132,286 | 46,185 | 132,286 | 46,185 |
| map | stable | 10,000 | replace_hit_single | 1 / entries | 1 | 545,966 | 459,865 | 545,966 | 459,865 |
| map | stable | 10,000 | replace_miss_single | 1 / entries | 1 | 131,952 | 45,851 | 131,952 | 45,851 |
| map | stable | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 552,243,512 | 551,382,502 | 55,224.35 | 55,138.25 |
| map | stable | 10,000 | retain_budget32 | 32 / entries | 1 | 2,278,912 | 2,192,811 | 71,216 | 68,525.34 |
| map | stable | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 168,223 | 83,639 | 5,256.97 | 2,613.72 |
| map | stable | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 180,964 | 96,380 | 5,655.12 | 3,011.88 |
| map | stable | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 167,737 | 83,153 | 5,241.78 | 2,598.53 |
| map | stable | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 167,727 | 83,143 | 5,241.47 | 2,598.22 |
| map | stable | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 180,320 | 95,736 | 5,635 | 2,991.75 |
| map | stable | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 179,933 | 95,349 | 5,622.91 | 2,979.66 |
| map | stable | 10,000 | storage | 1 / calls | 1 | 93,765 | 9,079 | 93,765 | 9,079 |
| map | stable | 10,000 | swap_existing_single | 1 / entries | 1 | 523,829 | 437,728 | 523,829 | 437,728 |
| map | stable | 10,000 | swap_new_single | 1 / entries | 1 | 525,850 | 439,749 | 525,850 | 439,749 |
| map | stable | 10,000 | take_entry_hit_single | 1 / entries | 1 | 383,445 | 297,344 | 383,445 | 297,344 |
| map | stable | 10,000 | take_entry_miss_single | 1 / entries | 1 | 132,276 | 46,175 | 132,276 | 46,175 |
| map | stable | 10,000 | take_hit_single | 1 / entries | 1 | 383,218 | 297,117 | 383,218 | 297,117 |
| map | stable | 10,000 | take_miss_single | 1 / entries | 1 | 132,270 | 46,169 | 132,270 | 46,169 |
| map | stable | 10,000 | try_extend_new32 | 32 / entries | 1 | 1,859,203 | 1,773,102 | 58,100.09 | 55,409.44 |
| map | stable | 10,000 | try_fold_full | 10,000 / entries | 1 | 20,196,870 | 20,112,286 | 2,019.69 | 2,011.23 |
| map | stable | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 266,145 | 181,561 | 8,317.03 | 5,673.78 |
| map | stable | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 145,145 | 60,561 | 4,535.78 | 1,892.53 |
| map | stable | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 157,913 | 73,329 | 4,934.78 | 2,291.53 |
| map | stable | 10,000 | upsert_existing_single | 1 / entries | 1 | 546,017 | 459,916 | 546,017 | 459,916 |
| map | stable | 10,000 | upsert_new_single | 1 / entries | 1 | 716,050 | 629,949 | 716,050 | 629,949 |
| map | stable | 10,000 | values_full | 10,000 / entries | 1 | 10,366,088 | 10,281,504 | 1,036.61 | 1,028.15 |
| map | stable | 10,000 | values_prefix32 | 32 / entries | 1 | 233,907 | 149,323 | 7,309.59 | 4,666.34 |
| map | stable | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 157,976 | 73,392 | 4,936.75 | 2,293.50 |
| map | stable | 100,000 | all_false_first | 1 / entries | 1 | 203,373 | 118,789 | 203,373 | 118,789 |
| map | stable | 100,000 | all_true_full | 100,000 / entries | 1 | 98,518,305 | 98,433,721 | 985.18 | 984.34 |
| map | stable | 100,000 | any_first | 1 / entries | 1 | 203,402 | 118,818 | 203,402 | 118,818 |
| map | stable | 100,000 | any_miss_full | 100,000 / entries | 1 | 99,418,326 | 99,333,742 | 994.18 | 993.34 |
| map | stable | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 2,902,160,876 | 2,893,722,978 | 29,021.61 | 28,937.23 |
| map | stable | 100,000 | clear_budget32 | 32 / entries | 1 | 2,153,310 | 2,067,209 | 67,290.94 | 64,600.28 |
| map | stable | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 169,701 | 85,117 | 5,303.16 | 2,659.91 |
| map | stable | 100,000 | contains_key_hit | 1 / entries | 1 | 112,550 | 27,718 | 112,550 | 27,718 |
| map | stable | 100,000 | contains_key_miss | 1 / entries | 1 | 112,426 | 27,594 | 112,426 | 27,594 |
| map | stable | 100,000 | copied | 100,000 / entries | 1 | 3,153,240,836 | 3,153,152,820 | 31,532.41 | 31,531.53 |
| map | stable | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 3,298,053,673 | 3,289,615,775 | 32,980.54 | 32,896.16 |
| map | stable | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 150,196 | 65,612 | 4,693.62 | 2,050.38 |
| map | stable | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 163,133 | 78,549 | 5,097.91 | 2,454.66 |
| map | stable | 100,000 | edit_hit_single | 1 / entries | 1 | 561,093 | 474,992 | 561,093 | 474,992 |
| map | stable | 100,000 | edit_miss_single | 1 / entries | 1 | 129,010 | 42,909 | 129,010 | 42,909 |
| map | stable | 100,000 | extend_existing32 | 32 / entries | 1 | 7,759,517 | 7,673,416 | 242,484.91 | 239,794.25 |
| map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 1,712,310 | 1,626,209 | 53,509.69 | 50,819.03 |
| map | stable | 100,000 | extend_new32 | 32 / entries | 1 | 2,480,373 | 2,394,272 | 77,511.66 | 74,821 |
| map | stable | 100,000 | filter_map_half | 100,000 / entries | 1 | 1,614,433,301 | 1,614,345,285 | 16,144.33 | 16,143.45 |
| map | stable | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 1,707,606,704 | 1,699,168,806 | 17,076.07 | 16,991.69 |
| map | stable | 100,000 | find_first | 1 / entries | 1 | 203,392 | 118,808 | 203,392 | 118,808 |
| map | stable | 100,000 | find_last | 100,000 / entries | 1 | 99,318,162 | 99,233,578 | 993.18 | 992.34 |
| map | stable | 100,000 | find_middle | 50,001 / entries | 1 | 54,164,855 | 54,080,271 | 1,083.28 | 1,081.58 |
| map | stable | 100,000 | find_miss_full | 100,000 / entries | 1 | 99,318,309 | 99,233,725 | 993.18 | 992.34 |
| map | stable | 100,000 | first | 1 / calls | 1 | 203,873 | 119,289 | 203,873 | 119,289 |
| map | stable | 100,000 | fold | 100,000 / entries | 1 | 107,518,124 | 107,433,540 | 1,075.18 | 1,074.34 |
| map | stable | 100,000 | for_each | 100,000 / entries | 1 | 100,217,584 | 100,133,000 | 1,002.18 | 1,001.33 |
| map | stable | 100,000 | from_iter | 100,000 / entries | 1 | 3,113,039,399 | 3,112,951,357 | 31,130.39 | 31,129.51 |
| map | stable | 100,000 | get_hit_batch32 | 32 / entries | 1 | 1,401,076 | 1,316,617 | 43,783.62 | 41,144.28 |
| map | stable | 100,000 | get_hit_single | 1 / entries | 1 | 112,618 | 28,034 | 112,618 | 28,034 |
| map | stable | 100,000 | get_key_value_hit | 1 / entries | 1 | 112,962 | 28,130 | 112,962 | 28,130 |
| map | stable | 100,000 | get_key_value_miss | 1 / entries | 1 | 112,349 | 27,517 | 112,349 | 27,517 |
| map | stable | 100,000 | get_miss_single | 1 / entries | 1 | 111,997 | 27,413 | 111,997 | 27,413 |
| map | stable | 100,000 | insert_existing_single | 1 / entries | 1 | 524,066 | 437,965 | 524,066 | 437,965 |
| map | stable | 100,000 | insert_new_single | 1 / entries | 1 | 525,447 | 439,346 | 525,447 | 439,346 |
| map | stable | 100,000 | is_empty | 1 / calls | 1 | 94,540 | 9,854 | 94,540 | 9,854 |
| map | stable | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 163,356 | 78,772 | 5,104.88 | 2,461.62 |
| map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 101,418,142 | 101,333,558 | 1,014.18 | 1,013.34 |
| map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 224,856 | 140,272 | 7,026.75 | 4,383.50 |
| map | stable | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 196,437 | 111,853 | 6,138.66 | 3,495.41 |
| map | stable | 100,000 | iter_rev_full | 100,000 / entries | 1 | 105,272,715 | 105,188,131 | 1,052.73 | 1,051.88 |
| map | stable | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 200,444 | 115,860 | 6,263.88 | 3,620.62 |
| map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 71,018,216 | 70,933,632 | 710.18 | 709.34 |
| map | stable | 100,000 | keys_prefix32 | 32 / entries | 1 | 213,494 | 128,910 | 6,671.69 | 4,028.44 |
| map | stable | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 191,434 | 106,602 | 5,982.31 | 3,331.31 |
| map | stable | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 151,316 | 66,484 | 4,728.62 | 2,077.62 |
| map | stable | 100,000 | keys_rev_full | 100,000 / entries | 1 | 73,785,747 | 73,701,163 | 737.86 | 737.01 |
| map | stable | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 187,207 | 102,623 | 5,850.22 | 3,206.97 |
| map | stable | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 151,542 | 66,958 | 4,735.69 | 2,092.44 |
| map | stable | 100,000 | last | 1 / calls | 1 | 136,623 | 51,921 | 136,623 | 51,921 |
| map | stable | 100,000 | len | 1 / calls | 1 | 94,538 | 9,852 | 94,538 | 9,852 |
| map | stable | 100,000 | new | 1 / calls | 1 | 399,810 | 312,193 | 399,810 | 312,193 |
| map | stable | 100,000 | pop_first | 1 / entries | 1 | 384,101 | 298,000 | 384,101 | 298,000 |
| map | stable | 100,000 | pop_last | 1 / entries | 1 | 389,829 | 303,728 | 389,829 | 303,728 |
| map | stable | 100,000 | populate | 100,000 / entry | 196 | 4,729,445,554 | 4,712,320,961 | 47,294.46 | 47,123.21 |
| map | stable | 100,000 | put_existing_single | 1 / entries | 1 | 523,376 | 437,275 | 523,376 | 437,275 |
| map | stable | 100,000 | put_new_single | 1 / entries | 1 | 524,757 | 438,656 | 524,757 | 438,656 |
| map | stable | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 452,942 | 368,110 | 14,154.44 | 11,503.44 |
| map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 412,196 | 327,612 | 12,881.12 | 10,237.88 |
| map | stable | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 191,523 | 106,691 | 5,985.09 | 3,334.09 |
| map | stable | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 150,939 | 66,107 | 4,716.84 | 2,065.84 |
| map | stable | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 452,396 | 367,564 | 14,137.38 | 11,486.38 |
| map | stable | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 410,851 | 326,019 | 12,839.09 | 10,188.09 |
| map | stable | 100,000 | remove_hit_single | 1 / entries | 1 | 398,188 | 312,087 | 398,188 | 312,087 |
| map | stable | 100,000 | remove_miss_single | 1 / entries | 1 | 129,289 | 43,188 | 129,289 | 43,188 |
| map | stable | 100,000 | replace_hit_single | 1 / entries | 1 | 561,046 | 474,945 | 561,046 | 474,945 |
| map | stable | 100,000 | replace_miss_single | 1 / entries | 1 | 128,955 | 42,854 | 128,955 | 42,854 |
| map | stable | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 6,434,878,546 | 6,426,440,648 | 64,348.79 | 64,264.41 |
| map | stable | 100,000 | retain_budget32 | 32 / entries | 1 | 2,333,019 | 2,246,918 | 72,906.84 | 70,216.19 |
| map | stable | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 184,175 | 99,591 | 5,755.47 | 3,112.22 |
| map | stable | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 196,954 | 112,370 | 6,154.81 | 3,511.56 |
| map | stable | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 183,689 | 99,105 | 5,740.28 | 3,097.03 |
| map | stable | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 183,679 | 99,095 | 5,739.97 | 3,096.72 |
| map | stable | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 195,315 | 110,731 | 6,103.59 | 3,460.34 |
| map | stable | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 195,923 | 111,339 | 6,122.59 | 3,479.34 |
| map | stable | 100,000 | storage | 1 / calls | 1 | 93,765 | 9,079 | 93,765 | 9,079 |
| map | stable | 100,000 | swap_existing_single | 1 / entries | 1 | 524,587 | 438,486 | 524,587 | 438,486 |
| map | stable | 100,000 | swap_new_single | 1 / entries | 1 | 525,485 | 439,384 | 525,485 | 439,384 |
| map | stable | 100,000 | take_entry_hit_single | 1 / entries | 1 | 398,968 | 312,867 | 398,968 | 312,867 |
| map | stable | 100,000 | take_entry_miss_single | 1 / entries | 1 | 129,766 | 43,665 | 129,766 | 43,665 |
| map | stable | 100,000 | take_hit_single | 1 / entries | 1 | 398,682 | 312,581 | 398,682 | 312,581 |
| map | stable | 100,000 | take_miss_single | 1 / entries | 1 | 129,273 | 43,172 | 129,273 | 43,172 |
| map | stable | 100,000 | try_extend_new32 | 32 / entries | 1 | 2,486,854 | 2,400,753 | 77,714.19 | 75,023.53 |
| map | stable | 100,000 | try_fold_full | 100,000 / entries | 1 | 199,218,490 | 199,133,906 | 1,992.18 | 1,991.34 |
| map | stable | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 256,500 | 171,916 | 8,015.62 | 5,372.38 |
| map | stable | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 149,688 | 65,104 | 4,677.75 | 2,034.50 |
| map | stable | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 162,810 | 78,226 | 5,087.81 | 2,444.56 |
| map | stable | 100,000 | upsert_existing_single | 1 / entries | 1 | 561,097 | 474,996 | 561,097 | 474,996 |
| map | stable | 100,000 | upsert_new_single | 1 / entries | 1 | 712,688 | 626,587 | 712,688 | 626,587 |
| map | stable | 100,000 | values_full | 100,000 / entries | 1 | 100,917,708 | 100,833,124 | 1,009.18 | 1,008.33 |
| map | stable | 100,000 | values_prefix32 | 32 / entries | 1 | 224,262 | 139,678 | 7,008.19 | 4,364.94 |
| map | stable | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 162,643 | 78,059 | 5,082.59 | 2,439.34 |
| node-store | retained | 100 | contains-batch | 32 / call | 1 | 213,399 | 128,821 | 6,668.72 | 4,025.66 |
| node-store | retained | 100 | contains-missing | 1 / call | 1 | 97,710 | 13,239 | 97,710 | 13,239 |
| node-store | retained | 100 | contains-single | 1 / call | 1 | 97,530 | 13,183 | 97,530 | 13,183 |
| node-store | retained | 100 | edit-batch | 32 / call | 1 | 654,052 | 568,251 | 20,439.12 | 17,757.84 |
| node-store | retained | 100 | edit-single | 1 / call | 1 | 190,497 | 104,797 | 190,497 | 104,797 |
| node-store | retained | 100 | get-batch | 32 / call | 1 | 228,716 | 144,138 | 7,147.38 | 4,504.31 |
| node-store | retained | 100 | get-missing | 1 / call | 1 | 97,815 | 13,344 | 97,815 | 13,344 |
| node-store | retained | 100 | get-single | 1 / call | 1 | 98,038 | 13,691 | 98,038 | 13,691 |
| node-store | retained | 100 | ids-full | 100 / entry | 1 | 237,602 | 153,255 | 2,376.02 | 1,532.55 |
| node-store | retained | 100 | ids-try-next | 100 / entry | 1 | 236,205 | 151,858 | 2,362.05 | 1,518.58 |
| node-store | retained | 100 | insert-batch | 32 / call | 1 | 923,159 | 836,862 | 28,848.72 | 26,151.94 |
| node-store | retained | 100 | insert-single | 1 / call | 1 | 196,948 | 110,885 | 196,948 | 110,885 |
| node-store | retained | 100 | is-empty | 1 / call | 1 | 92,911 | 8,803 | 92,911 | 8,803 |
| node-store | retained | 100 | iter-from-after-last | 1 / call | 1 | 109,852 | 25,505 | 109,852 | 25,505 |
| node-store | retained | 100 | iter-from-middle | 32 / entry | 1 | 142,184 | 57,837 | 4,443.25 | 1,807.41 |
| node-store | retained | 100 | iter-full | 100 / entry | 1 | 186,087 | 101,740 | 1,860.87 | 1,017.40 |
| node-store | retained | 100 | iter-ids-full | 100 / entry | 1 | 237,663 | 153,316 | 2,376.63 | 1,533.16 |
| node-store | retained | 100 | iter-try-next | 100 / entry | 1 | 184,734 | 100,387 | 1,847.34 | 1,003.87 |
| node-store | retained | 100 | iter-try-next-id | 100 / entry | 1 | 236,179 | 151,832 | 2,361.79 | 1,518.32 |
| node-store | retained | 100 | len | 1 / call | 1 | 92,920 | 8,812 | 92,920 | 8,812 |
| node-store | retained | 100 | populate | 100 / entry | 1 | 2,595,614 | 2,509,765 | 25,956.14 | 25,097.65 |
| node-store | retained | 100 | remove-batch | 32 / call | 1 | 2,519,816 | 2,434,015 | 78,744.25 | 76,062.97 |
| node-store | retained | 100 | remove-missing | 1 / call | 1 | 125,556 | 39,711 | 125,556 | 39,711 |
| node-store | retained | 100 | remove-single | 1 / call | 1 | 325,465 | 239,765 | 325,465 | 239,765 |
| node-store | retained | 100 | scan-after-last | 1 / call | 1 | 108,943 | 24,596 | 108,943 | 24,596 |
| node-store | retained | 100 | scan-after-removed | 1 / call | 1 | 241,940 | 157,454 | 241,940 | 157,454 |
| node-store | retained | 100 | scan-middle | 1 / call | 1 | 232,596 | 147,984 | 232,596 | 147,984 |
| node-store | retained | 100 | scan-pages-256 | 100 / entry | 1 | 215,652 | 131,305 | 2,156.52 | 1,313.05 |
| node-store | retained | 100 | scan-pages-32 | 100 / entry | 1 | 257,342 | 172,995 | 2,573.42 | 1,729.95 |
| node-store | retained | 100 | scan-prefix | 1 / call | 1 | 230,485 | 145,873 | 230,485 | 145,873 |
| node-store | retained | 100 | scan-zero | 1 / call | 1 | 89,625 | 5,517 | 89,625 | 5,517 |
| node-store | retained | 10,000 | contains-batch | 32 / call | 1 | 1,610,633 | 1,525,918 | 50,332.28 | 47,684.94 |
| node-store | retained | 10,000 | contains-missing | 1 / call | 1 | 339,422 | 254,707 | 339,422 | 254,707 |
| node-store | retained | 10,000 | contains-single | 1 / call | 1 | 259,267 | 174,562 | 259,267 | 174,562 |
| node-store | retained | 10,000 | edit-batch | 32 / call | 1 | 3,488,913 | 3,402,845 | 109,028.53 | 106,338.91 |
| node-store | retained | 10,000 | edit-single | 1 / call | 1 | 594,333 | 508,265 | 594,333 | 508,265 |
| node-store | retained | 10,000 | get-batch | 32 / call | 1 | 1,625,950 | 1,541,235 | 50,810.94 | 48,163.59 |
| node-store | retained | 10,000 | get-missing | 1 / call | 1 | 339,518 | 254,803 | 339,518 | 254,803 |
| node-store | retained | 10,000 | get-single | 1 / call | 1 | 339,757 | 255,052 | 339,757 | 255,052 |
| node-store | retained | 10,000 | ids-full | 10,000 / entry | 1 | 15,196,792 | 15,112,087 | 1,519.68 | 1,511.21 |
| node-store | retained | 10,000 | ids-try-next | 10,000 / entry | 1 | 15,096,510 | 15,011,805 | 1,509.65 | 1,501.18 |
| node-store | retained | 10,000 | insert-batch | 32 / call | 1 | 1,580,556 | 1,494,487 | 49,392.38 | 46,702.72 |
| node-store | retained | 10,000 | insert-single | 1 / call | 1 | 864,554 | 778,113 | 864,554 | 778,113 |
| node-store | retained | 10,000 | is-empty | 1 / call | 1 | 93,387 | 9,035 | 93,387 | 9,035 |
| node-store | retained | 10,000 | iter-from-after-last | 1 / call | 1 | 357,444 | 272,739 | 357,444 | 272,739 |
| node-store | retained | 10,000 | iter-from-middle | 32 / entry | 1 | 379,173 | 294,468 | 11,849.16 | 9,202.12 |
| node-store | retained | 10,000 | iter-full | 10,000 / entry | 1 | 9,949,394 | 9,864,689 | 994.94 | 986.47 |
| node-store | retained | 10,000 | iter-ids-full | 10,000 / entry | 1 | 15,196,853 | 15,112,148 | 1,519.69 | 1,511.21 |
| node-store | retained | 10,000 | iter-try-next | 10,000 / entry | 1 | 9,849,150 | 9,764,445 | 984.91 | 976.44 |
| node-store | retained | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 15,096,484 | 15,011,779 | 1,509.65 | 1,501.18 |
| node-store | retained | 10,000 | len | 1 / call | 1 | 93,396 | 9,044 | 93,396 | 9,044 |
| node-store | retained | 10,000 | populate | 10,000 / entry | 20 | 266,714,740 | 264,997,115 | 26,671.47 | 26,499.71 |
| node-store | retained | 10,000 | remove-batch | 32 / call | 1 | 8,246,039 | 8,159,971 | 257,688.72 | 254,999.09 |
| node-store | retained | 10,000 | remove-missing | 1 / call | 1 | 367,653 | 281,585 | 367,653 | 281,585 |
| node-store | retained | 10,000 | remove-single | 1 / call | 1 | 1,090,407 | 1,004,339 | 1,090,407 | 1,004,339 |
| node-store | retained | 10,000 | scan-after-last | 1 / call | 1 | 356,481 | 271,776 | 356,481 | 271,776 |
| node-store | retained | 10,000 | scan-after-removed | 1 / call | 1 | 578,402 | 493,801 | 578,402 | 493,801 |
| node-store | retained | 10,000 | scan-middle | 1 / call | 1 | 490,799 | 406,313 | 490,799 | 406,313 |
| node-store | retained | 10,000 | scan-pages-256 | 10,000 / entry | 1 | 13,523,509 | 13,438,804 | 1,352.35 | 1,343.88 |
| node-store | retained | 10,000 | scan-pages-32 | 10,000 / entry | 1 | 17,712,066 | 17,627,361 | 1,771.21 | 1,762.74 |
| node-store | retained | 10,000 | scan-prefix | 1 / call | 1 | 307,064 | 222,578 | 307,064 | 222,578 |
| node-store | retained | 10,000 | scan-zero | 1 / call | 1 | 90,101 | 5,749 | 90,101 | 5,749 |
| node-store | retained | 100,000 | contains-batch | 32 / call | 1 | 4,416,936 | 4,332,221 | 138,029.25 | 135,381.91 |
| node-store | retained | 100,000 | contains-missing | 1 / call | 1 | 259,576 | 174,842 | 259,576 | 174,842 |
| node-store | retained | 100,000 | contains-single | 1 / call | 1 | 339,567 | 254,852 | 339,567 | 254,852 |
| node-store | retained | 100,000 | edit-batch | 32 / call | 1 | 11,573,833 | 11,487,761 | 361,682.28 | 358,992.53 |
| node-store | retained | 100,000 | edit-single | 1 / call | 1 | 674,979 | 588,921 | 674,979 | 588,921 |
| node-store | retained | 100,000 | get-batch | 32 / call | 1 | 6,432,253 | 6,347,538 | 201,007.91 | 198,360.56 |
| node-store | retained | 100,000 | get-missing | 1 / call | 1 | 259,681 | 174,947 | 259,681 | 174,947 |
| node-store | retained | 100,000 | get-single | 1 / call | 1 | 420,066 | 335,351 | 420,066 | 335,351 |
| node-store | retained | 100,000 | ids-full | 100,000 / entry | 1 | 149,771,368 | 149,686,653 | 1,497.71 | 1,496.87 |
| node-store | retained | 100,000 | ids-try-next | 100,000 / entry | 1 | 148,771,198 | 148,686,483 | 1,487.71 | 1,486.86 |
| node-store | retained | 100,000 | insert-batch | 32 / call | 1 | 1,581,540 | 1,495,471 | 49,423.12 | 46,733.47 |
| node-store | retained | 100,000 | insert-single | 1 / call | 1 | 854,992 | 768,571 | 854,992 | 768,571 |
| node-store | retained | 100,000 | is-empty | 1 / call | 1 | 93,407 | 9,045 | 93,407 | 9,045 |
| node-store | retained | 100,000 | iter-from-after-last | 1 / call | 1 | 277,508 | 192,793 | 277,508 | 192,793 |
| node-store | retained | 100,000 | iter-from-middle | 32 / entry | 1 | 459,163 | 374,448 | 14,348.84 | 11,701.50 |
| node-store | retained | 100,000 | iter-full | 100,000 / entry | 1 | 97,290,845 | 97,206,130 | 972.91 | 972.06 |
| node-store | retained | 100,000 | iter-ids-full | 100,000 / entry | 1 | 149,771,429 | 149,686,714 | 1,497.71 | 1,496.87 |
| node-store | retained | 100,000 | iter-try-next | 100,000 / entry | 1 | 96,291,153 | 96,206,438 | 962.91 | 962.06 |
| node-store | retained | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 148,771,172 | 148,686,457 | 1,487.71 | 1,486.86 |
| node-store | retained | 100,000 | len | 1 / call | 1 | 93,416 | 9,054 | 93,416 | 9,054 |
| node-store | retained | 100,000 | populate | 100,000 / entry | 196 | 2,778,328,504 | 2,761,506,284 | 27,783.29 | 27,615.06 |
| node-store | retained | 100,000 | remove-batch | 32 / call | 1 | 24,552,825 | 24,466,753 | 767,275.78 | 764,586.03 |
| node-store | retained | 100,000 | remove-missing | 1 / call | 1 | 287,822 | 201,735 | 287,822 | 201,735 |
| node-store | retained | 100,000 | remove-single | 1 / call | 1 | 1,738,210 | 1,652,152 | 1,738,210 | 1,652,152 |
| node-store | retained | 100,000 | scan-after-last | 1 / call | 1 | 276,708 | 191,993 | 276,708 | 191,993 |
| node-store | retained | 100,000 | scan-after-removed | 1 / call | 1 | 495,713 | 411,112 | 495,713 | 411,112 |
| node-store | retained | 100,000 | scan-middle | 1 / call | 1 | 571,573 | 486,858 | 571,573 | 486,858 |
| node-store | retained | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 134,712,890 | 134,628,175 | 1,347.13 | 1,346.28 |
| node-store | retained | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 175,330,733 | 175,246,018 | 1,753.31 | 1,752.46 |
| node-store | retained | 100,000 | scan-prefix | 1 / call | 1 | 322,135 | 237,420 | 322,135 | 237,420 |
| node-store | retained | 100,000 | scan-zero | 1 / call | 1 | 90,121 | 5,759 | 90,121 | 5,759 |
| node-store | stable | 100 | contains-batch | 32 / call | 1 | 434,200 | 349,379 | 13,568.75 | 10,918.09 |
| node-store | stable | 100 | contains-missing | 1 / call | 1 | 107,104 | 22,520 | 107,104 | 22,520 |
| node-store | stable | 100 | contains-single | 1 / call | 1 | 107,677 | 22,856 | 107,677 | 22,856 |
| node-store | stable | 100 | edit-batch | 32 / call | 1 | 1,090,484 | 1,004,310 | 34,077.62 | 31,384.69 |
| node-store | stable | 100 | edit-single | 1 / call | 1 | 364,890 | 278,716 | 364,890 | 278,716 |
| node-store | stable | 100 | get-batch | 32 / call | 1 | 452,813 | 367,992 | 14,150.41 | 11,499.75 |
| node-store | stable | 100 | get-missing | 1 / call | 1 | 107,207 | 22,634 | 107,207 | 22,634 |
| node-store | stable | 100 | get-single | 1 / call | 1 | 108,036 | 23,215 | 108,036 | 23,215 |
| node-store | stable | 100 | ids-full | 100 / entry | 1 | 331,798 | 246,977 | 3,317.98 | 2,469.77 |
| node-store | stable | 100 | ids-try-next | 100 / entry | 1 | 330,396 | 245,575 | 3,303.96 | 2,455.75 |
| node-store | stable | 100 | insert-batch | 32 / call | 1 | 1,203,157 | 1,116,727 | 37,598.66 | 34,897.72 |
| node-store | stable | 100 | insert-single | 1 / call | 1 | 366,568 | 280,275 | 366,568 | 280,275 |
| node-store | stable | 100 | is-empty | 1 / call | 1 | 93,829 | 9,490 | 93,829 | 9,490 |
| node-store | stable | 100 | iter-from-after-last | 1 / call | 1 | 119,981 | 35,160 | 119,981 | 35,160 |
| node-store | stable | 100 | iter-from-middle | 32 / entry | 1 | 232,396 | 147,575 | 7,262.38 | 4,611.72 |
| node-store | stable | 100 | iter-full | 100 / entry | 1 | 280,083 | 195,262 | 2,800.83 | 1,952.62 |
| node-store | stable | 100 | iter-ids-full | 100 / entry | 1 | 331,859 | 247,038 | 3,318.59 | 2,470.38 |
| node-store | stable | 100 | iter-try-next | 100 / entry | 1 | 278,719 | 193,898 | 2,787.19 | 1,938.98 |
| node-store | stable | 100 | iter-try-next-id | 100 / entry | 1 | 330,370 | 245,549 | 3,303.70 | 2,455.49 |
| node-store | stable | 100 | len | 1 / call | 1 | 93,838 | 9,499 | 93,838 | 9,499 |
| node-store | stable | 100 | populate | 100 / entry | 1 | 2,820,849 | 2,734,673 | 28,208.49 | 27,346.73 |
| node-store | stable | 100 | remove-batch | 32 / call | 1 | 2,854,253 | 2,768,079 | 89,195.41 | 86,502.47 |
| node-store | stable | 100 | remove-missing | 1 / call | 1 | 135,327 | 49,143 | 135,327 | 49,143 |
| node-store | stable | 100 | remove-single | 1 / call | 1 | 499,935 | 413,761 | 499,935 | 413,761 |
| node-store | stable | 100 | scan-after-last | 1 / call | 1 | 118,795 | 33,974 | 118,795 | 33,974 |
| node-store | stable | 100 | scan-after-removed | 1 / call | 1 | 349,751 | 264,908 | 349,751 | 264,908 |
| node-store | stable | 100 | scan-middle | 1 / call | 1 | 330,401 | 245,458 | 330,401 | 245,458 |
| node-store | stable | 100 | scan-pages-256 | 100 / entry | 1 | 319,583 | 234,762 | 3,195.83 | 2,347.62 |
| node-store | stable | 100 | scan-pages-32 | 100 / entry | 1 | 374,262 | 289,441 | 3,742.62 | 2,894.41 |
| node-store | stable | 100 | scan-prefix | 1 / call | 1 | 320,705 | 235,762 | 320,705 | 235,762 |
| node-store | stable | 100 | scan-zero | 1 / call | 1 | 90,423 | 6,084 | 90,423 | 6,084 |
| node-store | stable | 10,000 | contains-batch | 32 / call | 1 | 1,223,777 | 1,138,695 | 38,243.03 | 35,584.22 |
| node-store | stable | 10,000 | contains-missing | 1 / call | 1 | 113,053 | 27,976 | 113,053 | 27,976 |
| node-store | stable | 10,000 | contains-single | 1 / call | 1 | 112,636 | 27,679 | 112,636 | 27,679 |
| node-store | stable | 10,000 | edit-batch | 32 / call | 1 | 4,138,612 | 4,052,432 | 129,331.62 | 126,638.50 |
| node-store | stable | 10,000 | edit-single | 1 / call | 1 | 615,455 | 529,155 | 615,455 | 529,155 |
| node-store | stable | 10,000 | get-batch | 32 / call | 1 | 1,242,390 | 1,157,308 | 38,824.69 | 36,165.88 |
| node-store | stable | 10,000 | get-missing | 1 / call | 1 | 113,158 | 28,081 | 113,158 | 28,081 |
| node-store | stable | 10,000 | get-single | 1 / call | 1 | 113,238 | 28,281 | 113,238 | 28,281 |
| node-store | stable | 10,000 | ids-full | 10,000 / entry | 1 | 15,777,759 | 15,692,802 | 1,577.78 | 1,569.28 |
| node-store | stable | 10,000 | ids-try-next | 10,000 / entry | 1 | 15,677,366 | 15,592,409 | 1,567.74 | 1,559.24 |
| node-store | stable | 10,000 | insert-batch | 32 / call | 1 | 1,980,639 | 1,894,210 | 61,894.97 | 59,194.06 |
| node-store | stable | 10,000 | insert-single | 1 / call | 1 | 950,594 | 863,947 | 950,594 | 863,947 |
| node-store | stable | 10,000 | is-empty | 1 / call | 1 | 94,430 | 9,723 | 94,430 | 9,723 |
| node-store | stable | 10,000 | iter-from-after-last | 1 / call | 1 | 130,827 | 45,870 | 130,827 | 45,870 |
| node-store | stable | 10,000 | iter-from-middle | 32 / entry | 1 | 314,303 | 229,346 | 9,821.97 | 7,167.06 |
| node-store | stable | 10,000 | iter-full | 10,000 / entry | 1 | 10,475,896 | 10,390,939 | 1,047.59 | 1,039.09 |
| node-store | stable | 10,000 | iter-ids-full | 10,000 / entry | 1 | 15,777,820 | 15,692,863 | 1,577.78 | 1,569.29 |
| node-store | stable | 10,000 | iter-try-next | 10,000 / entry | 1 | 10,375,541 | 10,290,584 | 1,037.55 | 1,029.06 |
| node-store | stable | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 15,677,340 | 15,592,383 | 1,567.73 | 1,559.24 |
| node-store | stable | 10,000 | len | 1 / call | 1 | 94,439 | 9,732 | 94,439 | 9,732 |
| node-store | stable | 10,000 | populate | 10,000 / entry | 20 | 337,038,483 | 335,316,709 | 33,703.85 | 33,531.67 |
| node-store | stable | 10,000 | remove-batch | 32 / call | 1 | 9,093,542 | 9,007,351 | 284,173.19 | 281,479.72 |
| node-store | stable | 10,000 | remove-missing | 1 / call | 1 | 141,896 | 55,494 | 141,896 | 55,494 |
| node-store | stable | 10,000 | remove-single | 1 / call | 1 | 1,198,652 | 1,112,352 | 1,198,652 | 1,112,352 |
| node-store | stable | 10,000 | scan-after-last | 1 / call | 1 | 129,883 | 44,926 | 129,883 | 44,926 |
| node-store | stable | 10,000 | scan-after-removed | 1 / call | 1 | 423,053 | 338,210 | 423,053 | 338,210 |
| node-store | stable | 10,000 | scan-middle | 1 / call | 1 | 428,871 | 343,914 | 428,871 | 343,914 |
| node-store | stable | 10,000 | scan-pages-256 | 10,000 / entry | 1 | 15,527,827 | 15,442,870 | 1,552.78 | 1,544.29 |
| node-store | stable | 10,000 | scan-pages-32 | 10,000 / entry | 1 | 21,715,875 | 21,630,918 | 2,171.59 | 2,163.09 |
| node-store | stable | 10,000 | scan-prefix | 1 / call | 1 | 339,564 | 254,607 | 339,564 | 254,607 |
| node-store | stable | 10,000 | scan-zero | 1 / call | 1 | 91,144 | 6,437 | 91,144 | 6,437 |
| node-store | stable | 100,000 | contains-batch | 32 / call | 1 | 669,540 | 584,625 | 20,923.12 | 18,269.53 |
| node-store | stable | 100,000 | contains-missing | 1 / call | 1 | 112,696 | 27,749 | 112,696 | 27,749 |
| node-store | stable | 100,000 | contains-single | 1 / call | 1 | 112,997 | 27,906 | 112,997 | 27,906 |
| node-store | stable | 100,000 | edit-batch | 32 / call | 1 | 12,149,566 | 12,063,256 | 379,673.94 | 376,976.75 |
| node-store | stable | 100,000 | edit-single | 1 / call | 1 | 696,173 | 609,745 | 696,173 | 609,745 |
| node-store | stable | 100,000 | get-batch | 32 / call | 1 | 688,153 | 603,238 | 21,504.78 | 18,851.19 |
| node-store | stable | 100,000 | get-missing | 1 / call | 1 | 113,046 | 27,975 | 113,046 | 27,975 |
| node-store | stable | 100,000 | get-single | 1 / call | 1 | 113,710 | 28,619 | 113,710 | 28,619 |
| node-store | stable | 100,000 | ids-full | 100,000 / entry | 1 | 154,757,304 | 154,672,213 | 1,547.57 | 1,546.72 |
| node-store | stable | 100,000 | ids-try-next | 100,000 / entry | 1 | 153,756,924 | 153,671,833 | 1,537.57 | 1,536.72 |
| node-store | stable | 100,000 | insert-batch | 32 / call | 1 | 1,972,838 | 1,886,537 | 61,651.19 | 58,954.28 |
| node-store | stable | 100,000 | insert-single | 1 / call | 1 | 945,716 | 858,935 | 945,716 | 858,935 |
| node-store | stable | 100,000 | is-empty | 1 / call | 1 | 94,528 | 9,843 | 94,528 | 9,843 |
| node-store | stable | 100,000 | iter-from-after-last | 1 / call | 1 | 130,914 | 45,823 | 130,914 | 45,823 |
| node-store | stable | 100,000 | iter-from-middle | 32 / entry | 1 | 314,129 | 229,038 | 9,816.53 | 7,157.44 |
| node-store | stable | 100,000 | iter-full | 100,000 / entry | 1 | 101,727,316 | 101,642,225 | 1,017.27 | 1,016.42 |
| node-store | stable | 100,000 | iter-ids-full | 100,000 / entry | 1 | 154,757,365 | 154,672,274 | 1,547.57 | 1,546.72 |
| node-store | stable | 100,000 | iter-try-next | 100,000 / entry | 1 | 100,726,978 | 100,641,887 | 1,007.27 | 1,006.42 |
| node-store | stable | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 153,756,898 | 153,671,807 | 1,537.57 | 1,536.72 |
| node-store | stable | 100,000 | len | 1 / call | 1 | 94,537 | 9,852 | 94,537 | 9,852 |
| node-store | stable | 100,000 | populate | 100,000 / entry | 196 | 3,536,730,560 | 3,519,853,098 | 35,367.31 | 35,198.53 |
| node-store | stable | 100,000 | remove-batch | 32 / call | 1 | 23,332,154 | 23,245,844 | 729,129.81 | 726,432.62 |
| node-store | stable | 100,000 | remove-missing | 1 / call | 1 | 141,792 | 55,391 | 141,792 | 55,391 |
| node-store | stable | 100,000 | remove-single | 1 / call | 1 | 1,851,256 | 1,764,828 | 1,851,256 | 1,764,828 |
| node-store | stable | 100,000 | scan-after-last | 1 / call | 1 | 130,083 | 44,992 | 130,083 | 44,992 |
| node-store | stable | 100,000 | scan-after-removed | 1 / call | 1 | 436,935 | 352,102 | 436,935 | 352,102 |
| node-store | stable | 100,000 | scan-middle | 1 / call | 1 | 414,240 | 329,293 | 414,240 | 329,293 |
| node-store | stable | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 152,280,597 | 152,195,506 | 1,522.81 | 1,521.96 |
| node-store | stable | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 214,077,704 | 213,992,613 | 2,140.78 | 2,139.93 |
| node-store | stable | 100,000 | scan-prefix | 1 / call | 1 | 339,249 | 254,302 | 339,249 | 254,302 |
| node-store | stable | 100,000 | scan-zero | 1 / call | 1 | 91,144 | 6,459 | 91,144 | 6,459 |
| set | retained | 100 | all-false-first | 1 / keys | 1 | 107,379 | 22,908 | 107,379 | 22,908 |
| set | retained | 100 | all-true-full | 100 / keys | 1 | 159,242 | 74,771 | 1,592.42 | 747.71 |
| set | retained | 100 | any-first | 1 / keys | 1 | 107,361 | 22,890 | 107,361 | 22,890 |
| set | retained | 100 | any-miss | 100 / keys | 1 | 159,222 | 74,751 | 1,592.22 | 747.51 |
| set | retained | 100 | clear-full-bounded | 100 / keys | 1 | 1,086,962 | 1,001,200 | 10,869.62 | 10,012 |
| set | retained | 100 | clear-prefix-32 | 32 / keys | 1 | 569,252 | 483,490 | 17,789.12 | 15,109.06 |
| set | retained | 100 | clear-zero | 1 / call | 1 | 91,472 | 6,094 | 91,472 | 6,094 |
| set | retained | 100 | contains-hit-32 | 32 / keys | 1 | 205,184 | 120,479 | 6,412 | 3,764.97 |
| set | retained | 100 | contains-miss-32 | 32 / keys | 1 | 203,020 | 118,315 | 6,344.38 | 3,697.34 |
| set | retained | 100 | copied-full | 100 / keys | 1 | 2,099,901 | 2,012,267 | 20,999.01 | 20,122.67 |
| set | retained | 100 | copy-into-full-bounded | 100 / keys | 1 | 1,995,893 | 1,910,142 | 19,958.93 | 19,101.42 |
| set | retained | 100 | difference-half-overlap | 100 / keys | 1 | 1,317,912 | 1,230,164 | 13,179.12 | 12,301.64 |
| set | retained | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 1,589,393 | 1,503,631 | 15,893.93 | 15,036.31 |
| set | retained | 100 | extend-existing-32 | 32 / keys | 1 | 499,937 | 414,320 | 15,623.03 | 12,947.50 |
| set | retained | 100 | extend-new-32 | 32 / keys | 1 | 837,022 | 751,405 | 26,156.94 | 23,481.41 |
| set | retained | 100 | find-first | 1 / keys | 1 | 107,327 | 22,856 | 107,327 | 22,856 |
| set | retained | 100 | find-last | 100 / keys | 1 | 158,903 | 74,432 | 1,589.03 | 744.32 |
| set | retained | 100 | find-miss | 100 / keys | 1 | 158,991 | 74,520 | 1,589.91 | 745.20 |
| set | retained | 100 | first | 1 / call | 1 | 107,709 | 23,238 | 107,709 | 23,238 |
| set | retained | 100 | fold-full | 100 / keys | 1 | 158,226 | 73,755 | 1,582.26 | 737.55 |
| set | retained | 100 | for-each-full | 100 / keys | 1 | 158,917 | 74,446 | 1,589.17 | 744.46 |
| set | retained | 100 | from-iter-full | 100 / keys | 1 | 1,989,021 | 1,901,360 | 19,890.21 | 19,013.60 |
| set | retained | 100 | get-hit-32 | 32 / keys | 1 | 204,833 | 120,128 | 6,401.03 | 3,754 |
| set | retained | 100 | get-miss-32 | 32 / keys | 1 | 201,965 | 117,260 | 6,311.41 | 3,664.38 |
| set | retained | 100 | insert-existing-32 | 32 / keys | 1 | 505,004 | 419,273 | 15,781.38 | 13,102.28 |
| set | retained | 100 | insert-new-32 | 32 / keys | 1 | 840,976 | 755,245 | 26,280.50 | 23,601.41 |
| set | retained | 100 | insert-new-one | 1 / keys | 1 | 186,737 | 100,975 | 186,737 | 100,975 |
| set | retained | 100 | intersection-half-overlap | 100 / keys | 1 | 1,323,825 | 1,236,077 | 13,238.25 | 12,360.77 |
| set | retained | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 1,580,337 | 1,494,575 | 15,803.37 | 14,945.75 |
| set | retained | 100 | is-empty | 1 / call | 1 | 93,346 | 8,994 | 93,346 | 8,994 |
| set | retained | 100 | iter-from-75pct-32 | 25 / keys | 1 | 118,999 | 34,528 | 4,759.96 | 1,381.12 |
| set | retained | 100 | iter-full | 100 / keys | 1 | 160,103 | 75,632 | 1,601.03 | 756.32 |
| set | retained | 100 | iter-prefix-32 | 32 / keys | 1 | 121,270 | 36,799 | 3,789.69 | 1,149.97 |
| set | retained | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 129,630 | 45,159 | 4,050.94 | 1,411.22 |
| set | retained | 100 | iter-reverse-full | 100 / keys | 1 | 166,908 | 82,437 | 1,669.08 | 824.37 |
| set | retained | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 123,864 | 39,393 | 3,870.75 | 1,231.03 |
| set | retained | 100 | last | 1 / call | 1 | 111,491 | 27,020 | 111,491 | 27,020 |
| set | retained | 100 | len | 1 / call | 1 | 93,355 | 9,003 | 93,355 | 9,003 |
| set | retained | 100 | new-empty | 1 / call | 1 | 254,564 | 167,301 | 254,564 | 167,301 |
| set | retained | 100 | pop-first-32 | 32 / keys | 1 | 2,326,949 | 2,241,187 | 72,717.16 | 70,037.09 |
| set | retained | 100 | pop-last-32 | 32 / keys | 1 | 2,323,269 | 2,237,507 | 72,602.16 | 69,922.09 |
| set | retained | 100 | populate | 100 / entry | 1 | 1,654,114 | 1,568,529 | 16,541.14 | 15,685.29 |
| set | retained | 100 | range-empty | 1 / call | 1 | 107,376 | 22,905 | 107,376 | 22,905 |
| set | retained | 100 | range-middle-32 | 32 / keys | 1 | 132,932 | 48,461 | 4,154.12 | 1,514.41 |
| set | retained | 100 | range-reverse-middle-32 | 32 / keys | 1 | 139,911 | 55,440 | 4,372.22 | 1,732.50 |
| set | retained | 100 | read-page-middle-32 | 32 / keys | 1 | 132,460 | 47,989 | 4,139.38 | 1,499.66 |
| set | retained | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 139,001 | 54,530 | 4,343.78 | 1,704.06 |
| set | retained | 100 | read-page-zero | 1 / call | 1 | 89,930 | 5,578 | 89,930 | 5,578 |
| set | retained | 100 | remove-miss-32 | 32 / keys | 1 | 709,147 | 623,416 | 22,160.84 | 19,481.75 |
| set | retained | 100 | remove-present-32 | 32 / keys | 1 | 2,319,913 | 2,234,182 | 72,497.28 | 69,818.19 |
| set | retained | 100 | retain-even-full-bounded | 100 / keys | 1 | 3,490,764 | 3,405,002 | 34,907.64 | 34,050.02 |
| set | retained | 100 | take-miss-32 | 32 / keys | 1 | 708,623 | 622,892 | 22,144.47 | 19,465.38 |
| set | retained | 100 | take-present-32 | 32 / keys | 1 | 2,328,517 | 2,242,786 | 72,766.16 | 70,087.06 |
| set | retained | 100 | try-extend-existing-32 | 32 / keys | 1 | 499,775 | 414,158 | 15,617.97 | 12,942.44 |
| set | retained | 100 | try-extend-new-32 | 32 / keys | 1 | 836,860 | 751,243 | 26,151.88 | 23,476.34 |
| set | retained | 100 | try-fold-full | 100 / keys | 1 | 236,179 | 151,708 | 2,361.79 | 1,517.08 |
| set | retained | 100 | try-next-prefix-32 | 32 / keys | 1 | 120,467 | 35,996 | 3,764.59 | 1,124.88 |
| set | retained | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 122,927 | 38,456 | 3,841.47 | 1,201.75 |
| set | retained | 100 | union-half-overlap | 100 / keys | 1 | 2,996,342 | 2,908,594 | 29,963.42 | 29,085.94 |
| set | retained | 100 | union-half-overlap-bounded | 200 / keys | 2 | 3,762,995 | 3,591,471 | 18,814.97 | 17,957.35 |
| set | retained | 10,000 | all-false-first | 1 / keys | 1 | 188,436 | 103,978 | 188,436 | 103,978 |
| set | retained | 10,000 | all-true-full | 10,000 / keys | 1 | 6,689,549 | 6,605,091 | 668.95 | 660.51 |
| set | retained | 10,000 | any-first | 1 / keys | 1 | 188,418 | 103,960 | 188,418 | 103,960 |
| set | retained | 10,000 | any-miss | 10,000 / keys | 1 | 6,689,529 | 6,605,071 | 668.95 | 660.51 |
| set | retained | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 126,289,763 | 125,432,154 | 12,628.98 | 12,543.22 |
| set | retained | 10,000 | clear-prefix-32 | 32 / keys | 1 | 1,103,287 | 1,017,525 | 34,477.72 | 31,797.66 |
| set | retained | 10,000 | clear-zero | 1 / call | 1 | 91,592 | 6,214 | 91,592 | 6,214 |
| set | retained | 10,000 | contains-hit-32 | 32 / keys | 1 | 398,520 | 313,790 | 12,453.75 | 9,805.94 |
| set | retained | 10,000 | contains-miss-32 | 32 / keys | 1 | 478,213 | 393,483 | 14,944.16 | 12,296.34 |
| set | retained | 10,000 | copied-full | 10,000 / keys | 1 | 200,445,611 | 200,357,950 | 20,044.56 | 20,035.79 |
| set | retained | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 205,406,348 | 204,548,739 | 20,540.63 | 20,454.87 |
| set | retained | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 104,194,876 | 104,107,128 | 10,419.49 | 10,410.71 |
| set | retained | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 159,681,320 | 158,823,700 | 15,968.13 | 15,882.37 |
| set | retained | 10,000 | extend-existing-32 | 32 / keys | 1 | 818,028 | 732,266 | 25,563.38 | 22,883.31 |
| set | retained | 10,000 | extend-new-32 | 32 / keys | 1 | 1,315,259 | 1,229,497 | 41,101.84 | 38,421.78 |
| set | retained | 10,000 | find-first | 1 / keys | 1 | 188,384 | 103,926 | 188,384 | 103,926 |
| set | retained | 10,000 | find-last | 10,000 / keys | 1 | 6,669,410 | 6,584,952 | 666.94 | 658.50 |
| set | retained | 10,000 | find-miss | 10,000 / keys | 1 | 6,669,498 | 6,585,040 | 666.95 | 658.50 |
| set | retained | 10,000 | first | 1 / call | 1 | 188,766 | 104,308 | 188,766 | 104,308 |
| set | retained | 10,000 | fold-full | 10,000 / keys | 1 | 6,658,713 | 6,574,255 | 665.87 | 657.43 |
| set | retained | 10,000 | for-each-full | 10,000 / keys | 1 | 6,718,804 | 6,634,346 | 671.88 | 663.43 |
| set | retained | 10,000 | from-iter-full | 10,000 / keys | 1 | 189,715,584 | 189,627,923 | 18,971.56 | 18,962.79 |
| set | retained | 10,000 | get-hit-32 | 32 / keys | 1 | 398,489 | 313,759 | 12,452.78 | 9,804.97 |
| set | retained | 10,000 | get-miss-32 | 32 / keys | 1 | 477,478 | 392,748 | 14,921.19 | 12,273.38 |
| set | retained | 10,000 | insert-existing-32 | 32 / keys | 1 | 821,671 | 736,054 | 25,677.22 | 23,001.69 |
| set | retained | 10,000 | insert-new-32 | 32 / keys | 1 | 1,316,437 | 1,230,820 | 41,138.66 | 38,463.12 |
| set | retained | 10,000 | insert-new-one | 1 / keys | 1 | 509,558 | 423,796 | 509,558 | 423,796 |
| set | retained | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 104,136,331 | 104,048,583 | 10,413.63 | 10,404.86 |
| set | retained | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 159,501,868 | 158,644,248 | 15,950.19 | 15,864.42 |
| set | retained | 10,000 | is-empty | 1 / call | 1 | 93,462 | 9,123 | 93,462 | 9,123 |
| set | retained | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 453,198 | 368,740 | 14,162.44 | 11,523.12 |
| set | retained | 10,000 | iter-full | 10,000 / keys | 1 | 6,779,390 | 6,694,932 | 677.94 | 669.49 |
| set | retained | 10,000 | iter-prefix-32 | 32 / keys | 1 | 282,626 | 198,168 | 8,832.06 | 6,192.75 |
| set | retained | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 482,544 | 398,086 | 15,079.50 | 12,440.19 |
| set | retained | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 7,097,775 | 7,013,317 | 709.78 | 701.33 |
| set | retained | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 473,855 | 389,397 | 14,807.97 | 12,168.66 |
| set | retained | 10,000 | last | 1 / call | 1 | 378,250 | 293,792 | 378,250 | 293,792 |
| set | retained | 10,000 | len | 1 / call | 1 | 93,471 | 9,132 | 93,471 | 9,132 |
| set | retained | 10,000 | new-empty | 1 / call | 1 | 254,564 | 167,301 | 254,564 | 167,301 |
| set | retained | 10,000 | pop-first-32 | 32 / keys | 1 | 2,572,878 | 2,487,116 | 80,402.44 | 77,722.38 |
| set | retained | 10,000 | pop-last-32 | 32 / keys | 1 | 2,663,982 | 2,578,220 | 83,249.44 | 80,569.38 |
| set | retained | 10,000 | populate | 10,000 / entry | 20 | 184,237,190 | 182,522,972 | 18,423.72 | 18,252.30 |
| set | retained | 10,000 | range-empty | 1 / call | 1 | 353,317 | 268,859 | 353,317 | 268,859 |
| set | retained | 10,000 | range-middle-32 | 32 / keys | 1 | 452,913 | 368,455 | 14,153.53 | 11,514.22 |
| set | retained | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 478,471 | 393,741 | 14,952.22 | 12,304.41 |
| set | retained | 10,000 | read-page-middle-32 | 32 / keys | 1 | 452,442 | 367,712 | 14,138.81 | 11,491 |
| set | retained | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 477,814 | 393,084 | 14,931.69 | 12,283.88 |
| set | retained | 10,000 | read-page-zero | 1 / call | 1 | 89,926 | 5,587 | 89,926 | 5,587 |
| set | retained | 10,000 | remove-miss-32 | 32 / keys | 1 | 1,243,896 | 1,158,279 | 38,871.75 | 36,196.22 |
| set | retained | 10,000 | remove-present-32 | 32 / keys | 1 | 2,574,362 | 2,488,745 | 80,448.81 | 77,773.28 |
| set | retained | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 449,546,280 | 448,688,671 | 44,954.63 | 44,868.87 |
| set | retained | 10,000 | take-miss-32 | 32 / keys | 1 | 1,243,468 | 1,157,851 | 38,858.38 | 36,182.84 |
| set | retained | 10,000 | take-present-32 | 32 / keys | 1 | 2,582,966 | 2,497,349 | 80,717.69 | 78,042.16 |
| set | retained | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 816,225 | 730,463 | 25,507.03 | 22,826.97 |
| set | retained | 10,000 | try-extend-new-32 | 32 / keys | 1 | 1,309,356 | 1,223,594 | 40,917.38 | 38,237.31 |
| set | retained | 10,000 | try-fold-full | 10,000 / keys | 1 | 14,409,166 | 14,324,708 | 1,440.92 | 1,432.47 |
| set | retained | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 281,823 | 197,365 | 8,806.97 | 6,167.66 |
| set | retained | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 472,696 | 388,238 | 14,771.75 | 12,132.44 |
| set | retained | 10,000 | union-half-overlap | 10,000 / keys | 1 | 305,242,191 | 305,154,443 | 30,524.22 | 30,515.44 |
| set | retained | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 385,789,638 | 384,074,398 | 19,289.48 | 19,203.72 |
| set | retained | 100,000 | all-false-first | 1 / keys | 1 | 191,618 | 107,160 | 191,618 | 107,160 |
| set | retained | 100,000 | all-true-full | 100,000 / keys | 1 | 65,577,117 | 65,492,659 | 655.77 | 654.93 |
| set | retained | 100,000 | any-first | 1 / keys | 1 | 191,600 | 107,142 | 191,600 | 107,142 |
| set | retained | 100,000 | any-miss | 100,000 / keys | 1 | 65,577,097 | 65,492,639 | 655.77 | 654.93 |
| set | retained | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 2,052,174,412 | 2,043,769,747 | 20,521.74 | 20,437.70 |
| set | retained | 100,000 | clear-prefix-32 | 32 / keys | 1 | 1,198,263 | 1,112,501 | 37,445.72 | 34,765.66 |
| set | retained | 100,000 | clear-zero | 1 / call | 1 | 91,592 | 6,214 | 91,592 | 6,214 |
| set | retained | 100,000 | contains-hit-32 | 32 / keys | 1 | 403,085 | 318,355 | 12,596.41 | 9,948.59 |
| set | retained | 100,000 | contains-miss-32 | 32 / keys | 1 | 482,821 | 398,091 | 15,088.16 | 12,440.34 |
| set | retained | 100,000 | copied-full | 100,000 / keys | 1 | 2,036,566,981 | 2,036,479,337 | 20,365.67 | 20,364.79 |
| set | retained | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 2,334,659,397 | 2,326,254,732 | 23,346.59 | 23,262.55 |
| set | retained | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 1,094,431,912 | 1,094,344,164 | 10,944.32 | 10,943.44 |
| set | retained | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 1,876,583,549 | 1,868,178,873 | 18,765.84 | 18,681.79 |
| set | retained | 100,000 | extend-existing-32 | 32 / keys | 1 | 990,581 | 904,819 | 30,955.66 | 28,275.59 |
| set | retained | 100,000 | extend-new-32 | 32 / keys | 1 | 1,478,434 | 1,392,672 | 46,201.06 | 43,521 |
| set | retained | 100,000 | find-first | 1 / keys | 1 | 191,566 | 107,108 | 191,566 | 107,108 |
| set | retained | 100,000 | find-last | 100,000 / keys | 1 | 65,376,978 | 65,292,520 | 653.77 | 652.93 |
| set | retained | 100,000 | find-miss | 100,000 / keys | 1 | 65,377,066 | 65,292,608 | 653.77 | 652.93 |
| set | retained | 100,000 | first | 1 / call | 1 | 191,948 | 107,490 | 191,948 | 107,490 |
| set | retained | 100,000 | fold-full | 100,000 / keys | 1 | 65,276,281 | 65,191,823 | 652.76 | 651.92 |
| set | retained | 100,000 | for-each-full | 100,000 / keys | 1 | 65,876,372 | 65,791,914 | 658.76 | 657.92 |
| set | retained | 100,000 | from-iter-full | 100,000 / keys | 1 | 1,947,859,660 | 1,947,771,999 | 19,478.60 | 19,477.72 |
| set | retained | 100,000 | get-hit-32 | 32 / keys | 1 | 403,054 | 318,324 | 12,595.44 | 9,947.62 |
| set | retained | 100,000 | get-miss-32 | 32 / keys | 1 | 482,086 | 397,356 | 15,065.19 | 12,417.38 |
| set | retained | 100,000 | insert-existing-32 | 32 / keys | 1 | 994,004 | 908,387 | 31,062.62 | 28,387.09 |
| set | retained | 100,000 | insert-new-32 | 32 / keys | 1 | 1,482,433 | 1,396,816 | 46,326.03 | 43,650.50 |
| set | retained | 100,000 | insert-new-one | 1 / keys | 1 | 509,662 | 423,900 | 509,662 | 423,900 |
| set | retained | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 1,094,028,265 | 1,093,940,517 | 10,940.28 | 10,939.41 |
| set | retained | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 1,881,212,460 | 1,872,807,784 | 18,812.12 | 18,728.08 |
| set | retained | 100,000 | is-empty | 1 / call | 1 | 93,462 | 9,123 | 93,462 | 9,123 |
| set | retained | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 530,210 | 445,752 | 16,569.06 | 13,929.75 |
| set | retained | 100,000 | iter-full | 100,000 / keys | 1 | 66,476,958 | 66,392,500 | 664.77 | 663.92 |
| set | retained | 100,000 | iter-prefix-32 | 32 / keys | 1 | 366,227 | 281,769 | 11,444.59 | 8,805.28 |
| set | retained | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 495,224 | 410,766 | 15,475.75 | 12,836.44 |
| set | retained | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 69,653,363 | 69,568,905 | 696.53 | 695.69 |
| set | retained | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 497,862 | 413,404 | 15,558.19 | 12,918.88 |
| set | retained | 100,000 | last | 1 / call | 1 | 399,129 | 314,671 | 399,129 | 314,671 |
| set | retained | 100,000 | len | 1 / call | 1 | 93,471 | 9,132 | 93,471 | 9,132 |
| set | retained | 100,000 | new-empty | 1 / call | 1 | 254,564 | 167,301 | 254,564 | 167,301 |
| set | retained | 100,000 | pop-first-32 | 32 / keys | 1 | 2,783,718 | 2,697,956 | 86,991.19 | 84,311.12 |
| set | retained | 100,000 | pop-last-32 | 32 / keys | 1 | 3,288,232 | 3,202,470 | 102,757.25 | 100,077.19 |
| set | retained | 100,000 | populate | 100,000 / entry | 196 | 2,974,922,404 | 2,958,121,828 | 29,749.22 | 29,581.22 |
| set | retained | 100,000 | range-empty | 1 / call | 1 | 352,985 | 268,527 | 352,985 | 268,527 |
| set | retained | 100,000 | range-middle-32 | 32 / keys | 1 | 537,205 | 452,747 | 16,787.66 | 14,148.34 |
| set | retained | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 584,604 | 499,874 | 18,268.88 | 15,621.06 |
| set | retained | 100,000 | read-page-middle-32 | 32 / keys | 1 | 536,706 | 451,976 | 16,772.06 | 14,124.25 |
| set | retained | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 583,888 | 499,158 | 18,246.50 | 15,598.69 |
| set | retained | 100,000 | read-page-zero | 1 / call | 1 | 89,926 | 5,587 | 89,926 | 5,587 |
| set | retained | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,223,192 | 1,137,575 | 38,224.75 | 35,549.22 |
| set | retained | 100,000 | remove-present-32 | 32 / keys | 1 | 2,789,725 | 2,704,108 | 87,178.91 | 84,503.38 |
| set | retained | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 5,115,917,628 | 5,107,512,963 | 51,159.18 | 51,075.13 |
| set | retained | 100,000 | take-miss-32 | 32 / keys | 1 | 1,222,764 | 1,137,147 | 38,211.38 | 35,535.84 |
| set | retained | 100,000 | take-present-32 | 32 / keys | 1 | 2,798,313 | 2,712,696 | 87,447.28 | 84,771.75 |
| set | retained | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 989,322 | 903,560 | 30,916.31 | 28,236.25 |
| set | retained | 100,000 | try-extend-new-32 | 32 / keys | 1 | 1,478,147 | 1,392,385 | 46,192.09 | 43,512.03 |
| set | retained | 100,000 | try-fold-full | 100,000 / keys | 1 | 142,776,734 | 142,692,276 | 1,427.77 | 1,426.92 |
| set | retained | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 365,424 | 280,966 | 11,419.50 | 8,780.19 |
| set | retained | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 496,703 | 412,245 | 15,521.97 | 12,882.66 |
| set | retained | 100,000 | union-half-overlap | 100,000 / keys | 1 | 3,178,001,720 | 3,177,913,972 | 31,780.02 | 31,779.14 |
| set | retained | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 4,165,246,266 | 4,148,436,914 | 20,826.23 | 20,742.18 |
| set | stable | 100 | all-false-first | 1 / keys | 1 | 196,842 | 112,269 | 196,842 | 112,269 |
| set | stable | 100 | all-true-full | 100 / keys | 1 | 251,837 | 167,264 | 2,518.37 | 1,672.64 |
| set | stable | 100 | any-first | 1 / keys | 1 | 196,824 | 112,251 | 196,824 | 112,251 |
| set | stable | 100 | any-miss | 100 / keys | 1 | 251,817 | 167,244 | 2,518.17 | 1,672.44 |
| set | stable | 100 | clear-full-bounded | 100 / keys | 1 | 1,300,528 | 1,214,427 | 13,005.28 | 12,144.27 |
| set | stable | 100 | clear-prefix-32 | 32 / keys | 1 | 764,430 | 678,329 | 23,888.44 | 21,197.78 |
| set | stable | 100 | clear-zero | 1 / call | 1 | 92,521 | 6,921 | 92,521 | 6,921 |
| set | stable | 100 | contains-hit-32 | 32 / keys | 1 | 426,073 | 341,266 | 13,314.78 | 10,664.56 |
| set | stable | 100 | contains-miss-32 | 32 / keys | 1 | 423,909 | 339,102 | 13,247.16 | 10,596.94 |
| set | stable | 100 | copied-full | 100 / keys | 1 | 2,385,540 | 2,297,545 | 23,855.40 | 22,975.45 |
| set | stable | 100 | copy-into-full-bounded | 100 / keys | 1 | 2,291,237 | 2,205,136 | 22,912.37 | 22,051.36 |
| set | stable | 100 | difference-half-overlap | 100 / keys | 1 | 1,580,870 | 1,492,761 | 15,808.70 | 14,927.61 |
| set | stable | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 2,269,517 | 2,183,416 | 22,695.17 | 21,834.16 |
| set | stable | 100 | extend-existing-32 | 32 / keys | 1 | 797,431 | 711,464 | 24,919.72 | 22,233.25 |
| set | stable | 100 | extend-new-32 | 32 / keys | 1 | 970,134 | 884,167 | 30,316.69 | 27,630.22 |
| set | stable | 100 | find-first | 1 / keys | 1 | 196,790 | 112,217 | 196,790 | 112,217 |
| set | stable | 100 | find-last | 100 / keys | 1 | 251,498 | 166,925 | 2,514.98 | 1,669.25 |
| set | stable | 100 | find-miss | 100 / keys | 1 | 251,586 | 167,013 | 2,515.86 | 1,670.13 |
| set | stable | 100 | first | 1 / call | 1 | 197,172 | 112,599 | 197,172 | 112,599 |
| set | stable | 100 | fold-full | 100 / keys | 1 | 250,821 | 166,248 | 2,508.21 | 1,662.48 |
| set | stable | 100 | for-each-full | 100 / keys | 1 | 251,512 | 166,939 | 2,515.12 | 1,669.39 |
| set | stable | 100 | from-iter-full | 100 / keys | 1 | 2,268,192 | 2,180,192 | 22,681.92 | 21,801.92 |
| set | stable | 100 | get-hit-32 | 32 / keys | 1 | 425,722 | 340,915 | 13,303.81 | 10,653.59 |
| set | stable | 100 | get-miss-32 | 32 / keys | 1 | 422,854 | 338,047 | 13,214.19 | 10,563.97 |
| set | stable | 100 | insert-existing-32 | 32 / keys | 1 | 802,498 | 716,417 | 25,078.06 | 22,388.03 |
| set | stable | 100 | insert-new-32 | 32 / keys | 1 | 974,088 | 888,007 | 30,440.25 | 27,750.22 |
| set | stable | 100 | insert-new-one | 1 / keys | 1 | 356,486 | 270,385 | 356,486 | 270,385 |
| set | stable | 100 | intersection-half-overlap | 100 / keys | 1 | 1,586,783 | 1,498,674 | 15,867.83 | 14,986.74 |
| set | stable | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 2,260,461 | 2,174,360 | 22,604.61 | 21,743.60 |
| set | stable | 100 | is-empty | 1 / call | 1 | 94,228 | 9,654 | 94,228 | 9,654 |
| set | stable | 100 | iter-from-75pct-32 | 25 / keys | 1 | 209,245 | 124,672 | 8,369.80 | 4,986.88 |
| set | stable | 100 | iter-full | 100 / keys | 1 | 252,698 | 168,125 | 2,526.98 | 1,681.25 |
| set | stable | 100 | iter-prefix-32 | 32 / keys | 1 | 211,516 | 126,943 | 6,609.88 | 3,966.97 |
| set | stable | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 219,876 | 135,303 | 6,871.12 | 4,228.22 |
| set | stable | 100 | iter-reverse-full | 100 / keys | 1 | 259,503 | 174,930 | 2,595.03 | 1,749.30 |
| set | stable | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 214,110 | 129,537 | 6,690.94 | 4,048.03 |
| set | stable | 100 | last | 1 / call | 1 | 120,954 | 36,381 | 120,954 | 36,381 |
| set | stable | 100 | len | 1 / call | 1 | 94,237 | 9,663 | 94,237 | 9,663 |
| set | stable | 100 | new-empty | 1 / call | 1 | 408,104 | 320,619 | 408,104 | 320,619 |
| set | stable | 100 | pop-first-32 | 32 / keys | 1 | 2,682,593 | 2,596,492 | 83,831.03 | 81,140.38 |
| set | stable | 100 | pop-last-32 | 32 / keys | 1 | 2,677,580 | 2,591,479 | 83,674.38 | 80,983.72 |
| set | stable | 100 | populate | 100 / entry | 1 | 2,104,079 | 2,018,144 | 21,040.79 | 20,181.44 |
| set | stable | 100 | range-empty | 1 / call | 1 | 116,839 | 32,266 | 116,839 | 32,266 |
| set | stable | 100 | range-middle-32 | 32 / keys | 1 | 223,961 | 139,388 | 6,998.78 | 4,355.88 |
| set | stable | 100 | range-reverse-middle-32 | 32 / keys | 1 | 230,936 | 146,363 | 7,216.75 | 4,573.84 |
| set | stable | 100 | read-page-middle-32 | 32 / keys | 1 | 223,485 | 138,912 | 6,983.91 | 4,341 |
| set | stable | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 230,026 | 145,453 | 7,188.31 | 4,545.41 |
| set | stable | 100 | read-page-zero | 1 / call | 1 | 90,812 | 6,238 | 90,812 | 6,238 |
| set | stable | 100 | remove-miss-32 | 32 / keys | 1 | 929,617 | 843,536 | 29,050.53 | 26,360.50 |
| set | stable | 100 | remove-present-32 | 32 / keys | 1 | 2,675,830 | 2,589,749 | 83,619.69 | 80,929.66 |
| set | stable | 100 | retain-even-full-bounded | 100 / keys | 1 | 3,946,048 | 3,859,947 | 39,460.48 | 38,599.47 |
| set | stable | 100 | take-miss-32 | 32 / keys | 1 | 929,093 | 843,012 | 29,034.16 | 26,344.12 |
| set | stable | 100 | take-present-32 | 32 / keys | 1 | 2,684,434 | 2,598,353 | 83,888.56 | 81,198.53 |
| set | stable | 100 | try-extend-existing-32 | 32 / keys | 1 | 797,269 | 711,302 | 24,914.66 | 22,228.19 |
| set | stable | 100 | try-extend-new-32 | 32 / keys | 1 | 969,972 | 884,005 | 30,311.62 | 27,625.16 |
| set | stable | 100 | try-fold-full | 100 / keys | 1 | 328,774 | 244,201 | 3,287.74 | 2,442.01 |
| set | stable | 100 | try-next-prefix-32 | 32 / keys | 1 | 210,713 | 126,140 | 6,584.78 | 3,941.88 |
| set | stable | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 213,173 | 128,600 | 6,661.66 | 4,018.75 |
| set | stable | 100 | union-half-overlap | 100 / keys | 1 | 3,677,716 | 3,589,607 | 36,777.16 | 35,896.07 |
| set | stable | 100 | union-half-overlap-bounded | 200 / keys | 2 | 4,659,266 | 4,487,064 | 23,296.33 | 22,435.32 |
| set | stable | 10,000 | all-false-first | 1 / keys | 1 | 201,620 | 117,060 | 201,620 | 117,060 |
| set | stable | 10,000 | all-true-full | 10,000 / keys | 1 | 7,123,338 | 7,038,778 | 712.33 | 703.88 |
| set | stable | 10,000 | any-first | 1 / keys | 1 | 201,602 | 117,042 | 201,602 | 117,042 |
| set | stable | 10,000 | any-miss | 10,000 / keys | 1 | 7,123,318 | 7,038,758 | 712.33 | 703.88 |
| set | stable | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 137,903,173 | 137,042,163 | 13,790.32 | 13,704.22 |
| set | stable | 10,000 | clear-prefix-32 | 32 / keys | 1 | 1,324,614 | 1,238,513 | 41,394.19 | 38,703.53 |
| set | stable | 10,000 | clear-zero | 1 / call | 1 | 92,866 | 7,152 | 92,866 | 7,152 |
| set | stable | 10,000 | contains-hit-32 | 32 / keys | 1 | 731,123 | 646,161 | 22,847.59 | 20,192.53 |
| set | stable | 10,000 | contains-miss-32 | 32 / keys | 1 | 730,816 | 645,854 | 22,838 | 20,182.94 |
| set | stable | 10,000 | copied-full | 10,000 / keys | 1 | 270,029,493 | 269,941,493 | 27,002.95 | 26,994.15 |
| set | stable | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 273,845,017 | 272,984,007 | 27,384.50 | 27,298.40 |
| set | stable | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 135,829,204 | 135,741,095 | 13,582.92 | 13,574.11 |
| set | stable | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 266,753,184 | 265,892,174 | 26,675.32 | 26,589.22 |
| set | stable | 10,000 | extend-existing-32 | 32 / keys | 1 | 1,227,067 | 1,140,966 | 38,345.84 | 35,655.19 |
| set | stable | 10,000 | extend-new-32 | 32 / keys | 1 | 1,726,585 | 1,640,484 | 53,955.78 | 51,265.12 |
| set | stable | 10,000 | find-first | 1 / keys | 1 | 201,568 | 117,008 | 201,568 | 117,008 |
| set | stable | 10,000 | find-last | 10,000 / keys | 1 | 7,103,199 | 7,018,639 | 710.32 | 701.86 |
| set | stable | 10,000 | find-miss | 10,000 / keys | 1 | 7,103,287 | 7,018,727 | 710.33 | 701.87 |
| set | stable | 10,000 | first | 1 / call | 1 | 201,950 | 117,390 | 201,950 | 117,390 |
| set | stable | 10,000 | fold-full | 10,000 / keys | 1 | 7,092,502 | 7,007,942 | 709.25 | 700.79 |
| set | stable | 10,000 | for-each-full | 10,000 / keys | 1 | 7,152,593 | 7,068,033 | 715.26 | 706.80 |
| set | stable | 10,000 | from-iter-full | 10,000 / keys | 1 | 258,953,567 | 258,865,567 | 25,895.36 | 25,886.56 |
| set | stable | 10,000 | get-hit-32 | 32 / keys | 1 | 731,092 | 646,130 | 22,846.62 | 20,191.56 |
| set | stable | 10,000 | get-miss-32 | 32 / keys | 1 | 730,081 | 645,119 | 22,815.03 | 20,159.97 |
| set | stable | 10,000 | insert-existing-32 | 32 / keys | 1 | 1,230,721 | 1,144,754 | 38,460.03 | 35,773.56 |
| set | stable | 10,000 | insert-new-32 | 32 / keys | 1 | 1,727,774 | 1,641,807 | 53,992.94 | 51,306.47 |
| set | stable | 10,000 | insert-new-one | 1 / keys | 1 | 363,028 | 276,927 | 363,028 | 276,927 |
| set | stable | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 135,770,659 | 135,682,550 | 13,577.07 | 13,568.25 |
| set | stable | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 266,573,288 | 265,712,278 | 26,657.33 | 26,571.23 |
| set | stable | 10,000 | is-empty | 1 / call | 1 | 94,569 | 9,894 | 94,569 | 9,894 |
| set | stable | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 147,948 | 63,388 | 4,623.38 | 1,980.88 |
| set | stable | 10,000 | iter-full | 10,000 / keys | 1 | 7,213,179 | 7,128,619 | 721.32 | 712.86 |
| set | stable | 10,000 | iter-prefix-32 | 32 / keys | 1 | 216,593 | 132,033 | 6,768.53 | 4,126.03 |
| set | stable | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 177,294 | 92,734 | 5,540.44 | 2,897.94 |
| set | stable | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 7,545,512 | 7,460,952 | 754.55 | 746.10 |
| set | stable | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 167,822 | 83,262 | 5,244.44 | 2,601.94 |
| set | stable | 10,000 | last | 1 / call | 1 | 151,434 | 66,874 | 151,434 | 66,874 |
| set | stable | 10,000 | len | 1 / call | 1 | 94,578 | 9,903 | 94,578 | 9,903 |
| set | stable | 10,000 | new-empty | 1 / call | 1 | 408,104 | 320,505 | 408,104 | 320,505 |
| set | stable | 10,000 | pop-first-32 | 32 / keys | 1 | 3,022,368 | 2,936,267 | 94,449 | 91,758.34 |
| set | stable | 10,000 | pop-last-32 | 32 / keys | 1 | 3,113,978 | 3,027,877 | 97,311.81 | 94,621.16 |
| set | stable | 10,000 | populate | 10,000 / entry | 20 | 253,387,493 | 251,668,783 | 25,338.75 | 25,166.88 |
| set | stable | 10,000 | range-empty | 1 / call | 1 | 126,501 | 41,941 | 126,501 | 41,941 |
| set | stable | 10,000 | range-middle-32 | 32 / keys | 1 | 147,663 | 63,103 | 4,614.47 | 1,971.97 |
| set | stable | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 172,495 | 87,663 | 5,390.47 | 2,739.47 |
| set | stable | 10,000 | read-page-middle-32 | 32 / keys | 1 | 146,958 | 62,126 | 4,592.44 | 1,941.44 |
| set | stable | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 172,066 | 87,234 | 5,377.06 | 2,726.06 |
| set | stable | 10,000 | read-page-zero | 1 / call | 1 | 91,033 | 6,358 | 91,033 | 6,358 |
| set | stable | 10,000 | remove-miss-32 | 32 / keys | 1 | 1,495,922 | 1,409,955 | 46,747.56 | 44,061.09 |
| set | stable | 10,000 | remove-present-32 | 32 / keys | 1 | 3,023,863 | 2,937,896 | 94,495.72 | 91,809.25 |
| set | stable | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 504,617,279 | 503,756,269 | 50,461.73 | 50,375.63 |
| set | stable | 10,000 | take-miss-32 | 32 / keys | 1 | 1,495,494 | 1,409,527 | 46,734.19 | 44,047.72 |
| set | stable | 10,000 | take-present-32 | 32 / keys | 1 | 3,032,467 | 2,946,500 | 94,764.59 | 92,078.12 |
| set | stable | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 1,225,264 | 1,139,163 | 38,289.50 | 35,598.84 |
| set | stable | 10,000 | try-extend-new-32 | 32 / keys | 1 | 1,720,682 | 1,634,581 | 53,771.31 | 51,080.66 |
| set | stable | 10,000 | try-fold-full | 10,000 / keys | 1 | 14,842,955 | 14,758,395 | 1,484.30 | 1,475.84 |
| set | stable | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 215,790 | 131,230 | 6,743.44 | 4,100.94 |
| set | stable | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 166,663 | 82,103 | 5,208.22 | 2,565.72 |
| set | stable | 10,000 | union-half-overlap | 10,000 / keys | 1 | 413,605,004 | 413,516,895 | 41,360.50 | 41,351.69 |
| set | stable | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 531,934,200 | 530,212,180 | 26,596.71 | 26,510.61 |
| set | stable | 100,000 | all-false-first | 1 / keys | 1 | 204,802 | 120,242 | 204,802 | 120,242 |
| set | stable | 100,000 | all-true-full | 100,000 / keys | 1 | 69,142,123 | 69,057,563 | 691.42 | 690.58 |
| set | stable | 100,000 | any-first | 1 / keys | 1 | 204,784 | 120,224 | 204,784 | 120,224 |
| set | stable | 100,000 | any-miss | 100,000 / keys | 1 | 69,142,103 | 69,057,543 | 691.42 | 690.58 |
| set | stable | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 2,181,453,919 | 2,173,016,021 | 21,814.54 | 21,730.16 |
| set | stable | 100,000 | clear-prefix-32 | 32 / keys | 1 | 1,395,621 | 1,309,520 | 43,613.16 | 40,922.50 |
| set | stable | 100,000 | clear-zero | 1 / call | 1 | 92,866 | 7,152 | 92,866 | 7,152 |
| set | stable | 100,000 | contains-hit-32 | 32 / keys | 1 | 815,688 | 730,726 | 25,490.25 | 22,835.19 |
| set | stable | 100,000 | contains-miss-32 | 32 / keys | 1 | 735,424 | 650,462 | 22,982 | 20,326.94 |
| set | stable | 100,000 | copied-full | 100,000 / keys | 1 | 2,797,792,668 | 2,797,704,663 | 27,977.93 | 27,977.05 |
| set | stable | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 2,839,311,809 | 2,830,873,911 | 28,393.12 | 28,308.74 |
| set | stable | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 1,475,655,557 | 1,475,567,448 | 14,756.56 | 14,755.67 |
| set | stable | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 2,766,303,539 | 2,757,865,641 | 27,663.04 | 27,578.66 |
| set | stable | 100,000 | extend-existing-32 | 32 / keys | 1 | 1,399,620 | 1,313,519 | 43,738.12 | 41,047.47 |
| set | stable | 100,000 | extend-new-32 | 32 / keys | 1 | 1,889,760 | 1,803,659 | 59,055 | 56,364.34 |
| set | stable | 100,000 | find-first | 1 / keys | 1 | 204,750 | 120,190 | 204,750 | 120,190 |
| set | stable | 100,000 | find-last | 100,000 / keys | 1 | 68,941,984 | 68,857,424 | 689.42 | 688.57 |
| set | stable | 100,000 | find-miss | 100,000 / keys | 1 | 68,942,072 | 68,857,512 | 689.42 | 688.58 |
| set | stable | 100,000 | first | 1 / call | 1 | 205,132 | 120,572 | 205,132 | 120,572 |
| set | stable | 100,000 | fold-full | 100,000 / keys | 1 | 68,841,287 | 68,756,727 | 688.41 | 687.57 |
| set | stable | 100,000 | for-each-full | 100,000 / keys | 1 | 69,441,378 | 69,356,818 | 694.41 | 693.57 |
| set | stable | 100,000 | from-iter-full | 100,000 / keys | 1 | 2,705,608,209 | 2,705,520,209 | 27,056.08 | 27,055.20 |
| set | stable | 100,000 | get-hit-32 | 32 / keys | 1 | 815,657 | 730,695 | 25,489.28 | 22,834.22 |
| set | stable | 100,000 | get-miss-32 | 32 / keys | 1 | 734,689 | 649,727 | 22,959.03 | 20,303.97 |
| set | stable | 100,000 | insert-existing-32 | 32 / keys | 1 | 1,403,054 | 1,317,087 | 43,845.44 | 41,158.97 |
| set | stable | 100,000 | insert-new-32 | 32 / keys | 1 | 1,893,770 | 1,807,803 | 59,180.31 | 56,493.84 |
| set | stable | 100,000 | insert-new-one | 1 / keys | 1 | 363,132 | 277,031 | 363,132 | 277,031 |
| set | stable | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 1,475,251,910 | 1,475,163,801 | 14,752.52 | 14,751.64 |
| set | stable | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 2,770,848,574 | 2,762,410,676 | 27,708.49 | 27,624.11 |
| set | stable | 100,000 | is-empty | 1 / call | 1 | 94,569 | 9,894 | 94,569 | 9,894 |
| set | stable | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 144,960 | 60,400 | 4,530 | 1,887.50 |
| set | stable | 100,000 | iter-full | 100,000 / keys | 1 | 70,041,964 | 69,957,404 | 700.42 | 699.57 |
| set | stable | 100,000 | iter-prefix-32 | 32 / keys | 1 | 220,194 | 135,634 | 6,881.06 | 4,238.56 |
| set | stable | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 186,890 | 102,330 | 5,840.31 | 3,197.81 |
| set | stable | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 73,356,586 | 73,272,026 | 733.57 | 732.72 |
| set | stable | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 189,995 | 105,435 | 5,937.34 | 3,294.84 |
| set | stable | 100,000 | last | 1 / call | 1 | 170,231 | 85,671 | 170,231 | 85,671 |
| set | stable | 100,000 | len | 1 / call | 1 | 94,578 | 9,903 | 94,578 | 9,903 |
| set | stable | 100,000 | new-empty | 1 / call | 1 | 408,104 | 320,505 | 408,104 | 320,505 |
| set | stable | 100,000 | pop-first-32 | 32 / keys | 1 | 3,224,437 | 3,138,336 | 100,763.66 | 98,073 |
| set | stable | 100,000 | pop-last-32 | 32 / keys | 1 | 3,756,539 | 3,670,438 | 117,391.84 | 114,701.19 |
| set | stable | 100,000 | populate | 100,000 / entry | 196 | 3,760,484,825 | 3,743,641,037 | 37,604.85 | 37,436.41 |
| set | stable | 100,000 | range-empty | 1 / call | 1 | 126,169 | 41,609 | 126,169 | 41,609 |
| set | stable | 100,000 | range-middle-32 | 32 / keys | 1 | 151,955 | 67,395 | 4,748.59 | 2,106.09 |
| set | stable | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 200,471 | 115,639 | 6,264.72 | 3,613.72 |
| set | stable | 100,000 | read-page-middle-32 | 32 / keys | 1 | 151,222 | 66,390 | 4,725.69 | 2,074.69 |
| set | stable | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 199,755 | 114,923 | 6,242.34 | 3,591.34 |
| set | stable | 100,000 | read-page-zero | 1 / call | 1 | 91,033 | 6,358 | 91,033 | 6,358 |
| set | stable | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,475,218 | 1,389,251 | 46,100.56 | 43,414.09 |
| set | stable | 100,000 | remove-present-32 | 32 / keys | 1 | 3,230,455 | 3,144,488 | 100,951.72 | 98,265.25 |
| set | stable | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 5,672,970,598 | 5,664,532,700 | 56,729.71 | 56,645.33 |
| set | stable | 100,000 | take-miss-32 | 32 / keys | 1 | 1,474,790 | 1,388,823 | 46,087.19 | 43,400.72 |
| set | stable | 100,000 | take-present-32 | 32 / keys | 1 | 3,239,043 | 3,153,076 | 101,220.09 | 98,533.62 |
| set | stable | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 1,398,361 | 1,312,260 | 43,698.78 | 41,008.12 |
| set | stable | 100,000 | try-extend-new-32 | 32 / keys | 1 | 1,889,473 | 1,803,372 | 59,046.03 | 56,355.38 |
| set | stable | 100,000 | try-fold-full | 100,000 / keys | 1 | 146,341,740 | 146,257,180 | 1,463.42 | 1,462.57 |
| set | stable | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 219,391 | 134,831 | 6,855.97 | 4,213.47 |
| set | stable | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 188,836 | 104,276 | 5,901.12 | 3,258.62 |
| set | stable | 100,000 | union-half-overlap | 100,000 / keys | 1 | 4,378,314,195 | 4,378,226,086 | 43,783.14 | 43,782.26 |
| set | stable | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 5,494,039,038 | 5,477,163,242 | 27,470.20 | 27,385.82 |

## Committed memory

Median before → after (net change) for each case. Full counters, all IC capacities and the median of each trial's maximum observed committed snapshot are in the memory CSVs. Missing counters remain unavailable.

| Collection | Placement | Size | Case | Wasm capacity bytes | Stable capacity bytes | Allocated block bytes |
|---|---|---:|---|---:|---:|---:|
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
| map | retained | 10,000 | all_false_first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | all_true_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | any_first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | any_miss_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | clear_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 20,224 (-730,624) |
| map | retained | 10,000 | clear_budget32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 749,312 (-1,536) |
| map | retained | 10,000 | collect_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | copied | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 750,848 → 1,751,296 (1,000,448) |
| map | retained | 10,000 | copy_into_all_bounded1024 | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 751,360 → 1,751,296 (999,936) |
| map | retained | 10,000 | cursor_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | cursor_values_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | extend_existing32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | extend_new32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 753,920 (3,072) |
| map | retained | 10,000 | filter_map_half | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 750,848 → 1,251,584 (500,736) |
| map | retained | 10,000 | filter_map_into_all_bounded1024 | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 751,360 → 1,251,584 (500,224) |
| map | retained | 10,000 | find_first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | find_last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | find_middle | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | find_miss_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | fold | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | for_each | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | from_iter | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 750,848 → 1,747,200 (996,352) |
| map | retained | 10,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | iter_from_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | iter_rev_from_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | iter_rev_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | iter_rev_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | keys_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | keys_range_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | keys_range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | keys_rev_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | keys_rev_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | keys_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | new | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 751,360 (512) |
| map | retained | 10,000 | pop_first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | pop_last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,712 → 750,848 (731,136) |
| map | retained | 10,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | range_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | read_keys_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | read_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | read_page_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | read_page_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | retain_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 445,184 (-305,664) |
| map | retained | 10,000 | retain_budget32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | reverse_cursor_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | reverse_cursor_values_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | reverse_keys_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | reverse_try_next_key_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | reverse_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | reverse_values_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | take_entry_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | take_entry_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | try_extend_new32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 753,920 (3,072) |
| map | retained | 10,000 | try_fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | try_fold_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | try_next_key_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | values_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | values_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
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
| map | stable | 10,000 | all_false_first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | all_true_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | any_first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | any_miss_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | clear_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 20,224 (-730,624) |
| map | stable | 10,000 | clear_budget32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 749,312 (-1,536) |
| map | stable | 10,000 | collect_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | copied | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 750,848 → 1,751,296 (1,000,448) |
| map | stable | 10,000 | copy_into_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 751,360 → 1,751,296 (999,936) |
| map | stable | 10,000 | cursor_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | cursor_values_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | extend_existing32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | extend_new32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 753,920 (3,072) |
| map | stable | 10,000 | filter_map_half | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 750,848 → 1,251,584 (500,736) |
| map | stable | 10,000 | filter_map_into_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 751,360 → 1,251,584 (500,224) |
| map | stable | 10,000 | find_first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | find_last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | find_middle | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | find_miss_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | fold | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | for_each | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | from_iter | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 750,848 → 1,747,200 (996,352) |
| map | stable | 10,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | iter_from_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | iter_rev_from_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | iter_rev_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | iter_rev_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | keys_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | keys_range_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | keys_range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | keys_rev_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | keys_rev_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | keys_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | new | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 751,360 (512) |
| map | stable | 10,000 | pop_first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | pop_last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 750,848 (731,136) |
| map | stable | 10,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | range_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | read_keys_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | read_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | read_page_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | read_page_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | retain_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 445,184 (-305,664) |
| map | stable | 10,000 | retain_budget32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | reverse_cursor_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | reverse_cursor_values_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | reverse_keys_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | reverse_try_next_key_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | reverse_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | reverse_values_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | take_entry_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | take_entry_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | try_extend_new32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 753,920 (3,072) |
| map | stable | 10,000 | try_fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | try_fold_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | try_next_key_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | values_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | values_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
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
| node-store | retained | 10,000 | contains-batch | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | contains-missing | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | retained | 10,000 | contains-single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | edit-batch | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | edit-single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | get-batch | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | get-missing | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | retained | 10,000 | get-single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | ids-full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | ids-try-next | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | insert-batch | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,023,232 (3,072) |
| node-store | retained | 10,000 | insert-single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,021,696 (1,536) |
| node-store | retained | 10,000 | is-empty | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | iter-from-after-last | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | iter-from-middle | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | iter-full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | iter-ids-full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | iter-try-next | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | iter-try-next-id | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | len | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | populate | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 20,224 → 1,020,160 (999,936) |
| node-store | retained | 10,000 | remove-batch | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 960,256 (-59,904) |
| node-store | retained | 10,000 | remove-missing | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | retained | 10,000 | remove-single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,014,528 (-5,632) |
| node-store | retained | 10,000 | scan-after-last | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | scan-after-removed | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | retained | 10,000 | scan-middle | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | scan-pages-256 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | scan-pages-32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | scan-prefix | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | scan-zero | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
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
| node-store | stable | 10,000 | contains-batch | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | contains-missing | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | stable | 10,000 | contains-single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | edit-batch | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | edit-single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | get-batch | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | get-missing | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | stable | 10,000 | get-single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | ids-full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | ids-try-next | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | insert-batch | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,023,232 (3,072) |
| node-store | stable | 10,000 | insert-single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,021,696 (1,536) |
| node-store | stable | 10,000 | is-empty | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | iter-from-after-last | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | iter-from-middle | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | iter-full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | iter-ids-full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | iter-try-next | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | iter-try-next-id | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 20,224 → 1,020,160 (999,936) |
| node-store | stable | 10,000 | remove-batch | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 960,256 (-59,904) |
| node-store | stable | 10,000 | remove-missing | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | stable | 10,000 | remove-single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,014,528 (-5,632) |
| node-store | stable | 10,000 | scan-after-last | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | scan-after-removed | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | stable | 10,000 | scan-middle | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | scan-pages-256 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | scan-pages-32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | scan-prefix | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | scan-zero | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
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
| set | retained | 100 | all-false-first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | all-true-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | any-first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | any-miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | clear-full-bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 20,480 (-9,216) |
| set | retained | 100 | clear-prefix-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 28,672 (-1,024) |
| set | retained | 100 | clear-zero | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | contains-hit-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | contains-miss-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | copied-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 40,704 (11,008) |
| set | retained | 100 | copy-into-full-bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 30,208 → 40,704 (10,496) |
| set | retained | 100 | difference-half-overlap | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 40,192 → 48,128 (7,936) |
| set | retained | 100 | difference-into-half-overlap-bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 40,704 → 48,128 (7,424) |
| set | retained | 100 | extend-existing-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | extend-new-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 31,744 (2,048) |
| set | retained | 100 | find-first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | find-last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | find-miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | fold-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | for-each-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | from-iter-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 40,704 (11,008) |
| set | retained | 100 | get-hit-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | get-miss-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | insert-existing-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | insert-new-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 31,744 (2,048) |
| set | retained | 100 | insert-new-one | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | intersection-half-overlap | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 40,192 → 48,128 (7,936) |
| set | retained | 100 | intersection-into-half-overlap-bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 40,704 → 48,128 (7,424) |
| set | retained | 100 | is-empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | iter-from-75pct-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | iter-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | iter-prefix-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | iter-reverse-from-75pct-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | iter-reverse-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | iter-reverse-prefix-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | new-empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 30,208 (512) |
| set | retained | 100 | pop-first-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 28,672 (-1,024) |
| set | retained | 100 | pop-last-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 27,648 (-2,048) |
| set | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 20,224 → 29,696 (9,472) |
| set | retained | 100 | range-empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | range-middle-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | range-reverse-middle-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | read-page-middle-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | read-page-reverse-middle-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | read-page-zero | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | remove-miss-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | remove-present-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 28,672 (-1,024) |
| set | retained | 100 | retain-even-full-bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 27,648 (-2,048) |
| set | retained | 100 | take-miss-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | take-present-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 28,672 (-1,024) |
| set | retained | 100 | try-extend-existing-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | try-extend-new-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 31,744 (2,048) |
| set | retained | 100 | try-fold-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | try-next-prefix-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | try-next-reverse-prefix-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | union-half-overlap | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 40,192 → 54,272 (14,080) |
| set | retained | 100 | union-half-overlap-bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 40,704 → 54,272 (13,568) |
| set | retained | 10,000 | all-false-first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | all-true-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | any-first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | any-miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | clear-full-bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 20,480 (-471,040) |
| set | retained | 10,000 | clear-prefix-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 489,472 (-2,048) |
| set | retained | 10,000 | clear-zero | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | contains-hit-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | contains-miss-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | copied-full | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 491,520 → 1,172,224 (680,704) |
| set | retained | 10,000 | copy-into-full-bounded | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 492,032 → 1,172,224 (680,192) |
| set | retained | 10,000 | difference-half-overlap | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,171,712 → 1,512,448 (340,736) |
| set | retained | 10,000 | difference-into-half-overlap-bounded | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,172,224 → 1,512,448 (340,224) |
| set | retained | 10,000 | extend-existing-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | extend-new-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 493,568 (2,048) |
| set | retained | 10,000 | find-first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | find-last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | find-miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | fold-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | for-each-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | from-iter-full | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 491,520 → 1,172,224 (680,704) |
| set | retained | 10,000 | get-hit-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | get-miss-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | insert-existing-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | insert-new-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 493,568 (2,048) |
| set | retained | 10,000 | insert-new-one | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | intersection-half-overlap | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,171,712 → 1,512,448 (340,736) |
| set | retained | 10,000 | intersection-into-half-overlap-bounded | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,172,224 → 1,512,448 (340,224) |
| set | retained | 10,000 | is-empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | iter-from-75pct-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | iter-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | iter-prefix-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | iter-reverse-from-75pct-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | iter-reverse-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | iter-reverse-prefix-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | new-empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 492,032 (512) |
| set | retained | 10,000 | pop-first-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 489,472 (-2,048) |
| set | retained | 10,000 | pop-last-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 490,496 (-1,024) |
| set | retained | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 20,224 → 491,520 (471,296) |
| set | retained | 10,000 | range-empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | range-middle-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | range-reverse-middle-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | read-page-middle-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | read-page-reverse-middle-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | read-page-zero | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | remove-miss-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | remove-present-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 489,472 (-2,048) |
| set | retained | 10,000 | retain-even-full-bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 307,200 (-184,320) |
| set | retained | 10,000 | take-miss-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | take-present-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 489,472 (-2,048) |
| set | retained | 10,000 | try-extend-existing-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | try-extend-new-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 493,568 (2,048) |
| set | retained | 10,000 | try-fold-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | try-next-prefix-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | try-next-reverse-prefix-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | union-half-overlap | 19,202,048 → 20,250,624 (1,048,576) | 65,536 → 65,536 (0) | 1,171,712 → 2,193,408 (1,021,696) |
| set | retained | 10,000 | union-half-overlap-bounded | 19,202,048 → 20,250,624 (1,048,576) | 65,536 → 65,536 (0) | 1,172,224 → 2,193,408 (1,021,184) |
| set | retained | 100,000 | all-false-first | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | all-true-full | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | any-first | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | any-miss | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | clear-full-bounded | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 20,480 (-4,725,760) |
| set | retained | 100,000 | clear-prefix-32 | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,745,216 (-1,024) |
| set | retained | 100,000 | clear-zero | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | contains-hit-32 | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | contains-miss-32 | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | copied-full | 22,347,776 → 29,687,808 (7,340,032) | 65,536 → 65,536 (0) | 4,746,240 → 11,543,296 (6,797,056) |
| set | retained | 100,000 | copy-into-full-bounded | 22,347,776 → 29,687,808 (7,340,032) | 65,536 → 65,536 (0) | 4,746,752 → 11,543,296 (6,796,544) |
| set | retained | 100,000 | difference-half-overlap | 29,687,808 → 32,833,536 (3,145,728) | 65,536 → 65,536 (0) | 11,542,784 → 14,943,232 (3,400,448) |
| set | retained | 100,000 | difference-into-half-overlap-bounded | 29,687,808 → 32,833,536 (3,145,728) | 65,536 → 65,536 (0) | 11,543,296 → 14,943,232 (3,399,936) |
| set | retained | 100,000 | extend-existing-32 | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | extend-new-32 | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,748,288 (2,048) |
| set | retained | 100,000 | find-first | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | find-last | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | find-miss | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | first | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | fold-full | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | for-each-full | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | from-iter-full | 22,347,776 → 29,687,808 (7,340,032) | 65,536 → 65,536 (0) | 4,746,240 → 11,543,296 (6,797,056) |
| set | retained | 100,000 | get-hit-32 | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | get-miss-32 | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | insert-existing-32 | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | insert-new-32 | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,748,288 (2,048) |
| set | retained | 100,000 | insert-new-one | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | intersection-half-overlap | 29,687,808 → 32,833,536 (3,145,728) | 65,536 → 65,536 (0) | 11,542,784 → 14,943,232 (3,400,448) |
| set | retained | 100,000 | intersection-into-half-overlap-bounded | 29,687,808 → 32,833,536 (3,145,728) | 65,536 → 65,536 (0) | 11,543,296 → 14,943,232 (3,399,936) |
| set | retained | 100,000 | is-empty | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | iter-from-75pct-32 | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | iter-full | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | iter-prefix-32 | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | iter-reverse-from-75pct-32 | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | iter-reverse-full | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | iter-reverse-prefix-32 | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | last | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | len | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | new-empty | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,752 (512) |
| set | retained | 100,000 | pop-first-32 | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,745,216 (-1,024) |
| set | retained | 100,000 | pop-last-32 | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,745,216 (-1,024) |
| set | retained | 100,000 | populate | 18,153,472 → 22,347,776 (4,194,304) | 65,536 → 65,536 (0) | 20,224 → 4,746,240 (4,726,016) |
| set | retained | 100,000 | range-empty | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | range-middle-32 | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | range-reverse-middle-32 | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | read-page-middle-32 | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | read-page-reverse-middle-32 | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | read-page-zero | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | remove-miss-32 | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | remove-present-32 | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,745,216 (-1,024) |
| set | retained | 100,000 | retain-even-full-bounded | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 2,919,424 (-1,826,816) |
| set | retained | 100,000 | take-miss-32 | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | take-present-32 | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,745,216 (-1,024) |
| set | retained | 100,000 | try-extend-existing-32 | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | try-extend-new-32 | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,748,288 (2,048) |
| set | retained | 100,000 | try-fold-full | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | try-next-prefix-32 | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | try-next-reverse-prefix-32 | 22,347,776 → 22,347,776 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | union-half-overlap | 29,687,808 → 39,124,992 (9,437,184) | 65,536 → 65,536 (0) | 11,542,784 → 21,744,640 (10,201,856) |
| set | retained | 100,000 | union-half-overlap-bounded | 29,687,808 → 39,124,992 (9,437,184) | 65,536 → 65,536 (0) | 11,543,296 → 21,744,640 (10,201,344) |
| set | stable | 100 | all-false-first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | all-true-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | any-first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | any-miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | clear-full-bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 20,480 (-9,216) |
| set | stable | 100 | clear-prefix-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 28,672 (-1,024) |
| set | stable | 100 | clear-zero | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | contains-hit-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | contains-miss-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | copied-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 40,704 (11,008) |
| set | stable | 100 | copy-into-full-bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 30,208 → 40,704 (10,496) |
| set | stable | 100 | difference-half-overlap | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 40,192 → 48,128 (7,936) |
| set | stable | 100 | difference-into-half-overlap-bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 40,704 → 48,128 (7,424) |
| set | stable | 100 | extend-existing-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | extend-new-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 31,744 (2,048) |
| set | stable | 100 | find-first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | find-last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | find-miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | fold-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | for-each-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | from-iter-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 40,704 (11,008) |
| set | stable | 100 | get-hit-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | get-miss-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | insert-existing-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | insert-new-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 31,744 (2,048) |
| set | stable | 100 | insert-new-one | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | intersection-half-overlap | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 40,192 → 48,128 (7,936) |
| set | stable | 100 | intersection-into-half-overlap-bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 40,704 → 48,128 (7,424) |
| set | stable | 100 | is-empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | iter-from-75pct-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | iter-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | iter-prefix-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | iter-reverse-from-75pct-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | iter-reverse-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | iter-reverse-prefix-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | new-empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 30,208 (512) |
| set | stable | 100 | pop-first-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 28,672 (-1,024) |
| set | stable | 100 | pop-last-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 27,648 (-2,048) |
| set | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 20,224 → 29,696 (9,472) |
| set | stable | 100 | range-empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | range-middle-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | range-reverse-middle-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | read-page-middle-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | read-page-reverse-middle-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | read-page-zero | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | remove-miss-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | remove-present-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 28,672 (-1,024) |
| set | stable | 100 | retain-even-full-bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 27,648 (-2,048) |
| set | stable | 100 | take-miss-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | take-present-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 28,672 (-1,024) |
| set | stable | 100 | try-extend-existing-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | try-extend-new-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 31,744 (2,048) |
| set | stable | 100 | try-fold-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | try-next-prefix-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | try-next-reverse-prefix-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | union-half-overlap | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 40,192 → 54,272 (14,080) |
| set | stable | 100 | union-half-overlap-bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 40,704 → 54,272 (13,568) |
| set | stable | 10,000 | all-false-first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | all-true-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | any-first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | any-miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | clear-full-bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 20,480 (-471,040) |
| set | stable | 10,000 | clear-prefix-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 489,472 (-2,048) |
| set | stable | 10,000 | clear-zero | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | contains-hit-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | contains-miss-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | copied-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 491,520 → 1,172,224 (680,704) |
| set | stable | 10,000 | copy-into-full-bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 492,032 → 1,172,224 (680,192) |
| set | stable | 10,000 | difference-half-overlap | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,171,712 → 1,512,448 (340,736) |
| set | stable | 10,000 | difference-into-half-overlap-bounded | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,172,224 → 1,512,448 (340,224) |
| set | stable | 10,000 | extend-existing-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | extend-new-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 493,568 (2,048) |
| set | stable | 10,000 | find-first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | find-last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | find-miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | fold-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | for-each-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | from-iter-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 491,520 → 1,172,224 (680,704) |
| set | stable | 10,000 | get-hit-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | get-miss-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | insert-existing-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | insert-new-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 493,568 (2,048) |
| set | stable | 10,000 | insert-new-one | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | intersection-half-overlap | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,171,712 → 1,512,448 (340,736) |
| set | stable | 10,000 | intersection-into-half-overlap-bounded | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,172,224 → 1,512,448 (340,224) |
| set | stable | 10,000 | is-empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | iter-from-75pct-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | iter-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | iter-prefix-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | iter-reverse-from-75pct-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | iter-reverse-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | iter-reverse-prefix-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | new-empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 492,032 (512) |
| set | stable | 10,000 | pop-first-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 489,472 (-2,048) |
| set | stable | 10,000 | pop-last-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 490,496 (-1,024) |
| set | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 20,224 → 491,520 (471,296) |
| set | stable | 10,000 | range-empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | range-middle-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | range-reverse-middle-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | read-page-middle-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | read-page-reverse-middle-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | read-page-zero | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | remove-miss-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | remove-present-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 489,472 (-2,048) |
| set | stable | 10,000 | retain-even-full-bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 307,200 (-184,320) |
| set | stable | 10,000 | take-miss-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | take-present-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 489,472 (-2,048) |
| set | stable | 10,000 | try-extend-existing-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | try-extend-new-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 493,568 (2,048) |
| set | stable | 10,000 | try-fold-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | try-next-prefix-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | try-next-reverse-prefix-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | union-half-overlap | 18,153,472 → 18,153,472 (0) | 2,424,832 → 3,473,408 (1,048,576) | 1,171,712 → 2,193,408 (1,021,696) |
| set | stable | 10,000 | union-half-overlap-bounded | 18,153,472 → 18,153,472 (0) | 2,424,832 → 3,473,408 (1,048,576) | 1,172,224 → 2,193,408 (1,021,184) |
| set | stable | 100,000 | all-false-first | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | all-true-full | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | any-first | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | any-miss | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | clear-full-bounded | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 20,480 (-4,725,760) |
| set | stable | 100,000 | clear-prefix-32 | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,745,216 (-1,024) |
| set | stable | 100,000 | clear-zero | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | contains-hit-32 | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | contains-miss-32 | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | copied-full | 18,153,472 → 18,153,472 (0) | 5,570,560 → 12,910,592 (7,340,032) | 4,746,240 → 11,543,296 (6,797,056) |
| set | stable | 100,000 | copy-into-full-bounded | 18,153,472 → 18,153,472 (0) | 5,570,560 → 12,910,592 (7,340,032) | 4,746,752 → 11,543,296 (6,796,544) |
| set | stable | 100,000 | difference-half-overlap | 18,153,472 → 18,153,472 (0) | 12,910,592 → 16,056,320 (3,145,728) | 11,542,784 → 14,943,232 (3,400,448) |
| set | stable | 100,000 | difference-into-half-overlap-bounded | 18,153,472 → 18,153,472 (0) | 12,910,592 → 16,056,320 (3,145,728) | 11,543,296 → 14,943,232 (3,399,936) |
| set | stable | 100,000 | extend-existing-32 | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | extend-new-32 | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,748,288 (2,048) |
| set | stable | 100,000 | find-first | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | find-last | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | find-miss | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | first | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | fold-full | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | for-each-full | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | from-iter-full | 18,153,472 → 18,153,472 (0) | 5,570,560 → 12,910,592 (7,340,032) | 4,746,240 → 11,543,296 (6,797,056) |
| set | stable | 100,000 | get-hit-32 | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | get-miss-32 | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | insert-existing-32 | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | insert-new-32 | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,748,288 (2,048) |
| set | stable | 100,000 | insert-new-one | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | intersection-half-overlap | 18,153,472 → 18,153,472 (0) | 12,910,592 → 16,056,320 (3,145,728) | 11,542,784 → 14,943,232 (3,400,448) |
| set | stable | 100,000 | intersection-into-half-overlap-bounded | 18,153,472 → 18,153,472 (0) | 12,910,592 → 16,056,320 (3,145,728) | 11,543,296 → 14,943,232 (3,399,936) |
| set | stable | 100,000 | is-empty | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | iter-from-75pct-32 | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | iter-full | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | iter-prefix-32 | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | iter-reverse-from-75pct-32 | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | iter-reverse-full | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | iter-reverse-prefix-32 | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | last | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | new-empty | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,752 (512) |
| set | stable | 100,000 | pop-first-32 | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,745,216 (-1,024) |
| set | stable | 100,000 | pop-last-32 | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,745,216 (-1,024) |
| set | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 5,570,560 (4,194,304) | 20,224 → 4,746,240 (4,726,016) |
| set | stable | 100,000 | range-empty | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | range-middle-32 | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | range-reverse-middle-32 | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | read-page-middle-32 | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | read-page-reverse-middle-32 | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | read-page-zero | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | remove-miss-32 | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | remove-present-32 | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,745,216 (-1,024) |
| set | stable | 100,000 | retain-even-full-bounded | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 2,919,424 (-1,826,816) |
| set | stable | 100,000 | take-miss-32 | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | take-present-32 | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,745,216 (-1,024) |
| set | stable | 100,000 | try-extend-existing-32 | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | try-extend-new-32 | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,748,288 (2,048) |
| set | stable | 100,000 | try-fold-full | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | try-next-prefix-32 | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | try-next-reverse-prefix-32 | 18,153,472 → 18,153,472 (0) | 5,570,560 → 5,570,560 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | union-half-overlap | 18,153,472 → 18,153,472 (0) | 12,910,592 → 22,347,776 (9,437,184) | 11,542,784 → 21,744,640 (10,201,856) |
| set | stable | 100,000 | union-half-overlap-bounded | 18,153,472 → 18,153,472 (0) | 12,910,592 → 22,347,776 (9,437,184) | 11,543,296 → 21,744,640 (10,201,344) |

## API coverage

Method names identify the public API exercised by each timed workload. A row can cover collaborating methods; it is not an isolated timing for each method in that row. The mandatory source/catalog check passed with scope **explicit subset/custom configuration**: [coverage.json](coverage.json). The exact authoritative method classifications, case catalog and exclusions are archived in [api-coverage.json](api-coverage.json); the checker is [check-api-coverage.py](check-api-coverage.py). These inputs are hash-bound to the raw run's source manifest.

| Method | Timed case(s) |
|---|---|
| `Iterator::collect` | map/collect_seek75_page32 |
| `Iterator::next` | map/iter_from_seek75_page32, map/iter_full, map/iter_prefix32, map/iter_rev_from_seek75_page32, map/iter_rev_full, map/iter_rev_prefix32, map/keys_full, map/keys_prefix32, map/keys_rev_full, map/keys_rev_prefix32, map/values_full, map/values_prefix32 |
| `Iterator::take` | set/iter-prefix-32 |
| `Iterator::try_fold` | map/try_fold_full, map/try_fold_prefix32, set/try-fold-full |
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
| `MapKeys::next` | map/keys_full, map/keys_prefix32, set/iter-prefix-32 |
| `MapKeys::try_next` | map/keys_try_next_seek75_page32, set/try-next-prefix-32 |
| `MapReverseCursor::keys` | map/reverse_cursor_keys_seek75_page32 |
| `MapReverseCursor::next` | map/iter_rev_from_seek75_page32, map/iter_rev_full, map/iter_rev_prefix32 |
| `MapReverseCursor::try_next` | map/reverse_try_next_seek75_page32 |
| `MapReverseCursor::try_next_key` | map/reverse_try_next_key_seek75_page32 |
| `MapReverseCursor::values` | map/reverse_cursor_values_seek75_page32, map/reverse_values_try_next_seek75_page32 |
| `MapReverseKeys::next` | map/keys_rev_full, map/keys_rev_prefix32, set/iter-reverse-prefix-32 |
| `MapReverseKeys::try_next` | map/reverse_keys_try_next_seek75_page32, set/try-next-reverse-prefix-32 |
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
| `Set::all` | set/all-false-first, set/all-true-full |
| `Set::any` | set/any-first, set/any-miss |
| `Set::clear` | set/clear-full-bounded, set/clear-prefix-32, set/clear-zero |
| `Set::contains` | set/contains-hit-32, set/contains-miss-32 |
| `Set::copied` | set/copied-full |
| `Set::copy_into` | set/copy-into-full-bounded, set/union-half-overlap-bounded |
| `Set::difference` | set/difference-half-overlap |
| `Set::difference_into` | set/difference-into-half-overlap-bounded |
| `Set::extend` | set/extend-existing-32, set/extend-new-32 |
| `Set::find` | set/find-first, set/find-last, set/find-miss |
| `Set::first` | set/first |
| `Set::fold` | set/fold-full |
| `Set::for_each` | set/for-each-full |
| `Set::from_iter` | set/from-iter-full |
| `Set::get` | set/get-hit-32, set/get-miss-32 |
| `Set::insert` | set/insert-existing-32, set/insert-new-32, set/insert-new-one |
| `Set::intersection` | set/intersection-half-overlap |
| `Set::intersection_into` | set/intersection-into-half-overlap-bounded |
| `Set::is_empty` | set/is-empty |
| `Set::iter` | set/iter-full, set/iter-prefix-32, set/try-fold-full, set/try-next-prefix-32 |
| `Set::iter_from` | set/iter-from-75pct-32 |
| `Set::iter_rev` | set/iter-reverse-full, set/iter-reverse-prefix-32, set/try-next-reverse-prefix-32 |
| `Set::iter_rev_from` | set/iter-reverse-from-75pct-32 |
| `Set::last` | set/last |
| `Set::len` | set/len |
| `Set::new` | set/new-empty |
| `Set::pop_first` | set/pop-first-32 |
| `Set::pop_last` | set/pop-last-32 |
| `Set::range` | set/range-empty, set/range-middle-32 |
| `Set::range_rev` | set/range-reverse-middle-32 |
| `Set::read_page` | set/read-page-middle-32, set/read-page-zero |
| `Set::read_page_rev` | set/read-page-reverse-middle-32 |
| `Set::remove` | set/remove-miss-32, set/remove-present-32 |
| `Set::retain` | set/retain-even-full-bounded |
| `Set::take` | set/take-miss-32, set/take-present-32 |
| `Set::try_extend` | set/try-extend-existing-32, set/try-extend-new-32 |
| `Set::union` | set/union-half-overlap |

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
- Runner: `ce03990df38bb87586fa003e54721f078957ac32d97a2917ade2cd578191182a`.
- PocketIC: `pocket-ic-server 16.0.0`; SHA-256 `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
- Toolchain: `rustc 1.101.0-nightly (7df81381d 2026-10-14) binary: rustc commit-hash: 7df81381d027710708209f36b98d11b1c88f8d2e commit-date: 2026-10-14 host: x86_64-unknown-linux-gnu release: 1.101.0-nightly LLVM version: 23.1.3`.
- Archived raw-file SHA-256: `076d22164fe8dd54cfe445f4a93df11d2b6c5e6be176dca3d61a2c2cd278a10e` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [map-retained](artifacts/map-retained.wasm) | 1,261,459 | `5f5e4f491b3a6107616a7e5d135c46f4d19bccca559bf7e24eff90f6a2d684f2` |
| [map-stable](artifacts/map-stable.wasm) | 1,260,451 | `05ac1a68185cf77dbbfe3ad046c00523cdb1d6fb2e0942d2247da030ae691093` |
| [node-store-retained](artifacts/node-store-retained.wasm) | 1,092,293 | `48f9b8a538476eaf0cbadf3974b684d23af892659b707ed8d03dbac3235029cd` |
| [node-store-stable](artifacts/node-store-stable.wasm) | 1,092,348 | `6e3ffd4e07d079f51ebc7016686f788368002e8b2eb05913b8e8462fbfeb5611` |
| [set-retained](artifacts/set-retained.wasm) | 1,185,429 | `d595b0faeeba39ca3fe366e681a8e9322ab6ea3b82c5f1bba9244ddd2592d7ba` |
| [set-stable](artifacts/set-stable.wasm) | 1,185,501 | `80da1eff7630941ac09d1a94dd08410d81a5b8debd3947844451d143d2b78aa5` |
