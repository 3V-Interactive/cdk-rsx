# cdk-rsx collection API benchmark — 2026-10-17 02:59:23 UTC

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
| hash-map | retained | 100 | all_false | 1 / calls | 1 | 111,921 | 26,094 | 111,921 | 26,094 |
| hash-map | retained | 100 | all_true | 1 / calls | 1 | 384,588 | 298,761 | 384,588 | 298,761 |
| hash-map | retained | 100 | any_false | 1 / calls | 1 | 384,640 | 298,813 | 384,640 | 298,813 |
| hash-map | retained | 100 | any_true | 1 / calls | 1 | 123,929 | 38,102 | 123,929 | 38,102 |
| hash-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 2,959,140 | 2,873,366 | 29,591.40 | 28,733.66 |
| hash-map | retained | 100 | clear_step32 | 32 / entries | 1 | 1,103,106 | 1,017,332 | 34,472.06 | 31,791.62 |
| hash-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 101,522 | 15,695 | 101,522 | 15,695 |
| hash-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 100,674 | 14,847 | 100,674 | 14,847 |
| hash-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 346,144 | 260,317 | 3,461.44 | 2,603.17 |
| hash-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 385,242 | 299,415 | 3,852.42 | 2,994.15 |
| hash-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 189,379 | 103,605 | 189,379 | 103,605 |
| hash-map | retained | 100 | edit_miss_single | 1 / calls | 1 | 102,400 | 16,626 | 102,400 | 16,626 |
| hash-map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 644,280 | 558,651 | 20,133.75 | 17,457.84 |
| hash-map | retained | 100 | find_hit | 1 / calls | 1 | 125,135 | 39,308 | 125,135 | 39,308 |
| hash-map | retained | 100 | find_miss | 1 / calls | 1 | 383,965 | 298,138 | 383,965 | 298,138 |
| hash-map | retained | 100 | fold_full | 100 / entries | 1 | 393,507 | 307,680 | 3,935.07 | 3,076.80 |
| hash-map | retained | 100 | for_each_full | 100 / entries | 1 | 386,261 | 300,434 | 3,862.61 | 3,004.34 |
| hash-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 205,091 | 119,295 | 6,409.09 | 3,727.97 |
| hash-map | retained | 100 | get_hit_single | 1 / calls | 1 | 101,653 | 15,826 | 101,653 | 15,826 |
| hash-map | retained | 100 | get_key_value_hit | 1 / calls | 1 | 102,686 | 16,859 | 102,686 | 16,859 |
| hash-map | retained | 100 | get_key_value_miss | 1 / calls | 1 | 101,286 | 15,459 | 101,286 | 15,459 |
| hash-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 180,579 | 94,783 | 5,643.09 | 2,961.97 |
| hash-map | retained | 100 | get_miss_single | 1 / calls | 1 | 100,719 | 14,892 | 100,719 | 14,892 |
| hash-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 188,128 | 102,354 | 188,128 | 102,354 |
| hash-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 752,188 | 666,445 | 23,505.88 | 20,826.41 |
| hash-map | retained | 100 | insert_new_single | 1 / calls | 1 | 198,680 | 112,906 | 198,680 | 112,906 |
| hash-map | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 199,541 | 113,767 | 199,541 | 113,767 |
| hash-map | retained | 100 | is_empty | 1 / calls | 1 | 96,852 | 11,409 | 96,852 | 11,409 |
| hash-map | retained | 100 | iter_full | 100 / entries | 1 | 386,034 | 300,207 | 3,860.34 | 3,002.07 |
| hash-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 221,022 | 135,096 | 6,906.94 | 4,221.75 |
| hash-map | retained | 100 | keys_full | 100 / entries | 1 | 346,854 | 261,027 | 3,468.54 | 2,610.27 |
| hash-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 345,966 | 260,139 | 3,459.66 | 2,601.39 |
| hash-map | retained | 100 | len | 1 / calls | 1 | 96,859 | 11,416 | 96,859 | 11,416 |
| hash-map | retained | 100 | new_empty | 1 / calls | 1 | 247,995 | 160,720 | 247,995 | 160,720 |
| hash-map | retained | 100 | populate | 100 / entry | 1 | 2,115,342 | 2,029,151 | 21,153.42 | 20,291.51 |
| hash-map | retained | 100 | put_existing_single | 1 / calls | 1 | 187,414 | 101,640 | 187,414 | 101,640 |
| hash-map | retained | 100 | put_new_single | 1 / calls | 1 | 197,966 | 112,192 | 197,966 | 112,192 |
| hash-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 191,310 | 105,536 | 191,310 | 105,536 |
| hash-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,263 | 16,489 | 102,263 | 16,489 |
| hash-map | retained | 100 | replace_hit_single | 1 / calls | 1 | 189,389 | 103,615 | 189,389 | 103,615 |
| hash-map | retained | 100 | replace_miss_single | 1 / calls | 1 | 102,434 | 16,660 | 102,434 | 16,660 |
| hash-map | retained | 100 | storage | 1 / calls | 1 | 95,475 | 10,032 | 95,475 | 10,032 |
| hash-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 188,495 | 102,721 | 188,495 | 102,721 |
| hash-map | retained | 100 | swap_new_single | 1 / calls | 1 | 198,671 | 112,897 | 198,671 | 112,897 |
| hash-map | retained | 100 | take_hit_single | 1 / calls | 1 | 191,647 | 105,873 | 191,647 | 105,873 |
| hash-map | retained | 100 | take_miss_single | 1 / calls | 1 | 102,219 | 16,445 | 102,219 | 16,445 |
| hash-map | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 644,056 | 558,427 | 20,126.75 | 17,450.84 |
| hash-map | retained | 100 | try_next_full | 100 / entries | 1 | 385,837 | 300,010 | 3,858.37 | 3,000.10 |
| hash-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 345,636 | 259,809 | 3,456.36 | 2,598.09 |
| hash-map | retained | 100 | upsert_existing_single | 1 / calls | 1 | 189,015 | 103,241 | 189,015 | 103,241 |
| hash-map | retained | 100 | upsert_new_single | 1 / calls | 1 | 199,176 | 113,402 | 199,176 | 113,402 |
| hash-map | retained | 100 | values_full | 100 / entries | 1 | 385,652 | 299,825 | 3,856.52 | 2,998.25 |
| hash-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 384,627 | 298,800 | 3,846.27 | 2,988 |
| hash-map | retained | 10,000 | all_false | 1 / calls | 1 | 526,985 | 441,158 | 526,985 | 441,158 |
| hash-map | retained | 10,000 | all_true | 1 / calls | 1 | 35,870,500 | 35,784,673 | 35,870,500 | 35,784,673 |
| hash-map | retained | 10,000 | any_false | 1 / calls | 1 | 35,880,452 | 35,794,625 | 35,880,452 | 35,794,625 |
| hash-map | retained | 10,000 | any_true | 1 / calls | 1 | 23,329,236 | 23,243,409 | 23,329,236 | 23,243,409 |
| hash-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 487,148,662 | 486,290,933 | 48,714.87 | 48,629.09 |
| hash-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 4,537,591 | 4,451,817 | 141,799.72 | 139,119.28 |
| hash-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 342,310 | 256,483 | 342,310 | 256,483 |
| hash-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 261,672 | 175,845 | 261,672 | 175,845 |
| hash-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 32,209,157 | 32,123,330 | 3,220.92 | 3,212.33 |
| hash-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 36,119,155 | 36,033,328 | 3,611.92 | 3,603.33 |
| hash-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 511,992 | 426,218 | 511,992 | 426,218 |
| hash-map | retained | 10,000 | edit_miss_single | 1 / calls | 1 | 266,130 | 180,356 | 266,130 | 180,356 |
| hash-map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 4,199,547 | 4,113,415 | 131,235.84 | 128,544.22 |
| hash-map | retained | 10,000 | find_hit | 1 / calls | 1 | 23,324,258 | 23,238,431 | 23,324,258 | 23,238,431 |
| hash-map | retained | 10,000 | find_miss | 1 / calls | 1 | 35,869,757 | 35,783,930 | 35,869,757 | 35,783,930 |
| hash-map | retained | 10,000 | fold_full | 10,000 / entries | 1 | 36,829,699 | 36,743,872 | 3,682.97 | 3,674.39 |
| hash-map | retained | 10,000 | for_each_full | 10,000 / entries | 1 | 36,099,753 | 36,013,926 | 3,609.98 | 3,601.39 |
| hash-map | retained | 10,000 | get_hit_batch32 | 32 / keys | 1 | 2,634,412 | 2,548,730 | 82,325.38 | 79,647.81 |
| hash-map | retained | 10,000 | get_hit_single | 1 / calls | 1 | 342,441 | 256,614 | 342,441 | 256,614 |
| hash-map | retained | 10,000 | get_key_value_hit | 1 / calls | 1 | 343,376 | 257,549 | 343,376 | 257,549 |
| hash-map | retained | 10,000 | get_key_value_miss | 1 / calls | 1 | 262,297 | 176,470 | 262,297 | 176,470 |
| hash-map | retained | 10,000 | get_miss_batch32 | 32 / keys | 1 | 1,886,192 | 1,800,510 | 58,943.50 | 56,265.94 |
| hash-map | retained | 10,000 | get_miss_single | 1 / calls | 1 | 261,717 | 175,890 | 261,717 | 175,890 |
| hash-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 510,741 | 424,967 | 510,741 | 424,967 |
| hash-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,626,009 | 4,540,023 | 144,562.78 | 141,875.72 |
| hash-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 602,185 | 516,411 | 602,185 | 516,411 |
| hash-map | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 602,472 | 516,698 | 602,472 | 516,698 |
| hash-map | retained | 10,000 | is_empty | 1 / calls | 1 | 96,972 | 11,529 | 96,972 | 11,529 |
| hash-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 36,158,926 | 36,073,099 | 3,615.89 | 3,607.31 |
| hash-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,685,578 | 1,599,896 | 52,674.31 | 49,996.75 |
| hash-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 32,209,246 | 32,123,419 | 3,220.92 | 3,212.34 |
| hash-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 32,159,479 | 32,073,652 | 3,215.95 | 3,207.37 |
| hash-map | retained | 10,000 | len | 1 / calls | 1 | 96,979 | 11,536 | 96,979 | 11,536 |
| hash-map | retained | 10,000 | new_empty | 1 / calls | 1 | 733,497 | 646,222 | 733,497 | 646,222 |
| hash-map | retained | 10,000 | populate | 10,000 / entry | 20 | 296,238,675 | 294,514,122 | 29,623.87 | 29,451.41 |
| hash-map | retained | 10,000 | put_existing_single | 1 / calls | 1 | 510,027 | 424,253 | 510,027 | 424,253 |
| hash-map | retained | 10,000 | put_new_single | 1 / calls | 1 | 601,471 | 515,697 | 601,471 | 515,697 |
| hash-map | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 691,945 | 606,171 | 691,945 | 606,171 |
| hash-map | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 265,993 | 180,219 | 265,993 | 180,219 |
| hash-map | retained | 10,000 | replace_hit_single | 1 / calls | 1 | 512,002 | 426,228 | 512,002 | 426,228 |
| hash-map | retained | 10,000 | replace_miss_single | 1 / calls | 1 | 266,164 | 180,390 | 266,164 | 180,390 |
| hash-map | retained | 10,000 | storage | 1 / calls | 1 | 95,475 | 10,032 | 95,475 | 10,032 |
| hash-map | retained | 10,000 | swap_existing_single | 1 / calls | 1 | 511,108 | 425,334 | 511,108 | 425,334 |
| hash-map | retained | 10,000 | swap_new_single | 1 / calls | 1 | 602,176 | 516,402 | 602,176 | 516,402 |
| hash-map | retained | 10,000 | take_hit_single | 1 / calls | 1 | 692,282 | 606,508 | 692,282 | 606,508 |
| hash-map | retained | 10,000 | take_miss_single | 1 / calls | 1 | 265,949 | 180,175 | 265,949 | 180,175 |
| hash-map | retained | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 4,198,077 | 4,111,977 | 131,189.91 | 128,499.28 |
| hash-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 36,138,929 | 36,053,102 | 3,613.89 | 3,605.31 |
| hash-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 32,159,149 | 32,073,322 | 3,215.91 | 3,207.33 |
| hash-map | retained | 10,000 | upsert_existing_single | 1 / calls | 1 | 511,628 | 425,854 | 511,628 | 425,854 |
| hash-map | retained | 10,000 | upsert_new_single | 1 / calls | 1 | 602,681 | 516,907 | 602,681 | 516,907 |
| hash-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 36,118,944 | 36,033,117 | 3,611.89 | 3,603.31 |
| hash-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 36,059,140 | 35,973,313 | 3,605.91 | 3,597.33 |
| hash-map | retained | 100,000 | all_false | 1 / calls | 1 | 442,053 | 356,226 | 442,053 | 356,226 |
| hash-map | retained | 100,000 | all_true | 1 / calls | 1 | 392,525,785 | 392,439,958 | 392,525,785 | 392,439,958 |
| hash-map | retained | 100,000 | any_false | 1 / calls | 1 | 392,625,737 | 392,539,910 | 392,625,737 | 392,539,910 |
| hash-map | retained | 100,000 | any_true | 1 / calls | 1 | 125,159,335 | 125,073,508 | 125,159,335 | 125,073,508 |
| hash-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,091,309,709 | 11,082,903,868 | 110,913.10 | 110,829.04 |
| hash-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 6,822,066 | 6,736,292 | 213,189.56 | 210,509.12 |
| hash-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 422,809 | 336,982 | 422,809 | 336,982 |
| hash-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 342,087 | 256,260 | 342,087 | 256,260 |
| hash-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 355,924,737 | 355,838,910 | 3,559.25 | 3,558.39 |
| hash-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 395,024,735 | 394,938,908 | 3,950.25 | 3,949.39 |
| hash-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 594,550 | 508,776 | 594,550 | 508,776 |
| hash-map | retained | 100,000 | edit_miss_single | 1 / calls | 1 | 347,795 | 262,021 | 347,795 | 262,021 |
| hash-map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 8,498,986 | 8,412,854 | 265,593.31 | 262,901.69 |
| hash-map | retained | 100,000 | find_hit | 1 / calls | 1 | 125,135,386 | 125,049,559 | 125,135,386 | 125,049,559 |
| hash-map | retained | 100,000 | find_miss | 1 / calls | 1 | 392,525,042 | 392,439,215 | 392,525,042 | 392,439,215 |
| hash-map | retained | 100,000 | fold_full | 100,000 / entries | 1 | 402,124,984 | 402,039,157 | 4,021.25 | 4,020.39 |
| hash-map | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 394,825,038 | 394,739,211 | 3,948.25 | 3,947.39 |
| hash-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 6,650,002 | 6,564,320 | 207,812.56 | 205,135 |
| hash-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 422,940 | 337,113 | 422,940 | 337,113 |
| hash-map | retained | 100,000 | get_key_value_hit | 1 / calls | 1 | 423,875 | 338,048 | 423,875 | 338,048 |
| hash-map | retained | 100,000 | get_key_value_miss | 1 / calls | 1 | 342,712 | 256,885 | 342,712 | 256,885 |
| hash-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 4,139,027 | 4,053,345 | 129,344.59 | 126,667.03 |
| hash-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 342,132 | 256,305 | 342,132 | 256,305 |
| hash-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 593,299 | 507,525 | 593,299 | 507,525 |
| hash-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,570,134 | 7,484,148 | 236,566.69 | 233,879.62 |
| hash-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 684,337 | 598,563 | 684,337 | 598,563 |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 836,335 | 750,103 | 836,335 | 750,103 |
| hash-map | retained | 100,000 | is_empty | 1 / calls | 1 | 96,972 | 11,529 | 96,972 | 11,529 |
| hash-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 395,424,211 | 395,338,384 | 3,954.24 | 3,953.38 |
| hash-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,733,739 | 2,647,792 | 85,429.34 | 82,743.50 |
| hash-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 355,924,531 | 355,838,704 | 3,559.25 | 3,558.39 |
| hash-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 355,425,059 | 355,339,232 | 3,554.25 | 3,553.39 |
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
| hash-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 395,224,214 | 395,138,387 | 3,952.24 | 3,951.38 |
| hash-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 355,424,729 | 355,338,902 | 3,554.25 | 3,553.39 |
| hash-map | retained | 100,000 | upsert_existing_single | 1 / calls | 1 | 594,186 | 508,412 | 594,186 | 508,412 |
| hash-map | retained | 100,000 | upsert_new_single | 1 / calls | 1 | 684,835 | 599,061 | 684,835 | 599,061 |
| hash-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 395,024,229 | 394,938,402 | 3,950.24 | 3,949.38 |
| hash-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 394,424,720 | 394,338,893 | 3,944.25 | 3,943.39 |
| hash-map | stable | 100 | all_false | 1 / calls | 1 | 196,115 | 109,952 | 196,115 | 109,952 |
| hash-map | stable | 100 | all_true | 1 / calls | 1 | 531,535 | 445,372 | 531,535 | 445,372 |
| hash-map | stable | 100 | any_false | 1 / calls | 1 | 531,587 | 445,424 | 531,587 | 445,424 |
| hash-map | stable | 100 | any_true | 1 / calls | 1 | 210,973 | 124,810 | 210,973 | 124,810 |
| hash-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 3,389,374 | 3,303,264 | 33,893.74 | 33,032.64 |
| hash-map | stable | 100 | clear_step32 | 32 / entries | 1 | 1,351,458 | 1,265,348 | 42,233.06 | 39,542.12 |
| hash-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 185,035 | 98,986 | 185,035 | 98,986 |
| hash-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 184,051 | 98,002 | 184,051 | 98,002 |
| hash-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 482,662 | 396,499 | 4,826.62 | 3,964.99 |
| hash-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 532,160 | 445,997 | 5,321.60 | 4,459.97 |
| hash-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 353,089 | 266,979 | 353,089 | 266,979 |
| hash-map | stable | 100 | edit_miss_single | 1 / calls | 1 | 185,963 | 99,853 | 185,963 | 99,853 |
| hash-map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 837,662 | 751,697 | 26,176.94 | 23,490.53 |
| hash-map | stable | 100 | find_hit | 1 / calls | 1 | 212,179 | 126,016 | 212,179 | 126,016 |
| hash-map | stable | 100 | find_miss | 1 / calls | 1 | 530,912 | 444,749 | 530,912 | 444,749 |
| hash-map | stable | 100 | fold_full | 100 / entries | 1 | 540,454 | 454,291 | 5,404.54 | 4,542.91 |
| hash-map | stable | 100 | for_each_full | 100 / entries | 1 | 533,208 | 447,045 | 5,332.08 | 4,470.45 |
| hash-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 337,538 | 251,406 | 10,548.06 | 7,856.44 |
| hash-map | stable | 100 | get_hit_single | 1 / calls | 1 | 185,399 | 99,236 | 185,399 | 99,236 |
| hash-map | stable | 100 | get_key_value_hit | 1 / calls | 1 | 186,220 | 100,171 | 186,220 | 100,171 |
| hash-map | stable | 100 | get_key_value_miss | 1 / calls | 1 | 184,676 | 98,627 | 184,676 | 98,627 |
| hash-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 293,352 | 207,220 | 9,167.25 | 6,475.62 |
| hash-map | stable | 100 | get_miss_single | 1 / calls | 1 | 184,321 | 98,158 | 184,321 | 98,158 |
| hash-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 351,734 | 265,624 | 351,734 | 265,624 |
| hash-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 918,886 | 832,807 | 28,715.19 | 26,025.22 |
| hash-map | stable | 100 | insert_new_single | 1 / calls | 1 | 361,162 | 275,052 | 361,162 | 275,052 |
| hash-map | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 362,074 | 275,964 | 362,074 | 275,964 |
| hash-map | stable | 100 | is_empty | 1 / calls | 1 | 177,795 | 92,130 | 177,795 | 92,130 |
| hash-map | stable | 100 | iter_full | 100 / entries | 1 | 532,981 | 446,818 | 5,329.81 | 4,468.18 |
| hash-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 324,516 | 238,244 | 10,141.12 | 7,445.12 |
| hash-map | stable | 100 | keys_full | 100 / entries | 1 | 483,401 | 397,238 | 4,834.01 | 3,972.38 |
| hash-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 482,484 | 396,321 | 4,824.84 | 3,963.21 |
| hash-map | stable | 100 | len | 1 / calls | 1 | 177,802 | 92,137 | 177,802 | 92,137 |
| hash-map | stable | 100 | new_empty | 1 / calls | 1 | 401,466 | 313,969 | 401,466 | 313,969 |
| hash-map | stable | 100 | populate | 100 / entry | 1 | 2,139,462 | 2,052,941 | 21,394.62 | 20,529.41 |
| hash-map | stable | 100 | put_existing_single | 1 / calls | 1 | 351,020 | 264,910 | 351,020 | 264,910 |
| hash-map | stable | 100 | put_new_single | 1 / calls | 1 | 360,448 | 274,338 | 360,448 | 274,338 |
| hash-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 354,430 | 268,320 | 354,430 | 268,320 |
| hash-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 185,826 | 99,716 | 185,826 | 99,716 |
| hash-map | stable | 100 | replace_hit_single | 1 / calls | 1 | 353,099 | 266,989 | 353,099 | 266,989 |
| hash-map | stable | 100 | replace_miss_single | 1 / calls | 1 | 185,997 | 99,887 | 185,997 | 99,887 |
| hash-map | stable | 100 | storage | 1 / calls | 1 | 176,418 | 90,753 | 176,418 | 90,753 |
| hash-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 352,205 | 266,095 | 352,205 | 266,095 |
| hash-map | stable | 100 | swap_new_single | 1 / calls | 1 | 361,153 | 275,043 | 361,153 | 275,043 |
| hash-map | stable | 100 | take_hit_single | 1 / calls | 1 | 354,871 | 268,761 | 354,871 | 268,761 |
| hash-map | stable | 100 | take_miss_single | 1 / calls | 1 | 185,782 | 99,672 | 185,782 | 99,672 |
| hash-map | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 837,376 | 751,411 | 26,168 | 23,481.59 |
| hash-map | stable | 100 | try_next_full | 100 / entries | 1 | 532,784 | 446,621 | 5,327.84 | 4,466.21 |
| hash-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 482,154 | 395,991 | 4,821.54 | 3,959.91 |
| hash-map | stable | 100 | upsert_existing_single | 1 / calls | 1 | 352,725 | 266,615 | 352,725 | 266,615 |
| hash-map | stable | 100 | upsert_new_single | 1 / calls | 1 | 361,658 | 275,548 | 361,658 | 275,548 |
| hash-map | stable | 100 | values_full | 100 / entries | 1 | 532,599 | 446,436 | 5,325.99 | 4,464.36 |
| hash-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 531,545 | 445,382 | 5,315.45 | 4,453.82 |
| hash-map | stable | 10,000 | all_false | 1 / calls | 1 | 452,768 | 366,719 | 452,768 | 366,719 |
| hash-map | stable | 10,000 | all_true | 1 / calls | 1 | 44,213,042 | 44,126,993 | 44,213,042 | 44,126,993 |
| hash-map | stable | 10,000 | any_false | 1 / calls | 1 | 44,222,994 | 44,136,945 | 44,222,994 | 44,136,945 |
| hash-map | stable | 10,000 | any_true | 1 / calls | 1 | 28,519,474 | 28,433,425 | 28,519,474 | 28,433,425 |
| hash-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 536,341,273 | 535,481,344 | 53,634.13 | 53,548.13 |
| hash-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 5,137,828 | 5,051,832 | 160,557.12 | 157,869.75 |
| hash-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 187,075 | 100,881 | 187,075 | 100,881 |
| hash-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 186,301 | 100,107 | 186,301 | 100,107 |
| hash-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 39,514,305 | 39,428,142 | 3,951.43 | 3,942.81 |
| hash-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 44,464,303 | 44,378,140 | 4,446.43 | 4,437.81 |
| hash-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 436,228 | 350,232 | 436,228 | 350,232 |
| hash-map | stable | 10,000 | edit_miss_single | 1 / calls | 1 | 190,444 | 104,448 | 190,444 | 104,448 |
| hash-map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 4,500,111 | 4,413,633 | 140,628.47 | 137,926.03 |
| hash-map | stable | 10,000 | find_hit | 1 / calls | 1 | 28,514,505 | 28,428,456 | 28,514,505 | 28,428,456 |
| hash-map | stable | 10,000 | find_miss | 1 / calls | 1 | 44,212,533 | 44,126,370 | 44,212,533 | 44,126,370 |
| hash-map | stable | 10,000 | fold_full | 10,000 / entries | 1 | 45,172,475 | 45,086,312 | 4,517.25 | 4,508.63 |
| hash-map | stable | 10,000 | for_each_full | 10,000 / entries | 1 | 44,442,529 | 44,356,366 | 4,444.25 | 4,435.64 |
| hash-map | stable | 10,000 | get_hit_batch32 | 32 / keys | 1 | 798,028 | 712,000 | 24,938.38 | 22,250 |
| hash-map | stable | 10,000 | get_hit_single | 1 / calls | 1 | 186,938 | 100,889 | 186,938 | 100,889 |
| hash-map | stable | 10,000 | get_key_value_hit | 1 / calls | 1 | 188,149 | 101,955 | 188,149 | 101,955 |
| hash-map | stable | 10,000 | get_key_value_miss | 1 / calls | 1 | 186,926 | 100,732 | 186,926 | 100,732 |
| hash-map | stable | 10,000 | get_miss_batch32 | 32 / keys | 1 | 668,670 | 582,642 | 20,895.94 | 18,207.56 |
| hash-map | stable | 10,000 | get_miss_single | 1 / calls | 1 | 186,070 | 100,021 | 186,070 | 100,021 |
| hash-map | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 434,873 | 348,877 | 434,873 | 348,877 |
| hash-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,343,031 | 4,256,667 | 135,719.72 | 133,020.84 |
| hash-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 605,193 | 519,197 | 605,193 | 519,197 |
| hash-map | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 605,705 | 519,709 | 605,705 | 519,709 |
| hash-map | stable | 10,000 | is_empty | 1 / calls | 1 | 177,915 | 92,250 | 177,915 | 92,250 |
| hash-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 44,501,702 | 44,415,539 | 4,450.17 | 4,441.55 |
| hash-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,878,013 | 1,791,709 | 58,687.91 | 55,990.91 |
| hash-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 39,512,022 | 39,425,859 | 3,951.20 | 3,942.59 |
| hash-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 39,464,627 | 39,378,464 | 3,946.46 | 3,937.85 |
| hash-map | stable | 10,000 | len | 1 / calls | 1 | 177,922 | 92,257 | 177,922 | 92,257 |
| hash-map | stable | 10,000 | new_empty | 1 / calls | 1 | 401,466 | 313,969 | 401,466 | 313,969 |
| hash-map | stable | 10,000 | populate | 10,000 / entry | 20 | 307,011,653 | 305,279,800 | 30,701.17 | 30,527.98 |
| hash-map | stable | 10,000 | put_existing_single | 1 / calls | 1 | 434,384 | 348,274 | 434,384 | 348,274 |
| hash-map | stable | 10,000 | put_new_single | 1 / calls | 1 | 604,704 | 518,594 | 604,704 | 518,594 |
| hash-map | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 696,973 | 610,977 | 696,973 | 610,977 |
| hash-map | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 190,307 | 104,311 | 190,307 | 104,311 |
| hash-map | stable | 10,000 | replace_hit_single | 1 / calls | 1 | 436,238 | 350,242 | 436,238 | 350,242 |
| hash-map | stable | 10,000 | replace_miss_single | 1 / calls | 1 | 190,478 | 104,482 | 190,478 | 104,482 |
| hash-map | stable | 10,000 | storage | 1 / calls | 1 | 176,418 | 90,753 | 176,418 | 90,753 |
| hash-map | stable | 10,000 | swap_existing_single | 1 / calls | 1 | 435,344 | 349,348 | 435,344 | 349,348 |
| hash-map | stable | 10,000 | swap_new_single | 1 / calls | 1 | 605,184 | 519,188 | 605,184 | 519,188 |
| hash-map | stable | 10,000 | take_hit_single | 1 / calls | 1 | 697,446 | 611,450 | 697,446 | 611,450 |
| hash-map | stable | 10,000 | take_miss_single | 1 / calls | 1 | 190,263 | 104,267 | 190,263 | 104,267 |
| hash-map | stable | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 4,488,727 | 4,402,394 | 140,272.72 | 137,574.81 |
| hash-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 44,481,705 | 44,395,542 | 4,448.17 | 4,439.55 |
| hash-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 39,464,297 | 39,378,134 | 3,946.43 | 3,937.81 |
| hash-map | stable | 10,000 | upsert_existing_single | 1 / calls | 1 | 435,864 | 349,868 | 435,864 | 349,868 |
| hash-map | stable | 10,000 | upsert_new_single | 1 / calls | 1 | 605,689 | 519,693 | 605,689 | 519,693 |
| hash-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 44,461,720 | 44,375,557 | 4,446.17 | 4,437.56 |
| hash-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 44,404,288 | 44,318,125 | 4,440.43 | 4,431.81 |
| hash-map | stable | 100,000 | all_false | 1 / calls | 1 | 286,476 | 200,427 | 286,476 | 200,427 |
| hash-map | stable | 100,000 | all_true | 1 / calls | 1 | 486,319,678 | 486,233,629 | 486,319,678 | 486,233,629 |
| hash-map | stable | 100,000 | any_false | 1 / calls | 1 | 486,419,630 | 486,333,581 | 486,419,630 | 486,333,581 |
| hash-map | stable | 100,000 | any_true | 1 / calls | 1 | 148,745,392 | 148,659,343 | 148,745,392 | 148,659,343 |
| hash-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,718,060,121 | 11,709,632,544 | 117,180.60 | 117,096.33 |
| hash-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 7,302,437 | 7,216,441 | 228,201.16 | 225,513.78 |
| hash-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 188,062 | 101,868 | 188,062 | 101,868 |
| hash-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 187,204 | 101,010 | 187,204 | 101,010 |
| hash-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 439,351,495 | 439,265,332 | 4,393.51 | 4,392.65 |
| hash-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 488,851,493 | 488,765,330 | 4,888.51 | 4,887.65 |
| hash-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 439,495 | 353,499 | 439,495 | 353,499 |
| hash-map | stable | 100,000 | edit_miss_single | 1 / calls | 1 | 192,597 | 106,601 | 192,597 | 106,601 |
| hash-map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 6,092,612 | 6,006,134 | 190,394.12 | 187,691.69 |
| hash-map | stable | 100,000 | find_hit | 1 / calls | 1 | 148,721,452 | 148,635,403 | 148,721,452 | 148,635,403 |
| hash-map | stable | 100,000 | find_miss | 1 / calls | 1 | 486,319,169 | 486,233,006 | 486,319,169 | 486,233,006 |
| hash-map | stable | 100,000 | fold_full | 100,000 / entries | 1 | 495,919,111 | 495,832,948 | 4,959.19 | 4,958.33 |
| hash-map | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 488,619,165 | 488,533,002 | 4,886.19 | 4,885.33 |
| hash-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 909,234 | 823,206 | 28,413.56 | 25,725.19 |
| hash-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 187,925 | 101,876 | 187,925 | 101,876 |
| hash-map | stable | 100,000 | get_key_value_hit | 1 / calls | 1 | 189,136 | 102,942 | 189,136 | 102,942 |
| hash-map | stable | 100,000 | get_key_value_miss | 1 / calls | 1 | 187,829 | 101,635 | 187,829 | 101,635 |
| hash-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 694,681 | 608,653 | 21,708.78 | 19,020.41 |
| hash-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 186,973 | 100,924 | 186,973 | 100,924 |
| hash-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 438,140 | 352,144 | 438,140 | 352,144 |
| hash-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,742,403 | 6,656,039 | 210,700.09 | 208,001.22 |
| hash-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 768,058 | 682,062 | 768,058 | 682,062 |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,072,758 | 986,293 | 1,072,758 | 986,293 |
| hash-map | stable | 100,000 | is_empty | 1 / calls | 1 | 177,915 | 92,250 | 177,915 | 92,250 |
| hash-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 489,218,338 | 489,132,175 | 4,892.18 | 4,891.32 |
| hash-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,686,661 | 2,600,492 | 83,958.16 | 81,265.38 |
| hash-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 439,318,658 | 439,232,495 | 4,393.19 | 4,392.32 |
| hash-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 438,851,817 | 438,765,654 | 4,388.52 | 4,387.66 |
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
| hash-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 489,018,341 | 488,932,178 | 4,890.18 | 4,889.32 |
| hash-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 438,851,487 | 438,765,324 | 4,388.51 | 4,387.65 |
| hash-map | stable | 100,000 | upsert_existing_single | 1 / calls | 1 | 439,131 | 353,135 | 439,131 | 353,135 |
| hash-map | stable | 100,000 | upsert_new_single | 1 / calls | 1 | 768,556 | 682,560 | 768,556 | 682,560 |
| hash-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 488,818,356 | 488,732,193 | 4,888.18 | 4,887.32 |
| hash-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 488,251,478 | 488,165,315 | 4,882.51 | 4,881.65 |
| hash-set | retained | 100 | all_false | 1 / calls | 1 | 111,335 | 25,508 | 111,335 | 25,508 |
| hash-set | retained | 100 | all_true | 1 / calls | 1 | 323,248 | 237,421 | 323,248 | 237,421 |
| hash-set | retained | 100 | any_false | 1 / calls | 1 | 323,290 | 237,463 | 323,290 | 237,463 |
| hash-set | retained | 100 | any_true | 1 / calls | 1 | 120,880 | 35,053 | 120,880 | 35,053 |
| hash-set | retained | 100 | clear_all_bounded | 100 / entries | 1 | 2,925,202 | 2,839,428 | 29,252.02 | 28,394.28 |
| hash-set | retained | 100 | clear_step32 | 32 / entries | 1 | 1,092,274 | 1,006,500 | 34,133.56 | 31,453.12 |
| hash-set | retained | 100 | contains_hit_batch32 | 32 / keys | 1 | 197,279 | 111,483 | 6,164.97 | 3,483.84 |
| hash-set | retained | 100 | contains_hit_single | 1 / calls | 1 | 101,424 | 15,597 | 101,424 | 15,597 |
| hash-set | retained | 100 | contains_miss_batch32 | 32 / keys | 1 | 179,295 | 93,499 | 5,602.97 | 2,921.84 |
| hash-set | retained | 100 | contains_miss_single | 1 / calls | 1 | 100,694 | 14,867 | 100,694 | 14,867 |
| hash-set | retained | 100 | extend_mixed32 | 32 / entries | 1 | 555,523 | 469,894 | 17,360.09 | 14,684.19 |
| hash-set | retained | 100 | find_hit | 1 / calls | 1 | 120,885 | 35,058 | 120,885 | 35,058 |
| hash-set | retained | 100 | find_miss | 1 / calls | 1 | 323,298 | 237,471 | 323,298 | 237,471 |
| hash-set | retained | 100 | fold_full | 100 / entries | 1 | 322,559 | 236,732 | 3,225.59 | 2,367.32 |
| hash-set | retained | 100 | for_each_full | 100 / entries | 1 | 323,442 | 237,615 | 3,234.42 | 2,376.15 |
| hash-set | retained | 100 | get_hit_single | 1 / calls | 1 | 101,504 | 15,677 | 101,504 | 15,677 |
| hash-set | retained | 100 | get_miss_single | 1 / calls | 1 | 100,703 | 14,876 | 100,703 | 14,876 |
| hash-set | retained | 100 | insert_existing_single | 1 / calls | 1 | 103,205 | 17,431 | 103,205 | 17,431 |
| hash-set | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 732,938 | 647,195 | 22,904.31 | 20,224.84 |
| hash-set | retained | 100 | insert_new_single | 1 / calls | 1 | 198,097 | 112,323 | 198,097 | 112,323 |
| hash-set | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 198,956 | 113,182 | 198,956 | 113,182 |
| hash-set | retained | 100 | is_empty | 1 / calls | 1 | 96,854 | 11,411 | 96,854 | 11,411 |
| hash-set | retained | 100 | iter_full | 100 / entries | 1 | 323,367 | 237,540 | 3,233.67 | 2,375.40 |
| hash-set | retained | 100 | iter_prefix32 | 32 / entries | 1 | 183,573 | 97,767 | 5,736.66 | 3,055.22 |
| hash-set | retained | 100 | len | 1 / calls | 1 | 96,863 | 11,420 | 96,863 | 11,420 |
| hash-set | retained | 100 | new_empty | 1 / calls | 1 | 248,019 | 160,744 | 248,019 | 160,744 |
| hash-set | retained | 100 | populate | 100 / entry | 1 | 2,060,070 | 1,973,856 | 20,600.70 | 19,738.56 |
| hash-set | retained | 100 | remove_hit_single | 1 / calls | 1 | 191,068 | 105,294 | 191,068 | 105,294 |
| hash-set | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,269 | 16,495 | 102,269 | 16,495 |
| hash-set | retained | 100 | storage | 1 / calls | 1 | 95,495 | 10,052 | 95,495 | 10,052 |
| hash-set | retained | 100 | take_hit_single | 1 / calls | 1 | 194,063 | 108,289 | 194,063 | 108,289 |
| hash-set | retained | 100 | take_miss_single | 1 / calls | 1 | 98,646 | 12,872 | 98,646 | 12,872 |
| hash-set | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 555,453 | 469,824 | 17,357.91 | 14,682 |
| hash-set | retained | 100 | try_next_full | 100 / entries | 1 | 322,377 | 236,550 | 3,223.77 | 2,365.50 |
| hash-set | retained | 10,000 | all_false | 1 / calls | 1 | 525,227 | 439,400 | 525,227 | 439,400 |
| hash-set | retained | 10,000 | all_true | 1 / calls | 1 | 29,740,498 | 29,654,671 | 29,740,498 | 29,654,671 |
| hash-set | retained | 10,000 | any_false | 1 / calls | 1 | 29,750,440 | 29,664,613 | 29,750,440 | 29,664,613 |
| hash-set | retained | 10,000 | any_true | 1 / calls | 1 | 19,540,956 | 19,455,129 | 19,540,956 | 19,455,129 |
| hash-set | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 483,806,284 | 482,948,555 | 48,380.63 | 48,294.86 |
| hash-set | retained | 10,000 | clear_step32 | 32 / entries | 1 | 4,526,993 | 4,441,219 | 141,468.53 | 138,788.09 |
| hash-set | retained | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 2,626,600 | 2,540,918 | 82,081.25 | 79,403.69 |
| hash-set | retained | 10,000 | contains_hit_single | 1 / calls | 1 | 342,212 | 256,385 | 342,212 | 256,385 |
| hash-set | retained | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 1,884,908 | 1,799,226 | 58,903.38 | 56,225.81 |
| hash-set | retained | 10,000 | contains_miss_single | 1 / calls | 1 | 261,692 | 175,865 | 261,692 | 175,865 |
| hash-set | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,710,951 | 3,624,819 | 115,967.22 | 113,275.59 |
| hash-set | retained | 10,000 | find_hit | 1 / calls | 1 | 19,540,961 | 19,455,134 | 19,540,961 | 19,455,134 |
| hash-set | retained | 10,000 | find_miss | 1 / calls | 1 | 29,750,448 | 29,664,621 | 29,750,448 | 29,664,621 |
| hash-set | retained | 10,000 | fold_full | 10,000 / entries | 1 | 29,739,689 | 29,653,862 | 2,973.97 | 2,965.39 |
| hash-set | retained | 10,000 | for_each_full | 10,000 / entries | 1 | 29,819,772 | 29,733,945 | 2,981.98 | 2,973.39 |
| hash-set | retained | 10,000 | get_hit_single | 1 / calls | 1 | 342,292 | 256,465 | 342,292 | 256,465 |
| hash-set | retained | 10,000 | get_miss_single | 1 / calls | 1 | 261,701 | 175,874 | 261,701 | 175,874 |
| hash-set | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 346,210 | 260,436 | 346,210 | 260,436 |
| hash-set | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,606,440 | 4,520,454 | 143,951.25 | 141,264.19 |
| hash-set | retained | 10,000 | insert_new_single | 1 / calls | 1 | 601,602 | 515,828 | 601,602 | 515,828 |
| hash-set | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 601,891 | 516,117 | 601,891 | 516,117 |
| hash-set | retained | 10,000 | is_empty | 1 / calls | 1 | 96,974 | 11,531 | 96,974 | 11,531 |
| hash-set | retained | 10,000 | iter_full | 10,000 / entries | 1 | 29,888,997 | 29,803,170 | 2,988.90 | 2,980.32 |
| hash-set | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,646,496 | 1,560,669 | 51,453 | 48,770.91 |
| hash-set | retained | 10,000 | len | 1 / calls | 1 | 96,983 | 11,540 | 96,983 | 11,540 |
| hash-set | retained | 10,000 | new_empty | 1 / calls | 1 | 733,521 | 646,246 | 733,521 | 646,246 |
| hash-set | retained | 10,000 | populate | 10,000 / entry | 20 | 290,708,648 | 288,985,732 | 29,070.86 | 28,898.57 |
| hash-set | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 691,729 | 605,955 | 691,729 | 605,955 |
| hash-set | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 265,999 | 180,225 | 265,999 | 180,225 |
| hash-set | retained | 10,000 | storage | 1 / calls | 1 | 95,495 | 10,052 | 95,495 | 10,052 |
| hash-set | retained | 10,000 | take_hit_single | 1 / calls | 1 | 695,518 | 609,744 | 695,518 | 609,744 |
| hash-set | retained | 10,000 | take_miss_single | 1 / calls | 1 | 259,650 | 173,876 | 259,650 | 173,876 |
| hash-set | retained | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,709,571 | 3,623,471 | 115,924.09 | 113,233.47 |
| hash-set | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 29,789,007 | 29,703,180 | 2,978.90 | 2,970.32 |
| hash-set | retained | 100,000 | all_false | 1 / calls | 1 | 441,545 | 355,718 | 441,545 | 355,718 |
| hash-set | retained | 100,000 | all_true | 1 / calls | 1 | 331,227,339 | 331,141,512 | 331,227,339 | 331,141,512 |
| hash-set | retained | 100,000 | any_false | 1 / calls | 1 | 331,327,281 | 331,241,454 | 331,327,281 | 331,241,454 |
| hash-set | retained | 100,000 | any_true | 1 / calls | 1 | 109,742,234 | 109,656,407 | 109,742,234 | 109,656,407 |
| hash-set | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,058,203,609 | 11,049,797,768 | 110,582.04 | 110,497.98 |
| hash-set | retained | 100,000 | clear_step32 | 32 / entries | 1 | 6,811,494 | 6,725,720 | 212,859.19 | 210,178.75 |
| hash-set | retained | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 6,642,190 | 6,556,508 | 207,568.44 | 204,890.88 |
| hash-set | retained | 100,000 | contains_hit_single | 1 / calls | 1 | 422,711 | 336,884 | 422,711 | 336,884 |
| hash-set | retained | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 4,137,743 | 4,052,061 | 129,304.47 | 126,626.91 |
| hash-set | retained | 100,000 | contains_miss_single | 1 / calls | 1 | 342,107 | 256,280 | 342,107 | 256,280 |
| hash-set | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 7,291,576 | 7,205,444 | 227,861.75 | 225,170.12 |
| hash-set | retained | 100,000 | find_hit | 1 / calls | 1 | 109,742,239 | 109,656,412 | 109,742,239 | 109,656,412 |
| hash-set | retained | 100,000 | find_miss | 1 / calls | 1 | 331,327,289 | 331,241,462 | 331,327,289 | 331,241,462 |
| hash-set | retained | 100,000 | fold_full | 100,000 / entries | 1 | 331,226,530 | 331,140,703 | 3,312.27 | 3,311.41 |
| hash-set | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 332,026,613 | 331,940,786 | 3,320.27 | 3,319.41 |
| hash-set | retained | 100,000 | get_hit_single | 1 / calls | 1 | 422,791 | 336,964 | 422,791 | 336,964 |
| hash-set | retained | 100,000 | get_miss_single | 1 / calls | 1 | 342,116 | 256,289 | 342,116 | 256,289 |
| hash-set | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 428,376 | 342,602 | 428,376 | 342,602 |
| hash-set | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,549,954 | 7,463,968 | 235,936.06 | 233,249 |
| hash-set | retained | 100,000 | insert_new_single | 1 / calls | 1 | 683,756 | 597,982 | 683,756 | 597,982 |
| hash-set | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 835,745 | 749,513 | 835,745 | 749,513 |
| hash-set | retained | 100,000 | is_empty | 1 / calls | 1 | 96,974 | 11,531 | 96,974 | 11,531 |
| hash-set | retained | 100,000 | iter_full | 100,000 / entries | 1 | 332,725,838 | 332,640,011 | 3,327.26 | 3,326.40 |
| hash-set | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,694,865 | 2,609,038 | 84,214.53 | 81,532.44 |
| hash-set | retained | 100,000 | len | 1 / calls | 1 | 96,983 | 11,540 | 96,983 | 11,540 |
| hash-set | retained | 100,000 | new_empty | 1 / calls | 1 | 567,884 | 480,609 | 567,884 | 480,609 |
| hash-set | retained | 100,000 | populate | 100,000 / entry | 196 | 6,310,397,448 | 6,293,512,861 | 63,103.97 | 62,935.13 |
| hash-set | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 676,904 | 591,130 | 676,904 | 591,130 |
| hash-set | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 347,664 | 261,890 | 347,664 | 261,890 |
| hash-set | retained | 100,000 | storage | 1 / calls | 1 | 95,495 | 10,052 | 95,495 | 10,052 |
| hash-set | retained | 100,000 | take_hit_single | 1 / calls | 1 | 681,195 | 595,421 | 681,195 | 595,421 |
| hash-set | retained | 100,000 | take_miss_single | 1 / calls | 1 | 340,068 | 254,294 | 340,068 | 254,294 |
| hash-set | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 7,292,691 | 7,206,591 | 227,896.59 | 225,205.97 |
| hash-set | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 331,725,848 | 331,640,021 | 3,317.26 | 3,316.40 |
| hash-set | stable | 100 | all_false | 1 / calls | 1 | 195,425 | 109,262 | 195,425 | 109,262 |
| hash-set | stable | 100 | all_true | 1 / calls | 1 | 459,795 | 373,632 | 459,795 | 373,632 |
| hash-set | stable | 100 | any_false | 1 / calls | 1 | 459,837 | 373,674 | 459,837 | 373,674 |
| hash-set | stable | 100 | any_true | 1 / calls | 1 | 207,404 | 121,241 | 207,404 | 121,241 |
| hash-set | stable | 100 | clear_all_bounded | 100 / entries | 1 | 3,355,447 | 3,269,337 | 33,554.47 | 32,693.37 |
| hash-set | stable | 100 | clear_step32 | 32 / entries | 1 | 1,340,637 | 1,254,527 | 41,894.91 | 39,203.97 |
| hash-set | stable | 100 | contains_hit_batch32 | 32 / keys | 1 | 329,718 | 243,586 | 10,303.69 | 7,612.06 |
| hash-set | stable | 100 | contains_hit_single | 1 / calls | 1 | 185,162 | 98,999 | 185,162 | 98,999 |
| hash-set | stable | 100 | contains_miss_batch32 | 32 / keys | 1 | 292,068 | 205,936 | 9,127.12 | 6,435.50 |
| hash-set | stable | 100 | contains_miss_single | 1 / calls | 1 | 184,296 | 98,133 | 184,296 | 98,133 |
| hash-set | stable | 100 | extend_mixed32 | 32 / entries | 1 | 750,382 | 664,417 | 23,449.44 | 20,763.03 |
| hash-set | stable | 100 | find_hit | 1 / calls | 1 | 207,409 | 121,246 | 207,409 | 121,246 |
| hash-set | stable | 100 | find_miss | 1 / calls | 1 | 459,845 | 373,682 | 459,845 | 373,682 |
| hash-set | stable | 100 | fold_full | 100 / entries | 1 | 459,106 | 372,943 | 4,591.06 | 3,729.43 |
| hash-set | stable | 100 | for_each_full | 100 / entries | 1 | 459,989 | 373,826 | 4,599.89 | 3,738.26 |
| hash-set | stable | 100 | get_hit_single | 1 / calls | 1 | 185,242 | 99,079 | 185,242 | 99,079 |
| hash-set | stable | 100 | get_miss_single | 1 / calls | 1 | 184,305 | 98,142 | 184,305 | 98,142 |
| hash-set | stable | 100 | insert_existing_single | 1 / calls | 1 | 186,915 | 100,805 | 186,915 | 100,805 |
| hash-set | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 899,647 | 813,568 | 28,113.97 | 25,424 |
| hash-set | stable | 100 | insert_new_single | 1 / calls | 1 | 360,590 | 274,480 | 360,590 | 274,480 |
| hash-set | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 361,500 | 275,390 | 361,500 | 275,390 |
| hash-set | stable | 100 | is_empty | 1 / calls | 1 | 177,797 | 92,132 | 177,797 | 92,132 |
| hash-set | stable | 100 | iter_full | 100 / entries | 1 | 459,914 | 373,751 | 4,599.14 | 3,737.51 |
| hash-set | stable | 100 | iter_prefix32 | 32 / entries | 1 | 283,061 | 196,779 | 8,845.66 | 6,149.34 |
| hash-set | stable | 100 | len | 1 / calls | 1 | 177,806 | 92,141 | 177,806 | 92,141 |
| hash-set | stable | 100 | new_empty | 1 / calls | 1 | 401,490 | 313,993 | 401,490 | 313,993 |
| hash-set | stable | 100 | populate | 100 / entry | 1 | 2,099,180 | 2,012,742 | 20,991.80 | 20,127.42 |
| hash-set | stable | 100 | remove_hit_single | 1 / calls | 1 | 354,199 | 268,089 | 354,199 | 268,089 |
| hash-set | stable | 100 | remove_miss_single | 1 / calls | 1 | 185,843 | 99,733 | 185,843 | 99,733 |
| hash-set | stable | 100 | storage | 1 / calls | 1 | 176,438 | 90,773 | 176,438 | 90,773 |
| hash-set | stable | 100 | take_hit_single | 1 / calls | 1 | 358,738 | 272,628 | 358,738 | 272,628 |
| hash-set | stable | 100 | take_miss_single | 1 / calls | 1 | 182,220 | 96,110 | 182,220 | 96,110 |
| hash-set | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 750,272 | 664,307 | 23,446 | 20,759.59 |
| hash-set | stable | 100 | try_next_full | 100 / entries | 1 | 458,924 | 372,761 | 4,589.24 | 3,727.61 |
| hash-set | stable | 10,000 | all_false | 1 / calls | 1 | 450,698 | 364,649 | 450,698 | 364,649 |
| hash-set | stable | 10,000 | all_true | 1 / calls | 1 | 37,043,040 | 36,956,991 | 37,043,040 | 36,956,991 |
| hash-set | stable | 10,000 | any_false | 1 / calls | 1 | 37,052,982 | 36,966,933 | 37,052,982 | 36,966,933 |
| hash-set | stable | 10,000 | any_true | 1 / calls | 1 | 24,088,474 | 24,002,425 | 24,088,474 | 24,002,425 |
| hash-set | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 532,999,005 | 532,139,076 | 53,299.90 | 53,213.91 |
| hash-set | stable | 10,000 | clear_step32 | 32 / entries | 1 | 5,127,241 | 5,041,245 | 160,226.28 | 157,538.91 |
| hash-set | stable | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 790,208 | 704,180 | 24,694 | 22,005.62 |
| hash-set | stable | 10,000 | contains_hit_single | 1 / calls | 1 | 186,701 | 100,652 | 186,701 | 100,652 |
| hash-set | stable | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 667,386 | 581,358 | 20,855.81 | 18,167.44 |
| hash-set | stable | 10,000 | contains_miss_single | 1 / calls | 1 | 186,045 | 99,996 | 186,045 | 99,996 |
| hash-set | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,213,014 | 3,126,536 | 100,406.69 | 97,704.25 |
| hash-set | stable | 10,000 | find_hit | 1 / calls | 1 | 24,088,479 | 24,002,430 | 24,088,479 | 24,002,430 |
| hash-set | stable | 10,000 | find_miss | 1 / calls | 1 | 37,052,990 | 36,966,941 | 37,052,990 | 36,966,941 |
| hash-set | stable | 10,000 | fold_full | 10,000 / entries | 1 | 37,042,465 | 36,956,302 | 3,704.25 | 3,695.63 |
| hash-set | stable | 10,000 | for_each_full | 10,000 / entries | 1 | 37,122,548 | 37,036,385 | 3,712.25 | 3,703.64 |
| hash-set | stable | 10,000 | get_hit_single | 1 / calls | 1 | 186,781 | 100,732 | 186,781 | 100,732 |
| hash-set | stable | 10,000 | get_miss_single | 1 / calls | 1 | 186,054 | 100,005 | 186,054 | 100,005 |
| hash-set | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 190,671 | 104,675 | 190,671 | 104,675 |
| hash-set | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,323,473 | 4,237,109 | 135,108.53 | 132,409.66 |
| hash-set | stable | 10,000 | insert_new_single | 1 / calls | 1 | 604,621 | 518,625 | 604,621 | 518,625 |
| hash-set | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 605,135 | 519,139 | 605,135 | 519,139 |
| hash-set | stable | 10,000 | is_empty | 1 / calls | 1 | 177,917 | 92,252 | 177,917 | 92,252 |
| hash-set | stable | 10,000 | iter_full | 10,000 / entries | 1 | 37,191,773 | 37,105,610 | 3,719.18 | 3,710.56 |
| hash-set | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,834,763 | 1,748,745 | 57,336.34 | 54,648.28 |
| hash-set | stable | 10,000 | len | 1 / calls | 1 | 177,926 | 92,261 | 177,926 | 92,261 |
| hash-set | stable | 10,000 | new_empty | 1 / calls | 1 | 401,490 | 313,993 | 401,490 | 313,993 |
| hash-set | stable | 10,000 | populate | 10,000 / entry | 20 | 301,193,236 | 299,463,219 | 30,119.32 | 29,946.32 |
| hash-set | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 696,768 | 610,772 | 696,768 | 610,772 |
| hash-set | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 190,324 | 104,328 | 190,324 | 104,328 |
| hash-set | stable | 10,000 | storage | 1 / calls | 1 | 176,438 | 90,773 | 176,438 | 90,773 |
| hash-set | stable | 10,000 | take_hit_single | 1 / calls | 1 | 703,077 | 617,081 | 703,077 | 617,081 |
| hash-set | stable | 10,000 | take_miss_single | 1 / calls | 1 | 183,975 | 97,979 | 183,975 | 97,979 |
| hash-set | stable | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,204,626 | 3,118,293 | 100,144.56 | 97,446.66 |
| hash-set | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 37,091,783 | 37,005,620 | 3,709.18 | 3,700.56 |
| hash-set | stable | 100,000 | all_false | 1 / calls | 1 | 285,864 | 199,815 | 285,864 | 199,815 |
| hash-set | stable | 100,000 | all_true | 1 / calls | 1 | 414,621,232 | 414,535,183 | 414,621,232 | 414,535,183 |
| hash-set | stable | 100,000 | any_false | 1 / calls | 1 | 414,721,174 | 414,635,125 | 414,721,174 | 414,635,125 |
| hash-set | stable | 100,000 | any_true | 1 / calls | 1 | 130,712,587 | 130,626,538 | 130,712,587 | 130,626,538 |
| hash-set | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,684,955,099 | 11,676,527,522 | 116,849.55 | 116,765.28 |
| hash-set | stable | 100,000 | clear_step32 | 32 / entries | 1 | 7,291,876 | 7,205,880 | 227,871.12 | 225,183.75 |
| hash-set | stable | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 901,414 | 815,386 | 28,169.19 | 25,480.81 |
| hash-set | stable | 100,000 | contains_hit_single | 1 / calls | 1 | 187,688 | 101,639 | 187,688 | 101,639 |
| hash-set | stable | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 693,397 | 607,369 | 21,668.66 | 18,980.28 |
| hash-set | stable | 100,000 | contains_miss_single | 1 / calls | 1 | 186,948 | 100,899 | 186,948 | 100,899 |
| hash-set | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 3,846,701 | 3,760,223 | 120,209.41 | 117,506.97 |
| hash-set | stable | 100,000 | find_hit | 1 / calls | 1 | 130,712,592 | 130,626,543 | 130,712,592 | 130,626,543 |
| hash-set | stable | 100,000 | find_miss | 1 / calls | 1 | 414,721,182 | 414,635,133 | 414,721,182 | 414,635,133 |
| hash-set | stable | 100,000 | fold_full | 100,000 / entries | 1 | 414,620,657 | 414,534,494 | 4,146.21 | 4,145.34 |
| hash-set | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 415,420,740 | 415,334,577 | 4,154.21 | 4,153.35 |
| hash-set | stable | 100,000 | get_hit_single | 1 / calls | 1 | 187,768 | 101,719 | 187,768 | 101,719 |
| hash-set | stable | 100,000 | get_miss_single | 1 / calls | 1 | 186,957 | 100,908 | 186,957 | 100,908 |
| hash-set | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 193,325 | 107,329 | 193,325 | 107,329 |
| hash-set | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,722,234 | 6,635,870 | 210,069.81 | 207,370.94 |
| hash-set | stable | 100,000 | insert_new_single | 1 / calls | 1 | 767,488 | 681,492 | 767,488 | 681,492 |
| hash-set | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,072,179 | 985,714 | 1,072,179 | 985,714 |
| hash-set | stable | 100,000 | is_empty | 1 / calls | 1 | 177,917 | 92,252 | 177,917 | 92,252 |
| hash-set | stable | 100,000 | iter_full | 100,000 / entries | 1 | 416,119,965 | 416,033,802 | 4,161.20 | 4,160.34 |
| hash-set | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,643,558 | 2,557,540 | 82,611.19 | 79,923.12 |
| hash-set | stable | 100,000 | len | 1 / calls | 1 | 177,926 | 92,261 | 177,926 | 92,261 |
| hash-set | stable | 100,000 | new_empty | 1 / calls | 1 | 401,490 | 313,993 | 401,490 | 313,993 |
| hash-set | stable | 100,000 | populate | 100,000 / entry | 196 | 6,442,999,810 | 6,426,045,326 | 64,430.00 | 64,260.45 |
| hash-set | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 680,950 | 594,954 | 680,950 | 594,954 |
| hash-set | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 192,477 | 106,481 | 192,477 | 106,481 |
| hash-set | stable | 100,000 | storage | 1 / calls | 1 | 176,438 | 90,773 | 176,438 | 90,773 |
| hash-set | stable | 100,000 | take_hit_single | 1 / calls | 1 | 848,249 | 762,253 | 848,249 | 762,253 |
| hash-set | stable | 100,000 | take_miss_single | 1 / calls | 1 | 184,881 | 98,885 | 184,881 | 98,885 |
| hash-set | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 3,842,830 | 3,756,497 | 120,088.44 | 117,390.53 |
| hash-set | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 415,119,975 | 415,033,812 | 4,151.20 | 4,150.34 |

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
| hash-map | retained | 10,000 | all_false | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | all_true | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | any_false | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | any_true | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | clear_all_bounded | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 27,904 (-2,298,368) |
| hash-map | retained | 10,000 | clear_step32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | contains_key_hit | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | contains_key_miss | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | cursor_keys_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | cursor_values_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | edit_hit_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | edit_miss_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | extend_mixed32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | find_hit | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | find_miss | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | fold_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | for_each_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | get_hit_batch32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | get_hit_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | get_key_value_hit | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | get_key_value_miss | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | get_miss_batch32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | get_miss_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | insert_existing_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | insert_new_batch32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,330,368 (4,096) |
| hash-map | retained | 10,000 | insert_new_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | insert_partition_boundary_probe | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | is_empty | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | iter_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | iter_prefix32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | keys_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | keys_try_next_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | len | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | new_empty | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,784 (512) |
| hash-map | retained | 10,000 | populate | 18,153,472 → 20,250,624 (2,097,152) | 65,536 → 65,536 (0) | 19,200 → 2,326,272 (2,307,072) |
| hash-map | retained | 10,000 | put_existing_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | put_new_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | remove_hit_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | remove_miss_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | replace_hit_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | replace_miss_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | storage | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | swap_existing_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | swap_new_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | take_hit_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | take_miss_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | try_extend_mixed32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | try_next_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | try_next_key_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | upsert_existing_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | upsert_new_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | values_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | retained | 10,000 | values_try_next_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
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
| hash-map | stable | 10,000 | all_false | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | all_true | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | any_false | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | any_true | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 27,904 (-2,298,368) |
| hash-map | stable | 10,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | find_hit | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | find_miss | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | fold_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,330,368 (4,096) |
| hash-map | stable | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | keys_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | new_empty | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,784 (512) |
| hash-map | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 3,473,408 (2,097,152) | 19,200 → 2,326,272 (2,307,072) |
| hash-map | stable | 10,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | storage | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | values_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-map | stable | 10,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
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
| hash-set | retained | 10,000 | all_false | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | all_true | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | any_false | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | any_true | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | clear_all_bounded | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 27,904 (-2,298,368) |
| hash-set | retained | 10,000 | clear_step32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | contains_hit_batch32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | contains_hit_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | contains_miss_batch32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | contains_miss_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | extend_mixed32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | find_hit | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | find_miss | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | fold_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | for_each_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | get_hit_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | get_miss_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | insert_existing_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | insert_new_batch32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,330,368 (4,096) |
| hash-set | retained | 10,000 | insert_new_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | insert_partition_boundary_probe | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | is_empty | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | iter_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | iter_prefix32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | len | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | new_empty | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,784 (512) |
| hash-set | retained | 10,000 | populate | 18,153,472 → 20,250,624 (2,097,152) | 65,536 → 65,536 (0) | 19,200 → 2,326,272 (2,307,072) |
| hash-set | retained | 10,000 | remove_hit_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | remove_miss_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | storage | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | take_hit_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | take_miss_single | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | try_extend_mixed32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | retained | 10,000 | try_next_full | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,326,272 → 2,326,272 (0) |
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
| hash-set | stable | 10,000 | all_false | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | all_true | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | any_false | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | any_true | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 27,904 (-2,298,368) |
| hash-set | stable | 10,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | find_hit | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | find_miss | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | fold_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,330,368 (4,096) |
| hash-set | stable | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | new_empty | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,784 (512) |
| hash-set | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 3,473,408 (2,097,152) | 19,200 → 2,326,272 (2,307,072) |
| hash-set | stable | 10,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | storage | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
| hash-set | stable | 10,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,326,272 → 2,326,272 (0) |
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
- Archived raw-file SHA-256: `2d7fbad7f3d79cbf0ec2adb1fdd2e42dffd54006eefd7bc814d6b45bfc8b32d2` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [hash-map-retained](artifacts/hash-map-retained.wasm) | 1,075,492 | `40da5ac23de7b844660b004e8335bde9a27d64e8f657ce6488149005db3d2ce1` |
| [hash-map-stable](artifacts/hash-map-stable.wasm) | 1,075,545 | `7d84c626fb853a1ecef96ad4186364cf810761e6ea247c4ca120ec6d3322ab18` |
| [hash-set-retained](artifacts/hash-set-retained.wasm) | 1,057,150 | `192c937e41401340261f5f095acf3eff3ec54a6212926add6c3b2d7d6ebbf70c` |
| [hash-set-stable](artifacts/hash-set-stable.wasm) | 1,057,203 | `855bf600cb0e306eefc604f15efe76e34a741d29dba0dd76c18f3f5ab3378088` |
