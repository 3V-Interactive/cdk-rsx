# cdk-rsx collection API benchmark — 2026-10-17 02:22:33 UTC

Focused configuration (complete for the selected cases): 174 cases, 174 verified samples, 1,342 measured canister messages; 1 trial(s) per case. Sizes: 100,000. Placements: retained, stable.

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
| hash-map | retained | 100,000 | all_false | 1 / calls | 1 | 442,491 | 356,664 | 442,491 | 356,664 |
| hash-map | retained | 100,000 | all_true | 1 / calls | 1 | 397,784,757 | 397,698,930 | 397,784,757 | 397,698,930 |
| hash-map | retained | 100,000 | any_false | 1 / calls | 1 | 397,884,709 | 397,798,882 | 397,884,709 | 397,798,882 |
| hash-map | retained | 100,000 | any_true | 1 / calls | 1 | 126,485,377 | 126,399,550 | 126,485,377 | 126,399,550 |
| hash-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,091,309,709 | 11,082,903,868 | 110,913.10 | 110,829.04 |
| hash-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 6,822,066 | 6,736,292 | 213,189.56 | 210,509.12 |
| hash-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 430,064 | 344,237 | 430,064 | 344,237 |
| hash-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 349,288 | 263,461 | 349,288 | 263,461 |
| hash-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 361,183,703 | 361,097,876 | 3,611.84 | 3,610.98 |
| hash-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 400,283,701 | 400,197,874 | 4,002.84 | 4,001.98 |
| hash-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 594,550 | 508,776 | 594,550 | 508,776 |
| hash-map | retained | 100,000 | edit_miss_single | 1 / calls | 1 | 347,795 | 262,021 | 347,795 | 262,021 |
| hash-map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 8,498,986 | 8,412,854 | 265,593.31 | 262,901.69 |
| hash-map | retained | 100,000 | find_hit | 1 / calls | 1 | 126,461,428 | 126,375,601 | 126,461,428 | 126,375,601 |
| hash-map | retained | 100,000 | find_miss | 1 / calls | 1 | 397,784,014 | 397,698,187 | 397,784,014 | 397,698,187 |
| hash-map | retained | 100,000 | fold_full | 100,000 / entries | 1 | 407,383,956 | 407,298,129 | 4,073.84 | 4,072.98 |
| hash-map | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 400,084,010 | 399,998,183 | 4,000.84 | 3,999.98 |
| hash-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 6,897,893 | 6,812,211 | 215,559.16 | 212,881.59 |
| hash-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 430,708 | 344,881 | 430,708 | 344,881 |
| hash-map | retained | 100,000 | get_key_value_hit | 1 / calls | 1 | 431,398 | 345,571 | 431,398 | 345,571 |
| hash-map | retained | 100,000 | get_key_value_miss | 1 / calls | 1 | 349,869 | 264,042 | 349,869 | 264,042 |
| hash-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 4,359,224 | 4,273,542 | 136,225.75 | 133,548.19 |
| hash-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 349,527 | 263,700 | 349,527 | 263,700 |
| hash-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 593,299 | 507,525 | 593,299 | 507,525 |
| hash-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,570,134 | 7,484,148 | 236,566.69 | 233,879.62 |
| hash-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 684,337 | 598,563 | 684,337 | 598,563 |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 836,335 | 750,103 | 836,335 | 750,103 |
| hash-map | retained | 100,000 | is_empty | 1 / calls | 1 | 96,972 | 11,529 | 96,972 | 11,529 |
| hash-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 400,683,177 | 400,597,350 | 4,006.83 | 4,005.97 |
| hash-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,735,667 | 2,649,720 | 85,489.59 | 82,803.75 |
| hash-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 361,183,497 | 361,097,670 | 3,611.83 | 3,610.98 |
| hash-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 360,684,025 | 360,598,198 | 3,606.84 | 3,605.98 |
| hash-map | retained | 100,000 | len | 1 / calls | 1 | 96,979 | 11,536 | 96,979 | 11,536 |
| hash-map | retained | 100,000 | new_empty | 1 / calls | 1 | 567,860 | 480,585 | 567,860 | 480,585 |
| hash-map | retained | 100,000 | populate | 100,000 / entry | 196 | 6,365,218,451 | 6,348,315,732 | 63,652.18 | 63,483.16 |
| hash-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 592,585 | 506,811 | 592,585 | 506,811 |
| hash-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 683,623 | 597,849 | 683,623 | 597,849 |
| hash-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 677,146 | 591,372 | 677,146 | 591,372 |
| hash-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 347,658 | 261,884 | 347,658 | 261,884 |
| hash-map | retained | 100,000 | replace_hit_single | 1 / calls | 1 | 594,560 | 508,786 | 594,560 | 508,786 |
| hash-map | retained | 100,000 | replace_miss_single | 1 / calls | 1 | 347,829 | 262,055 | 347,829 | 262,055 |
| hash-map | retained | 100,000 | storage | 1 / calls | 1 | 95,475 | 10,032 | 95,475 | 10,032 |
| hash-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 593,666 | 507,892 | 593,666 | 507,892 |
| hash-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 684,328 | 598,554 | 684,328 | 598,554 |
| hash-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 677,483 | 591,709 | 677,483 | 591,709 |
| hash-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 347,614 | 261,840 | 347,614 | 261,840 |
| hash-map | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 8,501,579 | 8,415,479 | 265,674.34 | 262,983.72 |
| hash-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 400,483,180 | 400,397,353 | 4,004.83 | 4,003.97 |
| hash-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 360,683,695 | 360,597,868 | 3,606.84 | 3,605.98 |
| hash-map | retained | 100,000 | upsert_existing_single | 1 / calls | 1 | 594,186 | 508,412 | 594,186 | 508,412 |
| hash-map | retained | 100,000 | upsert_new_single | 1 / calls | 1 | 684,835 | 599,061 | 684,835 | 599,061 |
| hash-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 400,283,195 | 400,197,368 | 4,002.83 | 4,001.97 |
| hash-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 399,683,686 | 399,597,859 | 3,996.84 | 3,995.98 |
| hash-map | stable | 100,000 | all_false | 1 / calls | 1 | 286,907 | 200,858 | 286,907 | 200,858 |
| hash-map | stable | 100,000 | all_true | 1 / calls | 1 | 491,578,643 | 491,492,594 | 491,578,643 | 491,492,594 |
| hash-map | stable | 100,000 | any_false | 1 / calls | 1 | 491,678,595 | 491,592,546 | 491,678,595 | 491,592,546 |
| hash-map | stable | 100,000 | any_true | 1 / calls | 1 | 150,071,427 | 149,985,378 | 150,071,427 | 149,985,378 |
| hash-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,718,060,121 | 11,709,632,544 | 117,180.60 | 117,096.33 |
| hash-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 7,302,437 | 7,216,441 | 228,201.16 | 225,513.78 |
| hash-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 195,310 | 109,116 | 195,310 | 109,116 |
| hash-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 194,398 | 108,204 | 194,398 | 108,204 |
| hash-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 444,610,454 | 444,524,291 | 4,446.10 | 4,445.24 |
| hash-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 494,110,452 | 494,024,289 | 4,941.10 | 4,940.24 |
| hash-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 439,495 | 353,499 | 439,495 | 353,499 |
| hash-map | stable | 100,000 | edit_miss_single | 1 / calls | 1 | 192,597 | 106,601 | 192,597 | 106,601 |
| hash-map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 6,092,612 | 6,006,134 | 190,394.12 | 187,691.69 |
| hash-map | stable | 100,000 | find_hit | 1 / calls | 1 | 150,047,487 | 149,961,438 | 150,047,487 | 149,961,438 |
| hash-map | stable | 100,000 | find_miss | 1 / calls | 1 | 491,578,134 | 491,491,971 | 491,578,134 | 491,491,971 |
| hash-map | stable | 100,000 | fold_full | 100,000 / entries | 1 | 501,178,076 | 501,091,913 | 5,011.78 | 5,010.92 |
| hash-map | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 493,878,130 | 493,791,967 | 4,938.78 | 4,937.92 |
| hash-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 3,561,492 | 3,475,464 | 111,296.62 | 108,608.25 |
| hash-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 275,782 | 189,733 | 275,782 | 189,733 |
| hash-map | stable | 100,000 | get_key_value_hit | 1 / calls | 1 | 276,748 | 190,554 | 276,748 | 190,554 |
| hash-map | stable | 100,000 | get_key_value_miss | 1 / calls | 1 | 194,979 | 108,785 | 194,979 | 108,785 |
| hash-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 914,933 | 828,905 | 28,591.66 | 25,903.28 |
| hash-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 194,361 | 108,312 | 194,361 | 108,312 |
| hash-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 438,140 | 352,144 | 438,140 | 352,144 |
| hash-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,742,403 | 6,656,039 | 210,700.09 | 208,001.22 |
| hash-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 768,058 | 682,062 | 768,058 | 682,062 |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,072,758 | 986,293 | 1,072,758 | 986,293 |
| hash-map | stable | 100,000 | is_empty | 1 / calls | 1 | 177,915 | 92,250 | 177,915 | 92,250 |
| hash-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 494,477,297 | 494,391,134 | 4,944.77 | 4,943.91 |
| hash-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,688,582 | 2,602,413 | 84,018.19 | 81,325.41 |
| hash-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 444,577,617 | 444,491,454 | 4,445.78 | 4,444.91 |
| hash-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 444,110,776 | 444,024,613 | 4,441.11 | 4,440.25 |
| hash-map | stable | 100,000 | len | 1 / calls | 1 | 177,922 | 92,257 | 177,922 | 92,257 |
| hash-map | stable | 100,000 | new_empty | 1 / calls | 1 | 401,466 | 313,969 | 401,466 | 313,969 |
| hash-map | stable | 100,000 | populate | 100,000 / entry | 196 | 6,505,172,411 | 6,488,199,098 | 65,051.72 | 64,881.99 |
| hash-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 437,651 | 351,541 | 437,651 | 351,541 |
| hash-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 767,569 | 681,459 | 767,569 | 681,459 |
| hash-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 681,181 | 595,185 | 681,181 | 595,185 |
| hash-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 192,460 | 106,464 | 192,460 | 106,464 |
| hash-map | stable | 100,000 | replace_hit_single | 1 / calls | 1 | 439,505 | 353,509 | 439,505 | 353,509 |
| hash-map | stable | 100,000 | replace_miss_single | 1 / calls | 1 | 192,631 | 106,635 | 192,631 | 106,635 |
| hash-map | stable | 100,000 | storage | 1 / calls | 1 | 176,418 | 90,753 | 176,418 | 90,753 |
| hash-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 438,611 | 352,615 | 438,611 | 352,615 |
| hash-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 768,049 | 682,053 | 768,049 | 682,053 |
| hash-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 681,622 | 595,626 | 681,622 | 595,626 |
| hash-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 192,416 | 106,420 | 192,416 | 106,420 |
| hash-map | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 6,086,863 | 6,000,530 | 190,214.47 | 187,516.56 |
| hash-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 494,277,300 | 494,191,137 | 4,942.77 | 4,941.91 |
| hash-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 444,110,446 | 444,024,283 | 4,441.10 | 4,440.24 |
| hash-map | stable | 100,000 | upsert_existing_single | 1 / calls | 1 | 439,131 | 353,135 | 439,131 | 353,135 |
| hash-map | stable | 100,000 | upsert_new_single | 1 / calls | 1 | 768,556 | 682,560 | 768,556 | 682,560 |
| hash-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 494,077,315 | 493,991,152 | 4,940.77 | 4,939.91 |
| hash-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 493,510,437 | 493,424,274 | 4,935.10 | 4,934.24 |
| hash-set | retained | 100,000 | all_false | 1 / calls | 1 | 441,885 | 356,058 | 441,885 | 356,058 |
| hash-set | retained | 100,000 | all_true | 1 / calls | 1 | 335,206,063 | 335,120,236 | 335,206,063 | 335,120,236 |
| hash-set | retained | 100,000 | any_false | 1 / calls | 1 | 335,306,005 | 335,220,178 | 335,306,005 | 335,220,178 |
| hash-set | retained | 100,000 | any_true | 1 / calls | 1 | 110,745,866 | 110,660,039 | 110,745,866 | 110,660,039 |
| hash-set | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,051,714,217 | 11,043,308,376 | 110,517.14 | 110,433.08 |
| hash-set | retained | 100,000 | clear_step32 | 32 / entries | 1 | 6,809,440 | 6,723,666 | 212,795 | 210,114.56 |
| hash-set | retained | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 6,881,400 | 6,795,718 | 215,043.75 | 212,366.19 |
| hash-set | retained | 100,000 | contains_hit_single | 1 / calls | 1 | 430,199 | 344,372 | 430,199 | 344,372 |
| hash-set | retained | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 4,359,467 | 4,273,785 | 136,233.34 | 133,555.78 |
| hash-set | retained | 100,000 | contains_miss_single | 1 / calls | 1 | 349,541 | 263,714 | 349,541 | 263,714 |
| hash-set | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 7,290,744 | 7,204,612 | 227,835.75 | 225,144.12 |
| hash-set | retained | 100,000 | find_hit | 1 / calls | 1 | 110,745,871 | 110,660,044 | 110,745,871 | 110,660,044 |
| hash-set | retained | 100,000 | find_miss | 1 / calls | 1 | 335,306,013 | 335,220,186 | 335,306,013 | 335,220,186 |
| hash-set | retained | 100,000 | fold_full | 100,000 / entries | 1 | 335,205,254 | 335,119,427 | 3,352.05 | 3,351.19 |
| hash-set | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 336,005,337 | 335,919,510 | 3,360.05 | 3,359.20 |
| hash-set | retained | 100,000 | get_hit_single | 1 / calls | 1 | 430,588 | 344,761 | 430,588 | 344,761 |
| hash-set | retained | 100,000 | get_miss_single | 1 / calls | 1 | 349,555 | 263,728 | 349,555 | 263,728 |
| hash-set | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 428,350 | 342,576 | 428,350 | 342,576 |
| hash-set | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,549,122 | 7,463,136 | 235,910.06 | 233,223 |
| hash-set | retained | 100,000 | insert_new_single | 1 / calls | 1 | 683,730 | 597,956 | 683,730 | 597,956 |
| hash-set | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 835,719 | 749,487 | 835,719 | 749,487 |
| hash-set | retained | 100,000 | is_empty | 1 / calls | 1 | 96,974 | 11,531 | 96,974 | 11,531 |
| hash-set | retained | 100,000 | iter_full | 100,000 / entries | 1 | 336,704,566 | 336,618,739 | 3,367.05 | 3,366.19 |
| hash-set | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,696,315 | 2,610,488 | 84,259.84 | 81,577.75 |
| hash-set | retained | 100,000 | len | 1 / calls | 1 | 96,983 | 11,540 | 96,983 | 11,540 |
| hash-set | retained | 100,000 | new_empty | 1 / calls | 1 | 567,884 | 480,609 | 567,884 | 480,609 |
| hash-set | retained | 100,000 | populate | 100,000 / entry | 196 | 6,307,797,474 | 6,290,912,887 | 63,077.97 | 62,909.13 |
| hash-set | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 676,878 | 591,104 | 676,878 | 591,104 |
| hash-set | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 347,638 | 261,864 | 347,638 | 261,864 |
| hash-set | retained | 100,000 | storage | 1 / calls | 1 | 95,495 | 10,052 | 95,495 | 10,052 |
| hash-set | retained | 100,000 | take_hit_single | 1 / calls | 1 | 688,993 | 603,219 | 688,993 | 603,219 |
| hash-set | retained | 100,000 | take_miss_single | 1 / calls | 1 | 347,506 | 261,732 | 347,506 | 261,732 |
| hash-set | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 7,291,859 | 7,205,759 | 227,870.59 | 225,179.97 |
| hash-set | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 335,704,576 | 335,618,749 | 3,357.05 | 3,356.19 |
| hash-set | stable | 100,000 | all_false | 1 / calls | 1 | 286,197 | 200,148 | 286,197 | 200,148 |
| hash-set | stable | 100,000 | all_true | 1 / calls | 1 | 418,599,949 | 418,513,900 | 418,599,949 | 418,513,900 |
| hash-set | stable | 100,000 | any_false | 1 / calls | 1 | 418,699,891 | 418,613,842 | 418,699,891 | 418,613,842 |
| hash-set | stable | 100,000 | any_true | 1 / calls | 1 | 131,716,212 | 131,630,163 | 131,716,212 | 131,630,163 |
| hash-set | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,678,464,629 | 11,670,037,052 | 116,784.65 | 116,700.37 |
| hash-set | stable | 100,000 | clear_step32 | 32 / entries | 1 | 7,289,811 | 7,203,815 | 227,806.59 | 225,119.22 |
| hash-set | stable | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 1,140,679 | 1,054,651 | 35,646.22 | 32,957.84 |
| hash-set | stable | 100,000 | contains_hit_single | 1 / calls | 1 | 195,169 | 109,120 | 195,169 | 109,120 |
| hash-set | stable | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 915,176 | 829,148 | 28,599.25 | 25,910.88 |
| hash-set | stable | 100,000 | contains_miss_single | 1 / calls | 1 | 194,375 | 108,326 | 194,375 | 108,326 |
| hash-set | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 3,845,858 | 3,759,380 | 120,183.06 | 117,480.62 |
| hash-set | stable | 100,000 | find_hit | 1 / calls | 1 | 131,716,217 | 131,630,168 | 131,716,217 | 131,630,168 |
| hash-set | stable | 100,000 | find_miss | 1 / calls | 1 | 418,699,899 | 418,613,850 | 418,699,899 | 418,613,850 |
| hash-set | stable | 100,000 | fold_full | 100,000 / entries | 1 | 418,599,374 | 418,513,211 | 4,185.99 | 4,185.13 |
| hash-set | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 419,399,457 | 419,313,294 | 4,193.99 | 4,193.13 |
| hash-set | stable | 100,000 | get_hit_single | 1 / calls | 1 | 195,656 | 109,607 | 195,656 | 109,607 |
| hash-set | stable | 100,000 | get_miss_single | 1 / calls | 1 | 194,389 | 108,340 | 194,389 | 108,340 |
| hash-set | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 193,288 | 107,292 | 193,288 | 107,292 |
| hash-set | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,721,391 | 6,635,027 | 210,043.47 | 207,344.59 |
| hash-set | stable | 100,000 | insert_new_single | 1 / calls | 1 | 767,451 | 681,455 | 767,451 | 681,455 |
| hash-set | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,072,142 | 985,677 | 1,072,142 | 985,677 |
| hash-set | stable | 100,000 | is_empty | 1 / calls | 1 | 177,917 | 92,252 | 177,917 | 92,252 |
| hash-set | stable | 100,000 | iter_full | 100,000 / entries | 1 | 420,098,686 | 420,012,523 | 4,200.99 | 4,200.13 |
| hash-set | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,645,001 | 2,558,983 | 82,656.28 | 79,968.22 |
| hash-set | stable | 100,000 | len | 1 / calls | 1 | 177,926 | 92,261 | 177,926 | 92,261 |
| hash-set | stable | 100,000 | new_empty | 1 / calls | 1 | 401,490 | 313,993 | 401,490 | 313,993 |
| hash-set | stable | 100,000 | populate | 100,000 / entry | 196 | 6,440,397,691 | 6,423,443,207 | 64,403.98 | 64,234.43 |
| hash-set | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 680,913 | 594,917 | 680,913 | 594,917 |
| hash-set | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 192,440 | 106,444 | 192,440 | 106,444 |
| hash-set | stable | 100,000 | storage | 1 / calls | 1 | 176,438 | 90,773 | 176,438 | 90,773 |
| hash-set | stable | 100,000 | take_hit_single | 1 / calls | 1 | 856,174 | 770,178 | 856,174 | 770,178 |
| hash-set | stable | 100,000 | take_miss_single | 1 / calls | 1 | 192,308 | 106,312 | 192,308 | 106,312 |
| hash-set | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 3,841,987 | 3,755,654 | 120,062.09 | 117,364.19 |
| hash-set | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 419,098,696 | 419,012,533 | 4,190.99 | 4,190.13 |

## Committed memory

Median before → after (net change) for each case. Full counters, all IC capacities and the median of each trial's maximum observed committed snapshot are in the memory CSVs. Missing counters remain unavailable.

| Collection | Placement | Size | Case | Wasm capacity bytes | Stable capacity bytes | Allocated block bytes |
|---|---|---:|---|---:|---:|---:|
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
- Archived raw-file SHA-256: `bb7909dcddbb01687b7c8e9818f320b1d1de2174d03132f56fe3d72e2df32872` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [hash-map-retained](artifacts/hash-map-retained.wasm) | 1,073,552 | `f80cf45c3324f5d75c9defd56f54c3a59632456e5837fb235ae8a492e27c93d7` |
| [hash-map-stable](artifacts/hash-map-stable.wasm) | 1,073,605 | `141d0645caef4fe2c7dabee9ef0d22f16769ee07f2bf3d2b4139ccc7b8e84b7d` |
| [hash-set-retained](artifacts/hash-set-retained.wasm) | 1,054,909 | `be479e08f660c513dabf9335986040ee25e07d33941670a28e77dd376d963d98` |
| [hash-set-stable](artifacts/hash-set-stable.wasm) | 1,054,962 | `4a4cf577b1ffa288faae7d8622845b4dd54c1c10fb9cda379bbb56c41ad6e38e` |
