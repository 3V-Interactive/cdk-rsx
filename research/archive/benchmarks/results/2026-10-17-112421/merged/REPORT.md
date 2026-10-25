# cdk-rsx collection API benchmark — 2026-10-17 11:25:26 UTC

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
| hash-map | retained | 100 | all_false | 1 / calls | 1 | 108,852 | 23,578 | 108,852 | 23,578 |
| hash-map | retained | 100 | all_true | 1 / calls | 1 | 243,175 | 157,901 | 243,175 | 157,901 |
| hash-map | retained | 100 | any_false | 1 / calls | 1 | 243,227 | 157,953 | 243,227 | 157,953 |
| hash-map | retained | 100 | any_true | 1 / calls | 1 | 115,424 | 30,150 | 115,424 | 30,150 |
| hash-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 290,903 | 205,141 | 2,909.03 | 2,051.41 |
| hash-map | retained | 100 | clear_step32 | 32 / entries | 1 | 219,861 | 134,099 | 6,870.66 | 4,190.59 |
| hash-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 99,026 | 13,752 | 99,026 | 13,752 |
| hash-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 98,878 | 13,604 | 98,878 | 13,604 |
| hash-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 242,302 | 157,028 | 2,423.02 | 1,570.28 |
| hash-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 243,800 | 158,526 | 2,438 | 1,585.26 |
| hash-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 187,650 | 101,888 | 187,650 | 101,888 |
| hash-map | retained | 100 | edit_miss_single | 1 / calls | 1 | 102,125 | 16,363 | 102,125 | 16,363 |
| hash-map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 572,345 | 486,728 | 17,885.78 | 15,210.25 |
| hash-map | retained | 100 | find_hit | 1 / calls | 1 | 116,630 | 31,356 | 116,630 | 31,356 |
| hash-map | retained | 100 | find_miss | 1 / calls | 1 | 242,552 | 157,278 | 242,552 | 157,278 |
| hash-map | retained | 100 | fold_full | 100 / entries | 1 | 252,094 | 166,820 | 2,520.94 | 1,668.20 |
| hash-map | retained | 100 | for_each_full | 100 / entries | 1 | 244,848 | 159,574 | 2,448.48 | 1,595.74 |
| hash-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 183,287 | 98,044 | 5,727.72 | 3,063.88 |
| hash-map | retained | 100 | get_hit_single | 1 / calls | 1 | 99,100 | 13,826 | 99,100 | 13,826 |
| hash-map | retained | 100 | get_key_value_hit | 1 / calls | 1 | 100,133 | 14,859 | 100,133 | 14,859 |
| hash-map | retained | 100 | get_key_value_miss | 1 / calls | 1 | 99,498 | 14,224 | 99,498 | 14,224 |
| hash-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 183,767 | 98,524 | 5,742.72 | 3,078.88 |
| hash-map | retained | 100 | get_miss_single | 1 / calls | 1 | 98,931 | 13,657 | 98,931 | 13,657 |
| hash-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 186,666 | 100,904 | 186,666 | 100,904 |
| hash-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 618,255 | 532,524 | 19,320.47 | 16,641.38 |
| hash-map | retained | 100 | insert_new_single | 1 / calls | 1 | 189,067 | 103,305 | 189,067 | 103,305 |
| hash-map | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 189,443 | 103,681 | 189,443 | 103,681 |
| hash-map | retained | 100 | is_empty | 1 / calls | 1 | 95,095 | 10,205 | 95,095 | 10,205 |
| hash-map | retained | 100 | iter_full | 100 / entries | 1 | 244,621 | 159,347 | 2,446.21 | 1,593.47 |
| hash-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 174,741 | 89,348 | 5,460.66 | 2,792.12 |
| hash-map | retained | 100 | keys_full | 100 / entries | 1 | 243,041 | 157,767 | 2,430.41 | 1,577.67 |
| hash-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 242,124 | 156,850 | 2,421.24 | 1,568.50 |
| hash-map | retained | 100 | len | 1 / calls | 1 | 95,102 | 10,212 | 95,102 | 10,212 |
| hash-map | retained | 100 | new_empty | 1 / calls | 1 | 240,813 | 153,550 | 240,813 | 153,550 |
| hash-map | retained | 100 | populate | 100 / entry | 1 | 1,562,672 | 1,476,964 | 15,626.72 | 14,769.64 |
| hash-map | retained | 100 | put_existing_single | 1 / calls | 1 | 185,952 | 100,190 | 185,952 | 100,190 |
| hash-map | retained | 100 | put_new_single | 1 / calls | 1 | 188,353 | 102,591 | 188,353 | 102,591 |
| hash-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 187,088 | 101,326 | 187,088 | 101,326 |
| hash-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,016 | 16,254 | 102,016 | 16,254 |
| hash-map | retained | 100 | replace_hit_single | 1 / calls | 1 | 187,613 | 101,851 | 187,613 | 101,851 |
| hash-map | retained | 100 | replace_miss_single | 1 / calls | 1 | 102,149 | 16,387 | 102,149 | 16,387 |
| hash-map | retained | 100 | storage | 1 / calls | 1 | 94,271 | 9,381 | 94,271 | 9,381 |
| hash-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 186,661 | 100,899 | 186,661 | 100,899 |
| hash-map | retained | 100 | swap_new_single | 1 / calls | 1 | 189,058 | 103,296 | 189,058 | 103,296 |
| hash-map | retained | 100 | take_hit_single | 1 / calls | 1 | 187,048 | 101,286 | 187,048 | 101,286 |
| hash-map | retained | 100 | take_miss_single | 1 / calls | 1 | 101,972 | 16,210 | 101,972 | 16,210 |
| hash-map | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 572,255 | 486,638 | 17,882.97 | 15,207.44 |
| hash-map | retained | 100 | try_next_full | 100 / entries | 1 | 244,424 | 159,150 | 2,444.24 | 1,591.50 |
| hash-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 241,794 | 156,520 | 2,417.94 | 1,565.20 |
| hash-map | retained | 100 | upsert_existing_single | 1 / calls | 1 | 187,213 | 101,451 | 187,213 | 101,451 |
| hash-map | retained | 100 | upsert_new_single | 1 / calls | 1 | 189,605 | 103,843 | 189,605 | 103,843 |
| hash-map | retained | 100 | values_full | 100 / entries | 1 | 244,239 | 158,965 | 2,442.39 | 1,589.65 |
| hash-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 243,185 | 157,911 | 2,431.85 | 1,579.11 |
| hash-map | retained | 10,000 | all_false | 1 / calls | 1 | 361,130 | 275,856 | 361,130 | 275,856 |
| hash-map | retained | 10,000 | all_true | 1 / calls | 1 | 21,251,951 | 21,166,677 | 21,251,951 | 21,166,677 |
| hash-map | retained | 10,000 | any_false | 1 / calls | 1 | 21,261,903 | 21,176,629 | 21,261,903 | 21,176,629 |
| hash-map | retained | 10,000 | any_true | 1 / calls | 1 | 13,988,509 | 13,903,235 | 13,988,509 | 13,903,235 |
| hash-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 67,277,814 | 66,420,205 | 6,727.78 | 6,642.02 |
| hash-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 1,382,300 | 1,296,538 | 43,196.88 | 40,516.81 |
| hash-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 179,800 | 94,526 | 179,800 | 94,526 |
| hash-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 259,882 | 174,608 | 259,882 | 174,608 |
| hash-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 21,353,467 | 21,268,193 | 2,135.35 | 2,126.82 |
| hash-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 21,503,465 | 21,418,191 | 2,150.35 | 2,141.82 |
| hash-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 350,129 | 264,367 | 350,129 | 264,367 |
| hash-map | retained | 10,000 | edit_miss_single | 1 / calls | 1 | 265,859 | 180,097 | 265,859 | 180,097 |
| hash-map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,544,568 | 3,458,806 | 110,767.75 | 108,087.69 |
| hash-map | retained | 10,000 | find_hit | 1 / calls | 1 | 13,983,531 | 13,898,257 | 13,983,531 | 13,898,257 |
| hash-map | retained | 10,000 | find_miss | 1 / calls | 1 | 21,251,208 | 21,165,934 | 21,251,208 | 21,165,934 |
| hash-map | retained | 10,000 | fold_full | 10,000 / entries | 1 | 22,211,150 | 22,125,876 | 2,221.11 | 2,212.59 |
| hash-map | retained | 10,000 | for_each_full | 10,000 / entries | 1 | 21,481,204 | 21,395,930 | 2,148.12 | 2,139.59 |
| hash-map | retained | 10,000 | get_hit_batch32 | 32 / keys | 1 | 1,732,536 | 1,647,407 | 54,141.75 | 51,481.47 |
| hash-map | retained | 10,000 | get_hit_single | 1 / calls | 1 | 179,874 | 94,600 | 179,874 | 94,600 |
| hash-map | retained | 10,000 | get_key_value_hit | 1 / calls | 1 | 180,809 | 95,535 | 180,809 | 95,535 |
| hash-map | retained | 10,000 | get_key_value_miss | 1 / calls | 1 | 260,515 | 175,241 | 260,515 | 175,241 |
| hash-map | retained | 10,000 | get_miss_batch32 | 32 / keys | 1 | 1,648,747 | 1,563,618 | 51,523.34 | 48,863.06 |
| hash-map | retained | 10,000 | get_miss_single | 1 / calls | 1 | 259,935 | 174,661 | 259,935 | 174,661 |
| hash-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 349,145 | 263,383 | 349,145 | 263,383 |
| hash-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 3,828,750 | 3,743,133 | 119,648.44 | 116,972.91 |
| hash-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 432,040 | 346,278 | 432,040 | 346,278 |
| hash-map | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 432,152 | 346,390 | 432,152 | 346,390 |
| hash-map | retained | 10,000 | is_empty | 1 / calls | 1 | 95,215 | 10,325 | 95,215 | 10,325 |
| hash-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 21,540,377 | 21,455,103 | 2,154.04 | 2,145.51 |
| hash-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 759,248 | 674,119 | 23,726.50 | 21,066.22 |
| hash-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 21,350,697 | 21,265,423 | 2,135.07 | 2,126.54 |
| hash-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 21,303,789 | 21,218,515 | 2,130.38 | 2,121.85 |
| hash-map | retained | 10,000 | len | 1 / calls | 1 | 95,222 | 10,332 | 95,222 | 10,332 |
| hash-map | retained | 10,000 | new_empty | 1 / calls | 1 | 240,813 | 153,550 | 240,813 | 153,550 |
| hash-map | retained | 10,000 | populate | 10,000 / entry | 20 | 239,050,489 | 237,333,811 | 23,905.05 | 23,733.38 |
| hash-map | retained | 10,000 | put_existing_single | 1 / calls | 1 | 348,431 | 262,669 | 348,431 | 262,669 |
| hash-map | retained | 10,000 | put_new_single | 1 / calls | 1 | 431,326 | 345,564 | 431,326 | 345,564 |
| hash-map | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 367,383 | 281,621 | 367,383 | 281,621 |
| hash-map | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 265,750 | 179,988 | 265,750 | 179,988 |
| hash-map | retained | 10,000 | replace_hit_single | 1 / calls | 1 | 350,092 | 264,330 | 350,092 | 264,330 |
| hash-map | retained | 10,000 | replace_miss_single | 1 / calls | 1 | 265,883 | 180,121 | 265,883 | 180,121 |
| hash-map | retained | 10,000 | storage | 1 / calls | 1 | 94,271 | 9,381 | 94,271 | 9,381 |
| hash-map | retained | 10,000 | swap_existing_single | 1 / calls | 1 | 349,140 | 263,378 | 349,140 | 263,378 |
| hash-map | retained | 10,000 | swap_new_single | 1 / calls | 1 | 432,031 | 346,269 | 432,031 | 346,269 |
| hash-map | retained | 10,000 | take_hit_single | 1 / calls | 1 | 367,343 | 281,581 | 367,343 | 281,581 |
| hash-map | retained | 10,000 | take_miss_single | 1 / calls | 1 | 265,706 | 179,944 | 265,706 | 179,944 |
| hash-map | retained | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,544,674 | 3,458,912 | 110,771.06 | 108,091 |
| hash-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 21,520,380 | 21,435,106 | 2,152.04 | 2,143.51 |
| hash-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 21,303,459 | 21,218,185 | 2,130.35 | 2,121.82 |
| hash-map | retained | 10,000 | upsert_existing_single | 1 / calls | 1 | 349,692 | 263,930 | 349,692 | 263,930 |
| hash-map | retained | 10,000 | upsert_new_single | 1 / calls | 1 | 432,578 | 346,816 | 432,578 | 346,816 |
| hash-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 21,500,395 | 21,415,121 | 2,150.04 | 2,141.51 |
| hash-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 21,443,450 | 21,358,176 | 2,144.34 | 2,135.82 |
| hash-map | retained | 100,000 | all_false | 1 / calls | 1 | 358,749 | 273,475 | 358,749 | 273,475 |
| hash-map | retained | 100,000 | all_true | 1 / calls | 1 | 247,227,569 | 247,142,295 | 247,227,569 | 247,142,295 |
| hash-map | retained | 100,000 | any_false | 1 / calls | 1 | 247,327,521 | 247,242,247 | 247,327,521 | 247,242,247 |
| hash-map | retained | 100,000 | any_true | 1 / calls | 1 | 82,551,517 | 82,466,243 | 82,551,517 | 82,466,243 |
| hash-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 3,174,971,356 | 3,166,566,691 | 31,749.71 | 31,665.67 |
| hash-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 1,071,670 | 985,908 | 33,489.69 | 30,809.62 |
| hash-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 340,302 | 255,028 | 340,302 | 255,028 |
| hash-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 340,292 | 255,018 | 340,292 | 255,018 |
| hash-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 248,266,735 | 248,181,461 | 2,482.67 | 2,481.81 |
| hash-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 249,766,733 | 249,681,459 | 2,497.67 | 2,496.81 |
| hash-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 512,448 | 426,686 | 512,448 | 426,686 |
| hash-map | retained | 100,000 | edit_miss_single | 1 / calls | 1 | 347,372 | 261,610 | 347,372 | 261,610 |
| hash-map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 7,038,745 | 6,952,983 | 219,960.78 | 217,280.72 |
| hash-map | retained | 100,000 | find_hit | 1 / calls | 1 | 82,527,568 | 82,442,294 | 82,527,568 | 82,442,294 |
| hash-map | retained | 100,000 | find_miss | 1 / calls | 1 | 247,226,826 | 247,141,552 | 247,226,826 | 247,141,552 |
| hash-map | retained | 100,000 | fold_full | 100,000 / entries | 1 | 256,826,768 | 256,741,494 | 2,568.27 | 2,567.41 |
| hash-map | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 249,526,822 | 249,441,548 | 2,495.27 | 2,494.42 |
| hash-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 4,148,186 | 4,063,057 | 129,630.81 | 126,970.53 |
| hash-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 340,376 | 255,102 | 340,376 | 255,102 |
| hash-map | retained | 100,000 | get_key_value_hit | 1 / calls | 1 | 341,311 | 256,037 | 341,311 | 256,037 |
| hash-map | retained | 100,000 | get_key_value_miss | 1 / calls | 1 | 340,925 | 255,651 | 340,925 | 255,651 |
| hash-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 3,741,147 | 3,656,018 | 116,910.84 | 114,250.56 |
| hash-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 340,345 | 255,071 | 340,345 | 255,071 |
| hash-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 511,464 | 425,702 | 511,464 | 425,702 |
| hash-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,011,469 | 6,925,852 | 219,108.41 | 216,432.88 |
| hash-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 514,019 | 428,257 | 514,019 | 428,257 |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 751,008 | 665,246 | 751,008 | 665,246 |
| hash-map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,215 | 10,325 | 95,215 | 10,325 |
| hash-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 250,125,995 | 250,040,721 | 2,501.26 | 2,500.41 |
| hash-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 607,025 | 521,631 | 18,969.53 | 16,300.97 |
| hash-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 248,226,315 | 248,141,041 | 2,482.26 | 2,481.41 |
| hash-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 247,767,057 | 247,681,783 | 2,477.67 | 2,476.82 |
| hash-map | retained | 100,000 | len | 1 / calls | 1 | 95,222 | 10,332 | 95,222 | 10,332 |
| hash-map | retained | 100,000 | new_empty | 1 / calls | 1 | 240,813 | 153,550 | 240,813 | 153,550 |
| hash-map | retained | 100,000 | populate | 100,000 / entry | 196 | 5,207,543,247 | 5,190,718,563 | 52,075.43 | 51,907.19 |
| hash-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 510,750 | 424,988 | 510,750 | 424,988 |
| hash-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 513,305 | 427,543 | 513,305 | 427,543 |
| hash-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 511,886 | 426,124 | 511,886 | 426,124 |
| hash-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 347,263 | 261,501 | 347,263 | 261,501 |
| hash-map | retained | 100,000 | replace_hit_single | 1 / calls | 1 | 512,411 | 426,649 | 512,411 | 426,649 |
| hash-map | retained | 100,000 | replace_miss_single | 1 / calls | 1 | 347,396 | 261,634 | 347,396 | 261,634 |
| hash-map | retained | 100,000 | storage | 1 / calls | 1 | 94,271 | 9,381 | 94,271 | 9,381 |
| hash-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 511,459 | 425,697 | 511,459 | 425,697 |
| hash-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 514,010 | 428,248 | 514,010 | 428,248 |
| hash-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 511,846 | 426,084 | 511,846 | 426,084 |
| hash-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 347,219 | 261,457 | 347,219 | 261,457 |
| hash-map | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 7,039,693 | 6,953,931 | 219,990.41 | 217,310.34 |
| hash-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 249,925,998 | 249,840,724 | 2,499.26 | 2,498.41 |
| hash-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 247,766,727 | 247,681,453 | 2,477.67 | 2,476.81 |
| hash-map | retained | 100,000 | upsert_existing_single | 1 / calls | 1 | 512,011 | 426,249 | 512,011 | 426,249 |
| hash-map | retained | 100,000 | upsert_new_single | 1 / calls | 1 | 514,557 | 428,795 | 514,557 | 428,795 |
| hash-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 249,726,013 | 249,640,739 | 2,497.26 | 2,496.41 |
| hash-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 249,166,718 | 249,081,444 | 2,491.67 | 2,490.81 |
| hash-map | stable | 100 | all_false | 1 / calls | 1 | 192,651 | 107,041 | 192,651 | 107,041 |
| hash-map | stable | 100 | all_true | 1 / calls | 1 | 334,051 | 248,441 | 334,051 | 248,441 |
| hash-map | stable | 100 | any_false | 1 / calls | 1 | 334,103 | 248,493 | 334,103 | 248,493 |
| hash-map | stable | 100 | any_true | 1 / calls | 1 | 199,710 | 114,100 | 199,710 | 114,100 |
| hash-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 451,134 | 365,036 | 4,511.34 | 3,650.36 |
| hash-map | stable | 100 | clear_step32 | 32 / entries | 1 | 383,982 | 297,884 | 11,999.44 | 9,308.88 |
| hash-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 182,580 | 97,084 | 182,580 | 97,084 |
| hash-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 182,432 | 96,936 | 182,432 | 96,936 |
| hash-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 333,178 | 247,568 | 3,331.78 | 2,475.68 |
| hash-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 334,676 | 249,066 | 3,346.76 | 2,490.66 |
| hash-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 351,493 | 265,395 | 351,493 | 265,395 |
| hash-map | stable | 100 | edit_miss_single | 1 / calls | 1 | 186,061 | 99,963 | 186,061 | 99,963 |
| hash-map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 760,842 | 674,889 | 23,776.31 | 21,090.28 |
| hash-map | stable | 100 | find_hit | 1 / calls | 1 | 200,916 | 115,306 | 200,916 | 115,306 |
| hash-map | stable | 100 | find_miss | 1 / calls | 1 | 333,428 | 247,818 | 333,428 | 247,818 |
| hash-map | stable | 100 | fold_full | 100 / entries | 1 | 342,970 | 257,360 | 3,429.70 | 2,573.60 |
| hash-map | stable | 100 | for_each_full | 100 / entries | 1 | 335,724 | 250,114 | 3,357.24 | 2,501.14 |
| hash-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 295,438 | 209,859 | 9,232.44 | 6,558.09 |
| hash-map | stable | 100 | get_hit_single | 1 / calls | 1 | 182,883 | 97,273 | 182,883 | 97,273 |
| hash-map | stable | 100 | get_key_value_hit | 1 / calls | 1 | 183,700 | 98,204 | 183,700 | 98,204 |
| hash-map | stable | 100 | get_key_value_miss | 1 / calls | 1 | 183,065 | 97,569 | 183,065 | 97,569 |
| hash-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 295,918 | 210,339 | 9,247.44 | 6,573.09 |
| hash-map | stable | 100 | get_miss_single | 1 / calls | 1 | 182,714 | 97,104 | 182,714 | 97,104 |
| hash-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 350,509 | 264,411 | 350,509 | 264,411 |
| hash-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 800,962 | 714,895 | 25,030.06 | 22,340.47 |
| hash-map | stable | 100 | insert_new_single | 1 / calls | 1 | 352,961 | 266,863 | 352,961 | 266,863 |
| hash-map | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 353,317 | 267,219 | 353,317 | 267,219 |
| hash-map | stable | 100 | is_empty | 1 / calls | 1 | 96,116 | 10,890 | 96,116 | 10,890 |
| hash-map | stable | 100 | iter_full | 100 / entries | 1 | 335,497 | 249,887 | 3,354.97 | 2,498.87 |
| hash-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 260,580 | 174,861 | 8,143.12 | 5,464.41 |
| hash-map | stable | 100 | keys_full | 100 / entries | 1 | 333,917 | 248,307 | 3,339.17 | 2,483.07 |
| hash-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 333,000 | 247,390 | 3,330 | 2,473.90 |
| hash-map | stable | 100 | len | 1 / calls | 1 | 96,123 | 10,897 | 96,123 | 10,897 |
| hash-map | stable | 100 | new_empty | 1 / calls | 1 | 398,974 | 311,375 | 398,974 | 311,375 |
| hash-map | stable | 100 | populate | 100 / entry | 1 | 1,784,492 | 1,698,443 | 17,844.92 | 16,984.43 |
| hash-map | stable | 100 | put_existing_single | 1 / calls | 1 | 349,795 | 263,697 | 349,795 | 263,697 |
| hash-map | stable | 100 | put_new_single | 1 / calls | 1 | 352,247 | 266,149 | 352,247 | 266,149 |
| hash-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 350,931 | 264,833 | 350,931 | 264,833 |
| hash-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 185,952 | 99,854 | 185,952 | 99,854 |
| hash-map | stable | 100 | replace_hit_single | 1 / calls | 1 | 351,456 | 265,358 | 351,456 | 265,358 |
| hash-map | stable | 100 | replace_miss_single | 1 / calls | 1 | 186,085 | 99,987 | 186,085 | 99,987 |
| hash-map | stable | 100 | storage | 1 / calls | 1 | 95,292 | 10,066 | 95,292 | 10,066 |
| hash-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 350,504 | 264,406 | 350,504 | 264,406 |
| hash-map | stable | 100 | swap_new_single | 1 / calls | 1 | 352,952 | 266,854 | 352,952 | 266,854 |
| hash-map | stable | 100 | take_hit_single | 1 / calls | 1 | 350,891 | 264,793 | 350,891 | 264,793 |
| hash-map | stable | 100 | take_miss_single | 1 / calls | 1 | 185,908 | 99,810 | 185,908 | 99,810 |
| hash-map | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 760,752 | 674,799 | 23,773.50 | 21,087.47 |
| hash-map | stable | 100 | try_next_full | 100 / entries | 1 | 335,300 | 249,690 | 3,353 | 2,496.90 |
| hash-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 332,670 | 247,060 | 3,326.70 | 2,470.60 |
| hash-map | stable | 100 | upsert_existing_single | 1 / calls | 1 | 351,056 | 264,958 | 351,056 | 264,958 |
| hash-map | stable | 100 | upsert_new_single | 1 / calls | 1 | 353,499 | 267,401 | 353,499 | 267,401 |
| hash-map | stable | 100 | values_full | 100 / entries | 1 | 335,115 | 249,505 | 3,351.15 | 2,495.05 |
| hash-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 334,061 | 248,451 | 3,340.61 | 2,484.51 |
| hash-map | stable | 10,000 | all_false | 1 / calls | 1 | 204,940 | 119,444 | 204,940 | 119,444 |
| hash-map | stable | 10,000 | all_true | 1 / calls | 1 | 23,116,448 | 23,030,952 | 23,116,448 | 23,030,952 |
| hash-map | stable | 10,000 | any_false | 1 / calls | 1 | 23,126,400 | 23,040,904 | 23,126,400 | 23,040,904 |
| hash-map | stable | 10,000 | any_true | 1 / calls | 1 | 15,177,412 | 15,091,916 | 15,177,412 | 15,091,916 |
| hash-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 68,311,608 | 67,451,799 | 6,831.16 | 6,745.18 |
| hash-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 1,384,977 | 1,298,993 | 43,280.53 | 40,593.53 |
| hash-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 184,608 | 98,967 | 184,608 | 98,967 |
| hash-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 184,690 | 99,049 | 184,690 | 99,049 |
| hash-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 23,216,340 | 23,130,730 | 2,321.63 | 2,313.07 |
| hash-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 23,366,338 | 23,280,728 | 2,336.63 | 2,328.07 |
| hash-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 434,721 | 348,737 | 434,721 | 348,737 |
| hash-map | stable | 10,000 | edit_miss_single | 1 / calls | 1 | 190,544 | 104,560 | 190,544 | 104,560 |
| hash-map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 4,243,696 | 4,157,567 | 132,615.50 | 129,923.97 |
| hash-map | stable | 10,000 | find_hit | 1 / calls | 1 | 15,172,443 | 15,086,947 | 15,172,443 | 15,086,947 |
| hash-map | stable | 10,000 | find_miss | 1 / calls | 1 | 23,115,939 | 23,030,329 | 23,115,939 | 23,030,329 |
| hash-map | stable | 10,000 | fold_full | 10,000 / entries | 1 | 24,075,881 | 23,990,271 | 2,407.59 | 2,399.03 |
| hash-map | stable | 10,000 | for_each_full | 10,000 / entries | 1 | 23,345,935 | 23,260,325 | 2,334.59 | 2,326.03 |
| hash-map | stable | 10,000 | get_hit_batch32 | 32 / keys | 1 | 596,533 | 511,058 | 18,641.66 | 15,970.56 |
| hash-map | stable | 10,000 | get_hit_single | 1 / calls | 1 | 184,406 | 98,910 | 184,406 | 98,910 |
| hash-map | stable | 10,000 | get_key_value_hit | 1 / calls | 1 | 185,617 | 99,976 | 185,617 | 99,976 |
| hash-map | stable | 10,000 | get_key_value_miss | 1 / calls | 1 | 185,323 | 99,682 | 185,323 | 99,682 |
| hash-map | stable | 10,000 | get_miss_batch32 | 32 / keys | 1 | 671,283 | 585,808 | 20,977.59 | 18,306.50 |
| hash-map | stable | 10,000 | get_miss_single | 1 / calls | 1 | 184,467 | 98,971 | 184,467 | 98,971 |
| hash-map | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 433,737 | 347,753 | 433,737 | 347,753 |
| hash-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 3,884,580 | 3,798,617 | 121,393.12 | 118,706.78 |
| hash-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 436,632 | 350,648 | 436,632 | 350,648 |
| hash-map | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 436,510 | 350,526 | 436,510 | 350,526 |
| hash-map | stable | 10,000 | is_empty | 1 / calls | 1 | 96,236 | 11,010 | 96,236 | 11,010 |
| hash-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 23,405,108 | 23,319,498 | 2,340.51 | 2,331.95 |
| hash-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 369,989 | 284,373 | 11,562.16 | 8,886.66 |
| hash-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 23,215,428 | 23,129,818 | 2,321.54 | 2,312.98 |
| hash-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 23,166,662 | 23,081,052 | 2,316.67 | 2,308.11 |
| hash-map | stable | 10,000 | len | 1 / calls | 1 | 96,243 | 11,017 | 96,243 | 11,017 |
| hash-map | stable | 10,000 | new_empty | 1 / calls | 1 | 398,978 | 311,379 | 398,978 | 311,379 |
| hash-map | stable | 10,000 | populate | 10,000 / entry | 20 | 253,830,689 | 252,107,286 | 25,383.07 | 25,210.73 |
| hash-map | stable | 10,000 | put_existing_single | 1 / calls | 1 | 433,248 | 347,150 | 433,248 | 347,150 |
| hash-map | stable | 10,000 | put_new_single | 1 / calls | 1 | 436,143 | 350,045 | 436,143 | 350,045 |
| hash-map | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 532,950 | 446,966 | 532,950 | 446,966 |
| hash-map | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 190,435 | 104,451 | 190,435 | 104,451 |
| hash-map | stable | 10,000 | replace_hit_single | 1 / calls | 1 | 434,684 | 348,700 | 434,684 | 348,700 |
| hash-map | stable | 10,000 | replace_miss_single | 1 / calls | 1 | 190,568 | 104,584 | 190,568 | 104,584 |
| hash-map | stable | 10,000 | storage | 1 / calls | 1 | 95,292 | 10,066 | 95,292 | 10,066 |
| hash-map | stable | 10,000 | swap_existing_single | 1 / calls | 1 | 433,732 | 347,748 | 433,732 | 347,748 |
| hash-map | stable | 10,000 | swap_new_single | 1 / calls | 1 | 436,623 | 350,639 | 436,623 | 350,639 |
| hash-map | stable | 10,000 | take_hit_single | 1 / calls | 1 | 532,910 | 446,926 | 532,910 | 446,926 |
| hash-map | stable | 10,000 | take_miss_single | 1 / calls | 1 | 190,391 | 104,407 | 190,391 | 104,407 |
| hash-map | stable | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 4,243,834 | 4,157,850 | 132,619.81 | 129,932.81 |
| hash-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 23,385,111 | 23,299,501 | 2,338.51 | 2,329.95 |
| hash-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 23,166,332 | 23,080,722 | 2,316.63 | 2,308.07 |
| hash-map | stable | 10,000 | upsert_existing_single | 1 / calls | 1 | 434,284 | 348,300 | 434,284 | 348,300 |
| hash-map | stable | 10,000 | upsert_new_single | 1 / calls | 1 | 437,170 | 351,186 | 437,170 | 351,186 |
| hash-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 23,365,126 | 23,279,516 | 2,336.51 | 2,327.95 |
| hash-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 23,306,323 | 23,220,713 | 2,330.63 | 2,322.07 |
| hash-map | stable | 100,000 | all_false | 1 / calls | 1 | 202,780 | 117,284 | 202,780 | 117,284 |
| hash-map | stable | 100,000 | all_true | 1 / calls | 1 | 271,333,554 | 271,248,058 | 271,333,554 | 271,248,058 |
| hash-map | stable | 100,000 | any_false | 1 / calls | 1 | 271,433,506 | 271,348,010 | 271,433,506 | 271,348,010 |
| hash-map | stable | 100,000 | any_true | 1 / calls | 1 | 88,688,105 | 88,602,609 | 88,688,105 | 88,602,609 |
| hash-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 3,174,879,675 | 3,166,453,274 | 31,748.80 | 31,664.53 |
| hash-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 1,235,116 | 1,149,132 | 38,597.38 | 35,910.38 |
| hash-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 185,597 | 99,956 | 185,597 | 99,956 |
| hash-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 185,587 | 99,946 | 185,587 | 99,946 |
| hash-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 272,353,784 | 272,268,174 | 2,723.54 | 2,722.68 |
| hash-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 273,853,782 | 273,768,172 | 2,738.54 | 2,737.68 |
| hash-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 437,302 | 351,318 | 437,302 | 351,318 |
| hash-map | stable | 100,000 | edit_miss_single | 1 / calls | 1 | 192,319 | 106,335 | 192,319 | 106,335 |
| hash-map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 5,832,131 | 5,746,002 | 182,254.09 | 179,562.56 |
| hash-map | stable | 100,000 | find_hit | 1 / calls | 1 | 88,664,165 | 88,578,669 | 88,664,165 | 88,578,669 |
| hash-map | stable | 100,000 | find_miss | 1 / calls | 1 | 271,333,045 | 271,247,435 | 271,333,045 | 271,247,435 |
| hash-map | stable | 100,000 | fold_full | 100,000 / entries | 1 | 280,932,987 | 280,847,377 | 2,809.33 | 2,808.47 |
| hash-map | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 273,633,041 | 273,547,431 | 2,736.33 | 2,735.47 |
| hash-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 787,767 | 702,292 | 24,617.72 | 21,946.62 |
| hash-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 185,395 | 99,899 | 185,395 | 99,899 |
| hash-map | stable | 100,000 | get_key_value_hit | 1 / calls | 1 | 186,606 | 100,965 | 186,606 | 100,965 |
| hash-map | stable | 100,000 | get_key_value_miss | 1 / calls | 1 | 186,220 | 100,579 | 186,220 | 100,579 |
| hash-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 616,832 | 531,357 | 19,276 | 16,604.91 |
| hash-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 185,364 | 99,868 | 185,364 | 99,868 |
| hash-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 436,318 | 350,334 | 436,318 | 350,334 |
| hash-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,278,768 | 6,192,805 | 196,211.50 | 193,525.16 |
| hash-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 438,864 | 352,880 | 438,864 | 352,880 |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 908,549 | 822,565 | 908,549 | 822,565 |
| hash-map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,236 | 11,010 | 96,236 | 11,010 |
| hash-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 274,232,214 | 274,146,604 | 2,742.32 | 2,741.47 |
| hash-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 459,360 | 373,609 | 14,355 | 11,675.28 |
| hash-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 272,332,534 | 272,246,924 | 2,723.33 | 2,722.47 |
| hash-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 271,854,106 | 271,768,496 | 2,718.54 | 2,717.68 |
| hash-map | stable | 100,000 | len | 1 / calls | 1 | 96,243 | 11,017 | 96,243 | 11,017 |
| hash-map | stable | 100,000 | new_empty | 1 / calls | 1 | 398,978 | 311,379 | 398,978 | 311,379 |
| hash-map | stable | 100,000 | populate | 100,000 / entry | 196 | 5,363,289,050 | 5,346,398,516 | 53,632.89 | 53,463.99 |
| hash-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 435,829 | 349,731 | 435,829 | 349,731 |
| hash-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 438,375 | 352,277 | 438,375 | 352,277 |
| hash-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 436,740 | 350,756 | 436,740 | 350,756 |
| hash-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 192,210 | 106,226 | 192,210 | 106,226 |
| hash-map | stable | 100,000 | replace_hit_single | 1 / calls | 1 | 437,265 | 351,281 | 437,265 | 351,281 |
| hash-map | stable | 100,000 | replace_miss_single | 1 / calls | 1 | 192,343 | 106,359 | 192,343 | 106,359 |
| hash-map | stable | 100,000 | storage | 1 / calls | 1 | 95,292 | 10,066 | 95,292 | 10,066 |
| hash-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 436,313 | 350,329 | 436,313 | 350,329 |
| hash-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 438,855 | 352,871 | 438,855 | 352,871 |
| hash-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 436,700 | 350,716 | 436,700 | 350,716 |
| hash-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 192,166 | 106,182 | 192,166 | 106,182 |
| hash-map | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 5,832,041 | 5,746,057 | 182,251.28 | 179,564.28 |
| hash-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 274,032,217 | 273,946,607 | 2,740.32 | 2,739.47 |
| hash-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 271,853,776 | 271,768,166 | 2,718.54 | 2,717.68 |
| hash-map | stable | 100,000 | upsert_existing_single | 1 / calls | 1 | 436,865 | 350,881 | 436,865 | 350,881 |
| hash-map | stable | 100,000 | upsert_new_single | 1 / calls | 1 | 439,402 | 353,418 | 439,402 | 353,418 |
| hash-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 273,832,232 | 273,746,622 | 2,738.32 | 2,737.47 |
| hash-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 273,253,767 | 273,168,157 | 2,732.54 | 2,731.68 |
| hash-set | retained | 100 | all_false | 1 / calls | 1 | 108,796 | 23,522 | 108,796 | 23,522 |
| hash-set | retained | 100 | all_true | 1 / calls | 1 | 235,017 | 149,743 | 235,017 | 149,743 |
| hash-set | retained | 100 | any_false | 1 / calls | 1 | 235,059 | 149,785 | 235,059 | 149,785 |
| hash-set | retained | 100 | any_true | 1 / calls | 1 | 115,032 | 29,758 | 115,032 | 29,758 |
| hash-set | retained | 100 | clear_all_bounded | 100 / entries | 1 | 290,955 | 205,193 | 2,909.55 | 2,051.93 |
| hash-set | retained | 100 | clear_step32 | 32 / entries | 1 | 219,913 | 134,151 | 6,872.28 | 4,192.22 |
| hash-set | retained | 100 | contains_hit_batch32 | 32 / keys | 1 | 180,703 | 95,460 | 5,646.97 | 2,983.12 |
| hash-set | retained | 100 | contains_hit_single | 1 / calls | 1 | 99,046 | 13,772 | 99,046 | 13,772 |
| hash-set | retained | 100 | contains_miss_batch32 | 32 / keys | 1 | 181,855 | 96,612 | 5,682.97 | 3,019.12 |
| hash-set | retained | 100 | contains_miss_single | 1 / calls | 1 | 98,898 | 13,624 | 98,898 | 13,624 |
| hash-set | retained | 100 | extend_mixed32 | 32 / entries | 1 | 490,897 | 405,280 | 15,340.53 | 12,665 |
| hash-set | retained | 100 | find_hit | 1 / calls | 1 | 115,037 | 29,763 | 115,037 | 29,763 |
| hash-set | retained | 100 | find_miss | 1 / calls | 1 | 235,067 | 149,793 | 235,067 | 149,793 |
| hash-set | retained | 100 | fold_full | 100 / entries | 1 | 234,328 | 149,054 | 2,343.28 | 1,490.54 |
| hash-set | retained | 100 | for_each_full | 100 / entries | 1 | 235,211 | 149,937 | 2,352.11 | 1,499.37 |
| hash-set | retained | 100 | get_hit_single | 1 / calls | 1 | 99,090 | 13,816 | 99,090 | 13,816 |
| hash-set | retained | 100 | get_miss_single | 1 / calls | 1 | 98,916 | 13,642 | 98,916 | 13,642 |
| hash-set | retained | 100 | insert_existing_single | 1 / calls | 1 | 102,162 | 16,400 | 102,162 | 16,400 |
| hash-set | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 602,209 | 516,478 | 18,819.03 | 16,139.94 |
| hash-set | retained | 100 | insert_new_single | 1 / calls | 1 | 188,583 | 102,821 | 188,583 | 102,821 |
| hash-set | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 188,959 | 103,197 | 188,959 | 103,197 |
| hash-set | retained | 100 | is_empty | 1 / calls | 1 | 95,097 | 10,207 | 95,097 | 10,207 |
| hash-set | retained | 100 | iter_full | 100 / entries | 1 | 235,137 | 149,863 | 2,351.37 | 1,498.63 |
| hash-set | retained | 100 | iter_prefix32 | 32 / entries | 1 | 153,695 | 68,442 | 4,802.97 | 2,138.81 |
| hash-set | retained | 100 | len | 1 / calls | 1 | 95,106 | 10,216 | 95,106 | 10,216 |
| hash-set | retained | 100 | new_empty | 1 / calls | 1 | 240,839 | 153,576 | 240,839 | 153,576 |
| hash-set | retained | 100 | populate | 100 / entry | 1 | 1,519,940 | 1,434,209 | 15,199.40 | 14,342.09 |
| hash-set | retained | 100 | remove_hit_single | 1 / calls | 1 | 187,087 | 101,325 | 187,087 | 101,325 |
| hash-set | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,017 | 16,255 | 102,017 | 16,255 |
| hash-set | retained | 100 | storage | 1 / calls | 1 | 94,291 | 9,401 | 94,291 | 9,401 |
| hash-set | retained | 100 | take_hit_single | 1 / calls | 1 | 189,563 | 103,801 | 189,563 | 103,801 |
| hash-set | retained | 100 | take_miss_single | 1 / calls | 1 | 98,137 | 12,375 | 98,137 | 12,375 |
| hash-set | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 490,895 | 405,278 | 15,340.47 | 12,664.94 |
| hash-set | retained | 100 | try_next_full | 100 / entries | 1 | 234,147 | 148,873 | 2,341.47 | 1,488.73 |
| hash-set | retained | 10,000 | all_false | 1 / calls | 1 | 360,963 | 275,689 | 360,963 | 275,689 |
| hash-set | retained | 10,000 | all_true | 1 / calls | 1 | 20,437,938 | 20,352,664 | 20,437,938 | 20,352,664 |
| hash-set | retained | 10,000 | any_false | 1 / calls | 1 | 20,447,880 | 20,362,606 | 20,447,880 | 20,362,606 |
| hash-set | retained | 10,000 | any_true | 1 / calls | 1 | 13,485,504 | 13,400,230 | 13,485,504 | 13,400,230 |
| hash-set | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 67,278,334 | 66,420,725 | 6,727.83 | 6,642.07 |
| hash-set | retained | 10,000 | clear_step32 | 32 / entries | 1 | 1,382,352 | 1,296,590 | 43,198.50 | 40,518.44 |
| hash-set | retained | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 1,729,952 | 1,644,823 | 54,061 | 51,400.72 |
| hash-set | retained | 10,000 | contains_hit_single | 1 / calls | 1 | 179,820 | 94,546 | 179,820 | 94,546 |
| hash-set | retained | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 1,646,835 | 1,561,706 | 51,463.59 | 48,803.31 |
| hash-set | retained | 10,000 | contains_miss_single | 1 / calls | 1 | 259,902 | 174,628 | 259,902 | 174,628 |
| hash-set | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,066,754 | 2,980,992 | 95,836.06 | 93,156 |
| hash-set | retained | 10,000 | find_hit | 1 / calls | 1 | 13,485,509 | 13,400,235 | 13,485,509 | 13,400,235 |
| hash-set | retained | 10,000 | find_miss | 1 / calls | 1 | 20,447,888 | 20,362,614 | 20,447,888 | 20,362,614 |
| hash-set | retained | 10,000 | fold_full | 10,000 / entries | 1 | 20,437,129 | 20,351,855 | 2,043.71 | 2,035.19 |
| hash-set | retained | 10,000 | for_each_full | 10,000 / entries | 1 | 20,517,212 | 20,431,938 | 2,051.72 | 2,043.19 |
| hash-set | retained | 10,000 | get_hit_single | 1 / calls | 1 | 179,864 | 94,590 | 179,864 | 94,590 |
| hash-set | retained | 10,000 | get_miss_single | 1 / calls | 1 | 259,920 | 174,646 | 259,920 | 174,646 |
| hash-set | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 185,011 | 99,249 | 185,011 | 99,249 |
| hash-set | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 3,812,284 | 3,726,667 | 119,133.88 | 116,458.34 |
| hash-set | retained | 10,000 | insert_new_single | 1 / calls | 1 | 431,556 | 345,794 | 431,556 | 345,794 |
| hash-set | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 431,668 | 345,906 | 431,668 | 345,906 |
| hash-set | retained | 10,000 | is_empty | 1 / calls | 1 | 95,217 | 10,327 | 95,217 | 10,327 |
| hash-set | retained | 10,000 | iter_full | 10,000 / entries | 1 | 20,586,438 | 20,501,164 | 2,058.64 | 2,050.12 |
| hash-set | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 738,691 | 653,417 | 23,084.09 | 20,419.28 |
| hash-set | retained | 10,000 | len | 1 / calls | 1 | 95,226 | 10,336 | 95,226 | 10,336 |
| hash-set | retained | 10,000 | new_empty | 1 / calls | 1 | 240,839 | 153,576 | 240,839 | 153,576 |
| hash-set | retained | 10,000 | populate | 10,000 / entry | 20 | 234,364,544 | 232,649,858 | 23,436.45 | 23,264.99 |
| hash-set | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 367,411 | 281,649 | 367,411 | 281,649 |
| hash-set | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 265,751 | 179,989 | 265,751 | 179,989 |
| hash-set | retained | 10,000 | storage | 1 / calls | 1 | 94,291 | 9,401 | 94,291 | 9,401 |
| hash-set | retained | 10,000 | take_hit_single | 1 / calls | 1 | 370,665 | 284,903 | 370,665 | 284,903 |
| hash-set | retained | 10,000 | take_miss_single | 1 / calls | 1 | 259,145 | 173,383 | 259,145 | 173,383 |
| hash-set | retained | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,066,948 | 2,981,186 | 95,842.12 | 93,162.06 |
| hash-set | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 20,486,448 | 20,401,174 | 2,048.64 | 2,040.12 |
| hash-set | retained | 100,000 | all_false | 1 / calls | 1 | 358,768 | 273,494 | 358,768 | 273,494 |
| hash-set | retained | 100,000 | all_true | 1 / calls | 1 | 239,075,355 | 238,990,081 | 239,075,355 | 238,990,081 |
| hash-set | retained | 100,000 | any_false | 1 / calls | 1 | 239,175,297 | 239,090,023 | 239,175,297 | 239,090,023 |
| hash-set | retained | 100,000 | any_true | 1 / calls | 1 | 80,501,185 | 80,415,911 | 80,501,185 | 80,415,911 |
| hash-set | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 3,174,976,452 | 3,166,571,787 | 31,749.76 | 31,665.72 |
| hash-set | retained | 100,000 | clear_step32 | 32 / entries | 1 | 1,071,722 | 985,960 | 33,491.31 | 30,811.25 |
| hash-set | retained | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 4,145,602 | 4,060,473 | 129,550.06 | 126,889.78 |
| hash-set | retained | 100,000 | contains_hit_single | 1 / calls | 1 | 340,322 | 255,048 | 340,322 | 255,048 |
| hash-set | retained | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 3,739,235 | 3,654,106 | 116,851.09 | 114,190.81 |
| hash-set | retained | 100,000 | contains_miss_single | 1 / calls | 1 | 340,312 | 255,038 | 340,312 | 255,038 |
| hash-set | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 5,762,271 | 5,676,509 | 180,070.97 | 177,390.91 |
| hash-set | retained | 100,000 | find_hit | 1 / calls | 1 | 80,501,190 | 80,415,916 | 80,501,190 | 80,415,916 |
| hash-set | retained | 100,000 | find_miss | 1 / calls | 1 | 239,175,305 | 239,090,031 | 239,175,305 | 239,090,031 |
| hash-set | retained | 100,000 | fold_full | 100,000 / entries | 1 | 239,074,546 | 238,989,272 | 2,390.75 | 2,389.89 |
| hash-set | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 239,874,629 | 239,789,355 | 2,398.75 | 2,397.89 |
| hash-set | retained | 100,000 | get_hit_single | 1 / calls | 1 | 340,366 | 255,092 | 340,366 | 255,092 |
| hash-set | retained | 100,000 | get_miss_single | 1 / calls | 1 | 340,330 | 255,056 | 340,330 | 255,056 |
| hash-set | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 347,256 | 261,494 | 347,256 | 261,494 |
| hash-set | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,994,443 | 6,908,826 | 218,576.34 | 215,900.81 |
| hash-set | retained | 100,000 | insert_new_single | 1 / calls | 1 | 513,535 | 427,773 | 513,535 | 427,773 |
| hash-set | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 750,529 | 664,767 | 750,529 | 664,767 |
| hash-set | retained | 100,000 | is_empty | 1 / calls | 1 | 95,217 | 10,327 | 95,217 | 10,327 |
| hash-set | retained | 100,000 | iter_full | 100,000 / entries | 1 | 240,573,855 | 240,488,581 | 2,405.74 | 2,404.89 |
| hash-set | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 585,444 | 500,170 | 18,295.12 | 15,630.31 |
| hash-set | retained | 100,000 | len | 1 / calls | 1 | 95,226 | 10,336 | 95,226 | 10,336 |
| hash-set | retained | 100,000 | new_empty | 1 / calls | 1 | 240,839 | 153,576 | 240,839 | 153,576 |
| hash-set | retained | 100,000 | populate | 100,000 / entry | 196 | 5,160,408,302 | 5,143,604,442 | 51,604.08 | 51,436.04 |
| hash-set | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 511,885 | 426,123 | 511,885 | 426,123 |
| hash-set | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 347,264 | 261,502 | 347,264 | 261,502 |
| hash-set | retained | 100,000 | storage | 1 / calls | 1 | 94,291 | 9,401 | 94,291 | 9,401 |
| hash-set | retained | 100,000 | take_hit_single | 1 / calls | 1 | 515,643 | 429,881 | 515,643 | 429,881 |
| hash-set | retained | 100,000 | take_miss_single | 1 / calls | 1 | 339,557 | 253,795 | 339,557 | 253,795 |
| hash-set | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 5,763,307 | 5,677,545 | 180,103.34 | 177,423.28 |
| hash-set | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 239,573,865 | 239,488,591 | 2,395.74 | 2,394.89 |
| hash-set | stable | 100 | all_false | 1 / calls | 1 | 192,595 | 106,985 | 192,595 | 106,985 |
| hash-set | stable | 100 | all_true | 1 / calls | 1 | 325,893 | 240,283 | 325,893 | 240,283 |
| hash-set | stable | 100 | any_false | 1 / calls | 1 | 325,935 | 240,325 | 325,935 | 240,325 |
| hash-set | stable | 100 | any_true | 1 / calls | 1 | 199,318 | 113,708 | 199,318 | 113,708 |
| hash-set | stable | 100 | clear_all_bounded | 100 / entries | 1 | 451,197 | 365,099 | 4,511.97 | 3,650.99 |
| hash-set | stable | 100 | clear_step32 | 32 / entries | 1 | 384,045 | 297,947 | 12,001.41 | 9,310.84 |
| hash-set | stable | 100 | contains_hit_batch32 | 32 / keys | 1 | 292,854 | 207,275 | 9,151.69 | 6,477.34 |
| hash-set | stable | 100 | contains_hit_single | 1 / calls | 1 | 182,829 | 97,219 | 182,829 | 97,219 |
| hash-set | stable | 100 | contains_miss_batch32 | 32 / keys | 1 | 294,006 | 208,427 | 9,187.69 | 6,513.34 |
| hash-set | stable | 100 | contains_miss_single | 1 / calls | 1 | 182,681 | 97,071 | 182,681 | 97,071 |
| hash-set | stable | 100 | extend_mixed32 | 32 / entries | 1 | 680,893 | 594,940 | 21,277.91 | 18,591.88 |
| hash-set | stable | 100 | find_hit | 1 / calls | 1 | 199,323 | 113,713 | 199,323 | 113,713 |
| hash-set | stable | 100 | find_miss | 1 / calls | 1 | 325,943 | 240,333 | 325,943 | 240,333 |
| hash-set | stable | 100 | fold_full | 100 / entries | 1 | 325,204 | 239,594 | 3,252.04 | 2,395.94 |
| hash-set | stable | 100 | for_each_full | 100 / entries | 1 | 326,087 | 240,477 | 3,260.87 | 2,404.77 |
| hash-set | stable | 100 | get_hit_single | 1 / calls | 1 | 182,873 | 97,263 | 182,873 | 97,263 |
| hash-set | stable | 100 | get_miss_single | 1 / calls | 1 | 182,699 | 97,089 | 182,699 | 97,089 |
| hash-set | stable | 100 | insert_existing_single | 1 / calls | 1 | 186,109 | 100,011 | 186,109 | 100,011 |
| hash-set | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 784,927 | 698,860 | 24,528.97 | 21,839.38 |
| hash-set | stable | 100 | insert_new_single | 1 / calls | 1 | 352,488 | 266,390 | 352,488 | 266,390 |
| hash-set | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 352,844 | 266,746 | 352,844 | 266,746 |
| hash-set | stable | 100 | is_empty | 1 / calls | 1 | 96,118 | 10,892 | 96,118 | 10,892 |
| hash-set | stable | 100 | iter_full | 100 / entries | 1 | 326,013 | 240,403 | 3,260.13 | 2,404.03 |
| hash-set | stable | 100 | iter_prefix32 | 32 / entries | 1 | 239,992 | 154,263 | 7,499.75 | 4,820.72 |
| hash-set | stable | 100 | len | 1 / calls | 1 | 96,127 | 10,901 | 96,127 | 10,901 |
| hash-set | stable | 100 | new_empty | 1 / calls | 1 | 399,000 | 311,401 | 399,000 | 311,401 |
| hash-set | stable | 100 | populate | 100 / entry | 1 | 1,740,115 | 1,654,043 | 17,401.15 | 16,540.43 |
| hash-set | stable | 100 | remove_hit_single | 1 / calls | 1 | 350,941 | 264,843 | 350,941 | 264,843 |
| hash-set | stable | 100 | remove_miss_single | 1 / calls | 1 | 185,964 | 99,866 | 185,964 | 99,866 |
| hash-set | stable | 100 | storage | 1 / calls | 1 | 95,312 | 10,086 | 95,312 | 10,086 |
| hash-set | stable | 100 | take_hit_single | 1 / calls | 1 | 354,326 | 268,228 | 354,326 | 268,228 |
| hash-set | stable | 100 | take_miss_single | 1 / calls | 1 | 182,084 | 95,986 | 182,084 | 95,986 |
| hash-set | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 680,891 | 594,938 | 21,277.84 | 18,591.81 |
| hash-set | stable | 100 | try_next_full | 100 / entries | 1 | 325,023 | 239,413 | 3,250.23 | 2,394.13 |
| hash-set | stable | 10,000 | all_false | 1 / calls | 1 | 204,773 | 119,277 | 204,773 | 119,277 |
| hash-set | stable | 10,000 | all_true | 1 / calls | 1 | 22,302,435 | 22,216,939 | 22,302,435 | 22,216,939 |
| hash-set | stable | 10,000 | any_false | 1 / calls | 1 | 22,312,377 | 22,226,881 | 22,312,377 | 22,226,881 |
| hash-set | stable | 10,000 | any_true | 1 / calls | 1 | 14,674,407 | 14,588,911 | 14,674,407 | 14,588,911 |
| hash-set | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 68,312,238 | 67,452,429 | 6,831.22 | 6,745.24 |
| hash-set | stable | 10,000 | clear_step32 | 32 / entries | 1 | 1,385,040 | 1,299,056 | 43,282.50 | 40,595.50 |
| hash-set | stable | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 593,949 | 508,474 | 18,560.91 | 15,889.81 |
| hash-set | stable | 10,000 | contains_hit_single | 1 / calls | 1 | 184,352 | 98,856 | 184,352 | 98,856 |
| hash-set | stable | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 669,371 | 583,896 | 20,917.84 | 18,246.75 |
| hash-set | stable | 10,000 | contains_miss_single | 1 / calls | 1 | 184,434 | 98,938 | 184,434 | 98,938 |
| hash-set | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 2,887,381 | 2,801,252 | 90,230.66 | 87,539.12 |
| hash-set | stable | 10,000 | find_hit | 1 / calls | 1 | 14,674,412 | 14,588,916 | 14,674,412 | 14,588,916 |
| hash-set | stable | 10,000 | find_miss | 1 / calls | 1 | 22,312,385 | 22,226,889 | 22,312,385 | 22,226,889 |
| hash-set | stable | 10,000 | fold_full | 10,000 / entries | 1 | 22,301,860 | 22,216,250 | 2,230.19 | 2,221.62 |
| hash-set | stable | 10,000 | for_each_full | 10,000 / entries | 1 | 22,381,943 | 22,296,333 | 2,238.19 | 2,229.63 |
| hash-set | stable | 10,000 | get_hit_single | 1 / calls | 1 | 184,396 | 98,900 | 184,396 | 98,900 |
| hash-set | stable | 10,000 | get_miss_single | 1 / calls | 1 | 184,452 | 98,956 | 184,452 | 98,956 |
| hash-set | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 189,707 | 103,723 | 189,707 | 103,723 |
| hash-set | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 3,868,125 | 3,782,162 | 120,878.91 | 118,192.56 |
| hash-set | stable | 10,000 | insert_new_single | 1 / calls | 1 | 436,159 | 350,175 | 436,159 | 350,175 |
| hash-set | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 436,037 | 350,053 | 436,037 | 350,053 |
| hash-set | stable | 10,000 | is_empty | 1 / calls | 1 | 96,238 | 11,012 | 96,238 | 11,012 |
| hash-set | stable | 10,000 | iter_full | 10,000 / entries | 1 | 22,451,169 | 22,365,559 | 2,245.12 | 2,236.56 |
| hash-set | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 347,008 | 261,543 | 10,844 | 8,173.22 |
| hash-set | stable | 10,000 | len | 1 / calls | 1 | 96,247 | 11,021 | 96,247 | 11,021 |
| hash-set | stable | 10,000 | new_empty | 1 / calls | 1 | 399,004 | 311,405 | 399,004 | 311,405 |
| hash-set | stable | 10,000 | populate | 10,000 / entry | 20 | 249,270,214 | 247,548,803 | 24,927.02 | 24,754.88 |
| hash-set | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 532,989 | 447,005 | 532,989 | 447,005 |
| hash-set | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 190,447 | 104,463 | 190,447 | 104,463 |
| hash-set | stable | 10,000 | storage | 1 / calls | 1 | 95,312 | 10,086 | 95,312 | 10,086 |
| hash-set | stable | 10,000 | take_hit_single | 1 / calls | 1 | 538,126 | 452,142 | 538,126 | 452,142 |
| hash-set | stable | 10,000 | take_miss_single | 1 / calls | 1 | 183,841 | 97,857 | 183,841 | 97,857 |
| hash-set | stable | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 2,887,607 | 2,801,623 | 90,237.72 | 87,550.72 |
| hash-set | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 22,351,179 | 22,265,569 | 2,235.12 | 2,226.56 |
| hash-set | stable | 100,000 | all_false | 1 / calls | 1 | 202,799 | 117,303 | 202,799 | 117,303 |
| hash-set | stable | 100,000 | all_true | 1 / calls | 1 | 263,181,340 | 263,095,844 | 263,181,340 | 263,095,844 |
| hash-set | stable | 100,000 | any_false | 1 / calls | 1 | 263,281,282 | 263,195,786 | 263,281,282 | 263,195,786 |
| hash-set | stable | 100,000 | any_true | 1 / calls | 1 | 86,637,773 | 86,552,277 | 86,637,773 | 86,552,277 |
| hash-set | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 3,174,885,849 | 3,166,459,448 | 31,748.86 | 31,664.59 |
| hash-set | stable | 100,000 | clear_step32 | 32 / entries | 1 | 1,235,179 | 1,149,195 | 38,599.34 | 35,912.34 |
| hash-set | stable | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 785,183 | 699,708 | 24,536.97 | 21,865.88 |
| hash-set | stable | 100,000 | contains_hit_single | 1 / calls | 1 | 185,341 | 99,845 | 185,341 | 99,845 |
| hash-set | stable | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 614,920 | 529,445 | 19,216.25 | 16,545.16 |
| hash-set | stable | 100,000 | contains_miss_single | 1 / calls | 1 | 185,331 | 99,835 | 185,331 | 99,835 |
| hash-set | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 3,357,156 | 3,271,027 | 104,911.12 | 102,219.59 |
| hash-set | stable | 100,000 | find_hit | 1 / calls | 1 | 86,637,778 | 86,552,282 | 86,637,778 | 86,552,282 |
| hash-set | stable | 100,000 | find_miss | 1 / calls | 1 | 263,281,290 | 263,195,794 | 263,281,290 | 263,195,794 |
| hash-set | stable | 100,000 | fold_full | 100,000 / entries | 1 | 263,180,765 | 263,095,155 | 2,631.81 | 2,630.95 |
| hash-set | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 263,980,848 | 263,895,238 | 2,639.81 | 2,638.95 |
| hash-set | stable | 100,000 | get_hit_single | 1 / calls | 1 | 185,385 | 99,889 | 185,385 | 99,889 |
| hash-set | stable | 100,000 | get_miss_single | 1 / calls | 1 | 185,349 | 99,853 | 185,349 | 99,853 |
| hash-set | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 192,214 | 106,230 | 192,214 | 106,230 |
| hash-set | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,261,753 | 6,175,790 | 195,679.78 | 192,993.44 |
| hash-set | stable | 100,000 | insert_new_single | 1 / calls | 1 | 438,391 | 352,407 | 438,391 | 352,407 |
| hash-set | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 908,081 | 822,097 | 908,081 | 822,097 |
| hash-set | stable | 100,000 | is_empty | 1 / calls | 1 | 96,238 | 11,012 | 96,238 | 11,012 |
| hash-set | stable | 100,000 | iter_full | 100,000 / entries | 1 | 264,680,074 | 264,594,464 | 2,646.80 | 2,645.94 |
| hash-set | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 436,751 | 351,286 | 13,648.47 | 10,977.69 |
| hash-set | stable | 100,000 | len | 1 / calls | 1 | 96,247 | 11,021 | 96,247 | 11,021 |
| hash-set | stable | 100,000 | new_empty | 1 / calls | 1 | 399,004 | 311,405 | 399,004 | 311,405 |
| hash-set | stable | 100,000 | populate | 100,000 / entry | 196 | 5,318,472,508 | 5,301,602,798 | 53,184.73 | 53,016.03 |
| hash-set | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 436,750 | 350,766 | 436,750 | 350,766 |
| hash-set | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 192,222 | 106,238 | 192,222 | 106,238 |
| hash-set | stable | 100,000 | storage | 1 / calls | 1 | 95,312 | 10,086 | 95,312 | 10,086 |
| hash-set | stable | 100,000 | take_hit_single | 1 / calls | 1 | 602,878 | 516,894 | 602,878 | 516,894 |
| hash-set | stable | 100,000 | take_miss_single | 1 / calls | 1 | 184,740 | 98,756 | 184,740 | 98,756 |
| hash-set | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 3,357,154 | 3,271,170 | 104,911.06 | 102,224.06 |
| hash-set | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 263,680,084 | 263,594,474 | 2,636.80 | 2,635.94 |

## Committed memory

Median before → after (net change) for each case. Full counters, all IC capacities and the median of each trial's maximum observed committed snapshot are in the memory CSVs. Missing counters remain unavailable.

| Collection | Placement | Size | Case | Wasm capacity bytes | Stable capacity bytes | Allocated block bytes |
|---|---|---:|---|---:|---:|---:|
| hash-map | retained | 100 | all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | any_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | any_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 23,552 (-4,608) |
| hash-map | retained | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,672 (512) |
| hash-map | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,200 → 28,160 (8,960) |
| hash-map | retained | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-map | retained | 10,000 | all_false | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | all_true | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | any_false | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | any_true | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | clear_all_bounded | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 23,552 (-1,638,912) |
| hash-map | retained | 10,000 | clear_step32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | contains_key_hit | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | contains_key_miss | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | cursor_keys_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | cursor_values_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | edit_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | edit_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | extend_mixed32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | find_hit | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | find_miss | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | fold_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | for_each_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | get_hit_batch32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | get_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | get_key_value_hit | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | get_key_value_miss | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | get_miss_batch32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | get_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | insert_existing_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | insert_new_batch32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,666,560 (4,096) |
| hash-map | retained | 10,000 | insert_new_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | insert_partition_boundary_probe | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | is_empty | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | iter_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | iter_prefix32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | keys_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | keys_try_next_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | len | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | new_empty | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,976 (512) |
| hash-map | retained | 10,000 | populate | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 19,200 → 1,662,464 (1,643,264) |
| hash-map | retained | 10,000 | put_existing_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | put_new_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | remove_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | remove_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | replace_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | replace_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | storage | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | swap_existing_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | swap_new_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | take_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | take_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | try_extend_mixed32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | try_next_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | try_next_key_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | upsert_existing_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | upsert_new_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | values_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 10,000 | values_try_next_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | retained | 100,000 | all_false | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | all_true | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | any_false | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | any_true | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | clear_all_bounded | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 23,552 (-22,020,608) |
| hash-map | retained | 100,000 | clear_step32 | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | contains_key_hit | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | contains_key_miss | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | cursor_keys_full | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | cursor_values_full | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | edit_hit_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | edit_miss_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | extend_mixed32 | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | find_hit | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | find_miss | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | fold_full | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | for_each_full | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | get_hit_batch32 | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | get_hit_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | get_key_value_hit | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | get_key_value_miss | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | get_miss_batch32 | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | get_miss_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | insert_existing_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | insert_new_batch32 | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,048,256 (4,096) |
| hash-map | retained | 100,000 | insert_new_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,048,256 (4,096) |
| hash-map | retained | 100,000 | is_empty | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | iter_full | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | iter_prefix32 | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | keys_full | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | keys_try_next_full | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | len | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | new_empty | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,672 (512) |
| hash-map | retained | 100,000 | populate | 18,153,472 → 40,173,568 (22,020,096) | 65,536 → 65,536 (0) | 19,200 → 22,044,160 (22,024,960) |
| hash-map | retained | 100,000 | put_existing_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | put_new_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | remove_hit_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | remove_miss_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | replace_hit_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | replace_miss_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | storage | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | swap_existing_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | swap_new_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | take_hit_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | take_miss_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | try_extend_mixed32 | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | try_next_full | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | try_next_key_full | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | upsert_existing_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | upsert_new_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | values_full | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | retained | 100,000 | values_try_next_full | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100 | all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | any_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | any_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 23,552 (-4,608) |
| hash-map | stable | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,672 (512) |
| hash-map | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 28,160 (8,960) |
| hash-map | stable | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-map | stable | 10,000 | all_false | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | all_true | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | any_false | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | any_true | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 23,552 (-1,638,912) |
| hash-map | stable | 10,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | find_hit | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | find_miss | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | fold_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,666,560 (4,096) |
| hash-map | stable | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | keys_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | new_empty | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,976 (512) |
| hash-map | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 19,200 → 1,662,464 (1,643,264) |
| hash-map | stable | 10,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | storage | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | values_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 10,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-map | stable | 100,000 | all_false | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | all_true | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | any_false | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | any_true | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 23,552 (-22,020,608) |
| hash-map | stable | 100,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | find_hit | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | find_miss | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | fold_full | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,048,256 (4,096) |
| hash-map | stable | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,048,256 (4,096) |
| hash-map | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | keys_full | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | new_empty | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,672 (512) |
| hash-map | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 23,396,352 (22,020,096) | 19,200 → 22,044,160 (22,024,960) |
| hash-map | stable | 100,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | storage | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | values_full | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-map | stable | 100,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100 | all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | any_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | any_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 23,552 (-4,608) |
| hash-set | retained | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,672 (512) |
| hash-set | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,200 → 28,160 (8,960) |
| hash-set | retained | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,160 → 28,160 (0) |
| hash-set | retained | 10,000 | all_false | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | all_true | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | any_false | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | any_true | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | clear_all_bounded | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 23,552 (-1,638,912) |
| hash-set | retained | 10,000 | clear_step32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | contains_hit_batch32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | contains_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | contains_miss_batch32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | contains_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | extend_mixed32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | find_hit | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | find_miss | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | fold_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | for_each_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | get_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | get_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | insert_existing_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | insert_new_batch32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,666,560 (4,096) |
| hash-set | retained | 10,000 | insert_new_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | insert_partition_boundary_probe | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | is_empty | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | iter_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | iter_prefix32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | len | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | new_empty | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,976 (512) |
| hash-set | retained | 10,000 | populate | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 19,200 → 1,662,464 (1,643,264) |
| hash-set | retained | 10,000 | remove_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | remove_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | storage | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | take_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | take_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | try_extend_mixed32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 10,000 | try_next_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | retained | 100,000 | all_false | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | all_true | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | any_false | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | any_true | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | clear_all_bounded | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 23,552 (-22,020,608) |
| hash-set | retained | 100,000 | clear_step32 | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | contains_hit_batch32 | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | contains_hit_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | contains_miss_batch32 | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | contains_miss_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | extend_mixed32 | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | find_hit | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | find_miss | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | fold_full | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | for_each_full | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | get_hit_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | get_miss_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | insert_existing_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | insert_new_batch32 | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,048,256 (4,096) |
| hash-set | retained | 100,000 | insert_new_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | insert_partition_boundary_probe | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,048,256 (4,096) |
| hash-set | retained | 100,000 | is_empty | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | iter_full | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | iter_prefix32 | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | len | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | new_empty | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,672 (512) |
| hash-set | retained | 100,000 | populate | 18,153,472 → 40,173,568 (22,020,096) | 65,536 → 65,536 (0) | 19,200 → 22,044,160 (22,024,960) |
| hash-set | retained | 100,000 | remove_hit_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | remove_miss_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | storage | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | take_hit_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | take_miss_single | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | try_extend_mixed32 | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | retained | 100,000 | try_next_full | 40,173,568 → 40,173,568 (0) | 65,536 → 65,536 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100 | all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | any_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | any_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 23,552 (-4,608) |
| hash-set | stable | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,672 (512) |
| hash-set | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 28,160 (8,960) |
| hash-set | stable | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,160 → 28,160 (0) |
| hash-set | stable | 10,000 | all_false | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | all_true | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | any_false | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | any_true | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 23,552 (-1,638,912) |
| hash-set | stable | 10,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | find_hit | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | find_miss | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | fold_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,666,560 (4,096) |
| hash-set | stable | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | new_empty | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,976 (512) |
| hash-set | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 19,200 → 1,662,464 (1,643,264) |
| hash-set | stable | 10,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | storage | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 10,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,662,464 → 1,662,464 (0) |
| hash-set | stable | 100,000 | all_false | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | all_true | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | any_false | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | any_true | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 23,552 (-22,020,608) |
| hash-set | stable | 100,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | find_hit | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | find_miss | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | fold_full | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,048,256 (4,096) |
| hash-set | stable | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,048,256 (4,096) |
| hash-set | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | new_empty | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,672 (512) |
| hash-set | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 23,396,352 (22,020,096) | 19,200 → 22,044,160 (22,024,960) |
| hash-set | stable | 100,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | storage | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |
| hash-set | stable | 100,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 23,396,352 → 23,396,352 (0) | 22,044,160 → 22,044,160 (0) |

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
- Archived raw-file SHA-256: `f88dece200cecca844b9a71693555e82dc76ca2b5818319c0315cd6cfa87f7d3` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [hash-map-retained](artifacts/hash-map-retained.wasm) | 1,093,082 | `d3bfef2b234b44ad568d86154f8eae2dba5d8a805e1f308dbcd1b158f738f3dd` |
| [hash-map-stable](artifacts/hash-map-stable.wasm) | 1,093,135 | `623afe80d5d83ee232e9de3fc559b95d343915fa46ee4b0aeb613f560f9d6e7f` |
| [hash-set-retained](artifacts/hash-set-retained.wasm) | 1,073,597 | `4f2d2f871167fd087e47ca1ec32c9410975e35a59a17e382ac6fb451473bc633` |
| [hash-set-stable](artifacts/hash-set-stable.wasm) | 1,073,650 | `cc2a21c782f6809d6e482463c44cfc5ec29d79676628d5957b59ee956b212923` |
