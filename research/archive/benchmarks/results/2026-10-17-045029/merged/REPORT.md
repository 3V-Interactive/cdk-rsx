# cdk-rsx collection API benchmark — 2026-10-17 04:52:04 UTC

Focused configuration (complete for the selected cases): 608 cases, 608 verified samples, 3,526 measured canister messages; 1 trial(s) per case. Sizes: 100, 100,000. Placements: retained, stable.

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
| map | retained | 100 | all_false_first | 1 / entries | 1 | 114,864 | 29,590 | 114,864 | 29,590 |
| map | retained | 100 | all_true_full | 100 / entries | 1 | 189,382 | 104,108 | 1,893.82 | 1,041.08 |
| map | retained | 100 | any_first | 1 / entries | 1 | 114,893 | 29,619 | 114,893 | 29,619 |
| map | retained | 100 | any_miss_full | 100 / entries | 1 | 190,303 | 105,029 | 1,903.03 | 1,050.29 |
| map | retained | 100 | clear_all_bounded1024 | 100 / entries | 1 | 1,387,050 | 1,301,276 | 13,870.50 | 13,012.76 |
| map | retained | 100 | clear_budget32 | 32 / entries | 1 | 656,637 | 570,863 | 20,519.91 | 17,839.47 |
| map | retained | 100 | collect_seek75_page32 | 25 / entries | 1 | 140,760 | 55,486 | 5,630.40 | 2,219.44 |
| map | retained | 100 | contains_key_hit | 1 / entries | 1 | 100,593 | 15,319 | 100,593 | 15,319 |
| map | retained | 100 | contains_key_miss | 1 / entries | 1 | 103,644 | 18,370 | 103,644 | 18,370 |
| map | retained | 100 | copied | 100 / entries | 1 | 4,912,860 | 4,825,187 | 49,128.60 | 48,251.87 |
| map | retained | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 4,858,761 | 4,772,987 | 48,587.61 | 47,729.87 |
| map | retained | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 124,924 | 39,650 | 4,996.96 | 1,586 |
| map | retained | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 134,643 | 49,369 | 5,385.72 | 1,974.76 |
| map | retained | 100 | edit_hit_single | 1 / entries | 1 | 212,211 | 126,437 | 212,211 | 126,437 |
| map | retained | 100 | edit_miss_single | 1 / entries | 1 | 115,181 | 29,407 | 115,181 | 29,407 |
| map | retained | 100 | extend_existing32 | 32 / entries | 1 | 1,364,103 | 1,278,329 | 42,628.22 | 39,947.78 |
| map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,372,388 | 1,286,614 | 42,887.12 | 40,206.69 |
| map | retained | 100 | extend_new32 | 32 / entries | 1 | 1,678,353 | 1,592,579 | 52,448.53 | 49,768.09 |
| map | retained | 100 | filter_map_half | 100 / entries | 1 | 2,576,958 | 2,489,285 | 25,769.58 | 24,892.85 |
| map | retained | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,523,816 | 2,438,042 | 25,238.16 | 24,380.42 |
| map | retained | 100 | find_first | 1 / entries | 1 | 114,883 | 29,609 | 114,883 | 29,609 |
| map | retained | 100 | find_last | 100 / entries | 1 | 190,039 | 104,765 | 1,900.39 | 1,047.65 |
| map | retained | 100 | find_middle | 51 / entries | 1 | 149,952 | 64,678 | 2,940.24 | 1,268.20 |
| map | retained | 100 | find_miss_full | 100 / entries | 1 | 190,186 | 104,912 | 1,901.86 | 1,049.12 |
| map | retained | 100 | first | 1 / calls | 1 | 115,383 | 30,109 | 115,383 | 30,109 |
| map | retained | 100 | fold | 100 / entries | 1 | 198,210 | 112,936 | 1,982.10 | 1,129.36 |
| map | retained | 100 | for_each | 100 / entries | 1 | 190,370 | 105,096 | 1,903.70 | 1,050.96 |
| map | retained | 100 | from_iter | 100 / entries | 1 | 4,746,872 | 4,659,212 | 47,468.72 | 46,592.12 |
| map | retained | 100 | get_hit_batch32 | 32 / entries | 1 | 333,708 | 248,434 | 10,428.38 | 7,763.56 |
| map | retained | 100 | get_hit_single | 1 / entries | 1 | 101,051 | 15,777 | 101,051 | 15,777 |
| map | retained | 100 | get_key_value_hit | 1 / entries | 1 | 100,911 | 15,637 | 100,911 | 15,637 |
| map | retained | 100 | get_key_value_miss | 1 / entries | 1 | 103,586 | 18,312 | 103,586 | 18,312 |
| map | retained | 100 | get_miss_single | 1 / entries | 1 | 103,709 | 18,435 | 103,709 | 18,435 |
| map | retained | 100 | insert_existing_single | 1 / entries | 1 | 207,834 | 122,060 | 207,834 | 122,060 |
| map | retained | 100 | insert_new_single | 1 / entries | 1 | 211,374 | 125,600 | 211,374 | 125,600 |
| map | retained | 100 | is_empty | 1 / calls | 1 | 95,442 | 10,552 | 95,442 | 10,552 |
| map | retained | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 134,810 | 49,536 | 5,392.40 | 1,981.44 |
| map | retained | 100 | iter_full | 100 / entries | 1 | 192,128 | 106,854 | 1,921.28 | 1,068.54 |
| map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 134,882 | 49,608 | 4,215.06 | 1,550.25 |
| map | retained | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 140,671 | 55,397 | 4,395.97 | 1,731.16 |
| map | retained | 100 | iter_rev_full | 100 / entries | 1 | 201,821 | 116,547 | 2,018.21 | 1,165.47 |
| map | retained | 100 | iter_rev_prefix32 | 32 / entries | 1 | 144,853 | 59,579 | 4,526.66 | 1,861.84 |
| map | retained | 100 | keys_full | 100 / entries | 1 | 159,375 | 74,101 | 1,593.75 | 741.01 |
| map | retained | 100 | keys_prefix32 | 32 / entries | 1 | 122,985 | 37,711 | 3,843.28 | 1,178.47 |
| map | retained | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 131,364 | 46,090 | 5,254.56 | 1,843.60 |
| map | retained | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 126,009 | 40,735 | 5,040.36 | 1,629.40 |
| map | retained | 100 | keys_rev_full | 100 / entries | 1 | 167,249 | 81,975 | 1,672.49 | 819.75 |
| map | retained | 100 | keys_rev_prefix32 | 32 / entries | 1 | 131,219 | 45,945 | 4,100.59 | 1,435.78 |
| map | retained | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 125,953 | 40,679 | 5,038.12 | 1,627.16 |
| map | retained | 100 | last | 1 / calls | 1 | 117,723 | 32,449 | 117,723 | 32,449 |
| map | retained | 100 | len | 1 / calls | 1 | 95,440 | 10,550 | 95,440 | 10,550 |
| map | retained | 100 | new | 1 / calls | 1 | 244,271 | 157,009 | 244,271 | 157,009 |
| map | retained | 100 | pop_first | 1 / entries | 1 | 217,804 | 132,030 | 217,804 | 132,030 |
| map | retained | 100 | pop_last | 1 / entries | 1 | 210,698 | 124,924 | 210,698 | 124,924 |
| map | retained | 100 | populate | 100 / entry | 1 | 4,741,735 | 4,656,289 | 47,417.35 | 46,562.89 |
| map | retained | 100 | put_existing_single | 1 / entries | 1 | 207,144 | 121,370 | 207,144 | 121,370 |
| map | retained | 100 | put_new_single | 1 / entries | 1 | 210,684 | 124,910 | 210,684 | 124,910 |
| map | retained | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 145,724 | 60,450 | 5,828.96 | 2,418 |
| map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 139,639 | 54,365 | 5,585.56 | 2,174.60 |
| map | retained | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 131,616 | 46,342 | 5,264.64 | 1,853.68 |
| map | retained | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 125,779 | 40,505 | 5,031.16 | 1,620.20 |
| map | retained | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 144,522 | 59,248 | 5,780.88 | 2,369.92 |
| map | retained | 100 | read_page_seek75_page32 | 25 / entries | 1 | 138,680 | 53,406 | 5,547.20 | 2,136.24 |
| map | retained | 100 | remove_hit_single | 1 / entries | 1 | 291,005 | 205,231 | 291,005 | 205,231 |
| map | retained | 100 | remove_miss_single | 1 / entries | 1 | 115,168 | 29,394 | 115,168 | 29,394 |
| map | retained | 100 | replace_hit_single | 1 / entries | 1 | 212,164 | 126,390 | 212,164 | 126,390 |
| map | retained | 100 | replace_miss_single | 1 / entries | 1 | 115,126 | 29,352 | 115,126 | 29,352 |
| map | retained | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,187,805 | 4,102,031 | 41,878.05 | 41,020.31 |
| map | retained | 100 | retain_budget32 | 32 / entries | 1 | 970,931 | 885,157 | 30,341.59 | 27,661.16 |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 128,320 | 43,046 | 4,010 | 1,345.19 |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 140,447 | 55,173 | 4,388.97 | 1,724.16 |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 127,834 | 42,560 | 3,994.81 | 1,330 |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 127,824 | 42,550 | 3,994.50 | 1,329.69 |
| map | retained | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 139,549 | 54,275 | 4,360.91 | 1,696.09 |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 139,416 | 54,142 | 4,356.75 | 1,691.94 |
| map | retained | 100 | storage | 1 / calls | 1 | 94,508 | 9,618 | 94,508 | 9,618 |
| map | retained | 100 | swap_existing_single | 1 / entries | 1 | 208,264 | 122,490 | 208,264 | 122,490 |
| map | retained | 100 | swap_new_single | 1 / entries | 1 | 211,405 | 125,631 | 211,405 | 125,631 |
| map | retained | 100 | take_entry_hit_single | 1 / entries | 1 | 291,620 | 205,846 | 291,620 | 205,846 |
| map | retained | 100 | take_entry_miss_single | 1 / entries | 1 | 115,142 | 29,368 | 115,142 | 29,368 |
| map | retained | 100 | take_hit_single | 1 / entries | 1 | 291,394 | 205,620 | 291,394 | 205,620 |
| map | retained | 100 | take_miss_single | 1 / entries | 1 | 115,151 | 29,377 | 115,151 | 29,377 |
| map | retained | 100 | try_extend_new32 | 32 / entries | 1 | 1,678,137 | 1,592,363 | 52,441.78 | 49,761.34 |
| map | retained | 100 | try_fold_full | 100 / entries | 1 | 290,276 | 205,002 | 2,902.76 | 2,050.02 |
| map | retained | 100 | try_fold_prefix32 | 32 / entries | 1 | 166,526 | 81,252 | 5,203.94 | 2,539.12 |
| map | retained | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 124,445 | 39,171 | 4,977.80 | 1,566.84 |
| map | retained | 100 | try_next_seek75_page32 | 25 / entries | 1 | 134,317 | 49,043 | 5,372.68 | 1,961.72 |
| map | retained | 100 | upsert_existing_single | 1 / entries | 1 | 212,215 | 126,441 | 212,215 | 126,441 |
| map | retained | 100 | upsert_new_single | 1 / entries | 1 | 229,946 | 144,172 | 229,946 | 144,172 |
| map | retained | 100 | values_full | 100 / entries | 1 | 191,194 | 105,920 | 1,911.94 | 1,059.20 |
| map | retained | 100 | values_prefix32 | 32 / entries | 1 | 134,288 | 49,014 | 4,196.50 | 1,531.69 |
| map | retained | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 134,170 | 48,896 | 5,366.80 | 1,955.84 |
| map | retained | 100,000 | all_false_first | 1 / entries | 1 | 193,035 | 107,761 | 193,035 | 107,761 |
| map | retained | 100,000 | all_true_full | 100,000 / entries | 1 | 95,311,805 | 95,226,531 | 953.12 | 952.27 |
| map | retained | 100,000 | any_first | 1 / entries | 1 | 193,064 | 107,790 | 193,064 | 107,790 |
| map | retained | 100,000 | any_miss_full | 100,000 / entries | 1 | 96,211,826 | 96,126,552 | 962.12 | 961.27 |
| map | retained | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 2,821,931,266 | 2,813,525,414 | 28,219.31 | 28,135.25 |
| map | retained | 100,000 | clear_budget32 | 32 / entries | 1 | 1,960,245 | 1,874,471 | 61,257.66 | 58,577.22 |
| map | retained | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 798,456 | 713,182 | 24,951.75 | 22,286.94 |
| map | retained | 100,000 | contains_key_hit | 1 / entries | 1 | 351,270 | 265,996 | 351,270 | 265,996 |
| map | retained | 100,000 | contains_key_miss | 1 / entries | 1 | 344,354 | 259,080 | 344,354 | 259,080 |
| map | retained | 100,000 | copied | 100,000 / entries | 1 | 5,040,747,797 | 5,040,660,130 | 50,407.48 | 50,406.60 |
| map | retained | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 5,609,584,091 | 5,601,178,239 | 56,095.84 | 56,011.78 |
| map | retained | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 538,233 | 452,959 | 16,819.78 | 14,154.97 |
| map | retained | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 791,434 | 706,160 | 24,732.31 | 22,067.50 |
| map | retained | 100,000 | edit_hit_single | 1 / entries | 1 | 708,512 | 622,738 | 708,512 | 622,738 |
| map | retained | 100,000 | edit_miss_single | 1 / entries | 1 | 356,078 | 270,304 | 356,078 | 270,304 |
| map | retained | 100,000 | extend_existing32 | 32 / entries | 1 | 9,063,319 | 8,977,545 | 283,228.72 | 280,548.28 |
| map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,300,648 | 2,214,874 | 71,895.25 | 69,214.81 |
| map | retained | 100,000 | extend_new32 | 32 / entries | 1 | 2,950,409 | 2,864,635 | 92,200.28 | 89,519.84 |
| map | retained | 100,000 | filter_map_half | 100,000 / entries | 1 | 2,560,767,360 | 2,560,679,693 | 25,607.67 | 25,606.80 |
| map | retained | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 3,089,821,048 | 3,081,415,196 | 30,898.21 | 30,814.15 |
| map | retained | 100,000 | find_first | 1 / entries | 1 | 193,054 | 107,780 | 193,054 | 107,780 |
| map | retained | 100,000 | find_last | 100,000 / entries | 1 | 96,111,662 | 96,026,388 | 961.12 | 960.26 |
| map | retained | 100,000 | find_middle | 50,001 / entries | 1 | 52,515,307 | 52,430,033 | 1,050.29 | 1,048.58 |
| map | retained | 100,000 | find_miss_full | 100,000 / entries | 1 | 96,111,809 | 96,026,535 | 961.12 | 960.27 |
| map | retained | 100,000 | first | 1 / calls | 1 | 193,554 | 108,280 | 193,554 | 108,280 |
| map | retained | 100,000 | fold | 100,000 / entries | 1 | 104,311,624 | 104,226,350 | 1,043.12 | 1,042.26 |
| map | retained | 100,000 | for_each | 100,000 / entries | 1 | 97,011,084 | 96,925,810 | 970.11 | 969.26 |
| map | retained | 100,000 | from_iter | 100,000 / entries | 1 | 5,041,717,096 | 5,041,629,392 | 50,417.17 | 50,416.29 |
| map | retained | 100,000 | get_hit_batch32 | 32 / entries | 1 | 4,538,999 | 4,453,870 | 141,843.72 | 139,183.44 |
| map | retained | 100,000 | get_hit_single | 1 / entries | 1 | 431,719 | 346,445 | 431,719 | 346,445 |
| map | retained | 100,000 | get_key_value_hit | 1 / entries | 1 | 431,585 | 346,311 | 431,585 | 346,311 |
| map | retained | 100,000 | get_key_value_miss | 1 / entries | 1 | 344,293 | 259,019 | 344,293 | 259,019 |
| map | retained | 100,000 | get_miss_single | 1 / entries | 1 | 344,410 | 259,136 | 344,410 | 259,136 |
| map | retained | 100,000 | insert_existing_single | 1 / entries | 1 | 707,132 | 621,358 | 707,132 | 621,358 |
| map | retained | 100,000 | insert_new_single | 1 / entries | 1 | 692,686 | 606,912 | 692,686 | 606,912 |
| map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,451 | 10,561 | 95,451 | 10,561 |
| map | retained | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 791,657 | 706,383 | 24,739.28 | 22,074.47 |
| map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 98,211,642 | 98,126,368 | 982.12 | 981.26 |
| map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 373,822 | 288,548 | 11,681.94 | 9,017.12 |
| map | retained | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 664,629 | 579,355 | 20,769.66 | 18,104.84 |
| map | retained | 100,000 | iter_rev_full | 100,000 / entries | 1 | 101,893,783 | 101,808,509 | 1,018.94 | 1,018.09 |
| map | retained | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 587,877 | 502,603 | 18,371.16 | 15,706.34 |
| map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 67,417,564 | 67,332,290 | 674.18 | 673.32 |
| map | retained | 100,000 | keys_prefix32 | 32 / entries | 1 | 282,284 | 197,010 | 8,821.38 | 6,156.56 |
| map | retained | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 578,678 | 493,404 | 18,083.69 | 15,418.88 |
| map | retained | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 539,383 | 454,109 | 16,855.72 | 14,190.91 |
| map | retained | 100,000 | keys_rev_full | 100,000 / entries | 1 | 70,012,663 | 69,927,389 | 700.13 | 699.27 |
| map | retained | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 494,464 | 409,190 | 15,452 | 12,787.19 |
| map | retained | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 539,579 | 454,305 | 16,861.84 | 14,197.03 |
| map | retained | 100,000 | last | 1 / calls | 1 | 366,332 | 281,058 | 366,332 | 281,058 |
| map | retained | 100,000 | len | 1 / calls | 1 | 95,449 | 10,559 | 95,449 | 10,559 |
| map | retained | 100,000 | new | 1 / calls | 1 | 244,326 | 157,020 | 244,326 | 157,020 |
| map | retained | 100,000 | pop_first | 1 / entries | 1 | 291,197 | 205,423 | 291,197 | 205,423 |
| map | retained | 100,000 | pop_last | 1 / entries | 1 | 536,925 | 451,151 | 536,925 | 451,151 |
| map | retained | 100,000 | populate | 100,000 / entry | 196 | 6,908,786,401 | 6,891,729,293 | 69,087.86 | 68,917.29 |
| map | retained | 100,000 | put_existing_single | 1 / entries | 1 | 706,442 | 620,668 | 706,442 | 620,668 |
| map | retained | 100,000 | put_new_single | 1 / entries | 1 | 691,996 | 606,222 | 691,996 | 606,222 |
| map | retained | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 836,858 | 751,584 | 26,151.81 | 23,487 |
| map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 796,909 | 711,635 | 24,903.41 | 22,238.59 |
| map | retained | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 579,984 | 494,710 | 18,124.50 | 15,459.69 |
| map | retained | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 539,284 | 454,010 | 16,852.62 | 14,187.81 |
| map | retained | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 836,585 | 751,311 | 26,143.28 | 23,478.47 |
| map | retained | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 795,851 | 710,577 | 24,870.34 | 22,205.53 |
| map | retained | 100,000 | remove_hit_single | 1 / entries | 1 | 545,349 | 459,575 | 545,349 | 459,575 |
| map | retained | 100,000 | remove_miss_single | 1 / entries | 1 | 356,357 | 270,583 | 356,357 | 270,583 |
| map | retained | 100,000 | replace_hit_single | 1 / entries | 1 | 708,465 | 622,691 | 708,465 | 622,691 |
| map | retained | 100,000 | replace_miss_single | 1 / entries | 1 | 356,023 | 270,249 | 356,023 | 270,249 |
| map | retained | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 5,895,888,379 | 5,887,482,527 | 58,958.88 | 58,874.83 |
| map | retained | 100,000 | retain_budget32 | 32 / entries | 1 | 2,033,865 | 1,948,091 | 63,558.28 | 60,877.84 |
| map | retained | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 492,164 | 406,890 | 15,380.12 | 12,715.31 |
| map | retained | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 665,119 | 579,845 | 20,784.97 | 18,120.16 |
| map | retained | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 491,678 | 406,404 | 15,364.94 | 12,700.12 |
| map | retained | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 491,668 | 406,394 | 15,364.62 | 12,699.81 |
| map | retained | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 663,507 | 578,233 | 20,734.59 | 18,069.78 |
| map | retained | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 664,088 | 578,814 | 20,752.75 | 18,087.94 |
| map | retained | 100,000 | storage | 1 / calls | 1 | 94,508 | 9,618 | 94,508 | 9,618 |
| map | retained | 100,000 | swap_existing_single | 1 / entries | 1 | 707,563 | 621,789 | 707,563 | 621,789 |
| map | retained | 100,000 | swap_new_single | 1 / entries | 1 | 692,718 | 606,944 | 692,718 | 606,944 |
| map | retained | 100,000 | take_entry_hit_single | 1 / entries | 1 | 626,021 | 540,247 | 626,021 | 540,247 |
| map | retained | 100,000 | take_entry_miss_single | 1 / entries | 1 | 356,830 | 271,056 | 356,830 | 271,056 |
| map | retained | 100,000 | take_hit_single | 1 / entries | 1 | 625,739 | 539,965 | 625,739 | 539,965 |
| map | retained | 100,000 | take_miss_single | 1 / entries | 1 | 356,341 | 270,567 | 356,341 | 270,567 |
| map | retained | 100,000 | try_extend_new32 | 32 / entries | 1 | 2,957,044 | 2,871,270 | 92,407.62 | 89,727.19 |
| map | retained | 100,000 | try_fold_full | 100,000 / entries | 1 | 196,011,990 | 195,926,716 | 1,960.12 | 1,959.27 |
| map | retained | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 405,466 | 320,192 | 12,670.81 | 10,006 |
| map | retained | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 537,725 | 452,451 | 16,803.91 | 14,139.09 |
| map | retained | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 791,111 | 705,837 | 24,722.22 | 22,057.41 |
| map | retained | 100,000 | upsert_existing_single | 1 / entries | 1 | 708,516 | 622,742 | 708,516 | 622,742 |
| map | retained | 100,000 | upsert_new_single | 1 / entries | 1 | 712,155 | 626,381 | 712,155 | 626,381 |
| map | retained | 100,000 | values_full | 100,000 / entries | 1 | 97,711,208 | 97,625,934 | 977.11 | 976.26 |
| map | retained | 100,000 | values_prefix32 | 32 / entries | 1 | 373,228 | 287,954 | 11,663.38 | 8,998.56 |
| map | retained | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 790,944 | 705,670 | 24,717 | 22,052.19 |
| map | stable | 100 | all_false_first | 1 / entries | 1 | 204,487 | 118,874 | 204,487 | 118,874 |
| map | stable | 100 | all_true_full | 100 / entries | 1 | 281,789 | 196,176 | 2,817.89 | 1,961.76 |
| map | stable | 100 | any_first | 1 / entries | 1 | 204,516 | 118,903 | 204,516 | 118,903 |
| map | stable | 100 | any_miss_full | 100 / entries | 1 | 282,710 | 197,097 | 2,827.10 | 1,970.97 |
| map | stable | 100 | clear_all_bounded1024 | 100 / entries | 1 | 1,523,723 | 1,437,610 | 15,237.23 | 14,376.10 |
| map | stable | 100 | clear_budget32 | 32 / entries | 1 | 860,252 | 774,139 | 26,882.88 | 24,191.84 |
| map | stable | 100 | collect_seek75_page32 | 25 / entries | 1 | 231,079 | 145,466 | 9,243.16 | 5,818.64 |
| map | stable | 100 | contains_key_hit | 1 / entries | 1 | 190,304 | 104,691 | 190,304 | 104,691 |
| map | stable | 100 | contains_key_miss | 1 / entries | 1 | 193,355 | 107,742 | 193,355 | 107,742 |
| map | stable | 100 | copied | 100 / entries | 1 | 5,374,385 | 5,286,373 | 53,743.85 | 52,863.73 |
| map | stable | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 5,325,422 | 5,239,309 | 53,254.22 | 52,393.09 |
| map | stable | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 215,419 | 129,806 | 8,616.76 | 5,192.24 |
| map | stable | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 224,962 | 139,349 | 8,998.48 | 5,573.96 |
| map | stable | 100 | edit_hit_single | 1 / entries | 1 | 381,762 | 295,649 | 381,762 | 295,649 |
| map | stable | 100 | edit_miss_single | 1 / entries | 1 | 204,814 | 118,701 | 204,814 | 118,701 |
| map | stable | 100 | extend_existing32 | 32 / entries | 1 | 1,746,520 | 1,660,407 | 54,578.75 | 51,887.72 |
| map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,754,805 | 1,668,692 | 54,837.66 | 52,146.62 |
| map | stable | 100 | extend_new32 | 32 / entries | 1 | 2,057,627 | 1,971,514 | 64,300.84 | 61,609.81 |
| map | stable | 100 | filter_map_half | 100 / entries | 1 | 2,697,482 | 2,609,470 | 26,974.82 | 26,094.70 |
| map | stable | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,647,566 | 2,561,453 | 26,475.66 | 25,614.53 |
| map | stable | 100 | find_first | 1 / entries | 1 | 204,506 | 118,893 | 204,506 | 118,893 |
| map | stable | 100 | find_last | 100 / entries | 1 | 282,446 | 196,833 | 2,824.46 | 1,968.33 |
| map | stable | 100 | find_middle | 51 / entries | 1 | 240,967 | 155,354 | 4,724.84 | 3,046.16 |
| map | stable | 100 | find_miss_full | 100 / entries | 1 | 282,593 | 196,980 | 2,825.93 | 1,969.80 |
| map | stable | 100 | first | 1 / calls | 1 | 205,006 | 119,393 | 205,006 | 119,393 |
| map | stable | 100 | fold | 100 / entries | 1 | 290,617 | 205,004 | 2,906.17 | 2,050.04 |
| map | stable | 100 | for_each | 100 / entries | 1 | 282,777 | 197,164 | 2,827.77 | 1,971.64 |
| map | stable | 100 | from_iter | 100 / entries | 1 | 5,181,858 | 5,093,859 | 51,818.58 | 50,938.59 |
| map | stable | 100 | get_hit_batch32 | 32 / entries | 1 | 667,307 | 581,694 | 20,853.34 | 18,177.94 |
| map | stable | 100 | get_hit_single | 1 / entries | 1 | 190,866 | 105,253 | 190,866 | 105,253 |
| map | stable | 100 | get_key_value_hit | 1 / entries | 1 | 190,726 | 105,113 | 190,726 | 105,113 |
| map | stable | 100 | get_key_value_miss | 1 / entries | 1 | 193,297 | 107,684 | 193,297 | 107,684 |
| map | stable | 100 | get_miss_single | 1 / entries | 1 | 193,420 | 107,807 | 193,420 | 107,807 |
| map | stable | 100 | insert_existing_single | 1 / entries | 1 | 377,281 | 291,168 | 377,281 | 291,168 |
| map | stable | 100 | insert_new_single | 1 / entries | 1 | 380,821 | 294,708 | 380,821 | 294,708 |
| map | stable | 100 | is_empty | 1 / calls | 1 | 96,312 | 11,200 | 96,312 | 11,200 |
| map | stable | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 225,129 | 139,516 | 9,005.16 | 5,580.64 |
| map | stable | 100 | iter_full | 100 / entries | 1 | 284,535 | 198,922 | 2,845.35 | 1,989.22 |
| map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 225,201 | 139,588 | 7,037.53 | 4,362.12 |
| map | stable | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 230,990 | 145,377 | 7,218.44 | 4,543.03 |
| map | stable | 100 | iter_rev_full | 100 / entries | 1 | 294,228 | 208,615 | 2,942.28 | 2,086.15 |
| map | stable | 100 | iter_rev_prefix32 | 32 / entries | 1 | 235,172 | 149,559 | 7,349.12 | 4,673.72 |
| map | stable | 100 | keys_full | 100 / entries | 1 | 252,222 | 166,609 | 2,522.22 | 1,666.09 |
| map | stable | 100 | keys_prefix32 | 32 / entries | 1 | 213,480 | 127,867 | 6,671.25 | 3,995.84 |
| map | stable | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 221,859 | 136,246 | 8,874.36 | 5,449.84 |
| map | stable | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 216,504 | 130,891 | 8,660.16 | 5,235.64 |
| map | stable | 100 | keys_rev_full | 100 / entries | 1 | 260,096 | 174,483 | 2,600.96 | 1,744.83 |
| map | stable | 100 | keys_rev_prefix32 | 32 / entries | 1 | 221,714 | 136,101 | 6,928.56 | 4,253.16 |
| map | stable | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 216,448 | 130,835 | 8,657.92 | 5,233.40 |
| map | stable | 100 | last | 1 / calls | 1 | 207,538 | 121,925 | 207,538 | 121,925 |
| map | stable | 100 | len | 1 / calls | 1 | 96,310 | 11,198 | 96,310 | 11,198 |
| map | stable | 100 | new | 1 / calls | 1 | 401,693 | 314,095 | 401,693 | 314,095 |
| map | stable | 100 | pop_first | 1 / entries | 1 | 387,448 | 301,335 | 387,448 | 301,335 |
| map | stable | 100 | pop_last | 1 / entries | 1 | 380,338 | 294,225 | 380,338 | 294,225 |
| map | stable | 100 | populate | 100 / entry | 1 | 5,246,474 | 5,160,570 | 52,464.74 | 51,605.70 |
| map | stable | 100 | put_existing_single | 1 / entries | 1 | 376,591 | 290,478 | 376,591 | 290,478 |
| map | stable | 100 | put_new_single | 1 / entries | 1 | 380,131 | 294,018 | 380,131 | 294,018 |
| map | stable | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 239,641 | 154,028 | 9,585.64 | 6,161.12 |
| map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 233,556 | 147,943 | 9,342.24 | 5,917.72 |
| map | stable | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 222,111 | 136,498 | 8,884.44 | 5,459.92 |
| map | stable | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 216,274 | 130,661 | 8,650.96 | 5,226.44 |
| map | stable | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 238,439 | 152,826 | 9,537.56 | 6,113.04 |
| map | stable | 100 | read_page_seek75_page32 | 25 / entries | 1 | 232,597 | 146,984 | 9,303.88 | 5,879.36 |
| map | stable | 100 | remove_hit_single | 1 / entries | 1 | 467,661 | 381,548 | 467,661 | 381,548 |
| map | stable | 100 | remove_miss_single | 1 / entries | 1 | 204,801 | 118,688 | 204,801 | 118,688 |
| map | stable | 100 | replace_hit_single | 1 / entries | 1 | 381,715 | 295,602 | 381,715 | 295,602 |
| map | stable | 100 | replace_miss_single | 1 / entries | 1 | 204,759 | 118,646 | 204,759 | 118,646 |
| map | stable | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,884,346 | 4,798,233 | 48,843.46 | 47,982.33 |
| map | stable | 100 | retain_budget32 | 32 / entries | 1 | 1,256,359 | 1,170,246 | 39,261.22 | 36,570.19 |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 218,815 | 133,202 | 6,837.97 | 4,162.56 |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 230,766 | 145,153 | 7,211.44 | 4,536.03 |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 218,329 | 132,716 | 6,822.78 | 4,147.38 |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 218,319 | 132,706 | 6,822.47 | 4,147.06 |
| map | stable | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 229,868 | 144,255 | 7,183.38 | 4,507.97 |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 229,735 | 144,122 | 7,179.22 | 4,503.81 |
| map | stable | 100 | storage | 1 / calls | 1 | 95,492 | 10,266 | 95,492 | 10,266 |
| map | stable | 100 | swap_existing_single | 1 / entries | 1 | 377,815 | 291,702 | 377,815 | 291,702 |
| map | stable | 100 | swap_new_single | 1 / entries | 1 | 380,852 | 294,739 | 380,852 | 294,739 |
| map | stable | 100 | take_entry_hit_single | 1 / entries | 1 | 469,294 | 383,181 | 469,294 | 383,181 |
| map | stable | 100 | take_entry_miss_single | 1 / entries | 1 | 205,009 | 118,896 | 205,009 | 118,896 |
| map | stable | 100 | take_hit_single | 1 / entries | 1 | 468,834 | 382,721 | 468,834 | 382,721 |
| map | stable | 100 | take_miss_single | 1 / entries | 1 | 204,784 | 118,671 | 204,784 | 118,671 |
| map | stable | 100 | try_extend_new32 | 32 / entries | 1 | 2,057,411 | 1,971,298 | 64,294.09 | 61,603.06 |
| map | stable | 100 | try_fold_full | 100 / entries | 1 | 382,683 | 297,070 | 3,826.83 | 2,970.70 |
| map | stable | 100 | try_fold_prefix32 | 32 / entries | 1 | 256,845 | 171,232 | 8,026.41 | 5,351 |
| map | stable | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 214,940 | 129,327 | 8,597.60 | 5,173.08 |
| map | stable | 100 | try_next_seek75_page32 | 25 / entries | 1 | 224,636 | 139,023 | 8,985.44 | 5,560.92 |
| map | stable | 100 | upsert_existing_single | 1 / entries | 1 | 381,766 | 295,653 | 381,766 | 295,653 |
| map | stable | 100 | upsert_new_single | 1 / entries | 1 | 406,449 | 320,336 | 406,449 | 320,336 |
| map | stable | 100 | values_full | 100 / entries | 1 | 283,601 | 197,988 | 2,836.01 | 1,979.88 |
| map | stable | 100 | values_prefix32 | 32 / entries | 1 | 224,607 | 138,994 | 7,018.97 | 4,343.56 |
| map | stable | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 224,489 | 138,876 | 8,979.56 | 5,555.04 |
| map | stable | 100,000 | all_false_first | 1 / entries | 1 | 206,142 | 120,529 | 206,142 | 120,529 |
| map | stable | 100,000 | all_true_full | 100,000 / entries | 1 | 98,521,600 | 98,435,987 | 985.22 | 984.36 |
| map | stable | 100,000 | any_first | 1 / entries | 1 | 206,171 | 120,558 | 206,171 | 120,558 |
| map | stable | 100,000 | any_miss_full | 100,000 / entries | 1 | 99,421,621 | 99,336,008 | 994.22 | 993.36 |
| map | stable | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 2,981,723,573 | 2,973,284,499 | 29,817.24 | 29,732.84 |
| map | stable | 100,000 | clear_budget32 | 32 / entries | 1 | 2,186,672 | 2,100,559 | 68,333.50 | 65,642.47 |
| map | stable | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 252,955 | 167,342 | 7,904.84 | 5,229.44 |
| map | stable | 100,000 | contains_key_hit | 1 / entries | 1 | 204,469 | 118,856 | 204,469 | 118,856 |
| map | stable | 100,000 | contains_key_miss | 1 / entries | 1 | 197,553 | 111,940 | 197,553 | 111,940 |
| map | stable | 100,000 | copied | 100,000 / entries | 1 | 6,062,181,344 | 6,062,093,316 | 60,621.81 | 60,620.93 |
| map | stable | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 6,207,085,623 | 6,198,646,549 | 62,070.86 | 61,986.47 |
| map | stable | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 232,996 | 147,383 | 7,281.12 | 4,605.72 |
| map | stable | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 245,933 | 160,320 | 7,685.41 | 5,010 |
| map | stable | 100,000 | edit_hit_single | 1 / entries | 1 | 641,551 | 555,438 | 641,551 | 555,438 |
| map | stable | 100,000 | edit_miss_single | 1 / entries | 1 | 209,199 | 123,086 | 209,199 | 123,086 |
| map | stable | 100,000 | extend_existing32 | 32 / entries | 1 | 8,757,352 | 8,671,239 | 273,667.25 | 270,976.22 |
| map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,714,681 | 2,628,568 | 84,833.78 | 82,142.75 |
| map | stable | 100,000 | extend_new32 | 32 / entries | 1 | 3,443,916 | 3,357,803 | 107,622.38 | 104,931.34 |
| map | stable | 100,000 | filter_map_half | 100,000 / entries | 1 | 3,069,424,849 | 3,069,336,821 | 30,694.25 | 30,693.37 |
| map | stable | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 3,162,651,380 | 3,154,212,306 | 31,626.51 | 31,542.12 |
| map | stable | 100,000 | find_first | 1 / entries | 1 | 206,161 | 120,548 | 206,161 | 120,548 |
| map | stable | 100,000 | find_last | 100,000 / entries | 1 | 99,321,457 | 99,235,844 | 993.21 | 992.36 |
| map | stable | 100,000 | find_middle | 50,001 / entries | 1 | 54,168,150 | 54,082,537 | 1,083.34 | 1,081.63 |
| map | stable | 100,000 | find_miss_full | 100,000 / entries | 1 | 99,321,604 | 99,235,991 | 993.22 | 992.36 |
| map | stable | 100,000 | first | 1 / calls | 1 | 206,661 | 121,048 | 206,661 | 121,048 |
| map | stable | 100,000 | fold | 100,000 / entries | 1 | 107,521,419 | 107,435,806 | 1,075.21 | 1,074.36 |
| map | stable | 100,000 | for_each | 100,000 / entries | 1 | 100,220,879 | 100,135,266 | 1,002.21 | 1,001.35 |
| map | stable | 100,000 | from_iter | 100,000 / entries | 1 | 6,059,332,222 | 6,059,244,168 | 60,593.32 | 60,592.44 |
| map | stable | 100,000 | get_hit_batch32 | 32 / entries | 1 | 1,624,236 | 1,538,746 | 50,757.38 | 48,085.81 |
| map | stable | 100,000 | get_hit_single | 1 / entries | 1 | 205,018 | 119,405 | 205,018 | 119,405 |
| map | stable | 100,000 | get_key_value_hit | 1 / entries | 1 | 204,888 | 119,275 | 204,888 | 119,275 |
| map | stable | 100,000 | get_key_value_miss | 1 / entries | 1 | 197,492 | 111,879 | 197,492 | 111,879 |
| map | stable | 100,000 | get_miss_single | 1 / entries | 1 | 197,605 | 111,992 | 197,605 | 111,992 |
| map | stable | 100,000 | insert_existing_single | 1 / entries | 1 | 639,842 | 553,729 | 639,842 | 553,729 |
| map | stable | 100,000 | insert_new_single | 1 / entries | 1 | 625,396 | 539,283 | 625,396 | 539,283 |
| map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,431 | 11,218 | 96,431 | 11,218 |
| map | stable | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 246,156 | 160,543 | 7,692.38 | 5,016.97 |
| map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 101,421,437 | 101,335,824 | 1,014.21 | 1,013.36 |
| map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 227,625 | 142,012 | 7,113.28 | 4,437.88 |
| map | stable | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 280,028 | 194,415 | 8,750.88 | 6,075.47 |
| map | stable | 100,000 | iter_rev_full | 100,000 / entries | 1 | 105,415,536 | 105,329,923 | 1,054.16 | 1,053.30 |
| map | stable | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 283,272 | 197,659 | 8,852.25 | 6,176.84 |
| map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 71,021,511 | 70,935,898 | 710.22 | 709.36 |
| map | stable | 100,000 | keys_prefix32 | 32 / entries | 1 | 216,263 | 130,650 | 6,758.22 | 4,082.81 |
| map | stable | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 271,908 | 186,295 | 8,497.12 | 5,821.72 |
| map | stable | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 234,150 | 148,537 | 7,317.19 | 4,641.78 |
| map | stable | 100,000 | keys_rev_full | 100,000 / entries | 1 | 73,928,568 | 73,842,955 | 739.29 | 738.43 |
| map | stable | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 270,035 | 184,422 | 8,438.59 | 5,763.19 |
| map | stable | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 234,342 | 148,729 | 7,323.19 | 4,647.78 |
| map | stable | 100,000 | last | 1 / calls | 1 | 219,343 | 133,736 | 219,343 | 133,736 |
| map | stable | 100,000 | len | 1 / calls | 1 | 96,429 | 11,216 | 96,429 | 11,216 |
| map | stable | 100,000 | new | 1 / calls | 1 | 401,973 | 314,331 | 401,973 | 314,331 |
| map | stable | 100,000 | pop_first | 1 / entries | 1 | 384,329 | 298,216 | 384,329 | 298,216 |
| map | stable | 100,000 | pop_last | 1 / entries | 1 | 470,057 | 383,944 | 470,057 | 383,944 |
| map | stable | 100,000 | populate | 100,000 / entry | 196 | 7,727,793,970 | 7,710,667,025 | 77,277.94 | 77,106.67 |
| map | stable | 100,000 | put_existing_single | 1 / entries | 1 | 639,152 | 553,039 | 639,152 | 553,039 |
| map | stable | 100,000 | put_new_single | 1 / entries | 1 | 624,706 | 538,593 | 624,706 | 538,593 |
| map | stable | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 535,060 | 449,447 | 16,720.62 | 14,045.22 |
| map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 496,640 | 411,027 | 15,520 | 12,844.59 |
| map | stable | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 272,934 | 187,321 | 8,529.19 | 5,853.78 |
| map | stable | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 234,051 | 148,438 | 7,314.09 | 4,638.69 |
| map | stable | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 533,648 | 448,035 | 16,676.50 | 14,001.09 |
| map | stable | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 495,590 | 409,977 | 15,487.19 | 12,811.78 |
| map | stable | 100,000 | remove_hit_single | 1 / entries | 1 | 478,377 | 392,264 | 478,377 | 392,264 |
| map | stable | 100,000 | remove_miss_single | 1 / entries | 1 | 209,478 | 123,365 | 209,478 | 123,365 |
| map | stable | 100,000 | replace_hit_single | 1 / entries | 1 | 641,504 | 555,391 | 641,504 | 555,391 |
| map | stable | 100,000 | replace_miss_single | 1 / entries | 1 | 209,144 | 123,031 | 209,144 | 123,031 |
| map | stable | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 6,671,252,606 | 6,662,813,532 | 66,712.53 | 66,628.14 |
| map | stable | 100,000 | retain_budget32 | 32 / entries | 1 | 2,393,011 | 2,306,898 | 74,781.59 | 72,090.56 |
| map | stable | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 267,747 | 182,134 | 8,367.09 | 5,691.69 |
| map | stable | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 280,526 | 194,913 | 8,766.44 | 6,091.03 |
| map | stable | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 267,261 | 181,648 | 8,351.91 | 5,676.50 |
| map | stable | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 267,251 | 181,638 | 8,351.59 | 5,676.19 |
| map | stable | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 278,906 | 193,293 | 8,715.81 | 6,040.41 |
| map | stable | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 279,495 | 193,882 | 8,734.22 | 6,058.81 |
| map | stable | 100,000 | storage | 1 / calls | 1 | 95,488 | 10,275 | 95,488 | 10,275 |
| map | stable | 100,000 | swap_existing_single | 1 / entries | 1 | 640,377 | 554,264 | 640,377 | 554,264 |
| map | stable | 100,000 | swap_new_single | 1 / entries | 1 | 625,428 | 539,315 | 625,428 | 539,315 |
| map | stable | 100,000 | take_entry_hit_single | 1 / entries | 1 | 479,153 | 393,040 | 479,153 | 393,040 |
| map | stable | 100,000 | take_entry_miss_single | 1 / entries | 1 | 209,951 | 123,838 | 209,951 | 123,838 |
| map | stable | 100,000 | take_hit_single | 1 / entries | 1 | 478,871 | 392,758 | 478,871 | 392,758 |
| map | stable | 100,000 | take_miss_single | 1 / entries | 1 | 209,462 | 123,349 | 209,462 | 123,349 |
| map | stable | 100,000 | try_extend_new32 | 32 / entries | 1 | 3,450,326 | 3,364,213 | 107,822.69 | 105,131.66 |
| map | stable | 100,000 | try_fold_full | 100,000 / entries | 1 | 199,221,785 | 199,136,172 | 1,992.22 | 1,991.36 |
| map | stable | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 259,269 | 173,656 | 8,102.16 | 5,426.75 |
| map | stable | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 232,488 | 146,875 | 7,265.25 | 4,589.84 |
| map | stable | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 245,610 | 159,997 | 7,675.31 | 4,999.91 |
| map | stable | 100,000 | upsert_existing_single | 1 / entries | 1 | 641,555 | 555,442 | 641,555 | 555,442 |
| map | stable | 100,000 | upsert_new_single | 1 / entries | 1 | 815,634 | 729,521 | 815,634 | 729,521 |
| map | stable | 100,000 | values_full | 100,000 / entries | 1 | 100,921,003 | 100,835,390 | 1,009.21 | 1,008.35 |
| map | stable | 100,000 | values_prefix32 | 32 / entries | 1 | 227,031 | 141,418 | 7,094.72 | 4,419.31 |
| map | stable | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 245,443 | 159,830 | 7,670.09 | 4,994.69 |
| set | retained | 100 | all-false-first | 1 / keys | 1 | 110,120 | 24,846 | 110,120 | 24,846 |
| set | retained | 100 | all-true-full | 100 / keys | 1 | 162,494 | 77,220 | 1,624.94 | 772.20 |
| set | retained | 100 | any-first | 1 / keys | 1 | 110,102 | 24,828 | 110,102 | 24,828 |
| set | retained | 100 | any-miss | 100 / keys | 1 | 162,474 | 77,200 | 1,624.74 | 772 |
| set | retained | 100 | clear-full-bounded | 100 / keys | 1 | 1,111,193 | 1,025,419 | 11,111.93 | 10,254.19 |
| set | retained | 100 | clear-prefix-32 | 32 / keys | 1 | 573,727 | 487,953 | 17,928.97 | 15,248.53 |
| set | retained | 100 | clear-zero | 1 / call | 1 | 91,883 | 6,493 | 91,883 | 6,493 |
| set | retained | 100 | contains-hit-32 | 32 / keys | 1 | 294,631 | 209,388 | 9,207.22 | 6,543.38 |
| set | retained | 100 | contains-miss-32 | 32 / keys | 1 | 382,867 | 297,624 | 11,964.59 | 9,300.75 |
| set | retained | 100 | copied-full | 100 / keys | 1 | 4,981,185 | 4,893,539 | 49,811.85 | 48,935.39 |
| set | retained | 100 | copy-into-full-bounded | 100 / keys | 1 | 4,813,487 | 4,727,724 | 48,134.87 | 47,277.24 |
| set | retained | 100 | difference-half-overlap | 100 / keys | 1 | 2,626,904 | 2,539,144 | 26,269.04 | 25,391.44 |
| set | retained | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 2,995,487 | 2,909,713 | 29,954.87 | 29,097.13 |
| set | retained | 100 | extend-existing-32 | 32 / keys | 1 | 1,376,802 | 1,291,173 | 43,025.06 | 40,349.16 |
| set | retained | 100 | extend-new-32 | 32 / keys | 1 | 1,829,543 | 1,743,914 | 57,173.22 | 54,497.31 |
| set | retained | 100 | find-first | 1 / keys | 1 | 110,068 | 24,794 | 110,068 | 24,794 |
| set | retained | 100 | find-last | 100 / keys | 1 | 162,155 | 76,881 | 1,621.55 | 768.81 |
| set | retained | 100 | find-miss | 100 / keys | 1 | 162,243 | 76,969 | 1,622.43 | 769.69 |
| set | retained | 100 | first | 1 / call | 1 | 110,469 | 25,195 | 110,469 | 25,195 |
| set | retained | 100 | fold-full | 100 / keys | 1 | 161,478 | 76,204 | 1,614.78 | 762.04 |
| set | retained | 100 | for-each-full | 100 / keys | 1 | 162,169 | 76,895 | 1,621.69 | 768.95 |
| set | retained | 100 | from-iter-full | 100 / keys | 1 | 4,797,321 | 4,709,648 | 47,973.21 | 47,096.48 |
| set | retained | 100 | get-hit-32 | 32 / keys | 1 | 294,440 | 209,197 | 9,201.25 | 6,537.41 |
| set | retained | 100 | get-miss-32 | 32 / keys | 1 | 382,260 | 297,017 | 11,945.62 | 9,281.78 |
| set | retained | 100 | insert-existing-32 | 32 / keys | 1 | 1,358,844 | 1,273,101 | 42,463.88 | 39,784.41 |
| set | retained | 100 | insert-new-32 | 32 / keys | 1 | 1,811,862 | 1,726,119 | 56,620.69 | 53,941.22 |
| set | retained | 100 | insert-new-one | 1 / keys | 1 | 213,169 | 127,395 | 213,169 | 127,395 |
| set | retained | 100 | intersection-half-overlap | 100 / keys | 1 | 2,638,218 | 2,550,458 | 26,382.18 | 25,504.58 |
| set | retained | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 2,943,427 | 2,857,653 | 29,434.27 | 28,576.53 |
| set | retained | 100 | is-empty | 1 / call | 1 | 95,307 | 10,417 | 95,307 | 10,417 |
| set | retained | 100 | iter-from-75pct-32 | 25 / keys | 1 | 120,882 | 35,608 | 4,835.28 | 1,424.32 |
| set | retained | 100 | iter-full | 100 / keys | 1 | 163,355 | 78,081 | 1,633.55 | 780.81 |
| set | retained | 100 | iter-prefix-32 | 32 / keys | 1 | 124,010 | 38,736 | 3,875.31 | 1,210.50 |
| set | retained | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 131,509 | 46,235 | 4,109.66 | 1,444.84 |
| set | retained | 100 | iter-reverse-full | 100 / keys | 1 | 170,160 | 84,886 | 1,701.60 | 848.86 |
| set | retained | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 126,604 | 41,330 | 3,956.38 | 1,291.56 |
| set | retained | 100 | last | 1 / call | 1 | 114,251 | 28,977 | 114,251 | 28,977 |
| set | retained | 100 | len | 1 / call | 1 | 95,316 | 10,426 | 95,316 | 10,426 |
| set | retained | 100 | new-empty | 1 / call | 1 | 255,898 | 168,623 | 255,898 | 168,623 |
| set | retained | 100 | pop-first-32 | 32 / keys | 1 | 2,330,502 | 2,244,728 | 72,828.19 | 70,147.75 |
| set | retained | 100 | pop-last-32 | 32 / keys | 1 | 2,330,855 | 2,245,081 | 72,839.22 | 70,158.78 |
| set | retained | 100 | populate | 100 / entry | 1 | 4,541,992 | 4,456,416 | 45,419.92 | 44,564.16 |
| set | retained | 100 | range-empty | 1 / call | 1 | 110,117 | 24,843 | 110,117 | 24,843 |
| set | retained | 100 | range-middle-32 | 32 / keys | 1 | 135,896 | 50,622 | 4,246.75 | 1,581.94 |
| set | retained | 100 | range-reverse-middle-32 | 32 / keys | 1 | 141,773 | 56,499 | 4,430.41 | 1,765.59 |
| set | retained | 100 | read-page-middle-32 | 32 / keys | 1 | 135,460 | 50,186 | 4,233.12 | 1,568.31 |
| set | retained | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 141,987 | 56,713 | 4,437.09 | 1,772.28 |
| set | retained | 100 | read-page-zero | 1 / call | 1 | 91,113 | 6,223 | 91,113 | 6,223 |
| set | retained | 100 | remove-miss-32 | 32 / keys | 1 | 708,167 | 622,424 | 22,130.22 | 19,450.75 |
| set | retained | 100 | remove-present-32 | 32 / keys | 1 | 2,322,604 | 2,236,861 | 72,581.38 | 69,901.91 |
| set | retained | 100 | retain-even-full-bounded | 100 / keys | 1 | 3,496,441 | 3,410,667 | 34,964.41 | 34,106.67 |
| set | retained | 100 | take-miss-32 | 32 / keys | 1 | 707,641 | 621,898 | 22,113.78 | 19,434.31 |
| set | retained | 100 | take-present-32 | 32 / keys | 1 | 2,331,206 | 2,245,463 | 72,850.19 | 70,170.72 |
| set | retained | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,376,638 | 1,291,009 | 43,019.94 | 40,344.03 |
| set | retained | 100 | try-extend-new-32 | 32 / keys | 1 | 1,829,379 | 1,743,750 | 57,168.09 | 54,492.19 |
| set | retained | 100 | try-fold-full | 100 / keys | 1 | 239,431 | 154,157 | 2,394.31 | 1,541.57 |
| set | retained | 100 | try-next-prefix-32 | 32 / keys | 1 | 123,207 | 37,933 | 3,850.22 | 1,185.41 |
| set | retained | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 125,667 | 40,393 | 3,927.09 | 1,262.28 |
| set | retained | 100 | union-half-overlap | 100 / keys | 1 | 7,434,803 | 7,347,043 | 74,348.03 | 73,470.43 |
| set | retained | 100 | union-half-overlap-bounded | 200 / keys | 2 | 9,283,388 | 9,111,840 | 46,416.94 | 45,559.20 |
| set | retained | 100,000 | all-false-first | 1 / keys | 1 | 194,338 | 109,064 | 194,338 | 109,064 |
| set | retained | 100,000 | all-true-full | 100,000 / keys | 1 | 65,575,918 | 65,490,644 | 655.76 | 654.91 |
| set | retained | 100,000 | any-first | 1 / keys | 1 | 194,320 | 109,046 | 194,320 | 109,046 |
| set | retained | 100,000 | any-miss | 100,000 / keys | 1 | 65,575,898 | 65,490,624 | 655.76 | 654.91 |
| set | retained | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 2,070,324,930 | 2,061,919,089 | 20,703.25 | 20,619.19 |
| set | retained | 100,000 | clear-prefix-32 | 32 / keys | 1 | 1,202,830 | 1,117,056 | 37,588.44 | 34,908 |
| set | retained | 100,000 | clear-zero | 1 / call | 1 | 92,003 | 6,613 | 92,003 | 6,613 |
| set | retained | 100,000 | contains-hit-32 | 32 / keys | 1 | 537,452 | 452,323 | 16,795.38 | 14,135.09 |
| set | retained | 100,000 | contains-miss-32 | 32 / keys | 1 | 763,472 | 678,343 | 23,858.50 | 21,198.22 |
| set | retained | 100,000 | copied-full | 100,000 / keys | 1 | 5,156,412,186 | 5,156,324,530 | 51,564.12 | 51,563.25 |
| set | retained | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 5,357,979,770 | 5,349,573,929 | 53,579.80 | 53,495.74 |
| set | retained | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 2,606,646,398 | 2,606,558,638 | 26,066.46 | 26,065.59 |
| set | retained | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 3,517,454,210 | 3,509,048,358 | 35,174.54 | 35,090.48 |
| set | retained | 100,000 | extend-existing-32 | 32 / keys | 1 | 2,089,574 | 2,003,800 | 65,299.19 | 62,618.75 |
| set | retained | 100,000 | extend-new-32 | 32 / keys | 1 | 2,440,890 | 2,355,116 | 76,277.81 | 73,597.38 |
| set | retained | 100,000 | find-first | 1 / keys | 1 | 194,286 | 109,012 | 194,286 | 109,012 |
| set | retained | 100,000 | find-last | 100,000 / keys | 1 | 65,375,779 | 65,290,505 | 653.76 | 652.91 |
| set | retained | 100,000 | find-miss | 100,000 / keys | 1 | 65,375,867 | 65,290,593 | 653.76 | 652.91 |
| set | retained | 100,000 | first | 1 / call | 1 | 194,687 | 109,413 | 194,687 | 109,413 |
| set | retained | 100,000 | fold-full | 100,000 / keys | 1 | 65,275,082 | 65,189,808 | 652.75 | 651.90 |
| set | retained | 100,000 | for-each-full | 100,000 / keys | 1 | 65,875,173 | 65,789,899 | 658.75 | 657.90 |
| set | retained | 100,000 | from-iter-full | 100,000 / keys | 1 | 4,995,045,663 | 4,994,957,990 | 49,950.46 | 49,949.58 |
| set | retained | 100,000 | get-hit-32 | 32 / keys | 1 | 537,645 | 452,516 | 16,801.41 | 14,141.12 |
| set | retained | 100,000 | get-miss-32 | 32 / keys | 1 | 763,249 | 678,120 | 23,851.53 | 21,191.25 |
| set | retained | 100,000 | insert-existing-32 | 32 / keys | 1 | 2,094,743 | 2,009,114 | 65,460.72 | 62,784.81 |
| set | retained | 100,000 | insert-new-32 | 32 / keys | 1 | 2,432,450 | 2,346,821 | 76,014.06 | 73,338.16 |
| set | retained | 100,000 | insert-new-one | 1 / keys | 1 | 545,472 | 459,698 | 545,472 | 459,698 |
| set | retained | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 2,606,246,132 | 2,606,158,372 | 26,062.46 | 26,061.58 |
| set | retained | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 3,556,039,298 | 3,547,633,446 | 35,560.39 | 35,476.33 |
| set | retained | 100,000 | is-empty | 1 / call | 1 | 95,427 | 10,537 | 95,427 | 10,537 |
| set | retained | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 532,928 | 447,654 | 16,654 | 13,989.19 |
| set | retained | 100,000 | iter-full | 100,000 / keys | 1 | 66,475,759 | 66,390,485 | 664.76 | 663.90 |
| set | retained | 100,000 | iter-prefix-32 | 32 / keys | 1 | 368,946 | 283,672 | 11,529.56 | 8,864.75 |
| set | retained | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 498,912 | 413,638 | 15,591 | 12,926.19 |
| set | retained | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 69,653,023 | 69,567,749 | 696.53 | 695.68 |
| set | retained | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 501,826 | 416,552 | 15,682.06 | 13,017.25 |
| set | retained | 100,000 | last | 1 / call | 1 | 402,837 | 317,563 | 402,837 | 317,563 |
| set | retained | 100,000 | len | 1 / call | 1 | 95,436 | 10,546 | 95,436 | 10,546 |
| set | retained | 100,000 | new-empty | 1 / call | 1 | 255,898 | 168,623 | 255,898 | 168,623 |
| set | retained | 100,000 | pop-first-32 | 32 / keys | 1 | 2,787,518 | 2,701,744 | 87,109.94 | 84,429.50 |
| set | retained | 100,000 | pop-last-32 | 32 / keys | 1 | 3,292,014 | 3,206,240 | 102,875.44 | 100,195 |
| set | retained | 100,000 | populate | 100,000 / entry | 196 | 6,056,452,371 | 6,039,653,559 | 60,564.52 | 60,396.54 |
| set | retained | 100,000 | range-empty | 1 / call | 1 | 355,705 | 270,431 | 355,705 | 270,431 |
| set | retained | 100,000 | range-middle-32 | 32 / keys | 1 | 539,923 | 454,649 | 16,872.59 | 14,207.78 |
| set | retained | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 587,988 | 502,714 | 18,374.62 | 15,709.81 |
| set | retained | 100,000 | read-page-middle-32 | 32 / keys | 1 | 539,459 | 454,185 | 16,858.09 | 14,193.28 |
| set | retained | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 587,607 | 502,333 | 18,362.72 | 15,697.91 |
| set | retained | 100,000 | read-page-zero | 1 / call | 1 | 91,113 | 6,223 | 91,113 | 6,223 |
| set | retained | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,221,732 | 1,136,103 | 38,179.12 | 35,503.22 |
| set | retained | 100,000 | remove-present-32 | 32 / keys | 1 | 2,792,279 | 2,706,650 | 87,258.72 | 84,582.81 |
| set | retained | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 5,119,710,698 | 5,111,304,857 | 51,197.11 | 51,113.05 |
| set | retained | 100,000 | take-miss-32 | 32 / keys | 1 | 1,221,302 | 1,135,673 | 38,165.69 | 35,489.78 |
| set | retained | 100,000 | take-present-32 | 32 / keys | 1 | 2,800,865 | 2,715,236 | 87,527.03 | 84,851.12 |
| set | retained | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 2,133,017 | 2,047,243 | 66,656.78 | 63,976.34 |
| set | retained | 100,000 | try-extend-new-32 | 32 / keys | 1 | 2,456,449 | 2,370,675 | 76,764.03 | 74,083.59 |
| set | retained | 100,000 | try-fold-full | 100,000 / keys | 1 | 142,775,535 | 142,690,261 | 1,427.76 | 1,426.90 |
| set | retained | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 368,143 | 282,869 | 11,504.47 | 8,839.66 |
| set | retained | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 500,667 | 415,393 | 15,645.84 | 12,981.03 |
| set | retained | 100,000 | union-half-overlap | 100,000 / keys | 1 | 7,706,484,875 | 7,706,397,115 | 77,064.85 | 77,063.97 |
| set | retained | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 9,811,881,415 | 9,795,069,711 | 49,059.41 | 48,975.35 |
| set | stable | 100 | all-false-first | 1 / keys | 1 | 199,661 | 114,048 | 199,661 | 114,048 |
| set | stable | 100 | all-true-full | 100 / keys | 1 | 255,171 | 169,558 | 2,551.71 | 1,695.58 |
| set | stable | 100 | any-first | 1 / keys | 1 | 199,643 | 114,030 | 199,643 | 114,030 |
| set | stable | 100 | any-miss | 100 / keys | 1 | 255,151 | 169,538 | 2,551.51 | 1,695.38 |
| set | stable | 100 | clear-full-bounded | 100 / keys | 1 | 1,357,292 | 1,271,179 | 13,572.92 | 12,711.79 |
| set | stable | 100 | clear-prefix-32 | 32 / keys | 1 | 785,083 | 698,970 | 24,533.84 | 21,842.81 |
| set | stable | 100 | clear-zero | 1 / call | 1 | 172,826 | 87,214 | 172,826 | 87,214 |
| set | stable | 100 | contains-hit-32 | 32 / keys | 1 | 603,925 | 518,332 | 18,872.66 | 16,197.88 |
| set | stable | 100 | contains-miss-32 | 32 / keys | 1 | 692,161 | 606,568 | 21,630.03 | 18,955.25 |
| set | stable | 100 | copied-full | 100 / keys | 1 | 5,456,770 | 5,368,763 | 54,567.70 | 53,687.63 |
| set | stable | 100 | copy-into-full-bounded | 100 / keys | 1 | 5,300,022 | 5,213,909 | 53,000.22 | 52,139.09 |
| set | stable | 100 | difference-half-overlap | 100 / keys | 1 | 2,939,805 | 2,851,684 | 29,398.05 | 28,516.84 |
| set | stable | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 4,012,741 | 3,926,628 | 40,127.41 | 39,266.28 |
| set | stable | 100 | extend-existing-32 | 32 / keys | 1 | 1,762,217 | 1,676,238 | 55,069.28 | 52,382.44 |
| set | stable | 100 | extend-new-32 | 32 / keys | 1 | 2,053,015 | 1,967,036 | 64,156.72 | 61,469.88 |
| set | stable | 100 | find-first | 1 / keys | 1 | 199,609 | 113,996 | 199,609 | 113,996 |
| set | stable | 100 | find-last | 100 / keys | 1 | 254,832 | 169,219 | 2,548.32 | 1,692.19 |
| set | stable | 100 | find-miss | 100 / keys | 1 | 254,920 | 169,307 | 2,549.20 | 1,693.07 |
| set | stable | 100 | first | 1 / call | 1 | 200,010 | 114,397 | 200,010 | 114,397 |
| set | stable | 100 | fold-full | 100 / keys | 1 | 254,155 | 168,542 | 2,541.55 | 1,685.42 |
| set | stable | 100 | for-each-full | 100 / keys | 1 | 254,846 | 169,233 | 2,548.46 | 1,692.33 |
| set | stable | 100 | from-iter-full | 100 / keys | 1 | 5,261,757 | 5,173,745 | 52,617.57 | 51,737.45 |
| set | stable | 100 | get-hit-32 | 32 / keys | 1 | 603,734 | 518,141 | 18,866.69 | 16,191.91 |
| set | stable | 100 | get-miss-32 | 32 / keys | 1 | 691,554 | 605,961 | 21,611.06 | 18,936.28 |
| set | stable | 100 | insert-existing-32 | 32 / keys | 1 | 1,744,259 | 1,658,166 | 54,508.09 | 51,817.69 |
| set | stable | 100 | insert-new-32 | 32 / keys | 1 | 2,035,334 | 1,949,241 | 63,604.19 | 60,913.78 |
| set | stable | 100 | insert-new-one | 1 / keys | 1 | 382,709 | 296,596 | 382,709 | 296,596 |
| set | stable | 100 | intersection-half-overlap | 100 / keys | 1 | 2,951,119 | 2,862,998 | 29,511.19 | 28,629.98 |
| set | stable | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 3,960,289 | 3,874,176 | 39,602.89 | 38,741.76 |
| set | stable | 100 | is-empty | 1 / call | 1 | 96,130 | 11,018 | 96,130 | 11,018 |
| set | stable | 100 | iter-from-75pct-32 | 25 / keys | 1 | 211,207 | 125,594 | 8,448.28 | 5,023.76 |
| set | stable | 100 | iter-full | 100 / keys | 1 | 256,032 | 170,419 | 2,560.32 | 1,704.19 |
| set | stable | 100 | iter-prefix-32 | 32 / keys | 1 | 214,335 | 128,722 | 6,697.97 | 4,022.56 |
| set | stable | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 221,834 | 136,221 | 6,932.31 | 4,256.91 |
| set | stable | 100 | iter-reverse-full | 100 / keys | 1 | 262,837 | 177,224 | 2,628.37 | 1,772.24 |
| set | stable | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 216,929 | 131,316 | 6,779.03 | 4,103.62 |
| set | stable | 100 | last | 1 / call | 1 | 203,792 | 118,179 | 203,792 | 118,179 |
| set | stable | 100 | len | 1 / call | 1 | 96,139 | 11,027 | 96,139 | 11,027 |
| set | stable | 100 | new-empty | 1 / call | 1 | 410,512 | 323,015 | 410,512 | 323,015 |
| set | stable | 100 | pop-first-32 | 32 / keys | 1 | 2,810,672 | 2,724,559 | 87,833.50 | 85,142.47 |
| set | stable | 100 | pop-last-32 | 32 / keys | 1 | 2,808,970 | 2,722,857 | 87,780.31 | 85,089.28 |
| set | stable | 100 | populate | 100 / entry | 1 | 5,176,893 | 5,090,967 | 51,768.93 | 50,909.67 |
| set | stable | 100 | range-empty | 1 / call | 1 | 199,658 | 114,045 | 199,658 | 114,045 |
| set | stable | 100 | range-middle-32 | 32 / keys | 1 | 227,005 | 141,392 | 7,093.91 | 4,418.50 |
| set | stable | 100 | range-reverse-middle-32 | 32 / keys | 1 | 232,878 | 147,265 | 7,277.44 | 4,602.03 |
| set | stable | 100 | read-page-middle-32 | 32 / keys | 1 | 226,565 | 140,952 | 7,080.16 | 4,404.75 |
| set | stable | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 233,092 | 147,479 | 7,284.12 | 4,608.72 |
| set | stable | 100 | read-page-zero | 1 / call | 1 | 91,936 | 6,824 | 91,936 | 6,824 |
| set | stable | 100 | remove-miss-32 | 32 / keys | 1 | 1,016,558 | 930,465 | 31,767.44 | 29,077.03 |
| set | stable | 100 | remove-present-32 | 32 / keys | 1 | 2,802,796 | 2,716,703 | 87,587.38 | 84,896.97 |
| set | stable | 100 | retain-even-full-bounded | 100 / keys | 1 | 4,141,112 | 4,054,999 | 41,411.12 | 40,549.99 |
| set | stable | 100 | take-miss-32 | 32 / keys | 1 | 1,016,032 | 929,939 | 31,751 | 29,060.59 |
| set | stable | 100 | take-present-32 | 32 / keys | 1 | 2,811,398 | 2,725,305 | 87,856.19 | 85,165.78 |
| set | stable | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,762,042 | 1,676,063 | 55,063.81 | 52,376.97 |
| set | stable | 100 | try-extend-new-32 | 32 / keys | 1 | 2,052,840 | 1,966,861 | 64,151.25 | 61,464.41 |
| set | stable | 100 | try-fold-full | 100 / keys | 1 | 332,108 | 246,495 | 3,321.08 | 2,464.95 |
| set | stable | 100 | try-next-prefix-32 | 32 / keys | 1 | 213,532 | 127,919 | 6,672.88 | 3,997.47 |
| set | stable | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 215,992 | 130,379 | 6,749.75 | 4,074.34 |
| set | stable | 100 | union-half-overlap | 100 / keys | 1 | 8,450,831 | 8,362,710 | 84,508.31 | 83,627.10 |
| set | stable | 100 | union-half-overlap-bounded | 200 / keys | 2 | 10,662,322 | 10,490,096 | 53,311.61 | 52,450.48 |
| set | stable | 100,000 | all-false-first | 1 / keys | 1 | 207,601 | 121,988 | 207,601 | 121,988 |
| set | stable | 100,000 | all-true-full | 100,000 / keys | 1 | 69,145,437 | 69,059,824 | 691.45 | 690.60 |
| set | stable | 100,000 | any-first | 1 / keys | 1 | 207,583 | 121,970 | 207,583 | 121,970 |
| set | stable | 100,000 | any-miss | 100,000 / keys | 1 | 69,145,417 | 69,059,804 | 691.45 | 690.60 |
| set | stable | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 2,245,522,213 | 2,237,083,139 | 22,455.22 | 22,370.83 |
| set | stable | 100,000 | clear-prefix-32 | 32 / keys | 1 | 1,410,426 | 1,324,313 | 44,075.81 | 41,384.78 |
| set | stable | 100,000 | clear-zero | 1 / call | 1 | 172,946 | 87,334 | 172,946 | 87,334 |
| set | stable | 100,000 | contains-hit-32 | 32 / keys | 1 | 1,038,334 | 952,855 | 32,447.94 | 29,776.72 |
| set | stable | 100,000 | contains-miss-32 | 32 / keys | 1 | 1,184,354 | 1,098,875 | 37,011.06 | 34,339.84 |
| set | stable | 100,000 | copied-full | 100,000 / keys | 1 | 6,203,361,942 | 6,203,273,925 | 62,033.62 | 62,032.74 |
| set | stable | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 6,148,804,243 | 6,140,365,169 | 61,488.04 | 61,403.65 |
| set | stable | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 3,130,674,148 | 3,130,586,027 | 31,306.74 | 31,305.86 |
| set | stable | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 4,835,500,899 | 4,827,061,825 | 48,355.01 | 48,270.62 |
| set | stable | 100,000 | extend-existing-32 | 32 / keys | 1 | 2,586,583 | 2,500,470 | 80,830.72 | 78,139.69 |
| set | stable | 100,000 | extend-new-32 | 32 / keys | 1 | 2,940,188 | 2,854,075 | 91,880.88 | 89,189.84 |
| set | stable | 100,000 | find-first | 1 / keys | 1 | 207,549 | 121,936 | 207,549 | 121,936 |
| set | stable | 100,000 | find-last | 100,000 / keys | 1 | 68,945,298 | 68,859,685 | 689.45 | 688.60 |
| set | stable | 100,000 | find-miss | 100,000 / keys | 1 | 68,945,386 | 68,859,773 | 689.45 | 688.60 |
| set | stable | 100,000 | first | 1 / call | 1 | 207,950 | 122,337 | 207,950 | 122,337 |
| set | stable | 100,000 | fold-full | 100,000 / keys | 1 | 68,844,601 | 68,758,988 | 688.45 | 687.59 |
| set | stable | 100,000 | for-each-full | 100,000 / keys | 1 | 69,444,692 | 69,359,079 | 694.45 | 693.59 |
| set | stable | 100,000 | from-iter-full | 100,000 / keys | 1 | 6,037,835,243 | 6,037,747,231 | 60,378.35 | 60,377.47 |
| set | stable | 100,000 | get-hit-32 | 32 / keys | 1 | 1,038,527 | 953,048 | 32,453.97 | 29,782.75 |
| set | stable | 100,000 | get-miss-32 | 32 / keys | 1 | 1,184,131 | 1,098,652 | 37,004.09 | 34,332.88 |
| set | stable | 100,000 | insert-existing-32 | 32 / keys | 1 | 2,591,763 | 2,505,784 | 80,992.59 | 78,305.75 |
| set | stable | 100,000 | insert-new-32 | 32 / keys | 1 | 2,931,759 | 2,845,780 | 91,617.47 | 88,930.62 |
| set | stable | 100,000 | insert-new-one | 1 / keys | 1 | 478,500 | 392,387 | 478,500 | 392,387 |
| set | stable | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 3,130,305,188 | 3,130,217,067 | 31,303.05 | 31,302.17 |
| set | stable | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 4,873,940,441 | 4,865,501,367 | 48,739.40 | 48,655.01 |
| set | stable | 100,000 | is-empty | 1 / call | 1 | 96,475 | 11,249 | 96,475 | 11,249 |
| set | stable | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 227,759 | 142,146 | 7,117.47 | 4,442.06 |
| set | stable | 100,000 | iter-full | 100,000 / keys | 1 | 70,045,278 | 69,959,665 | 700.45 | 699.60 |
| set | stable | 100,000 | iter-prefix-32 | 32 / keys | 1 | 222,993 | 137,380 | 6,968.53 | 4,293.12 |
| set | stable | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 272,226 | 186,613 | 8,507.06 | 5,831.66 |
| set | stable | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 73,494,171 | 73,408,558 | 734.94 | 734.09 |
| set | stable | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 275,140 | 189,527 | 8,598.12 | 5,922.72 |
| set | stable | 100,000 | last | 1 / call | 1 | 255,367 | 169,754 | 255,367 | 169,754 |
| set | stable | 100,000 | len | 1 / call | 1 | 96,484 | 11,258 | 96,484 | 11,258 |
| set | stable | 100,000 | new-empty | 1 / call | 1 | 410,733 | 323,135 | 410,733 | 323,135 |
| set | stable | 100,000 | pop-first-32 | 32 / keys | 1 | 3,335,428 | 3,249,315 | 104,232.12 | 101,541.09 |
| set | stable | 100,000 | pop-last-32 | 32 / keys | 1 | 3,884,606 | 3,798,493 | 121,393.94 | 118,702.91 |
| set | stable | 100,000 | populate | 100,000 / entry | 196 | 7,126,441,045 | 7,109,599,021 | 71,264.41 | 71,095.99 |
| set | stable | 100,000 | range-empty | 1 / call | 1 | 208,968 | 123,355 | 208,968 | 123,355 |
| set | stable | 100,000 | range-middle-32 | 32 / keys | 1 | 234,754 | 149,141 | 7,336.06 | 4,660.66 |
| set | stable | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 281,126 | 195,513 | 8,785.19 | 6,109.78 |
| set | stable | 100,000 | read-page-middle-32 | 32 / keys | 1 | 234,056 | 148,443 | 7,314.25 | 4,638.84 |
| set | stable | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 280,703 | 195,090 | 8,771.97 | 6,096.56 |
| set | stable | 100,000 | read-page-zero | 1 / call | 1 | 92,161 | 6,935 | 92,161 | 6,935 |
| set | stable | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,641,728 | 1,555,749 | 51,304 | 48,617.16 |
| set | stable | 100,000 | remove-present-32 | 32 / keys | 1 | 3,340,200 | 3,254,221 | 104,381.25 | 101,694.41 |
| set | stable | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 5,902,322,707 | 5,893,883,633 | 59,023.23 | 58,938.84 |
| set | stable | 100,000 | take-miss-32 | 32 / keys | 1 | 1,641,298 | 1,555,319 | 51,290.56 | 48,603.72 |
| set | stable | 100,000 | take-present-32 | 32 / keys | 1 | 3,348,786 | 3,262,807 | 104,649.56 | 101,962.72 |
| set | stable | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 2,630,026 | 2,543,913 | 82,188.31 | 79,497.28 |
| set | stable | 100,000 | try-extend-new-32 | 32 / keys | 1 | 2,955,747 | 2,869,634 | 92,367.09 | 89,676.06 |
| set | stable | 100,000 | try-fold-full | 100,000 / keys | 1 | 146,345,054 | 146,259,441 | 1,463.45 | 1,462.59 |
| set | stable | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 222,190 | 136,577 | 6,943.44 | 4,268.03 |
| set | stable | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 273,981 | 188,368 | 8,561.91 | 5,886.50 |
| set | stable | 100,000 | union-half-overlap | 100,000 / keys | 1 | 9,335,126,941 | 9,335,038,820 | 93,351.27 | 93,350.39 |
| set | stable | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 11,712,150,774 | 11,695,272,626 | 58,560.75 | 58,476.36 |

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
- Runner: `5394cc360c816df4725dedb0ac0f92481d06ca94769998b3c5eb0be4ab86cf8f`.
- PocketIC: `pocket-ic-server 16.0.0`; SHA-256 `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
- Toolchain: `rustc 1.101.0-nightly (7df81381d 2026-10-14) binary: rustc commit-hash: 7df81381d027710708209f36b98d11b1c88f8d2e commit-date: 2026-10-14 host: x86_64-unknown-linux-gnu release: 1.101.0-nightly LLVM version: 23.1.3`.
- Archived raw-file SHA-256: `8c821346c8f0c2f8a84ac045c45f27a076f0d16515b61e790a5ce4edc5aca890` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [map-retained](artifacts/map-retained.wasm) | 1,250,877 | `d4477344d93d35b0b05ce7be3f874b50700cf3611d6e79b477dd137cde2b8720` |
| [map-stable](artifacts/map-stable.wasm) | 1,249,881 | `8474df29f16924a65e1e1e687dc88a6f46662e5501ae57f5fada43a29c8f8e4e` |
| [set-retained](artifacts/set-retained.wasm) | 1,175,894 | `4319112901518f73bb1b1e3e6c57705c296f261cce8c8294f9a4de8a93c0447b` |
| [set-stable](artifacts/set-stable.wasm) | 1,175,966 | `b5d5c4b5f9b73165c19e2e3876f3afe606faa3b86f76aeec87598d8c22dab267` |
