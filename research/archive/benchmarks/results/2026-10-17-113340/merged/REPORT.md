# cdk-rsx collection API benchmark — 2026-10-17 11:34:41 UTC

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
| hash-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 468,196 | 382,434 | 4,681.96 | 3,824.34 |
| hash-map | retained | 100 | clear_step32 | 32 / entries | 1 | 222,589 | 136,827 | 6,955.91 | 4,275.84 |
| hash-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 99,022 | 13,748 | 99,022 | 13,748 |
| hash-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 98,874 | 13,600 | 98,874 | 13,600 |
| hash-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 242,302 | 157,028 | 2,423.02 | 1,570.28 |
| hash-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 243,800 | 158,526 | 2,438 | 1,585.26 |
| hash-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 188,802 | 103,040 | 188,802 | 103,040 |
| hash-map | retained | 100 | edit_miss_single | 1 / calls | 1 | 102,125 | 16,363 | 102,125 | 16,363 |
| hash-map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 609,209 | 523,592 | 19,037.78 | 16,362.25 |
| hash-map | retained | 100 | find_hit | 1 / calls | 1 | 116,630 | 31,356 | 116,630 | 31,356 |
| hash-map | retained | 100 | find_miss | 1 / calls | 1 | 242,552 | 157,278 | 242,552 | 157,278 |
| hash-map | retained | 100 | fold_full | 100 / entries | 1 | 252,094 | 166,820 | 2,520.94 | 1,668.20 |
| hash-map | retained | 100 | for_each_full | 100 / entries | 1 | 244,848 | 159,574 | 2,448.48 | 1,595.74 |
| hash-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 183,159 | 97,916 | 5,723.72 | 3,059.88 |
| hash-map | retained | 100 | get_hit_single | 1 / calls | 1 | 99,096 | 13,822 | 99,096 | 13,822 |
| hash-map | retained | 100 | get_key_value_hit | 1 / calls | 1 | 100,129 | 14,855 | 100,129 | 14,855 |
| hash-map | retained | 100 | get_key_value_miss | 1 / calls | 1 | 99,494 | 14,220 | 99,494 | 14,220 |
| hash-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 183,639 | 98,396 | 5,738.72 | 3,074.88 |
| hash-map | retained | 100 | get_miss_single | 1 / calls | 1 | 98,927 | 13,653 | 98,927 | 13,653 |
| hash-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 187,818 | 102,056 | 187,818 | 102,056 |
| hash-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 655,119 | 569,388 | 20,472.47 | 17,793.38 |
| hash-map | retained | 100 | insert_new_single | 1 / calls | 1 | 190,219 | 104,457 | 190,219 | 104,457 |
| hash-map | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 190,595 | 104,833 | 190,595 | 104,833 |
| hash-map | retained | 100 | is_empty | 1 / calls | 1 | 95,095 | 10,205 | 95,095 | 10,205 |
| hash-map | retained | 100 | iter_full | 100 / entries | 1 | 244,621 | 159,347 | 2,446.21 | 1,593.47 |
| hash-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 174,741 | 89,348 | 5,460.66 | 2,792.12 |
| hash-map | retained | 100 | keys_full | 100 / entries | 1 | 243,041 | 157,767 | 2,430.41 | 1,577.67 |
| hash-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 242,124 | 156,850 | 2,421.24 | 1,568.50 |
| hash-map | retained | 100 | len | 1 / calls | 1 | 95,102 | 10,212 | 95,102 | 10,212 |
| hash-map | retained | 100 | new_empty | 1 / calls | 1 | 246,531 | 159,268 | 246,531 | 159,268 |
| hash-map | retained | 100 | populate | 100 / entry | 1 | 1,988,301 | 1,902,593 | 19,883.01 | 19,025.93 |
| hash-map | retained | 100 | put_existing_single | 1 / calls | 1 | 187,104 | 101,342 | 187,104 | 101,342 |
| hash-map | retained | 100 | put_new_single | 1 / calls | 1 | 189,505 | 103,743 | 189,505 | 103,743 |
| hash-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 188,240 | 102,478 | 188,240 | 102,478 |
| hash-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,016 | 16,254 | 102,016 | 16,254 |
| hash-map | retained | 100 | replace_hit_single | 1 / calls | 1 | 188,765 | 103,003 | 188,765 | 103,003 |
| hash-map | retained | 100 | replace_miss_single | 1 / calls | 1 | 102,149 | 16,387 | 102,149 | 16,387 |
| hash-map | retained | 100 | storage | 1 / calls | 1 | 94,271 | 9,381 | 94,271 | 9,381 |
| hash-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 187,813 | 102,051 | 187,813 | 102,051 |
| hash-map | retained | 100 | swap_new_single | 1 / calls | 1 | 190,210 | 104,448 | 190,210 | 104,448 |
| hash-map | retained | 100 | take_hit_single | 1 / calls | 1 | 188,200 | 102,438 | 188,200 | 102,438 |
| hash-map | retained | 100 | take_miss_single | 1 / calls | 1 | 101,972 | 16,210 | 101,972 | 16,210 |
| hash-map | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 609,119 | 523,502 | 19,034.97 | 16,359.44 |
| hash-map | retained | 100 | try_next_full | 100 / entries | 1 | 244,424 | 159,150 | 2,444.24 | 1,591.50 |
| hash-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 241,794 | 156,520 | 2,417.94 | 1,565.20 |
| hash-map | retained | 100 | upsert_existing_single | 1 / calls | 1 | 188,365 | 102,603 | 188,365 | 102,603 |
| hash-map | retained | 100 | upsert_new_single | 1 / calls | 1 | 190,757 | 104,995 | 190,757 | 104,995 |
| hash-map | retained | 100 | values_full | 100 / entries | 1 | 244,239 | 158,965 | 2,442.39 | 1,589.65 |
| hash-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 243,185 | 157,911 | 2,431.85 | 1,579.11 |
| hash-map | retained | 10,000 | all_false | 1 / calls | 1 | 198,235 | 112,961 | 198,235 | 112,961 |
| hash-map | retained | 10,000 | all_true | 1 / calls | 1 | 21,604,957 | 21,519,683 | 21,604,957 | 21,519,683 |
| hash-map | retained | 10,000 | any_false | 1 / calls | 1 | 21,614,909 | 21,529,635 | 21,614,909 | 21,529,635 |
| hash-map | retained | 10,000 | any_true | 1 / calls | 1 | 14,642,285 | 14,557,011 | 14,642,285 | 14,557,011 |
| hash-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 87,676,215 | 86,818,606 | 8,767.62 | 8,681.86 |
| hash-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 360,247 | 274,485 | 11,257.72 | 8,577.66 |
| hash-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 259,796 | 174,522 | 259,796 | 174,522 |
| hash-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 259,878 | 174,604 | 259,878 | 174,604 |
| hash-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 21,705,973 | 21,620,699 | 2,170.60 | 2,162.07 |
| hash-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 21,855,971 | 21,770,697 | 2,185.60 | 2,177.07 |
| hash-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 431,281 | 345,519 | 431,281 | 345,519 |
| hash-map | retained | 10,000 | edit_miss_single | 1 / calls | 1 | 265,859 | 180,097 | 265,859 | 180,097 |
| hash-map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 4,267,473 | 4,181,711 | 133,358.53 | 130,678.47 |
| hash-map | retained | 10,000 | find_hit | 1 / calls | 1 | 14,637,307 | 14,552,033 | 14,637,307 | 14,552,033 |
| hash-map | retained | 10,000 | find_miss | 1 / calls | 1 | 21,604,214 | 21,518,940 | 21,604,214 | 21,518,940 |
| hash-map | retained | 10,000 | fold_full | 10,000 / entries | 1 | 22,564,156 | 22,478,882 | 2,256.42 | 2,247.89 |
| hash-map | retained | 10,000 | for_each_full | 10,000 / entries | 1 | 21,834,210 | 21,748,936 | 2,183.42 | 2,174.89 |
| hash-map | retained | 10,000 | get_hit_batch32 | 32 / keys | 1 | 2,132,148 | 2,047,019 | 66,629.62 | 63,969.34 |
| hash-map | retained | 10,000 | get_hit_single | 1 / calls | 1 | 259,870 | 174,596 | 259,870 | 174,596 |
| hash-map | retained | 10,000 | get_key_value_hit | 1 / calls | 1 | 260,805 | 175,531 | 260,805 | 175,531 |
| hash-map | retained | 10,000 | get_key_value_miss | 1 / calls | 1 | 260,511 | 175,237 | 260,511 | 175,237 |
| hash-map | retained | 10,000 | get_miss_batch32 | 32 / keys | 1 | 1,893,846 | 1,808,717 | 59,182.69 | 56,522.41 |
| hash-map | retained | 10,000 | get_miss_single | 1 / calls | 1 | 259,931 | 174,657 | 259,931 | 174,657 |
| hash-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 430,297 | 344,535 | 430,297 | 344,535 |
| hash-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,460,133 | 4,374,516 | 139,379.16 | 136,703.62 |
| hash-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 433,192 | 347,430 | 433,192 | 347,430 |
| hash-map | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 433,304 | 347,542 | 433,304 | 347,542 |
| hash-map | retained | 10,000 | is_empty | 1 / calls | 1 | 95,215 | 10,325 | 95,215 | 10,325 |
| hash-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 21,893,383 | 21,808,109 | 2,189.34 | 2,180.81 |
| hash-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 247,688 | 162,170 | 7,740.25 | 5,067.81 |
| hash-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 21,703,703 | 21,618,429 | 2,170.37 | 2,161.84 |
| hash-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 21,656,295 | 21,571,021 | 2,165.63 | 2,157.10 |
| hash-map | retained | 10,000 | len | 1 / calls | 1 | 95,222 | 10,332 | 95,222 | 10,332 |
| hash-map | retained | 10,000 | new_empty | 1 / calls | 1 | 566,360 | 479,097 | 566,360 | 479,097 |
| hash-map | retained | 10,000 | populate | 10,000 / entry | 20 | 273,816,586 | 272,099,908 | 27,381.66 | 27,209.99 |
| hash-map | retained | 10,000 | put_existing_single | 1 / calls | 1 | 429,583 | 343,821 | 429,583 | 343,821 |
| hash-map | retained | 10,000 | put_new_single | 1 / calls | 1 | 432,478 | 346,716 | 432,478 | 346,716 |
| hash-map | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 529,669 | 443,907 | 529,669 | 443,907 |
| hash-map | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 265,750 | 179,988 | 265,750 | 179,988 |
| hash-map | retained | 10,000 | replace_hit_single | 1 / calls | 1 | 431,244 | 345,482 | 431,244 | 345,482 |
| hash-map | retained | 10,000 | replace_miss_single | 1 / calls | 1 | 265,883 | 180,121 | 265,883 | 180,121 |
| hash-map | retained | 10,000 | storage | 1 / calls | 1 | 94,271 | 9,381 | 94,271 | 9,381 |
| hash-map | retained | 10,000 | swap_existing_single | 1 / calls | 1 | 430,292 | 344,530 | 430,292 | 344,530 |
| hash-map | retained | 10,000 | swap_new_single | 1 / calls | 1 | 433,183 | 347,421 | 433,183 | 347,421 |
| hash-map | retained | 10,000 | take_hit_single | 1 / calls | 1 | 529,629 | 443,867 | 529,629 | 443,867 |
| hash-map | retained | 10,000 | take_miss_single | 1 / calls | 1 | 265,706 | 179,944 | 265,706 | 179,944 |
| hash-map | retained | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 4,271,661 | 4,185,899 | 133,489.41 | 130,809.34 |
| hash-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 21,873,386 | 21,788,112 | 2,187.34 | 2,178.81 |
| hash-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 21,655,965 | 21,570,691 | 2,165.60 | 2,157.07 |
| hash-map | retained | 10,000 | upsert_existing_single | 1 / calls | 1 | 430,844 | 345,082 | 430,844 | 345,082 |
| hash-map | retained | 10,000 | upsert_new_single | 1 / calls | 1 | 433,730 | 347,968 | 433,730 | 347,968 |
| hash-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 21,853,401 | 21,768,127 | 2,185.34 | 2,176.81 |
| hash-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 21,795,956 | 21,710,682 | 2,179.60 | 2,171.07 |
| hash-map | retained | 100,000 | all_false | 1 / calls | 1 | 279,992 | 194,718 | 279,992 | 194,718 |
| hash-map | retained | 100,000 | all_true | 1 / calls | 1 | 126,344,567 | 126,259,293 | 126,344,567 | 126,259,293 |
| hash-map | retained | 100,000 | any_false | 1 / calls | 1 | 126,444,519 | 126,359,245 | 126,444,519 | 126,359,245 |
| hash-map | retained | 100,000 | any_true | 1 / calls | 1 | 36,807,483 | 36,722,209 | 36,807,483 | 36,722,209 |
| hash-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 586,872,431 | 578,467,766 | 5,868.72 | 5,784.68 |
| hash-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 691,921 | 606,159 | 21,622.53 | 18,942.47 |
| hash-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 260,072 | 174,798 | 260,072 | 174,798 |
| hash-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 260,706 | 175,432 | 260,706 | 175,432 |
| hash-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 127,345,835 | 127,260,561 | 1,273.46 | 1,272.61 |
| hash-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 128,845,833 | 128,760,559 | 1,288.46 | 1,287.61 |
| hash-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 437,838 | 352,076 | 437,838 | 352,076 |
| hash-map | retained | 100,000 | edit_miss_single | 1 / calls | 1 | 269,104 | 183,342 | 269,104 | 183,342 |
| hash-map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 6,283,695 | 6,197,933 | 196,365.47 | 193,685.41 |
| hash-map | retained | 100,000 | find_hit | 1 / calls | 1 | 36,783,536 | 36,698,262 | 36,783,536 | 36,698,262 |
| hash-map | retained | 100,000 | find_miss | 1 / calls | 1 | 126,343,824 | 126,258,550 | 126,343,824 | 126,258,550 |
| hash-map | retained | 100,000 | fold_full | 100,000 / entries | 1 | 135,943,766 | 135,858,492 | 1,359.44 | 1,358.58 |
| hash-map | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 128,643,820 | 128,558,546 | 1,286.44 | 1,285.59 |
| hash-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 2,307,350 | 2,222,221 | 72,104.69 | 69,444.41 |
| hash-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 260,146 | 174,872 | 260,146 | 174,872 |
| hash-map | retained | 100,000 | get_key_value_hit | 1 / calls | 1 | 261,081 | 175,807 | 261,081 | 175,807 |
| hash-map | retained | 100,000 | get_key_value_miss | 1 / calls | 1 | 261,339 | 176,065 | 261,339 | 176,065 |
| hash-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 2,561,542 | 2,476,413 | 80,048.19 | 77,387.91 |
| hash-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 260,759 | 175,485 | 260,759 | 175,485 |
| hash-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 436,854 | 351,092 | 436,854 | 351,092 |
| hash-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,086,659 | 6,001,042 | 190,208.09 | 187,532.56 |
| hash-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 439,040 | 353,278 | 439,040 | 353,278 |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 597,649 | 511,887 | 597,649 | 511,887 |
| hash-map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,215 | 10,325 | 95,215 | 10,325 |
| hash-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 129,242,993 | 129,157,719 | 1,292.43 | 1,291.58 |
| hash-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 416,456 | 330,938 | 13,014.25 | 10,341.81 |
| hash-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 127,343,313 | 127,258,039 | 1,273.43 | 1,272.58 |
| hash-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 126,846,157 | 126,760,883 | 1,268.46 | 1,267.61 |
| hash-map | retained | 100,000 | len | 1 / calls | 1 | 95,222 | 10,332 | 95,222 | 10,332 |
| hash-map | retained | 100,000 | new_empty | 1 / calls | 1 | 568,239 | 480,976 | 568,239 | 480,976 |
| hash-map | retained | 100,000 | populate | 100,000 / entry | 196 | 3,784,809,517 | 3,767,984,833 | 37,848.10 | 37,679.85 |
| hash-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 436,140 | 350,378 | 436,140 | 350,378 |
| hash-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 438,326 | 352,564 | 438,326 | 352,564 |
| hash-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 437,276 | 351,514 | 437,276 | 351,514 |
| hash-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 268,995 | 183,233 | 268,995 | 183,233 |
| hash-map | retained | 100,000 | replace_hit_single | 1 / calls | 1 | 437,801 | 352,039 | 437,801 | 352,039 |
| hash-map | retained | 100,000 | replace_miss_single | 1 / calls | 1 | 269,128 | 183,366 | 269,128 | 183,366 |
| hash-map | retained | 100,000 | storage | 1 / calls | 1 | 94,271 | 9,381 | 94,271 | 9,381 |
| hash-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 436,849 | 351,087 | 436,849 | 351,087 |
| hash-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 439,031 | 353,269 | 439,031 | 353,269 |
| hash-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 437,236 | 351,474 | 437,236 | 351,474 |
| hash-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 268,951 | 183,189 | 268,951 | 183,189 |
| hash-map | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 6,293,827 | 6,208,065 | 196,682.09 | 194,002.03 |
| hash-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 129,042,996 | 128,957,722 | 1,290.43 | 1,289.58 |
| hash-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 126,845,827 | 126,760,553 | 1,268.46 | 1,267.61 |
| hash-map | retained | 100,000 | upsert_existing_single | 1 / calls | 1 | 437,401 | 351,639 | 437,401 | 351,639 |
| hash-map | retained | 100,000 | upsert_new_single | 1 / calls | 1 | 439,578 | 353,816 | 439,578 | 353,816 |
| hash-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 128,843,011 | 128,757,737 | 1,288.43 | 1,287.58 |
| hash-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 128,245,818 | 128,160,544 | 1,282.46 | 1,281.61 |
| hash-map | stable | 100 | all_false | 1 / calls | 1 | 193,773 | 108,166 | 193,773 | 108,166 |
| hash-map | stable | 100 | all_true | 1 / calls | 1 | 339,924 | 254,332 | 339,924 | 254,332 |
| hash-map | stable | 100 | any_false | 1 / calls | 1 | 339,976 | 254,384 | 339,976 | 254,384 |
| hash-map | stable | 100 | any_true | 1 / calls | 1 | 201,216 | 115,609 | 201,216 | 115,609 |
| hash-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 473,898 | 387,803 | 4,738.98 | 3,878.03 |
| hash-map | stable | 100 | clear_step32 | 32 / entries | 1 | 389,569 | 303,474 | 12,174.03 | 9,483.56 |
| hash-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 183,973 | 98,353 | 183,973 | 98,353 |
| hash-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 183,825 | 98,205 | 183,825 | 98,205 |
| hash-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 339,051 | 253,459 | 3,390.51 | 2,534.59 |
| hash-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 340,549 | 254,957 | 3,405.49 | 2,549.57 |
| hash-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 353,813 | 267,718 | 353,813 | 267,718 |
| hash-map | stable | 100 | edit_miss_single | 1 / calls | 1 | 187,229 | 101,134 | 187,229 | 101,134 |
| hash-map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 823,325 | 737,341 | 25,728.91 | 23,041.91 |
| hash-map | stable | 100 | find_hit | 1 / calls | 1 | 202,422 | 116,815 | 202,422 | 116,815 |
| hash-map | stable | 100 | find_miss | 1 / calls | 1 | 339,301 | 253,709 | 339,301 | 253,709 |
| hash-map | stable | 100 | fold_full | 100 / entries | 1 | 348,843 | 263,251 | 3,488.43 | 2,632.51 |
| hash-map | stable | 100 | for_each_full | 100 / entries | 1 | 341,597 | 256,005 | 3,415.97 | 2,560.05 |
| hash-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 320,997 | 235,387 | 10,031.16 | 7,355.84 |
| hash-map | stable | 100 | get_hit_single | 1 / calls | 1 | 184,047 | 98,440 | 184,047 | 98,440 |
| hash-map | stable | 100 | get_key_value_hit | 1 / calls | 1 | 185,080 | 99,460 | 185,080 | 99,460 |
| hash-map | stable | 100 | get_key_value_miss | 1 / calls | 1 | 184,445 | 98,825 | 184,445 | 98,825 |
| hash-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 321,477 | 235,867 | 10,046.16 | 7,370.84 |
| hash-map | stable | 100 | get_miss_single | 1 / calls | 1 | 183,878 | 98,271 | 183,878 | 98,271 |
| hash-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 352,829 | 266,734 | 352,829 | 266,734 |
| hash-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 868,411 | 782,313 | 27,137.84 | 24,447.28 |
| hash-map | stable | 100 | insert_new_single | 1 / calls | 1 | 355,215 | 269,120 | 355,215 | 269,120 |
| hash-map | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 355,591 | 269,496 | 355,591 | 269,496 |
| hash-map | stable | 100 | is_empty | 1 / calls | 1 | 96,116 | 10,890 | 96,116 | 10,890 |
| hash-map | stable | 100 | iter_full | 100 / entries | 1 | 341,370 | 255,778 | 3,413.70 | 2,557.78 |
| hash-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 263,068 | 177,221 | 8,220.88 | 5,538.16 |
| hash-map | stable | 100 | keys_full | 100 / entries | 1 | 339,790 | 254,198 | 3,397.90 | 2,541.98 |
| hash-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 338,873 | 253,281 | 3,388.73 | 2,532.81 |
| hash-map | stable | 100 | len | 1 / calls | 1 | 96,123 | 10,897 | 96,123 | 10,897 |
| hash-map | stable | 100 | new_empty | 1 / calls | 1 | 402,126 | 314,527 | 402,126 | 314,527 |
| hash-map | stable | 100 | populate | 100 / entry | 1 | 2,098,025 | 2,011,971 | 20,980.25 | 20,119.71 |
| hash-map | stable | 100 | put_existing_single | 1 / calls | 1 | 352,115 | 266,020 | 352,115 | 266,020 |
| hash-map | stable | 100 | put_new_single | 1 / calls | 1 | 354,501 | 268,406 | 354,501 | 268,406 |
| hash-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 353,251 | 267,156 | 353,251 | 267,156 |
| hash-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 187,120 | 101,025 | 187,120 | 101,025 |
| hash-map | stable | 100 | replace_hit_single | 1 / calls | 1 | 353,776 | 267,681 | 353,776 | 267,681 |
| hash-map | stable | 100 | replace_miss_single | 1 / calls | 1 | 187,253 | 101,158 | 187,253 | 101,158 |
| hash-map | stable | 100 | storage | 1 / calls | 1 | 95,292 | 10,066 | 95,292 | 10,066 |
| hash-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 352,824 | 266,729 | 352,824 | 266,729 |
| hash-map | stable | 100 | swap_new_single | 1 / calls | 1 | 355,206 | 269,111 | 355,206 | 269,111 |
| hash-map | stable | 100 | take_hit_single | 1 / calls | 1 | 353,211 | 267,116 | 353,211 | 267,116 |
| hash-map | stable | 100 | take_miss_single | 1 / calls | 1 | 187,076 | 100,981 | 187,076 | 100,981 |
| hash-map | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 823,235 | 737,251 | 25,726.09 | 23,039.09 |
| hash-map | stable | 100 | try_next_full | 100 / entries | 1 | 341,173 | 255,581 | 3,411.73 | 2,555.81 |
| hash-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 338,543 | 252,951 | 3,385.43 | 2,529.51 |
| hash-map | stable | 100 | upsert_existing_single | 1 / calls | 1 | 353,376 | 267,281 | 353,376 | 267,281 |
| hash-map | stable | 100 | upsert_new_single | 1 / calls | 1 | 355,753 | 269,658 | 355,753 | 269,658 |
| hash-map | stable | 100 | values_full | 100 / entries | 1 | 340,988 | 255,396 | 3,409.88 | 2,553.96 |
| hash-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 339,934 | 254,342 | 3,399.34 | 2,543.42 |
| hash-map | stable | 10,000 | all_false | 1 / calls | 1 | 203,763 | 118,143 | 203,763 | 118,143 |
| hash-map | stable | 10,000 | all_true | 1 / calls | 1 | 24,639,957 | 24,554,337 | 24,639,957 | 24,554,337 |
| hash-map | stable | 10,000 | any_false | 1 / calls | 1 | 24,649,909 | 24,564,289 | 24,649,909 | 24,564,289 |
| hash-map | stable | 10,000 | any_true | 1 / calls | 1 | 16,579,574 | 16,493,954 | 16,579,574 | 16,493,954 |
| hash-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 89,764,244 | 88,903,195 | 8,976.42 | 8,890.32 |
| hash-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 524,831 | 438,723 | 16,400.97 | 13,710.09 |
| hash-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 186,524 | 100,883 | 186,524 | 100,883 |
| hash-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 186,606 | 100,965 | 186,606 | 100,965 |
| hash-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 24,740,977 | 24,655,357 | 2,474.10 | 2,465.54 |
| hash-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 24,890,975 | 24,805,355 | 2,489.10 | 2,480.54 |
| hash-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 438,038 | 351,930 | 438,038 | 351,930 |
| hash-map | stable | 10,000 | edit_miss_single | 1 / calls | 1 | 192,709 | 106,601 | 192,709 | 106,601 |
| hash-map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 4,292,723 | 4,206,594 | 134,147.59 | 131,456.06 |
| hash-map | stable | 10,000 | find_hit | 1 / calls | 1 | 16,574,596 | 16,488,976 | 16,574,596 | 16,488,976 |
| hash-map | stable | 10,000 | find_miss | 1 / calls | 1 | 24,639,214 | 24,553,594 | 24,639,214 | 24,553,594 |
| hash-map | stable | 10,000 | fold_full | 10,000 / entries | 1 | 25,599,156 | 25,513,536 | 2,559.92 | 2,551.35 |
| hash-map | stable | 10,000 | for_each_full | 10,000 / entries | 1 | 24,869,210 | 24,783,590 | 2,486.92 | 2,478.36 |
| hash-map | stable | 10,000 | get_hit_batch32 | 32 / keys | 1 | 562,183 | 476,712 | 17,568.22 | 14,897.25 |
| hash-map | stable | 10,000 | get_hit_single | 1 / calls | 1 | 186,567 | 100,947 | 186,567 | 100,947 |
| hash-map | stable | 10,000 | get_key_value_hit | 1 / calls | 1 | 187,533 | 101,892 | 187,533 | 101,892 |
| hash-map | stable | 10,000 | get_key_value_miss | 1 / calls | 1 | 187,239 | 101,598 | 187,239 | 101,598 |
| hash-map | stable | 10,000 | get_miss_batch32 | 32 / keys | 1 | 720,397 | 634,926 | 22,512.41 | 19,841.44 |
| hash-map | stable | 10,000 | get_miss_single | 1 / calls | 1 | 186,628 | 101,008 | 186,628 | 101,008 |
| hash-map | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 437,054 | 350,946 | 437,054 | 350,946 |
| hash-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,881,291 | 4,795,332 | 152,540.34 | 149,854.12 |
| hash-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 439,949 | 353,841 | 439,949 | 353,841 |
| hash-map | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 440,061 | 353,953 | 440,061 | 353,953 |
| hash-map | stable | 10,000 | is_empty | 1 / calls | 1 | 96,236 | 11,010 | 96,236 | 11,010 |
| hash-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 24,928,383 | 24,842,763 | 2,492.84 | 2,484.28 |
| hash-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 253,249 | 167,509 | 7,914.03 | 5,234.66 |
| hash-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 24,738,703 | 24,653,083 | 2,473.87 | 2,465.31 |
| hash-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 24,691,299 | 24,605,679 | 2,469.13 | 2,460.57 |
| hash-map | stable | 10,000 | len | 1 / calls | 1 | 96,243 | 11,017 | 96,243 | 11,017 |
| hash-map | stable | 10,000 | new_empty | 1 / calls | 1 | 402,130 | 314,531 | 402,130 | 314,531 |
| hash-map | stable | 10,000 | populate | 10,000 / entry | 20 | 301,495,671 | 299,771,786 | 30,149.57 | 29,977.18 |
| hash-map | stable | 10,000 | put_existing_single | 1 / calls | 1 | 436,340 | 350,232 | 436,340 | 350,232 |
| hash-map | stable | 10,000 | put_new_single | 1 / calls | 1 | 439,235 | 353,127 | 439,235 | 353,127 |
| hash-map | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 698,937 | 612,829 | 698,937 | 612,829 |
| hash-map | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 192,600 | 106,492 | 192,600 | 106,492 |
| hash-map | stable | 10,000 | replace_hit_single | 1 / calls | 1 | 438,001 | 351,893 | 438,001 | 351,893 |
| hash-map | stable | 10,000 | replace_miss_single | 1 / calls | 1 | 192,733 | 106,625 | 192,733 | 106,625 |
| hash-map | stable | 10,000 | storage | 1 / calls | 1 | 95,292 | 10,066 | 95,292 | 10,066 |
| hash-map | stable | 10,000 | swap_existing_single | 1 / calls | 1 | 437,049 | 350,941 | 437,049 | 350,941 |
| hash-map | stable | 10,000 | swap_new_single | 1 / calls | 1 | 439,940 | 353,832 | 439,940 | 353,832 |
| hash-map | stable | 10,000 | take_hit_single | 1 / calls | 1 | 698,897 | 612,789 | 698,897 | 612,789 |
| hash-map | stable | 10,000 | take_miss_single | 1 / calls | 1 | 192,556 | 106,448 | 192,556 | 106,448 |
| hash-map | stable | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 4,282,520 | 4,196,412 | 133,828.75 | 131,137.88 |
| hash-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 24,908,386 | 24,822,766 | 2,490.84 | 2,482.28 |
| hash-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 24,690,969 | 24,605,349 | 2,469.10 | 2,460.53 |
| hash-map | stable | 10,000 | upsert_existing_single | 1 / calls | 1 | 437,601 | 351,493 | 437,601 | 351,493 |
| hash-map | stable | 10,000 | upsert_new_single | 1 / calls | 1 | 440,487 | 354,379 | 440,487 | 354,379 |
| hash-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 24,888,401 | 24,802,781 | 2,488.84 | 2,480.28 |
| hash-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 24,830,960 | 24,745,340 | 2,483.10 | 2,474.53 |
| hash-map | stable | 100,000 | all_false | 1 / calls | 1 | 204,964 | 119,344 | 204,964 | 119,344 |
| hash-map | stable | 100,000 | all_true | 1 / calls | 1 | 132,735,509 | 132,649,889 | 132,735,509 | 132,649,889 |
| hash-map | stable | 100,000 | any_false | 1 / calls | 1 | 132,835,461 | 132,749,841 | 132,835,461 | 132,749,841 |
| hash-map | stable | 100,000 | any_true | 1 / calls | 1 | 38,015,232 | 37,929,612 | 38,015,232 | 37,929,612 |
| hash-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 597,362,057 | 588,923,504 | 5,973.62 | 5,889.24 |
| hash-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 858,067 | 771,959 | 26,814.59 | 24,123.72 |
| hash-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 186,800 | 101,159 | 186,800 | 101,159 |
| hash-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 187,434 | 101,793 | 187,434 | 101,793 |
| hash-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 133,736,785 | 133,651,165 | 1,337.37 | 1,336.51 |
| hash-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 135,236,783 | 135,151,163 | 1,352.37 | 1,351.51 |
| hash-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 444,080 | 357,972 | 444,080 | 357,972 |
| hash-map | stable | 100,000 | edit_miss_single | 1 / calls | 1 | 195,439 | 109,331 | 195,439 | 109,331 |
| hash-map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 6,154,016 | 6,067,887 | 192,313 | 189,621.47 |
| hash-map | stable | 100,000 | find_hit | 1 / calls | 1 | 37,991,285 | 37,905,665 | 37,991,285 | 37,905,665 |
| hash-map | stable | 100,000 | find_miss | 1 / calls | 1 | 132,734,766 | 132,649,146 | 132,734,766 | 132,649,146 |
| hash-map | stable | 100,000 | fold_full | 100,000 / entries | 1 | 142,334,708 | 142,249,088 | 1,423.35 | 1,422.49 |
| hash-map | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 135,034,762 | 134,949,142 | 1,350.35 | 1,349.49 |
| hash-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 902,611 | 817,140 | 28,206.59 | 25,535.62 |
| hash-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 186,843 | 101,223 | 186,843 | 101,223 |
| hash-map | stable | 100,000 | get_key_value_hit | 1 / calls | 1 | 187,809 | 102,168 | 187,809 | 102,168 |
| hash-map | stable | 100,000 | get_key_value_miss | 1 / calls | 1 | 188,067 | 102,426 | 188,067 | 102,426 |
| hash-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 675,932 | 590,461 | 21,122.88 | 18,451.91 |
| hash-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 187,456 | 101,836 | 187,456 | 101,836 |
| hash-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 443,096 | 356,988 | 443,096 | 356,988 |
| hash-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,337,951 | 6,251,992 | 198,060.97 | 195,374.75 |
| hash-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 444,206 | 358,098 | 444,206 | 358,098 |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 443,908 | 357,800 | 443,908 | 357,800 |
| hash-map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,236 | 11,010 | 96,236 | 11,010 |
| hash-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 135,633,935 | 135,548,315 | 1,356.34 | 1,355.48 |
| hash-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 262,336 | 176,451 | 8,198 | 5,514.09 |
| hash-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 133,734,255 | 133,648,635 | 1,337.34 | 1,336.49 |
| hash-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 133,237,107 | 133,151,487 | 1,332.37 | 1,331.51 |
| hash-map | stable | 100,000 | len | 1 / calls | 1 | 96,243 | 11,017 | 96,243 | 11,017 |
| hash-map | stable | 100,000 | new_empty | 1 / calls | 1 | 402,130 | 314,531 | 402,130 | 314,531 |
| hash-map | stable | 100,000 | populate | 100,000 / entry | 196 | 4,150,776,295 | 4,133,880,526 | 41,507.76 | 41,338.81 |
| hash-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 442,382 | 356,274 | 442,382 | 356,274 |
| hash-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 443,492 | 357,384 | 443,492 | 357,384 |
| hash-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 443,518 | 357,410 | 443,518 | 357,410 |
| hash-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 195,330 | 109,222 | 195,330 | 109,222 |
| hash-map | stable | 100,000 | replace_hit_single | 1 / calls | 1 | 444,043 | 357,935 | 444,043 | 357,935 |
| hash-map | stable | 100,000 | replace_miss_single | 1 / calls | 1 | 195,463 | 109,355 | 195,463 | 109,355 |
| hash-map | stable | 100,000 | storage | 1 / calls | 1 | 95,292 | 10,066 | 95,292 | 10,066 |
| hash-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 443,091 | 356,983 | 443,091 | 356,983 |
| hash-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 444,197 | 358,089 | 444,197 | 358,089 |
| hash-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 443,478 | 357,370 | 443,478 | 357,370 |
| hash-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 195,286 | 109,178 | 195,286 | 109,178 |
| hash-map | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 6,123,398 | 6,037,290 | 191,356.19 | 188,665.31 |
| hash-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 135,433,938 | 135,348,318 | 1,354.34 | 1,353.48 |
| hash-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 133,236,777 | 133,151,157 | 1,332.37 | 1,331.51 |
| hash-map | stable | 100,000 | upsert_existing_single | 1 / calls | 1 | 443,643 | 357,535 | 443,643 | 357,535 |
| hash-map | stable | 100,000 | upsert_new_single | 1 / calls | 1 | 444,744 | 358,636 | 444,744 | 358,636 |
| hash-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 135,233,953 | 135,148,333 | 1,352.34 | 1,351.48 |
| hash-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 134,636,768 | 134,551,148 | 1,346.37 | 1,345.51 |
| hash-set | retained | 100 | all_false | 1 / calls | 1 | 108,796 | 23,522 | 108,796 | 23,522 |
| hash-set | retained | 100 | all_true | 1 / calls | 1 | 235,017 | 149,743 | 235,017 | 149,743 |
| hash-set | retained | 100 | any_false | 1 / calls | 1 | 235,059 | 149,785 | 235,059 | 149,785 |
| hash-set | retained | 100 | any_true | 1 / calls | 1 | 115,032 | 29,758 | 115,032 | 29,758 |
| hash-set | retained | 100 | clear_all_bounded | 100 / entries | 1 | 468,248 | 382,486 | 4,682.48 | 3,824.86 |
| hash-set | retained | 100 | clear_step32 | 32 / entries | 1 | 222,641 | 136,879 | 6,957.53 | 4,277.47 |
| hash-set | retained | 100 | contains_hit_batch32 | 32 / keys | 1 | 180,575 | 95,332 | 5,642.97 | 2,979.12 |
| hash-set | retained | 100 | contains_hit_single | 1 / calls | 1 | 99,042 | 13,768 | 99,042 | 13,768 |
| hash-set | retained | 100 | contains_miss_batch32 | 32 / keys | 1 | 181,727 | 96,484 | 5,678.97 | 3,015.12 |
| hash-set | retained | 100 | contains_miss_single | 1 / calls | 1 | 98,894 | 13,620 | 98,894 | 13,620 |
| hash-set | retained | 100 | extend_mixed32 | 32 / entries | 1 | 509,329 | 423,712 | 15,916.53 | 13,241 |
| hash-set | retained | 100 | find_hit | 1 / calls | 1 | 115,037 | 29,763 | 115,037 | 29,763 |
| hash-set | retained | 100 | find_miss | 1 / calls | 1 | 235,067 | 149,793 | 235,067 | 149,793 |
| hash-set | retained | 100 | fold_full | 100 / entries | 1 | 234,328 | 149,054 | 2,343.28 | 1,490.54 |
| hash-set | retained | 100 | for_each_full | 100 / entries | 1 | 235,211 | 149,937 | 2,352.11 | 1,499.37 |
| hash-set | retained | 100 | get_hit_single | 1 / calls | 1 | 99,086 | 13,812 | 99,086 | 13,812 |
| hash-set | retained | 100 | get_miss_single | 1 / calls | 1 | 98,912 | 13,638 | 98,912 | 13,638 |
| hash-set | retained | 100 | insert_existing_single | 1 / calls | 1 | 102,162 | 16,400 | 102,162 | 16,400 |
| hash-set | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 639,073 | 553,342 | 19,971.03 | 17,291.94 |
| hash-set | retained | 100 | insert_new_single | 1 / calls | 1 | 189,735 | 103,973 | 189,735 | 103,973 |
| hash-set | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 190,111 | 104,349 | 190,111 | 104,349 |
| hash-set | retained | 100 | is_empty | 1 / calls | 1 | 95,097 | 10,207 | 95,097 | 10,207 |
| hash-set | retained | 100 | iter_full | 100 / entries | 1 | 235,137 | 149,863 | 2,351.37 | 1,498.63 |
| hash-set | retained | 100 | iter_prefix32 | 32 / entries | 1 | 153,695 | 68,442 | 4,802.97 | 2,138.81 |
| hash-set | retained | 100 | len | 1 / calls | 1 | 95,106 | 10,216 | 95,106 | 10,216 |
| hash-set | retained | 100 | new_empty | 1 / calls | 1 | 246,557 | 159,294 | 246,557 | 159,294 |
| hash-set | retained | 100 | populate | 100 / entry | 1 | 1,945,378 | 1,859,647 | 19,453.78 | 18,596.47 |
| hash-set | retained | 100 | remove_hit_single | 1 / calls | 1 | 188,239 | 102,477 | 188,239 | 102,477 |
| hash-set | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,017 | 16,255 | 102,017 | 16,255 |
| hash-set | retained | 100 | storage | 1 / calls | 1 | 94,291 | 9,401 | 94,291 | 9,401 |
| hash-set | retained | 100 | take_hit_single | 1 / calls | 1 | 190,711 | 104,949 | 190,711 | 104,949 |
| hash-set | retained | 100 | take_miss_single | 1 / calls | 1 | 98,133 | 12,371 | 98,133 | 12,371 |
| hash-set | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 509,327 | 423,710 | 15,916.47 | 13,240.94 |
| hash-set | retained | 100 | try_next_full | 100 / entries | 1 | 234,147 | 148,873 | 2,341.47 | 1,488.73 |
| hash-set | retained | 10,000 | all_false | 1 / calls | 1 | 198,046 | 112,772 | 198,046 | 112,772 |
| hash-set | retained | 10,000 | all_true | 1 / calls | 1 | 20,791,462 | 20,706,188 | 20,791,462 | 20,706,188 |
| hash-set | retained | 10,000 | any_false | 1 / calls | 1 | 20,801,404 | 20,716,130 | 20,801,404 | 20,716,130 |
| hash-set | retained | 10,000 | any_true | 1 / calls | 1 | 14,139,625 | 14,054,351 | 14,139,625 | 14,054,351 |
| hash-set | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 87,676,735 | 86,819,126 | 8,767.67 | 8,681.91 |
| hash-set | retained | 10,000 | clear_step32 | 32 / entries | 1 | 360,299 | 274,537 | 11,259.34 | 8,579.28 |
| hash-set | retained | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 2,129,564 | 2,044,435 | 66,548.88 | 63,888.59 |
| hash-set | retained | 10,000 | contains_hit_single | 1 / calls | 1 | 259,816 | 174,542 | 259,816 | 174,542 |
| hash-set | retained | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 1,891,934 | 1,806,805 | 59,122.94 | 56,462.66 |
| hash-set | retained | 10,000 | contains_miss_single | 1 / calls | 1 | 259,898 | 174,624 | 259,898 | 174,624 |
| hash-set | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,439,305 | 3,353,543 | 107,478.28 | 104,798.22 |
| hash-set | retained | 10,000 | find_hit | 1 / calls | 1 | 14,139,630 | 14,054,356 | 14,139,630 | 14,054,356 |
| hash-set | retained | 10,000 | find_miss | 1 / calls | 1 | 20,801,412 | 20,716,138 | 20,801,412 | 20,716,138 |
| hash-set | retained | 10,000 | fold_full | 10,000 / entries | 1 | 20,790,653 | 20,705,379 | 2,079.07 | 2,070.54 |
| hash-set | retained | 10,000 | for_each_full | 10,000 / entries | 1 | 20,870,736 | 20,785,462 | 2,087.07 | 2,078.55 |
| hash-set | retained | 10,000 | get_hit_single | 1 / calls | 1 | 259,860 | 174,586 | 259,860 | 174,586 |
| hash-set | retained | 10,000 | get_miss_single | 1 / calls | 1 | 259,916 | 174,642 | 259,916 | 174,642 |
| hash-set | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 265,011 | 179,249 | 265,011 | 179,249 |
| hash-set | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,443,807 | 4,358,190 | 138,868.97 | 136,193.44 |
| hash-set | retained | 10,000 | insert_new_single | 1 / calls | 1 | 432,708 | 346,946 | 432,708 | 346,946 |
| hash-set | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 432,820 | 347,058 | 432,820 | 347,058 |
| hash-set | retained | 10,000 | is_empty | 1 / calls | 1 | 95,217 | 10,327 | 95,217 | 10,327 |
| hash-set | retained | 10,000 | iter_full | 10,000 / entries | 1 | 20,939,962 | 20,854,688 | 2,094.00 | 2,085.47 |
| hash-set | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 225,382 | 140,108 | 7,043.19 | 4,378.38 |
| hash-set | retained | 10,000 | len | 1 / calls | 1 | 95,226 | 10,336 | 95,226 | 10,336 |
| hash-set | retained | 10,000 | new_empty | 1 / calls | 1 | 566,386 | 479,123 | 566,386 | 479,123 |
| hash-set | retained | 10,000 | populate | 10,000 / entry | 20 | 269,225,999 | 267,511,313 | 26,922.60 | 26,751.13 |
| hash-set | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 529,697 | 443,935 | 529,697 | 443,935 |
| hash-set | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 265,751 | 179,989 | 265,751 | 179,989 |
| hash-set | retained | 10,000 | storage | 1 / calls | 1 | 94,291 | 9,401 | 94,291 | 9,401 |
| hash-set | retained | 10,000 | take_hit_single | 1 / calls | 1 | 532,947 | 447,185 | 532,947 | 447,185 |
| hash-set | retained | 10,000 | take_miss_single | 1 / calls | 1 | 259,141 | 173,379 | 259,141 | 173,379 |
| hash-set | retained | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,443,581 | 3,357,819 | 107,611.91 | 104,931.84 |
| hash-set | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 20,839,972 | 20,754,698 | 2,084.00 | 2,075.47 |
| hash-set | retained | 100,000 | all_false | 1 / calls | 1 | 279,913 | 194,639 | 279,913 | 194,639 |
| hash-set | retained | 100,000 | all_true | 1 / calls | 1 | 118,236,886 | 118,151,612 | 118,236,886 | 118,151,612 |
| hash-set | retained | 100,000 | any_false | 1 / calls | 1 | 118,336,828 | 118,251,554 | 118,336,828 | 118,251,554 |
| hash-set | retained | 100,000 | any_true | 1 / calls | 1 | 34,768,615 | 34,683,341 | 34,768,615 | 34,683,341 |
| hash-set | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 586,877,527 | 578,472,862 | 5,868.78 | 5,784.73 |
| hash-set | retained | 100,000 | clear_step32 | 32 / entries | 1 | 691,973 | 606,211 | 21,624.16 | 18,944.09 |
| hash-set | retained | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 2,304,766 | 2,219,637 | 72,023.94 | 69,363.66 |
| hash-set | retained | 100,000 | contains_hit_single | 1 / calls | 1 | 260,092 | 174,818 | 260,092 | 174,818 |
| hash-set | retained | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 2,559,630 | 2,474,501 | 79,988.44 | 77,328.16 |
| hash-set | retained | 100,000 | contains_miss_single | 1 / calls | 1 | 260,726 | 175,452 | 260,726 | 175,452 |
| hash-set | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 5,047,836 | 4,962,074 | 157,744.88 | 155,064.81 |
| hash-set | retained | 100,000 | find_hit | 1 / calls | 1 | 34,768,620 | 34,683,346 | 34,768,620 | 34,683,346 |
| hash-set | retained | 100,000 | find_miss | 1 / calls | 1 | 118,336,836 | 118,251,562 | 118,336,836 | 118,251,562 |
| hash-set | retained | 100,000 | fold_full | 100,000 / entries | 1 | 118,236,077 | 118,150,803 | 1,182.36 | 1,181.51 |
| hash-set | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 119,036,160 | 118,950,886 | 1,190.36 | 1,189.51 |
| hash-set | retained | 100,000 | get_hit_single | 1 / calls | 1 | 260,136 | 174,862 | 260,136 | 174,862 |
| hash-set | retained | 100,000 | get_miss_single | 1 / calls | 1 | 260,744 | 175,470 | 260,744 | 175,470 |
| hash-set | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 269,570 | 183,808 | 269,570 | 183,808 |
| hash-set | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,070,623 | 5,985,006 | 189,706.97 | 187,031.44 |
| hash-set | retained | 100,000 | insert_new_single | 1 / calls | 1 | 438,556 | 352,794 | 438,556 | 352,794 |
| hash-set | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 597,165 | 511,403 | 597,165 | 511,403 |
| hash-set | retained | 100,000 | is_empty | 1 / calls | 1 | 95,217 | 10,327 | 95,217 | 10,327 |
| hash-set | retained | 100,000 | iter_full | 100,000 / entries | 1 | 119,735,386 | 119,650,112 | 1,197.35 | 1,196.50 |
| hash-set | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 394,501 | 309,227 | 12,328.16 | 9,663.34 |
| hash-set | retained | 100,000 | len | 1 / calls | 1 | 95,226 | 10,336 | 95,226 | 10,336 |
| hash-set | retained | 100,000 | new_empty | 1 / calls | 1 | 568,265 | 481,002 | 568,265 | 481,002 |
| hash-set | retained | 100,000 | populate | 100,000 / entry | 196 | 3,739,053,330 | 3,722,249,470 | 37,390.53 | 37,222.49 |
| hash-set | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 437,275 | 351,513 | 437,275 | 351,513 |
| hash-set | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 268,996 | 183,234 | 268,996 | 183,234 |
| hash-set | retained | 100,000 | storage | 1 / calls | 1 | 94,291 | 9,401 | 94,291 | 9,401 |
| hash-set | retained | 100,000 | take_hit_single | 1 / calls | 1 | 440,801 | 355,039 | 440,801 | 355,039 |
| hash-set | retained | 100,000 | take_miss_single | 1 / calls | 1 | 259,969 | 174,207 | 259,969 | 174,207 |
| hash-set | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 5,058,056 | 4,972,294 | 158,064.25 | 155,384.19 |
| hash-set | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 118,735,396 | 118,650,122 | 1,187.35 | 1,186.50 |
| hash-set | stable | 100 | all_false | 1 / calls | 1 | 193,717 | 108,110 | 193,717 | 108,110 |
| hash-set | stable | 100 | all_true | 1 / calls | 1 | 331,766 | 246,174 | 331,766 | 246,174 |
| hash-set | stable | 100 | any_false | 1 / calls | 1 | 331,808 | 246,216 | 331,808 | 246,216 |
| hash-set | stable | 100 | any_true | 1 / calls | 1 | 200,824 | 115,217 | 200,824 | 115,217 |
| hash-set | stable | 100 | clear_all_bounded | 100 / entries | 1 | 473,961 | 387,866 | 4,739.61 | 3,878.66 |
| hash-set | stable | 100 | clear_step32 | 32 / entries | 1 | 389,632 | 303,537 | 12,176 | 9,485.53 |
| hash-set | stable | 100 | contains_hit_batch32 | 32 / keys | 1 | 318,413 | 232,803 | 9,950.41 | 7,275.09 |
| hash-set | stable | 100 | contains_hit_single | 1 / calls | 1 | 183,993 | 98,386 | 183,993 | 98,386 |
| hash-set | stable | 100 | contains_miss_batch32 | 32 / keys | 1 | 319,565 | 233,955 | 9,986.41 | 7,311.09 |
| hash-set | stable | 100 | contains_miss_single | 1 / calls | 1 | 183,845 | 98,238 | 183,845 | 98,238 |
| hash-set | stable | 100 | extend_mixed32 | 32 / entries | 1 | 724,944 | 638,960 | 22,654.50 | 19,967.50 |
| hash-set | stable | 100 | find_hit | 1 / calls | 1 | 200,829 | 115,222 | 200,829 | 115,222 |
| hash-set | stable | 100 | find_miss | 1 / calls | 1 | 331,816 | 246,224 | 331,816 | 246,224 |
| hash-set | stable | 100 | fold_full | 100 / entries | 1 | 331,077 | 245,485 | 3,310.77 | 2,454.85 |
| hash-set | stable | 100 | for_each_full | 100 / entries | 1 | 331,960 | 246,368 | 3,319.60 | 2,463.68 |
| hash-set | stable | 100 | get_hit_single | 1 / calls | 1 | 184,037 | 98,430 | 184,037 | 98,430 |
| hash-set | stable | 100 | get_miss_single | 1 / calls | 1 | 183,863 | 98,256 | 183,863 | 98,256 |
| hash-set | stable | 100 | insert_existing_single | 1 / calls | 1 | 187,277 | 101,182 | 187,277 | 101,182 |
| hash-set | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 852,376 | 766,278 | 26,636.75 | 23,946.19 |
| hash-set | stable | 100 | insert_new_single | 1 / calls | 1 | 354,742 | 268,647 | 354,742 | 268,647 |
| hash-set | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 355,118 | 269,023 | 355,118 | 269,023 |
| hash-set | stable | 100 | is_empty | 1 / calls | 1 | 96,118 | 10,892 | 96,118 | 10,892 |
| hash-set | stable | 100 | iter_full | 100 / entries | 1 | 331,886 | 246,294 | 3,318.86 | 2,462.94 |
| hash-set | stable | 100 | iter_prefix32 | 32 / entries | 1 | 241,698 | 156,067 | 7,553.06 | 4,877.09 |
| hash-set | stable | 100 | len | 1 / calls | 1 | 96,127 | 10,901 | 96,127 | 10,901 |
| hash-set | stable | 100 | new_empty | 1 / calls | 1 | 402,152 | 314,553 | 402,152 | 314,553 |
| hash-set | stable | 100 | populate | 100 / entry | 1 | 2,053,914 | 1,967,837 | 20,539.14 | 19,678.37 |
| hash-set | stable | 100 | remove_hit_single | 1 / calls | 1 | 353,261 | 267,166 | 353,261 | 267,166 |
| hash-set | stable | 100 | remove_miss_single | 1 / calls | 1 | 187,132 | 101,037 | 187,132 | 101,037 |
| hash-set | stable | 100 | storage | 1 / calls | 1 | 95,312 | 10,086 | 95,312 | 10,086 |
| hash-set | stable | 100 | take_hit_single | 1 / calls | 1 | 357,410 | 271,315 | 357,410 | 271,315 |
| hash-set | stable | 100 | take_miss_single | 1 / calls | 1 | 183,248 | 97,153 | 183,248 | 97,153 |
| hash-set | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 724,942 | 638,958 | 22,654.44 | 19,967.44 |
| hash-set | stable | 100 | try_next_full | 100 / entries | 1 | 330,896 | 245,304 | 3,308.96 | 2,453.04 |
| hash-set | stable | 10,000 | all_false | 1 / calls | 1 | 203,574 | 117,954 | 203,574 | 117,954 |
| hash-set | stable | 10,000 | all_true | 1 / calls | 1 | 23,826,462 | 23,740,842 | 23,826,462 | 23,740,842 |
| hash-set | stable | 10,000 | any_false | 1 / calls | 1 | 23,836,404 | 23,750,784 | 23,836,404 | 23,750,784 |
| hash-set | stable | 10,000 | any_true | 1 / calls | 1 | 16,076,914 | 15,991,294 | 16,076,914 | 15,991,294 |
| hash-set | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 89,764,874 | 88,903,825 | 8,976.49 | 8,890.38 |
| hash-set | stable | 10,000 | clear_step32 | 32 / entries | 1 | 524,894 | 438,786 | 16,402.94 | 13,712.06 |
| hash-set | stable | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 559,599 | 474,128 | 17,487.47 | 14,816.50 |
| hash-set | stable | 10,000 | contains_hit_single | 1 / calls | 1 | 186,513 | 100,893 | 186,513 | 100,893 |
| hash-set | stable | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 718,485 | 633,014 | 22,452.66 | 19,781.69 |
| hash-set | stable | 10,000 | contains_miss_single | 1 / calls | 1 | 186,595 | 100,975 | 186,595 | 100,975 |
| hash-set | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 2,826,054 | 2,739,925 | 88,314.19 | 85,622.66 |
| hash-set | stable | 10,000 | find_hit | 1 / calls | 1 | 16,076,919 | 15,991,299 | 16,076,919 | 15,991,299 |
| hash-set | stable | 10,000 | find_miss | 1 / calls | 1 | 23,836,412 | 23,750,792 | 23,836,412 | 23,750,792 |
| hash-set | stable | 10,000 | fold_full | 10,000 / entries | 1 | 23,825,653 | 23,740,033 | 2,382.57 | 2,374.00 |
| hash-set | stable | 10,000 | for_each_full | 10,000 / entries | 1 | 23,905,736 | 23,820,116 | 2,390.57 | 2,382.01 |
| hash-set | stable | 10,000 | get_hit_single | 1 / calls | 1 | 186,557 | 100,937 | 186,557 | 100,937 |
| hash-set | stable | 10,000 | get_miss_single | 1 / calls | 1 | 186,613 | 100,993 | 186,613 | 100,993 |
| hash-set | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 191,872 | 105,764 | 191,872 | 105,764 |
| hash-set | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,864,976 | 4,779,017 | 152,030.50 | 149,344.28 |
| hash-set | stable | 10,000 | insert_new_single | 1 / calls | 1 | 439,476 | 353,368 | 439,476 | 353,368 |
| hash-set | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 439,588 | 353,480 | 439,588 | 353,480 |
| hash-set | stable | 10,000 | is_empty | 1 / calls | 1 | 96,238 | 11,012 | 96,238 | 11,012 |
| hash-set | stable | 10,000 | iter_full | 10,000 / entries | 1 | 23,974,962 | 23,889,342 | 2,397.50 | 2,388.93 |
| hash-set | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 230,910 | 145,279 | 7,215.94 | 4,539.97 |
| hash-set | stable | 10,000 | len | 1 / calls | 1 | 96,247 | 11,021 | 96,247 | 11,021 |
| hash-set | stable | 10,000 | new_empty | 1 / calls | 1 | 402,156 | 314,557 | 402,156 | 314,557 |
| hash-set | stable | 10,000 | populate | 10,000 / entry | 20 | 296,657,802 | 294,935,909 | 29,665.78 | 29,493.59 |
| hash-set | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 698,976 | 612,868 | 698,976 | 612,868 |
| hash-set | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 192,612 | 106,504 | 192,612 | 106,504 |
| hash-set | stable | 10,000 | storage | 1 / calls | 1 | 95,312 | 10,086 | 95,312 | 10,086 |
| hash-set | stable | 10,000 | take_hit_single | 1 / calls | 1 | 705,645 | 619,537 | 705,645 | 619,537 |
| hash-set | stable | 10,000 | take_miss_single | 1 / calls | 1 | 186,002 | 99,894 | 186,002 | 99,894 |
| hash-set | stable | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 2,815,939 | 2,729,831 | 87,998.09 | 85,307.22 |
| hash-set | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 23,874,972 | 23,789,352 | 2,387.50 | 2,378.94 |
| hash-set | stable | 100,000 | all_false | 1 / calls | 1 | 204,885 | 119,265 | 204,885 | 119,265 |
| hash-set | stable | 100,000 | all_true | 1 / calls | 1 | 124,627,828 | 124,542,208 | 124,627,828 | 124,542,208 |
| hash-set | stable | 100,000 | any_false | 1 / calls | 1 | 124,727,770 | 124,642,150 | 124,727,770 | 124,642,150 |
| hash-set | stable | 100,000 | any_true | 1 / calls | 1 | 35,976,364 | 35,890,744 | 35,976,364 | 35,890,744 |
| hash-set | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 597,368,231 | 588,929,678 | 5,973.68 | 5,889.30 |
| hash-set | stable | 100,000 | clear_step32 | 32 / entries | 1 | 858,130 | 772,022 | 26,816.56 | 24,125.69 |
| hash-set | stable | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 900,027 | 814,556 | 28,125.84 | 25,454.88 |
| hash-set | stable | 100,000 | contains_hit_single | 1 / calls | 1 | 186,789 | 101,169 | 186,789 | 101,169 |
| hash-set | stable | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 674,020 | 588,549 | 21,063.12 | 18,392.16 |
| hash-set | stable | 100,000 | contains_miss_single | 1 / calls | 1 | 187,423 | 101,803 | 187,423 | 101,803 |
| hash-set | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 3,959,656 | 3,873,527 | 123,739.25 | 121,047.72 |
| hash-set | stable | 100,000 | find_hit | 1 / calls | 1 | 35,976,369 | 35,890,749 | 35,976,369 | 35,890,749 |
| hash-set | stable | 100,000 | find_miss | 1 / calls | 1 | 124,727,778 | 124,642,158 | 124,727,778 | 124,642,158 |
| hash-set | stable | 100,000 | fold_full | 100,000 / entries | 1 | 124,627,019 | 124,541,399 | 1,246.27 | 1,245.41 |
| hash-set | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 125,427,102 | 125,341,482 | 1,254.27 | 1,253.41 |
| hash-set | stable | 100,000 | get_hit_single | 1 / calls | 1 | 186,833 | 101,213 | 186,833 | 101,213 |
| hash-set | stable | 100,000 | get_miss_single | 1 / calls | 1 | 187,441 | 101,821 | 187,441 | 101,821 |
| hash-set | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 195,916 | 109,808 | 195,916 | 109,808 |
| hash-set | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,321,926 | 6,235,967 | 197,560.19 | 194,873.97 |
| hash-set | stable | 100,000 | insert_new_single | 1 / calls | 1 | 443,733 | 357,625 | 443,733 | 357,625 |
| hash-set | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 443,435 | 357,327 | 443,435 | 357,327 |
| hash-set | stable | 100,000 | is_empty | 1 / calls | 1 | 96,238 | 11,012 | 96,238 | 11,012 |
| hash-set | stable | 100,000 | iter_full | 100,000 / entries | 1 | 126,126,328 | 126,040,708 | 1,261.26 | 1,260.41 |
| hash-set | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 240,366 | 154,735 | 7,511.44 | 4,835.47 |
| hash-set | stable | 100,000 | len | 1 / calls | 1 | 96,247 | 11,021 | 96,247 | 11,021 |
| hash-set | stable | 100,000 | new_empty | 1 / calls | 1 | 402,156 | 314,557 | 402,156 | 314,557 |
| hash-set | stable | 100,000 | populate | 100,000 / entry | 196 | 4,102,390,360 | 4,085,515,415 | 41,023.90 | 40,855.15 |
| hash-set | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 443,528 | 357,420 | 443,528 | 357,420 |
| hash-set | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 195,342 | 109,234 | 195,342 | 109,234 |
| hash-set | stable | 100,000 | storage | 1 / calls | 1 | 95,312 | 10,086 | 95,312 | 10,086 |
| hash-set | stable | 100,000 | take_hit_single | 1 / calls | 1 | 530,473 | 444,365 | 530,473 | 444,365 |
| hash-set | stable | 100,000 | take_miss_single | 1 / calls | 1 | 186,830 | 100,722 | 186,830 | 100,722 |
| hash-set | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 3,929,126 | 3,843,018 | 122,785.19 | 120,094.31 |
| hash-set | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 125,126,338 | 125,040,718 | 1,251.26 | 1,250.41 |

## Committed memory

Median before → after (net change) for each case. Full counters, all IC capacities and the median of each trial's maximum observed committed snapshot are in the memory CSVs. Missing counters remain unavailable.

| Collection | Placement | Size | Case | Wasm capacity bytes | Stable capacity bytes | Allocated block bytes |
|---|---|---:|---|---:|---:|---:|
| hash-map | retained | 100 | all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | any_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | any_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 23,552 (-13,312) |
| hash-map | retained | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 37,376 (512) |
| hash-map | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,200 → 36,864 (17,664) |
| hash-map | retained | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 10,000 | all_false | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | all_true | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | any_false | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | any_true | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | clear_all_bounded | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 23,552 (-2,847,744) |
| hash-map | retained | 10,000 | clear_step32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | contains_key_hit | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | contains_key_miss | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | cursor_keys_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | cursor_values_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | edit_hit_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | edit_miss_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | extend_mixed32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | find_hit | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | find_miss | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | fold_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | for_each_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | get_hit_batch32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | get_hit_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | get_key_value_hit | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | get_key_value_miss | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | get_miss_batch32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | get_miss_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | insert_existing_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | insert_new_batch32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,875,392 (4,096) |
| hash-map | retained | 10,000 | insert_new_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | insert_partition_boundary_probe | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | is_empty | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | iter_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | iter_prefix32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | keys_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | keys_try_next_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | len | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | new_empty | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,808 (512) |
| hash-map | retained | 10,000 | populate | 18,153,472 → 20,250,624 (2,097,152) | 65,536 → 65,536 (0) | 19,200 → 2,871,296 (2,852,096) |
| hash-map | retained | 10,000 | put_existing_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | put_new_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | remove_hit_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | remove_miss_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | replace_hit_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | replace_miss_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | storage | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | swap_existing_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | swap_new_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | take_hit_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | take_miss_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | try_extend_mixed32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | try_next_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | try_next_key_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | upsert_existing_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | upsert_new_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | values_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | values_try_next_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 100,000 | all_false | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | all_true | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | any_false | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | any_true | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | clear_all_bounded | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 23,552 (-6,292,480) |
| hash-map | retained | 100,000 | clear_step32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | contains_key_hit | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | contains_key_miss | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | cursor_keys_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | cursor_values_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | edit_hit_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | edit_miss_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | extend_mixed32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,328,320 (12,288) |
| hash-map | retained | 100,000 | find_hit | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | find_miss | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | fold_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | for_each_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | get_hit_batch32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | get_hit_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | get_key_value_hit | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | get_key_value_miss | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | get_miss_batch32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | get_miss_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | insert_existing_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | insert_new_batch32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,340,608 (24,576) |
| hash-map | retained | 100,000 | insert_new_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | is_empty | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | iter_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | iter_prefix32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | keys_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | keys_try_next_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | len | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | new_empty | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,544 (512) |
| hash-map | retained | 100,000 | populate | 18,153,472 → 24,444,928 (6,291,456) | 65,536 → 65,536 (0) | 19,200 → 6,316,032 (6,296,832) |
| hash-map | retained | 100,000 | put_existing_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | put_new_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | remove_hit_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | remove_miss_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | replace_hit_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | replace_miss_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | storage | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | swap_existing_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | swap_new_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | take_hit_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | take_miss_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | try_extend_mixed32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,328,320 (12,288) |
| hash-map | retained | 100,000 | try_next_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | try_next_key_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | upsert_existing_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | upsert_new_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | values_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | values_try_next_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100 | all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | any_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | any_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 23,552 (-13,312) |
| hash-map | stable | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 37,376 (512) |
| hash-map | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 36,864 (17,664) |
| hash-map | stable | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 10,000 | all_false | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | all_true | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | any_false | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | any_true | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 23,552 (-2,847,744) |
| hash-map | stable | 10,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | find_hit | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | find_miss | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | fold_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,875,392 (4,096) |
| hash-map | stable | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | keys_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | new_empty | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,808 (512) |
| hash-map | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 3,473,408 (2,097,152) | 19,200 → 2,871,296 (2,852,096) |
| hash-map | stable | 10,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | storage | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | values_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 100,000 | all_false | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | all_true | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | any_false | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | any_true | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 23,552 (-6,292,480) |
| hash-map | stable | 100,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,328,320 (12,288) |
| hash-map | stable | 100,000 | find_hit | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | find_miss | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | fold_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,340,608 (24,576) |
| hash-map | stable | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | keys_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | new_empty | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,544 (512) |
| hash-map | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 7,667,712 (6,291,456) | 19,200 → 6,316,032 (6,296,832) |
| hash-map | stable | 100,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | storage | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,328,320 (12,288) |
| hash-map | stable | 100,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | values_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100 | all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | any_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | any_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 23,552 (-13,312) |
| hash-set | retained | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 37,376 (512) |
| hash-set | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,200 → 36,864 (17,664) |
| hash-set | retained | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 10,000 | all_false | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | all_true | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | any_false | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | any_true | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | clear_all_bounded | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 23,552 (-2,847,744) |
| hash-set | retained | 10,000 | clear_step32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | contains_hit_batch32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | contains_hit_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | contains_miss_batch32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | contains_miss_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | extend_mixed32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | find_hit | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | find_miss | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | fold_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | for_each_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | get_hit_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | get_miss_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | insert_existing_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | insert_new_batch32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,875,392 (4,096) |
| hash-set | retained | 10,000 | insert_new_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | insert_partition_boundary_probe | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | is_empty | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | iter_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | iter_prefix32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | len | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | new_empty | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,808 (512) |
| hash-set | retained | 10,000 | populate | 18,153,472 → 20,250,624 (2,097,152) | 65,536 → 65,536 (0) | 19,200 → 2,871,296 (2,852,096) |
| hash-set | retained | 10,000 | remove_hit_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | remove_miss_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | storage | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | take_hit_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | take_miss_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | try_extend_mixed32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | try_next_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 100,000 | all_false | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | all_true | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | any_false | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | any_true | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | clear_all_bounded | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 23,552 (-6,292,480) |
| hash-set | retained | 100,000 | clear_step32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | contains_hit_batch32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | contains_hit_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | contains_miss_batch32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | contains_miss_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | extend_mixed32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,328,320 (12,288) |
| hash-set | retained | 100,000 | find_hit | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | find_miss | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | fold_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | for_each_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | get_hit_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | get_miss_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | insert_existing_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | insert_new_batch32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,340,608 (24,576) |
| hash-set | retained | 100,000 | insert_new_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | insert_partition_boundary_probe | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | is_empty | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | iter_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | iter_prefix32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | len | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | new_empty | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,544 (512) |
| hash-set | retained | 100,000 | populate | 18,153,472 → 24,444,928 (6,291,456) | 65,536 → 65,536 (0) | 19,200 → 6,316,032 (6,296,832) |
| hash-set | retained | 100,000 | remove_hit_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | remove_miss_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | storage | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | take_hit_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | take_miss_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | try_extend_mixed32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,328,320 (12,288) |
| hash-set | retained | 100,000 | try_next_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100 | all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | any_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | any_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 23,552 (-13,312) |
| hash-set | stable | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 37,376 (512) |
| hash-set | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 36,864 (17,664) |
| hash-set | stable | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 10,000 | all_false | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | all_true | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | any_false | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | any_true | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 23,552 (-2,847,744) |
| hash-set | stable | 10,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | find_hit | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | find_miss | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | fold_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,875,392 (4,096) |
| hash-set | stable | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | new_empty | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,808 (512) |
| hash-set | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 3,473,408 (2,097,152) | 19,200 → 2,871,296 (2,852,096) |
| hash-set | stable | 10,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | storage | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 100,000 | all_false | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | all_true | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | any_false | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | any_true | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 23,552 (-6,292,480) |
| hash-set | stable | 100,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,328,320 (12,288) |
| hash-set | stable | 100,000 | find_hit | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | find_miss | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | fold_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,340,608 (24,576) |
| hash-set | stable | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | new_empty | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,544 (512) |
| hash-set | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 7,667,712 (6,291,456) | 19,200 → 6,316,032 (6,296,832) |
| hash-set | stable | 100,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | storage | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,328,320 (12,288) |
| hash-set | stable | 100,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |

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
- Archived raw-file SHA-256: `e0f0ee0de434077234073b064a36cac020b665c9a80ec5bffac4a64943aaa915` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [hash-map-retained](artifacts/hash-map-retained.wasm) | 1,092,977 | `5c31c19985652318c1e24017dea02ac9604c04edb5541f3c1c3d2734c25e8133` |
| [hash-map-stable](artifacts/hash-map-stable.wasm) | 1,093,030 | `2b776f2a5659a27ed488ada9e052f2ac2595370bd4f92b5e600cafdf3323fd27` |
| [hash-set-retained](artifacts/hash-set-retained.wasm) | 1,073,488 | `9a5e196de0770ccfc97c292e1bdad6d8e0812b083173912c3ddab2eef4da4d58` |
| [hash-set-stable](artifacts/hash-set-stable.wasm) | 1,073,541 | `b66c9555a7ef97edd1cff94ff6feb370f04aed0101c32239873e7df5adf3599d` |
