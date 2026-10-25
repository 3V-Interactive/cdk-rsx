# cdk-rsx collection API benchmark — 2026-10-17 04:46:54 UTC

Focused configuration (complete for the selected cases): 348 cases, 348 verified samples, 1,516 measured canister messages; 1 trial(s) per case. Sizes: 100, 100,000. Placements: retained, stable.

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
| hash-map | retained | 100 | all_false | 1 / calls | 1 | 110,334 | 25,060 | 110,334 | 25,060 |
| hash-map | retained | 100 | all_true | 1 / calls | 1 | 383,001 | 297,727 | 383,001 | 297,727 |
| hash-map | retained | 100 | any_false | 1 / calls | 1 | 383,053 | 297,779 | 383,053 | 297,779 |
| hash-map | retained | 100 | any_true | 1 / calls | 1 | 122,342 | 37,068 | 122,342 | 37,068 |
| hash-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 701,736 | 615,636 | 7,017.36 | 6,156.36 |
| hash-map | retained | 100 | clear_step32 | 32 / entries | 1 | 348,910 | 262,810 | 10,903.44 | 8,212.81 |
| hash-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 99,935 | 14,661 | 99,935 | 14,661 |
| hash-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 99,087 | 13,813 | 99,087 | 13,813 |
| hash-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 344,557 | 259,283 | 3,445.57 | 2,592.83 |
| hash-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 383,655 | 298,381 | 3,836.55 | 2,983.81 |
| hash-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 189,379 | 103,605 | 189,379 | 103,605 |
| hash-map | retained | 100 | edit_miss_single | 1 / calls | 1 | 102,400 | 16,626 | 102,400 | 16,626 |
| hash-map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 640,090 | 554,461 | 20,002.81 | 17,326.91 |
| hash-map | retained | 100 | find_hit | 1 / calls | 1 | 123,548 | 38,274 | 123,548 | 38,274 |
| hash-map | retained | 100 | find_miss | 1 / calls | 1 | 382,378 | 297,104 | 382,378 | 297,104 |
| hash-map | retained | 100 | fold_full | 100 / entries | 1 | 391,920 | 306,646 | 3,919.20 | 3,066.46 |
| hash-map | retained | 100 | for_each_full | 100 / entries | 1 | 384,674 | 299,400 | 3,846.74 | 2,994 |
| hash-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 203,504 | 118,261 | 6,359.50 | 3,695.66 |
| hash-map | retained | 100 | get_hit_single | 1 / calls | 1 | 100,066 | 14,792 | 100,066 | 14,792 |
| hash-map | retained | 100 | get_key_value_hit | 1 / calls | 1 | 101,099 | 15,825 | 101,099 | 15,825 |
| hash-map | retained | 100 | get_key_value_miss | 1 / calls | 1 | 99,699 | 14,425 | 99,699 | 14,425 |
| hash-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 178,992 | 93,749 | 5,593.50 | 2,929.66 |
| hash-map | retained | 100 | get_miss_single | 1 / calls | 1 | 99,132 | 13,858 | 99,132 | 13,858 |
| hash-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 188,128 | 102,354 | 188,128 | 102,354 |
| hash-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 743,556 | 657,813 | 23,236.12 | 20,556.66 |
| hash-map | retained | 100 | insert_new_single | 1 / calls | 1 | 198,420 | 112,646 | 198,420 | 112,646 |
| hash-map | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 199,281 | 113,507 | 199,281 | 113,507 |
| hash-map | retained | 100 | is_empty | 1 / calls | 1 | 95,265 | 10,375 | 95,265 | 10,375 |
| hash-map | retained | 100 | iter_full | 100 / entries | 1 | 384,447 | 299,173 | 3,844.47 | 2,991.73 |
| hash-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 219,435 | 134,062 | 6,857.34 | 4,189.44 |
| hash-map | retained | 100 | keys_full | 100 / entries | 1 | 345,267 | 259,993 | 3,452.67 | 2,599.93 |
| hash-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 344,379 | 259,105 | 3,443.79 | 2,591.05 |
| hash-map | retained | 100 | len | 1 / calls | 1 | 95,272 | 10,382 | 95,272 | 10,382 |
| hash-map | retained | 100 | new_empty | 1 / calls | 1 | 247,495 | 160,220 | 247,495 | 160,220 |
| hash-map | retained | 100 | populate | 100 / entry | 1 | 2,083,275 | 1,997,084 | 20,832.75 | 19,970.84 |
| hash-map | retained | 100 | put_existing_single | 1 / calls | 1 | 187,414 | 101,640 | 187,414 | 101,640 |
| hash-map | retained | 100 | put_new_single | 1 / calls | 1 | 197,706 | 111,932 | 197,706 | 111,932 |
| hash-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 191,276 | 105,502 | 191,276 | 105,502 |
| hash-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,263 | 16,489 | 102,263 | 16,489 |
| hash-map | retained | 100 | replace_hit_single | 1 / calls | 1 | 189,389 | 103,615 | 189,389 | 103,615 |
| hash-map | retained | 100 | replace_miss_single | 1 / calls | 1 | 102,434 | 16,660 | 102,434 | 16,660 |
| hash-map | retained | 100 | storage | 1 / calls | 1 | 94,441 | 9,551 | 94,441 | 9,551 |
| hash-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 188,495 | 102,721 | 188,495 | 102,721 |
| hash-map | retained | 100 | swap_new_single | 1 / calls | 1 | 198,411 | 112,637 | 198,411 | 112,637 |
| hash-map | retained | 100 | take_hit_single | 1 / calls | 1 | 191,613 | 105,839 | 191,613 | 105,839 |
| hash-map | retained | 100 | take_miss_single | 1 / calls | 1 | 102,219 | 16,445 | 102,219 | 16,445 |
| hash-map | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 639,866 | 554,237 | 19,995.81 | 17,319.91 |
| hash-map | retained | 100 | try_next_full | 100 / entries | 1 | 384,250 | 298,976 | 3,842.50 | 2,989.76 |
| hash-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 344,049 | 258,775 | 3,440.49 | 2,587.75 |
| hash-map | retained | 100 | upsert_existing_single | 1 / calls | 1 | 189,015 | 103,241 | 189,015 | 103,241 |
| hash-map | retained | 100 | upsert_new_single | 1 / calls | 1 | 198,916 | 113,142 | 198,916 | 113,142 |
| hash-map | retained | 100 | values_full | 100 / entries | 1 | 384,065 | 298,791 | 3,840.65 | 2,987.91 |
| hash-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 383,040 | 297,766 | 3,830.40 | 2,977.66 |
| hash-map | retained | 100,000 | all_false | 1 / calls | 1 | 440,466 | 355,192 | 440,466 | 355,192 |
| hash-map | retained | 100,000 | all_true | 1 / calls | 1 | 392,524,198 | 392,438,924 | 392,524,198 | 392,438,924 |
| hash-map | retained | 100,000 | any_false | 1 / calls | 1 | 392,624,150 | 392,538,876 | 392,624,150 | 392,538,876 |
| hash-map | retained | 100,000 | any_true | 1 / calls | 1 | 125,157,748 | 125,072,474 | 125,157,748 | 125,072,474 |
| hash-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 6,792,595,617 | 6,784,157,817 | 67,925.96 | 67,841.58 |
| hash-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 5,404,750 | 5,318,650 | 168,898.44 | 166,207.81 |
| hash-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 421,222 | 335,948 | 421,222 | 335,948 |
| hash-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 340,500 | 255,226 | 340,500 | 255,226 |
| hash-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 355,923,150 | 355,837,876 | 3,559.23 | 3,558.38 |
| hash-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 395,023,148 | 394,937,874 | 3,950.23 | 3,949.38 |
| hash-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 594,550 | 508,776 | 594,550 | 508,776 |
| hash-map | retained | 100,000 | edit_miss_single | 1 / calls | 1 | 347,795 | 262,021 | 347,795 | 262,021 |
| hash-map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 8,494,031 | 8,407,899 | 265,438.47 | 262,746.84 |
| hash-map | retained | 100,000 | find_hit | 1 / calls | 1 | 125,133,799 | 125,048,525 | 125,133,799 | 125,048,525 |
| hash-map | retained | 100,000 | find_miss | 1 / calls | 1 | 392,523,455 | 392,438,181 | 392,523,455 | 392,438,181 |
| hash-map | retained | 100,000 | fold_full | 100,000 / entries | 1 | 402,123,397 | 402,038,123 | 4,021.23 | 4,020.38 |
| hash-map | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 394,823,451 | 394,738,177 | 3,948.23 | 3,947.38 |
| hash-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 6,648,415 | 6,563,286 | 207,762.97 | 205,102.69 |
| hash-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 421,353 | 336,079 | 421,353 | 336,079 |
| hash-map | retained | 100,000 | get_key_value_hit | 1 / calls | 1 | 422,288 | 337,014 | 422,288 | 337,014 |
| hash-map | retained | 100,000 | get_key_value_miss | 1 / calls | 1 | 341,125 | 255,851 | 341,125 | 255,851 |
| hash-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 4,137,440 | 4,052,311 | 129,295 | 126,634.72 |
| hash-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 340,545 | 255,271 | 340,545 | 255,271 |
| hash-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 593,299 | 507,525 | 593,299 | 507,525 |
| hash-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,559,452 | 7,473,466 | 236,232.88 | 233,545.81 |
| hash-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 684,077 | 598,303 | 684,077 | 598,303 |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 833,254 | 747,022 | 833,254 | 747,022 |
| hash-map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,385 | 10,495 | 95,385 | 10,495 |
| hash-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 395,422,624 | 395,337,350 | 3,954.23 | 3,953.37 |
| hash-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,732,152 | 2,646,758 | 85,379.75 | 82,711.19 |
| hash-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 355,922,944 | 355,837,670 | 3,559.23 | 3,558.38 |
| hash-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 355,423,472 | 355,338,198 | 3,554.23 | 3,553.38 |
| hash-map | retained | 100,000 | len | 1 / calls | 1 | 95,392 | 10,502 | 95,392 | 10,502 |
| hash-map | retained | 100,000 | new_empty | 1 / calls | 1 | 567,360 | 480,085 | 567,360 | 480,085 |
| hash-map | retained | 100,000 | populate | 100,000 / entry | 196 | 6,323,452,535 | 6,306,549,816 | 63,234.53 | 63,065.50 |
| hash-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 592,585 | 506,811 | 592,585 | 506,811 |
| hash-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 683,363 | 597,589 | 683,363 | 597,589 |
| hash-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 677,112 | 591,338 | 677,112 | 591,338 |
| hash-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 347,658 | 261,884 | 347,658 | 261,884 |
| hash-map | retained | 100,000 | replace_hit_single | 1 / calls | 1 | 594,560 | 508,786 | 594,560 | 508,786 |
| hash-map | retained | 100,000 | replace_miss_single | 1 / calls | 1 | 347,829 | 262,055 | 347,829 | 262,055 |
| hash-map | retained | 100,000 | storage | 1 / calls | 1 | 94,441 | 9,551 | 94,441 | 9,551 |
| hash-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 593,666 | 507,892 | 593,666 | 507,892 |
| hash-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 684,068 | 598,294 | 684,068 | 598,294 |
| hash-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 677,449 | 591,675 | 677,449 | 591,675 |
| hash-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 347,614 | 261,840 | 347,614 | 261,840 |
| hash-map | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 8,496,624 | 8,410,524 | 265,519.50 | 262,828.88 |
| hash-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 395,222,627 | 395,137,353 | 3,952.23 | 3,951.37 |
| hash-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 355,423,142 | 355,337,868 | 3,554.23 | 3,553.38 |
| hash-map | retained | 100,000 | upsert_existing_single | 1 / calls | 1 | 594,186 | 508,412 | 594,186 | 508,412 |
| hash-map | retained | 100,000 | upsert_new_single | 1 / calls | 1 | 684,575 | 598,801 | 684,575 | 598,801 |
| hash-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 395,022,642 | 394,937,368 | 3,950.23 | 3,949.37 |
| hash-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 394,423,133 | 394,337,859 | 3,944.23 | 3,943.38 |
| hash-map | stable | 100 | all_false | 1 / calls | 1 | 194,348 | 108,738 | 194,348 | 108,738 |
| hash-map | stable | 100 | all_true | 1 / calls | 1 | 529,768 | 444,158 | 529,768 | 444,158 |
| hash-map | stable | 100 | any_false | 1 / calls | 1 | 529,820 | 444,210 | 529,820 | 444,210 |
| hash-map | stable | 100 | any_true | 1 / calls | 1 | 209,206 | 123,596 | 209,206 | 123,596 |
| hash-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 852,834 | 766,398 | 8,528.34 | 7,663.98 |
| hash-map | stable | 100 | clear_step32 | 32 / entries | 1 | 508,159 | 421,723 | 15,879.97 | 13,178.84 |
| hash-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 183,494 | 97,998 | 183,494 | 97,998 |
| hash-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 182,510 | 97,014 | 182,510 | 97,014 |
| hash-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 480,895 | 395,285 | 4,808.95 | 3,952.85 |
| hash-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 530,393 | 444,783 | 5,303.93 | 4,447.83 |
| hash-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 353,089 | 266,979 | 353,089 | 266,979 |
| hash-map | stable | 100 | edit_miss_single | 1 / calls | 1 | 185,963 | 99,853 | 185,963 | 99,853 |
| hash-map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 833,472 | 747,507 | 26,046 | 23,359.59 |
| hash-map | stable | 100 | find_hit | 1 / calls | 1 | 210,412 | 124,802 | 210,412 | 124,802 |
| hash-map | stable | 100 | find_miss | 1 / calls | 1 | 529,145 | 443,535 | 529,145 | 443,535 |
| hash-map | stable | 100 | fold_full | 100 / entries | 1 | 538,687 | 453,077 | 5,386.87 | 4,530.77 |
| hash-map | stable | 100 | for_each_full | 100 / entries | 1 | 531,441 | 445,831 | 5,314.41 | 4,458.31 |
| hash-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 335,260 | 249,681 | 10,476.88 | 7,802.53 |
| hash-map | stable | 100 | get_hit_single | 1 / calls | 1 | 183,862 | 98,252 | 183,862 | 98,252 |
| hash-map | stable | 100 | get_key_value_hit | 1 / calls | 1 | 184,679 | 99,183 | 184,679 | 99,183 |
| hash-map | stable | 100 | get_key_value_miss | 1 / calls | 1 | 183,135 | 97,639 | 183,135 | 97,639 |
| hash-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 291,074 | 205,495 | 9,096.06 | 6,421.72 |
| hash-map | stable | 100 | get_miss_single | 1 / calls | 1 | 182,784 | 97,174 | 182,784 | 97,174 |
| hash-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 351,734 | 265,624 | 351,734 | 265,624 |
| hash-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 910,254 | 824,175 | 28,445.44 | 25,755.47 |
| hash-map | stable | 100 | insert_new_single | 1 / calls | 1 | 360,902 | 274,792 | 360,902 | 274,792 |
| hash-map | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 361,814 | 275,704 | 361,814 | 275,704 |
| hash-map | stable | 100 | is_empty | 1 / calls | 1 | 96,249 | 11,023 | 96,249 | 11,023 |
| hash-map | stable | 100 | iter_full | 100 / entries | 1 | 531,214 | 445,604 | 5,312.14 | 4,456.04 |
| hash-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 322,749 | 237,030 | 10,085.91 | 7,407.19 |
| hash-map | stable | 100 | keys_full | 100 / entries | 1 | 481,634 | 396,024 | 4,816.34 | 3,960.24 |
| hash-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 480,717 | 395,107 | 4,807.17 | 3,951.07 |
| hash-map | stable | 100 | len | 1 / calls | 1 | 96,256 | 11,030 | 96,256 | 11,030 |
| hash-map | stable | 100 | new_empty | 1 / calls | 1 | 400,966 | 313,469 | 400,966 | 313,469 |
| hash-map | stable | 100 | populate | 100 / entry | 1 | 2,107,395 | 2,020,874 | 21,073.95 | 20,208.74 |
| hash-map | stable | 100 | put_existing_single | 1 / calls | 1 | 351,020 | 264,910 | 351,020 | 264,910 |
| hash-map | stable | 100 | put_new_single | 1 / calls | 1 | 360,188 | 274,078 | 360,188 | 274,078 |
| hash-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 354,396 | 268,286 | 354,396 | 268,286 |
| hash-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 185,826 | 99,716 | 185,826 | 99,716 |
| hash-map | stable | 100 | replace_hit_single | 1 / calls | 1 | 353,099 | 266,989 | 353,099 | 266,989 |
| hash-map | stable | 100 | replace_miss_single | 1 / calls | 1 | 185,997 | 99,887 | 185,997 | 99,887 |
| hash-map | stable | 100 | storage | 1 / calls | 1 | 95,425 | 10,199 | 95,425 | 10,199 |
| hash-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 352,205 | 266,095 | 352,205 | 266,095 |
| hash-map | stable | 100 | swap_new_single | 1 / calls | 1 | 360,893 | 274,783 | 360,893 | 274,783 |
| hash-map | stable | 100 | take_hit_single | 1 / calls | 1 | 354,837 | 268,727 | 354,837 | 268,727 |
| hash-map | stable | 100 | take_miss_single | 1 / calls | 1 | 185,782 | 99,672 | 185,782 | 99,672 |
| hash-map | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 833,186 | 747,221 | 26,037.06 | 23,350.66 |
| hash-map | stable | 100 | try_next_full | 100 / entries | 1 | 531,017 | 445,407 | 5,310.17 | 4,454.07 |
| hash-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 480,387 | 394,777 | 4,803.87 | 3,947.77 |
| hash-map | stable | 100 | upsert_existing_single | 1 / calls | 1 | 352,725 | 266,615 | 352,725 | 266,615 |
| hash-map | stable | 100 | upsert_new_single | 1 / calls | 1 | 361,398 | 275,288 | 361,398 | 275,288 |
| hash-map | stable | 100 | values_full | 100 / entries | 1 | 530,832 | 445,222 | 5,308.32 | 4,452.22 |
| hash-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 529,778 | 444,168 | 5,297.78 | 4,441.68 |
| hash-map | stable | 100,000 | all_false | 1 / calls | 1 | 284,705 | 199,209 | 284,705 | 199,209 |
| hash-map | stable | 100,000 | all_true | 1 / calls | 1 | 486,317,907 | 486,232,411 | 486,317,907 | 486,232,411 |
| hash-map | stable | 100,000 | any_false | 1 / calls | 1 | 486,417,859 | 486,332,363 | 486,417,859 | 486,332,363 |
| hash-map | stable | 100,000 | any_true | 1 / calls | 1 | 148,743,621 | 148,658,125 | 148,743,621 | 148,658,125 |
| hash-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 6,795,638,421 | 6,787,177,792 | 67,956.38 | 67,871.78 |
| hash-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 5,717,323 | 5,630,990 | 178,666.34 | 175,968.44 |
| hash-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 186,525 | 100,884 | 186,525 | 100,884 |
| hash-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 185,667 | 100,026 | 185,667 | 100,026 |
| hash-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 439,349,724 | 439,264,114 | 4,393.50 | 4,392.64 |
| hash-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 488,849,722 | 488,764,112 | 4,888.50 | 4,887.64 |
| hash-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 439,495 | 353,499 | 439,495 | 353,499 |
| hash-map | stable | 100,000 | edit_miss_single | 1 / calls | 1 | 192,597 | 106,601 | 192,597 | 106,601 |
| hash-map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 6,087,657 | 6,001,179 | 190,239.28 | 187,536.84 |
| hash-map | stable | 100,000 | find_hit | 1 / calls | 1 | 148,719,681 | 148,634,185 | 148,719,681 | 148,634,185 |
| hash-map | stable | 100,000 | find_miss | 1 / calls | 1 | 486,317,398 | 486,231,788 | 486,317,398 | 486,231,788 |
| hash-map | stable | 100,000 | fold_full | 100,000 / entries | 1 | 495,917,340 | 495,831,730 | 4,959.17 | 4,958.32 |
| hash-map | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 488,617,394 | 488,531,784 | 4,886.17 | 4,885.32 |
| hash-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 907,697 | 822,222 | 28,365.53 | 25,694.44 |
| hash-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 186,388 | 100,892 | 186,388 | 100,892 |
| hash-map | stable | 100,000 | get_key_value_hit | 1 / calls | 1 | 187,599 | 101,958 | 187,599 | 101,958 |
| hash-map | stable | 100,000 | get_key_value_miss | 1 / calls | 1 | 186,292 | 100,651 | 186,292 | 100,651 |
| hash-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 693,144 | 607,669 | 21,660.75 | 18,989.66 |
| hash-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 185,436 | 99,940 | 185,436 | 99,940 |
| hash-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 438,140 | 352,144 | 438,140 | 352,144 |
| hash-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,731,721 | 6,645,357 | 210,366.28 | 207,667.41 |
| hash-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 767,798 | 681,802 | 767,798 | 681,802 |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,069,677 | 983,212 | 1,069,677 | 983,212 |
| hash-map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,369 | 11,143 | 96,369 | 11,143 |
| hash-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 489,216,567 | 489,130,957 | 4,892.17 | 4,891.31 |
| hash-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,684,890 | 2,599,274 | 83,902.81 | 81,227.31 |
| hash-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 439,316,887 | 439,231,277 | 4,393.17 | 4,392.31 |
| hash-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 438,850,046 | 438,764,436 | 4,388.50 | 4,387.64 |
| hash-map | stable | 100,000 | len | 1 / calls | 1 | 96,376 | 11,150 | 96,376 | 11,150 |
| hash-map | stable | 100,000 | new_empty | 1 / calls | 1 | 400,966 | 313,469 | 400,966 | 313,469 |
| hash-map | stable | 100,000 | populate | 100,000 / entry | 196 | 6,463,406,495 | 6,446,433,182 | 64,634.06 | 64,464.33 |
| hash-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 437,651 | 351,541 | 437,651 | 351,541 |
| hash-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 767,309 | 681,199 | 767,309 | 681,199 |
| hash-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 681,147 | 595,151 | 681,147 | 595,151 |
| hash-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 192,460 | 106,464 | 192,460 | 106,464 |
| hash-map | stable | 100,000 | replace_hit_single | 1 / calls | 1 | 439,505 | 353,509 | 439,505 | 353,509 |
| hash-map | stable | 100,000 | replace_miss_single | 1 / calls | 1 | 192,631 | 106,635 | 192,631 | 106,635 |
| hash-map | stable | 100,000 | storage | 1 / calls | 1 | 95,425 | 10,199 | 95,425 | 10,199 |
| hash-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 438,611 | 352,615 | 438,611 | 352,615 |
| hash-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 767,789 | 681,793 | 767,789 | 681,793 |
| hash-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 681,588 | 595,592 | 681,588 | 595,592 |
| hash-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 192,416 | 106,420 | 192,416 | 106,420 |
| hash-map | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 6,081,908 | 5,995,575 | 190,059.62 | 187,361.72 |
| hash-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 489,016,570 | 488,930,960 | 4,890.17 | 4,889.31 |
| hash-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 438,849,716 | 438,764,106 | 4,388.50 | 4,387.64 |
| hash-map | stable | 100,000 | upsert_existing_single | 1 / calls | 1 | 439,131 | 353,135 | 439,131 | 353,135 |
| hash-map | stable | 100,000 | upsert_new_single | 1 / calls | 1 | 768,296 | 682,300 | 768,296 | 682,300 |
| hash-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 488,816,585 | 488,730,975 | 4,888.17 | 4,887.31 |
| hash-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 488,249,707 | 488,164,097 | 4,882.50 | 4,881.64 |
| hash-set | retained | 100 | all_false | 1 / calls | 1 | 109,748 | 24,474 | 109,748 | 24,474 |
| hash-set | retained | 100 | all_true | 1 / calls | 1 | 321,661 | 236,387 | 321,661 | 236,387 |
| hash-set | retained | 100 | any_false | 1 / calls | 1 | 321,703 | 236,429 | 321,703 | 236,429 |
| hash-set | retained | 100 | any_true | 1 / calls | 1 | 119,293 | 34,019 | 119,293 | 34,019 |
| hash-set | retained | 100 | clear_all_bounded | 100 / entries | 1 | 689,386 | 603,286 | 6,893.86 | 6,032.86 |
| hash-set | retained | 100 | clear_step32 | 32 / entries | 1 | 344,992 | 258,892 | 10,781 | 8,090.38 |
| hash-set | retained | 100 | contains_hit_batch32 | 32 / keys | 1 | 195,692 | 110,449 | 6,115.38 | 3,451.53 |
| hash-set | retained | 100 | contains_hit_single | 1 / calls | 1 | 99,837 | 14,563 | 99,837 | 14,563 |
| hash-set | retained | 100 | contains_miss_batch32 | 32 / keys | 1 | 177,708 | 92,465 | 5,553.38 | 2,889.53 |
| hash-set | retained | 100 | contains_miss_single | 1 / calls | 1 | 99,107 | 13,833 | 99,107 | 13,833 |
| hash-set | retained | 100 | extend_mixed32 | 32 / entries | 1 | 551,333 | 465,704 | 17,229.16 | 14,553.25 |
| hash-set | retained | 100 | find_hit | 1 / calls | 1 | 119,298 | 34,024 | 119,298 | 34,024 |
| hash-set | retained | 100 | find_miss | 1 / calls | 1 | 321,711 | 236,437 | 321,711 | 236,437 |
| hash-set | retained | 100 | fold_full | 100 / entries | 1 | 320,972 | 235,698 | 3,209.72 | 2,356.98 |
| hash-set | retained | 100 | for_each_full | 100 / entries | 1 | 321,855 | 236,581 | 3,218.55 | 2,365.81 |
| hash-set | retained | 100 | get_hit_single | 1 / calls | 1 | 99,917 | 14,643 | 99,917 | 14,643 |
| hash-set | retained | 100 | get_miss_single | 1 / calls | 1 | 99,116 | 13,842 | 99,116 | 13,842 |
| hash-set | retained | 100 | insert_existing_single | 1 / calls | 1 | 103,205 | 17,431 | 103,205 | 17,431 |
| hash-set | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 724,306 | 638,563 | 22,634.56 | 19,955.09 |
| hash-set | retained | 100 | insert_new_single | 1 / calls | 1 | 197,837 | 112,063 | 197,837 | 112,063 |
| hash-set | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 198,696 | 112,922 | 198,696 | 112,922 |
| hash-set | retained | 100 | is_empty | 1 / calls | 1 | 95,267 | 10,377 | 95,267 | 10,377 |
| hash-set | retained | 100 | iter_full | 100 / entries | 1 | 321,780 | 236,506 | 3,217.80 | 2,365.06 |
| hash-set | retained | 100 | iter_prefix32 | 32 / entries | 1 | 181,986 | 96,733 | 5,687.06 | 3,022.91 |
| hash-set | retained | 100 | len | 1 / calls | 1 | 95,276 | 10,386 | 95,276 | 10,386 |
| hash-set | retained | 100 | new_empty | 1 / calls | 1 | 247,519 | 160,244 | 247,519 | 160,244 |
| hash-set | retained | 100 | populate | 100 / entry | 1 | 2,028,003 | 1,941,789 | 20,280.03 | 19,417.89 |
| hash-set | retained | 100 | remove_hit_single | 1 / calls | 1 | 191,174 | 105,400 | 191,174 | 105,400 |
| hash-set | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,280 | 16,506 | 102,280 | 16,506 |
| hash-set | retained | 100 | storage | 1 / calls | 1 | 94,461 | 9,571 | 94,461 | 9,571 |
| hash-set | retained | 100 | take_hit_single | 1 / calls | 1 | 194,170 | 108,396 | 194,170 | 108,396 |
| hash-set | retained | 100 | take_miss_single | 1 / calls | 1 | 98,646 | 12,872 | 98,646 | 12,872 |
| hash-set | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 551,263 | 465,634 | 17,226.97 | 14,551.06 |
| hash-set | retained | 100 | try_next_full | 100 / entries | 1 | 320,790 | 235,516 | 3,207.90 | 2,355.16 |
| hash-set | retained | 100,000 | all_false | 1 / calls | 1 | 439,958 | 354,684 | 439,958 | 354,684 |
| hash-set | retained | 100,000 | all_true | 1 / calls | 1 | 331,225,752 | 331,140,478 | 331,225,752 | 331,140,478 |
| hash-set | retained | 100,000 | any_false | 1 / calls | 1 | 331,325,694 | 331,240,420 | 331,325,694 | 331,240,420 |
| hash-set | retained | 100,000 | any_true | 1 / calls | 1 | 109,740,647 | 109,655,373 | 109,740,647 | 109,655,373 |
| hash-set | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 6,780,200,517 | 6,771,762,717 | 67,802.01 | 67,717.63 |
| hash-set | retained | 100,000 | clear_step32 | 32 / entries | 1 | 5,400,832 | 5,314,732 | 168,776 | 166,085.38 |
| hash-set | retained | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 6,640,603 | 6,555,474 | 207,518.84 | 204,858.56 |
| hash-set | retained | 100,000 | contains_hit_single | 1 / calls | 1 | 421,124 | 335,850 | 421,124 | 335,850 |
| hash-set | retained | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 4,136,156 | 4,051,027 | 129,254.88 | 126,594.59 |
| hash-set | retained | 100,000 | contains_miss_single | 1 / calls | 1 | 340,520 | 255,246 | 340,520 | 255,246 |
| hash-set | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 7,286,621 | 7,200,489 | 227,706.91 | 225,015.28 |
| hash-set | retained | 100,000 | find_hit | 1 / calls | 1 | 109,740,652 | 109,655,378 | 109,740,652 | 109,655,378 |
| hash-set | retained | 100,000 | find_miss | 1 / calls | 1 | 331,325,702 | 331,240,428 | 331,325,702 | 331,240,428 |
| hash-set | retained | 100,000 | fold_full | 100,000 / entries | 1 | 331,224,943 | 331,139,669 | 3,312.25 | 3,311.40 |
| hash-set | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 332,025,026 | 331,939,752 | 3,320.25 | 3,319.40 |
| hash-set | retained | 100,000 | get_hit_single | 1 / calls | 1 | 421,204 | 335,930 | 421,204 | 335,930 |
| hash-set | retained | 100,000 | get_miss_single | 1 / calls | 1 | 340,529 | 255,255 | 340,529 | 255,255 |
| hash-set | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 428,376 | 342,602 | 428,376 | 342,602 |
| hash-set | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,539,272 | 7,453,286 | 235,602.25 | 232,915.19 |
| hash-set | retained | 100,000 | insert_new_single | 1 / calls | 1 | 683,496 | 597,722 | 683,496 | 597,722 |
| hash-set | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 832,664 | 746,432 | 832,664 | 746,432 |
| hash-set | retained | 100,000 | is_empty | 1 / calls | 1 | 95,387 | 10,497 | 95,387 | 10,497 |
| hash-set | retained | 100,000 | iter_full | 100,000 / entries | 1 | 332,724,251 | 332,638,977 | 3,327.24 | 3,326.39 |
| hash-set | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,693,278 | 2,608,004 | 84,164.94 | 81,500.12 |
| hash-set | retained | 100,000 | len | 1 / calls | 1 | 95,396 | 10,506 | 95,396 | 10,506 |
| hash-set | retained | 100,000 | new_empty | 1 / calls | 1 | 567,384 | 480,109 | 567,384 | 480,109 |
| hash-set | retained | 100,000 | populate | 100,000 / entry | 196 | 6,268,631,532 | 6,251,746,945 | 62,686.32 | 62,517.47 |
| hash-set | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 677,010 | 591,236 | 677,010 | 591,236 |
| hash-set | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 347,675 | 261,901 | 347,675 | 261,901 |
| hash-set | retained | 100,000 | storage | 1 / calls | 1 | 94,461 | 9,571 | 94,461 | 9,571 |
| hash-set | retained | 100,000 | take_hit_single | 1 / calls | 1 | 681,302 | 595,528 | 681,302 | 595,528 |
| hash-set | retained | 100,000 | take_miss_single | 1 / calls | 1 | 340,068 | 254,294 | 340,068 | 254,294 |
| hash-set | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 7,287,736 | 7,201,636 | 227,741.75 | 225,051.12 |
| hash-set | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 331,724,261 | 331,638,987 | 3,317.24 | 3,316.39 |
| hash-set | stable | 100 | all_false | 1 / calls | 1 | 193,658 | 108,048 | 193,658 | 108,048 |
| hash-set | stable | 100 | all_true | 1 / calls | 1 | 458,028 | 372,418 | 458,028 | 372,418 |
| hash-set | stable | 100 | any_false | 1 / calls | 1 | 458,070 | 372,460 | 458,070 | 372,460 |
| hash-set | stable | 100 | any_true | 1 / calls | 1 | 205,637 | 120,027 | 205,637 | 120,027 |
| hash-set | stable | 100 | clear_all_bounded | 100 / entries | 1 | 840,495 | 754,059 | 8,404.95 | 7,540.59 |
| hash-set | stable | 100 | clear_step32 | 32 / entries | 1 | 504,252 | 417,816 | 15,757.88 | 13,056.75 |
| hash-set | stable | 100 | contains_hit_batch32 | 32 / keys | 1 | 327,440 | 241,861 | 10,232.50 | 7,558.16 |
| hash-set | stable | 100 | contains_hit_single | 1 / calls | 1 | 183,625 | 98,015 | 183,625 | 98,015 |
| hash-set | stable | 100 | contains_miss_batch32 | 32 / keys | 1 | 289,790 | 204,211 | 9,055.94 | 6,381.59 |
| hash-set | stable | 100 | contains_miss_single | 1 / calls | 1 | 182,759 | 97,149 | 182,759 | 97,149 |
| hash-set | stable | 100 | extend_mixed32 | 32 / entries | 1 | 746,192 | 660,227 | 23,318.50 | 20,632.09 |
| hash-set | stable | 100 | find_hit | 1 / calls | 1 | 205,642 | 120,032 | 205,642 | 120,032 |
| hash-set | stable | 100 | find_miss | 1 / calls | 1 | 458,078 | 372,468 | 458,078 | 372,468 |
| hash-set | stable | 100 | fold_full | 100 / entries | 1 | 457,339 | 371,729 | 4,573.39 | 3,717.29 |
| hash-set | stable | 100 | for_each_full | 100 / entries | 1 | 458,222 | 372,612 | 4,582.22 | 3,726.12 |
| hash-set | stable | 100 | get_hit_single | 1 / calls | 1 | 183,705 | 98,095 | 183,705 | 98,095 |
| hash-set | stable | 100 | get_miss_single | 1 / calls | 1 | 182,768 | 97,158 | 182,768 | 97,158 |
| hash-set | stable | 100 | insert_existing_single | 1 / calls | 1 | 186,915 | 100,805 | 186,915 | 100,805 |
| hash-set | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 891,015 | 804,936 | 27,844.22 | 25,154.25 |
| hash-set | stable | 100 | insert_new_single | 1 / calls | 1 | 360,330 | 274,220 | 360,330 | 274,220 |
| hash-set | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 361,240 | 275,130 | 361,240 | 275,130 |
| hash-set | stable | 100 | is_empty | 1 / calls | 1 | 96,251 | 11,025 | 96,251 | 11,025 |
| hash-set | stable | 100 | iter_full | 100 / entries | 1 | 458,147 | 372,537 | 4,581.47 | 3,725.37 |
| hash-set | stable | 100 | iter_prefix32 | 32 / entries | 1 | 281,294 | 195,565 | 8,790.44 | 6,111.41 |
| hash-set | stable | 100 | len | 1 / calls | 1 | 96,260 | 11,034 | 96,260 | 11,034 |
| hash-set | stable | 100 | new_empty | 1 / calls | 1 | 400,990 | 313,493 | 400,990 | 313,493 |
| hash-set | stable | 100 | populate | 100 / entry | 1 | 2,067,113 | 1,980,675 | 20,671.13 | 19,806.75 |
| hash-set | stable | 100 | remove_hit_single | 1 / calls | 1 | 354,305 | 268,195 | 354,305 | 268,195 |
| hash-set | stable | 100 | remove_miss_single | 1 / calls | 1 | 185,854 | 99,744 | 185,854 | 99,744 |
| hash-set | stable | 100 | storage | 1 / calls | 1 | 95,445 | 10,219 | 95,445 | 10,219 |
| hash-set | stable | 100 | take_hit_single | 1 / calls | 1 | 358,845 | 272,735 | 358,845 | 272,735 |
| hash-set | stable | 100 | take_miss_single | 1 / calls | 1 | 182,220 | 96,110 | 182,220 | 96,110 |
| hash-set | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 746,082 | 660,117 | 23,315.06 | 20,628.66 |
| hash-set | stable | 100 | try_next_full | 100 / entries | 1 | 457,157 | 371,547 | 4,571.57 | 3,715.47 |
| hash-set | stable | 100,000 | all_false | 1 / calls | 1 | 284,093 | 198,597 | 284,093 | 198,597 |
| hash-set | stable | 100,000 | all_true | 1 / calls | 1 | 414,619,461 | 414,533,965 | 414,619,461 | 414,533,965 |
| hash-set | stable | 100,000 | any_false | 1 / calls | 1 | 414,719,403 | 414,633,907 | 414,719,403 | 414,633,907 |
| hash-set | stable | 100,000 | any_true | 1 / calls | 1 | 130,710,816 | 130,625,320 | 130,710,816 | 130,625,320 |
| hash-set | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 6,783,244,399 | 6,774,783,770 | 67,832.44 | 67,747.84 |
| hash-set | stable | 100,000 | clear_step32 | 32 / entries | 1 | 5,713,416 | 5,627,083 | 178,544.25 | 175,846.34 |
| hash-set | stable | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 899,877 | 814,402 | 28,121.16 | 25,450.06 |
| hash-set | stable | 100,000 | contains_hit_single | 1 / calls | 1 | 186,151 | 100,655 | 186,151 | 100,655 |
| hash-set | stable | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 691,860 | 606,385 | 21,620.62 | 18,949.53 |
| hash-set | stable | 100,000 | contains_miss_single | 1 / calls | 1 | 185,411 | 99,915 | 185,411 | 99,915 |
| hash-set | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 3,841,746 | 3,755,268 | 120,054.56 | 117,352.12 |
| hash-set | stable | 100,000 | find_hit | 1 / calls | 1 | 130,710,821 | 130,625,325 | 130,710,821 | 130,625,325 |
| hash-set | stable | 100,000 | find_miss | 1 / calls | 1 | 414,719,411 | 414,633,915 | 414,719,411 | 414,633,915 |
| hash-set | stable | 100,000 | fold_full | 100,000 / entries | 1 | 414,618,886 | 414,533,276 | 4,146.19 | 4,145.33 |
| hash-set | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 415,418,969 | 415,333,359 | 4,154.19 | 4,153.33 |
| hash-set | stable | 100,000 | get_hit_single | 1 / calls | 1 | 186,231 | 100,735 | 186,231 | 100,735 |
| hash-set | stable | 100,000 | get_miss_single | 1 / calls | 1 | 185,420 | 99,924 | 185,420 | 99,924 |
| hash-set | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 193,325 | 107,329 | 193,325 | 107,329 |
| hash-set | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,711,552 | 6,625,188 | 209,736 | 207,037.12 |
| hash-set | stable | 100,000 | insert_new_single | 1 / calls | 1 | 767,228 | 681,232 | 767,228 | 681,232 |
| hash-set | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,069,098 | 982,633 | 1,069,098 | 982,633 |
| hash-set | stable | 100,000 | is_empty | 1 / calls | 1 | 96,371 | 11,145 | 96,371 | 11,145 |
| hash-set | stable | 100,000 | iter_full | 100,000 / entries | 1 | 416,118,194 | 416,032,584 | 4,161.18 | 4,160.33 |
| hash-set | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,641,787 | 2,556,322 | 82,555.84 | 79,885.06 |
| hash-set | stable | 100,000 | len | 1 / calls | 1 | 96,380 | 11,154 | 96,380 | 11,154 |
| hash-set | stable | 100,000 | new_empty | 1 / calls | 1 | 400,990 | 313,493 | 400,990 | 313,493 |
| hash-set | stable | 100,000 | populate | 100,000 / entry | 196 | 6,401,233,894 | 6,384,279,410 | 64,012.34 | 63,842.79 |
| hash-set | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 681,056 | 595,060 | 681,056 | 595,060 |
| hash-set | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 192,488 | 106,492 | 192,488 | 106,492 |
| hash-set | stable | 100,000 | storage | 1 / calls | 1 | 95,445 | 10,219 | 95,445 | 10,219 |
| hash-set | stable | 100,000 | take_hit_single | 1 / calls | 1 | 848,356 | 762,360 | 848,356 | 762,360 |
| hash-set | stable | 100,000 | take_miss_single | 1 / calls | 1 | 184,881 | 98,885 | 184,881 | 98,885 |
| hash-set | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 3,837,875 | 3,751,542 | 119,933.59 | 117,235.69 |
| hash-set | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 415,118,204 | 415,032,594 | 4,151.18 | 4,150.33 |

## Committed memory

Median before → after (net change) for each case. Full counters, all IC capacities and the median of each trial's maximum observed committed snapshot are in the memory CSVs. Missing counters remain unavailable.

| Collection | Placement | Size | Case | Wasm capacity bytes | Stable capacity bytes | Allocated block bytes |
|---|---|---:|---|---:|---:|---:|
| hash-map | retained | 100 | all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | any_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | any_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 27,904 (-8,704) |
| hash-map | retained | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 40,704 (4,096) |
| hash-map | retained | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 37,120 (512) |
| hash-map | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,200 → 36,608 (17,408) |
| hash-map | retained | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100,000 | all_false | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | all_true | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | any_false | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | any_true | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | clear_all_bounded | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 27,904 (-28,623,360) |
| hash-map | retained | 100,000 | clear_step32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | contains_key_hit | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | contains_key_miss | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | cursor_keys_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | cursor_values_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | edit_hit_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | edit_miss_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | extend_mixed32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,655,360 (4,096) |
| hash-map | retained | 100,000 | find_hit | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | find_miss | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | fold_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | for_each_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | get_hit_batch32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | get_hit_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | get_key_value_hit | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | get_key_value_miss | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | get_miss_batch32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | get_miss_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | insert_existing_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | insert_new_batch32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,659,456 (8,192) |
| hash-map | retained | 100,000 | insert_new_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,655,360 (4,096) |
| hash-map | retained | 100,000 | is_empty | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | iter_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | iter_prefix32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | keys_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | keys_try_next_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | len | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | new_empty | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,776 (512) |
| hash-map | retained | 100,000 | populate | 18,153,472 → 46,465,024 (28,311,552) | 65,536 → 65,536 (0) | 19,200 → 28,651,264 (28,632,064) |
| hash-map | retained | 100,000 | put_existing_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | put_new_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | remove_hit_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | remove_miss_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | replace_hit_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | replace_miss_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | storage | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | swap_existing_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | swap_new_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | take_hit_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | take_miss_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | try_extend_mixed32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,655,360 (4,096) |
| hash-map | retained | 100,000 | try_next_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | try_next_key_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | upsert_existing_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | upsert_new_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | values_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | values_try_next_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100 | all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | any_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | any_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 27,904 (-8,704) |
| hash-map | stable | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 40,704 (4,096) |
| hash-map | stable | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 37,120 (512) |
| hash-map | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 36,608 (17,408) |
| hash-map | stable | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100,000 | all_false | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | all_true | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | any_false | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | any_true | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 27,904 (-28,623,360) |
| hash-map | stable | 100,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,655,360 (4,096) |
| hash-map | stable | 100,000 | find_hit | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | find_miss | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | fold_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,659,456 (8,192) |
| hash-map | stable | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,655,360 (4,096) |
| hash-map | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | keys_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | new_empty | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,776 (512) |
| hash-map | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 29,687,808 (28,311,552) | 19,200 → 28,651,264 (28,632,064) |
| hash-map | stable | 100,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | storage | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,655,360 (4,096) |
| hash-map | stable | 100,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | values_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | retained | 100 | all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | any_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | any_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 27,904 (-8,704) |
| hash-set | retained | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 40,704 (4,096) |
| hash-set | retained | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 37,120 (512) |
| hash-set | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,200 → 36,608 (17,408) |
| hash-set | retained | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-set | retained | 100,000 | all_false | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | retained | 100,000 | all_true | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | retained | 100,000 | any_false | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | retained | 100,000 | any_true | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | retained | 100,000 | clear_all_bounded | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 27,904 (-28,623,360) |
| hash-set | retained | 100,000 | clear_step32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | retained | 100,000 | contains_hit_batch32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | retained | 100,000 | contains_hit_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | retained | 100,000 | contains_miss_batch32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | retained | 100,000 | contains_miss_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | retained | 100,000 | extend_mixed32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,655,360 (4,096) |
| hash-set | retained | 100,000 | find_hit | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | retained | 100,000 | find_miss | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | retained | 100,000 | fold_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | retained | 100,000 | for_each_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | retained | 100,000 | get_hit_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | retained | 100,000 | get_miss_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | retained | 100,000 | insert_existing_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | retained | 100,000 | insert_new_batch32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,659,456 (8,192) |
| hash-set | retained | 100,000 | insert_new_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | retained | 100,000 | insert_partition_boundary_probe | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,655,360 (4,096) |
| hash-set | retained | 100,000 | is_empty | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | retained | 100,000 | iter_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | retained | 100,000 | iter_prefix32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | retained | 100,000 | len | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | retained | 100,000 | new_empty | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,776 (512) |
| hash-set | retained | 100,000 | populate | 18,153,472 → 46,465,024 (28,311,552) | 65,536 → 65,536 (0) | 19,200 → 28,651,264 (28,632,064) |
| hash-set | retained | 100,000 | remove_hit_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | retained | 100,000 | remove_miss_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | retained | 100,000 | storage | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | retained | 100,000 | take_hit_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | retained | 100,000 | take_miss_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | retained | 100,000 | try_extend_mixed32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,655,360 (4,096) |
| hash-set | retained | 100,000 | try_next_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | stable | 100 | all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | any_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | any_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 27,904 (-8,704) |
| hash-set | stable | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 40,704 (4,096) |
| hash-set | stable | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 37,120 (512) |
| hash-set | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 36,608 (17,408) |
| hash-set | stable | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-set | stable | 100,000 | all_false | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | stable | 100,000 | all_true | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | stable | 100,000 | any_false | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | stable | 100,000 | any_true | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | stable | 100,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 27,904 (-28,623,360) |
| hash-set | stable | 100,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | stable | 100,000 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | stable | 100,000 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | stable | 100,000 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | stable | 100,000 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | stable | 100,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,655,360 (4,096) |
| hash-set | stable | 100,000 | find_hit | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | stable | 100,000 | find_miss | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | stable | 100,000 | fold_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | stable | 100,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | stable | 100,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | stable | 100,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,659,456 (8,192) |
| hash-set | stable | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | stable | 100,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,655,360 (4,096) |
| hash-set | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | stable | 100,000 | new_empty | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,776 (512) |
| hash-set | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 29,687,808 (28,311,552) | 19,200 → 28,651,264 (28,632,064) |
| hash-set | stable | 100,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | stable | 100,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | stable | 100,000 | storage | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | stable | 100,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | stable | 100,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-set | stable | 100,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,655,360 (4,096) |
| hash-set | stable | 100,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |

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
- Archived raw-file SHA-256: `1fc2dee837057ef4f4fa6e7571959fe5643482ab63b12b2a5388c18a5f510ecb` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [hash-map-retained](artifacts/hash-map-retained.wasm) | 1,086,094 | `8e3dd15deab4e2b437e3fb7df722e1dc27d852d8204c4641234e42204bc70343` |
| [hash-map-stable](artifacts/hash-map-stable.wasm) | 1,086,147 | `17878f5d645d1a203d0d0ec1958fe8d43798a81795727dc5cfa8e4159824a348` |
| [hash-set-retained](artifacts/hash-set-retained.wasm) | 1,068,630 | `2202d7443b6de10718129962aa34c2288c2008595cdcfad00030eca5746af925` |
| [hash-set-stable](artifacts/hash-set-stable.wasm) | 1,068,683 | `02721ec87a2f7b901bd972fa41293aaa14bd99711c8afd6c0e02ebf1b2dfa1e4` |
