# cdk-rsx collection API benchmark — 2026-10-18 01:13:24 UTC

Focused configuration (complete for the selected cases): 654 cases, 1,962 verified samples, 5,802 measured canister messages; 3 trial(s) per case. Sizes: 100, 10,000, 100,000. Placements: retained, stable.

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
| hash-map | retained | 100 | all_false | 1 / calls | 1 | 106,437 | 21,966 | 106,437 | 21,966 |
| hash-map | retained | 100 | all_true | 1 / calls | 1 | 237,638 | 153,167 | 237,638 | 153,167 |
| hash-map | retained | 100 | any_false | 1 / calls | 1 | 237,690 | 153,219 | 237,690 | 153,219 |
| hash-map | retained | 100 | any_true | 1 / calls | 1 | 112,933 | 28,462 | 112,933 | 28,462 |
| hash-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 467,656 | 381,889 | 4,676.56 | 3,818.89 |
| hash-map | retained | 100 | clear_step32 | 32 / entries | 1 | 222,707 | 136,940 | 6,959.59 | 4,279.38 |
| hash-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 96,661 | 12,190 | 96,661 | 12,190 |
| hash-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 96,513 | 12,042 | 96,513 | 12,042 |
| hash-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 236,784 | 152,313 | 2,367.84 | 1,523.13 |
| hash-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 238,282 | 153,811 | 2,382.82 | 1,538.11 |
| hash-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 181,149 | 95,382 | 181,149 | 95,382 |
| hash-map | retained | 100 | edit_miss_single | 1 / calls | 1 | 98,737 | 12,970 | 98,737 | 12,970 |
| hash-map | retained | 100 | extend_batch_duplicates1 | 1 / entries | 1 | 180,419 | 94,652 | 180,419 | 94,652 |
| hash-map | retained | 100 | extend_batch_duplicates16 | 16 / entries | 1 | 250,652 | 164,885 | 15,665.75 | 10,305.31 |
| hash-map | retained | 100 | extend_batch_duplicates32 | 32 / entries | 1 | 324,381 | 238,759 | 10,136.91 | 7,461.22 |
| hash-map | retained | 100 | extend_batch_duplicates4 | 4 / entries | 1 | 194,263 | 108,496 | 48,565.75 | 27,124 |
| hash-map | retained | 100 | extend_batch_duplicates64 | 64 / entries | 1 | 475,034 | 389,326 | 7,422.41 | 6,083.22 |
| hash-map | retained | 100 | extend_batch_mixed32 | 32 / entries | 1 | 343,629 | 258,007 | 10,738.41 | 8,062.72 |
| hash-map | retained | 100 | extend_batch_new1 | 1 / entries | 1 | 181,445 | 95,678 | 181,445 | 95,678 |
| hash-map | retained | 100 | extend_batch_new16 | 16 / entries | 1 | 269,084 | 183,317 | 16,817.75 | 11,457.31 |
| hash-map | retained | 100 | extend_batch_new32 | 32 / entries | 1 | 362,637 | 277,015 | 11,332.41 | 8,656.72 |
| hash-map | retained | 100 | extend_batch_new4 | 4 / entries | 1 | 198,655 | 112,888 | 49,663.75 | 28,222 |
| hash-map | retained | 100 | extend_batch_new64 | 64 / entries | 1 | 555,146 | 469,438 | 8,674.16 | 7,334.97 |
| hash-map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 342,976 | 257,354 | 10,718 | 8,042.31 |
| hash-map | retained | 100 | find_hit | 1 / calls | 1 | 114,139 | 29,668 | 114,139 | 29,668 |
| hash-map | retained | 100 | find_miss | 1 / calls | 1 | 237,015 | 152,544 | 237,015 | 152,544 |
| hash-map | retained | 100 | fold_full | 100 / entries | 1 | 246,557 | 162,086 | 2,465.57 | 1,620.86 |
| hash-map | retained | 100 | for_each_full | 100 / entries | 1 | 239,311 | 154,840 | 2,393.11 | 1,548.40 |
| hash-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 181,453 | 96,748 | 5,670.41 | 3,023.38 |
| hash-map | retained | 100 | get_hit_single | 1 / calls | 1 | 96,735 | 12,264 | 96,735 | 12,264 |
| hash-map | retained | 100 | get_key_value_hit | 1 / calls | 1 | 97,768 | 13,297 | 97,768 | 13,297 |
| hash-map | retained | 100 | get_key_value_miss | 1 / calls | 1 | 97,133 | 12,662 | 97,133 | 12,662 |
| hash-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 181,933 | 97,228 | 5,685.41 | 3,038.38 |
| hash-map | retained | 100 | get_miss_single | 1 / calls | 1 | 96,566 | 12,095 | 96,566 | 12,095 |
| hash-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 180,493 | 94,726 | 180,493 | 94,726 |
| hash-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 365,589 | 279,853 | 11,424.66 | 8,745.41 |
| hash-map | retained | 100 | insert_new_single | 1 / calls | 1 | 181,423 | 95,656 | 181,423 | 95,656 |
| hash-map | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 181,519 | 95,752 | 181,519 | 95,752 |
| hash-map | retained | 100 | is_empty | 1 / calls | 1 | 93,304 | 8,952 | 93,304 | 8,952 |
| hash-map | retained | 100 | iter_full | 100 / entries | 1 | 239,103 | 154,632 | 2,391.03 | 1,546.32 |
| hash-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 171,187 | 86,461 | 5,349.59 | 2,701.91 |
| hash-map | retained | 100 | keys_full | 100 / entries | 1 | 237,523 | 153,052 | 2,375.23 | 1,530.52 |
| hash-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 236,606 | 152,135 | 2,366.06 | 1,521.35 |
| hash-map | retained | 100 | len | 1 / calls | 1 | 93,311 | 8,959 | 93,311 | 8,959 |
| hash-map | retained | 100 | new_empty | 1 / calls | 1 | 244,984 | 157,716 | 244,984 | 157,716 |
| hash-map | retained | 100 | populate | 100 / entry | 1 | 1,145,602 | 1,059,889 | 11,456.02 | 10,598.89 |
| hash-map | retained | 100 | put_existing_single | 1 / calls | 1 | 179,779 | 94,012 | 179,779 | 94,012 |
| hash-map | retained | 100 | put_new_single | 1 / calls | 1 | 180,709 | 94,942 | 180,709 | 94,942 |
| hash-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 188,409 | 102,642 | 188,409 | 102,642 |
| hash-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,088 | 16,321 | 102,088 | 16,321 |
| hash-map | retained | 100 | replace_hit_single | 1 / calls | 1 | 181,158 | 95,391 | 181,158 | 95,391 |
| hash-map | retained | 100 | replace_miss_single | 1 / calls | 1 | 98,755 | 12,988 | 98,755 | 12,988 |
| hash-map | retained | 100 | storage | 1 / calls | 1 | 92,651 | 8,299 | 92,651 | 8,299 |
| hash-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 180,546 | 94,779 | 180,546 | 94,779 |
| hash-map | retained | 100 | swap_new_single | 1 / calls | 1 | 181,470 | 95,703 | 181,470 | 95,703 |
| hash-map | retained | 100 | take_hit_single | 1 / calls | 1 | 188,369 | 102,602 | 188,369 | 102,602 |
| hash-map | retained | 100 | take_miss_single | 1 / calls | 1 | 102,044 | 16,277 | 102,044 | 16,277 |
| hash-map | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 342,884 | 257,262 | 10,715.12 | 8,039.44 |
| hash-map | retained | 100 | try_next_full | 100 / entries | 1 | 238,906 | 154,435 | 2,389.06 | 1,544.35 |
| hash-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 236,276 | 151,805 | 2,362.76 | 1,518.05 |
| hash-map | retained | 100 | upsert_existing_single | 1 / calls | 1 | 181,160 | 95,393 | 181,160 | 95,393 |
| hash-map | retained | 100 | upsert_new_single | 1 / calls | 1 | 182,082 | 96,315 | 182,082 | 96,315 |
| hash-map | retained | 100 | values_full | 100 / entries | 1 | 238,721 | 154,250 | 2,387.21 | 1,542.50 |
| hash-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 237,667 | 153,196 | 2,376.67 | 1,531.96 |
| hash-map | retained | 10,000 | all_false | 1 / calls | 1 | 195,515 | 111,057 | 195,515 | 111,057 |
| hash-map | retained | 10,000 | all_true | 1 / calls | 1 | 21,413,276 | 21,328,818 | 21,413,276 | 21,328,818 |
| hash-map | retained | 10,000 | any_false | 1 / calls | 1 | 21,423,228 | 21,338,770 | 21,423,228 | 21,338,770 |
| hash-map | retained | 10,000 | any_true | 1 / calls | 1 | 14,523,088 | 14,438,630 | 14,523,088 | 14,438,630 |
| hash-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 87,360,592 | 86,502,933 | 8,736.06 | 8,650.29 |
| hash-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 360,333 | 274,566 | 11,260.41 | 8,580.19 |
| hash-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 257,927 | 173,197 | 257,927 | 173,197 |
| hash-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 258,009 | 173,279 | 258,009 | 173,279 |
| hash-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 21,514,315 | 21,429,857 | 2,151.43 | 2,142.99 |
| hash-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 21,664,313 | 21,579,855 | 2,166.43 | 2,157.99 |
| hash-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 421,997 | 336,230 | 421,997 | 336,230 |
| hash-map | retained | 10,000 | edit_miss_single | 1 / calls | 1 | 259,825 | 174,058 | 259,825 | 174,058 |
| hash-map | retained | 10,000 | extend_batch_duplicates1 | 1 / entries | 1 | 421,411 | 335,644 | 421,411 | 335,644 |
| hash-map | retained | 10,000 | extend_batch_duplicates16 | 16 / entries | 1 | 2,507,436 | 2,421,669 | 156,714.75 | 151,354.31 |
| hash-map | retained | 10,000 | extend_batch_duplicates32 | 32 / entries | 1 | 3,877,856 | 3,792,089 | 121,183 | 118,502.78 |
| hash-map | retained | 10,000 | extend_batch_duplicates4 | 4 / entries | 1 | 678,471 | 592,704 | 169,617.75 | 148,176 |
| hash-map | retained | 10,000 | extend_batch_duplicates64 | 64 / entries | 1 | 6,139,424 | 6,053,657 | 95,928.50 | 94,588.39 |
| hash-map | retained | 10,000 | extend_batch_mixed32 | 32 / entries | 1 | 3,897,808 | 3,812,041 | 121,806.50 | 119,126.28 |
| hash-map | retained | 10,000 | extend_batch_new1 | 1 / entries | 1 | 422,533 | 336,766 | 422,533 | 336,766 |
| hash-map | retained | 10,000 | extend_batch_new16 | 16 / entries | 1 | 2,446,284 | 2,360,517 | 152,892.75 | 147,532.31 |
| hash-map | retained | 10,000 | extend_batch_new32 | 32 / entries | 1 | 4,107,398 | 4,021,631 | 128,356.19 | 125,675.97 |
| hash-map | retained | 10,000 | extend_batch_new4 | 4 / entries | 1 | 1,002,767 | 917,000 | 250,691.75 | 229,250 |
| hash-map | retained | 10,000 | extend_batch_new64 | 64 / entries | 1 | 6,457,047 | 6,371,280 | 100,891.36 | 99,551.25 |
| hash-map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,897,164 | 3,811,397 | 121,786.38 | 119,106.16 |
| hash-map | retained | 10,000 | find_hit | 1 / calls | 1 | 14,518,110 | 14,433,652 | 14,518,110 | 14,433,652 |
| hash-map | retained | 10,000 | find_miss | 1 / calls | 1 | 21,412,533 | 21,328,075 | 21,412,533 | 21,328,075 |
| hash-map | retained | 10,000 | fold_full | 10,000 / entries | 1 | 22,372,475 | 22,288,017 | 2,237.25 | 2,228.80 |
| hash-map | retained | 10,000 | for_each_full | 10,000 / entries | 1 | 21,642,529 | 21,558,071 | 2,164.25 | 2,155.81 |
| hash-map | retained | 10,000 | get_hit_batch32 | 32 / keys | 1 | 2,129,478 | 2,044,748 | 66,546.19 | 63,898.38 |
| hash-map | retained | 10,000 | get_hit_single | 1 / calls | 1 | 257,505 | 173,047 | 257,505 | 173,047 |
| hash-map | retained | 10,000 | get_key_value_hit | 1 / calls | 1 | 258,936 | 174,206 | 258,936 | 174,206 |
| hash-map | retained | 10,000 | get_key_value_miss | 1 / calls | 1 | 258,642 | 173,912 | 258,642 | 173,912 |
| hash-map | retained | 10,000 | get_miss_batch32 | 32 / keys | 1 | 1,891,184 | 1,806,454 | 59,099.50 | 56,451.69 |
| hash-map | retained | 10,000 | get_miss_single | 1 / calls | 1 | 257,566 | 173,108 | 257,566 | 173,108 |
| hash-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 421,341 | 335,574 | 421,341 | 335,574 |
| hash-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,110,312 | 4,024,690 | 128,447.25 | 125,771.56 |
| hash-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 422,511 | 336,744 | 422,511 | 336,744 |
| hash-map | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 422,415 | 336,648 | 422,415 | 336,648 |
| hash-map | retained | 10,000 | is_empty | 1 / calls | 1 | 93,420 | 9,081 | 93,420 | 9,081 |
| hash-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 21,701,721 | 21,617,263 | 2,170.17 | 2,161.73 |
| hash-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 244,517 | 159,781 | 7,641.16 | 4,993.16 |
| hash-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 21,512,041 | 21,427,583 | 2,151.20 | 2,142.76 |
| hash-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 21,464,637 | 21,380,179 | 2,146.46 | 2,138.02 |
| hash-map | retained | 10,000 | len | 1 / calls | 1 | 93,427 | 9,088 | 93,427 | 9,088 |
| hash-map | retained | 10,000 | new_empty | 1 / calls | 1 | 564,813 | 477,545 | 564,813 | 477,545 |
| hash-map | retained | 10,000 | populate | 10,000 / entry | 20 | 154,801,527 | 153,084,749 | 15,480.15 | 15,308.47 |
| hash-map | retained | 10,000 | put_existing_single | 1 / calls | 1 | 420,627 | 334,860 | 420,627 | 334,860 |
| hash-map | retained | 10,000 | put_new_single | 1 / calls | 1 | 421,797 | 336,030 | 421,797 | 336,030 |
| hash-map | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 529,943 | 444,176 | 529,943 | 444,176 |
| hash-map | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 265,848 | 180,081 | 265,848 | 180,081 |
| hash-map | retained | 10,000 | replace_hit_single | 1 / calls | 1 | 422,006 | 336,239 | 422,006 | 336,239 |
| hash-map | retained | 10,000 | replace_miss_single | 1 / calls | 1 | 259,843 | 174,076 | 259,843 | 174,076 |
| hash-map | retained | 10,000 | storage | 1 / calls | 1 | 92,647 | 8,308 | 92,647 | 8,308 |
| hash-map | retained | 10,000 | swap_existing_single | 1 / calls | 1 | 421,394 | 335,627 | 421,394 | 335,627 |
| hash-map | retained | 10,000 | swap_new_single | 1 / calls | 1 | 422,558 | 336,791 | 422,558 | 336,791 |
| hash-map | retained | 10,000 | take_hit_single | 1 / calls | 1 | 529,903 | 444,136 | 529,903 | 444,136 |
| hash-map | retained | 10,000 | take_miss_single | 1 / calls | 1 | 265,804 | 180,037 | 265,804 | 180,037 |
| hash-map | retained | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,897,063 | 3,811,296 | 121,783.22 | 119,103 |
| hash-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 21,681,724 | 21,597,266 | 2,168.17 | 2,159.73 |
| hash-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 21,464,307 | 21,379,849 | 2,146.43 | 2,137.98 |
| hash-map | retained | 10,000 | upsert_existing_single | 1 / calls | 1 | 422,008 | 336,241 | 422,008 | 336,241 |
| hash-map | retained | 10,000 | upsert_new_single | 1 / calls | 1 | 423,170 | 337,403 | 423,170 | 337,403 |
| hash-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 21,661,739 | 21,577,281 | 2,166.17 | 2,157.73 |
| hash-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 21,604,298 | 21,519,840 | 2,160.43 | 2,151.98 |
| hash-map | retained | 100,000 | all_false | 1 / calls | 1 | 275,667 | 191,209 | 275,667 | 191,209 |
| hash-map | retained | 100,000 | all_true | 1 / calls | 1 | 124,072,661 | 123,988,203 | 124,072,661 | 123,988,203 |
| hash-map | retained | 100,000 | any_false | 1 / calls | 1 | 124,172,613 | 124,088,155 | 124,172,613 | 124,088,155 |
| hash-map | retained | 100,000 | any_true | 1 / calls | 1 | 36,233,979 | 36,149,536 | 36,233,979 | 36,149,536 |
| hash-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 586,199,405 | 577,794,250 | 5,861.99 | 5,777.94 |
| hash-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 692,052 | 606,285 | 21,626.62 | 18,946.41 |
| hash-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 258,203 | 173,473 | 258,203 | 173,473 |
| hash-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 258,837 | 174,107 | 258,837 | 174,107 |
| hash-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 125,073,956 | 124,989,498 | 1,250.74 | 1,249.89 |
| hash-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 126,573,954 | 126,489,496 | 1,265.74 | 1,264.89 |
| hash-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 422,285 | 336,518 | 422,285 | 336,518 |
| hash-map | retained | 100,000 | edit_miss_single | 1 / calls | 1 | 260,689 | 174,922 | 260,689 | 174,922 |
| hash-map | retained | 100,000 | extend_batch_duplicates1 | 1 / entries | 1 | 421,555 | 335,788 | 421,555 | 335,788 |
| hash-map | retained | 100,000 | extend_batch_duplicates16 | 16 / entries | 1 | 3,152,940 | 3,067,173 | 197,058.75 | 191,698.31 |
| hash-map | retained | 100,000 | extend_batch_duplicates32 | 32 / entries | 1 | 4,851,504 | 4,765,737 | 151,609.50 | 148,929.28 |
| hash-map | retained | 100,000 | extend_batch_duplicates4 | 4 / entries | 1 | 999,623 | 913,856 | 249,905.75 | 228,464 |
| hash-map | retained | 100,000 | extend_batch_duplicates64 | 64 / entries | 1 | 7,769,408 | 7,683,641 | 121,397 | 120,056.89 |
| hash-map | retained | 100,000 | extend_batch_mixed32 | 32 / entries | 1 | 5,837,409 | 5,751,642 | 182,419.03 | 179,738.81 |
| hash-map | retained | 100,000 | extend_batch_new1 | 1 / entries | 1 | 423,397 | 337,630 | 423,397 | 337,630 |
| hash-map | retained | 100,000 | extend_batch_new16 | 16 / entries | 1 | 3,421,103 | 3,335,336 | 213,818.94 | 208,458.50 |
| hash-map | retained | 100,000 | extend_batch_new32 | 32 / entries | 1 | 5,617,294 | 5,531,527 | 175,540.44 | 172,860.22 |
| hash-map | retained | 100,000 | extend_batch_new4 | 4 / entries | 1 | 1,006,223 | 920,456 | 251,555.75 | 230,114 |
| hash-map | retained | 100,000 | extend_batch_new64 | 64 / entries | 1 | 8,106,084 | 8,020,317 | 126,657.56 | 125,317.45 |
| hash-map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 5,836,780 | 5,751,013 | 182,399.38 | 179,719.16 |
| hash-map | retained | 100,000 | find_hit | 1 / calls | 1 | 36,210,032 | 36,125,589 | 36,210,032 | 36,125,589 |
| hash-map | retained | 100,000 | find_miss | 1 / calls | 1 | 124,071,918 | 123,987,460 | 124,071,918 | 123,987,460 |
| hash-map | retained | 100,000 | fold_full | 100,000 / entries | 1 | 133,671,860 | 133,587,402 | 1,336.72 | 1,335.87 |
| hash-map | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 126,371,914 | 126,287,456 | 1,263.72 | 1,262.87 |
| hash-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 2,304,680 | 2,219,950 | 72,021.25 | 69,373.44 |
| hash-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 257,781 | 173,323 | 257,781 | 173,323 |
| hash-map | retained | 100,000 | get_key_value_hit | 1 / calls | 1 | 259,212 | 174,482 | 259,212 | 174,482 |
| hash-map | retained | 100,000 | get_key_value_miss | 1 / calls | 1 | 259,470 | 174,740 | 259,470 | 174,740 |
| hash-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 2,558,872 | 2,474,142 | 79,964.75 | 77,316.94 |
| hash-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 258,394 | 173,936 | 258,394 | 173,936 |
| hash-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 421,629 | 335,862 | 421,629 | 335,862 |
| hash-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 5,620,227 | 5,534,605 | 175,632.09 | 172,956.41 |
| hash-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 423,375 | 337,608 | 423,375 | 337,608 |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 583,087 | 497,320 | 583,087 | 497,320 |
| hash-map | retained | 100,000 | is_empty | 1 / calls | 1 | 93,420 | 9,081 | 93,420 | 9,081 |
| hash-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 126,971,106 | 126,886,648 | 1,269.71 | 1,268.87 |
| hash-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 411,694 | 326,977 | 12,865.44 | 10,218.03 |
| hash-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 125,071,426 | 124,986,968 | 1,250.71 | 1,249.87 |
| hash-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 124,574,278 | 124,489,820 | 1,245.74 | 1,244.90 |
| hash-map | retained | 100,000 | len | 1 / calls | 1 | 93,427 | 9,088 | 93,427 | 9,088 |
| hash-map | retained | 100,000 | new_empty | 1 / calls | 1 | 566,703 | 479,435 | 566,703 | 479,435 |
| hash-map | retained | 100,000 | populate | 100,000 / entry | 196 | 2,472,971,497 | 2,456,145,833 | 24,729.71 | 24,561.46 |
| hash-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 420,915 | 335,148 | 420,915 | 335,148 |
| hash-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 422,661 | 336,894 | 422,661 | 336,894 |
| hash-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 437,471 | 351,704 | 437,471 | 351,704 |
| hash-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 269,093 | 183,326 | 269,093 | 183,326 |
| hash-map | retained | 100,000 | replace_hit_single | 1 / calls | 1 | 422,294 | 336,527 | 422,294 | 336,527 |
| hash-map | retained | 100,000 | replace_miss_single | 1 / calls | 1 | 260,707 | 174,940 | 260,707 | 174,940 |
| hash-map | retained | 100,000 | storage | 1 / calls | 1 | 92,647 | 8,308 | 92,647 | 8,308 |
| hash-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 421,682 | 335,915 | 421,682 | 335,915 |
| hash-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 423,422 | 337,655 | 423,422 | 337,655 |
| hash-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 437,431 | 351,664 | 437,431 | 351,664 |
| hash-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 269,049 | 183,282 | 269,049 | 183,282 |
| hash-map | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 5,836,664 | 5,750,897 | 182,395.75 | 179,715.53 |
| hash-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 126,771,109 | 126,686,651 | 1,267.71 | 1,266.87 |
| hash-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 124,573,948 | 124,489,490 | 1,245.74 | 1,244.89 |
| hash-map | retained | 100,000 | upsert_existing_single | 1 / calls | 1 | 422,296 | 336,529 | 422,296 | 336,529 |
| hash-map | retained | 100,000 | upsert_new_single | 1 / calls | 1 | 424,034 | 338,267 | 424,034 | 338,267 |
| hash-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 126,571,124 | 126,486,666 | 1,265.71 | 1,264.87 |
| hash-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 125,973,939 | 125,889,481 | 1,259.74 | 1,258.89 |
| hash-map | stable | 100 | all_false | 1 / calls | 1 | 190,884 | 106,311 | 190,884 | 106,311 |
| hash-map | stable | 100 | all_true | 1 / calls | 1 | 335,150 | 250,577 | 335,150 | 250,577 |
| hash-map | stable | 100 | any_false | 1 / calls | 1 | 335,202 | 250,629 | 335,202 | 250,629 |
| hash-map | stable | 100 | any_true | 1 / calls | 1 | 198,251 | 113,678 | 198,251 | 113,678 |
| hash-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 473,533 | 387,433 | 4,735.33 | 3,874.33 |
| hash-map | stable | 100 | clear_step32 | 32 / entries | 1 | 389,698 | 303,598 | 12,178.06 | 9,487.44 |
| hash-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 181,119 | 96,546 | 181,119 | 96,546 |
| hash-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 180,971 | 96,398 | 180,971 | 96,398 |
| hash-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 334,296 | 249,723 | 3,342.96 | 2,497.23 |
| hash-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 335,794 | 251,221 | 3,357.94 | 2,512.21 |
| hash-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 346,171 | 260,071 | 346,171 | 260,071 |
| hash-map | stable | 100 | edit_miss_single | 1 / calls | 1 | 183,852 | 97,752 | 183,852 | 97,752 |
| hash-map | stable | 100 | extend_batch_duplicates1 | 1 / entries | 1 | 345,441 | 259,328 | 345,441 | 259,328 |
| hash-map | stable | 100 | extend_batch_duplicates16 | 16 / entries | 1 | 439,204 | 353,091 | 27,450.25 | 22,068.19 |
| hash-map | stable | 100 | extend_batch_duplicates32 | 32 / entries | 1 | 538,570 | 452,581 | 16,830.31 | 14,143.16 |
| hash-map | stable | 100 | extend_batch_duplicates4 | 4 / entries | 1 | 364,048 | 277,924 | 91,012 | 69,481 |
| hash-map | stable | 100 | extend_batch_duplicates64 | 64 / entries | 1 | 739,618 | 653,564 | 11,556.53 | 10,211.94 |
| hash-map | stable | 100 | extend_batch_mixed32 | 32 / entries | 1 | 556,330 | 470,341 | 17,385.31 | 14,698.16 |
| hash-map | stable | 100 | extend_batch_new1 | 1 / entries | 1 | 346,374 | 260,261 | 346,374 | 260,261 |
| hash-map | stable | 100 | extend_batch_new16 | 16 / entries | 1 | 456,148 | 370,035 | 28,509.25 | 23,127.19 |
| hash-map | stable | 100 | extend_batch_new32 | 32 / entries | 1 | 573,850 | 487,861 | 17,932.81 | 15,245.66 |
| hash-map | stable | 100 | extend_batch_new4 | 4 / entries | 1 | 368,068 | 281,944 | 92,017 | 70,486 |
| hash-map | stable | 100 | extend_batch_new64 | 64 / entries | 1 | 813,778 | 727,724 | 12,715.28 | 11,370.69 |
| hash-map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 555,677 | 469,688 | 17,364.91 | 14,677.75 |
| hash-map | stable | 100 | find_hit | 1 / calls | 1 | 199,457 | 114,884 | 199,457 | 114,884 |
| hash-map | stable | 100 | find_miss | 1 / calls | 1 | 334,527 | 249,954 | 334,527 | 249,954 |
| hash-map | stable | 100 | fold_full | 100 / entries | 1 | 344,069 | 259,496 | 3,440.69 | 2,594.96 |
| hash-map | stable | 100 | for_each_full | 100 / entries | 1 | 336,823 | 252,250 | 3,368.23 | 2,522.50 |
| hash-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 318,739 | 233,932 | 9,960.59 | 7,310.38 |
| hash-map | stable | 100 | get_hit_single | 1 / calls | 1 | 181,197 | 96,624 | 181,197 | 96,624 |
| hash-map | stable | 100 | get_key_value_hit | 1 / calls | 1 | 182,226 | 97,653 | 182,226 | 97,653 |
| hash-map | stable | 100 | get_key_value_miss | 1 / calls | 1 | 181,591 | 97,018 | 181,591 | 97,018 |
| hash-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 319,219 | 234,412 | 9,975.59 | 7,325.38 |
| hash-map | stable | 100 | get_miss_single | 1 / calls | 1 | 181,028 | 96,455 | 181,028 | 96,455 |
| hash-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 345,515 | 259,415 | 345,515 | 259,415 |
| hash-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 576,802 | 490,699 | 18,025.06 | 15,334.34 |
| hash-map | stable | 100 | insert_new_single | 1 / calls | 1 | 346,352 | 260,252 | 346,352 | 260,252 |
| hash-map | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 346,448 | 260,348 | 346,448 | 260,348 |
| hash-map | stable | 100 | is_empty | 1 / calls | 1 | 94,347 | 9,659 | 94,347 | 9,659 |
| hash-map | stable | 100 | iter_full | 100 / entries | 1 | 336,615 | 252,042 | 3,366.15 | 2,520.42 |
| hash-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 260,243 | 175,161 | 8,132.59 | 5,473.78 |
| hash-map | stable | 100 | keys_full | 100 / entries | 1 | 335,035 | 250,462 | 3,350.35 | 2,504.62 |
| hash-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 334,118 | 249,545 | 3,341.18 | 2,495.45 |
| hash-map | stable | 100 | len | 1 / calls | 1 | 94,354 | 9,666 | 94,354 | 9,666 |
| hash-map | stable | 100 | new_empty | 1 / calls | 1 | 401,058 | 313,454 | 401,058 | 313,454 |
| hash-map | stable | 100 | populate | 100 / entry | 1 | 1,254,111 | 1,168,052 | 12,541.11 | 11,680.52 |
| hash-map | stable | 100 | put_existing_single | 1 / calls | 1 | 344,801 | 258,701 | 344,801 | 258,701 |
| hash-map | stable | 100 | put_new_single | 1 / calls | 1 | 345,638 | 259,538 | 345,638 | 259,538 |
| hash-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 353,431 | 267,331 | 353,431 | 267,331 |
| hash-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 187,203 | 101,103 | 187,203 | 101,103 |
| hash-map | stable | 100 | replace_hit_single | 1 / calls | 1 | 346,180 | 260,080 | 346,180 | 260,080 |
| hash-map | stable | 100 | replace_miss_single | 1 / calls | 1 | 183,870 | 97,770 | 183,870 | 97,770 |
| hash-map | stable | 100 | storage | 1 / calls | 1 | 93,694 | 9,006 | 93,694 | 9,006 |
| hash-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 345,568 | 259,468 | 345,568 | 259,468 |
| hash-map | stable | 100 | swap_new_single | 1 / calls | 1 | 346,399 | 260,299 | 346,399 | 260,299 |
| hash-map | stable | 100 | take_hit_single | 1 / calls | 1 | 353,391 | 267,291 | 353,391 | 267,291 |
| hash-map | stable | 100 | take_miss_single | 1 / calls | 1 | 187,159 | 101,059 | 187,159 | 101,059 |
| hash-map | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 555,585 | 469,596 | 17,362.03 | 14,674.88 |
| hash-map | stable | 100 | try_next_full | 100 / entries | 1 | 336,418 | 251,845 | 3,364.18 | 2,518.45 |
| hash-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 333,788 | 249,215 | 3,337.88 | 2,492.15 |
| hash-map | stable | 100 | upsert_existing_single | 1 / calls | 1 | 346,182 | 260,082 | 346,182 | 260,082 |
| hash-map | stable | 100 | upsert_new_single | 1 / calls | 1 | 347,011 | 260,911 | 347,011 | 260,911 |
| hash-map | stable | 100 | values_full | 100 / entries | 1 | 336,233 | 251,660 | 3,362.33 | 2,516.60 |
| hash-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 335,179 | 250,606 | 3,351.79 | 2,506.06 |
| hash-map | stable | 10,000 | all_false | 1 / calls | 1 | 200,848 | 116,288 | 200,848 | 116,288 |
| hash-map | stable | 10,000 | all_true | 1 / calls | 1 | 24,447,076 | 24,362,516 | 24,447,076 | 24,362,516 |
| hash-map | stable | 10,000 | any_false | 1 / calls | 1 | 24,457,028 | 24,372,468 | 24,457,028 | 24,372,468 |
| hash-map | stable | 10,000 | any_true | 1 / calls | 1 | 16,459,296 | 16,374,736 | 16,459,296 | 16,374,736 |
| hash-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 89,557,951 | 88,696,852 | 8,955.80 | 8,869.69 |
| hash-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 524,928 | 438,815 | 16,404 | 13,712.97 |
| hash-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 184,131 | 99,299 | 184,131 | 99,299 |
| hash-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 184,213 | 99,381 | 184,213 | 99,381 |
| hash-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 24,548,115 | 24,463,555 | 2,454.81 | 2,446.36 |
| hash-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 24,698,113 | 24,613,553 | 2,469.81 | 2,461.36 |
| hash-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 428,765 | 342,652 | 428,765 | 342,652 |
| hash-map | stable | 10,000 | edit_miss_single | 1 / calls | 1 | 186,686 | 100,573 | 186,686 | 100,573 |
| hash-map | stable | 10,000 | extend_batch_duplicates1 | 1 / entries | 1 | 428,210 | 342,076 | 428,210 | 342,076 |
| hash-map | stable | 10,000 | extend_batch_duplicates16 | 16 / entries | 1 | 2,238,879 | 2,152,755 | 139,929.94 | 134,547.19 |
| hash-map | stable | 10,000 | extend_batch_duplicates32 | 32 / entries | 1 | 3,742,504 | 3,656,391 | 116,953.25 | 114,262.22 |
| hash-map | stable | 10,000 | extend_batch_duplicates4 | 4 / entries | 1 | 772,635 | 686,501 | 193,158.75 | 171,625.25 |
| hash-map | stable | 10,000 | extend_batch_duplicates64 | 64 / entries | 1 | 6,026,169 | 5,940,046 | 94,158.89 | 92,813.22 |
| hash-map | stable | 10,000 | extend_batch_mixed32 | 32 / entries | 1 | 3,917,484 | 3,831,371 | 122,421.38 | 119,730.34 |
| hash-map | stable | 10,000 | extend_batch_new1 | 1 / entries | 1 | 429,239 | 343,105 | 429,239 | 343,105 |
| hash-map | stable | 10,000 | extend_batch_new16 | 16 / entries | 1 | 2,257,981 | 2,171,857 | 141,123.81 | 135,741.06 |
| hash-map | stable | 10,000 | extend_batch_new32 | 32 / entries | 1 | 4,525,458 | 4,439,345 | 141,420.56 | 138,729.53 |
| hash-map | stable | 10,000 | extend_batch_new4 | 4 / entries | 1 | 1,019,172 | 933,038 | 254,793 | 233,259.50 |
| hash-map | stable | 10,000 | extend_batch_new64 | 64 / entries | 1 | 6,631,700 | 6,545,577 | 103,620.31 | 102,274.64 |
| hash-map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,916,871 | 3,830,737 | 122,402.22 | 119,710.53 |
| hash-map | stable | 10,000 | find_hit | 1 / calls | 1 | 16,454,318 | 16,369,758 | 16,454,318 | 16,369,758 |
| hash-map | stable | 10,000 | find_miss | 1 / calls | 1 | 24,446,333 | 24,361,773 | 24,446,333 | 24,361,773 |
| hash-map | stable | 10,000 | fold_full | 10,000 / entries | 1 | 25,406,275 | 25,321,715 | 2,540.63 | 2,532.17 |
| hash-map | stable | 10,000 | for_each_full | 10,000 / entries | 1 | 24,676,329 | 24,591,769 | 2,467.63 | 2,459.18 |
| hash-map | stable | 10,000 | get_hit_batch32 | 32 / keys | 1 | 559,144 | 474,192 | 17,473.25 | 14,818.50 |
| hash-map | stable | 10,000 | get_hit_single | 1 / calls | 1 | 183,709 | 99,149 | 183,709 | 99,149 |
| hash-map | stable | 10,000 | get_key_value_hit | 1 / calls | 1 | 185,140 | 100,308 | 185,140 | 100,308 |
| hash-map | stable | 10,000 | get_key_value_miss | 1 / calls | 1 | 184,846 | 100,014 | 184,846 | 100,014 |
| hash-map | stable | 10,000 | get_miss_batch32 | 32 / keys | 1 | 717,366 | 632,414 | 22,417.69 | 19,762.94 |
| hash-map | stable | 10,000 | get_miss_single | 1 / calls | 1 | 183,770 | 99,210 | 183,770 | 99,210 |
| hash-map | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 428,109 | 341,996 | 428,109 | 341,996 |
| hash-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,528,368 | 4,442,404 | 141,511.50 | 138,825.12 |
| hash-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 429,186 | 343,073 | 429,186 | 343,073 |
| hash-map | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 429,090 | 342,977 | 429,090 | 342,977 |
| hash-map | stable | 10,000 | is_empty | 1 / calls | 1 | 94,463 | 9,788 | 94,463 | 9,788 |
| hash-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 24,735,521 | 24,650,961 | 2,473.55 | 2,465.10 |
| hash-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 250,104 | 165,012 | 7,815.75 | 5,156.62 |
| hash-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 24,545,841 | 24,461,281 | 2,454.58 | 2,446.13 |
| hash-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 24,498,437 | 24,413,877 | 2,449.84 | 2,441.39 |
| hash-map | stable | 10,000 | len | 1 / calls | 1 | 94,470 | 9,795 | 94,470 | 9,795 |
| hash-map | stable | 10,000 | new_empty | 1 / calls | 1 | 401,062 | 313,458 | 401,062 | 313,458 |
| hash-map | stable | 10,000 | populate | 10,000 / entry | 20 | 178,115,762 | 176,391,777 | 17,811.58 | 17,639.18 |
| hash-map | stable | 10,000 | put_existing_single | 1 / calls | 1 | 427,395 | 341,282 | 427,395 | 341,282 |
| hash-map | stable | 10,000 | put_new_single | 1 / calls | 1 | 428,472 | 342,359 | 428,472 | 342,359 |
| hash-map | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 699,222 | 613,109 | 699,222 | 613,109 |
| hash-map | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 192,709 | 106,596 | 192,709 | 106,596 |
| hash-map | stable | 10,000 | replace_hit_single | 1 / calls | 1 | 428,774 | 342,661 | 428,774 | 342,661 |
| hash-map | stable | 10,000 | replace_miss_single | 1 / calls | 1 | 186,704 | 100,591 | 186,704 | 100,591 |
| hash-map | stable | 10,000 | storage | 1 / calls | 1 | 93,690 | 9,015 | 93,690 | 9,015 |
| hash-map | stable | 10,000 | swap_existing_single | 1 / calls | 1 | 428,162 | 342,049 | 428,162 | 342,049 |
| hash-map | stable | 10,000 | swap_new_single | 1 / calls | 1 | 429,233 | 343,120 | 429,233 | 343,120 |
| hash-map | stable | 10,000 | take_hit_single | 1 / calls | 1 | 699,182 | 613,069 | 699,182 | 613,069 |
| hash-map | stable | 10,000 | take_miss_single | 1 / calls | 1 | 192,665 | 106,552 | 192,665 | 106,552 |
| hash-map | stable | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,916,739 | 3,830,626 | 122,398.09 | 119,707.06 |
| hash-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 24,715,524 | 24,630,964 | 2,471.55 | 2,463.10 |
| hash-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 24,498,107 | 24,413,547 | 2,449.81 | 2,441.35 |
| hash-map | stable | 10,000 | upsert_existing_single | 1 / calls | 1 | 428,776 | 342,663 | 428,776 | 342,663 |
| hash-map | stable | 10,000 | upsert_new_single | 1 / calls | 1 | 429,845 | 343,732 | 429,845 | 343,732 |
| hash-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 24,695,539 | 24,610,979 | 2,469.55 | 2,461.10 |
| hash-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 24,638,098 | 24,553,538 | 2,463.81 | 2,455.35 |
| hash-map | stable | 100,000 | all_false | 1 / calls | 1 | 201,871 | 117,311 | 201,871 | 117,311 |
| hash-map | stable | 100,000 | all_true | 1 / calls | 1 | 130,849,887 | 130,765,327 | 130,849,887 | 130,765,327 |
| hash-map | stable | 100,000 | any_false | 1 / calls | 1 | 130,949,839 | 130,865,279 | 130,949,839 | 130,865,279 |
| hash-map | stable | 100,000 | any_true | 1 / calls | 1 | 37,537,630 | 37,453,085 | 37,537,630 | 37,453,085 |
| hash-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 596,859,982 | 588,420,939 | 5,968.60 | 5,884.21 |
| hash-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 858,209 | 772,096 | 26,819.03 | 24,128 |
| hash-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 184,407 | 99,575 | 184,407 | 99,575 |
| hash-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 185,041 | 100,209 | 185,041 | 100,209 |
| hash-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 131,851,182 | 131,766,622 | 1,318.51 | 1,317.67 |
| hash-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 133,351,180 | 133,266,620 | 1,333.51 | 1,332.67 |
| hash-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 429,053 | 342,940 | 429,053 | 342,940 |
| hash-map | stable | 100,000 | edit_miss_single | 1 / calls | 1 | 187,550 | 101,437 | 187,550 | 101,437 |
| hash-map | stable | 100,000 | extend_batch_duplicates1 | 1 / entries | 1 | 428,354 | 342,220 | 428,354 | 342,220 |
| hash-map | stable | 100,000 | extend_batch_duplicates16 | 16 / entries | 1 | 3,051,351 | 2,965,227 | 190,709.44 | 185,326.69 |
| hash-map | stable | 100,000 | extend_batch_duplicates32 | 32 / entries | 1 | 4,884,862 | 4,798,749 | 152,651.94 | 149,960.91 |
| hash-map | stable | 100,000 | extend_batch_duplicates4 | 4 / entries | 1 | 936,400 | 850,266 | 234,100 | 212,566.50 |
| hash-map | stable | 100,000 | extend_batch_duplicates64 | 64 / entries | 1 | 8,153,573 | 8,067,450 | 127,399.58 | 126,053.91 |
| hash-map | stable | 100,000 | extend_batch_mixed32 | 32 / entries | 1 | 5,693,454 | 5,607,341 | 177,920.44 | 175,229.41 |
| hash-map | stable | 100,000 | extend_batch_new1 | 1 / entries | 1 | 430,103 | 343,969 | 430,103 | 343,969 |
| hash-map | stable | 100,000 | extend_batch_new16 | 16 / entries | 1 | 3,382,201 | 3,296,077 | 211,387.56 | 206,004.81 |
| hash-map | stable | 100,000 | extend_batch_new32 | 32 / entries | 1 | 5,859,692 | 5,773,579 | 183,115.38 | 180,424.34 |
| hash-map | stable | 100,000 | extend_batch_new4 | 4 / entries | 1 | 942,628 | 856,494 | 235,657 | 214,123.50 |
| hash-map | stable | 100,000 | extend_batch_new64 | 64 / entries | 1 | 8,612,829 | 8,526,706 | 134,575.45 | 133,229.78 |
| hash-map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 5,694,728 | 5,608,594 | 177,960.25 | 175,268.56 |
| hash-map | stable | 100,000 | find_hit | 1 / calls | 1 | 37,513,683 | 37,429,138 | 37,513,683 | 37,429,138 |
| hash-map | stable | 100,000 | find_miss | 1 / calls | 1 | 130,849,144 | 130,764,584 | 130,849,144 | 130,764,584 |
| hash-map | stable | 100,000 | fold_full | 100,000 / entries | 1 | 140,449,086 | 140,364,526 | 1,404.49 | 1,403.65 |
| hash-map | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 133,149,140 | 133,064,580 | 1,331.49 | 1,330.65 |
| hash-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 899,572 | 814,620 | 28,111.62 | 25,456.88 |
| hash-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 183,985 | 99,425 | 183,985 | 99,425 |
| hash-map | stable | 100,000 | get_key_value_hit | 1 / calls | 1 | 185,416 | 100,584 | 185,416 | 100,584 |
| hash-map | stable | 100,000 | get_key_value_miss | 1 / calls | 1 | 185,674 | 100,842 | 185,674 | 100,842 |
| hash-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 672,893 | 587,941 | 21,027.91 | 18,373.16 |
| hash-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 184,598 | 100,038 | 184,598 | 100,038 |
| hash-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 428,397 | 342,284 | 428,397 | 342,284 |
| hash-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 5,864,493 | 5,778,529 | 183,265.41 | 180,579.03 |
| hash-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 430,050 | 343,937 | 430,050 | 343,937 |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 429,762 | 343,649 | 429,762 | 343,649 |
| hash-map | stable | 100,000 | is_empty | 1 / calls | 1 | 94,463 | 9,788 | 94,463 | 9,788 |
| hash-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 133,748,332 | 133,663,772 | 1,337.48 | 1,336.64 |
| hash-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 259,023 | 173,950 | 8,094.47 | 5,435.94 |
| hash-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 131,848,652 | 131,764,092 | 1,318.49 | 1,317.64 |
| hash-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 131,351,504 | 131,266,944 | 1,313.52 | 1,312.67 |
| hash-map | stable | 100,000 | len | 1 / calls | 1 | 94,470 | 9,795 | 94,470 | 9,795 |
| hash-map | stable | 100,000 | new_empty | 1 / calls | 1 | 401,062 | 313,458 | 401,062 | 313,458 |
| hash-map | stable | 100,000 | populate | 100,000 / entry | 196 | 2,799,151,518 | 2,782,254,769 | 27,991.52 | 27,822.55 |
| hash-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 427,683 | 341,570 | 427,683 | 341,570 |
| hash-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 429,336 | 343,223 | 429,336 | 343,223 |
| hash-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 443,724 | 357,611 | 443,724 | 357,611 |
| hash-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 195,439 | 109,326 | 195,439 | 109,326 |
| hash-map | stable | 100,000 | replace_hit_single | 1 / calls | 1 | 429,062 | 342,949 | 429,062 | 342,949 |
| hash-map | stable | 100,000 | replace_miss_single | 1 / calls | 1 | 187,568 | 101,455 | 187,568 | 101,455 |
| hash-map | stable | 100,000 | storage | 1 / calls | 1 | 93,690 | 9,015 | 93,690 | 9,015 |
| hash-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 428,450 | 342,337 | 428,450 | 342,337 |
| hash-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 430,097 | 343,984 | 430,097 | 343,984 |
| hash-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 443,684 | 357,571 | 443,684 | 357,571 |
| hash-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 195,395 | 109,282 | 195,395 | 109,282 |
| hash-map | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 5,692,709 | 5,606,596 | 177,897.16 | 175,206.12 |
| hash-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 133,548,335 | 133,463,775 | 1,335.48 | 1,334.64 |
| hash-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 131,351,174 | 131,266,614 | 1,313.51 | 1,312.67 |
| hash-map | stable | 100,000 | upsert_existing_single | 1 / calls | 1 | 429,064 | 342,951 | 429,064 | 342,951 |
| hash-map | stable | 100,000 | upsert_new_single | 1 / calls | 1 | 430,709 | 344,596 | 430,709 | 344,596 |
| hash-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 133,348,350 | 133,263,790 | 1,333.48 | 1,332.64 |
| hash-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 132,751,165 | 132,666,605 | 1,327.51 | 1,326.67 |
| hash-set | retained | 100 | all_false | 1 / calls | 1 | 106,381 | 21,910 | 106,381 | 21,910 |
| hash-set | retained | 100 | all_true | 1 / calls | 1 | 229,480 | 145,009 | 229,480 | 145,009 |
| hash-set | retained | 100 | any_false | 1 / calls | 1 | 229,522 | 145,051 | 229,522 | 145,051 |
| hash-set | retained | 100 | any_true | 1 / calls | 1 | 112,541 | 28,070 | 112,541 | 28,070 |
| hash-set | retained | 100 | clear_all_bounded | 100 / entries | 1 | 467,680 | 381,913 | 4,676.80 | 3,819.13 |
| hash-set | retained | 100 | clear_step32 | 32 / entries | 1 | 222,731 | 136,964 | 6,960.34 | 4,280.12 |
| hash-set | retained | 100 | contains_hit_batch32 | 32 / keys | 1 | 178,869 | 94,164 | 5,589.66 | 2,942.62 |
| hash-set | retained | 100 | contains_hit_single | 1 / calls | 1 | 96,681 | 12,210 | 96,681 | 12,210 |
| hash-set | retained | 100 | contains_miss_batch32 | 32 / keys | 1 | 180,021 | 95,316 | 5,625.66 | 2,978.62 |
| hash-set | retained | 100 | contains_miss_single | 1 / calls | 1 | 96,533 | 12,062 | 96,533 | 12,062 |
| hash-set | retained | 100 | extend_batch_duplicates1 | 1 / entries | 1 | 98,440 | 12,673 | 98,440 | 12,673 |
| hash-set | retained | 100 | extend_batch_duplicates16 | 16 / entries | 1 | 138,196 | 52,429 | 8,637.25 | 3,276.81 |
| hash-set | retained | 100 | extend_batch_duplicates32 | 32 / entries | 1 | 180,214 | 94,592 | 5,631.69 | 2,956 |
| hash-set | retained | 100 | extend_batch_duplicates4 | 4 / entries | 1 | 106,275 | 20,508 | 26,568.75 | 5,127 |
| hash-set | retained | 100 | extend_batch_duplicates64 | 64 / entries | 1 | 266,074 | 180,366 | 4,157.41 | 2,818.22 |
| hash-set | retained | 100 | extend_batch_mixed32 | 32 / entries | 1 | 303,254 | 217,632 | 9,476.69 | 6,801 |
| hash-set | retained | 100 | extend_batch_new1 | 1 / entries | 1 | 180,953 | 95,186 | 180,953 | 95,186 |
| hash-set | retained | 100 | extend_batch_new16 | 16 / entries | 1 | 260,420 | 174,653 | 16,276.25 | 10,915.81 |
| hash-set | retained | 100 | extend_batch_new32 | 32 / entries | 1 | 346,054 | 260,432 | 10,814.19 | 8,138.50 |
| hash-set | retained | 100 | extend_batch_new4 | 4 / entries | 1 | 196,615 | 110,848 | 49,153.75 | 27,712 |
| hash-set | retained | 100 | extend_batch_new64 | 64 / entries | 1 | 521,354 | 435,646 | 8,146.16 | 6,806.97 |
| hash-set | retained | 100 | extend_mixed32 | 32 / entries | 1 | 303,110 | 217,488 | 9,472.19 | 6,796.50 |
| hash-set | retained | 100 | find_hit | 1 / calls | 1 | 112,546 | 28,075 | 112,546 | 28,075 |
| hash-set | retained | 100 | find_miss | 1 / calls | 1 | 229,530 | 145,059 | 229,530 | 145,059 |
| hash-set | retained | 100 | fold_full | 100 / entries | 1 | 228,791 | 144,320 | 2,287.91 | 1,443.20 |
| hash-set | retained | 100 | for_each_full | 100 / entries | 1 | 229,674 | 145,203 | 2,296.74 | 1,452.03 |
| hash-set | retained | 100 | get_hit_single | 1 / calls | 1 | 96,725 | 12,254 | 96,725 | 12,254 |
| hash-set | retained | 100 | get_miss_single | 1 / calls | 1 | 96,551 | 12,080 | 96,551 | 12,080 |
| hash-set | retained | 100 | insert_existing_single | 1 / calls | 1 | 98,524 | 12,757 | 98,524 | 12,757 |
| hash-set | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 349,669 | 263,933 | 10,927.16 | 8,247.91 |
| hash-set | retained | 100 | insert_new_single | 1 / calls | 1 | 180,941 | 95,174 | 180,941 | 95,174 |
| hash-set | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 181,037 | 95,270 | 181,037 | 95,270 |
| hash-set | retained | 100 | is_empty | 1 / calls | 1 | 93,306 | 8,954 | 93,306 | 8,954 |
| hash-set | retained | 100 | iter_full | 100 / entries | 1 | 229,619 | 145,148 | 2,296.19 | 1,451.48 |
| hash-set | retained | 100 | iter_prefix32 | 32 / entries | 1 | 149,403 | 64,932 | 4,668.84 | 2,029.12 |
| hash-set | retained | 100 | len | 1 / calls | 1 | 93,315 | 8,963 | 93,315 | 8,963 |
| hash-set | retained | 100 | new_empty | 1 / calls | 1 | 245,008 | 157,740 | 245,008 | 157,740 |
| hash-set | retained | 100 | populate | 100 / entry | 1 | 1,106,997 | 1,021,261 | 11,069.97 | 10,212.61 |
| hash-set | retained | 100 | remove_hit_single | 1 / calls | 1 | 188,386 | 102,619 | 188,386 | 102,619 |
| hash-set | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,061 | 16,294 | 102,061 | 16,294 |
| hash-set | retained | 100 | storage | 1 / calls | 1 | 92,671 | 8,319 | 92,671 | 8,319 |
| hash-set | retained | 100 | take_hit_single | 1 / calls | 1 | 190,854 | 105,087 | 190,854 | 105,087 |
| hash-set | retained | 100 | take_miss_single | 1 / calls | 1 | 98,134 | 12,367 | 98,134 | 12,367 |
| hash-set | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 303,108 | 217,486 | 9,472.12 | 6,796.44 |
| hash-set | retained | 100 | try_next_full | 100 / entries | 1 | 228,629 | 144,158 | 2,286.29 | 1,441.58 |
| hash-set | retained | 10,000 | all_false | 1 / calls | 1 | 195,326 | 110,868 | 195,326 | 110,868 |
| hash-set | retained | 10,000 | all_true | 1 / calls | 1 | 20,599,781 | 20,515,323 | 20,599,781 | 20,515,323 |
| hash-set | retained | 10,000 | any_false | 1 / calls | 1 | 20,609,723 | 20,525,265 | 20,609,723 | 20,525,265 |
| hash-set | retained | 10,000 | any_true | 1 / calls | 1 | 14,020,428 | 13,935,970 | 14,020,428 | 13,935,970 |
| hash-set | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 87,360,832 | 86,503,173 | 8,736.08 | 8,650.32 |
| hash-set | retained | 10,000 | clear_step32 | 32 / entries | 1 | 360,357 | 274,590 | 11,261.16 | 8,580.94 |
| hash-set | retained | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 2,126,894 | 2,042,164 | 66,465.44 | 63,817.62 |
| hash-set | retained | 10,000 | contains_hit_single | 1 / calls | 1 | 257,451 | 172,993 | 257,451 | 172,993 |
| hash-set | retained | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 1,889,272 | 1,804,542 | 59,039.75 | 56,391.94 |
| hash-set | retained | 10,000 | contains_miss_single | 1 / calls | 1 | 257,533 | 173,075 | 257,533 | 173,075 |
| hash-set | retained | 10,000 | extend_batch_duplicates1 | 1 / entries | 1 | 259,448 | 173,681 | 259,448 | 173,681 |
| hash-set | retained | 10,000 | extend_batch_duplicates16 | 16 / entries | 1 | 1,275,188 | 1,189,421 | 79,699.25 | 74,338.81 |
| hash-set | retained | 10,000 | extend_batch_duplicates32 | 32 / entries | 1 | 1,974,153 | 1,888,386 | 61,692.28 | 59,012.06 |
| hash-set | retained | 10,000 | extend_batch_duplicates4 | 4 / entries | 1 | 350,523 | 264,756 | 87,630.75 | 66,189 |
| hash-set | retained | 10,000 | extend_batch_duplicates64 | 64 / entries | 1 | 3,131,400 | 3,045,633 | 48,928.12 | 47,588.02 |
| hash-set | retained | 10,000 | extend_batch_mixed32 | 32 / entries | 1 | 3,137,865 | 3,052,098 | 98,058.28 | 95,378.06 |
| hash-set | retained | 10,000 | extend_batch_new1 | 1 / entries | 1 | 422,057 | 336,290 | 422,057 | 336,290 |
| hash-set | retained | 10,000 | extend_batch_new16 | 16 / entries | 1 | 2,437,844 | 2,352,077 | 152,365.25 | 147,004.81 |
| hash-set | retained | 10,000 | extend_batch_new32 | 32 / entries | 1 | 4,091,091 | 4,005,324 | 127,846.59 | 125,166.38 |
| hash-set | retained | 10,000 | extend_batch_new4 | 4 / entries | 1 | 1,000,791 | 915,024 | 250,197.75 | 228,756 |
| hash-set | retained | 10,000 | extend_batch_new64 | 64 / entries | 1 | 6,423,729 | 6,337,962 | 100,370.77 | 99,030.66 |
| hash-set | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,137,730 | 3,051,963 | 98,054.06 | 95,373.84 |
| hash-set | retained | 10,000 | find_hit | 1 / calls | 1 | 14,020,433 | 13,935,975 | 14,020,433 | 13,935,975 |
| hash-set | retained | 10,000 | find_miss | 1 / calls | 1 | 20,609,731 | 20,525,273 | 20,609,731 | 20,525,273 |
| hash-set | retained | 10,000 | fold_full | 10,000 / entries | 1 | 20,598,972 | 20,514,514 | 2,059.90 | 2,051.45 |
| hash-set | retained | 10,000 | for_each_full | 10,000 / entries | 1 | 20,679,055 | 20,594,597 | 2,067.91 | 2,059.46 |
| hash-set | retained | 10,000 | get_hit_single | 1 / calls | 1 | 257,495 | 173,037 | 257,495 | 173,037 |
| hash-set | retained | 10,000 | get_miss_single | 1 / calls | 1 | 257,551 | 173,093 | 257,551 | 173,093 |
| hash-set | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 259,388 | 173,621 | 259,388 | 173,621 |
| hash-set | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,094,668 | 4,009,046 | 127,958.38 | 125,282.69 |
| hash-set | retained | 10,000 | insert_new_single | 1 / calls | 1 | 422,045 | 336,278 | 422,045 | 336,278 |
| hash-set | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 421,949 | 336,182 | 421,949 | 336,182 |
| hash-set | retained | 10,000 | is_empty | 1 / calls | 1 | 93,422 | 9,083 | 93,422 | 9,083 |
| hash-set | retained | 10,000 | iter_full | 10,000 / entries | 1 | 20,748,300 | 20,663,842 | 2,074.83 | 2,066.38 |
| hash-set | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 221,986 | 137,629 | 6,937.06 | 4,300.91 |
| hash-set | retained | 10,000 | len | 1 / calls | 1 | 93,431 | 9,092 | 93,431 | 9,092 |
| hash-set | retained | 10,000 | new_empty | 1 / calls | 1 | 564,837 | 477,569 | 564,837 | 477,569 |
| hash-set | retained | 10,000 | populate | 10,000 / entry | 20 | 150,449,314 | 148,734,528 | 15,044.93 | 14,873.45 |
| hash-set | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 529,914 | 444,147 | 529,914 | 444,147 |
| hash-set | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 265,821 | 180,054 | 265,821 | 180,054 |
| hash-set | retained | 10,000 | storage | 1 / calls | 1 | 92,667 | 8,328 | 92,667 | 8,328 |
| hash-set | retained | 10,000 | take_hit_single | 1 / calls | 1 | 533,160 | 447,393 | 533,160 | 447,393 |
| hash-set | retained | 10,000 | take_miss_single | 1 / calls | 1 | 259,142 | 173,375 | 259,142 | 173,375 |
| hash-set | retained | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,137,719 | 3,051,952 | 98,053.72 | 95,373.50 |
| hash-set | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 20,648,310 | 20,563,852 | 2,064.83 | 2,056.39 |
| hash-set | retained | 100,000 | all_false | 1 / calls | 1 | 275,588 | 191,130 | 275,588 | 191,130 |
| hash-set | retained | 100,000 | all_true | 1 / calls | 1 | 115,964,980 | 115,880,522 | 115,964,980 | 115,880,522 |
| hash-set | retained | 100,000 | any_false | 1 / calls | 1 | 116,064,922 | 115,980,464 | 116,064,922 | 115,980,464 |
| hash-set | retained | 100,000 | any_true | 1 / calls | 1 | 34,195,111 | 34,110,668 | 34,195,111 | 34,110,668 |
| hash-set | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 586,201,757 | 577,796,602 | 5,862.02 | 5,777.97 |
| hash-set | retained | 100,000 | clear_step32 | 32 / entries | 1 | 692,076 | 606,309 | 21,627.38 | 18,947.16 |
| hash-set | retained | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 2,302,096 | 2,217,366 | 71,940.50 | 69,292.69 |
| hash-set | retained | 100,000 | contains_hit_single | 1 / calls | 1 | 257,727 | 173,269 | 257,727 | 173,269 |
| hash-set | retained | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 2,556,960 | 2,472,230 | 79,905 | 77,257.19 |
| hash-set | retained | 100,000 | contains_miss_single | 1 / calls | 1 | 258,361 | 173,903 | 258,361 | 173,903 |
| hash-set | retained | 100,000 | extend_batch_duplicates1 | 1 / entries | 1 | 259,592 | 173,825 | 259,592 | 173,825 |
| hash-set | retained | 100,000 | extend_batch_duplicates16 | 16 / entries | 1 | 1,760,756 | 1,674,989 | 110,047.25 | 104,686.81 |
| hash-set | retained | 100,000 | extend_batch_duplicates32 | 32 / entries | 1 | 2,627,881 | 2,542,114 | 82,121.28 | 79,441.06 |
| hash-set | retained | 100,000 | extend_batch_duplicates4 | 4 / entries | 1 | 591,699 | 505,932 | 147,924.75 | 126,483 |
| hash-set | retained | 100,000 | extend_batch_duplicates64 | 64 / entries | 1 | 4,121,544 | 4,035,777 | 64,399.12 | 63,059.02 |
| hash-set | retained | 100,000 | extend_batch_mixed32 | 32 / entries | 1 | 4,677,734 | 4,591,967 | 146,179.19 | 143,498.97 |
| hash-set | retained | 100,000 | extend_batch_new1 | 1 / entries | 1 | 422,921 | 337,154 | 422,921 | 337,154 |
| hash-set | retained | 100,000 | extend_batch_new16 | 16 / entries | 1 | 3,412,867 | 3,327,100 | 213,304.19 | 207,943.75 |
| hash-set | retained | 100,000 | extend_batch_new32 | 32 / entries | 1 | 5,601,575 | 5,515,808 | 175,049.22 | 172,369 |
| hash-set | retained | 100,000 | extend_batch_new4 | 4 / entries | 1 | 1,004,247 | 918,480 | 251,061.75 | 229,620 |
| hash-set | retained | 100,000 | extend_batch_new64 | 64 / entries | 1 | 8,073,676 | 7,987,909 | 126,151.19 | 124,811.08 |
| hash-set | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 4,677,614 | 4,591,847 | 146,175.44 | 143,495.22 |
| hash-set | retained | 100,000 | find_hit | 1 / calls | 1 | 34,195,116 | 34,110,673 | 34,195,116 | 34,110,673 |
| hash-set | retained | 100,000 | find_miss | 1 / calls | 1 | 116,064,930 | 115,980,472 | 116,064,930 | 115,980,472 |
| hash-set | retained | 100,000 | fold_full | 100,000 / entries | 1 | 115,964,171 | 115,879,713 | 1,159.64 | 1,158.80 |
| hash-set | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 116,764,254 | 116,679,796 | 1,167.64 | 1,166.80 |
| hash-set | retained | 100,000 | get_hit_single | 1 / calls | 1 | 257,771 | 173,313 | 257,771 | 173,313 |
| hash-set | retained | 100,000 | get_miss_single | 1 / calls | 1 | 258,379 | 173,921 | 258,379 | 173,921 |
| hash-set | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 259,676 | 173,909 | 259,676 | 173,909 |
| hash-set | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 5,605,171 | 5,519,549 | 175,161.59 | 172,485.91 |
| hash-set | retained | 100,000 | insert_new_single | 1 / calls | 1 | 422,909 | 337,142 | 422,909 | 337,142 |
| hash-set | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 582,621 | 496,854 | 582,621 | 496,854 |
| hash-set | retained | 100,000 | is_empty | 1 / calls | 1 | 93,422 | 9,083 | 93,422 | 9,083 |
| hash-set | retained | 100,000 | iter_full | 100,000 / entries | 1 | 117,463,499 | 117,379,041 | 1,174.63 | 1,173.79 |
| hash-set | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 389,467 | 305,110 | 12,170.84 | 9,534.69 |
| hash-set | retained | 100,000 | len | 1 / calls | 1 | 93,431 | 9,092 | 93,431 | 9,092 |
| hash-set | retained | 100,000 | new_empty | 1 / calls | 1 | 566,727 | 479,459 | 566,727 | 479,459 |
| hash-set | retained | 100,000 | populate | 100,000 / entry | 196 | 2,430,181,631 | 2,413,376,791 | 24,301.82 | 24,133.77 |
| hash-set | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 437,448 | 351,681 | 437,448 | 351,681 |
| hash-set | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 269,066 | 183,299 | 269,066 | 183,299 |
| hash-set | retained | 100,000 | storage | 1 / calls | 1 | 92,667 | 8,328 | 92,667 | 8,328 |
| hash-set | retained | 100,000 | take_hit_single | 1 / calls | 1 | 440,970 | 355,203 | 440,970 | 355,203 |
| hash-set | retained | 100,000 | take_miss_single | 1 / calls | 1 | 259,970 | 174,203 | 259,970 | 174,203 |
| hash-set | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 4,677,588 | 4,591,821 | 146,174.62 | 143,494.41 |
| hash-set | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 116,463,509 | 116,379,051 | 1,164.64 | 1,163.79 |
| hash-set | stable | 100 | all_false | 1 / calls | 1 | 190,828 | 106,255 | 190,828 | 106,255 |
| hash-set | stable | 100 | all_true | 1 / calls | 1 | 326,992 | 242,419 | 326,992 | 242,419 |
| hash-set | stable | 100 | any_false | 1 / calls | 1 | 327,034 | 242,461 | 327,034 | 242,461 |
| hash-set | stable | 100 | any_true | 1 / calls | 1 | 197,859 | 113,286 | 197,859 | 113,286 |
| hash-set | stable | 100 | clear_all_bounded | 100 / entries | 1 | 473,557 | 387,457 | 4,735.57 | 3,874.57 |
| hash-set | stable | 100 | clear_step32 | 32 / entries | 1 | 389,722 | 303,622 | 12,178.81 | 9,488.19 |
| hash-set | stable | 100 | contains_hit_batch32 | 32 / keys | 1 | 316,155 | 231,348 | 9,879.84 | 7,229.62 |
| hash-set | stable | 100 | contains_hit_single | 1 / calls | 1 | 181,143 | 96,570 | 181,143 | 96,570 |
| hash-set | stable | 100 | contains_miss_batch32 | 32 / keys | 1 | 317,307 | 232,500 | 9,915.84 | 7,265.62 |
| hash-set | stable | 100 | contains_miss_single | 1 / calls | 1 | 180,995 | 96,422 | 180,995 | 96,422 |
| hash-set | stable | 100 | extend_batch_duplicates1 | 1 / entries | 1 | 183,555 | 97,442 | 183,555 | 97,442 |
| hash-set | stable | 100 | extend_batch_duplicates16 | 16 / entries | 1 | 248,236 | 162,123 | 15,514.75 | 10,132.69 |
| hash-set | stable | 100 | extend_batch_duplicates32 | 32 / entries | 1 | 317,379 | 231,390 | 9,918.09 | 7,230.94 |
| hash-set | stable | 100 | extend_batch_duplicates4 | 4 / entries | 1 | 196,432 | 110,308 | 49,108 | 27,577 |
| hash-set | stable | 100 | extend_batch_duplicates64 | 64 / entries | 1 | 456,610 | 370,556 | 7,134.53 | 5,789.94 |
| hash-set | stable | 100 | extend_batch_mixed32 | 32 / entries | 1 | 517,443 | 431,454 | 16,170.09 | 13,482.94 |
| hash-set | stable | 100 | extend_batch_new1 | 1 / entries | 1 | 345,882 | 259,769 | 345,882 | 259,769 |
| hash-set | stable | 100 | extend_batch_new16 | 16 / entries | 1 | 447,484 | 361,371 | 27,967.75 | 22,585.69 |
| hash-set | stable | 100 | extend_batch_new32 | 32 / entries | 1 | 557,267 | 471,278 | 17,414.59 | 14,727.44 |
| hash-set | stable | 100 | extend_batch_new4 | 4 / entries | 1 | 366,028 | 279,904 | 91,507 | 69,976 |
| hash-set | stable | 100 | extend_batch_new64 | 64 / entries | 1 | 779,986 | 693,932 | 12,187.28 | 10,842.69 |
| hash-set | stable | 100 | extend_mixed32 | 32 / entries | 1 | 517,299 | 431,310 | 16,165.59 | 13,478.44 |
| hash-set | stable | 100 | find_hit | 1 / calls | 1 | 197,864 | 113,291 | 197,864 | 113,291 |
| hash-set | stable | 100 | find_miss | 1 / calls | 1 | 327,042 | 242,469 | 327,042 | 242,469 |
| hash-set | stable | 100 | fold_full | 100 / entries | 1 | 326,303 | 241,730 | 3,263.03 | 2,417.30 |
| hash-set | stable | 100 | for_each_full | 100 / entries | 1 | 327,186 | 242,613 | 3,271.86 | 2,426.13 |
| hash-set | stable | 100 | get_hit_single | 1 / calls | 1 | 181,187 | 96,614 | 181,187 | 96,614 |
| hash-set | stable | 100 | get_miss_single | 1 / calls | 1 | 181,013 | 96,440 | 181,013 | 96,440 |
| hash-set | stable | 100 | insert_existing_single | 1 / calls | 1 | 183,639 | 97,539 | 183,639 | 97,539 |
| hash-set | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 560,882 | 474,779 | 17,527.56 | 14,836.84 |
| hash-set | stable | 100 | insert_new_single | 1 / calls | 1 | 345,870 | 259,770 | 345,870 | 259,770 |
| hash-set | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 345,966 | 259,866 | 345,966 | 259,866 |
| hash-set | stable | 100 | is_empty | 1 / calls | 1 | 94,349 | 9,661 | 94,349 | 9,661 |
| hash-set | stable | 100 | iter_full | 100 / entries | 1 | 327,131 | 242,558 | 3,271.31 | 2,425.58 |
| hash-set | stable | 100 | iter_prefix32 | 32 / entries | 1 | 238,205 | 153,632 | 7,443.91 | 4,801 |
| hash-set | stable | 100 | len | 1 / calls | 1 | 94,358 | 9,670 | 94,358 | 9,670 |
| hash-set | stable | 100 | new_empty | 1 / calls | 1 | 401,082 | 313,478 | 401,082 | 313,478 |
| hash-set | stable | 100 | populate | 100 / entry | 1 | 1,215,142 | 1,129,060 | 12,151.42 | 11,290.60 |
| hash-set | stable | 100 | remove_hit_single | 1 / calls | 1 | 353,408 | 267,308 | 353,408 | 267,308 |
| hash-set | stable | 100 | remove_miss_single | 1 / calls | 1 | 187,176 | 101,076 | 187,176 | 101,076 |
| hash-set | stable | 100 | storage | 1 / calls | 1 | 93,714 | 9,026 | 93,714 | 9,026 |
| hash-set | stable | 100 | take_hit_single | 1 / calls | 1 | 357,553 | 271,453 | 357,553 | 271,453 |
| hash-set | stable | 100 | take_miss_single | 1 / calls | 1 | 183,249 | 97,149 | 183,249 | 97,149 |
| hash-set | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 517,297 | 431,308 | 16,165.53 | 13,478.38 |
| hash-set | stable | 100 | try_next_full | 100 / entries | 1 | 326,141 | 241,568 | 3,261.41 | 2,415.68 |
| hash-set | stable | 10,000 | all_false | 1 / calls | 1 | 200,659 | 116,099 | 200,659 | 116,099 |
| hash-set | stable | 10,000 | all_true | 1 / calls | 1 | 23,633,581 | 23,549,021 | 23,633,581 | 23,549,021 |
| hash-set | stable | 10,000 | any_false | 1 / calls | 1 | 23,643,523 | 23,558,963 | 23,643,523 | 23,558,963 |
| hash-set | stable | 10,000 | any_true | 1 / calls | 1 | 15,956,636 | 15,872,076 | 15,956,636 | 15,872,076 |
| hash-set | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 89,558,191 | 88,697,092 | 8,955.82 | 8,869.71 |
| hash-set | stable | 10,000 | clear_step32 | 32 / entries | 1 | 524,952 | 438,839 | 16,404.75 | 13,713.72 |
| hash-set | stable | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 556,560 | 471,608 | 17,392.50 | 14,737.75 |
| hash-set | stable | 10,000 | contains_hit_single | 1 / calls | 1 | 183,655 | 99,095 | 183,655 | 99,095 |
| hash-set | stable | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 715,454 | 630,502 | 22,357.94 | 19,703.19 |
| hash-set | stable | 10,000 | contains_miss_single | 1 / calls | 1 | 183,737 | 99,177 | 183,737 | 99,177 |
| hash-set | stable | 10,000 | extend_batch_duplicates1 | 1 / entries | 1 | 186,340 | 100,206 | 186,340 | 100,206 |
| hash-set | stable | 10,000 | extend_batch_duplicates16 | 16 / entries | 1 | 368,119 | 281,995 | 23,007.44 | 17,624.69 |
| hash-set | stable | 10,000 | extend_batch_duplicates32 | 32 / entries | 1 | 721,777 | 635,664 | 22,555.53 | 19,864.50 |
| hash-set | stable | 10,000 | extend_batch_duplicates4 | 4 / entries | 1 | 205,059 | 118,925 | 51,264.75 | 29,731.25 |
| hash-set | stable | 10,000 | extend_batch_duplicates64 | 64 / entries | 1 | 1,104,097 | 1,017,974 | 17,251.52 | 15,905.84 |
| hash-set | stable | 10,000 | extend_batch_mixed32 | 32 / entries | 1 | 2,519,029 | 2,432,916 | 78,719.66 | 76,028.62 |
| hash-set | stable | 10,000 | extend_batch_new1 | 1 / entries | 1 | 428,763 | 342,629 | 428,763 | 342,629 |
| hash-set | stable | 10,000 | extend_batch_new16 | 16 / entries | 1 | 2,249,541 | 2,163,417 | 140,596.31 | 135,213.56 |
| hash-set | stable | 10,000 | extend_batch_new32 | 32 / entries | 1 | 4,509,151 | 4,423,038 | 140,910.97 | 138,219.94 |
| hash-set | stable | 10,000 | extend_batch_new4 | 4 / entries | 1 | 1,017,196 | 931,062 | 254,299 | 232,765.50 |
| hash-set | stable | 10,000 | extend_batch_new64 | 64 / entries | 1 | 6,598,382 | 6,512,259 | 103,099.72 | 101,754.05 |
| hash-set | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 2,518,925 | 2,432,791 | 78,716.41 | 76,024.72 |
| hash-set | stable | 10,000 | find_hit | 1 / calls | 1 | 15,956,641 | 15,872,081 | 15,956,641 | 15,872,081 |
| hash-set | stable | 10,000 | find_miss | 1 / calls | 1 | 23,643,531 | 23,558,971 | 23,643,531 | 23,558,971 |
| hash-set | stable | 10,000 | fold_full | 10,000 / entries | 1 | 23,632,772 | 23,548,212 | 2,363.28 | 2,354.82 |
| hash-set | stable | 10,000 | for_each_full | 10,000 / entries | 1 | 23,712,855 | 23,628,295 | 2,371.29 | 2,362.83 |
| hash-set | stable | 10,000 | get_hit_single | 1 / calls | 1 | 183,699 | 99,139 | 183,699 | 99,139 |
| hash-set | stable | 10,000 | get_miss_single | 1 / calls | 1 | 183,755 | 99,195 | 183,755 | 99,195 |
| hash-set | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 186,249 | 100,136 | 186,249 | 100,136 |
| hash-set | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,512,724 | 4,426,760 | 141,022.62 | 138,336.25 |
| hash-set | stable | 10,000 | insert_new_single | 1 / calls | 1 | 428,720 | 342,607 | 428,720 | 342,607 |
| hash-set | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 428,624 | 342,511 | 428,624 | 342,511 |
| hash-set | stable | 10,000 | is_empty | 1 / calls | 1 | 94,465 | 9,790 | 94,465 | 9,790 |
| hash-set | stable | 10,000 | iter_full | 10,000 / entries | 1 | 23,782,100 | 23,697,540 | 2,378.21 | 2,369.75 |
| hash-set | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 227,319 | 142,860 | 7,103.72 | 4,464.38 |
| hash-set | stable | 10,000 | len | 1 / calls | 1 | 94,474 | 9,799 | 94,474 | 9,799 |
| hash-set | stable | 10,000 | new_empty | 1 / calls | 1 | 401,086 | 313,482 | 401,086 | 313,482 |
| hash-set | stable | 10,000 | populate | 10,000 / entry | 20 | 173,803,560 | 172,081,567 | 17,380.36 | 17,208.16 |
| hash-set | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 699,193 | 613,080 | 699,193 | 613,080 |
| hash-set | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 192,682 | 106,569 | 192,682 | 106,569 |
| hash-set | stable | 10,000 | storage | 1 / calls | 1 | 93,710 | 9,035 | 93,710 | 9,035 |
| hash-set | stable | 10,000 | take_hit_single | 1 / calls | 1 | 705,858 | 619,745 | 705,858 | 619,745 |
| hash-set | stable | 10,000 | take_miss_single | 1 / calls | 1 | 186,003 | 99,890 | 186,003 | 99,890 |
| hash-set | stable | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 2,518,883 | 2,432,770 | 78,715.09 | 76,024.06 |
| hash-set | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 23,682,110 | 23,597,550 | 2,368.21 | 2,359.76 |
| hash-set | stable | 100,000 | all_false | 1 / calls | 1 | 201,792 | 117,232 | 201,792 | 117,232 |
| hash-set | stable | 100,000 | all_true | 1 / calls | 1 | 122,742,206 | 122,657,646 | 122,742,206 | 122,657,646 |
| hash-set | stable | 100,000 | any_false | 1 / calls | 1 | 122,842,148 | 122,757,588 | 122,842,148 | 122,757,588 |
| hash-set | stable | 100,000 | any_true | 1 / calls | 1 | 35,498,762 | 35,414,217 | 35,498,762 | 35,414,217 |
| hash-set | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 596,862,334 | 588,423,291 | 5,968.62 | 5,884.23 |
| hash-set | stable | 100,000 | clear_step32 | 32 / entries | 1 | 858,233 | 772,120 | 26,819.78 | 24,128.75 |
| hash-set | stable | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 896,988 | 812,036 | 28,030.88 | 25,376.12 |
| hash-set | stable | 100,000 | contains_hit_single | 1 / calls | 1 | 183,931 | 99,371 | 183,931 | 99,371 |
| hash-set | stable | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 670,981 | 586,029 | 20,968.16 | 18,313.41 |
| hash-set | stable | 100,000 | contains_miss_single | 1 / calls | 1 | 184,565 | 100,005 | 184,565 | 100,005 |
| hash-set | stable | 100,000 | extend_batch_duplicates1 | 1 / entries | 1 | 186,484 | 100,350 | 186,484 | 100,350 |
| hash-set | stable | 100,000 | extend_batch_duplicates16 | 16 / entries | 1 | 380,655 | 294,531 | 23,790.94 | 18,408.19 |
| hash-set | stable | 100,000 | extend_batch_duplicates32 | 32 / entries | 1 | 664,215 | 578,102 | 20,756.72 | 18,065.69 |
| hash-set | stable | 100,000 | extend_batch_duplicates4 | 4 / entries | 1 | 208,848 | 122,714 | 52,212 | 30,678.50 |
| hash-set | stable | 100,000 | extend_batch_duplicates64 | 64 / entries | 1 | 1,391,661 | 1,305,538 | 21,744.70 | 20,399.03 |
| hash-set | stable | 100,000 | extend_batch_mixed32 | 32 / entries | 1 | 3,575,267 | 3,489,154 | 111,727.09 | 109,036.06 |
| hash-set | stable | 100,000 | extend_batch_new1 | 1 / entries | 1 | 429,627 | 343,493 | 429,627 | 343,493 |
| hash-set | stable | 100,000 | extend_batch_new16 | 16 / entries | 1 | 3,373,965 | 3,287,841 | 210,872.81 | 205,490.06 |
| hash-set | stable | 100,000 | extend_batch_new32 | 32 / entries | 1 | 5,843,973 | 5,757,860 | 182,624.16 | 179,933.12 |
| hash-set | stable | 100,000 | extend_batch_new4 | 4 / entries | 1 | 940,652 | 854,518 | 235,163 | 213,629.50 |
| hash-set | stable | 100,000 | extend_batch_new64 | 64 / entries | 1 | 8,580,421 | 8,494,298 | 134,069.08 | 132,723.41 |
| hash-set | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 3,577,050 | 3,490,916 | 111,782.81 | 109,091.12 |
| hash-set | stable | 100,000 | find_hit | 1 / calls | 1 | 35,498,767 | 35,414,222 | 35,498,767 | 35,414,222 |
| hash-set | stable | 100,000 | find_miss | 1 / calls | 1 | 122,842,156 | 122,757,596 | 122,842,156 | 122,757,596 |
| hash-set | stable | 100,000 | fold_full | 100,000 / entries | 1 | 122,741,397 | 122,656,837 | 1,227.41 | 1,226.57 |
| hash-set | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 123,541,480 | 123,456,920 | 1,235.41 | 1,234.57 |
| hash-set | stable | 100,000 | get_hit_single | 1 / calls | 1 | 183,975 | 99,415 | 183,975 | 99,415 |
| hash-set | stable | 100,000 | get_miss_single | 1 / calls | 1 | 184,583 | 100,023 | 184,583 | 100,023 |
| hash-set | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 186,537 | 100,424 | 186,537 | 100,424 |
| hash-set | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 5,849,437 | 5,763,473 | 182,794.91 | 180,108.53 |
| hash-set | stable | 100,000 | insert_new_single | 1 / calls | 1 | 429,584 | 343,471 | 429,584 | 343,471 |
| hash-set | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 429,296 | 343,183 | 429,296 | 343,183 |
| hash-set | stable | 100,000 | is_empty | 1 / calls | 1 | 94,465 | 9,790 | 94,465 | 9,790 |
| hash-set | stable | 100,000 | iter_full | 100,000 / entries | 1 | 124,240,725 | 124,156,165 | 1,242.41 | 1,241.56 |
| hash-set | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 236,542 | 152,083 | 7,391.94 | 4,752.59 |
| hash-set | stable | 100,000 | len | 1 / calls | 1 | 94,474 | 9,799 | 94,474 | 9,799 |
| hash-set | stable | 100,000 | new_empty | 1 / calls | 1 | 401,086 | 313,482 | 401,086 | 313,482 |
| hash-set | stable | 100,000 | populate | 100,000 / entry | 196 | 2,756,442,450 | 2,739,566,525 | 27,564.42 | 27,395.67 |
| hash-set | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 443,701 | 357,588 | 443,701 | 357,588 |
| hash-set | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 195,412 | 109,299 | 195,412 | 109,299 |
| hash-set | stable | 100,000 | storage | 1 / calls | 1 | 93,710 | 9,035 | 93,710 | 9,035 |
| hash-set | stable | 100,000 | take_hit_single | 1 / calls | 1 | 530,642 | 444,529 | 530,642 | 444,529 |
| hash-set | stable | 100,000 | take_miss_single | 1 / calls | 1 | 186,831 | 100,718 | 186,831 | 100,718 |
| hash-set | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 3,575,121 | 3,489,008 | 111,722.53 | 109,031.50 |
| hash-set | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 123,240,735 | 123,156,175 | 1,232.41 | 1,231.56 |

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
| hash-map | retained | 100 | extend_batch_duplicates1 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_duplicates16 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_duplicates32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_duplicates4 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_duplicates64 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_new1 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_new16 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_new32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_new4 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_new64 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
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
| hash-map | retained | 10,000 | extend_batch_duplicates1 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | extend_batch_duplicates16 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | extend_batch_duplicates32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | extend_batch_duplicates4 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | extend_batch_duplicates64 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | extend_batch_mixed32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | extend_batch_new1 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | extend_batch_new16 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | extend_batch_new32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,875,392 (4,096) |
| hash-map | retained | 10,000 | extend_batch_new4 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | retained | 10,000 | extend_batch_new64 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,887,680 (16,384) |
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
| hash-map | retained | 100,000 | extend_batch_duplicates1 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | extend_batch_duplicates16 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | extend_batch_duplicates32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | extend_batch_duplicates4 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | extend_batch_duplicates64 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | extend_batch_mixed32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,328,320 (12,288) |
| hash-map | retained | 100,000 | extend_batch_new1 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | extend_batch_new16 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,328,320 (12,288) |
| hash-map | retained | 100,000 | extend_batch_new32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,340,608 (24,576) |
| hash-map | retained | 100,000 | extend_batch_new4 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | extend_batch_new64 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,340,608 (24,576) |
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
| hash-map | stable | 100 | extend_batch_duplicates1 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_duplicates16 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_duplicates32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_duplicates4 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_duplicates64 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_new1 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_new16 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_new32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_new4 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_new64 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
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
| hash-map | stable | 10,000 | extend_batch_duplicates1 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | extend_batch_duplicates16 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | extend_batch_duplicates32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | extend_batch_duplicates4 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | extend_batch_duplicates64 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | extend_batch_mixed32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | extend_batch_new1 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | extend_batch_new16 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | extend_batch_new32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,875,392 (4,096) |
| hash-map | stable | 10,000 | extend_batch_new4 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-map | stable | 10,000 | extend_batch_new64 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,887,680 (16,384) |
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
| hash-map | stable | 100,000 | extend_batch_duplicates1 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | extend_batch_duplicates16 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | extend_batch_duplicates32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | extend_batch_duplicates4 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | extend_batch_duplicates64 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | extend_batch_mixed32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,328,320 (12,288) |
| hash-map | stable | 100,000 | extend_batch_new1 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | extend_batch_new16 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,328,320 (12,288) |
| hash-map | stable | 100,000 | extend_batch_new32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,340,608 (24,576) |
| hash-map | stable | 100,000 | extend_batch_new4 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | extend_batch_new64 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,340,608 (24,576) |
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
| hash-set | retained | 100 | extend_batch_duplicates1 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_duplicates16 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_duplicates32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_duplicates4 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_duplicates64 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_new1 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_new16 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_new32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_new4 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_new64 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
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
| hash-set | retained | 10,000 | extend_batch_duplicates1 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | extend_batch_duplicates16 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | extend_batch_duplicates32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | extend_batch_duplicates4 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | extend_batch_duplicates64 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | extend_batch_mixed32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | extend_batch_new1 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | extend_batch_new16 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | extend_batch_new32 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,875,392 (4,096) |
| hash-set | retained | 10,000 | extend_batch_new4 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | retained | 10,000 | extend_batch_new64 | 20,250,624 → 20,250,624 (0) | 65,536 → 65,536 (0) | 2,871,296 → 2,887,680 (16,384) |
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
| hash-set | retained | 100,000 | extend_batch_duplicates1 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | extend_batch_duplicates16 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | extend_batch_duplicates32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | extend_batch_duplicates4 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | extend_batch_duplicates64 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | extend_batch_mixed32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,328,320 (12,288) |
| hash-set | retained | 100,000 | extend_batch_new1 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | extend_batch_new16 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,328,320 (12,288) |
| hash-set | retained | 100,000 | extend_batch_new32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,340,608 (24,576) |
| hash-set | retained | 100,000 | extend_batch_new4 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | retained | 100,000 | extend_batch_new64 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,340,608 (24,576) |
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
| hash-set | stable | 100 | extend_batch_duplicates1 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_duplicates16 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_duplicates32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_duplicates4 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_duplicates64 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_new1 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_new16 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_new32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_new4 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_new64 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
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
| hash-set | stable | 10,000 | extend_batch_duplicates1 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | extend_batch_duplicates16 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | extend_batch_duplicates32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | extend_batch_duplicates4 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | extend_batch_duplicates64 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | extend_batch_mixed32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | extend_batch_new1 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | extend_batch_new16 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | extend_batch_new32 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,875,392 (4,096) |
| hash-set | stable | 10,000 | extend_batch_new4 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,871,296 (0) |
| hash-set | stable | 10,000 | extend_batch_new64 | 18,153,472 → 18,153,472 (0) | 3,473,408 → 3,473,408 (0) | 2,871,296 → 2,887,680 (16,384) |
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
| hash-set | stable | 100,000 | extend_batch_duplicates1 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | extend_batch_duplicates16 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | extend_batch_duplicates32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | extend_batch_duplicates4 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | extend_batch_duplicates64 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | extend_batch_mixed32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,328,320 (12,288) |
| hash-set | stable | 100,000 | extend_batch_new1 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | extend_batch_new16 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,328,320 (12,288) |
| hash-set | stable | 100,000 | extend_batch_new32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,340,608 (24,576) |
| hash-set | stable | 100,000 | extend_batch_new4 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-set | stable | 100,000 | extend_batch_new64 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,340,608 (24,576) |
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
| `HashMap::extend_batch` | hash-map/extend_batch_duplicates1, hash-map/extend_batch_duplicates16, hash-map/extend_batch_duplicates32, hash-map/extend_batch_duplicates4, hash-map/extend_batch_duplicates64, hash-map/extend_batch_mixed32, hash-map/extend_batch_new1, hash-map/extend_batch_new16, hash-map/extend_batch_new32, hash-map/extend_batch_new4, hash-map/extend_batch_new64 |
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
| `HashSet::extend_batch` | hash-set/extend_batch_duplicates1, hash-set/extend_batch_duplicates16, hash-set/extend_batch_duplicates32, hash-set/extend_batch_duplicates4, hash-set/extend_batch_duplicates64, hash-set/extend_batch_mixed32, hash-set/extend_batch_new1, hash-set/extend_batch_new16, hash-set/extend_batch_new32, hash-set/extend_batch_new4, hash-set/extend_batch_new64 |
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
- Runner: `27a437066243388fa26014b373076b03cc0c584609fd3d7e0e988316a85c550b`.
- PocketIC: `pocket-ic-server 16.0.0`; SHA-256 `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
- Toolchain: `rustc 1.101.0-nightly (7df81381d 2026-10-14) binary: rustc commit-hash: 7df81381d027710708209f36b98d11b1c88f8d2e commit-date: 2026-10-14 host: x86_64-unknown-linux-gnu release: 1.101.0-nightly LLVM version: 23.1.3`.
- Archived raw-file SHA-256: `5afcb68f175861f68541930dd6095fa8178458855d8832129a5d8e249b1cb0da` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [hash-map-retained](artifacts/hash-map-retained.wasm) | 1,107,720 | `fb2083651b72d96daabab17a611d608c5b3ef7f36ae91b83220fd5b4551c5b78` |
| [hash-map-stable](artifacts/hash-map-stable.wasm) | 1,107,773 | `33f8231b731d44f96dbc4712c544440370de96521ded2d20d25e6c3d8ce3aa90` |
| [hash-set-retained](artifacts/hash-set-retained.wasm) | 1,085,863 | `b946f94dda375912d71ebd5b80e9a1998e41aeedcc9b62a62a5d1d0bd3d210d8` |
| [hash-set-stable](artifacts/hash-set-stable.wasm) | 1,085,916 | `813522db08ecb76a88f45fc573d61a9167c1cb56556b89d52bc4913d68e699d0` |
