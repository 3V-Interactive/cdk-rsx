# cdk-rsx collection API benchmark — 2026-10-17 04:00:08 UTC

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

**Hash partition probe:** insert_partition_boundary_probe inserts key100123 at every size; independently selected to split a local hash leaf only at100000 in this fixture

## Instructions

Body/inner columns are total instructions for the case; `/unit` columns use the declared normalization. Min/max over trials are retained in CSV.

| Collection | Placement | Size | Case | Count / unit | Messages | Body total | Inner total | Body/unit | Inner/unit |
|---|---|---:|---|---|---:|---:|---:|---:|---:|
| radix-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 7,664,262 | 7,578,872 | 76,642.62 | 75,788.72 |
| radix-map | retained | 100 | clear_step32 | 32 / entries | 1 | 2,831,784 | 2,746,394 | 88,493.25 | 85,824.81 |
| radix-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 177,208 | 92,318 | 177,208 | 92,318 |
| radix-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 176,485 | 91,595 | 176,485 | 91,595 |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 182,089 | 97,199 | 60,696.33 | 32,399.67 |
| radix-map | retained | 100 | corpus32_longest_prefix | 1 / calls | 1 | 187,563 | 102,289 | 187,563 | 102,289 |
| radix-map | retained | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 422,992 | 337,638 | 16,268.92 | 12,986.08 |
| radix-map | retained | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 396,923 | 311,470 | 19,846.15 | 15,573.50 |
| radix-map | retained | 100 | corpus32_range | 15 / auxiliary entries | 1 | 342,518 | 257,029 | 22,834.53 | 17,135.27 |
| radix-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 433,126 | 348,236 | 4,331.26 | 3,482.36 |
| radix-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 405,545 | 320,655 | 4,055.45 | 3,206.55 |
| radix-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 381,995 | 296,605 | 381,995 | 296,605 |
| radix-map | retained | 100 | first | 1 / calls | 1 | 199,235 | 114,345 | 199,235 | 114,345 |
| radix-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 269,251 | 184,361 | 8,414.09 | 5,761.28 |
| radix-map | retained | 100 | get_hit_single | 1 / calls | 1 | 177,695 | 92,805 | 177,695 | 92,805 |
| radix-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 230,595 | 145,705 | 7,206.09 | 4,553.28 |
| radix-map | retained | 100 | get_miss_single | 1 / calls | 1 | 176,487 | 91,597 | 176,487 | 91,597 |
| radix-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 379,461 | 294,071 | 379,461 | 294,071 |
| radix-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,644,261 | 1,558,871 | 51,383.16 | 48,714.72 |
| radix-map | retained | 100 | insert_new_single | 1 / calls | 1 | 388,359 | 302,969 | 388,359 | 302,969 |
| radix-map | retained | 100 | is_empty | 1 / calls | 1 | 95,336 | 10,446 | 95,336 | 10,446 |
| radix-map | retained | 100 | iter_full | 100 / entries | 1 | 483,793 | 398,903 | 4,837.93 | 3,989.03 |
| radix-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 287,613 | 202,723 | 8,987.91 | 6,335.09 |
| radix-map | retained | 100 | keys_full | 100 / entries | 1 | 433,410 | 348,520 | 4,334.10 | 3,485.20 |
| radix-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 430,885 | 345,995 | 4,308.85 | 3,459.95 |
| radix-map | retained | 100 | last | 1 / calls | 1 | 195,485 | 110,595 | 195,485 | 110,595 |
| radix-map | retained | 100 | len | 1 / calls | 1 | 95,323 | 10,433 | 95,323 | 10,433 |
| radix-map | retained | 100 | longest_prefix_hit | 1 / calls | 1 | 179,208 | 94,318 | 179,208 | 94,318 |
| radix-map | retained | 100 | longest_prefix_miss | 1 / calls | 1 | 176,063 | 91,173 | 176,063 | 91,173 |
| radix-map | retained | 100 | new_empty | 1 / calls | 1 | 245,140 | 157,865 | 245,140 | 157,865 |
| radix-map | retained | 100 | page_first32 | 32 / entries | 1 | 295,445 | 210,555 | 9,232.66 | 6,579.84 |
| radix-map | retained | 100 | page_seek75_next32 | 24 / entries | 1 | 332,488 | 247,598 | 13,853.67 | 10,316.58 |
| radix-map | retained | 100 | populate | 100 / entry | 1 | 3,387,623 | 3,302,010 | 33,876.23 | 33,020.10 |
| radix-map | retained | 100 | prefix_iter_group | 100 / entries | 1 | 600,414 | 515,524 | 6,004.14 | 5,155.24 |
| radix-map | retained | 100 | prefix_miss | 1 / calls | 1 | 214,631 | 129,741 | 214,631 | 129,741 |
| radix-map | retained | 100 | prefix_page32 | 32 / entries | 1 | 335,114 | 250,224 | 10,472.31 | 7,819.50 |
| radix-map | retained | 100 | put_existing_single | 1 / calls | 1 | 378,748 | 293,358 | 378,748 | 293,358 |
| radix-map | retained | 100 | put_new_single | 1 / calls | 1 | 387,646 | 302,256 | 387,646 | 302,256 |
| radix-map | retained | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 368,762 | 283,872 | 14,750.48 | 11,354.88 |
| radix-map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 372,003 | 287,113 | 14,880.12 | 11,484.52 |
| radix-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 391,810 | 306,420 | 391,810 | 306,420 |
| radix-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 192,812 | 107,422 | 192,812 | 107,422 |
| radix-map | retained | 100 | storage | 1 / calls | 1 | 94,514 | 9,624 | 94,514 | 9,624 |
| radix-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 381,982 | 296,592 | 381,982 | 296,592 |
| radix-map | retained | 100 | swap_new_single | 1 / calls | 1 | 389,709 | 304,319 | 389,709 | 304,319 |
| radix-map | retained | 100 | take_hit_single | 1 / calls | 1 | 394,334 | 308,944 | 394,334 | 308,944 |
| radix-map | retained | 100 | take_miss_single | 1 / calls | 1 | 176,221 | 90,831 | 176,221 | 90,831 |
| radix-map | retained | 100 | try_next_full | 100 / entries | 1 | 480,760 | 395,870 | 4,807.60 | 3,958.70 |
| radix-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 430,569 | 345,679 | 4,305.69 | 3,456.79 |
| radix-map | retained | 100 | values_full | 100 / entries | 1 | 405,911 | 321,021 | 4,059.11 | 3,210.21 |
| radix-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 404,469 | 319,579 | 4,044.69 | 3,195.79 |
| radix-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 1,029,314,430 | 1,028,460,530 | 102,931.44 | 102,846.05 |
| radix-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 7,179,187 | 7,093,797 | 224,349.59 | 221,681.16 |
| radix-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 258,159 | 173,269 | 258,159 | 173,269 |
| radix-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 97,568 | 12,678 | 97,568 | 12,678 |
| radix-map | retained | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 182,089 | 97,199 | 60,696.33 | 32,399.67 |
| radix-map | retained | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 187,380 | 102,127 | 187,380 | 102,127 |
| radix-map | retained | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 423,867 | 338,359 | 16,302.58 | 13,013.81 |
| radix-map | retained | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 396,735 | 311,227 | 19,836.75 | 15,561.35 |
| radix-map | retained | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 342,083 | 256,954 | 22,805.53 | 17,130.27 |
| radix-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 28,843,649 | 28,758,759 | 2,884.36 | 2,875.88 |
| radix-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 23,847,208 | 23,762,318 | 2,384.72 | 2,376.23 |
| radix-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 633,093 | 547,703 | 633,093 | 547,703 |
| radix-map | retained | 10,000 | first | 1 / calls | 1 | 288,768 | 203,878 | 288,768 | 203,878 |
| radix-map | retained | 10,000 | get_hit_batch32 | 32 / keys | 1 | 1,820,729 | 1,735,839 | 56,897.78 | 54,244.97 |
| radix-map | retained | 10,000 | get_hit_single | 1 / calls | 1 | 258,646 | 173,756 | 258,646 | 173,756 |
| radix-map | retained | 10,000 | get_miss_batch32 | 32 / keys | 1 | 186,132 | 101,242 | 5,816.62 | 3,163.81 |
| radix-map | retained | 10,000 | get_miss_single | 1 / calls | 1 | 97,570 | 12,680 | 97,570 | 12,680 |
| radix-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 629,608 | 544,218 | 629,608 | 544,218 |
| radix-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 1,901,950 | 1,816,182 | 59,435.94 | 56,755.69 |
| radix-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 559,727 | 473,866 | 559,727 | 473,866 |
| radix-map | retained | 10,000 | is_empty | 1 / calls | 1 | 95,456 | 10,566 | 95,456 | 10,566 |
| radix-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 31,667,216 | 31,582,326 | 3,166.72 | 3,158.23 |
| radix-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,817,026 | 1,732,136 | 56,782.06 | 54,129.25 |
| radix-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 26,597,533 | 26,512,643 | 2,659.75 | 2,651.26 |
| radix-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 28,633,508 | 28,548,618 | 2,863.35 | 2,854.86 |
| radix-map | retained | 10,000 | last | 1 / calls | 1 | 188,086 | 103,196 | 188,086 | 103,196 |
| radix-map | retained | 10,000 | len | 1 / calls | 1 | 95,443 | 10,553 | 95,443 | 10,553 |
| radix-map | retained | 10,000 | longest_prefix_hit | 1 / calls | 1 | 260,050 | 175,160 | 260,050 | 175,160 |
| radix-map | retained | 10,000 | longest_prefix_miss | 1 / calls | 1 | 97,148 | 12,258 | 97,148 | 12,258 |
| radix-map | retained | 10,000 | new_empty | 1 / calls | 1 | 245,140 | 157,865 | 245,140 | 157,865 |
| radix-map | retained | 10,000 | page_first32 | 32 / entries | 1 | 1,825,839 | 1,740,819 | 57,057.47 | 54,400.59 |
| radix-map | retained | 10,000 | page_seek75_next32 | 32 / entries | 1 | 1,745,594 | 1,660,574 | 54,549.81 | 51,892.94 |
| radix-map | retained | 10,000 | populate | 10,000 / entry | 20 | 576,322,887 | 574,612,954 | 57,632.29 | 57,461.30 |
| radix-map | retained | 10,000 | prefix_iter_group | 256 / entries | 1 | 3,090,223 | 3,005,333 | 12,071.18 | 11,739.58 |
| radix-map | retained | 10,000 | prefix_miss | 1 / calls | 1 | 113,393 | 28,503 | 113,393 | 28,503 |
| radix-map | retained | 10,000 | prefix_page32 | 32 / entries | 1 | 1,638,486 | 1,553,466 | 51,202.69 | 48,545.81 |
| radix-map | retained | 10,000 | put_existing_single | 1 / calls | 1 | 628,895 | 543,505 | 628,895 | 543,505 |
| radix-map | retained | 10,000 | put_new_single | 1 / calls | 1 | 559,014 | 473,153 | 559,014 | 473,153 |
| radix-map | retained | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 1,790,933 | 1,706,043 | 55,966.66 | 53,313.84 |
| radix-map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 1,791,758 | 1,706,738 | 55,992.44 | 53,335.56 |
| radix-map | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 581,649 | 496,259 | 581,649 | 496,259 |
| radix-map | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 106,423 | 21,033 | 106,423 | 21,033 |
| radix-map | retained | 10,000 | storage | 1 / calls | 1 | 94,514 | 9,624 | 94,514 | 9,624 |
| radix-map | retained | 10,000 | swap_existing_single | 1 / calls | 1 | 633,080 | 547,690 | 633,080 | 547,690 |
| radix-map | retained | 10,000 | swap_new_single | 1 / calls | 1 | 562,160 | 476,299 | 562,160 | 476,299 |
| radix-map | retained | 10,000 | take_hit_single | 1 / calls | 1 | 585,124 | 499,734 | 585,124 | 499,734 |
| radix-map | retained | 10,000 | take_miss_single | 1 / calls | 1 | 97,304 | 11,914 | 97,304 | 11,914 |
| radix-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 31,406,783 | 31,321,893 | 3,140.68 | 3,132.19 |
| radix-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 28,633,192 | 28,548,302 | 2,863.32 | 2,854.83 |
| radix-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 23,847,574 | 23,762,684 | 2,384.76 | 2,376.27 |
| radix-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 23,786,732 | 23,701,842 | 2,378.67 | 2,370.18 |
| radix-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 17,884,190,808 | 17,875,822,588 | 178,841.91 | 178,758.23 |
| radix-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 10,449,572 | 10,364,182 | 326,549.12 | 323,880.69 |
| radix-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 338,770 | 253,880 | 338,770 | 253,880 |
| radix-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 258,047 | 173,157 | 258,047 | 173,157 |
| radix-map | retained | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 182,089 | 97,199 | 60,696.33 | 32,399.67 |
| radix-map | retained | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 187,380 | 102,127 | 187,380 | 102,127 |
| radix-map | retained | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 423,867 | 338,359 | 16,302.58 | 13,013.81 |
| radix-map | retained | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 396,735 | 311,227 | 19,836.75 | 15,561.35 |
| radix-map | retained | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 342,083 | 256,954 | 22,805.53 | 17,130.27 |
| radix-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 286,588,111 | 286,503,221 | 2,865.88 | 2,865.03 |
| radix-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 236,588,423 | 236,503,533 | 2,365.88 | 2,365.04 |
| radix-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 730,496 | 645,106 | 730,496 | 645,106 |
| radix-map | retained | 100,000 | first | 1 / calls | 1 | 385,836 | 300,946 | 385,836 | 300,946 |
| radix-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 4,640,116 | 4,555,226 | 145,003.62 | 142,350.81 |
| radix-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 339,257 | 254,367 | 339,257 | 254,367 |
| radix-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 361,460 | 276,570 | 11,295.62 | 8,642.81 |
| radix-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 258,049 | 173,159 | 258,049 | 173,159 |
| radix-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 726,400 | 641,010 | 726,400 | 641,010 |
| radix-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 3,741,479 | 3,656,089 | 116,921.22 | 114,252.78 |
| radix-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 754,930 | 669,540 | 754,930 | 669,540 |
| radix-map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,456 | 10,566 | 95,456 | 10,566 |
| radix-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 337,287,872 | 337,202,982 | 3,372.88 | 3,372.03 |
| radix-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,561,192 | 2,476,302 | 80,037.25 | 77,384.44 |
| radix-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 286,588,189 | 286,503,299 | 2,865.88 | 2,865.03 |
| radix-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 284,487,970 | 284,403,080 | 2,844.88 | 2,844.03 |
| radix-map | retained | 100,000 | last | 1 / calls | 1 | 375,034 | 290,144 | 375,034 | 290,144 |
| radix-map | retained | 100,000 | len | 1 / calls | 1 | 95,443 | 10,553 | 95,443 | 10,553 |
| radix-map | retained | 100,000 | longest_prefix_hit | 1 / calls | 1 | 340,663 | 255,773 | 340,663 | 255,773 |
| radix-map | retained | 100,000 | longest_prefix_miss | 1 / calls | 1 | 257,629 | 172,739 | 257,629 | 172,739 |
| radix-map | retained | 100,000 | new_empty | 1 / calls | 1 | 245,140 | 157,865 | 245,140 | 157,865 |
| radix-map | retained | 100,000 | page_first32 | 32 / entries | 1 | 2,562,844 | 2,477,824 | 80,088.88 | 77,432 |
| radix-map | retained | 100,000 | page_seek75_next32 | 32 / entries | 1 | 3,088,677 | 3,003,657 | 96,521.16 | 93,864.28 |
| radix-map | retained | 100,000 | populate | 100,000 / entry | 196 | 11,432,487,335 | 11,415,723,825 | 114,324.87 | 114,157.24 |
| radix-map | retained | 100,000 | prefix_iter_group | 256 / entries | 1 | 13,799,637 | 13,714,747 | 53,904.83 | 53,573.23 |
| radix-map | retained | 100,000 | prefix_miss | 1 / calls | 1 | 103,510 | 18,620 | 103,510 | 18,620 |
| radix-map | retained | 100,000 | prefix_page32 | 32 / entries | 1 | 2,908,045 | 2,823,025 | 90,876.41 | 88,219.53 |
| radix-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 725,687 | 640,297 | 725,687 | 640,297 |
| radix-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 754,217 | 668,827 | 754,217 | 668,827 |
| radix-map | retained | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 3,090,573 | 3,005,683 | 96,580.41 | 93,927.59 |
| radix-map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 3,091,652 | 3,006,632 | 96,614.12 | 93,957.25 |
| radix-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 782,274 | 696,884 | 782,274 | 696,884 |
| radix-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 293,497 | 208,107 | 293,497 | 208,107 |
| radix-map | retained | 100,000 | storage | 1 / calls | 1 | 94,514 | 9,624 | 94,514 | 9,624 |
| radix-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 730,483 | 645,093 | 730,483 | 645,093 |
| radix-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 757,842 | 672,452 | 757,842 | 672,452 |
| radix-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 786,360 | 700,970 | 786,360 | 700,970 |
| radix-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 257,783 | 172,393 | 257,783 | 172,393 |
| radix-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 334,687,439 | 334,602,549 | 3,346.87 | 3,346.03 |
| radix-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 284,487,654 | 284,402,764 | 2,844.88 | 2,844.03 |
| radix-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 236,588,583 | 236,503,693 | 2,365.89 | 2,365.04 |
| radix-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 235,987,947 | 235,903,057 | 2,359.88 | 2,359.03 |
| radix-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 8,690,481 | 8,604,741 | 86,904.81 | 86,047.41 |
| radix-map | stable | 100 | clear_step32 | 32 / entries | 1 | 3,168,368 | 3,082,628 | 99,011.50 | 96,332.12 |
| radix-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 103,868 | 18,628 | 103,868 | 18,628 |
| radix-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 102,985 | 17,745 | 102,985 | 17,745 |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 184,492 | 99,380 | 61,497.33 | 33,126.67 |
| radix-map | stable | 100 | corpus32_longest_prefix | 1 / calls | 1 | 272,436 | 186,940 | 272,436 | 186,940 |
| radix-map | stable | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 526,976 | 441,079 | 20,268.31 | 16,964.58 |
| radix-map | stable | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 496,176 | 410,606 | 24,808.80 | 20,530.30 |
| radix-map | stable | 100 | corpus32_range | 15 / auxiliary entries | 1 | 438,708 | 352,951 | 29,247.20 | 23,530.07 |
| radix-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 455,630 | 370,390 | 4,556.30 | 3,703.90 |
| radix-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 458,059 | 372,819 | 4,580.59 | 3,728.19 |
| radix-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 391,139 | 305,399 | 391,139 | 305,399 |
| radix-map | stable | 100 | first | 1 / calls | 1 | 206,011 | 120,771 | 206,011 | 120,771 |
| radix-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 422,313 | 337,073 | 13,197.28 | 10,533.53 |
| radix-map | stable | 100 | get_hit_single | 1 / calls | 1 | 184,471 | 99,231 | 184,471 | 99,231 |
| radix-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 305,575 | 220,335 | 9,549.22 | 6,885.47 |
| radix-map | stable | 100 | get_miss_single | 1 / calls | 1 | 102,991 | 17,751 | 102,991 | 17,751 |
| radix-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 384,116 | 298,376 | 384,116 | 298,376 |
| radix-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 1,682,904 | 1,597,164 | 52,590.75 | 49,911.38 |
| radix-map | stable | 100 | insert_new_single | 1 / calls | 1 | 392,809 | 307,069 | 392,809 | 307,069 |
| radix-map | stable | 100 | is_empty | 1 / calls | 1 | 96,320 | 11,094 | 96,320 | 11,094 |
| radix-map | stable | 100 | iter_full | 100 / entries | 1 | 536,307 | 451,067 | 5,363.07 | 4,510.67 |
| radix-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 308,711 | 223,471 | 9,647.22 | 6,983.47 |
| radix-map | stable | 100 | keys_full | 100 / entries | 1 | 455,914 | 370,674 | 4,559.14 | 3,706.74 |
| radix-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 453,389 | 368,149 | 4,533.89 | 3,681.49 |
| radix-map | stable | 100 | last | 1 / calls | 1 | 202,261 | 117,021 | 202,261 | 117,021 |
| radix-map | stable | 100 | len | 1 / calls | 1 | 96,307 | 11,081 | 96,307 | 11,081 |
| radix-map | stable | 100 | longest_prefix_hit | 1 / calls | 1 | 185,984 | 100,744 | 185,984 | 100,744 |
| radix-map | stable | 100 | longest_prefix_miss | 1 / calls | 1 | 102,567 | 17,327 | 102,567 | 17,327 |
| radix-map | stable | 100 | new_empty | 1 / calls | 1 | 407,481 | 319,984 | 407,481 | 319,984 |
| radix-map | stable | 100 | page_first32 | 32 / entries | 1 | 316,554 | 231,303 | 9,892.31 | 7,228.22 |
| radix-map | stable | 100 | page_seek75_next32 | 24 / entries | 1 | 349,595 | 264,344 | 14,566.46 | 11,014.33 |
| radix-map | stable | 100 | populate | 100 / entry | 1 | 3,535,243 | 3,449,172 | 35,352.43 | 34,491.72 |
| radix-map | stable | 100 | prefix_iter_group | 100 / entries | 1 | 674,784 | 589,544 | 6,747.84 | 5,895.44 |
| radix-map | stable | 100 | prefix_miss | 1 / calls | 1 | 140,664 | 55,424 | 140,664 | 55,424 |
| radix-map | stable | 100 | prefix_page32 | 32 / entries | 1 | 355,783 | 270,532 | 11,118.22 | 8,454.12 |
| radix-map | stable | 100 | put_existing_single | 1 / calls | 1 | 383,403 | 297,663 | 383,403 | 297,663 |
| radix-map | stable | 100 | put_new_single | 1 / calls | 1 | 392,096 | 306,356 | 392,096 | 306,356 |
| radix-map | stable | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 386,498 | 301,258 | 15,459.92 | 12,050.32 |
| radix-map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 389,553 | 304,302 | 15,582.12 | 12,172.08 |
| radix-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 401,919 | 316,179 | 401,919 | 316,179 |
| radix-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 199,266 | 113,526 | 199,266 | 113,526 |
| radix-map | stable | 100 | storage | 1 / calls | 1 | 95,498 | 10,272 | 95,498 | 10,272 |
| radix-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 391,126 | 305,386 | 391,126 | 305,386 |
| radix-map | stable | 100 | swap_new_single | 1 / calls | 1 | 396,142 | 310,402 | 396,142 | 310,402 |
| radix-map | stable | 100 | take_hit_single | 1 / calls | 1 | 409,161 | 323,421 | 409,161 | 323,421 |
| radix-map | stable | 100 | take_miss_single | 1 / calls | 1 | 182,675 | 96,935 | 182,675 | 96,935 |
| radix-map | stable | 100 | try_next_full | 100 / entries | 1 | 533,274 | 448,034 | 5,332.74 | 4,480.34 |
| radix-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 453,073 | 367,833 | 4,530.73 | 3,678.33 |
| radix-map | stable | 100 | values_full | 100 / entries | 1 | 458,425 | 373,185 | 4,584.25 | 3,731.85 |
| radix-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 456,983 | 371,743 | 4,569.83 | 3,717.43 |
| radix-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 1,172,283,033 | 1,171,425,633 | 117,228.30 | 117,142.56 |
| radix-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 7,309,222 | 7,223,482 | 228,413.19 | 225,733.81 |
| radix-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 106,612 | 21,389 | 106,612 | 21,389 |
| radix-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 101,697 | 16,440 | 101,697 | 16,440 |
| radix-map | stable | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 184,698 | 99,500 | 61,566 | 33,166.67 |
| radix-map | stable | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 272,249 | 186,774 | 272,249 | 186,774 |
| radix-map | stable | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 532,090 | 446,388 | 20,465 | 17,168.77 |
| radix-map | stable | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 498,308 | 412,827 | 24,915.40 | 20,641.35 |
| radix-map | stable | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 440,194 | 354,594 | 29,346.27 | 23,639.60 |
| radix-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 30,700,631 | 30,615,391 | 3,070.06 | 3,061.54 |
| radix-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 28,718,462 | 28,633,222 | 2,871.85 | 2,863.32 |
| radix-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 805,632 | 719,892 | 805,632 | 719,892 |
| radix-map | stable | 10,000 | first | 1 / calls | 1 | 218,308 | 133,068 | 218,308 | 133,068 |
| radix-map | stable | 10,000 | get_hit_batch32 | 32 / keys | 1 | 1,679,075 | 1,593,953 | 52,471.09 | 49,811.03 |
| radix-map | stable | 10,000 | get_hit_single | 1 / calls | 1 | 188,263 | 103,023 | 188,263 | 103,023 |
| radix-map | stable | 10,000 | get_miss_batch32 | 32 / keys | 1 | 320,150 | 235,038 | 10,004.69 | 7,344.94 |
| radix-map | stable | 10,000 | get_miss_single | 1 / calls | 1 | 101,699 | 16,442 | 101,699 | 16,442 |
| radix-map | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 716,749 | 631,009 | 716,749 | 631,009 |
| radix-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 2,055,385 | 1,969,321 | 64,230.78 | 61,541.28 |
| radix-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 720,288 | 634,060 | 720,288 | 634,060 |
| radix-map | stable | 10,000 | is_empty | 1 / calls | 1 | 96,440 | 11,214 | 96,440 | 11,214 |
| radix-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 36,538,470 | 36,453,230 | 3,653.85 | 3,645.32 |
| radix-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,680,888 | 1,595,648 | 52,527.75 | 49,864 |
| radix-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 28,454,515 | 28,369,275 | 2,845.45 | 2,836.93 |
| radix-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 30,490,490 | 30,405,250 | 3,049.05 | 3,040.53 |
| radix-map | stable | 10,000 | last | 1 / calls | 1 | 192,456 | 107,199 | 192,456 | 107,199 |
| radix-map | stable | 10,000 | len | 1 / calls | 1 | 96,427 | 11,201 | 96,427 | 11,201 |
| radix-map | stable | 10,000 | longest_prefix_hit | 1 / calls | 1 | 188,615 | 103,379 | 188,615 | 103,379 |
| radix-map | stable | 10,000 | longest_prefix_miss | 1 / calls | 1 | 101,273 | 16,016 | 101,273 | 16,016 |
| radix-map | stable | 10,000 | new_empty | 1 / calls | 1 | 407,481 | 319,984 | 407,481 | 319,984 |
| radix-map | stable | 10,000 | page_first32 | 32 / entries | 1 | 1,689,189 | 1,603,938 | 52,787.16 | 50,123.06 |
| radix-map | stable | 10,000 | page_seek75_next32 | 32 / entries | 1 | 1,690,155 | 1,604,904 | 52,817.34 | 50,153.25 |
| radix-map | stable | 10,000 | populate | 10,000 / entry | 20 | 613,171,330 | 611,456,534 | 61,317.13 | 61,145.65 |
| radix-map | stable | 10,000 | prefix_iter_group | 256 / entries | 1 | 3,297,391 | 3,212,151 | 12,880.43 | 12,547.46 |
| radix-map | stable | 10,000 | prefix_miss | 1 / calls | 1 | 117,187 | 31,930 | 117,187 | 31,930 |
| radix-map | stable | 10,000 | prefix_page32 | 32 / entries | 1 | 1,742,952 | 1,657,701 | 54,467.25 | 51,803.16 |
| radix-map | stable | 10,000 | put_existing_single | 1 / calls | 1 | 716,036 | 630,296 | 716,036 | 630,296 |
| radix-map | stable | 10,000 | put_new_single | 1 / calls | 1 | 719,575 | 633,347 | 719,575 | 633,347 |
| radix-map | stable | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 1,734,599 | 1,649,359 | 54,206.22 | 51,542.47 |
| radix-map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 1,736,884 | 1,651,633 | 54,277.62 | 51,613.53 |
| radix-map | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 754,889 | 669,149 | 754,889 | 669,149 |
| radix-map | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 190,471 | 104,714 | 190,471 | 104,714 |
| radix-map | stable | 10,000 | storage | 1 / calls | 1 | 95,498 | 10,272 | 95,498 | 10,272 |
| radix-map | stable | 10,000 | swap_existing_single | 1 / calls | 1 | 805,619 | 719,879 | 805,619 | 719,879 |
| radix-map | stable | 10,000 | swap_new_single | 1 / calls | 1 | 724,106 | 637,878 | 724,106 | 637,878 |
| radix-map | stable | 10,000 | take_hit_single | 1 / calls | 1 | 763,991 | 678,251 | 763,991 | 678,251 |
| radix-map | stable | 10,000 | take_miss_single | 1 / calls | 1 | 181,383 | 95,626 | 181,383 | 95,626 |
| radix-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 36,278,037 | 36,192,797 | 3,627.80 | 3,619.28 |
| radix-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 30,490,174 | 30,404,934 | 3,049.02 | 3,040.49 |
| radix-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 28,718,828 | 28,633,588 | 2,871.88 | 2,863.36 |
| radix-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 28,657,986 | 28,572,746 | 2,865.80 | 2,857.27 |
| radix-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 19,758,161,806 | 19,749,759,286 | 197,581.62 | 197,497.59 |
| radix-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 11,389,345 | 11,303,605 | 355,917.03 | 353,237.66 |
| radix-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 108,109 | 22,886 | 108,109 | 22,886 |
| radix-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 107,226 | 22,003 | 107,226 | 22,003 |
| radix-map | stable | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 184,698 | 99,500 | 61,566 | 33,166.67 |
| radix-map | stable | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 272,249 | 186,774 | 272,249 | 186,774 |
| radix-map | stable | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 532,090 | 446,388 | 20,465 | 17,168.77 |
| radix-map | stable | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 498,308 | 412,827 | 24,915.40 | 20,641.35 |
| radix-map | stable | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 440,194 | 354,594 | 29,346.27 | 23,639.60 |
| radix-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 304,314,483 | 304,229,243 | 3,043.14 | 3,042.29 |
| radix-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 284,459,225 | 284,373,985 | 2,844.59 | 2,843.74 |
| radix-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 825,753 | 740,013 | 825,753 | 740,013 |
| radix-map | stable | 100,000 | first | 1 / calls | 1 | 235,052 | 149,812 | 235,052 | 149,812 |
| radix-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 3,034,698 | 2,949,576 | 94,834.31 | 92,174.25 |
| radix-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 188,473 | 103,233 | 188,473 | 103,233 |
| radix-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 660,208 | 575,086 | 20,631.50 | 17,971.44 |
| radix-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 106,993 | 21,753 | 106,993 | 21,753 |
| radix-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 734,393 | 648,653 | 734,393 | 648,653 |
| radix-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 4,208,704 | 4,123,082 | 131,522 | 128,846.31 |
| radix-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 845,163 | 759,423 | 845,163 | 759,423 |
| radix-map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,440 | 11,214 | 96,440 | 11,214 |
| radix-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 385,158,674 | 385,073,434 | 3,851.59 | 3,850.73 |
| radix-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,584,730 | 2,499,490 | 80,772.81 | 78,109.06 |
| radix-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 304,314,561 | 304,229,321 | 3,043.15 | 3,042.29 |
| radix-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 302,214,342 | 302,129,102 | 3,022.14 | 3,021.29 |
| radix-map | stable | 100,000 | last | 1 / calls | 1 | 224,250 | 139,010 | 224,250 | 139,010 |
| radix-map | stable | 100,000 | len | 1 / calls | 1 | 96,427 | 11,201 | 96,427 | 11,201 |
| radix-map | stable | 100,000 | longest_prefix_hit | 1 / calls | 1 | 190,114 | 104,878 | 190,114 | 104,878 |
| radix-map | stable | 100,000 | longest_prefix_miss | 1 / calls | 1 | 106,808 | 21,572 | 106,808 | 21,572 |
| radix-map | stable | 100,000 | new_empty | 1 / calls | 1 | 407,481 | 319,984 | 407,481 | 319,984 |
| radix-map | stable | 100,000 | page_first32 | 32 / entries | 1 | 2,586,382 | 2,501,012 | 80,824.44 | 78,156.62 |
| radix-map | stable | 100,000 | page_seek75_next32 | 32 / entries | 1 | 2,716,430 | 2,631,060 | 84,888.44 | 82,220.62 |
| radix-map | stable | 100,000 | populate | 100,000 / entry | 196 | 12,219,367,522 | 12,202,560,692 | 122,193.68 | 122,025.61 |
| radix-map | stable | 100,000 | prefix_iter_group | 256 / entries | 1 | 13,286,425 | 13,201,185 | 51,900.10 | 51,567.13 |
| radix-map | stable | 100,000 | prefix_miss | 1 / calls | 1 | 104,694 | 19,468 | 104,694 | 19,468 |
| radix-map | stable | 100,000 | prefix_page32 | 32 / entries | 1 | 3,011,349 | 2,925,979 | 94,104.66 | 91,436.84 |
| radix-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 733,680 | 647,940 | 733,680 | 647,940 |
| radix-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 844,450 | 758,710 | 844,450 | 758,710 |
| radix-map | stable | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 2,791,146 | 2,705,906 | 87,223.31 | 84,559.56 |
| radix-map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 2,799,446 | 2,714,076 | 87,482.69 | 84,814.88 |
| radix-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 798,063 | 712,323 | 798,063 | 712,323 |
| radix-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 223,838 | 138,098 | 223,838 | 138,098 |
| radix-map | stable | 100,000 | storage | 1 / calls | 1 | 95,498 | 10,272 | 95,498 | 10,272 |
| radix-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 825,740 | 740,000 | 825,740 | 740,000 |
| radix-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 854,837 | 769,097 | 854,837 | 769,097 |
| radix-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 809,417 | 723,677 | 809,417 | 723,677 |
| radix-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 188,124 | 102,384 | 188,124 | 102,384 |
| radix-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 382,558,241 | 382,473,001 | 3,825.58 | 3,824.73 |
| radix-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 302,214,026 | 302,128,786 | 3,022.14 | 3,021.29 |
| radix-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 284,459,385 | 284,374,145 | 2,844.59 | 2,843.74 |
| radix-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 283,858,749 | 283,773,509 | 2,838.59 | 2,837.74 |

## Committed memory

Median before → after (net change) for each case. Full counters, all IC capacities and the median of each trial's maximum observed committed snapshot are in the memory CSVs. Missing counters remain unavailable.

| Collection | Placement | Size | Case | Wasm capacity bytes | Stable capacity bytes | Allocated block bytes |
|---|---|---:|---|---:|---:|---:|
| radix-map | retained | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 41,472 (-12,288) |
| radix-map | retained | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 69,376 → 69,376 (0) |
| radix-map | retained | 100 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 69,376 → 69,376 (0) |
| radix-map | retained | 100 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 69,376 → 69,376 (0) |
| radix-map | retained | 100 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 69,376 → 69,376 (0) |
| radix-map | retained | 100 | corpus32_range | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 69,376 → 69,376 (0) |
| radix-map | retained | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 57,856 (4,096) |
| radix-map | retained | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 54,272 (512) |
| radix-map | retained | 100 | page_first32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,712 → 53,760 (34,048) |
| radix-map | retained | 100 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | prefix_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 10,000 | clear_all_bounded | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 41,472 (-1,478,656) |
| radix-map | retained | 10,000 | clear_step32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | contains_key_hit | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | contains_key_miss | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | corpus32_binary_and_empty_keys | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,535,744 → 1,535,744 (0) |
| radix-map | retained | 10,000 | corpus32_longest_prefix | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,535,744 → 1,535,744 (0) |
| radix-map | retained | 10,000 | corpus32_prefix_branching | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,535,744 → 1,535,744 (0) |
| radix-map | retained | 10,000 | corpus32_prefix_continuation | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,535,744 → 1,535,744 (0) |
| radix-map | retained | 10,000 | corpus32_range | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,535,744 → 1,535,744 (0) |
| radix-map | retained | 10,000 | cursor_keys_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | cursor_values_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | edit_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | first | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | get_hit_batch32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | get_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | get_miss_batch32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | get_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | insert_existing_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | insert_new_batch32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,524,224 (4,096) |
| radix-map | retained | 10,000 | insert_new_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | is_empty | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | iter_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | iter_prefix32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | keys_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | keys_try_next_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | last | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | len | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | longest_prefix_hit | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | longest_prefix_miss | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | new_empty | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,640 (512) |
| radix-map | retained | 10,000 | page_first32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | page_seek75_next32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | populate | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 19,712 → 1,520,128 (1,500,416) |
| radix-map | retained | 10,000 | prefix_iter_group | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | prefix_miss | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | prefix_page32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | put_existing_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | put_new_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | range_iter_seek75_page32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | range_seek75_page32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | remove_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | remove_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | storage | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | swap_existing_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | swap_new_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | take_hit_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | take_miss_single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | try_next_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | try_next_key_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | values_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 10,000 | values_try_next_full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | retained | 100,000 | clear_all_bounded | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 41,472 (-14,819,328) |
| radix-map | retained | 100,000 | clear_step32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | contains_key_hit | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | contains_key_miss | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | corpus32_binary_and_empty_keys | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | retained | 100,000 | corpus32_longest_prefix | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | retained | 100,000 | corpus32_prefix_branching | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | retained | 100,000 | corpus32_prefix_continuation | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | retained | 100,000 | corpus32_range | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | retained | 100,000 | cursor_keys_full | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | cursor_values_full | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | edit_hit_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | first | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | get_hit_batch32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | get_hit_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | get_miss_batch32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | get_miss_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | insert_existing_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | insert_new_batch32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,864,896 (4,096) |
| radix-map | retained | 100,000 | insert_new_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | is_empty | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | iter_full | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | iter_prefix32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | keys_full | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | keys_try_next_full | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | last | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | len | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | longest_prefix_hit | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | longest_prefix_miss | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | new_empty | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,861,312 (512) |
| radix-map | retained | 100,000 | page_first32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | page_seek75_next32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | populate | 18,153,472 → 32,833,536 (14,680,064) | 65,536 → 65,536 (0) | 19,712 → 14,860,800 (14,841,088) |
| radix-map | retained | 100,000 | prefix_iter_group | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | prefix_miss | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | prefix_page32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | put_existing_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | put_new_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | range_iter_seek75_page32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | range_seek75_page32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | remove_hit_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | remove_miss_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | storage | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | swap_existing_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | swap_new_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | take_hit_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | take_miss_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | try_next_full | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | try_next_key_full | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | values_full | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | values_try_next_full | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 41,472 (-12,288) |
| radix-map | stable | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 69,376 → 69,376 (0) |
| radix-map | stable | 100 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 69,376 → 69,376 (0) |
| radix-map | stable | 100 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 69,376 → 69,376 (0) |
| radix-map | stable | 100 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 69,376 → 69,376 (0) |
| radix-map | stable | 100 | corpus32_range | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 69,376 → 69,376 (0) |
| radix-map | stable | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 57,856 (4,096) |
| radix-map | stable | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 54,272 (512) |
| radix-map | stable | 100 | page_first32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 53,760 (34,048) |
| radix-map | stable | 100 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | prefix_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 10,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 41,472 (-1,478,656) |
| radix-map | stable | 10,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,535,744 → 1,535,744 (0) |
| radix-map | stable | 10,000 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,535,744 → 1,535,744 (0) |
| radix-map | stable | 10,000 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,535,744 → 1,535,744 (0) |
| radix-map | stable | 10,000 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,535,744 → 1,535,744 (0) |
| radix-map | stable | 10,000 | corpus32_range | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,535,744 → 1,535,744 (0) |
| radix-map | stable | 10,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | first | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,524,224 (4,096) |
| radix-map | stable | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | keys_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | last | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | new_empty | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,640 (512) |
| radix-map | stable | 10,000 | page_first32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 19,712 → 1,520,128 (1,500,416) |
| radix-map | stable | 10,000 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | prefix_miss | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | storage | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | values_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 10,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,520,128 → 1,520,128 (0) |
| radix-map | stable | 100,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 41,472 (-14,819,328) |
| radix-map | stable | 100,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | stable | 100,000 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | stable | 100,000 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | stable | 100,000 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | stable | 100,000 | corpus32_range | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | stable | 100,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | first | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,864,896 (4,096) |
| radix-map | stable | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | keys_full | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | last | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | new_empty | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,861,312 (512) |
| radix-map | stable | 100,000 | page_first32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 16,056,320 (14,680,064) | 19,712 → 14,860,800 (14,841,088) |
| radix-map | stable | 100,000 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | prefix_miss | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | storage | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | values_full | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |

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
- Runner: `5394cc360c816df4725dedb0ac0f92481d06ca94769998b3c5eb0be4ab86cf8f`.
- PocketIC: `pocket-ic-server 16.0.0`; SHA-256 `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
- Toolchain: `rustc 1.101.0-nightly (7df81381d 2026-10-14) binary: rustc commit-hash: 7df81381d027710708209f36b98d11b1c88f8d2e commit-date: 2026-10-14 host: x86_64-unknown-linux-gnu release: 1.101.0-nightly LLVM version: 23.1.3`.
- Archived raw-file SHA-256: `8f6d1cece2a1387343bbfed393516afbc3035badd471efff4cf375db47e958f9` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [radix-map-retained](artifacts/radix-map-retained.wasm) | 1,081,896 | `750a481f8522458eb33514147eef511fd7f8209aed45cd7099790774b0c4c2a4` |
| [radix-map-stable](artifacts/radix-map-stable.wasm) | 1,081,949 | `6b9a4c7b2ff7252a98edcaa3913e0bee9a28171ac3fec4b5828b11147eb9295b` |
