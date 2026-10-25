# cdk-rsx collection API benchmark — 2026-10-17 11:27:11 UTC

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
| hash-map | retained | 100 | all_false | 1 / calls | 1 | 108,866 | 23,592 | 108,866 | 23,592 |
| hash-map | retained | 100 | all_true | 1 / calls | 1 | 323,327 | 238,053 | 323,327 | 238,053 |
| hash-map | retained | 100 | any_false | 1 / calls | 1 | 323,379 | 238,105 | 323,379 | 238,105 |
| hash-map | retained | 100 | any_true | 1 / calls | 1 | 115,448 | 30,174 | 115,448 | 30,174 |
| hash-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 529,730 | 443,968 | 5,297.30 | 4,439.68 |
| hash-map | retained | 100 | clear_step32 | 32 / entries | 1 | 238,452 | 152,690 | 7,451.62 | 4,771.56 |
| hash-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 99,018 | 13,744 | 99,018 | 13,744 |
| hash-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 178,870 | 93,596 | 178,870 | 93,596 |
| hash-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 322,454 | 237,180 | 3,224.54 | 2,371.80 |
| hash-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 323,952 | 238,678 | 3,239.52 | 2,386.78 |
| hash-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 191,118 | 105,356 | 191,118 | 105,356 |
| hash-map | retained | 100 | edit_miss_single | 1 / calls | 1 | 182,139 | 96,377 | 182,139 | 96,377 |
| hash-map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 843,153 | 757,536 | 26,348.53 | 23,673 |
| hash-map | retained | 100 | find_hit | 1 / calls | 1 | 116,654 | 31,380 | 116,654 | 31,380 |
| hash-map | retained | 100 | find_miss | 1 / calls | 1 | 322,704 | 237,430 | 322,704 | 237,430 |
| hash-map | retained | 100 | fold_full | 100 / entries | 1 | 332,246 | 246,972 | 3,322.46 | 2,469.72 |
| hash-map | retained | 100 | for_each_full | 100 / entries | 1 | 325,000 | 239,726 | 3,250 | 2,397.26 |
| hash-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 263,031 | 177,788 | 8,219.72 | 5,555.88 |
| hash-map | retained | 100 | get_hit_single | 1 / calls | 1 | 99,092 | 13,818 | 99,092 | 13,818 |
| hash-map | retained | 100 | get_key_value_hit | 1 / calls | 1 | 100,125 | 14,851 | 100,125 | 14,851 |
| hash-map | retained | 100 | get_key_value_miss | 1 / calls | 1 | 179,490 | 94,216 | 179,490 | 94,216 |
| hash-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 263,511 | 178,268 | 8,234.72 | 5,570.88 |
| hash-map | retained | 100 | get_miss_single | 1 / calls | 1 | 178,923 | 93,649 | 178,923 | 93,649 |
| hash-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 190,134 | 104,372 | 190,134 | 104,372 |
| hash-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 888,965 | 803,234 | 27,780.16 | 25,101.06 |
| hash-map | retained | 100 | insert_new_single | 1 / calls | 1 | 352,542 | 266,780 | 352,542 | 266,780 |
| hash-map | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 192,908 | 107,146 | 192,908 | 107,146 |
| hash-map | retained | 100 | is_empty | 1 / calls | 1 | 95,095 | 10,205 | 95,095 | 10,205 |
| hash-map | retained | 100 | iter_full | 100 / entries | 1 | 324,773 | 239,499 | 3,247.73 | 2,394.99 |
| hash-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 174,803 | 89,410 | 5,462.59 | 2,794.06 |
| hash-map | retained | 100 | keys_full | 100 / entries | 1 | 323,193 | 237,919 | 3,231.93 | 2,379.19 |
| hash-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 322,276 | 237,002 | 3,222.76 | 2,370.02 |
| hash-map | retained | 100 | len | 1 / calls | 1 | 95,102 | 10,212 | 95,102 | 10,212 |
| hash-map | retained | 100 | new_empty | 1 / calls | 1 | 242,719 | 155,456 | 242,719 | 155,456 |
| hash-map | retained | 100 | populate | 100 / entry | 1 | 2,702,207 | 2,616,499 | 27,022.07 | 26,164.99 |
| hash-map | retained | 100 | put_existing_single | 1 / calls | 1 | 189,420 | 103,658 | 189,420 | 103,658 |
| hash-map | retained | 100 | put_new_single | 1 / calls | 1 | 351,828 | 266,066 | 351,828 | 266,066 |
| hash-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 190,559 | 104,797 | 190,559 | 104,797 |
| hash-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 182,030 | 96,268 | 182,030 | 96,268 |
| hash-map | retained | 100 | replace_hit_single | 1 / calls | 1 | 191,081 | 105,319 | 191,081 | 105,319 |
| hash-map | retained | 100 | replace_miss_single | 1 / calls | 1 | 182,163 | 96,401 | 182,163 | 96,401 |
| hash-map | retained | 100 | storage | 1 / calls | 1 | 94,271 | 9,381 | 94,271 | 9,381 |
| hash-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 190,129 | 104,367 | 190,129 | 104,367 |
| hash-map | retained | 100 | swap_new_single | 1 / calls | 1 | 352,533 | 266,771 | 352,533 | 266,771 |
| hash-map | retained | 100 | take_hit_single | 1 / calls | 1 | 190,519 | 104,757 | 190,519 | 104,757 |
| hash-map | retained | 100 | take_miss_single | 1 / calls | 1 | 181,986 | 96,224 | 181,986 | 96,224 |
| hash-map | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 843,063 | 757,446 | 26,345.72 | 23,670.19 |
| hash-map | retained | 100 | try_next_full | 100 / entries | 1 | 324,576 | 239,302 | 3,245.76 | 2,393.02 |
| hash-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 321,946 | 236,672 | 3,219.46 | 2,366.72 |
| hash-map | retained | 100 | upsert_existing_single | 1 / calls | 1 | 190,681 | 104,919 | 190,681 | 104,919 |
| hash-map | retained | 100 | upsert_new_single | 1 / calls | 1 | 353,080 | 267,318 | 353,080 | 267,318 |
| hash-map | retained | 100 | values_full | 100 / entries | 1 | 324,391 | 239,117 | 3,243.91 | 2,391.17 |
| hash-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 323,337 | 238,063 | 3,233.37 | 2,380.63 |
| hash-map | retained | 10,000 | all_false | 1 / calls | 1 | 198,193 | 112,919 | 198,193 | 112,919 |
| hash-map | retained | 10,000 | all_true | 1 / calls | 1 | 11,558,014 | 11,472,740 | 11,558,014 | 11,472,740 |
| hash-map | retained | 10,000 | any_false | 1 / calls | 1 | 11,567,966 | 11,482,692 | 11,567,966 | 11,482,692 |
| hash-map | retained | 10,000 | any_true | 1 / calls | 1 | 7,329,220 | 7,243,946 | 7,329,220 | 7,243,946 |
| hash-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 16,738,299 | 15,880,690 | 1,673.83 | 1,588.07 |
| hash-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 362,533 | 276,771 | 11,329.16 | 8,649.09 |
| hash-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 259,704 | 174,430 | 259,704 | 174,430 |
| hash-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 181,028 | 95,754 | 181,028 | 95,754 |
| hash-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 11,656,468 | 11,571,194 | 1,165.65 | 1,157.12 |
| hash-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 11,806,466 | 11,721,192 | 1,180.65 | 1,172.12 |
| hash-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 439,797 | 354,035 | 439,797 | 354,035 |
| hash-map | retained | 10,000 | edit_miss_single | 1 / calls | 1 | 190,359 | 104,597 | 190,359 | 104,597 |
| hash-map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 2,445,828 | 2,360,066 | 76,432.12 | 73,752.06 |
| hash-map | retained | 10,000 | find_hit | 1 / calls | 1 | 7,324,220 | 7,238,946 | 7,324,220 | 7,238,946 |
| hash-map | retained | 10,000 | find_miss | 1 / calls | 1 | 11,557,271 | 11,471,997 | 11,557,271 | 11,471,997 |
| hash-map | retained | 10,000 | fold_full | 10,000 / entries | 1 | 12,517,213 | 12,431,939 | 1,251.72 | 1,243.19 |
| hash-map | retained | 10,000 | for_each_full | 10,000 / entries | 1 | 11,787,267 | 11,701,993 | 1,178.73 | 1,170.20 |
| hash-map | retained | 10,000 | get_hit_batch32 | 32 / keys | 1 | 861,378 | 776,249 | 26,918.06 | 24,257.78 |
| hash-map | retained | 10,000 | get_hit_single | 1 / calls | 1 | 259,778 | 174,504 | 259,778 | 174,504 |
| hash-map | retained | 10,000 | get_key_value_hit | 1 / calls | 1 | 260,713 | 175,439 | 260,713 | 175,439 |
| hash-map | retained | 10,000 | get_key_value_miss | 1 / calls | 1 | 181,661 | 96,387 | 181,661 | 96,387 |
| hash-map | retained | 10,000 | get_miss_batch32 | 32 / keys | 1 | 965,778 | 880,649 | 30,180.56 | 27,520.28 |
| hash-map | retained | 10,000 | get_miss_single | 1 / calls | 1 | 181,081 | 95,807 | 181,081 | 95,807 |
| hash-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 438,813 | 353,051 | 438,813 | 353,051 |
| hash-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 2,517,975 | 2,432,358 | 78,686.72 | 76,011.19 |
| hash-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 364,800 | 279,038 | 364,800 | 279,038 |
| hash-map | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 364,500 | 278,738 | 364,500 | 278,738 |
| hash-map | retained | 10,000 | is_empty | 1 / calls | 1 | 95,215 | 10,325 | 95,215 | 10,325 |
| hash-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 11,846,440 | 11,761,166 | 1,184.64 | 1,176.12 |
| hash-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 247,646 | 162,128 | 7,738.94 | 5,066.50 |
| hash-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 11,656,760 | 11,571,486 | 1,165.68 | 1,157.15 |
| hash-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 11,606,790 | 11,521,516 | 1,160.68 | 1,152.15 |
| hash-map | retained | 10,000 | len | 1 / calls | 1 | 95,222 | 10,332 | 95,222 | 10,332 |
| hash-map | retained | 10,000 | new_empty | 1 / calls | 1 | 242,719 | 155,456 | 242,719 | 155,456 |
| hash-map | retained | 10,000 | populate | 10,000 / entry | 20 | 270,176,828 | 268,460,150 | 27,017.68 | 26,846.01 |
| hash-map | retained | 10,000 | put_existing_single | 1 / calls | 1 | 438,099 | 352,337 | 438,099 | 352,337 |
| hash-map | retained | 10,000 | put_new_single | 1 / calls | 1 | 364,086 | 278,324 | 364,086 | 278,324 |
| hash-map | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 439,238 | 353,476 | 439,238 | 353,476 |
| hash-map | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 190,250 | 104,488 | 190,250 | 104,488 |
| hash-map | retained | 10,000 | replace_hit_single | 1 / calls | 1 | 439,760 | 353,998 | 439,760 | 353,998 |
| hash-map | retained | 10,000 | replace_miss_single | 1 / calls | 1 | 190,383 | 104,621 | 190,383 | 104,621 |
| hash-map | retained | 10,000 | storage | 1 / calls | 1 | 94,271 | 9,381 | 94,271 | 9,381 |
| hash-map | retained | 10,000 | swap_existing_single | 1 / calls | 1 | 438,808 | 353,046 | 438,808 | 353,046 |
| hash-map | retained | 10,000 | swap_new_single | 1 / calls | 1 | 364,791 | 279,029 | 364,791 | 279,029 |
| hash-map | retained | 10,000 | take_hit_single | 1 / calls | 1 | 439,198 | 353,436 | 439,198 | 353,436 |
| hash-map | retained | 10,000 | take_miss_single | 1 / calls | 1 | 190,206 | 104,444 | 190,206 | 104,444 |
| hash-map | retained | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 2,440,924 | 2,355,162 | 76,278.88 | 73,598.81 |
| hash-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 11,826,443 | 11,741,169 | 1,182.64 | 1,174.12 |
| hash-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 11,606,460 | 11,521,186 | 1,160.65 | 1,152.12 |
| hash-map | retained | 10,000 | upsert_existing_single | 1 / calls | 1 | 439,360 | 353,598 | 439,360 | 353,598 |
| hash-map | retained | 10,000 | upsert_new_single | 1 / calls | 1 | 365,338 | 279,576 | 365,338 | 279,576 |
| hash-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 11,806,458 | 11,721,184 | 1,180.65 | 1,172.12 |
| hash-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 11,746,451 | 11,661,177 | 1,174.65 | 1,166.12 |
| hash-map | retained | 100,000 | all_false | 1 / calls | 1 | 279,978 | 194,704 | 279,978 | 194,704 |
| hash-map | retained | 100,000 | all_true | 1 / calls | 1 | 122,112,578 | 122,027,304 | 122,112,578 | 122,027,304 |
| hash-map | retained | 100,000 | any_false | 1 / calls | 1 | 122,212,530 | 122,127,256 | 122,212,530 | 122,127,256 |
| hash-map | retained | 100,000 | any_true | 1 / calls | 1 | 34,936,687 | 34,851,413 | 34,936,687 | 34,851,413 |
| hash-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 492,013,528 | 483,608,863 | 4,920.14 | 4,836.09 |
| hash-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 536,478 | 450,716 | 16,764.94 | 14,084.88 |
| hash-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 260,068 | 174,794 | 260,068 | 174,794 |
| hash-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 260,702 | 175,428 | 260,702 | 175,428 |
| hash-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 123,111,040 | 123,025,766 | 1,231.11 | 1,230.26 |
| hash-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 124,611,038 | 124,525,764 | 1,246.11 | 1,245.26 |
| hash-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 440,044 | 354,282 | 440,044 | 354,282 |
| hash-map | retained | 100,000 | edit_miss_single | 1 / calls | 1 | 269,082 | 183,320 | 269,082 | 183,320 |
| hash-map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 5,739,702 | 5,653,940 | 179,365.69 | 176,685.62 |
| hash-map | retained | 100,000 | find_hit | 1 / calls | 1 | 34,912,740 | 34,827,466 | 34,912,740 | 34,827,466 |
| hash-map | retained | 100,000 | find_miss | 1 / calls | 1 | 122,111,835 | 122,026,561 | 122,111,835 | 122,026,561 |
| hash-map | retained | 100,000 | fold_full | 100,000 / entries | 1 | 131,711,777 | 131,626,503 | 1,317.12 | 1,316.27 |
| hash-map | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 124,411,831 | 124,326,557 | 1,244.12 | 1,243.27 |
| hash-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 3,107,460 | 3,022,331 | 97,108.12 | 94,447.84 |
| hash-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 260,142 | 174,868 | 260,142 | 174,868 |
| hash-map | retained | 100,000 | get_key_value_hit | 1 / calls | 1 | 261,077 | 175,803 | 261,077 | 175,803 |
| hash-map | retained | 100,000 | get_key_value_miss | 1 / calls | 1 | 261,335 | 176,061 | 261,335 | 176,061 |
| hash-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 3,042,384 | 2,957,255 | 95,074.50 | 92,414.22 |
| hash-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 260,755 | 175,481 | 260,755 | 175,481 |
| hash-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 439,060 | 353,298 | 439,060 | 353,298 |
| hash-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,037,719 | 5,952,102 | 188,678.72 | 186,003.19 |
| hash-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 441,273 | 355,511 | 441,273 | 355,511 |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 439,912 | 354,150 | 439,912 | 354,150 |
| hash-map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,215 | 10,325 | 95,215 | 10,325 |
| hash-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 125,011,004 | 124,925,730 | 1,250.11 | 1,249.26 |
| hash-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 336,406 | 250,888 | 10,512.69 | 7,840.25 |
| hash-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 123,111,324 | 123,026,050 | 1,231.11 | 1,230.26 |
| hash-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 122,611,362 | 122,526,088 | 1,226.11 | 1,225.26 |
| hash-map | retained | 100,000 | len | 1 / calls | 1 | 95,222 | 10,332 | 95,222 | 10,332 |
| hash-map | retained | 100,000 | new_empty | 1 / calls | 1 | 242,719 | 155,456 | 242,719 | 155,456 |
| hash-map | retained | 100,000 | populate | 100,000 / entry | 196 | 5,963,158,822 | 5,946,334,138 | 59,631.59 | 59,463.34 |
| hash-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 438,346 | 352,584 | 438,346 | 352,584 |
| hash-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 440,559 | 354,797 | 440,559 | 354,797 |
| hash-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 439,485 | 353,723 | 439,485 | 353,723 |
| hash-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 268,973 | 183,211 | 268,973 | 183,211 |
| hash-map | retained | 100,000 | replace_hit_single | 1 / calls | 1 | 440,007 | 354,245 | 440,007 | 354,245 |
| hash-map | retained | 100,000 | replace_miss_single | 1 / calls | 1 | 269,106 | 183,344 | 269,106 | 183,344 |
| hash-map | retained | 100,000 | storage | 1 / calls | 1 | 94,271 | 9,381 | 94,271 | 9,381 |
| hash-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 439,055 | 353,293 | 439,055 | 353,293 |
| hash-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 441,264 | 355,502 | 441,264 | 355,502 |
| hash-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 439,445 | 353,683 | 439,445 | 353,683 |
| hash-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 268,929 | 183,167 | 268,929 | 183,167 |
| hash-map | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 5,749,816 | 5,664,054 | 179,681.75 | 177,001.69 |
| hash-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 124,811,007 | 124,725,733 | 1,248.11 | 1,247.26 |
| hash-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 122,611,032 | 122,525,758 | 1,226.11 | 1,225.26 |
| hash-map | retained | 100,000 | upsert_existing_single | 1 / calls | 1 | 439,607 | 353,845 | 439,607 | 353,845 |
| hash-map | retained | 100,000 | upsert_new_single | 1 / calls | 1 | 441,811 | 356,049 | 441,811 | 356,049 |
| hash-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 124,611,022 | 124,525,748 | 1,246.11 | 1,245.26 |
| hash-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 124,011,023 | 123,925,749 | 1,240.11 | 1,239.26 |
| hash-map | stable | 100 | all_false | 1 / calls | 1 | 195,813 | 110,199 | 195,813 | 110,199 |
| hash-map | stable | 100 | all_true | 1 / calls | 1 | 353,757 | 268,143 | 353,757 | 268,143 |
| hash-map | stable | 100 | any_false | 1 / calls | 1 | 353,809 | 268,195 | 353,809 | 268,195 |
| hash-map | stable | 100 | any_true | 1 / calls | 1 | 204,042 | 118,428 | 204,042 | 118,428 |
| hash-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 695,204 | 609,102 | 6,952.04 | 6,091.02 |
| hash-map | stable | 100 | clear_step32 | 32 / entries | 1 | 409,168 | 323,066 | 12,786.50 | 10,095.81 |
| hash-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 186,015 | 100,401 | 186,015 | 100,401 |
| hash-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 185,867 | 100,253 | 185,867 | 100,253 |
| hash-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 352,884 | 267,270 | 3,528.84 | 2,672.70 |
| hash-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 354,382 | 268,768 | 3,543.82 | 2,687.68 |
| hash-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 358,179 | 272,077 | 358,179 | 272,077 |
| hash-map | stable | 100 | edit_miss_single | 1 / calls | 1 | 189,293 | 103,191 | 189,293 | 103,191 |
| hash-map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 952,274 | 866,311 | 29,758.56 | 27,072.22 |
| hash-map | stable | 100 | find_hit | 1 / calls | 1 | 205,248 | 119,634 | 205,248 | 119,634 |
| hash-map | stable | 100 | find_miss | 1 / calls | 1 | 353,134 | 267,520 | 353,134 | 267,520 |
| hash-map | stable | 100 | fold_full | 100 / entries | 1 | 362,676 | 277,062 | 3,626.76 | 2,770.62 |
| hash-map | stable | 100 | for_each_full | 100 / entries | 1 | 355,430 | 269,816 | 3,554.30 | 2,698.16 |
| hash-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 372,105 | 286,516 | 11,628.28 | 8,953.62 |
| hash-map | stable | 100 | get_hit_single | 1 / calls | 1 | 186,093 | 100,479 | 186,093 | 100,479 |
| hash-map | stable | 100 | get_key_value_hit | 1 / calls | 1 | 187,122 | 101,508 | 187,122 | 101,508 |
| hash-map | stable | 100 | get_key_value_miss | 1 / calls | 1 | 186,487 | 100,873 | 186,487 | 100,873 |
| hash-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 372,585 | 286,996 | 11,643.28 | 8,968.62 |
| hash-map | stable | 100 | get_miss_single | 1 / calls | 1 | 185,924 | 100,310 | 185,924 | 100,310 |
| hash-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 357,195 | 271,093 | 357,195 | 271,093 |
| hash-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 990,140 | 904,063 | 30,941.88 | 28,251.97 |
| hash-map | stable | 100 | insert_new_single | 1 / calls | 1 | 359,545 | 273,443 | 359,545 | 273,443 |
| hash-map | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 359,930 | 273,828 | 359,930 | 273,828 |
| hash-map | stable | 100 | is_empty | 1 / calls | 1 | 96,116 | 10,890 | 96,116 | 10,890 |
| hash-map | stable | 100 | iter_full | 100 / entries | 1 | 355,203 | 269,589 | 3,552.03 | 2,695.89 |
| hash-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 269,435 | 183,566 | 8,419.84 | 5,736.44 |
| hash-map | stable | 100 | keys_full | 100 / entries | 1 | 353,623 | 268,009 | 3,536.23 | 2,680.09 |
| hash-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 352,706 | 267,092 | 3,527.06 | 2,670.92 |
| hash-map | stable | 100 | len | 1 / calls | 1 | 96,123 | 10,897 | 96,123 | 10,897 |
| hash-map | stable | 100 | new_empty | 1 / calls | 1 | 400,550 | 312,951 | 400,550 | 312,951 |
| hash-map | stable | 100 | populate | 100 / entry | 1 | 3,005,996 | 2,919,942 | 30,059.96 | 29,199.42 |
| hash-map | stable | 100 | put_existing_single | 1 / calls | 1 | 356,481 | 270,379 | 356,481 | 270,379 |
| hash-map | stable | 100 | put_new_single | 1 / calls | 1 | 358,831 | 272,729 | 358,831 | 272,729 |
| hash-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 357,620 | 271,518 | 357,620 | 271,518 |
| hash-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 189,184 | 103,082 | 189,184 | 103,082 |
| hash-map | stable | 100 | replace_hit_single | 1 / calls | 1 | 358,142 | 272,040 | 358,142 | 272,040 |
| hash-map | stable | 100 | replace_miss_single | 1 / calls | 1 | 189,317 | 103,215 | 189,317 | 103,215 |
| hash-map | stable | 100 | storage | 1 / calls | 1 | 95,292 | 10,066 | 95,292 | 10,066 |
| hash-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 357,190 | 271,088 | 357,190 | 271,088 |
| hash-map | stable | 100 | swap_new_single | 1 / calls | 1 | 359,536 | 273,434 | 359,536 | 273,434 |
| hash-map | stable | 100 | take_hit_single | 1 / calls | 1 | 357,580 | 271,478 | 357,580 | 271,478 |
| hash-map | stable | 100 | take_miss_single | 1 / calls | 1 | 189,140 | 103,038 | 189,140 | 103,038 |
| hash-map | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 952,184 | 866,221 | 29,755.75 | 27,069.41 |
| hash-map | stable | 100 | try_next_full | 100 / entries | 1 | 355,006 | 269,392 | 3,550.06 | 2,693.92 |
| hash-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 352,376 | 266,762 | 3,523.76 | 2,667.62 |
| hash-map | stable | 100 | upsert_existing_single | 1 / calls | 1 | 357,742 | 271,640 | 357,742 | 271,640 |
| hash-map | stable | 100 | upsert_new_single | 1 / calls | 1 | 360,083 | 273,981 | 360,083 | 273,981 |
| hash-map | stable | 100 | values_full | 100 / entries | 1 | 354,821 | 269,207 | 3,548.21 | 2,692.07 |
| hash-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 353,767 | 268,153 | 3,537.67 | 2,681.53 |
| hash-map | stable | 10,000 | all_false | 1 / calls | 1 | 206,535 | 120,934 | 206,535 | 120,934 |
| hash-map | stable | 10,000 | all_true | 1 / calls | 1 | 12,011,094 | 11,925,493 | 12,011,094 | 11,925,493 |
| hash-map | stable | 10,000 | any_false | 1 / calls | 1 | 12,021,046 | 11,935,445 | 12,021,046 | 11,935,445 |
| hash-map | stable | 10,000 | any_true | 1 / calls | 1 | 7,772,678 | 7,687,077 | 7,772,678 | 7,687,077 |
| hash-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 18,506,539 | 17,645,551 | 1,850.65 | 1,764.56 |
| hash-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 529,935 | 443,846 | 16,560.47 | 13,870.19 |
| hash-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 188,571 | 102,971 | 188,571 | 102,971 |
| hash-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 189,895 | 104,295 | 189,895 | 104,295 |
| hash-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 12,109,548 | 12,023,947 | 1,210.95 | 1,202.39 |
| hash-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 12,259,546 | 12,173,945 | 1,225.95 | 1,217.39 |
| hash-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 448,014 | 361,925 | 448,014 | 361,925 |
| hash-map | stable | 10,000 | edit_miss_single | 1 / calls | 1 | 198,669 | 112,580 | 198,669 | 112,580 |
| hash-map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 2,485,945 | 2,399,837 | 77,685.78 | 74,994.91 |
| hash-map | stable | 10,000 | find_hit | 1 / calls | 1 | 7,767,678 | 7,682,077 | 7,767,678 | 7,682,077 |
| hash-map | stable | 10,000 | find_miss | 1 / calls | 1 | 12,010,351 | 11,924,750 | 12,010,351 | 11,924,750 |
| hash-map | stable | 10,000 | fold_full | 10,000 / entries | 1 | 12,970,293 | 12,884,692 | 1,297.03 | 1,288.47 |
| hash-map | stable | 10,000 | for_each_full | 10,000 / entries | 1 | 12,240,347 | 12,154,746 | 1,224.03 | 1,215.47 |
| hash-map | stable | 10,000 | get_hit_batch32 | 32 / keys | 1 | 702,289 | 616,550 | 21,946.53 | 19,267.19 |
| hash-map | stable | 10,000 | get_hit_single | 1 / calls | 1 | 188,422 | 102,821 | 188,422 | 102,821 |
| hash-map | stable | 10,000 | get_key_value_hit | 1 / calls | 1 | 189,580 | 103,980 | 189,580 | 103,980 |
| hash-map | stable | 10,000 | get_key_value_miss | 1 / calls | 1 | 190,528 | 104,928 | 190,528 | 104,928 |
| hash-map | stable | 10,000 | get_miss_batch32 | 32 / keys | 1 | 806,689 | 720,950 | 25,209.03 | 22,529.69 |
| hash-map | stable | 10,000 | get_miss_single | 1 / calls | 1 | 189,725 | 104,124 | 189,725 | 104,124 |
| hash-map | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 447,030 | 360,941 | 447,030 | 360,941 |
| hash-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 2,535,750 | 2,449,523 | 79,242.19 | 76,547.59 |
| hash-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 451,365 | 365,276 | 451,365 | 365,276 |
| hash-map | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 451,097 | 365,008 | 451,097 | 365,008 |
| hash-map | stable | 10,000 | is_empty | 1 / calls | 1 | 96,236 | 11,010 | 96,236 | 11,010 |
| hash-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 12,299,520 | 12,213,919 | 1,229.95 | 1,221.39 |
| hash-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 256,088 | 170,209 | 8,002.75 | 5,319.03 |
| hash-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 12,109,840 | 12,024,239 | 1,210.98 | 1,202.42 |
| hash-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 12,059,870 | 11,974,269 | 1,205.99 | 1,197.43 |
| hash-map | stable | 10,000 | len | 1 / calls | 1 | 96,243 | 11,017 | 96,243 | 11,017 |
| hash-map | stable | 10,000 | new_empty | 1 / calls | 1 | 400,554 | 312,955 | 400,554 | 312,955 |
| hash-map | stable | 10,000 | populate | 10,000 / entry | 20 | 316,074,164 | 314,350,556 | 31,607.42 | 31,435.06 |
| hash-map | stable | 10,000 | put_existing_single | 1 / calls | 1 | 446,316 | 360,227 | 446,316 | 360,227 |
| hash-map | stable | 10,000 | put_new_single | 1 / calls | 1 | 450,651 | 364,562 | 450,651 | 364,562 |
| hash-map | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 447,455 | 361,366 | 447,455 | 361,366 |
| hash-map | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 198,560 | 112,471 | 198,560 | 112,471 |
| hash-map | stable | 10,000 | replace_hit_single | 1 / calls | 1 | 447,977 | 361,888 | 447,977 | 361,888 |
| hash-map | stable | 10,000 | replace_miss_single | 1 / calls | 1 | 198,693 | 112,604 | 198,693 | 112,604 |
| hash-map | stable | 10,000 | storage | 1 / calls | 1 | 95,292 | 10,066 | 95,292 | 10,066 |
| hash-map | stable | 10,000 | swap_existing_single | 1 / calls | 1 | 447,025 | 360,936 | 447,025 | 360,936 |
| hash-map | stable | 10,000 | swap_new_single | 1 / calls | 1 | 451,356 | 365,267 | 451,356 | 365,267 |
| hash-map | stable | 10,000 | take_hit_single | 1 / calls | 1 | 447,415 | 361,326 | 447,415 | 361,326 |
| hash-map | stable | 10,000 | take_miss_single | 1 / calls | 1 | 198,516 | 112,427 | 198,516 | 112,427 |
| hash-map | stable | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 2,485,559 | 2,399,457 | 77,673.72 | 74,983.03 |
| hash-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 12,279,523 | 12,193,922 | 1,227.95 | 1,219.39 |
| hash-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 12,059,540 | 11,973,939 | 1,205.95 | 1,197.39 |
| hash-map | stable | 10,000 | upsert_existing_single | 1 / calls | 1 | 447,577 | 361,488 | 447,577 | 361,488 |
| hash-map | stable | 10,000 | upsert_new_single | 1 / calls | 1 | 451,903 | 365,814 | 451,903 | 365,814 |
| hash-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 12,259,538 | 12,173,937 | 1,225.95 | 1,217.39 |
| hash-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 12,199,531 | 12,113,930 | 1,219.95 | 1,211.39 |
| hash-map | stable | 100,000 | all_false | 1 / calls | 1 | 208,343 | 122,742 | 208,343 | 122,742 |
| hash-map | stable | 100,000 | all_true | 1 / calls | 1 | 129,024,018 | 128,938,417 | 129,024,018 | 128,938,417 |
| hash-map | stable | 100,000 | any_false | 1 / calls | 1 | 129,123,970 | 129,038,369 | 129,123,970 | 129,038,369 |
| hash-map | stable | 100,000 | any_true | 1 / calls | 1 | 36,126,623 | 36,041,037 | 36,126,623 | 36,041,037 |
| hash-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 489,417,145 | 480,979,181 | 4,894.17 | 4,809.79 |
| hash-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 706,538 | 620,449 | 22,079.31 | 19,389.03 |
| hash-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 190,582 | 104,982 | 190,582 | 104,982 |
| hash-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 191,216 | 105,616 | 191,216 | 105,616 |
| hash-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 130,022,480 | 129,936,879 | 1,300.22 | 1,299.37 |
| hash-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 131,522,478 | 131,436,877 | 1,315.22 | 1,314.37 |
| hash-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 449,880 | 363,791 | 449,880 | 363,791 |
| hash-map | stable | 100,000 | edit_miss_single | 1 / calls | 1 | 199,011 | 112,922 | 199,011 | 112,922 |
| hash-map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 5,687,662 | 5,601,554 | 177,739.44 | 175,048.56 |
| hash-map | stable | 100,000 | find_hit | 1 / calls | 1 | 36,102,676 | 36,017,090 | 36,102,676 | 36,017,090 |
| hash-map | stable | 100,000 | find_miss | 1 / calls | 1 | 129,023,275 | 128,937,674 | 129,023,275 | 128,937,674 |
| hash-map | stable | 100,000 | fold_full | 100,000 / entries | 1 | 138,623,217 | 138,537,616 | 1,386.23 | 1,385.38 |
| hash-map | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 131,323,271 | 131,237,670 | 1,313.23 | 1,312.38 |
| hash-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 761,075 | 675,336 | 23,783.59 | 21,104.25 |
| hash-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 190,433 | 104,832 | 190,433 | 104,832 |
| hash-map | stable | 100,000 | get_key_value_hit | 1 / calls | 1 | 191,591 | 105,991 | 191,591 | 105,991 |
| hash-map | stable | 100,000 | get_key_value_miss | 1 / calls | 1 | 191,849 | 106,249 | 191,849 | 106,249 |
| hash-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 615,999 | 530,260 | 19,249.97 | 16,570.62 |
| hash-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 191,046 | 105,445 | 191,046 | 105,445 |
| hash-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 448,896 | 362,807 | 448,896 | 362,807 |
| hash-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 5,973,781 | 5,887,554 | 186,680.66 | 183,986.06 |
| hash-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 450,033 | 363,944 | 450,033 | 363,944 |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 449,761 | 363,672 | 449,761 | 363,672 |
| hash-map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,236 | 11,010 | 96,236 | 11,010 |
| hash-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 131,922,444 | 131,836,843 | 1,319.22 | 1,318.37 |
| hash-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 346,570 | 260,691 | 10,830.31 | 8,146.59 |
| hash-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 130,022,764 | 129,937,163 | 1,300.23 | 1,299.37 |
| hash-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 129,522,802 | 129,437,201 | 1,295.23 | 1,294.37 |
| hash-map | stable | 100,000 | len | 1 / calls | 1 | 96,243 | 11,017 | 96,243 | 11,017 |
| hash-map | stable | 100,000 | new_empty | 1 / calls | 1 | 400,554 | 312,955 | 400,554 | 312,955 |
| hash-map | stable | 100,000 | populate | 100,000 / entry | 196 | 6,595,756,879 | 6,578,863,133 | 65,957.57 | 65,788.63 |
| hash-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 448,182 | 362,093 | 448,182 | 362,093 |
| hash-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 449,319 | 363,230 | 449,319 | 363,230 |
| hash-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 449,321 | 363,232 | 449,321 | 363,232 |
| hash-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 198,902 | 112,813 | 198,902 | 112,813 |
| hash-map | stable | 100,000 | replace_hit_single | 1 / calls | 1 | 449,843 | 363,754 | 449,843 | 363,754 |
| hash-map | stable | 100,000 | replace_miss_single | 1 / calls | 1 | 199,035 | 112,946 | 199,035 | 112,946 |
| hash-map | stable | 100,000 | storage | 1 / calls | 1 | 95,292 | 10,066 | 95,292 | 10,066 |
| hash-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 448,891 | 362,802 | 448,891 | 362,802 |
| hash-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 450,024 | 363,935 | 450,024 | 363,935 |
| hash-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 449,281 | 363,192 | 449,281 | 363,192 |
| hash-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 198,858 | 112,769 | 198,858 | 112,769 |
| hash-map | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 5,688,586 | 5,602,484 | 177,768.31 | 175,077.62 |
| hash-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 131,722,447 | 131,636,846 | 1,317.22 | 1,316.37 |
| hash-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 129,522,472 | 129,436,871 | 1,295.22 | 1,294.37 |
| hash-map | stable | 100,000 | upsert_existing_single | 1 / calls | 1 | 449,443 | 363,354 | 449,443 | 363,354 |
| hash-map | stable | 100,000 | upsert_new_single | 1 / calls | 1 | 450,571 | 364,482 | 450,571 | 364,482 |
| hash-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 131,522,462 | 131,436,861 | 1,315.22 | 1,314.37 |
| hash-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 130,922,463 | 130,836,862 | 1,309.22 | 1,308.37 |
| hash-set | retained | 100 | all_false | 1 / calls | 1 | 108,810 | 23,536 | 108,810 | 23,536 |
| hash-set | retained | 100 | all_true | 1 / calls | 1 | 315,169 | 229,895 | 315,169 | 229,895 |
| hash-set | retained | 100 | any_false | 1 / calls | 1 | 315,211 | 229,937 | 315,211 | 229,937 |
| hash-set | retained | 100 | any_true | 1 / calls | 1 | 115,056 | 29,782 | 115,056 | 29,782 |
| hash-set | retained | 100 | clear_all_bounded | 100 / entries | 1 | 529,782 | 444,020 | 5,297.82 | 4,440.20 |
| hash-set | retained | 100 | clear_step32 | 32 / entries | 1 | 238,504 | 152,742 | 7,453.25 | 4,773.19 |
| hash-set | retained | 100 | contains_hit_batch32 | 32 / keys | 1 | 260,447 | 175,204 | 8,138.97 | 5,475.12 |
| hash-set | retained | 100 | contains_hit_single | 1 / calls | 1 | 99,038 | 13,764 | 99,038 | 13,764 |
| hash-set | retained | 100 | contains_miss_batch32 | 32 / keys | 1 | 261,599 | 176,356 | 8,174.97 | 5,511.12 |
| hash-set | retained | 100 | contains_miss_single | 1 / calls | 1 | 178,890 | 93,616 | 178,890 | 93,616 |
| hash-set | retained | 100 | extend_mixed32 | 32 / entries | 1 | 706,512 | 620,895 | 22,078.50 | 19,402.97 |
| hash-set | retained | 100 | find_hit | 1 / calls | 1 | 115,061 | 29,787 | 115,061 | 29,787 |
| hash-set | retained | 100 | find_miss | 1 / calls | 1 | 315,219 | 229,945 | 315,219 | 229,945 |
| hash-set | retained | 100 | fold_full | 100 / entries | 1 | 314,480 | 229,206 | 3,144.80 | 2,292.06 |
| hash-set | retained | 100 | for_each_full | 100 / entries | 1 | 315,363 | 230,089 | 3,153.63 | 2,300.89 |
| hash-set | retained | 100 | get_hit_single | 1 / calls | 1 | 99,082 | 13,808 | 99,082 | 13,808 |
| hash-set | retained | 100 | get_miss_single | 1 / calls | 1 | 178,908 | 93,634 | 178,908 | 93,634 |
| hash-set | retained | 100 | insert_existing_single | 1 / calls | 1 | 102,174 | 16,412 | 102,174 | 16,412 |
| hash-set | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 873,047 | 787,316 | 27,282.72 | 24,603.62 |
| hash-set | retained | 100 | insert_new_single | 1 / calls | 1 | 352,062 | 266,300 | 352,062 | 266,300 |
| hash-set | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 192,428 | 106,666 | 192,428 | 106,666 |
| hash-set | retained | 100 | is_empty | 1 / calls | 1 | 95,097 | 10,207 | 95,097 | 10,207 |
| hash-set | retained | 100 | iter_full | 100 / entries | 1 | 315,289 | 230,015 | 3,152.89 | 2,300.15 |
| hash-set | retained | 100 | iter_prefix32 | 32 / entries | 1 | 153,757 | 68,504 | 4,804.91 | 2,140.75 |
| hash-set | retained | 100 | len | 1 / calls | 1 | 95,106 | 10,216 | 95,106 | 10,216 |
| hash-set | retained | 100 | new_empty | 1 / calls | 1 | 242,745 | 155,482 | 242,745 | 155,482 |
| hash-set | retained | 100 | populate | 100 / entry | 1 | 2,660,433 | 2,574,702 | 26,604.33 | 25,747.02 |
| hash-set | retained | 100 | remove_hit_single | 1 / calls | 1 | 190,558 | 104,796 | 190,558 | 104,796 |
| hash-set | retained | 100 | remove_miss_single | 1 / calls | 1 | 182,031 | 96,269 | 182,031 | 96,269 |
| hash-set | retained | 100 | storage | 1 / calls | 1 | 94,291 | 9,401 | 94,291 | 9,401 |
| hash-set | retained | 100 | take_hit_single | 1 / calls | 1 | 193,026 | 107,264 | 193,026 | 107,264 |
| hash-set | retained | 100 | take_miss_single | 1 / calls | 1 | 178,129 | 92,367 | 178,129 | 92,367 |
| hash-set | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 706,510 | 620,893 | 22,078.44 | 19,402.91 |
| hash-set | retained | 100 | try_next_full | 100 / entries | 1 | 314,299 | 229,025 | 3,142.99 | 2,290.25 |
| hash-set | retained | 10,000 | all_false | 1 / calls | 1 | 198,004 | 112,730 | 198,004 | 112,730 |
| hash-set | retained | 10,000 | all_true | 1 / calls | 1 | 10,747,700 | 10,662,426 | 10,747,700 | 10,662,426 |
| hash-set | retained | 10,000 | any_false | 1 / calls | 1 | 10,757,642 | 10,672,368 | 10,757,642 | 10,672,368 |
| hash-set | retained | 10,000 | any_true | 1 / calls | 1 | 6,826,690 | 6,741,416 | 6,826,690 | 6,741,416 |
| hash-set | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 16,738,819 | 15,881,210 | 1,673.88 | 1,588.12 |
| hash-set | retained | 10,000 | clear_step32 | 32 / entries | 1 | 362,585 | 276,823 | 11,330.78 | 8,650.72 |
| hash-set | retained | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 858,794 | 773,665 | 26,837.31 | 24,177.03 |
| hash-set | retained | 10,000 | contains_hit_single | 1 / calls | 1 | 259,724 | 174,450 | 259,724 | 174,450 |
| hash-set | retained | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 963,866 | 878,737 | 30,120.81 | 27,460.53 |
| hash-set | retained | 10,000 | contains_miss_single | 1 / calls | 1 | 181,048 | 95,774 | 181,048 | 95,774 |
| hash-set | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 2,274,681 | 2,188,919 | 71,083.78 | 68,403.72 |
| hash-set | retained | 10,000 | find_hit | 1 / calls | 1 | 6,826,695 | 6,741,421 | 6,826,695 | 6,741,421 |
| hash-set | retained | 10,000 | find_miss | 1 / calls | 1 | 10,757,650 | 10,672,376 | 10,757,650 | 10,672,376 |
| hash-set | retained | 10,000 | fold_full | 10,000 / entries | 1 | 10,746,891 | 10,661,617 | 1,074.69 | 1,066.16 |
| hash-set | retained | 10,000 | for_each_full | 10,000 / entries | 1 | 10,826,974 | 10,741,700 | 1,082.70 | 1,074.17 |
| hash-set | retained | 10,000 | get_hit_single | 1 / calls | 1 | 259,768 | 174,494 | 259,768 | 174,494 |
| hash-set | retained | 10,000 | get_miss_single | 1 / calls | 1 | 181,066 | 95,792 | 181,066 | 95,792 |
| hash-set | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 268,794 | 183,032 | 268,794 | 183,032 |
| hash-set | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 2,502,057 | 2,416,440 | 78,189.28 | 75,513.75 |
| hash-set | retained | 10,000 | insert_new_single | 1 / calls | 1 | 364,320 | 278,558 | 364,320 | 278,558 |
| hash-set | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 364,020 | 278,258 | 364,020 | 278,258 |
| hash-set | retained | 10,000 | is_empty | 1 / calls | 1 | 95,217 | 10,327 | 95,217 | 10,327 |
| hash-set | retained | 10,000 | iter_full | 10,000 / entries | 1 | 10,896,200 | 10,810,926 | 1,089.62 | 1,081.09 |
| hash-set | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 225,340 | 140,066 | 7,041.88 | 4,377.06 |
| hash-set | retained | 10,000 | len | 1 / calls | 1 | 95,226 | 10,336 | 95,226 | 10,336 |
| hash-set | retained | 10,000 | new_empty | 1 / calls | 1 | 242,745 | 155,482 | 242,745 | 155,482 |
| hash-set | retained | 10,000 | populate | 10,000 / entry | 20 | 265,688,659 | 263,973,973 | 26,568.87 | 26,397.40 |
| hash-set | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 439,237 | 353,475 | 439,237 | 353,475 |
| hash-set | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 190,251 | 104,489 | 190,251 | 104,489 |
| hash-set | retained | 10,000 | storage | 1 / calls | 1 | 94,291 | 9,401 | 94,291 | 9,401 |
| hash-set | retained | 10,000 | take_hit_single | 1 / calls | 1 | 442,393 | 356,631 | 442,393 | 356,631 |
| hash-set | retained | 10,000 | take_miss_single | 1 / calls | 1 | 180,289 | 94,527 | 180,289 | 94,527 |
| hash-set | retained | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 2,269,865 | 2,184,103 | 70,933.28 | 68,253.22 |
| hash-set | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 10,796,210 | 10,710,936 | 1,079.62 | 1,071.09 |
| hash-set | retained | 100,000 | all_false | 1 / calls | 1 | 279,899 | 194,625 | 279,899 | 194,625 |
| hash-set | retained | 100,000 | all_true | 1 / calls | 1 | 114,008,168 | 113,922,894 | 114,008,168 | 113,922,894 |
| hash-set | retained | 100,000 | any_false | 1 / calls | 1 | 114,108,110 | 114,022,836 | 114,108,110 | 114,022,836 |
| hash-set | retained | 100,000 | any_true | 1 / calls | 1 | 32,898,562 | 32,813,288 | 32,898,562 | 32,813,288 |
| hash-set | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 492,018,624 | 483,613,959 | 4,920.19 | 4,836.14 |
| hash-set | retained | 100,000 | clear_step32 | 32 / entries | 1 | 536,530 | 450,768 | 16,766.56 | 14,086.50 |
| hash-set | retained | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 3,104,876 | 3,019,747 | 97,027.38 | 94,367.09 |
| hash-set | retained | 100,000 | contains_hit_single | 1 / calls | 1 | 260,088 | 174,814 | 260,088 | 174,814 |
| hash-set | retained | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 3,040,472 | 2,955,343 | 95,014.75 | 92,354.47 |
| hash-set | retained | 100,000 | contains_miss_single | 1 / calls | 1 | 260,722 | 175,448 | 260,722 | 175,448 |
| hash-set | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 4,783,110 | 4,697,348 | 149,472.19 | 146,792.12 |
| hash-set | retained | 100,000 | find_hit | 1 / calls | 1 | 32,898,567 | 32,813,293 | 32,898,567 | 32,813,293 |
| hash-set | retained | 100,000 | find_miss | 1 / calls | 1 | 114,108,118 | 114,022,844 | 114,108,118 | 114,022,844 |
| hash-set | retained | 100,000 | fold_full | 100,000 / entries | 1 | 114,007,359 | 113,922,085 | 1,140.07 | 1,139.22 |
| hash-set | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 114,807,442 | 114,722,168 | 1,148.07 | 1,147.22 |
| hash-set | retained | 100,000 | get_hit_single | 1 / calls | 1 | 260,132 | 174,858 | 260,132 | 174,858 |
| hash-set | retained | 100,000 | get_miss_single | 1 / calls | 1 | 260,740 | 175,466 | 260,740 | 175,466 |
| hash-set | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 269,538 | 183,776 | 269,538 | 183,776 |
| hash-set | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,021,801 | 5,936,184 | 188,181.28 | 185,505.75 |
| hash-set | retained | 100,000 | insert_new_single | 1 / calls | 1 | 440,793 | 355,031 | 440,793 | 355,031 |
| hash-set | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 439,432 | 353,670 | 439,432 | 353,670 |
| hash-set | retained | 100,000 | is_empty | 1 / calls | 1 | 95,217 | 10,327 | 95,217 | 10,327 |
| hash-set | retained | 100,000 | iter_full | 100,000 / entries | 1 | 115,506,668 | 115,421,394 | 1,155.07 | 1,154.21 |
| hash-set | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 314,451 | 229,177 | 9,826.59 | 7,161.78 |
| hash-set | retained | 100,000 | len | 1 / calls | 1 | 95,226 | 10,336 | 95,226 | 10,336 |
| hash-set | retained | 100,000 | new_empty | 1 / calls | 1 | 242,745 | 155,482 | 242,745 | 155,482 |
| hash-set | retained | 100,000 | populate | 100,000 / entry | 196 | 5,917,946,982 | 5,901,143,122 | 59,179.47 | 59,011.43 |
| hash-set | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 439,484 | 353,722 | 439,484 | 353,722 |
| hash-set | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 268,974 | 183,212 | 268,974 | 183,212 |
| hash-set | retained | 100,000 | storage | 1 / calls | 1 | 94,291 | 9,401 | 94,291 | 9,401 |
| hash-set | retained | 100,000 | take_hit_single | 1 / calls | 1 | 443,006 | 357,244 | 443,006 | 357,244 |
| hash-set | retained | 100,000 | take_miss_single | 1 / calls | 1 | 259,965 | 174,203 | 259,965 | 174,203 |
| hash-set | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 4,793,312 | 4,707,550 | 149,791 | 147,110.94 |
| hash-set | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 114,506,678 | 114,421,404 | 1,145.07 | 1,144.21 |
| hash-set | stable | 100 | all_false | 1 / calls | 1 | 195,757 | 110,143 | 195,757 | 110,143 |
| hash-set | stable | 100 | all_true | 1 / calls | 1 | 345,599 | 259,985 | 345,599 | 259,985 |
| hash-set | stable | 100 | any_false | 1 / calls | 1 | 345,641 | 260,027 | 345,641 | 260,027 |
| hash-set | stable | 100 | any_true | 1 / calls | 1 | 203,650 | 118,036 | 203,650 | 118,036 |
| hash-set | stable | 100 | clear_all_bounded | 100 / entries | 1 | 695,267 | 609,165 | 6,952.67 | 6,091.65 |
| hash-set | stable | 100 | clear_step32 | 32 / entries | 1 | 409,231 | 323,129 | 12,788.47 | 10,097.78 |
| hash-set | stable | 100 | contains_hit_batch32 | 32 / keys | 1 | 369,521 | 283,932 | 11,547.53 | 8,872.88 |
| hash-set | stable | 100 | contains_hit_single | 1 / calls | 1 | 186,039 | 100,425 | 186,039 | 100,425 |
| hash-set | stable | 100 | contains_miss_batch32 | 32 / keys | 1 | 370,673 | 285,084 | 11,583.53 | 8,908.88 |
| hash-set | stable | 100 | contains_miss_single | 1 / calls | 1 | 185,891 | 100,277 | 185,891 | 100,277 |
| hash-set | stable | 100 | extend_mixed32 | 32 / entries | 1 | 817,132 | 731,169 | 25,535.38 | 22,849.03 |
| hash-set | stable | 100 | find_hit | 1 / calls | 1 | 203,655 | 118,041 | 203,655 | 118,041 |
| hash-set | stable | 100 | find_miss | 1 / calls | 1 | 345,649 | 260,035 | 345,649 | 260,035 |
| hash-set | stable | 100 | fold_full | 100 / entries | 1 | 344,910 | 259,296 | 3,449.10 | 2,592.96 |
| hash-set | stable | 100 | for_each_full | 100 / entries | 1 | 345,793 | 260,179 | 3,457.93 | 2,601.79 |
| hash-set | stable | 100 | get_hit_single | 1 / calls | 1 | 186,083 | 100,469 | 186,083 | 100,469 |
| hash-set | stable | 100 | get_miss_single | 1 / calls | 1 | 185,909 | 100,295 | 185,909 | 100,295 |
| hash-set | stable | 100 | insert_existing_single | 1 / calls | 1 | 189,339 | 103,237 | 189,339 | 103,237 |
| hash-set | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 974,233 | 888,156 | 30,444.78 | 27,754.88 |
| hash-set | stable | 100 | insert_new_single | 1 / calls | 1 | 359,076 | 272,974 | 359,076 | 272,974 |
| hash-set | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 359,461 | 273,359 | 359,461 | 273,359 |
| hash-set | stable | 100 | is_empty | 1 / calls | 1 | 96,118 | 10,892 | 96,118 | 10,892 |
| hash-set | stable | 100 | iter_full | 100 / entries | 1 | 345,719 | 260,105 | 3,457.19 | 2,601.05 |
| hash-set | stable | 100 | iter_prefix32 | 32 / entries | 1 | 247,651 | 162,037 | 7,739.09 | 5,063.66 |
| hash-set | stable | 100 | len | 1 / calls | 1 | 96,127 | 10,901 | 96,127 | 10,901 |
| hash-set | stable | 100 | new_empty | 1 / calls | 1 | 400,576 | 312,977 | 400,576 | 312,977 |
| hash-set | stable | 100 | populate | 100 / entry | 1 | 2,945,625 | 2,859,548 | 29,456.25 | 28,595.48 |
| hash-set | stable | 100 | remove_hit_single | 1 / calls | 1 | 357,630 | 271,528 | 357,630 | 271,528 |
| hash-set | stable | 100 | remove_miss_single | 1 / calls | 1 | 189,196 | 103,094 | 189,196 | 103,094 |
| hash-set | stable | 100 | storage | 1 / calls | 1 | 95,312 | 10,086 | 95,312 | 10,086 |
| hash-set | stable | 100 | take_hit_single | 1 / calls | 1 | 363,327 | 277,225 | 363,327 | 277,225 |
| hash-set | stable | 100 | take_miss_single | 1 / calls | 1 | 185,294 | 99,192 | 185,294 | 99,192 |
| hash-set | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 817,130 | 731,167 | 25,535.31 | 22,848.97 |
| hash-set | stable | 100 | try_next_full | 100 / entries | 1 | 344,729 | 259,115 | 3,447.29 | 2,591.15 |
| hash-set | stable | 10,000 | all_false | 1 / calls | 1 | 206,346 | 120,745 | 206,346 | 120,745 |
| hash-set | stable | 10,000 | all_true | 1 / calls | 1 | 11,200,780 | 11,115,179 | 11,200,780 | 11,115,179 |
| hash-set | stable | 10,000 | any_false | 1 / calls | 1 | 11,210,722 | 11,125,121 | 11,210,722 | 11,125,121 |
| hash-set | stable | 10,000 | any_true | 1 / calls | 1 | 7,270,148 | 7,184,547 | 7,270,148 | 7,184,547 |
| hash-set | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 18,507,169 | 17,646,181 | 1,850.72 | 1,764.62 |
| hash-set | stable | 10,000 | clear_step32 | 32 / entries | 1 | 529,998 | 443,909 | 16,562.44 | 13,872.16 |
| hash-set | stable | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 699,705 | 613,966 | 21,865.78 | 19,186.44 |
| hash-set | stable | 10,000 | contains_hit_single | 1 / calls | 1 | 188,368 | 102,767 | 188,368 | 102,767 |
| hash-set | stable | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 804,777 | 719,038 | 25,149.28 | 22,469.94 |
| hash-set | stable | 10,000 | contains_miss_single | 1 / calls | 1 | 189,692 | 104,091 | 189,692 | 104,091 |
| hash-set | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 2,156,297 | 2,070,189 | 67,384.28 | 64,693.41 |
| hash-set | stable | 10,000 | find_hit | 1 / calls | 1 | 7,270,153 | 7,184,552 | 7,270,153 | 7,184,552 |
| hash-set | stable | 10,000 | find_miss | 1 / calls | 1 | 11,210,730 | 11,125,129 | 11,210,730 | 11,125,129 |
| hash-set | stable | 10,000 | fold_full | 10,000 / entries | 1 | 11,199,971 | 11,114,370 | 1,120.00 | 1,111.44 |
| hash-set | stable | 10,000 | for_each_full | 10,000 / entries | 1 | 11,280,054 | 11,194,453 | 1,128.01 | 1,119.45 |
| hash-set | stable | 10,000 | get_hit_single | 1 / calls | 1 | 188,412 | 102,811 | 188,412 | 102,811 |
| hash-set | stable | 10,000 | get_miss_single | 1 / calls | 1 | 189,710 | 104,109 | 189,710 | 104,109 |
| hash-set | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 197,115 | 111,026 | 197,115 | 111,026 |
| hash-set | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 2,519,843 | 2,433,616 | 78,745.09 | 76,050.50 |
| hash-set | stable | 10,000 | insert_new_single | 1 / calls | 1 | 450,896 | 364,807 | 450,896 | 364,807 |
| hash-set | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 450,628 | 364,539 | 450,628 | 364,539 |
| hash-set | stable | 10,000 | is_empty | 1 / calls | 1 | 96,238 | 11,012 | 96,238 | 11,012 |
| hash-set | stable | 10,000 | iter_full | 10,000 / entries | 1 | 11,349,280 | 11,263,679 | 1,134.93 | 1,126.37 |
| hash-set | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 233,557 | 148,057 | 7,298.66 | 4,626.78 |
| hash-set | stable | 10,000 | len | 1 / calls | 1 | 96,247 | 11,021 | 96,247 | 11,021 |
| hash-set | stable | 10,000 | new_empty | 1 / calls | 1 | 400,580 | 312,981 | 400,580 | 312,981 |
| hash-set | stable | 10,000 | populate | 10,000 / entry | 20 | 310,967,508 | 309,245,903 | 31,096.75 | 30,924.59 |
| hash-set | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 447,465 | 361,376 | 447,465 | 361,376 |
| hash-set | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 198,572 | 112,483 | 198,572 | 112,483 |
| hash-set | stable | 10,000 | storage | 1 / calls | 1 | 95,312 | 10,086 | 95,312 | 10,086 |
| hash-set | stable | 10,000 | take_hit_single | 1 / calls | 1 | 455,497 | 369,408 | 455,497 | 369,408 |
| hash-set | stable | 10,000 | take_miss_single | 1 / calls | 1 | 189,097 | 103,008 | 189,097 | 103,008 |
| hash-set | stable | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 2,155,999 | 2,069,897 | 67,374.97 | 64,684.28 |
| hash-set | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 11,249,290 | 11,163,689 | 1,124.93 | 1,116.37 |
| hash-set | stable | 100,000 | all_false | 1 / calls | 1 | 208,264 | 122,663 | 208,264 | 122,663 |
| hash-set | stable | 100,000 | all_true | 1 / calls | 1 | 120,919,608 | 120,834,007 | 120,919,608 | 120,834,007 |
| hash-set | stable | 100,000 | any_false | 1 / calls | 1 | 121,019,550 | 120,933,949 | 121,019,550 | 120,933,949 |
| hash-set | stable | 100,000 | any_true | 1 / calls | 1 | 34,088,498 | 34,002,912 | 34,088,498 | 34,002,912 |
| hash-set | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 489,423,319 | 480,985,355 | 4,894.23 | 4,809.85 |
| hash-set | stable | 100,000 | clear_step32 | 32 / entries | 1 | 706,601 | 620,512 | 22,081.28 | 19,391 |
| hash-set | stable | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 758,491 | 672,752 | 23,702.84 | 21,023.50 |
| hash-set | stable | 100,000 | contains_hit_single | 1 / calls | 1 | 190,379 | 104,778 | 190,379 | 104,778 |
| hash-set | stable | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 614,087 | 528,348 | 19,190.22 | 16,510.88 |
| hash-set | stable | 100,000 | contains_miss_single | 1 / calls | 1 | 191,013 | 105,412 | 191,013 | 105,412 |
| hash-set | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 3,612,569 | 3,526,461 | 112,892.78 | 110,201.91 |
| hash-set | stable | 100,000 | find_hit | 1 / calls | 1 | 34,088,503 | 34,002,917 | 34,088,503 | 34,002,917 |
| hash-set | stable | 100,000 | find_miss | 1 / calls | 1 | 121,019,558 | 120,933,957 | 121,019,558 | 120,933,957 |
| hash-set | stable | 100,000 | fold_full | 100,000 / entries | 1 | 120,918,799 | 120,833,198 | 1,209.19 | 1,208.33 |
| hash-set | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 121,718,882 | 121,633,281 | 1,217.19 | 1,216.33 |
| hash-set | stable | 100,000 | get_hit_single | 1 / calls | 1 | 190,423 | 104,822 | 190,423 | 104,822 |
| hash-set | stable | 100,000 | get_miss_single | 1 / calls | 1 | 191,031 | 105,430 | 191,031 | 105,430 |
| hash-set | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 199,478 | 113,389 | 199,478 | 113,389 |
| hash-set | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 5,957,874 | 5,871,647 | 186,183.56 | 183,488.97 |
| hash-set | stable | 100,000 | insert_new_single | 1 / calls | 1 | 449,564 | 363,475 | 449,564 | 363,475 |
| hash-set | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 449,292 | 363,203 | 449,292 | 363,203 |
| hash-set | stable | 100,000 | is_empty | 1 / calls | 1 | 96,238 | 11,012 | 96,238 | 11,012 |
| hash-set | stable | 100,000 | iter_full | 100,000 / entries | 1 | 122,418,108 | 122,332,507 | 1,224.18 | 1,223.33 |
| hash-set | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 324,324 | 238,824 | 10,135.12 | 7,463.25 |
| hash-set | stable | 100,000 | len | 1 / calls | 1 | 96,247 | 11,021 | 96,247 | 11,021 |
| hash-set | stable | 100,000 | new_empty | 1 / calls | 1 | 400,580 | 312,981 | 400,580 | 312,981 |
| hash-set | stable | 100,000 | populate | 100,000 / entry | 196 | 6,547,773,638 | 6,530,900,727 | 65,477.74 | 65,309.01 |
| hash-set | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 449,331 | 363,242 | 449,331 | 363,242 |
| hash-set | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 198,914 | 112,825 | 198,914 | 112,825 |
| hash-set | stable | 100,000 | storage | 1 / calls | 1 | 95,312 | 10,086 | 95,312 | 10,086 |
| hash-set | stable | 100,000 | take_hit_single | 1 / calls | 1 | 539,376 | 453,287 | 539,376 | 453,287 |
| hash-set | stable | 100,000 | take_miss_single | 1 / calls | 1 | 190,420 | 104,331 | 190,420 | 104,331 |
| hash-set | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 3,613,581 | 3,527,479 | 112,924.41 | 110,233.72 |
| hash-set | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 121,418,118 | 121,332,517 | 1,214.18 | 1,213.33 |

## Committed memory

Median before → after (net change) for each case. Full counters, all IC capacities and the median of each trial's maximum observed committed snapshot are in the memory CSVs. Missing counters remain unavailable.

| Collection | Placement | Size | Case | Wasm capacity bytes | Stable capacity bytes | Allocated block bytes |
|---|---|---:|---|---:|---:|---:|
| hash-map | retained | 100 | all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | any_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | any_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 23,552 (-30,720) |
| hash-map | retained | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 50,176 (-4,096) |
| hash-map | retained | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,784 (512) |
| hash-map | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,200 → 54,272 (35,072) |
| hash-map | retained | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-map | retained | 10,000 | all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | any_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | any_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 23,552 (-555,008) |
| hash-map | retained | 10,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | find_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 579,072 (512) |
| hash-map | retained | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,200 → 578,560 (559,360) |
| hash-map | retained | 10,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 10,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-map | retained | 100,000 | all_false | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | all_true | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | any_false | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | any_true | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | clear_all_bounded | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 23,552 (-8,943,616) |
| hash-map | retained | 100,000 | clear_step32 | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | contains_key_hit | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | contains_key_miss | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | cursor_keys_full | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | cursor_values_full | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | edit_hit_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | edit_miss_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | extend_mixed32 | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | find_hit | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | find_miss | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | fold_full | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | for_each_full | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | get_hit_batch32 | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | get_hit_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | get_key_value_hit | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | get_key_value_miss | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | get_miss_batch32 | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | get_miss_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | insert_existing_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | insert_new_batch32 | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | insert_new_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | is_empty | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | iter_full | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | iter_prefix32 | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | keys_full | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | keys_try_next_full | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | len | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | new_empty | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,680 (512) |
| hash-map | retained | 100,000 | populate | 18,153,472 → 26,542,080 (8,388,608) | 65,536 → 65,536 (0) | 19,200 → 8,967,168 (8,947,968) |
| hash-map | retained | 100,000 | put_existing_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | put_new_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | remove_hit_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | remove_miss_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | replace_hit_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | replace_miss_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | storage | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | swap_existing_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | swap_new_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | take_hit_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | take_miss_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | try_extend_mixed32 | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | try_next_full | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | try_next_key_full | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | upsert_existing_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | upsert_new_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | values_full | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | retained | 100,000 | values_try_next_full | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100 | all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | any_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | any_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 23,552 (-30,720) |
| hash-map | stable | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 50,176 (-4,096) |
| hash-map | stable | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,784 (512) |
| hash-map | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 54,272 (35,072) |
| hash-map | stable | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-map | stable | 10,000 | all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | any_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | any_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 23,552 (-555,008) |
| hash-map | stable | 10,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | find_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 579,072 (512) |
| hash-map | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 578,560 (559,360) |
| hash-map | stable | 10,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 10,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-map | stable | 100,000 | all_false | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | all_true | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | any_false | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | any_true | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 23,552 (-8,943,616) |
| hash-map | stable | 100,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | find_hit | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | find_miss | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | fold_full | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | keys_full | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | new_empty | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,680 (512) |
| hash-map | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 9,764,864 (8,388,608) | 19,200 → 8,967,168 (8,947,968) |
| hash-map | stable | 100,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | storage | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | values_full | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-map | stable | 100,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100 | all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | any_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | any_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 23,552 (-30,720) |
| hash-set | retained | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 50,176 (-4,096) |
| hash-set | retained | 100 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,784 (512) |
| hash-set | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,200 → 54,272 (35,072) |
| hash-set | retained | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 54,272 → 54,272 (0) |
| hash-set | retained | 10,000 | all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | any_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | any_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 23,552 (-555,008) |
| hash-set | retained | 10,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | find_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 579,072 (512) |
| hash-set | retained | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,200 → 578,560 (559,360) |
| hash-set | retained | 10,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 10,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 578,560 → 578,560 (0) |
| hash-set | retained | 100,000 | all_false | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | all_true | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | any_false | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | any_true | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | clear_all_bounded | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 23,552 (-8,943,616) |
| hash-set | retained | 100,000 | clear_step32 | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | contains_hit_batch32 | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | contains_hit_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | contains_miss_batch32 | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | contains_miss_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | extend_mixed32 | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | find_hit | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | find_miss | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | fold_full | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | for_each_full | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | get_hit_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | get_miss_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | insert_existing_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | insert_new_batch32 | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | insert_new_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | insert_partition_boundary_probe | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | is_empty | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | iter_full | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | iter_prefix32 | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | len | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | new_empty | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,680 (512) |
| hash-set | retained | 100,000 | populate | 18,153,472 → 26,542,080 (8,388,608) | 65,536 → 65,536 (0) | 19,200 → 8,967,168 (8,947,968) |
| hash-set | retained | 100,000 | remove_hit_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | remove_miss_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | storage | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | take_hit_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | take_miss_single | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | try_extend_mixed32 | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | retained | 100,000 | try_next_full | 26,542,080 → 26,542,080 (0) | 65,536 → 65,536 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100 | all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | any_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | any_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 23,552 (-30,720) |
| hash-set | stable | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 50,176 (-4,096) |
| hash-set | stable | 100 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,784 (512) |
| hash-set | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 54,272 (35,072) |
| hash-set | stable | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 54,272 → 54,272 (0) |
| hash-set | stable | 10,000 | all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | any_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | any_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 23,552 (-555,008) |
| hash-set | stable | 10,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | find_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 579,072 (512) |
| hash-set | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 578,560 (559,360) |
| hash-set | stable | 10,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 10,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 578,560 → 578,560 (0) |
| hash-set | stable | 100,000 | all_false | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | all_true | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | any_false | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | any_true | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 23,552 (-8,943,616) |
| hash-set | stable | 100,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | find_hit | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | find_miss | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | fold_full | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | new_empty | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,680 (512) |
| hash-set | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 9,764,864 (8,388,608) | 19,200 → 8,967,168 (8,947,968) |
| hash-set | stable | 100,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | storage | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |
| hash-set | stable | 100,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 9,764,864 → 9,764,864 (0) | 8,967,168 → 8,967,168 (0) |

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
- Archived raw-file SHA-256: `961bbada06601fb33731db275d79347bbced20a33447d3e2a14b738dc36409ea` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [hash-map-retained](artifacts/hash-map-retained.wasm) | 1,093,272 | `924e7c53f4b08ee63fcf4580298e7f45686be01c3816b56381dd47f8d31ed047` |
| [hash-map-stable](artifacts/hash-map-stable.wasm) | 1,093,325 | `6d5d1ad725e958cac86fe040de844da9e28316e9b5e175064764a56d6e8ee0d6` |
| [hash-set-retained](artifacts/hash-set-retained.wasm) | 1,073,839 | `a8a5f13201462e39b5ee7f0db491f628bc1c4f2d1925621985addc71c7cc0779` |
| [hash-set-stable](artifacts/hash-set-stable.wasm) | 1,073,892 | `97ee14dd57b652f7e833073a55c05aaeeef6158bf30bf9fb1279f8ac770d99c0` |
