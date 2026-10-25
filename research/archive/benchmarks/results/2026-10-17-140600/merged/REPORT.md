# cdk-rsx collection API benchmark — 2026-10-17 14:06:48 UTC

Focused configuration (complete for the selected cases): 306 cases, 306 verified samples, 946 measured canister messages; 1 trial(s) per case. Sizes: 100, 10,000, 100,000. Placements: retained, stable.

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
| radix-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 5,875,364 | 5,789,602 | 58,753.64 | 57,896.02 |
| radix-map | retained | 100 | clear_step32 | 32 / entries | 1 | 2,229,988 | 2,144,610 | 69,687.12 | 67,019.06 |
| radix-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 175,250 | 90,898 | 175,250 | 90,898 |
| radix-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 174,522 | 90,170 | 174,522 | 90,170 |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 179,371 | 95,008 | 59,790.33 | 31,669.33 |
| radix-map | retained | 100 | corpus32_longest_prefix | 1 / calls | 1 | 184,937 | 100,466 | 184,937 | 100,466 |
| radix-map | retained | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 409,830 | 325,258 | 15,762.69 | 12,509.92 |
| radix-map | retained | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 386,750 | 302,051 | 19,337.50 | 15,102.55 |
| radix-map | retained | 100 | corpus32_range | 15 / auxiliary entries | 1 | 333,959 | 249,387 | 22,263.93 | 16,625.80 |
| radix-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 431,075 | 346,723 | 4,310.75 | 3,467.23 |
| radix-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 356,694 | 272,342 | 3,566.94 | 2,723.42 |
| radix-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 342,259 | 256,881 | 342,259 | 256,881 |
| radix-map | retained | 100 | first | 1 / calls | 1 | 196,273 | 111,921 | 196,273 | 111,921 |
| radix-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 252,867 | 168,515 | 7,902.09 | 5,266.09 |
| radix-map | retained | 100 | get_hit_single | 1 / calls | 1 | 175,276 | 90,924 | 175,276 | 90,924 |
| radix-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 228,707 | 144,355 | 7,147.09 | 4,511.09 |
| radix-map | retained | 100 | get_miss_single | 1 / calls | 1 | 174,521 | 90,169 | 174,521 | 90,169 |
| radix-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 340,153 | 254,775 | 340,153 | 254,775 |
| radix-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,531,649 | 1,446,271 | 47,864.03 | 45,195.97 |
| radix-map | retained | 100 | insert_new_single | 1 / calls | 1 | 383,729 | 298,351 | 383,729 | 298,351 |
| radix-map | retained | 100 | is_empty | 1 / calls | 1 | 93,375 | 9,023 | 93,375 | 9,023 |
| radix-map | retained | 100 | iter_full | 100 / entries | 1 | 435,722 | 351,370 | 4,357.22 | 3,513.70 |
| radix-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 270,550 | 186,198 | 8,454.69 | 5,818.69 |
| radix-map | retained | 100 | keys_full | 100 / entries | 1 | 431,359 | 347,007 | 4,313.59 | 3,470.07 |
| radix-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 428,834 | 344,482 | 4,288.34 | 3,444.82 |
| radix-map | retained | 100 | last | 1 / calls | 1 | 192,571 | 108,219 | 192,571 | 108,219 |
| radix-map | retained | 100 | len | 1 / calls | 1 | 93,362 | 9,010 | 93,362 | 9,010 |
| radix-map | retained | 100 | longest_prefix_hit | 1 / calls | 1 | 176,783 | 92,431 | 176,783 | 92,431 |
| radix-map | retained | 100 | longest_prefix_miss | 1 / calls | 1 | 174,099 | 89,747 | 174,099 | 89,747 |
| radix-map | retained | 100 | new_empty | 1 / calls | 1 | 244,173 | 156,910 | 244,173 | 156,910 |
| radix-map | retained | 100 | page_first32 | 32 / entries | 1 | 278,506 | 194,268 | 8,703.31 | 6,070.88 |
| radix-map | retained | 100 | page_seek75_next32 | 24 / entries | 1 | 319,277 | 234,925 | 13,303.21 | 9,788.54 |
| radix-map | retained | 100 | populate | 100 / entry | 1 | 2,996,117 | 2,910,516 | 29,961.17 | 29,105.16 |
| radix-map | retained | 100 | prefix_iter_group | 100 / entries | 1 | 552,342 | 467,990 | 5,523.42 | 4,679.90 |
| radix-map | retained | 100 | prefix_miss | 1 / calls | 1 | 212,176 | 127,824 | 212,176 | 127,824 |
| radix-map | retained | 100 | prefix_page32 | 32 / entries | 1 | 318,175 | 233,937 | 9,942.97 | 7,310.53 |
| radix-map | retained | 100 | put_existing_single | 1 / calls | 1 | 339,440 | 254,062 | 339,440 | 254,062 |
| radix-map | retained | 100 | put_new_single | 1 / calls | 1 | 383,016 | 297,638 | 383,016 | 297,638 |
| radix-map | retained | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 354,890 | 270,538 | 14,195.60 | 10,821.52 |
| radix-map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 358,286 | 274,048 | 14,331.44 | 10,961.92 |
| radix-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 372,966 | 287,588 | 372,966 | 287,588 |
| radix-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 176,539 | 91,161 | 176,539 | 91,161 |
| radix-map | retained | 100 | storage | 1 / calls | 1 | 92,721 | 8,369 | 92,721 | 8,369 |
| radix-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 342,246 | 256,868 | 342,246 | 256,868 |
| radix-map | retained | 100 | swap_new_single | 1 / calls | 1 | 385,077 | 299,699 | 385,077 | 299,699 |
| radix-map | retained | 100 | take_hit_single | 1 / calls | 1 | 375,062 | 289,684 | 375,062 | 289,684 |
| radix-map | retained | 100 | take_miss_single | 1 / calls | 1 | 175,794 | 90,416 | 175,794 | 90,416 |
| radix-map | retained | 100 | try_next_full | 100 / entries | 1 | 432,205 | 347,853 | 4,322.05 | 3,478.53 |
| radix-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 428,518 | 344,166 | 4,285.18 | 3,441.66 |
| radix-map | retained | 100 | values_full | 100 / entries | 1 | 357,060 | 272,708 | 3,570.60 | 2,727.08 |
| radix-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 355,618 | 271,266 | 3,556.18 | 2,712.66 |
| radix-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 700,754,674 | 699,897,054 | 70,075.47 | 69,989.71 |
| radix-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 4,705,142 | 4,619,764 | 147,035.69 | 144,367.62 |
| radix-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 256,210 | 171,847 | 256,210 | 171,847 |
| radix-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 95,614 | 11,251 | 95,614 | 11,251 |
| radix-map | retained | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 178,873 | 94,765 | 59,624.33 | 31,588.33 |
| radix-map | retained | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 184,813 | 100,342 | 184,813 | 100,342 |
| radix-map | retained | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 410,831 | 326,105 | 15,801.19 | 12,542.50 |
| radix-map | retained | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 386,318 | 301,592 | 19,315.90 | 15,079.60 |
| radix-map | retained | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 333,809 | 249,462 | 22,253.93 | 16,630.80 |
| radix-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 28,001,000 | 27,916,661 | 2,800.10 | 2,791.67 |
| radix-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 18,324,559 | 18,240,220 | 1,832.46 | 1,824.02 |
| radix-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 424,742 | 339,364 | 424,742 | 339,364 |
| radix-map | retained | 10,000 | first | 1 / calls | 1 | 285,953 | 201,614 | 285,953 | 201,614 |
| radix-map | retained | 10,000 | get_hit_batch32 | 32 / keys | 1 | 1,163,345 | 1,079,107 | 36,354.53 | 33,722.09 |
| radix-map | retained | 10,000 | get_hit_single | 1 / calls | 1 | 256,221 | 171,882 | 256,221 | 171,882 |
| radix-map | retained | 10,000 | get_miss_batch32 | 32 / keys | 1 | 183,244 | 99,006 | 5,726.38 | 3,093.94 |
| radix-map | retained | 10,000 | get_miss_single | 1 / calls | 1 | 95,598 | 11,259 | 95,598 | 11,259 |
| radix-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 421,687 | 336,309 | 421,687 | 336,309 |
| radix-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 1,153,876 | 1,068,120 | 36,058.62 | 33,378.75 |
| radix-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 542,182 | 456,333 | 542,182 | 456,333 |
| radix-map | retained | 10,000 | is_empty | 1 / calls | 1 | 93,491 | 9,152 | 93,491 | 9,152 |
| radix-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 26,224,547 | 26,140,208 | 2,622.45 | 2,614.02 |
| radix-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,160,110 | 1,075,771 | 36,253.44 | 33,617.84 |
| radix-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 25,754,884 | 25,670,545 | 2,575.49 | 2,567.05 |
| radix-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 27,790,859 | 27,706,520 | 2,779.09 | 2,770.65 |
| radix-map | retained | 10,000 | last | 1 / calls | 1 | 185,106 | 100,767 | 185,106 | 100,767 |
| radix-map | retained | 10,000 | len | 1 / calls | 1 | 93,478 | 9,139 | 93,478 | 9,139 |
| radix-map | retained | 10,000 | longest_prefix_hit | 1 / calls | 1 | 257,634 | 173,271 | 257,634 | 173,271 |
| radix-map | retained | 10,000 | longest_prefix_miss | 1 / calls | 1 | 95,193 | 10,830 | 95,193 | 10,830 |
| radix-map | retained | 10,000 | new_empty | 1 / calls | 1 | 244,173 | 156,910 | 244,173 | 156,910 |
| radix-map | retained | 10,000 | page_first32 | 32 / entries | 1 | 1,168,055 | 1,083,703 | 36,501.72 | 33,865.72 |
| radix-map | retained | 10,000 | page_seek75_next32 | 32 / entries | 1 | 1,169,016 | 1,084,778 | 36,531.75 | 33,899.31 |
| radix-map | retained | 10,000 | populate | 10,000 / entry | 20 | 377,956,141 | 376,246,448 | 37,795.61 | 37,624.64 |
| radix-map | retained | 10,000 | prefix_iter_group | 256 / entries | 1 | 2,090,912 | 2,006,549 | 8,167.62 | 7,838.08 |
| radix-map | retained | 10,000 | prefix_miss | 1 / calls | 1 | 110,860 | 26,521 | 110,860 | 26,521 |
| radix-map | retained | 10,000 | prefix_page32 | 32 / entries | 1 | 1,223,159 | 1,138,807 | 38,223.72 | 35,587.72 |
| radix-map | retained | 10,000 | put_existing_single | 1 / calls | 1 | 420,974 | 335,596 | 420,974 | 335,596 |
| radix-map | retained | 10,000 | put_new_single | 1 / calls | 1 | 541,469 | 455,620 | 541,469 | 455,620 |
| radix-map | retained | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 1,213,766 | 1,129,403 | 37,930.19 | 35,293.84 |
| radix-map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 1,216,435 | 1,132,083 | 38,013.59 | 35,377.59 |
| radix-map | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 544,253 | 458,875 | 544,253 | 458,875 |
| radix-map | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 99,161 | 13,783 | 99,161 | 13,783 |
| radix-map | retained | 10,000 | storage | 1 / calls | 1 | 92,717 | 8,378 | 92,717 | 8,378 |
| radix-map | retained | 10,000 | swap_existing_single | 1 / calls | 1 | 424,729 | 339,351 | 424,729 | 339,351 |
| radix-map | retained | 10,000 | swap_new_single | 1 / calls | 1 | 544,611 | 458,762 | 544,611 | 458,762 |
| radix-map | retained | 10,000 | take_hit_single | 1 / calls | 1 | 547,298 | 461,920 | 547,298 | 461,920 |
| radix-map | retained | 10,000 | take_miss_single | 1 / calls | 1 | 96,875 | 11,497 | 96,875 | 11,497 |
| radix-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 25,914,130 | 25,829,791 | 2,591.41 | 2,582.98 |
| radix-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 27,790,543 | 27,706,204 | 2,779.05 | 2,770.62 |
| radix-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 18,324,925 | 18,240,586 | 1,832.49 | 1,824.06 |
| radix-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 18,264,083 | 18,179,744 | 1,826.41 | 1,817.97 |
| radix-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 10,252,095,965 | 10,243,691,289 | 102,520.96 | 102,436.91 |
| radix-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 7,774,046 | 7,688,668 | 242,938.94 | 240,270.88 |
| radix-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 336,819 | 252,456 | 336,819 | 252,456 |
| radix-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 256,091 | 171,728 | 256,091 | 171,728 |
| radix-map | retained | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 178,873 | 94,765 | 59,624.33 | 31,588.33 |
| radix-map | retained | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 184,813 | 100,342 | 184,813 | 100,342 |
| radix-map | retained | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 410,831 | 326,105 | 15,801.19 | 12,542.50 |
| radix-map | retained | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 386,318 | 301,592 | 19,315.90 | 15,079.60 |
| radix-map | retained | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 333,809 | 249,462 | 22,253.93 | 16,630.80 |
| radix-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 278,904,960 | 278,820,621 | 2,789.05 | 2,788.21 |
| radix-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 182,105,272 | 182,020,933 | 1,821.05 | 1,820.21 |
| radix-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 506,535 | 421,157 | 506,535 | 421,157 |
| radix-map | retained | 100,000 | first | 1 / calls | 1 | 383,351 | 298,999 | 383,351 | 298,999 |
| radix-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 4,062,668 | 3,978,430 | 126,958.38 | 124,325.94 |
| radix-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 336,830 | 252,491 | 336,830 | 252,491 |
| radix-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 358,508 | 274,270 | 11,203.38 | 8,570.94 |
| radix-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 256,075 | 171,736 | 256,075 | 171,736 |
| radix-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 502,871 | 417,493 | 502,871 | 417,493 |
| radix-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 2,289,897 | 2,204,519 | 71,559.28 | 68,891.22 |
| radix-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 626,599 | 541,221 | 626,599 | 541,221 |
| radix-map | retained | 100,000 | is_empty | 1 / calls | 1 | 93,491 | 9,152 | 93,491 | 9,152 |
| radix-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 283,604,701 | 283,520,362 | 2,836.05 | 2,835.20 |
| radix-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,464,602 | 2,380,263 | 77,018.81 | 74,383.22 |
| radix-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 278,905,038 | 278,820,699 | 2,789.05 | 2,788.21 |
| radix-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 276,804,819 | 276,720,480 | 2,768.05 | 2,767.20 |
| radix-map | retained | 100,000 | last | 1 / calls | 1 | 372,597 | 288,258 | 372,597 | 288,258 |
| radix-map | retained | 100,000 | len | 1 / calls | 1 | 93,478 | 9,139 | 93,478 | 9,139 |
| radix-map | retained | 100,000 | longest_prefix_hit | 1 / calls | 1 | 338,245 | 253,882 | 338,245 | 253,882 |
| radix-map | retained | 100,000 | longest_prefix_miss | 1 / calls | 1 | 255,672 | 171,309 | 255,672 | 171,309 |
| radix-map | retained | 100,000 | new_empty | 1 / calls | 1 | 244,173 | 156,910 | 244,173 | 156,910 |
| radix-map | retained | 100,000 | page_first32 | 32 / entries | 1 | 2,465,369 | 2,381,017 | 77,042.78 | 74,406.78 |
| radix-map | retained | 100,000 | page_seek75_next32 | 32 / entries | 1 | 2,910,098 | 2,825,746 | 90,940.56 | 88,304.56 |
| radix-map | retained | 100,000 | populate | 100,000 / entry | 196 | 5,288,113,888 | 5,271,352,730 | 52,881.14 | 52,713.53 |
| radix-map | retained | 100,000 | prefix_iter_group | 256 / entries | 1 | 10,000,882 | 9,916,519 | 39,065.95 | 38,736.40 |
| radix-map | retained | 100,000 | prefix_miss | 1 / calls | 1 | 101,523 | 17,184 | 101,523 | 17,184 |
| radix-map | retained | 100,000 | prefix_page32 | 32 / entries | 1 | 2,653,898 | 2,569,546 | 82,934.31 | 80,298.31 |
| radix-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 502,158 | 416,780 | 502,158 | 416,780 |
| radix-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 625,886 | 540,508 | 625,886 | 540,508 |
| radix-map | retained | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 2,913,959 | 2,829,596 | 91,061.22 | 88,424.88 |
| radix-map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 2,917,515 | 2,833,163 | 91,172.34 | 88,536.34 |
| radix-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 626,286 | 540,908 | 626,286 | 540,908 |
| radix-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 260,168 | 174,790 | 260,168 | 174,790 |
| radix-map | retained | 100,000 | storage | 1 / calls | 1 | 92,717 | 8,378 | 92,717 | 8,378 |
| radix-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 506,522 | 421,144 | 506,522 | 421,144 |
| radix-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 629,505 | 544,127 | 629,505 | 544,127 |
| radix-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 629,940 | 544,562 | 629,940 | 544,562 |
| radix-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 257,352 | 171,974 | 257,352 | 171,974 |
| radix-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 280,504,284 | 280,419,945 | 2,805.04 | 2,804.20 |
| radix-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 276,804,503 | 276,720,164 | 2,768.05 | 2,767.20 |
| radix-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 182,105,432 | 182,021,093 | 1,821.05 | 1,820.21 |
| radix-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 181,504,796 | 181,420,457 | 1,815.05 | 1,814.20 |
| radix-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 6,522,623 | 6,436,511 | 65,226.23 | 64,365.11 |
| radix-map | stable | 100 | clear_step32 | 32 / entries | 1 | 2,442,663 | 2,356,935 | 76,333.22 | 73,654.22 |
| radix-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 101,722 | 17,268 | 101,722 | 17,268 |
| radix-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 100,835 | 16,381 | 100,835 | 16,381 |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 181,144 | 96,559 | 60,381.33 | 32,186.33 |
| radix-map | stable | 100 | corpus32_longest_prefix | 1 / calls | 1 | 189,723 | 105,030 | 189,723 | 105,030 |
| radix-map | stable | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 507,355 | 422,481 | 19,513.65 | 16,249.27 |
| radix-map | stable | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 479,877 | 394,879 | 23,993.85 | 19,743.95 |
| radix-map | stable | 100 | corpus32_range | 15 / auxiliary entries | 1 | 425,929 | 340,840 | 28,395.27 | 22,722.67 |
| radix-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 453,292 | 368,838 | 4,532.92 | 3,688.38 |
| radix-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 378,911 | 294,457 | 3,789.11 | 2,944.57 |
| radix-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 351,423 | 265,695 | 351,423 | 265,695 |
| radix-map | stable | 100 | first | 1 / calls | 1 | 122,749 | 38,295 | 122,749 | 38,295 |
| radix-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 332,689 | 248,235 | 10,396.53 | 7,757.34 |
| radix-map | stable | 100 | get_hit_single | 1 / calls | 1 | 101,752 | 17,298 | 101,752 | 17,298 |
| radix-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 303,441 | 218,987 | 9,482.53 | 6,843.34 |
| radix-map | stable | 100 | get_miss_single | 1 / calls | 1 | 100,838 | 16,384 | 100,838 | 16,384 |
| radix-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 346,951 | 261,223 | 346,951 | 261,223 |
| radix-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 1,584,307 | 1,498,579 | 49,509.59 | 46,830.59 |
| radix-map | stable | 100 | insert_new_single | 1 / calls | 1 | 388,728 | 303,000 | 388,728 | 303,000 |
| radix-map | stable | 100 | is_empty | 1 / calls | 1 | 94,418 | 9,730 | 94,418 | 9,730 |
| radix-map | stable | 100 | iter_full | 100 / entries | 1 | 457,939 | 373,485 | 4,579.39 | 3,734.85 |
| radix-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 281,955 | 197,501 | 8,811.09 | 6,171.91 |
| radix-map | stable | 100 | keys_full | 100 / entries | 1 | 453,576 | 369,122 | 4,535.76 | 3,691.22 |
| radix-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 451,051 | 366,597 | 4,510.51 | 3,665.97 |
| radix-map | stable | 100 | last | 1 / calls | 1 | 119,047 | 34,593 | 119,047 | 34,593 |
| radix-map | stable | 100 | len | 1 / calls | 1 | 94,405 | 9,717 | 94,405 | 9,717 |
| radix-map | stable | 100 | longest_prefix_hit | 1 / calls | 1 | 103,259 | 18,805 | 103,259 | 18,805 |
| radix-map | stable | 100 | longest_prefix_miss | 1 / calls | 1 | 100,416 | 15,962 | 100,416 | 15,962 |
| radix-map | stable | 100 | new_empty | 1 / calls | 1 | 405,486 | 317,887 | 405,486 | 317,887 |
| radix-map | stable | 100 | page_first32 | 32 / entries | 1 | 290,041 | 205,571 | 9,063.78 | 6,424.09 |
| radix-map | stable | 100 | page_seek75_next32 | 24 / entries | 1 | 329,233 | 244,649 | 13,718.04 | 10,193.71 |
| radix-map | stable | 100 | populate | 100 / entry | 1 | 3,045,548 | 2,959,489 | 30,455.48 | 29,594.89 |
| radix-map | stable | 100 | prefix_iter_group | 100 / entries | 1 | 596,415 | 511,961 | 5,964.15 | 5,119.61 |
| radix-map | stable | 100 | prefix_miss | 1 / calls | 1 | 138,022 | 53,568 | 138,022 | 53,568 |
| radix-map | stable | 100 | prefix_page32 | 32 / entries | 1 | 329,270 | 244,800 | 10,289.69 | 7,650 |
| radix-map | stable | 100 | put_existing_single | 1 / calls | 1 | 346,238 | 260,510 | 346,238 | 260,510 |
| radix-map | stable | 100 | put_new_single | 1 / calls | 1 | 388,015 | 302,287 | 388,015 | 302,287 |
| radix-map | stable | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 365,054 | 280,600 | 14,602.16 | 11,224 |
| radix-map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 368,497 | 283,913 | 14,739.88 | 11,356.52 |
| radix-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 381,479 | 295,751 | 381,479 | 295,751 |
| radix-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 103,271 | 17,543 | 103,271 | 17,543 |
| radix-map | stable | 100 | storage | 1 / calls | 1 | 93,764 | 9,076 | 93,764 | 9,076 |
| radix-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 351,410 | 265,682 | 351,410 | 265,682 |
| radix-map | stable | 100 | swap_new_single | 1 / calls | 1 | 392,283 | 306,555 | 392,283 | 306,555 |
| radix-map | stable | 100 | take_hit_single | 1 / calls | 1 | 385,941 | 300,213 | 385,941 | 300,213 |
| radix-map | stable | 100 | take_miss_single | 1 / calls | 1 | 102,526 | 16,798 | 102,526 | 16,798 |
| radix-map | stable | 100 | try_next_full | 100 / entries | 1 | 454,422 | 369,968 | 4,544.22 | 3,699.68 |
| radix-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 450,735 | 366,281 | 4,507.35 | 3,662.81 |
| radix-map | stable | 100 | values_full | 100 / entries | 1 | 379,277 | 294,823 | 3,792.77 | 2,948.23 |
| radix-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 377,835 | 293,381 | 3,778.35 | 2,933.81 |
| radix-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 781,416,770 | 780,555,650 | 78,141.68 | 78,055.57 |
| radix-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 5,275,953 | 5,190,225 | 164,873.53 | 162,194.53 |
| radix-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 105,450 | 20,985 | 105,450 | 20,985 |
| radix-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 99,738 | 15,025 | 99,738 | 15,025 |
| radix-map | stable | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 180,852 | 96,436 | 60,284 | 32,145.33 |
| radix-map | stable | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 269,595 | 184,902 | 269,595 | 184,902 |
| radix-map | stable | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 510,828 | 425,908 | 19,647.23 | 16,381.08 |
| radix-map | stable | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 481,600 | 396,901 | 24,080 | 19,845.05 |
| radix-map | stable | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 427,216 | 342,398 | 28,481.07 | 22,826.53 |
| radix-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 29,764,250 | 29,679,691 | 2,976.43 | 2,967.97 |
| radix-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 20,087,809 | 20,003,250 | 2,008.78 | 2,000.33 |
| radix-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 517,484 | 431,756 | 517,484 | 431,756 |
| radix-map | stable | 10,000 | first | 1 / calls | 1 | 134,965 | 50,406 | 134,965 | 50,406 |
| radix-map | stable | 10,000 | get_hit_batch32 | 32 / keys | 1 | 626,871 | 542,531 | 19,589.72 | 16,954.09 |
| radix-map | stable | 10,000 | get_hit_single | 1 / calls | 1 | 103,982 | 19,541 | 103,982 | 19,541 |
| radix-map | stable | 10,000 | get_miss_batch32 | 32 / keys | 1 | 299,446 | 214,847 | 9,357.69 | 6,713.97 |
| radix-map | stable | 10,000 | get_miss_single | 1 / calls | 1 | 99,241 | 14,800 | 99,241 | 14,800 |
| radix-map | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 351,328 | 265,600 | 351,328 | 265,600 |
| radix-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 1,322,464 | 1,236,412 | 41,327 | 38,637.88 |
| radix-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 702,459 | 616,243 | 702,459 | 616,243 |
| radix-map | stable | 10,000 | is_empty | 1 / calls | 1 | 94,534 | 9,859 | 94,534 | 9,859 |
| radix-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 27,987,797 | 27,903,238 | 2,798.78 | 2,790.32 |
| radix-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 534,051 | 449,492 | 16,689.09 | 14,046.62 |
| radix-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 27,518,134 | 27,433,575 | 2,751.81 | 2,743.36 |
| radix-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 29,554,109 | 29,469,550 | 2,955.41 | 2,946.95 |
| radix-map | stable | 10,000 | last | 1 / calls | 1 | 108,908 | 24,467 | 108,908 | 24,467 |
| radix-map | stable | 10,000 | len | 1 / calls | 1 | 94,521 | 9,846 | 94,521 | 9,846 |
| radix-map | stable | 10,000 | longest_prefix_hit | 1 / calls | 1 | 106,870 | 22,405 | 106,870 | 22,405 |
| radix-map | stable | 10,000 | longest_prefix_miss | 1 / calls | 1 | 99,313 | 14,600 | 99,313 | 14,600 |
| radix-map | stable | 10,000 | new_empty | 1 / calls | 1 | 405,490 | 317,891 | 405,490 | 317,891 |
| radix-map | stable | 10,000 | page_first32 | 32 / entries | 1 | 541,945 | 457,372 | 16,935.78 | 14,292.88 |
| radix-map | stable | 10,000 | page_seek75_next32 | 32 / entries | 1 | 625,211 | 540,763 | 19,537.84 | 16,898.84 |
| radix-map | stable | 10,000 | populate | 10,000 / entry | 20 | 401,046,293 | 399,331,737 | 40,104.63 | 39,933.17 |
| radix-map | stable | 10,000 | prefix_iter_group | 256 / entries | 1 | 2,140,493 | 2,055,910 | 8,361.30 | 8,030.90 |
| radix-map | stable | 10,000 | prefix_miss | 1 / calls | 1 | 114,200 | 29,759 | 114,200 | 29,759 |
| radix-map | stable | 10,000 | prefix_page32 | 32 / entries | 1 | 516,760 | 432,306 | 16,148.75 | 13,509.56 |
| radix-map | stable | 10,000 | put_existing_single | 1 / calls | 1 | 350,615 | 264,887 | 350,615 | 264,887 |
| radix-map | stable | 10,000 | put_new_single | 1 / calls | 1 | 701,746 | 615,530 | 701,746 | 615,530 |
| radix-map | stable | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 667,717 | 583,134 | 20,866.16 | 18,222.94 |
| radix-map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 670,036 | 585,582 | 20,938.62 | 18,299.44 |
| radix-map | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 715,285 | 629,557 | 715,285 | 629,557 |
| radix-map | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 103,517 | 17,772 | 103,517 | 17,772 |
| radix-map | stable | 10,000 | storage | 1 / calls | 1 | 93,760 | 9,085 | 93,760 | 9,085 |
| radix-map | stable | 10,000 | swap_existing_single | 1 / calls | 1 | 517,471 | 431,743 | 517,471 | 431,743 |
| radix-map | stable | 10,000 | swap_new_single | 1 / calls | 1 | 705,926 | 619,710 | 705,926 | 619,710 |
| radix-map | stable | 10,000 | take_hit_single | 1 / calls | 1 | 721,431 | 635,703 | 721,431 | 635,703 |
| radix-map | stable | 10,000 | take_miss_single | 1 / calls | 1 | 101,231 | 15,486 | 101,231 | 15,486 |
| radix-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 27,677,380 | 27,592,821 | 2,767.74 | 2,759.28 |
| radix-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 29,553,793 | 29,469,234 | 2,955.38 | 2,946.92 |
| radix-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 20,088,175 | 20,003,616 | 2,008.82 | 2,000.36 |
| radix-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 20,027,333 | 19,942,774 | 2,002.73 | 1,994.28 |
| radix-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,366,204,787 | 11,357,765,811 | 113,662.05 | 113,577.66 |
| radix-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 8,368,573 | 8,282,845 | 261,517.91 | 258,838.91 |
| radix-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 105,701 | 21,236 | 105,701 | 21,236 |
| radix-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 104,814 | 20,349 | 104,814 | 20,349 |
| radix-map | stable | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 180,852 | 96,436 | 60,284 | 32,145.33 |
| radix-map | stable | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 269,595 | 184,902 | 269,595 | 184,902 |
| radix-map | stable | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 590,810 | 505,890 | 22,723.46 | 19,457.31 |
| radix-map | stable | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 561,582 | 476,883 | 28,079.10 | 23,844.15 |
| radix-map | stable | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 507,207 | 422,389 | 33,813.80 | 28,159.27 |
| radix-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 295,676,620 | 295,592,179 | 2,956.77 | 2,955.92 |
| radix-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 198,876,932 | 198,792,491 | 1,988.77 | 1,987.92 |
| radix-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 520,511 | 434,783 | 520,511 | 434,783 |
| radix-map | stable | 100,000 | first | 1 / calls | 1 | 152,233 | 67,779 | 152,233 | 67,779 |
| radix-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 539,482 | 455,142 | 16,858.81 | 14,223.19 |
| radix-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 105,712 | 21,271 | 105,712 | 21,271 |
| radix-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 590,234 | 505,894 | 18,444.81 | 15,809.19 |
| radix-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 104,798 | 20,357 | 104,798 | 20,357 |
| radix-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 352,075 | 266,347 | 352,075 | 266,347 |
| radix-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 2,341,599 | 2,255,989 | 73,174.97 | 70,499.66 |
| radix-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 634,004 | 548,276 | 634,004 | 548,276 |
| radix-map | stable | 100,000 | is_empty | 1 / calls | 1 | 94,534 | 9,859 | 94,534 | 9,859 |
| radix-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 300,376,361 | 300,291,920 | 3,003.76 | 3,002.92 |
| radix-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 318,413 | 233,972 | 9,950.41 | 7,311.62 |
| radix-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 295,676,698 | 295,592,257 | 2,956.77 | 2,955.92 |
| radix-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 293,576,479 | 293,492,038 | 2,935.76 | 2,934.92 |
| radix-map | stable | 100,000 | last | 1 / calls | 1 | 141,479 | 57,038 | 141,479 | 57,038 |
| radix-map | stable | 100,000 | len | 1 / calls | 1 | 94,521 | 9,846 | 94,521 | 9,846 |
| radix-map | stable | 100,000 | longest_prefix_hit | 1 / calls | 1 | 107,123 | 22,658 | 107,123 | 22,658 |
| radix-map | stable | 100,000 | longest_prefix_miss | 1 / calls | 1 | 104,391 | 19,926 | 104,391 | 19,926 |
| radix-map | stable | 100,000 | new_empty | 1 / calls | 1 | 405,490 | 317,891 | 405,490 | 317,891 |
| radix-map | stable | 100,000 | page_first32 | 32 / entries | 1 | 319,310 | 234,726 | 9,978.44 | 7,335.19 |
| radix-map | stable | 100,000 | page_seek75_next32 | 32 / entries | 1 | 526,172 | 441,588 | 16,442.88 | 13,799.62 |
| radix-map | stable | 100,000 | populate | 100,000 / entry | 196 | 5,689,719,862 | 5,672,915,384 | 56,897.20 | 56,729.15 |
| radix-map | stable | 100,000 | prefix_iter_group | 256 / entries | 1 | 2,530,071 | 2,445,606 | 9,883.09 | 9,553.15 |
| radix-map | stable | 100,000 | prefix_miss | 1 / calls | 1 | 102,765 | 18,090 | 102,765 | 18,090 |
| radix-map | stable | 100,000 | prefix_page32 | 32 / entries | 1 | 427,719 | 343,021 | 13,366.22 | 10,719.41 |
| radix-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 351,362 | 265,634 | 351,362 | 265,634 |
| radix-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 633,291 | 547,563 | 633,291 | 547,563 |
| radix-map | stable | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 602,756 | 518,291 | 18,836.12 | 16,196.59 |
| radix-map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 613,777 | 529,079 | 19,180.53 | 16,533.72 |
| radix-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 716,641 | 630,913 | 716,641 | 630,913 |
| radix-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 109,066 | 23,338 | 109,066 | 23,338 |
| radix-map | stable | 100,000 | storage | 1 / calls | 1 | 93,760 | 9,085 | 93,760 | 9,085 |
| radix-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 520,498 | 434,770 | 520,498 | 434,770 |
| radix-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 721,523 | 635,795 | 721,523 | 635,795 |
| radix-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 725,307 | 639,579 | 725,307 | 639,579 |
| radix-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 106,490 | 20,762 | 106,490 | 20,762 |
| radix-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 297,275,944 | 297,191,503 | 2,972.76 | 2,971.92 |
| radix-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 293,576,163 | 293,491,722 | 2,935.76 | 2,934.92 |
| radix-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 198,877,092 | 198,792,651 | 1,988.77 | 1,987.93 |
| radix-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 198,276,456 | 198,192,015 | 1,982.76 | 1,981.92 |

## Committed memory

Median before → after (net change) for each case. Full counters, all IC capacities and the median of each trial's maximum observed committed snapshot are in the memory CSVs. Missing counters remain unavailable.

| Collection | Placement | Size | Case | Wasm capacity bytes | Stable capacity bytes | Allocated block bytes |
|---|---|---:|---|---:|---:|---:|
| radix-map | retained | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 41,472 (-4,096) |
| radix-map | retained | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 61,184 → 61,184 (0) |
| radix-map | retained | 100 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 61,184 → 61,184 (0) |
| radix-map | retained | 100 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 61,184 → 61,184 (0) |
| radix-map | retained | 100 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 61,184 → 61,184 (0) |
| radix-map | retained | 100 | corpus32_range | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 61,184 → 61,184 (0) |
| radix-map | retained | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 49,664 (4,096) |
| radix-map | retained | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 46,080 (512) |
| radix-map | retained | 100 | page_first32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,712 → 45,568 (25,856) |
| radix-map | retained | 100 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | prefix_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 10,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 41,472 (-819,200) |
| radix-map | retained | 10,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 876,288 → 876,288 (0) |
| radix-map | retained | 10,000 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 876,288 → 876,288 (0) |
| radix-map | retained | 10,000 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 876,288 → 876,288 (0) |
| radix-map | retained | 10,000 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 876,288 → 876,288 (0) |
| radix-map | retained | 10,000 | corpus32_range | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 876,288 → 876,288 (0) |
| radix-map | retained | 10,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 861,184 (512) |
| radix-map | retained | 10,000 | page_first32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,712 → 860,672 (840,960) |
| radix-map | retained | 10,000 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | prefix_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 100,000 | clear_all_bounded | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 41,472 (-8,212,480) |
| radix-map | retained | 100,000 | clear_step32 | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | contains_key_hit | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | contains_key_miss | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | corpus32_binary_and_empty_keys | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,269,568 → 8,269,568 (0) |
| radix-map | retained | 100,000 | corpus32_longest_prefix | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,269,568 → 8,269,568 (0) |
| radix-map | retained | 100,000 | corpus32_prefix_branching | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,269,568 → 8,269,568 (0) |
| radix-map | retained | 100,000 | corpus32_prefix_continuation | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,269,568 → 8,269,568 (0) |
| radix-map | retained | 100,000 | corpus32_range | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,269,568 → 8,269,568 (0) |
| radix-map | retained | 100,000 | cursor_keys_full | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | cursor_values_full | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | edit_hit_single | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | first | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | get_hit_batch32 | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | get_hit_single | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | get_miss_batch32 | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | get_miss_single | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | insert_existing_single | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | insert_new_batch32 | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,258,048 (4,096) |
| radix-map | retained | 100,000 | insert_new_single | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | is_empty | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | iter_full | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | iter_prefix32 | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | keys_full | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | keys_try_next_full | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | last | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | len | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | longest_prefix_hit | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | longest_prefix_miss | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | new_empty | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,254,464 (512) |
| radix-map | retained | 100,000 | page_first32 | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | page_seek75_next32 | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | populate | 18,153,472 → 25,493,504 (7,340,032) | 65,536 → 65,536 (0) | 19,712 → 8,253,952 (8,234,240) |
| radix-map | retained | 100,000 | prefix_iter_group | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | prefix_miss | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | prefix_page32 | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | put_existing_single | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | put_new_single | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | range_iter_seek75_page32 | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | range_seek75_page32 | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | remove_hit_single | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | remove_miss_single | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | storage | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | swap_existing_single | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | swap_new_single | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | take_hit_single | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | take_miss_single | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | try_next_full | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | try_next_key_full | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | values_full | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | retained | 100,000 | values_try_next_full | 25,493,504 → 25,493,504 (0) | 65,536 → 65,536 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 41,472 (-4,096) |
| radix-map | stable | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 61,184 → 61,184 (0) |
| radix-map | stable | 100 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 61,184 → 61,184 (0) |
| radix-map | stable | 100 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 61,184 → 61,184 (0) |
| radix-map | stable | 100 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 61,184 → 61,184 (0) |
| radix-map | stable | 100 | corpus32_range | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 61,184 → 61,184 (0) |
| radix-map | stable | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 49,664 (4,096) |
| radix-map | stable | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 46,080 (512) |
| radix-map | stable | 100 | page_first32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 45,568 (25,856) |
| radix-map | stable | 100 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | prefix_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 10,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 41,472 (-819,200) |
| radix-map | stable | 10,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 876,288 → 876,288 (0) |
| radix-map | stable | 10,000 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 876,288 → 876,288 (0) |
| radix-map | stable | 10,000 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 876,288 → 876,288 (0) |
| radix-map | stable | 10,000 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 876,288 → 876,288 (0) |
| radix-map | stable | 10,000 | corpus32_range | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 876,288 → 876,288 (0) |
| radix-map | stable | 10,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 861,184 (512) |
| radix-map | stable | 10,000 | page_first32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 860,672 (840,960) |
| radix-map | stable | 10,000 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | prefix_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 100,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 41,472 (-8,212,480) |
| radix-map | stable | 100,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,269,568 → 8,269,568 (0) |
| radix-map | stable | 100,000 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,269,568 → 8,269,568 (0) |
| radix-map | stable | 100,000 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,269,568 → 8,269,568 (0) |
| radix-map | stable | 100,000 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,269,568 → 8,269,568 (0) |
| radix-map | stable | 100,000 | corpus32_range | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,269,568 → 8,269,568 (0) |
| radix-map | stable | 100,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | first | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,258,048 (4,096) |
| radix-map | stable | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | keys_full | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | last | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | new_empty | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,254,464 (512) |
| radix-map | stable | 100,000 | page_first32 | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 8,716,288 (7,340,032) | 19,712 → 8,253,952 (8,234,240) |
| radix-map | stable | 100,000 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | prefix_miss | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | storage | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | values_full | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |
| radix-map | stable | 100,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 8,716,288 → 8,716,288 (0) | 8,253,952 → 8,253,952 (0) |

## API coverage

Method names identify the public API exercised by each timed workload. A row can cover collaborating methods; it is not an isolated timing for each method in that row. The mandatory source/catalog check passed with scope **explicit subset/custom configuration**: [coverage.json](coverage.json). The exact authoritative method classifications, case catalog and exclusions are archived in [api-coverage.json](api-coverage.json); the checker is [check-api-coverage.py](check-api-coverage.py). These inputs are hash-bound to the raw run's source manifest.

| Method | Timed case(s) |
|---|---|
| `RadixIter::keys` | radix-map/cursor_keys_full |
| `RadixIter::next` | radix-map/iter_full, radix-map/iter_prefix32, radix-map/prefix_iter_group, radix-map/range_iter_seek75_page32 |
| `RadixIter::try_next` | radix-map/try_next_full |
| `RadixIter::try_next_key` | radix-map/try_next_key_full |
| `RadixIter::values` | radix-map/cursor_values_full |
| `RadixKeys::next` | radix-map/cursor_keys_full, radix-map/keys_full |
| `RadixKeys::try_next` | radix-map/keys_try_next_full |
| `RadixMap::clear` | radix-map/clear_all_bounded, radix-map/clear_step32 |
| `RadixMap::contains_key` | radix-map/contains_key_hit, radix-map/contains_key_miss |
| `RadixMap::edit` | radix-map/edit_hit_single |
| `RadixMap::first` | radix-map/first |
| `RadixMap::get` | radix-map/corpus32_binary_and_empty_keys, radix-map/get_hit_batch32, radix-map/get_hit_single, radix-map/get_miss_batch32, radix-map/get_miss_single |
| `RadixMap::insert` | radix-map/insert_existing_single, radix-map/insert_new_batch32, radix-map/insert_new_single |
| `RadixMap::is_empty` | radix-map/is_empty |
| `RadixMap::iter` | radix-map/cursor_keys_full, radix-map/cursor_values_full, radix-map/iter_full, radix-map/iter_prefix32, radix-map/try_next_full, radix-map/try_next_key_full |
| `RadixMap::keys` | radix-map/keys_full, radix-map/keys_try_next_full |
| `RadixMap::last` | radix-map/last |
| `RadixMap::len` | radix-map/len |
| `RadixMap::longest_prefix` | radix-map/corpus32_longest_prefix, radix-map/longest_prefix_hit, radix-map/longest_prefix_miss |
| `RadixMap::new` | radix-map/new_empty |
| `RadixMap::page` | radix-map/page_first32, radix-map/page_seek75_next32 |
| `RadixMap::prefix` | radix-map/corpus32_prefix_branching, radix-map/corpus32_prefix_continuation, radix-map/prefix_miss, radix-map/prefix_page32 |
| `RadixMap::prefix_iter` | radix-map/prefix_iter_group |
| `RadixMap::put` | radix-map/put_existing_single, radix-map/put_new_single |
| `RadixMap::range` | radix-map/corpus32_range, radix-map/range_seek75_page32 |
| `RadixMap::range_iter` | radix-map/range_iter_seek75_page32 |
| `RadixMap::remove` | radix-map/remove_hit_single, radix-map/remove_miss_single |
| `RadixMap::storage` | radix-map/storage |
| `RadixMap::swap` | radix-map/swap_existing_single, radix-map/swap_new_single |
| `RadixMap::take` | radix-map/take_hit_single, radix-map/take_miss_single |
| `RadixMap::values` | radix-map/values_full, radix-map/values_try_next_full |
| `RadixValues::next` | radix-map/cursor_values_full, radix-map/values_full |
| `RadixValues::try_next` | radix-map/values_try_next_full |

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
- Archived raw-file SHA-256: `6c42fc777453d1e64565d3a70be69840ebf0240f4beaae56900cdcf105f84f18` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [radix-map-retained](artifacts/radix-map-retained.wasm) | 1,091,956 | `b674213a546520867b8381767a0c6ecae671fbe78965c461683c533da9a7c1f2` |
| [radix-map-stable](artifacts/radix-map-stable.wasm) | 1,092,009 | `1c1c66cb5c1c384d7957bed9afcede1419565ccb4b4c85827d4abb4eb62387d3` |
