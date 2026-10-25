# cdk-rsx collection API benchmark — 2026-10-17 11:20:49 UTC

Focused configuration (complete for the selected cases): 588 cases, 588 verified samples, 1,872 measured canister messages; 1 trial(s) per case. Sizes: 100, 10,000, 100,000. Placements: retained, stable.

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
| append-log | retained | 100 | append_batch32 | 32 / entry | 1 | 323,664 | 238,152 | 10,114.50 | 7,442.25 |
| append-log | retained | 100 | append_single | 1 / entry | 1 | 178,818 | 93,306 | 178,818 | 93,306 |
| append-log | retained | 100 | first_position | 1 / call | 1 | 95,170 | 10,280 | 95,170 | 10,280 |
| append-log | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 171,619 | 86,729 | 5,363.09 | 2,710.28 |
| append-log | retained | 100 | get_hit_single | 1 / entry | 1 | 97,093 | 12,203 | 97,093 | 12,203 |
| append-log | retained | 100 | get_miss_single | 1 / entry | 1 | 95,398 | 10,508 | 95,398 | 10,508 |
| append-log | retained | 100 | is_empty | 1 / call | 1 | 95,052 | 10,162 | 95,052 | 10,162 |
| append-log | retained | 100 | iter_all_false | 51 / entry | 1 | 110,075 | 25,185 | 2,158.33 | 493.82 |
| append-log | retained | 100 | iter_all_true | 100 / entry | 1 | 119,951 | 35,061 | 1,199.51 | 350.61 |
| append-log | retained | 100 | iter_any_hit | 51 / entry | 1 | 110,068 | 25,178 | 2,158.20 | 493.69 |
| append-log | retained | 100 | iter_any_miss | 100 / entry | 1 | 119,944 | 35,054 | 1,199.44 | 350.54 |
| append-log | retained | 100 | iter_find_middle | 51 / entry | 1 | 110,097 | 25,207 | 2,158.76 | 494.25 |
| append-log | retained | 100 | iter_find_miss | 100 / entry | 1 | 119,973 | 35,083 | 1,199.73 | 350.83 |
| append-log | retained | 100 | iter_from_end | 1 / call | 1 | 95,999 | 11,109 | 95,999 | 11,109 |
| append-log | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 104,978 | 20,088 | 3,280.56 | 627.75 |
| append-log | retained | 100 | iter_full | 100 / entry | 1 | 118,378 | 33,488 | 1,183.78 | 334.88 |
| append-log | retained | 100 | iter_prefix32 | 32 / entry | 1 | 104,592 | 19,702 | 3,268.50 | 615.69 |
| append-log | retained | 100 | iter_read_page32 | 32 / entry | 1 | 102,119 | 17,229 | 3,191.22 | 538.41 |
| append-log | retained | 100 | iter_remaining | 1 / call | 1 | 96,881 | 11,991 | 96,881 | 11,991 |
| append-log | retained | 100 | iter_size_hint | 1 / call | 1 | 96,596 | 11,706 | 96,596 | 11,706 |
| append-log | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 117,938 | 33,048 | 1,179.38 | 330.48 |
| append-log | retained | 100 | iter_try_next32 | 32 / entry | 1 | 104,337 | 19,447 | 3,260.53 | 607.72 |
| append-log | retained | 100 | len | 1 / call | 1 | 95,061 | 10,171 | 95,061 | 10,171 |
| append-log | retained | 100 | next_position | 1 / call | 1 | 95,170 | 10,280 | 95,170 | 10,280 |
| append-log | retained | 100 | populate | 100 / entry | 1 | 659,241 | 573,849 | 6,592.41 | 5,738.49 |
| append-log | retained | 100 | prune_before_budget256 | 100 / entry | 1 | 216,082 | 130,570 | 2,160.82 | 1,305.70 |
| append-log | retained | 100 | prune_before_budget32 | 32 / entry | 1 | 188,304 | 102,792 | 5,884.50 | 3,212.25 |
| append-log | retained | 100 | prune_before_noop | 1 / call | 1 | 95,173 | 9,661 | 95,173 | 9,661 |
| append-log | retained | 100 | prune_before_single | 1 / entry | 1 | 178,444 | 92,932 | 178,444 | 92,932 |
| append-log | retained | 100 | read_page_end | 1 / call | 1 | 94,773 | 9,883 | 94,773 | 9,883 |
| append-log | retained | 100 | read_page_middle32 | 32 / entry | 1 | 101,752 | 16,862 | 3,179.75 | 526.94 |
| append-log | retained | 100 | read_page_tail32 | 8 / entry | 1 | 98,314 | 13,424 | 12,289.25 | 1,678 |
| append-log | retained | 10,000 | append_batch32 | 32 / entry | 1 | 484,951 | 399,439 | 15,154.72 | 12,482.47 |
| append-log | retained | 10,000 | append_single | 1 / entry | 1 | 348,680 | 263,168 | 348,680 | 263,168 |
| append-log | retained | 10,000 | first_position | 1 / call | 1 | 95,170 | 10,280 | 95,170 | 10,280 |
| append-log | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 347,735 | 262,845 | 10,866.72 | 8,213.91 |
| append-log | retained | 10,000 | get_hit_single | 1 / entry | 1 | 177,455 | 92,565 | 177,455 | 92,565 |
| append-log | retained | 10,000 | get_miss_single | 1 / entry | 1 | 95,398 | 10,508 | 95,398 | 10,508 |
| append-log | retained | 10,000 | is_empty | 1 / call | 1 | 95,172 | 10,282 | 95,172 | 10,282 |
| append-log | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 1,248,192 | 1,163,302 | 249.59 | 232.61 |
| append-log | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 2,397,314 | 2,312,424 | 239.73 | 231.24 |
| append-log | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 1,248,185 | 1,163,295 | 249.59 | 232.61 |
| append-log | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 2,397,307 | 2,312,417 | 239.73 | 231.24 |
| append-log | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 1,248,210 | 1,163,320 | 249.59 | 232.62 |
| append-log | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 2,397,332 | 2,312,442 | 239.73 | 231.24 |
| append-log | retained | 10,000 | iter_from_end | 1 / call | 1 | 95,999 | 11,109 | 95,999 | 11,109 |
| append-log | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 185,390 | 100,500 | 5,793.44 | 3,140.62 |
| append-log | retained | 10,000 | iter_full | 10,000 / entry | 1 | 2,316,537 | 2,231,647 | 231.65 | 223.16 |
| append-log | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 104,549 | 19,659 | 3,267.16 | 614.34 |
| append-log | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 182,394 | 97,504 | 5,699.81 | 3,047 |
| append-log | retained | 10,000 | iter_remaining | 1 / call | 1 | 177,243 | 92,353 | 177,243 | 92,353 |
| append-log | retained | 10,000 | iter_size_hint | 1 / call | 1 | 176,958 | 92,068 | 176,958 | 92,068 |
| append-log | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 2,197,301 | 2,112,411 | 219.73 | 211.24 |
| append-log | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 184,749 | 99,859 | 5,773.41 | 3,120.59 |
| append-log | retained | 10,000 | len | 1 / call | 1 | 95,181 | 10,291 | 95,181 | 10,291 |
| append-log | retained | 10,000 | next_position | 1 / call | 1 | 95,170 | 10,280 | 95,170 | 10,280 |
| append-log | retained | 10,000 | populate | 10,000 / entry | 20 | 52,633,024 | 50,925,306 | 5,263.30 | 5,092.53 |
| append-log | retained | 10,000 | prune_before_budget256 | 256 / entry | 1 | 270,371 | 184,859 | 1,056.14 | 722.11 |
| append-log | retained | 10,000 | prune_before_budget32 | 32 / entry | 1 | 191,264 | 105,752 | 5,977 | 3,304.75 |
| append-log | retained | 10,000 | prune_before_noop | 1 / call | 1 | 95,173 | 9,661 | 95,173 | 9,661 |
| append-log | retained | 10,000 | prune_before_single | 1 / entry | 1 | 178,444 | 92,932 | 178,444 | 92,932 |
| append-log | retained | 10,000 | read_page_end | 1 / call | 1 | 94,773 | 9,883 | 94,773 | 9,883 |
| append-log | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 182,027 | 97,137 | 5,688.34 | 3,035.53 |
| append-log | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 178,314 | 93,424 | 22,289.25 | 11,678 |
| append-log | retained | 100,000 | append_batch32 | 32 / entry | 1 | 645,351 | 559,839 | 20,167.22 | 17,494.97 |
| append-log | retained | 100,000 | append_single | 1 / entry | 1 | 338,818 | 253,306 | 338,818 | 253,306 |
| append-log | retained | 100,000 | first_position | 1 / call | 1 | 95,170 | 10,280 | 95,170 | 10,280 |
| append-log | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,398,595 | 1,313,705 | 43,706.09 | 41,053.28 |
| append-log | retained | 100,000 | get_hit_single | 1 / entry | 1 | 257,817 | 172,927 | 257,817 | 172,927 |
| append-log | retained | 100,000 | get_miss_single | 1 / entry | 1 | 95,398 | 10,508 | 95,398 | 10,508 |
| append-log | retained | 100,000 | is_empty | 1 / call | 1 | 95,172 | 10,282 | 95,172 | 10,282 |
| append-log | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 11,354,715 | 11,269,825 | 227.09 | 225.39 |
| append-log | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 22,689,238 | 22,604,348 | 226.89 | 226.04 |
| append-log | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 11,354,708 | 11,269,818 | 227.09 | 225.39 |
| append-log | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 22,689,231 | 22,604,341 | 226.89 | 226.04 |
| append-log | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 11,354,733 | 11,269,843 | 227.09 | 225.39 |
| append-log | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 22,689,256 | 22,604,366 | 226.89 | 226.04 |
| append-log | retained | 100,000 | iter_from_end | 1 / call | 1 | 95,999 | 11,109 | 95,999 | 11,109 |
| append-log | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 265,231 | 180,341 | 8,288.47 | 5,635.66 |
| append-log | retained | 100,000 | iter_full | 100,000 / entry | 1 | 21,888,461 | 21,803,571 | 218.88 | 218.04 |
| append-log | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 104,549 | 19,659 | 3,267.16 | 614.34 |
| append-log | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 262,314 | 177,424 | 8,197.31 | 5,544.50 |
| append-log | retained | 100,000 | iter_remaining | 1 / call | 1 | 257,605 | 172,715 | 257,605 | 172,715 |
| append-log | retained | 100,000 | iter_size_hint | 1 / call | 1 | 257,320 | 172,430 | 257,320 | 172,430 |
| append-log | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 20,689,225 | 20,604,335 | 206.89 | 206.04 |
| append-log | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 264,590 | 179,700 | 8,268.44 | 5,615.62 |
| append-log | retained | 100,000 | len | 1 / call | 1 | 95,181 | 10,291 | 95,181 | 10,291 |
| append-log | retained | 100,000 | next_position | 1 / call | 1 | 95,170 | 10,280 | 95,170 | 10,280 |
| append-log | retained | 100,000 | populate | 100,000 / entry | 196 | 556,422,868 | 539,687,566 | 5,564.23 | 5,396.88 |
| append-log | retained | 100,000 | prune_before_budget256 | 256 / entry | 1 | 353,747 | 268,235 | 1,381.82 | 1,047.79 |
| append-log | retained | 100,000 | prune_before_budget32 | 32 / entry | 1 | 271,686 | 186,174 | 8,490.19 | 5,817.94 |
| append-log | retained | 100,000 | prune_before_noop | 1 / call | 1 | 95,173 | 9,661 | 95,173 | 9,661 |
| append-log | retained | 100,000 | prune_before_single | 1 / entry | 1 | 178,444 | 92,932 | 178,444 | 92,932 |
| append-log | retained | 100,000 | read_page_end | 1 / call | 1 | 94,773 | 9,883 | 94,773 | 9,883 |
| append-log | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 261,947 | 177,057 | 8,185.84 | 5,533.03 |
| append-log | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 178,314 | 93,424 | 22,289.25 | 11,678 |
| append-log | stable | 100 | append_batch32 | 32 / entry | 1 | 478,792 | 392,944 | 14,962.25 | 12,279.50 |
| append-log | stable | 100 | append_single | 1 / entry | 1 | 339,581 | 253,847 | 339,581 | 253,847 |
| append-log | stable | 100 | first_position | 1 / call | 1 | 95,927 | 10,815 | 95,927 | 10,815 |
| append-log | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 252,182 | 166,956 | 7,880.69 | 5,217.38 |
| append-log | stable | 100 | get_hit_single | 1 / entry | 1 | 177,777 | 92,665 | 177,777 | 92,665 |
| append-log | stable | 100 | get_miss_single | 1 / entry | 1 | 96,155 | 11,043 | 96,155 | 11,043 |
| append-log | stable | 100 | is_empty | 1 / call | 1 | 95,920 | 10,808 | 95,920 | 10,808 |
| append-log | stable | 100 | iter_all_false | 51 / entry | 1 | 190,304 | 105,192 | 3,731.45 | 2,062.59 |
| append-log | stable | 100 | iter_all_true | 100 / entry | 1 | 200,004 | 114,892 | 2,000.04 | 1,148.92 |
| append-log | stable | 100 | iter_any_hit | 51 / entry | 1 | 190,297 | 105,185 | 3,731.31 | 2,062.45 |
| append-log | stable | 100 | iter_any_miss | 100 / entry | 1 | 199,997 | 114,885 | 1,999.97 | 1,148.85 |
| append-log | stable | 100 | iter_find_middle | 51 / entry | 1 | 190,322 | 105,201 | 3,731.80 | 2,062.76 |
| append-log | stable | 100 | iter_find_miss | 100 / entry | 1 | 200,022 | 114,901 | 2,000.22 | 1,149.01 |
| append-log | stable | 100 | iter_from_end | 1 / call | 1 | 176,893 | 91,667 | 176,893 | 91,667 |
| append-log | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 185,520 | 100,294 | 5,797.50 | 3,134.19 |
| append-log | stable | 100 | iter_full | 100 / entry | 1 | 198,656 | 113,430 | 1,986.56 | 1,134.30 |
| append-log | stable | 100 | iter_prefix32 | 32 / entry | 1 | 185,222 | 99,996 | 5,788.19 | 3,124.88 |
| append-log | stable | 100 | iter_read_page32 | 32 / entry | 1 | 184,670 | 99,450 | 5,770.94 | 3,107.81 |
| append-log | stable | 100 | iter_remaining | 1 / call | 1 | 177,462 | 92,350 | 177,462 | 92,350 |
| append-log | stable | 100 | iter_size_hint | 1 / call | 1 | 177,402 | 92,176 | 177,402 | 92,176 |
| append-log | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 197,991 | 112,879 | 1,979.91 | 1,128.79 |
| append-log | stable | 100 | iter_try_next32 | 32 / entry | 1 | 184,879 | 99,653 | 5,777.47 | 3,114.16 |
| append-log | stable | 100 | len | 1 / call | 1 | 95,929 | 10,817 | 95,929 | 10,817 |
| append-log | stable | 100 | next_position | 1 / call | 1 | 95,927 | 10,815 | 95,927 | 10,815 |
| append-log | stable | 100 | populate | 100 / entry | 1 | 794,402 | 708,674 | 7,944.02 | 7,086.74 |
| append-log | stable | 100 | prune_before_budget256 | 100 / entry | 1 | 373,361 | 287,627 | 3,733.61 | 2,876.27 |
| append-log | stable | 100 | prune_before_budget32 | 32 / entry | 1 | 348,125 | 262,391 | 10,878.91 | 8,199.72 |
| append-log | stable | 100 | prune_before_noop | 1 / call | 1 | 96,117 | 10,383 | 96,117 | 10,383 |
| append-log | stable | 100 | prune_before_single | 1 / entry | 1 | 339,207 | 253,473 | 339,207 | 253,473 |
| append-log | stable | 100 | read_page_end | 1 / call | 1 | 95,755 | 10,529 | 95,755 | 10,529 |
| append-log | stable | 100 | read_page_middle32 | 32 / entry | 1 | 184,303 | 99,083 | 5,759.47 | 3,096.34 |
| append-log | stable | 100 | read_page_tail32 | 8 / entry | 1 | 179,138 | 93,925 | 22,392.25 | 11,740.62 |
| append-log | stable | 10,000 | append_batch32 | 32 / entry | 1 | 639,852 | 554,004 | 19,995.38 | 17,312.62 |
| append-log | stable | 10,000 | append_single | 1 / entry | 1 | 508,470 | 422,622 | 508,470 | 422,622 |
| append-log | stable | 10,000 | first_position | 1 / call | 1 | 96,152 | 10,926 | 96,152 | 10,926 |
| append-log | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 344,639 | 259,413 | 10,769.97 | 8,106.66 |
| append-log | stable | 10,000 | get_hit_single | 1 / entry | 1 | 178,276 | 93,050 | 178,276 | 93,050 |
| append-log | stable | 10,000 | get_miss_single | 1 / entry | 1 | 96,380 | 11,154 | 96,380 | 11,154 |
| append-log | stable | 10,000 | is_empty | 1 / call | 1 | 96,154 | 10,928 | 96,154 | 10,928 |
| append-log | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 1,301,542 | 1,216,316 | 260.26 | 243.21 |
| append-log | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 2,343,208 | 2,257,982 | 234.32 | 225.80 |
| append-log | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 1,301,535 | 1,216,309 | 260.25 | 243.21 |
| append-log | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 2,343,201 | 2,257,975 | 234.32 | 225.80 |
| append-log | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 1,301,335 | 1,216,223 | 260.21 | 243.20 |
| append-log | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 2,343,001 | 2,257,889 | 234.30 | 225.79 |
| append-log | stable | 10,000 | iter_from_end | 1 / call | 1 | 176,893 | 91,667 | 176,893 | 91,667 |
| append-log | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 265,844 | 180,618 | 8,307.62 | 5,644.31 |
| append-log | stable | 10,000 | iter_full | 10,000 / entry | 1 | 2,262,435 | 2,177,209 | 226.24 | 217.72 |
| append-log | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 185,183 | 99,957 | 5,786.97 | 3,123.66 |
| append-log | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 264,350 | 179,124 | 8,260.94 | 5,597.62 |
| append-log | stable | 10,000 | iter_remaining | 1 / call | 1 | 177,961 | 92,735 | 177,961 | 92,735 |
| append-log | stable | 10,000 | iter_size_hint | 1 / call | 1 | 177,676 | 92,450 | 177,676 | 92,450 |
| append-log | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 2,143,195 | 2,057,969 | 214.32 | 205.80 |
| append-log | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 265,203 | 179,977 | 8,287.59 | 5,624.28 |
| append-log | stable | 10,000 | len | 1 / call | 1 | 96,163 | 10,937 | 96,163 | 10,937 |
| append-log | stable | 10,000 | next_position | 1 / call | 1 | 96,152 | 10,926 | 96,152 | 10,926 |
| append-log | stable | 10,000 | populate | 10,000 / entry | 20 | 52,739,986 | 51,025,208 | 5,274.00 | 5,102.52 |
| append-log | stable | 10,000 | prune_before_budget256 | 256 / entry | 1 | 423,253 | 337,405 | 1,653.33 | 1,317.99 |
| append-log | stable | 10,000 | prune_before_budget32 | 32 / entry | 1 | 350,810 | 264,962 | 10,962.81 | 8,280.06 |
| append-log | stable | 10,000 | prune_before_noop | 1 / call | 1 | 96,342 | 10,494 | 96,342 | 10,494 |
| append-log | stable | 10,000 | prune_before_single | 1 / entry | 1 | 339,432 | 253,584 | 339,432 | 253,584 |
| append-log | stable | 10,000 | read_page_end | 1 / call | 1 | 95,755 | 10,529 | 95,755 | 10,529 |
| append-log | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 263,983 | 178,757 | 8,249.47 | 5,586.16 |
| append-log | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 179,253 | 94,141 | 22,406.62 | 11,767.62 |
| append-log | stable | 100,000 | append_batch32 | 32 / entry | 1 | 640,164 | 554,316 | 20,005.12 | 17,322.38 |
| append-log | stable | 100,000 | append_single | 1 / entry | 1 | 419,806 | 333,958 | 419,806 | 333,958 |
| append-log | stable | 100,000 | first_position | 1 / call | 1 | 96,152 | 10,926 | 96,152 | 10,926 |
| append-log | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 912,859 | 827,633 | 28,526.84 | 25,863.53 |
| append-log | stable | 100,000 | get_hit_single | 1 / entry | 1 | 258,550 | 173,324 | 258,550 | 173,324 |
| append-log | stable | 100,000 | get_miss_single | 1 / entry | 1 | 96,380 | 11,154 | 96,380 | 11,154 |
| append-log | stable | 100,000 | is_empty | 1 / call | 1 | 96,154 | 10,928 | 96,154 | 10,928 |
| append-log | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 11,160,433 | 11,075,207 | 223.20 | 221.50 |
| append-log | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 22,140,044 | 22,054,818 | 221.40 | 220.55 |
| append-log | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 11,160,426 | 11,075,200 | 223.20 | 221.50 |
| append-log | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 22,140,037 | 22,054,811 | 221.40 | 220.55 |
| append-log | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 11,160,226 | 11,075,114 | 223.20 | 221.50 |
| append-log | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 22,139,837 | 22,054,725 | 221.40 | 220.55 |
| append-log | stable | 100,000 | iter_from_end | 1 / call | 1 | 176,893 | 91,667 | 176,893 | 91,667 |
| append-log | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 265,685 | 180,459 | 8,302.66 | 5,639.34 |
| append-log | stable | 100,000 | iter_full | 100,000 / entry | 1 | 21,339,271 | 21,254,045 | 213.39 | 212.54 |
| append-log | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 185,183 | 99,957 | 5,786.97 | 3,123.66 |
| append-log | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 264,151 | 178,925 | 8,254.72 | 5,591.41 |
| append-log | stable | 100,000 | iter_remaining | 1 / call | 1 | 258,235 | 173,009 | 258,235 | 173,009 |
| append-log | stable | 100,000 | iter_size_hint | 1 / call | 1 | 257,950 | 172,724 | 257,950 | 172,724 |
| append-log | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 20,140,031 | 20,054,805 | 201.40 | 200.55 |
| append-log | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 265,044 | 179,818 | 8,282.62 | 5,619.31 |
| append-log | stable | 100,000 | len | 1 / call | 1 | 96,163 | 10,937 | 96,163 | 10,937 |
| append-log | stable | 100,000 | next_position | 1 / call | 1 | 96,152 | 10,926 | 96,152 | 10,926 |
| append-log | stable | 100,000 | populate | 100,000 / entry | 196 | 565,536,695 | 548,731,677 | 5,655.37 | 5,487.32 |
| append-log | stable | 100,000 | prune_before_budget256 | 256 / entry | 1 | 505,925 | 420,077 | 1,976.27 | 1,640.93 |
| append-log | stable | 100,000 | prune_before_budget32 | 32 / entry | 1 | 431,144 | 345,296 | 13,473.25 | 10,790.50 |
| append-log | stable | 100,000 | prune_before_noop | 1 / call | 1 | 96,342 | 10,494 | 96,342 | 10,494 |
| append-log | stable | 100,000 | prune_before_single | 1 / entry | 1 | 339,432 | 253,584 | 339,432 | 253,584 |
| append-log | stable | 100,000 | read_page_end | 1 / call | 1 | 95,755 | 10,529 | 95,755 | 10,529 |
| append-log | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 263,784 | 178,558 | 8,243.25 | 5,579.94 |
| append-log | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,253 | 94,141 | 22,406.62 | 11,767.62 |
| deque | retained | 100 | back | 1 / entry | 1 | 96,453 | 11,563 | 96,453 | 11,563 |
| deque | retained | 100 | front | 1 / entry | 1 | 96,427 | 11,537 | 96,427 | 11,537 |
| deque | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 170,669 | 85,779 | 5,333.41 | 2,680.59 |
| deque | retained | 100 | get_hit_single | 1 / entry | 1 | 97,073 | 12,183 | 97,073 | 12,183 |
| deque | retained | 100 | get_miss_single | 1 / entry | 1 | 95,361 | 10,471 | 95,361 | 10,471 |
| deque | retained | 100 | is_empty | 1 / call | 1 | 95,027 | 10,137 | 95,027 | 10,137 |
| deque | retained | 100 | iter_all_false | 51 / entry | 1 | 110,122 | 25,232 | 2,159.25 | 494.75 |
| deque | retained | 100 | iter_all_true | 100 / entry | 1 | 119,998 | 35,108 | 1,199.98 | 351.08 |
| deque | retained | 100 | iter_any_hit | 51 / entry | 1 | 110,115 | 25,225 | 2,159.12 | 494.61 |
| deque | retained | 100 | iter_any_miss | 100 / entry | 1 | 119,991 | 35,101 | 1,199.91 | 351.01 |
| deque | retained | 100 | iter_find_middle | 51 / entry | 1 | 110,144 | 25,254 | 2,159.69 | 495.18 |
| deque | retained | 100 | iter_find_miss | 100 / entry | 1 | 120,020 | 35,130 | 1,200.20 | 351.30 |
| deque | retained | 100 | iter_from_end | 1 / call | 1 | 96,048 | 11,158 | 96,048 | 11,158 |
| deque | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 105,029 | 20,139 | 3,282.16 | 629.34 |
| deque | retained | 100 | iter_full | 100 / entry | 1 | 118,461 | 33,571 | 1,184.61 | 335.71 |
| deque | retained | 100 | iter_prefix32 | 32 / entry | 1 | 104,675 | 19,785 | 3,271.09 | 618.28 |
| deque | retained | 100 | iter_read_page32 | 32 / entry | 1 | 102,154 | 17,264 | 3,192.31 | 539.50 |
| deque | retained | 100 | iter_remaining | 1 / call | 1 | 96,911 | 12,021 | 96,911 | 12,021 |
| deque | retained | 100 | iter_size_hint | 1 / call | 1 | 96,626 | 11,736 | 96,626 | 11,736 |
| deque | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 117,987 | 33,097 | 1,179.87 | 330.97 |
| deque | retained | 100 | iter_try_next32 | 32 / entry | 1 | 104,368 | 19,478 | 3,261.50 | 608.69 |
| deque | retained | 100 | len | 1 / call | 1 | 95,034 | 10,144 | 95,034 | 10,144 |
| deque | retained | 100 | pop_back_batch32 | 32 / entry | 1 | 314,146 | 228,687 | 9,817.06 | 7,146.47 |
| deque | retained | 100 | pop_back_single | 1 / entry | 1 | 178,288 | 92,829 | 178,288 | 92,829 |
| deque | retained | 100 | pop_front_batch32 | 32 / entry | 1 | 323,240 | 237,781 | 10,101.25 | 7,430.66 |
| deque | retained | 100 | pop_front_single | 1 / entry | 1 | 178,709 | 93,250 | 178,709 | 93,250 |
| deque | retained | 100 | populate | 100 / entry | 1 | 639,758 | 554,554 | 6,397.58 | 5,545.54 |
| deque | retained | 100 | push_back_batch32 | 32 / entry | 1 | 317,066 | 231,607 | 9,908.31 | 7,237.72 |
| deque | retained | 100 | push_back_single | 1 / entry | 1 | 177,968 | 92,509 | 177,968 | 92,509 |
| deque | retained | 100 | push_front_batch32 | 32 / entry | 1 | 331,452 | 245,993 | 10,357.88 | 7,687.28 |
| deque | retained | 100 | push_front_single | 1 / entry | 1 | 178,429 | 92,970 | 178,429 | 92,970 |
| deque | retained | 100 | read_page_end | 1 / call | 1 | 96,565 | 11,675 | 96,565 | 11,675 |
| deque | retained | 100 | read_page_middle32 | 32 / entry | 1 | 102,514 | 17,624 | 3,203.56 | 550.75 |
| deque | retained | 100 | read_page_tail32 | 8 / entry | 1 | 99,077 | 14,187 | 12,384.62 | 1,773.38 |
| deque | retained | 100 | truncate_front_budget256 | 100 / entry | 1 | 216,263 | 130,804 | 2,162.63 | 1,308.04 |
| deque | retained | 100 | truncate_front_budget32 | 32 / entry | 1 | 188,255 | 102,796 | 5,882.97 | 3,212.38 |
| deque | retained | 100 | truncate_front_single | 1 / entry | 1 | 178,265 | 92,806 | 178,265 | 92,806 |
| deque | retained | 10,000 | back | 1 / entry | 1 | 176,573 | 91,683 | 176,573 | 91,683 |
| deque | retained | 10,000 | front | 1 / entry | 1 | 96,547 | 11,657 | 96,547 | 11,657 |
| deque | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 346,785 | 261,895 | 10,837.03 | 8,184.22 |
| deque | retained | 10,000 | get_hit_single | 1 / entry | 1 | 177,435 | 92,545 | 177,435 | 92,545 |
| deque | retained | 10,000 | get_miss_single | 1 / entry | 1 | 95,361 | 10,471 | 95,361 | 10,471 |
| deque | retained | 10,000 | is_empty | 1 / call | 1 | 95,147 | 10,257 | 95,147 | 10,257 |
| deque | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 1,248,239 | 1,163,349 | 249.60 | 232.62 |
| deque | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 2,397,361 | 2,312,471 | 239.74 | 231.25 |
| deque | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 1,248,232 | 1,163,342 | 249.60 | 232.62 |
| deque | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 2,397,354 | 2,312,464 | 239.74 | 231.25 |
| deque | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 1,248,257 | 1,163,367 | 249.60 | 232.63 |
| deque | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 2,397,379 | 2,312,489 | 239.74 | 231.25 |
| deque | retained | 10,000 | iter_from_end | 1 / call | 1 | 96,048 | 11,158 | 96,048 | 11,158 |
| deque | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 185,441 | 100,551 | 5,795.03 | 3,142.22 |
| deque | retained | 10,000 | iter_full | 10,000 / entry | 1 | 2,316,620 | 2,231,730 | 231.66 | 223.17 |
| deque | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 104,632 | 19,742 | 3,269.75 | 616.94 |
| deque | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 182,429 | 97,539 | 5,700.91 | 3,048.09 |
| deque | retained | 10,000 | iter_remaining | 1 / call | 1 | 177,273 | 92,383 | 177,273 | 92,383 |
| deque | retained | 10,000 | iter_size_hint | 1 / call | 1 | 176,988 | 92,098 | 176,988 | 92,098 |
| deque | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 2,197,350 | 2,112,460 | 219.74 | 211.25 |
| deque | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 184,780 | 99,890 | 5,774.38 | 3,121.56 |
| deque | retained | 10,000 | len | 1 / call | 1 | 95,154 | 10,264 | 95,154 | 10,264 |
| deque | retained | 10,000 | pop_back_batch32 | 32 / entry | 1 | 475,989 | 390,530 | 14,874.66 | 12,204.06 |
| deque | retained | 10,000 | pop_back_single | 1 / entry | 1 | 258,408 | 172,949 | 258,408 | 172,949 |
| deque | retained | 10,000 | pop_front_batch32 | 32 / entry | 1 | 326,411 | 240,952 | 10,200.34 | 7,529.75 |
| deque | retained | 10,000 | pop_front_single | 1 / entry | 1 | 178,709 | 93,250 | 178,709 | 93,250 |
| deque | retained | 10,000 | populate | 10,000 / entry | 20 | 51,167,921 | 49,461,511 | 5,116.79 | 4,946.15 |
| deque | retained | 10,000 | push_back_batch32 | 32 / entry | 1 | 477,472 | 392,013 | 14,921 | 12,250.41 |
| deque | retained | 10,000 | push_back_single | 1 / entry | 1 | 347,830 | 262,371 | 347,830 | 262,371 |
| deque | retained | 10,000 | push_front_batch32 | 32 / entry | 1 | 491,858 | 406,399 | 15,370.56 | 12,699.97 |
| deque | retained | 10,000 | push_front_single | 1 / entry | 1 | 178,429 | 92,970 | 178,429 | 92,970 |
| deque | retained | 10,000 | read_page_end | 1 / call | 1 | 96,565 | 11,675 | 96,565 | 11,675 |
| deque | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 182,789 | 97,899 | 5,712.16 | 3,059.34 |
| deque | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 179,077 | 94,187 | 22,384.62 | 11,773.38 |
| deque | retained | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 271,232 | 185,773 | 1,059.50 | 725.68 |
| deque | retained | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 191,215 | 105,756 | 5,975.47 | 3,304.88 |
| deque | retained | 10,000 | truncate_front_single | 1 / entry | 1 | 178,265 | 92,806 | 178,265 | 92,806 |
| deque | retained | 100,000 | back | 1 / entry | 1 | 176,573 | 91,683 | 176,573 | 91,683 |
| deque | retained | 100,000 | front | 1 / entry | 1 | 96,547 | 11,657 | 96,547 | 11,657 |
| deque | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,397,645 | 1,312,755 | 43,676.41 | 41,023.59 |
| deque | retained | 100,000 | get_hit_single | 1 / entry | 1 | 257,797 | 172,907 | 257,797 | 172,907 |
| deque | retained | 100,000 | get_miss_single | 1 / entry | 1 | 95,361 | 10,471 | 95,361 | 10,471 |
| deque | retained | 100,000 | is_empty | 1 / call | 1 | 95,147 | 10,257 | 95,147 | 10,257 |
| deque | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 11,354,762 | 11,269,872 | 227.09 | 225.39 |
| deque | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 22,689,285 | 22,604,395 | 226.89 | 226.04 |
| deque | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 11,354,755 | 11,269,865 | 227.09 | 225.39 |
| deque | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 22,689,278 | 22,604,388 | 226.89 | 226.04 |
| deque | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 11,354,780 | 11,269,890 | 227.09 | 225.39 |
| deque | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 22,689,303 | 22,604,413 | 226.89 | 226.04 |
| deque | retained | 100,000 | iter_from_end | 1 / call | 1 | 96,048 | 11,158 | 96,048 | 11,158 |
| deque | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 265,282 | 180,392 | 8,290.06 | 5,637.25 |
| deque | retained | 100,000 | iter_full | 100,000 / entry | 1 | 21,888,544 | 21,803,654 | 218.89 | 218.04 |
| deque | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 104,632 | 19,742 | 3,269.75 | 616.94 |
| deque | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 262,350 | 177,460 | 8,198.44 | 5,545.62 |
| deque | retained | 100,000 | iter_remaining | 1 / call | 1 | 257,635 | 172,745 | 257,635 | 172,745 |
| deque | retained | 100,000 | iter_size_hint | 1 / call | 1 | 257,350 | 172,460 | 257,350 | 172,460 |
| deque | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 20,689,274 | 20,604,384 | 206.89 | 206.04 |
| deque | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 264,621 | 179,731 | 8,269.41 | 5,616.59 |
| deque | retained | 100,000 | len | 1 / call | 1 | 95,154 | 10,264 | 95,154 | 10,264 |
| deque | retained | 100,000 | pop_back_batch32 | 32 / entry | 1 | 636,411 | 550,952 | 19,887.84 | 17,217.25 |
| deque | retained | 100,000 | pop_back_single | 1 / entry | 1 | 258,408 | 172,949 | 258,408 | 172,949 |
| deque | retained | 100,000 | pop_front_batch32 | 32 / entry | 1 | 406,833 | 321,374 | 12,713.53 | 10,042.94 |
| deque | retained | 100,000 | pop_front_single | 1 / entry | 1 | 178,709 | 93,250 | 178,709 | 93,250 |
| deque | retained | 100,000 | populate | 100,000 / entry | 196 | 541,853,664 | 525,129,878 | 5,418.54 | 5,251.30 |
| deque | retained | 100,000 | push_back_batch32 | 32 / entry | 1 | 637,872 | 552,413 | 19,933.50 | 17,262.91 |
| deque | retained | 100,000 | push_back_single | 1 / entry | 1 | 337,968 | 252,509 | 337,968 | 252,509 |
| deque | retained | 100,000 | push_front_batch32 | 32 / entry | 1 | 572,258 | 486,799 | 17,883.06 | 15,212.47 |
| deque | retained | 100,000 | push_front_single | 1 / entry | 1 | 178,429 | 92,970 | 178,429 | 92,970 |
| deque | retained | 100,000 | read_page_end | 1 / call | 1 | 96,565 | 11,675 | 96,565 | 11,675 |
| deque | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 262,710 | 177,820 | 8,209.69 | 5,556.88 |
| deque | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,077 | 94,187 | 22,384.62 | 11,773.38 |
| deque | retained | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 354,608 | 269,149 | 1,385.19 | 1,051.36 |
| deque | retained | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 271,637 | 186,178 | 8,488.66 | 5,818.06 |
| deque | retained | 100,000 | truncate_front_single | 1 / entry | 1 | 178,265 | 92,806 | 178,265 | 92,806 |
| deque | stable | 100 | back | 1 / entry | 1 | 177,336 | 92,224 | 177,336 | 92,224 |
| deque | stable | 100 | front | 1 / entry | 1 | 177,310 | 92,198 | 177,310 | 92,198 |
| deque | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 251,232 | 166,006 | 7,851 | 5,187.69 |
| deque | stable | 100 | get_hit_single | 1 / entry | 1 | 177,757 | 92,645 | 177,757 | 92,645 |
| deque | stable | 100 | get_miss_single | 1 / entry | 1 | 96,118 | 11,006 | 96,118 | 11,006 |
| deque | stable | 100 | is_empty | 1 / call | 1 | 95,895 | 10,783 | 95,895 | 10,783 |
| deque | stable | 100 | iter_all_false | 51 / entry | 1 | 190,351 | 105,239 | 3,732.37 | 2,063.51 |
| deque | stable | 100 | iter_all_true | 100 / entry | 1 | 200,051 | 114,939 | 2,000.51 | 1,149.39 |
| deque | stable | 100 | iter_any_hit | 51 / entry | 1 | 190,344 | 105,232 | 3,732.24 | 2,063.37 |
| deque | stable | 100 | iter_any_miss | 100 / entry | 1 | 200,044 | 114,932 | 2,000.44 | 1,149.32 |
| deque | stable | 100 | iter_find_middle | 51 / entry | 1 | 190,369 | 105,248 | 3,732.73 | 2,063.69 |
| deque | stable | 100 | iter_find_miss | 100 / entry | 1 | 200,069 | 114,948 | 2,000.69 | 1,149.48 |
| deque | stable | 100 | iter_from_end | 1 / call | 1 | 176,942 | 91,716 | 176,942 | 91,716 |
| deque | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 185,571 | 100,345 | 5,799.09 | 3,135.78 |
| deque | stable | 100 | iter_full | 100 / entry | 1 | 198,739 | 113,513 | 1,987.39 | 1,135.13 |
| deque | stable | 100 | iter_prefix32 | 32 / entry | 1 | 185,305 | 100,079 | 5,790.78 | 3,127.47 |
| deque | stable | 100 | iter_read_page32 | 32 / entry | 1 | 184,705 | 99,485 | 5,772.03 | 3,108.91 |
| deque | stable | 100 | iter_remaining | 1 / call | 1 | 177,492 | 92,380 | 177,492 | 92,380 |
| deque | stable | 100 | iter_size_hint | 1 / call | 1 | 177,432 | 92,206 | 177,432 | 92,206 |
| deque | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 198,040 | 112,928 | 1,980.40 | 1,129.28 |
| deque | stable | 100 | iter_try_next32 | 32 / entry | 1 | 184,910 | 99,684 | 5,778.44 | 3,115.12 |
| deque | stable | 100 | len | 1 / call | 1 | 95,902 | 10,790 | 95,902 | 10,790 |
| deque | stable | 100 | pop_back_batch32 | 32 / entry | 1 | 474,760 | 388,965 | 14,836.25 | 12,155.16 |
| deque | stable | 100 | pop_back_single | 1 / entry | 1 | 259,358 | 173,677 | 259,358 | 173,677 |
| deque | stable | 100 | pop_front_batch32 | 32 / entry | 1 | 480,718 | 394,923 | 15,022.44 | 12,341.34 |
| deque | stable | 100 | pop_front_single | 1 / entry | 1 | 339,575 | 253,894 | 339,575 | 253,894 |
| deque | stable | 100 | populate | 100 / entry | 1 | 775,016 | 689,476 | 7,750.16 | 6,894.76 |
| deque | stable | 100 | push_back_batch32 | 32 / entry | 1 | 471,361 | 385,566 | 14,730.03 | 12,048.94 |
| deque | stable | 100 | push_back_single | 1 / entry | 1 | 338,731 | 253,050 | 338,731 | 253,050 |
| deque | stable | 100 | push_front_batch32 | 32 / entry | 1 | 482,864 | 397,069 | 15,089.50 | 12,408.41 |
| deque | stable | 100 | push_front_single | 1 / entry | 1 | 339,099 | 253,418 | 339,099 | 253,418 |
| deque | stable | 100 | read_page_end | 1 / call | 1 | 177,459 | 92,233 | 177,459 | 92,233 |
| deque | stable | 100 | read_page_middle32 | 32 / entry | 1 | 185,065 | 99,845 | 5,783.28 | 3,120.16 |
| deque | stable | 100 | read_page_tail32 | 8 / entry | 1 | 179,901 | 94,688 | 22,487.62 | 11,836 |
| deque | stable | 100 | truncate_front_budget256 | 100 / entry | 1 | 373,542 | 287,861 | 3,735.42 | 2,878.61 |
| deque | stable | 100 | truncate_front_budget32 | 32 / entry | 1 | 348,076 | 262,395 | 10,877.38 | 8,199.84 |
| deque | stable | 100 | truncate_front_single | 1 / entry | 1 | 339,028 | 253,347 | 339,028 | 253,347 |
| deque | stable | 10,000 | back | 1 / entry | 1 | 177,570 | 92,344 | 177,570 | 92,344 |
| deque | stable | 10,000 | front | 1 / entry | 1 | 177,544 | 92,318 | 177,544 | 92,318 |
| deque | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 343,689 | 258,463 | 10,740.28 | 8,076.97 |
| deque | stable | 10,000 | get_hit_single | 1 / entry | 1 | 178,256 | 93,030 | 178,256 | 93,030 |
| deque | stable | 10,000 | get_miss_single | 1 / entry | 1 | 96,343 | 11,117 | 96,343 | 11,117 |
| deque | stable | 10,000 | is_empty | 1 / call | 1 | 96,129 | 10,903 | 96,129 | 10,903 |
| deque | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 1,301,589 | 1,216,363 | 260.27 | 243.22 |
| deque | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 2,343,255 | 2,258,029 | 234.33 | 225.80 |
| deque | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 1,301,582 | 1,216,356 | 260.26 | 243.22 |
| deque | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 2,343,248 | 2,258,022 | 234.32 | 225.80 |
| deque | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 1,301,382 | 1,216,270 | 260.22 | 243.21 |
| deque | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 2,343,048 | 2,257,936 | 234.30 | 225.79 |
| deque | stable | 10,000 | iter_from_end | 1 / call | 1 | 176,942 | 91,716 | 176,942 | 91,716 |
| deque | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 265,895 | 180,669 | 8,309.22 | 5,645.91 |
| deque | stable | 10,000 | iter_full | 10,000 / entry | 1 | 2,262,518 | 2,177,292 | 226.25 | 217.73 |
| deque | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 185,266 | 100,040 | 5,789.56 | 3,126.25 |
| deque | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 264,385 | 179,159 | 8,262.03 | 5,598.72 |
| deque | stable | 10,000 | iter_remaining | 1 / call | 1 | 177,991 | 92,765 | 177,991 | 92,765 |
| deque | stable | 10,000 | iter_size_hint | 1 / call | 1 | 177,706 | 92,480 | 177,706 | 92,480 |
| deque | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 2,143,244 | 2,058,018 | 214.32 | 205.80 |
| deque | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 265,234 | 180,008 | 8,288.56 | 5,625.25 |
| deque | stable | 10,000 | len | 1 / call | 1 | 96,136 | 10,910 | 96,136 | 10,910 |
| deque | stable | 10,000 | pop_back_batch32 | 32 / entry | 1 | 637,153 | 551,358 | 19,911.03 | 17,229.94 |
| deque | stable | 10,000 | pop_back_single | 1 / entry | 1 | 259,592 | 173,797 | 259,592 | 173,797 |
| deque | stable | 10,000 | pop_front_batch32 | 32 / entry | 1 | 484,364 | 398,569 | 15,136.38 | 12,455.28 |
| deque | stable | 10,000 | pop_front_single | 1 / entry | 1 | 339,800 | 254,005 | 339,800 | 254,005 |
| deque | stable | 10,000 | populate | 10,000 / entry | 20 | 51,275,563 | 49,562,093 | 5,127.56 | 4,956.21 |
| deque | stable | 10,000 | push_back_batch32 | 32 / entry | 1 | 631,651 | 545,856 | 19,739.09 | 17,058 |
| deque | stable | 10,000 | push_back_single | 1 / entry | 1 | 507,395 | 421,714 | 507,395 | 421,714 |
| deque | stable | 10,000 | push_front_batch32 | 32 / entry | 1 | 643,154 | 557,359 | 20,098.56 | 17,417.47 |
| deque | stable | 10,000 | push_front_single | 1 / entry | 1 | 339,099 | 253,418 | 339,099 | 253,418 |
| deque | stable | 10,000 | read_page_end | 1 / call | 1 | 177,459 | 92,233 | 177,459 | 92,233 |
| deque | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 264,745 | 179,519 | 8,273.28 | 5,609.97 |
| deque | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 180,016 | 94,904 | 22,502 | 11,863 |
| deque | stable | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 424,114 | 338,319 | 1,656.70 | 1,321.56 |
| deque | stable | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 350,761 | 264,966 | 10,961.28 | 8,280.19 |
| deque | stable | 10,000 | truncate_front_single | 1 / entry | 1 | 339,253 | 253,458 | 339,253 | 253,458 |
| deque | stable | 100,000 | back | 1 / entry | 1 | 177,570 | 92,344 | 177,570 | 92,344 |
| deque | stable | 100,000 | front | 1 / entry | 1 | 177,544 | 92,318 | 177,544 | 92,318 |
| deque | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 911,909 | 826,683 | 28,497.16 | 25,833.84 |
| deque | stable | 100,000 | get_hit_single | 1 / entry | 1 | 258,530 | 173,304 | 258,530 | 173,304 |
| deque | stable | 100,000 | get_miss_single | 1 / entry | 1 | 96,343 | 11,117 | 96,343 | 11,117 |
| deque | stable | 100,000 | is_empty | 1 / call | 1 | 96,129 | 10,903 | 96,129 | 10,903 |
| deque | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 11,160,480 | 11,075,254 | 223.21 | 221.50 |
| deque | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 22,140,091 | 22,054,865 | 221.40 | 220.55 |
| deque | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 11,160,473 | 11,075,247 | 223.20 | 221.50 |
| deque | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 22,140,084 | 22,054,858 | 221.40 | 220.55 |
| deque | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 11,160,273 | 11,075,161 | 223.20 | 221.50 |
| deque | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 22,139,884 | 22,054,772 | 221.40 | 220.55 |
| deque | stable | 100,000 | iter_from_end | 1 / call | 1 | 176,942 | 91,716 | 176,942 | 91,716 |
| deque | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 265,736 | 180,510 | 8,304.25 | 5,640.94 |
| deque | stable | 100,000 | iter_full | 100,000 / entry | 1 | 21,339,354 | 21,254,128 | 213.39 | 212.54 |
| deque | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 185,266 | 100,040 | 5,789.56 | 3,126.25 |
| deque | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 264,187 | 178,961 | 8,255.84 | 5,592.53 |
| deque | stable | 100,000 | iter_remaining | 1 / call | 1 | 258,265 | 173,039 | 258,265 | 173,039 |
| deque | stable | 100,000 | iter_size_hint | 1 / call | 1 | 257,980 | 172,754 | 257,980 | 172,754 |
| deque | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 20,140,080 | 20,054,854 | 201.40 | 200.55 |
| deque | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 265,075 | 179,849 | 8,283.59 | 5,620.28 |
| deque | stable | 100,000 | len | 1 / call | 1 | 96,136 | 10,910 | 96,136 | 10,910 |
| deque | stable | 100,000 | pop_back_batch32 | 32 / entry | 1 | 717,487 | 631,692 | 22,421.47 | 19,740.38 |
| deque | stable | 100,000 | pop_back_single | 1 / entry | 1 | 259,592 | 173,797 | 259,592 | 173,797 |
| deque | stable | 100,000 | pop_front_batch32 | 32 / entry | 1 | 564,698 | 478,903 | 17,646.81 | 14,965.72 |
| deque | stable | 100,000 | pop_front_single | 1 / entry | 1 | 339,800 | 254,005 | 339,800 | 254,005 |
| deque | stable | 100,000 | populate | 100,000 / entry | 196 | 550,967,060 | 534,173,558 | 5,509.67 | 5,341.74 |
| deque | stable | 100,000 | push_back_batch32 | 32 / entry | 1 | 631,963 | 546,168 | 19,748.84 | 17,067.75 |
| deque | stable | 100,000 | push_back_single | 1 / entry | 1 | 418,731 | 333,050 | 418,731 | 333,050 |
| deque | stable | 100,000 | push_front_batch32 | 32 / entry | 1 | 643,466 | 557,671 | 20,108.31 | 17,427.22 |
| deque | stable | 100,000 | push_front_single | 1 / entry | 1 | 339,099 | 253,418 | 339,099 | 253,418 |
| deque | stable | 100,000 | read_page_end | 1 / call | 1 | 177,459 | 92,233 | 177,459 | 92,233 |
| deque | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 264,547 | 179,321 | 8,267.09 | 5,603.78 |
| deque | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 180,016 | 94,904 | 22,502 | 11,863 |
| deque | stable | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 506,786 | 420,991 | 1,979.63 | 1,644.50 |
| deque | stable | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 431,095 | 345,300 | 13,471.72 | 10,790.62 |
| deque | stable | 100,000 | truncate_front_single | 1 / entry | 1 | 339,253 | 253,458 | 339,253 | 253,458 |
| history-ring | retained | 100 | capacity | 1 / call | 1 | 95,079 | 10,189 | 95,079 | 10,189 |
| history-ring | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 170,977 | 86,087 | 5,343.03 | 2,690.22 |
| history-ring | retained | 100 | get_hit_single | 1 / entry | 1 | 97,071 | 12,181 | 97,071 | 12,181 |
| history-ring | retained | 100 | get_miss_single | 1 / entry | 1 | 95,366 | 10,476 | 95,366 | 10,476 |
| history-ring | retained | 100 | is_empty | 1 / call | 1 | 95,027 | 10,137 | 95,027 | 10,137 |
| history-ring | retained | 100 | iter_all_false | 51 / entry | 1 | 110,156 | 25,266 | 2,159.92 | 495.41 |
| history-ring | retained | 100 | iter_all_true | 100 / entry | 1 | 120,032 | 35,142 | 1,200.32 | 351.42 |
| history-ring | retained | 100 | iter_any_hit | 51 / entry | 1 | 110,149 | 25,259 | 2,159.78 | 495.27 |
| history-ring | retained | 100 | iter_any_miss | 100 / entry | 1 | 120,025 | 35,135 | 1,200.25 | 351.35 |
| history-ring | retained | 100 | iter_find_middle | 51 / entry | 1 | 110,171 | 25,281 | 2,160.22 | 495.71 |
| history-ring | retained | 100 | iter_find_miss | 100 / entry | 1 | 120,047 | 35,157 | 1,200.47 | 351.57 |
| history-ring | retained | 100 | iter_from_end | 1 / call | 1 | 96,073 | 11,183 | 96,073 | 11,183 |
| history-ring | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 105,052 | 20,162 | 3,282.88 | 630.06 |
| history-ring | retained | 100 | iter_full | 100 / entry | 1 | 118,341 | 33,451 | 1,183.41 | 334.51 |
| history-ring | retained | 100 | iter_prefix32 | 32 / entry | 1 | 104,555 | 19,665 | 3,267.34 | 614.53 |
| history-ring | retained | 100 | iter_read_page32 | 32 / entry | 1 | 102,181 | 17,291 | 3,193.16 | 540.34 |
| history-ring | retained | 100 | iter_remaining | 1 / call | 1 | 96,940 | 12,050 | 96,940 | 12,050 |
| history-ring | retained | 100 | iter_size_hint | 1 / call | 1 | 96,655 | 11,765 | 96,655 | 11,765 |
| history-ring | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 118,012 | 33,122 | 1,180.12 | 331.22 |
| history-ring | retained | 100 | iter_try_next32 | 32 / entry | 1 | 104,411 | 19,521 | 3,262.84 | 610.03 |
| history-ring | retained | 100 | len | 1 / call | 1 | 95,034 | 10,144 | 95,034 | 10,144 |
| history-ring | retained | 100 | next_sequence | 1 / call | 1 | 95,146 | 10,256 | 95,146 | 10,256 |
| history-ring | retained | 100 | oldest_sequence | 1 / call | 1 | 95,155 | 10,265 | 95,155 | 10,265 |
| history-ring | retained | 100 | populate | 100 / entry | 1 | 587,746 | 502,352 | 5,877.46 | 5,023.52 |
| history-ring | retained | 100 | push_overwrite_batch32 | 32 / entry | 1 | 323,736 | 238,214 | 10,116.75 | 7,444.19 |
| history-ring | retained | 100 | push_overwrite_single | 1 / entry | 1 | 178,530 | 93,008 | 178,530 | 93,008 |
| history-ring | retained | 100 | read_page_end | 1 / call | 1 | 96,575 | 11,685 | 96,575 | 11,685 |
| history-ring | retained | 100 | read_page_middle32 | 32 / entry | 1 | 102,522 | 17,632 | 3,203.81 | 551 |
| history-ring | retained | 100 | read_page_tail32 | 8 / entry | 1 | 99,084 | 14,194 | 12,385.50 | 1,774.25 |
| history-ring | retained | 10,000 | capacity | 1 / call | 1 | 95,199 | 10,309 | 95,199 | 10,309 |
| history-ring | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 347,093 | 262,203 | 10,846.66 | 8,193.84 |
| history-ring | retained | 10,000 | get_hit_single | 1 / entry | 1 | 177,433 | 92,543 | 177,433 | 92,543 |
| history-ring | retained | 10,000 | get_miss_single | 1 / entry | 1 | 95,366 | 10,476 | 95,366 | 10,476 |
| history-ring | retained | 10,000 | is_empty | 1 / call | 1 | 95,147 | 10,257 | 95,147 | 10,257 |
| history-ring | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 1,248,273 | 1,163,383 | 249.60 | 232.63 |
| history-ring | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 2,397,395 | 2,312,505 | 239.74 | 231.25 |
| history-ring | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 1,248,266 | 1,163,376 | 249.60 | 232.63 |
| history-ring | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 2,397,388 | 2,312,498 | 239.74 | 231.25 |
| history-ring | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 1,248,284 | 1,163,394 | 249.61 | 232.63 |
| history-ring | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 2,397,406 | 2,312,516 | 239.74 | 231.25 |
| history-ring | retained | 10,000 | iter_from_end | 1 / call | 1 | 96,073 | 11,183 | 96,073 | 11,183 |
| history-ring | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 185,464 | 100,574 | 5,795.75 | 3,142.94 |
| history-ring | retained | 10,000 | iter_full | 10,000 / entry | 1 | 2,316,500 | 2,231,610 | 231.65 | 223.16 |
| history-ring | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 104,512 | 19,622 | 3,266 | 613.19 |
| history-ring | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 182,456 | 97,566 | 5,701.75 | 3,048.94 |
| history-ring | retained | 10,000 | iter_remaining | 1 / call | 1 | 177,302 | 92,412 | 177,302 | 92,412 |
| history-ring | retained | 10,000 | iter_size_hint | 1 / call | 1 | 177,017 | 92,127 | 177,017 | 92,127 |
| history-ring | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 2,197,375 | 2,112,485 | 219.74 | 211.25 |
| history-ring | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 184,823 | 99,933 | 5,775.72 | 3,122.91 |
| history-ring | retained | 10,000 | len | 1 / call | 1 | 95,154 | 10,264 | 95,154 | 10,264 |
| history-ring | retained | 10,000 | next_sequence | 1 / call | 1 | 95,146 | 10,256 | 95,146 | 10,256 |
| history-ring | retained | 10,000 | oldest_sequence | 1 / call | 1 | 95,155 | 10,265 | 95,155 | 10,265 |
| history-ring | retained | 10,000 | populate | 10,000 / entry | 20 | 45,467,479 | 43,759,721 | 4,546.75 | 4,375.97 |
| history-ring | retained | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 487,983 | 402,461 | 15,249.47 | 12,576.91 |
| history-ring | retained | 10,000 | push_overwrite_single | 1 / entry | 1 | 347,943 | 262,421 | 347,943 | 262,421 |
| history-ring | retained | 10,000 | read_page_end | 1 / call | 1 | 96,575 | 11,685 | 96,575 | 11,685 |
| history-ring | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 182,797 | 97,907 | 5,712.41 | 3,059.59 |
| history-ring | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 179,084 | 94,194 | 22,385.50 | 11,774.25 |
| history-ring | retained | 100,000 | capacity | 1 / call | 1 | 95,199 | 10,309 | 95,199 | 10,309 |
| history-ring | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,397,953 | 1,313,063 | 43,686.03 | 41,033.22 |
| history-ring | retained | 100,000 | get_hit_single | 1 / entry | 1 | 257,795 | 172,905 | 257,795 | 172,905 |
| history-ring | retained | 100,000 | get_miss_single | 1 / entry | 1 | 95,366 | 10,476 | 95,366 | 10,476 |
| history-ring | retained | 100,000 | is_empty | 1 / call | 1 | 95,147 | 10,257 | 95,147 | 10,257 |
| history-ring | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 11,354,796 | 11,269,906 | 227.09 | 225.39 |
| history-ring | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 22,689,319 | 22,604,429 | 226.89 | 226.04 |
| history-ring | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 11,354,789 | 11,269,899 | 227.09 | 225.39 |
| history-ring | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 22,689,312 | 22,604,422 | 226.89 | 226.04 |
| history-ring | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 11,354,807 | 11,269,917 | 227.09 | 225.39 |
| history-ring | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 22,689,330 | 22,604,440 | 226.89 | 226.04 |
| history-ring | retained | 100,000 | iter_from_end | 1 / call | 1 | 96,073 | 11,183 | 96,073 | 11,183 |
| history-ring | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 265,305 | 180,415 | 8,290.78 | 5,637.97 |
| history-ring | retained | 100,000 | iter_full | 100,000 / entry | 1 | 21,888,424 | 21,803,534 | 218.88 | 218.04 |
| history-ring | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 104,512 | 19,622 | 3,266 | 613.19 |
| history-ring | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 262,376 | 177,486 | 8,199.25 | 5,546.44 |
| history-ring | retained | 100,000 | iter_remaining | 1 / call | 1 | 257,664 | 172,774 | 257,664 | 172,774 |
| history-ring | retained | 100,000 | iter_size_hint | 1 / call | 1 | 257,379 | 172,489 | 257,379 | 172,489 |
| history-ring | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 20,689,299 | 20,604,409 | 206.89 | 206.04 |
| history-ring | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 264,664 | 179,774 | 8,270.75 | 5,617.94 |
| history-ring | retained | 100,000 | len | 1 / call | 1 | 95,154 | 10,264 | 95,154 | 10,264 |
| history-ring | retained | 100,000 | next_sequence | 1 / call | 1 | 95,146 | 10,256 | 95,146 | 10,256 |
| history-ring | retained | 100,000 | oldest_sequence | 1 / call | 1 | 95,155 | 10,265 | 95,155 | 10,265 |
| history-ring | retained | 100,000 | populate | 100,000 / entry | 196 | 484,766,001 | 468,030,307 | 4,847.66 | 4,680.30 |
| history-ring | retained | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 647,230 | 561,708 | 20,225.94 | 17,553.38 |
| history-ring | retained | 100,000 | push_overwrite_single | 1 / entry | 1 | 338,530 | 253,008 | 338,530 | 253,008 |
| history-ring | retained | 100,000 | read_page_end | 1 / call | 1 | 96,575 | 11,685 | 96,575 | 11,685 |
| history-ring | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 262,717 | 177,827 | 8,209.91 | 5,557.09 |
| history-ring | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,084 | 94,194 | 22,385.50 | 11,774.25 |
| history-ring | stable | 100 | capacity | 1 / call | 1 | 95,947 | 10,835 | 95,947 | 10,835 |
| history-ring | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 251,540 | 166,314 | 7,860.62 | 5,197.31 |
| history-ring | stable | 100 | get_hit_single | 1 / entry | 1 | 177,755 | 92,643 | 177,755 | 92,643 |
| history-ring | stable | 100 | get_miss_single | 1 / entry | 1 | 96,123 | 11,011 | 96,123 | 11,011 |
| history-ring | stable | 100 | is_empty | 1 / call | 1 | 95,895 | 10,783 | 95,895 | 10,783 |
| history-ring | stable | 100 | iter_all_false | 51 / entry | 1 | 190,385 | 105,273 | 3,733.04 | 2,064.18 |
| history-ring | stable | 100 | iter_all_true | 100 / entry | 1 | 200,085 | 114,973 | 2,000.85 | 1,149.73 |
| history-ring | stable | 100 | iter_any_hit | 51 / entry | 1 | 190,378 | 105,266 | 3,732.90 | 2,064.04 |
| history-ring | stable | 100 | iter_any_miss | 100 / entry | 1 | 200,078 | 114,966 | 2,000.78 | 1,149.66 |
| history-ring | stable | 100 | iter_find_middle | 51 / entry | 1 | 190,396 | 105,275 | 3,733.25 | 2,064.22 |
| history-ring | stable | 100 | iter_find_miss | 100 / entry | 1 | 200,096 | 114,975 | 2,000.96 | 1,149.75 |
| history-ring | stable | 100 | iter_from_end | 1 / call | 1 | 176,967 | 91,741 | 176,967 | 91,741 |
| history-ring | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 185,594 | 100,368 | 5,799.81 | 3,136.50 |
| history-ring | stable | 100 | iter_full | 100 / entry | 1 | 198,619 | 113,393 | 1,986.19 | 1,133.93 |
| history-ring | stable | 100 | iter_prefix32 | 32 / entry | 1 | 185,185 | 99,959 | 5,787.03 | 3,123.72 |
| history-ring | stable | 100 | iter_read_page32 | 32 / entry | 1 | 184,732 | 99,512 | 5,772.88 | 3,109.75 |
| history-ring | stable | 100 | iter_remaining | 1 / call | 1 | 177,521 | 92,409 | 177,521 | 92,409 |
| history-ring | stable | 100 | iter_size_hint | 1 / call | 1 | 177,461 | 92,235 | 177,461 | 92,235 |
| history-ring | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 198,065 | 112,953 | 1,980.65 | 1,129.53 |
| history-ring | stable | 100 | iter_try_next32 | 32 / entry | 1 | 184,953 | 99,727 | 5,779.78 | 3,116.47 |
| history-ring | stable | 100 | len | 1 / call | 1 | 95,902 | 10,790 | 95,902 | 10,790 |
| history-ring | stable | 100 | next_sequence | 1 / call | 1 | 95,903 | 10,791 | 95,903 | 10,791 |
| history-ring | stable | 100 | oldest_sequence | 1 / call | 1 | 95,912 | 10,800 | 95,912 | 10,800 |
| history-ring | stable | 100 | populate | 100 / entry | 1 | 722,907 | 637,177 | 7,229.07 | 6,371.77 |
| history-ring | stable | 100 | push_overwrite_batch32 | 32 / entry | 1 | 475,205 | 389,347 | 14,850.16 | 12,167.09 |
| history-ring | stable | 100 | push_overwrite_single | 1 / entry | 1 | 339,200 | 253,456 | 339,200 | 253,456 |
| history-ring | stable | 100 | read_page_end | 1 / call | 1 | 177,469 | 92,243 | 177,469 | 92,243 |
| history-ring | stable | 100 | read_page_middle32 | 32 / entry | 1 | 185,073 | 99,853 | 5,783.53 | 3,120.41 |
| history-ring | stable | 100 | read_page_tail32 | 8 / entry | 1 | 179,908 | 94,695 | 22,488.50 | 11,836.88 |
| history-ring | stable | 10,000 | capacity | 1 / call | 1 | 96,181 | 10,955 | 96,181 | 10,955 |
| history-ring | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 343,997 | 258,771 | 10,749.91 | 8,086.59 |
| history-ring | stable | 10,000 | get_hit_single | 1 / entry | 1 | 178,254 | 93,028 | 178,254 | 93,028 |
| history-ring | stable | 10,000 | get_miss_single | 1 / entry | 1 | 96,348 | 11,122 | 96,348 | 11,122 |
| history-ring | stable | 10,000 | is_empty | 1 / call | 1 | 96,129 | 10,903 | 96,129 | 10,903 |
| history-ring | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 1,301,623 | 1,216,397 | 260.27 | 243.23 |
| history-ring | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 2,343,289 | 2,258,063 | 234.33 | 225.81 |
| history-ring | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 1,301,616 | 1,216,390 | 260.27 | 243.23 |
| history-ring | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 2,343,282 | 2,258,056 | 234.33 | 225.81 |
| history-ring | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 1,301,409 | 1,216,297 | 260.23 | 243.21 |
| history-ring | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 2,343,075 | 2,257,963 | 234.31 | 225.80 |
| history-ring | stable | 10,000 | iter_from_end | 1 / call | 1 | 176,967 | 91,741 | 176,967 | 91,741 |
| history-ring | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 265,918 | 180,692 | 8,309.94 | 5,646.62 |
| history-ring | stable | 10,000 | iter_full | 10,000 / entry | 1 | 2,262,398 | 2,177,172 | 226.24 | 217.72 |
| history-ring | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 185,146 | 99,920 | 5,785.81 | 3,122.50 |
| history-ring | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 264,412 | 179,186 | 8,262.88 | 5,599.56 |
| history-ring | stable | 10,000 | iter_remaining | 1 / call | 1 | 178,020 | 92,794 | 178,020 | 92,794 |
| history-ring | stable | 10,000 | iter_size_hint | 1 / call | 1 | 177,735 | 92,509 | 177,735 | 92,509 |
| history-ring | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 2,143,269 | 2,058,043 | 214.33 | 205.80 |
| history-ring | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 265,277 | 180,051 | 8,289.91 | 5,626.59 |
| history-ring | stable | 10,000 | len | 1 / call | 1 | 96,136 | 10,910 | 96,136 | 10,910 |
| history-ring | stable | 10,000 | next_sequence | 1 / call | 1 | 96,128 | 10,902 | 96,128 | 10,902 |
| history-ring | stable | 10,000 | oldest_sequence | 1 / call | 1 | 96,137 | 10,911 | 96,137 | 10,911 |
| history-ring | stable | 10,000 | populate | 10,000 / entry | 20 | 45,574,441 | 43,859,623 | 4,557.44 | 4,385.96 |
| history-ring | stable | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 638,725 | 552,867 | 19,960.16 | 17,277.09 |
| history-ring | stable | 10,000 | push_overwrite_single | 1 / entry | 1 | 507,733 | 421,875 | 507,733 | 421,875 |
| history-ring | stable | 10,000 | read_page_end | 1 / call | 1 | 177,469 | 92,243 | 177,469 | 92,243 |
| history-ring | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 264,753 | 179,527 | 8,273.53 | 5,610.22 |
| history-ring | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 180,023 | 94,911 | 22,502.88 | 11,863.88 |
| history-ring | stable | 100,000 | capacity | 1 / call | 1 | 96,181 | 10,955 | 96,181 | 10,955 |
| history-ring | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 912,217 | 826,991 | 28,506.78 | 25,843.47 |
| history-ring | stable | 100,000 | get_hit_single | 1 / entry | 1 | 258,528 | 173,302 | 258,528 | 173,302 |
| history-ring | stable | 100,000 | get_miss_single | 1 / entry | 1 | 96,348 | 11,122 | 96,348 | 11,122 |
| history-ring | stable | 100,000 | is_empty | 1 / call | 1 | 96,129 | 10,903 | 96,129 | 10,903 |
| history-ring | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 11,160,514 | 11,075,288 | 223.21 | 221.50 |
| history-ring | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 22,140,125 | 22,054,899 | 221.40 | 220.55 |
| history-ring | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 11,160,507 | 11,075,281 | 223.21 | 221.50 |
| history-ring | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 22,140,118 | 22,054,892 | 221.40 | 220.55 |
| history-ring | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 11,160,300 | 11,075,188 | 223.20 | 221.50 |
| history-ring | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 22,139,911 | 22,054,799 | 221.40 | 220.55 |
| history-ring | stable | 100,000 | iter_from_end | 1 / call | 1 | 176,967 | 91,741 | 176,967 | 91,741 |
| history-ring | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 265,759 | 180,533 | 8,304.97 | 5,641.66 |
| history-ring | stable | 100,000 | iter_full | 100,000 / entry | 1 | 21,339,234 | 21,254,008 | 213.39 | 212.54 |
| history-ring | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 185,146 | 99,920 | 5,785.81 | 3,122.50 |
| history-ring | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 264,213 | 178,987 | 8,256.66 | 5,593.34 |
| history-ring | stable | 100,000 | iter_remaining | 1 / call | 1 | 258,294 | 173,068 | 258,294 | 173,068 |
| history-ring | stable | 100,000 | iter_size_hint | 1 / call | 1 | 258,009 | 172,783 | 258,009 | 172,783 |
| history-ring | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 20,140,105 | 20,054,879 | 201.40 | 200.55 |
| history-ring | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 265,118 | 179,892 | 8,284.94 | 5,621.62 |
| history-ring | stable | 100,000 | len | 1 / call | 1 | 96,136 | 10,910 | 96,136 | 10,910 |
| history-ring | stable | 100,000 | next_sequence | 1 / call | 1 | 96,128 | 10,902 | 96,128 | 10,902 |
| history-ring | stable | 100,000 | oldest_sequence | 1 / call | 1 | 96,137 | 10,911 | 96,137 | 10,911 |
| history-ring | stable | 100,000 | populate | 100,000 / entry | 196 | 493,879,828 | 477,074,418 | 4,938.80 | 4,770.74 |
| history-ring | stable | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 717,875 | 632,017 | 22,433.59 | 19,750.53 |
| history-ring | stable | 100,000 | push_overwrite_single | 1 / entry | 1 | 499,425 | 413,567 | 499,425 | 413,567 |
| history-ring | stable | 100,000 | read_page_end | 1 / call | 1 | 177,469 | 92,243 | 177,469 | 92,243 |
| history-ring | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 264,554 | 179,328 | 8,267.31 | 5,604 |
| history-ring | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 180,023 | 94,911 | 22,502.88 | 11,863.88 |

## Committed memory

Median before → after (net change) for each case. Full counters, all IC capacities and the median of each trial's maximum observed committed snapshot are in the memory CSVs. Missing counters remain unavailable.

| Collection | Placement | Size | Case | Wasm capacity bytes | Stable capacity bytes | Allocated block bytes |
|---|---|---:|---|---:|---:|---:|
| append-log | retained | 100 | append_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | append_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | first_position | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_any_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_any_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_find_middle | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_from_end | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_from_middle32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_read_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_remaining | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_size_hint | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_try_fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_try_next32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | next_position | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,968 → 24,320 (4,352) |
| append-log | retained | 100 | prune_before_budget256 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | prune_before_budget32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | prune_before_noop | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | prune_before_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | read_page_end | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | read_page_middle32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | read_page_tail32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 10,000 | append_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | append_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | first_position | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_any_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_any_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_find_middle | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_from_end | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_from_middle32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_read_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_remaining | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_size_hint | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_try_fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_try_next32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | next_position | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,968 → 118,528 (98,560) |
| append-log | retained | 10,000 | prune_before_budget256 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | prune_before_budget32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | prune_before_noop | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | prune_before_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | read_page_end | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | read_page_middle32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | read_page_tail32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 100,000 | append_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | append_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | first_position | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_any_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_any_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_find_middle | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_from_end | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_from_middle32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_read_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_remaining | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_size_hint | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_try_fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_try_next32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | next_position | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,968 → 966,400 (946,432) |
| append-log | retained | 100,000 | prune_before_budget256 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | prune_before_budget32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | prune_before_noop | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | prune_before_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | read_page_end | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | read_page_middle32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | read_page_tail32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100 | append_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | append_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | first_position | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_any_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_any_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_find_middle | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_from_end | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_from_middle32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_read_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_remaining | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_size_hint | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_try_fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_try_next32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | next_position | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,968 → 24,320 (4,352) |
| append-log | stable | 100 | prune_before_budget256 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | prune_before_budget32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | prune_before_noop | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | prune_before_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | read_page_end | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | read_page_middle32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | read_page_tail32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 10,000 | append_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | append_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | first_position | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_any_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_any_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_find_middle | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_from_end | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_from_middle32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_read_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_remaining | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_size_hint | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_try_fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_try_next32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | next_position | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,968 → 118,528 (98,560) |
| append-log | stable | 10,000 | prune_before_budget256 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | prune_before_budget32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | prune_before_noop | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | prune_before_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | read_page_end | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | read_page_middle32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | read_page_tail32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 100,000 | append_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | append_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | first_position | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_any_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_any_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_find_middle | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_from_end | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_from_middle32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_read_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_remaining | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_size_hint | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_try_fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_try_next32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | next_position | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,968 → 966,400 (946,432) |
| append-log | stable | 100,000 | prune_before_budget256 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | prune_before_budget32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | prune_before_noop | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | prune_before_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | read_page_end | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | read_page_middle32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | read_page_tail32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100 | back | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | front | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_any_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_any_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_find_middle | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_from_end | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_from_middle32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_read_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_remaining | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_size_hint | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_try_fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_try_next32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | pop_back_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | pop_back_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | pop_front_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | pop_front_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,968 → 24,320 (4,352) |
| deque | retained | 100 | push_back_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | push_back_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | push_front_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | push_front_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | read_page_end | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | read_page_middle32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | read_page_tail32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | truncate_front_budget256 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | truncate_front_budget32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | truncate_front_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 10,000 | back | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | front | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_any_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_any_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_find_middle | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_from_end | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_from_middle32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_read_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_remaining | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_size_hint | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_try_fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_try_next32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | pop_back_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | pop_back_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | pop_front_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | pop_front_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,968 → 118,528 (98,560) |
| deque | retained | 10,000 | push_back_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | push_back_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | push_front_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | push_front_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | read_page_end | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | read_page_middle32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | read_page_tail32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | truncate_front_budget256 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | truncate_front_budget32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | truncate_front_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 100,000 | back | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | front | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_any_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_any_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_find_middle | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_from_end | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_from_middle32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_read_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_remaining | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_size_hint | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_try_fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_try_next32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | pop_back_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | pop_back_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | pop_front_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | pop_front_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,968 → 966,400 (946,432) |
| deque | retained | 100,000 | push_back_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | push_back_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | push_front_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | push_front_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | read_page_end | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | read_page_middle32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | read_page_tail32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | truncate_front_budget256 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | truncate_front_budget32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | truncate_front_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100 | back | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | front | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_any_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_any_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_find_middle | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_from_end | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_from_middle32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_read_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_remaining | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_size_hint | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_try_fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_try_next32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | pop_back_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | pop_back_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | pop_front_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | pop_front_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,968 → 24,320 (4,352) |
| deque | stable | 100 | push_back_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | push_back_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | push_front_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | push_front_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | read_page_end | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | read_page_middle32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | read_page_tail32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | truncate_front_budget256 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | truncate_front_budget32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | truncate_front_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 10,000 | back | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | front | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_any_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_any_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_find_middle | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_from_end | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_from_middle32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_read_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_remaining | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_size_hint | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_try_fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_try_next32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | pop_back_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | pop_back_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | pop_front_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | pop_front_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,968 → 118,528 (98,560) |
| deque | stable | 10,000 | push_back_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | push_back_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | push_front_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | push_front_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | read_page_end | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | read_page_middle32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | read_page_tail32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | truncate_front_budget256 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | truncate_front_budget32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | truncate_front_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| deque | stable | 100,000 | back | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | front | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_any_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_any_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_find_middle | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_from_end | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_from_middle32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_read_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_remaining | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_size_hint | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_try_fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_try_next32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | pop_back_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | pop_back_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | pop_front_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | pop_front_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,968 → 966,400 (946,432) |
| deque | stable | 100,000 | push_back_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | push_back_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | push_front_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | push_front_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | read_page_end | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | read_page_middle32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | read_page_tail32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | truncate_front_budget256 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | truncate_front_budget32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | truncate_front_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100 | capacity | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_any_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_any_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_find_middle | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_from_end | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_from_middle32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_read_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_remaining | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_size_hint | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_try_fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_try_next32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | next_sequence | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | oldest_sequence | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,968 → 24,320 (4,352) |
| history-ring | retained | 100 | push_overwrite_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | push_overwrite_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | read_page_end | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | read_page_middle32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | read_page_tail32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 10,000 | capacity | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_any_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_any_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_find_middle | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_from_end | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_from_middle32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_read_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_remaining | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_size_hint | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_try_fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_try_next32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | next_sequence | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | oldest_sequence | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,968 → 118,528 (98,560) |
| history-ring | retained | 10,000 | push_overwrite_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | push_overwrite_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | read_page_end | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | read_page_middle32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | read_page_tail32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 100,000 | capacity | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_any_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_any_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_find_middle | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_from_end | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_from_middle32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_read_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_remaining | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_size_hint | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_try_fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_try_next32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | next_sequence | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | oldest_sequence | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,968 → 966,400 (946,432) |
| history-ring | retained | 100,000 | push_overwrite_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | push_overwrite_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | read_page_end | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | read_page_middle32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | read_page_tail32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100 | capacity | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_any_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_any_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_find_middle | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_from_end | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_from_middle32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_read_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_remaining | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_size_hint | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_try_fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_try_next32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | next_sequence | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | oldest_sequence | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,968 → 24,320 (4,352) |
| history-ring | stable | 100 | push_overwrite_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | push_overwrite_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | read_page_end | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | read_page_middle32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | read_page_tail32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 10,000 | capacity | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_any_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_any_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_find_middle | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_from_end | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_from_middle32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_read_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_remaining | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_size_hint | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_try_fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_try_next32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | next_sequence | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | oldest_sequence | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,968 → 118,528 (98,560) |
| history-ring | stable | 10,000 | push_overwrite_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | push_overwrite_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | read_page_end | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | read_page_middle32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | read_page_tail32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 100,000 | capacity | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_any_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_any_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_find_middle | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_from_end | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_from_middle32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_read_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_remaining | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_size_hint | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_try_fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_try_next32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | next_sequence | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | oldest_sequence | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,968 → 966,400 (946,432) |
| history-ring | stable | 100,000 | push_overwrite_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | push_overwrite_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | read_page_end | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | read_page_middle32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | read_page_tail32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |

## API coverage

Method names identify the public API exercised by each timed workload. A row can cover collaborating methods; it is not an isolated timing for each method in that row. The mandatory source/catalog check passed with scope **explicit subset/custom configuration**: [coverage.json](coverage.json). The exact authoritative method classifications, case catalog and exclusions are archived in [api-coverage.json](api-coverage.json); the checker is [check-api-coverage.py](check-api-coverage.py). These inputs are hash-bound to the raw run's source manifest.

| Method | Timed case(s) |
|---|---|
| `AppendLog::append` | append-log/append_batch32, append-log/append_single |
| `AppendLog::first_position` | append-log/first_position |
| `AppendLog::get` | append-log/get_hit_batch32, append-log/get_hit_single, append-log/get_miss_single |
| `AppendLog::is_empty` | append-log/is_empty |
| `AppendLog::iter` | append-log/iter_full, append-log/iter_prefix32 |
| `AppendLog::iter_from` | append-log/iter_all_false, append-log/iter_all_true, append-log/iter_any_hit, append-log/iter_any_miss, append-log/iter_find_middle, append-log/iter_find_miss, append-log/iter_from_end, append-log/iter_from_middle32, append-log/iter_read_page32, append-log/iter_remaining, append-log/iter_size_hint, append-log/iter_try_fold_full, append-log/iter_try_next32 |
| `AppendLog::len` | append-log/len |
| `AppendLog::next_position` | append-log/next_position |
| `AppendLog::prune_before` | append-log/prune_before_budget256, append-log/prune_before_budget32, append-log/prune_before_noop, append-log/prune_before_single |
| `AppendLog::read_page` | append-log/read_page_end, append-log/read_page_middle32, append-log/read_page_tail32 |
| `Deque::back` | deque/back |
| `Deque::front` | deque/front |
| `Deque::get` | deque/get_hit_batch32, deque/get_hit_single, deque/get_miss_single |
| `Deque::is_empty` | deque/is_empty |
| `Deque::iter` | deque/iter_full, deque/iter_prefix32 |
| `Deque::iter_from` | deque/iter_all_false, deque/iter_all_true, deque/iter_any_hit, deque/iter_any_miss, deque/iter_find_middle, deque/iter_find_miss, deque/iter_from_end, deque/iter_from_middle32, deque/iter_read_page32, deque/iter_remaining, deque/iter_size_hint, deque/iter_try_fold_full, deque/iter_try_next32 |
| `Deque::len` | deque/len |
| `Deque::pop_back` | deque/pop_back_batch32, deque/pop_back_single |
| `Deque::pop_front` | deque/pop_front_batch32, deque/pop_front_single |
| `Deque::push_back` | deque/push_back_batch32, deque/push_back_single |
| `Deque::push_front` | deque/push_front_batch32, deque/push_front_single |
| `Deque::read_page` | deque/read_page_end, deque/read_page_middle32, deque/read_page_tail32 |
| `Deque::truncate_front` | deque/truncate_front_budget256, deque/truncate_front_budget32, deque/truncate_front_single |
| `HistoryRing::capacity` | history-ring/capacity |
| `HistoryRing::get` | history-ring/get_hit_batch32, history-ring/get_hit_single, history-ring/get_miss_single |
| `HistoryRing::is_empty` | history-ring/is_empty |
| `HistoryRing::iter` | history-ring/iter_full, history-ring/iter_prefix32 |
| `HistoryRing::iter_from` | history-ring/iter_all_false, history-ring/iter_all_true, history-ring/iter_any_hit, history-ring/iter_any_miss, history-ring/iter_find_middle, history-ring/iter_find_miss, history-ring/iter_from_end, history-ring/iter_from_middle32, history-ring/iter_read_page32, history-ring/iter_remaining, history-ring/iter_size_hint, history-ring/iter_try_fold_full, history-ring/iter_try_next32 |
| `HistoryRing::len` | history-ring/len |
| `HistoryRing::next_sequence` | history-ring/next_sequence |
| `HistoryRing::oldest_sequence` | history-ring/oldest_sequence |
| `HistoryRing::push` | history-ring/push_overwrite_batch32, history-ring/push_overwrite_single |
| `HistoryRing::read_page` | history-ring/read_page_end, history-ring/read_page_middle32, history-ring/read_page_tail32 |
| `Iterator::try_fold` | append-log/iter_try_fold_full, deque/iter_try_fold_full, history-ring/iter_try_fold_full |
| `SequenceIter::next` | append-log/iter_all_false, append-log/iter_all_true, append-log/iter_any_hit, append-log/iter_any_miss, append-log/iter_find_middle, append-log/iter_find_miss, append-log/iter_from_end, append-log/iter_from_middle32, append-log/iter_full, append-log/iter_prefix32, append-log/iter_try_fold_full, deque/iter_all_false, deque/iter_all_true, deque/iter_any_hit, deque/iter_any_miss, deque/iter_find_middle, deque/iter_find_miss, deque/iter_from_end, deque/iter_from_middle32, deque/iter_full, deque/iter_prefix32, deque/iter_try_fold_full, history-ring/iter_all_false, history-ring/iter_all_true, history-ring/iter_any_hit, history-ring/iter_any_miss, history-ring/iter_find_middle, history-ring/iter_find_miss, history-ring/iter_from_end, history-ring/iter_from_middle32, history-ring/iter_full, history-ring/iter_prefix32, history-ring/iter_try_fold_full |
| `SequenceIter::read_page` | append-log/iter_read_page32, deque/iter_read_page32, history-ring/iter_read_page32 |
| `SequenceIter::remaining` | append-log/iter_read_page32, append-log/iter_remaining, deque/iter_read_page32, deque/iter_remaining, history-ring/iter_read_page32, history-ring/iter_remaining |
| `SequenceIter::size_hint` | append-log/iter_size_hint, deque/iter_size_hint, history-ring/iter_size_hint |
| `SequenceIter::try_next` | append-log/iter_try_next32, deque/iter_try_next32, history-ring/iter_try_next32 |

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
- Archived raw-file SHA-256: `31c78044ef5da927e3219fc9077586e056c765c84c4009f827a88198f938a37c` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [append-log-retained](artifacts/append-log-retained.wasm) | 1,032,606 | `ba8ec240e9a09915f86ae8022014c7ca8251c9865cf97a62881591b92e0a3494` |
| [append-log-stable](artifacts/append-log-stable.wasm) | 1,032,651 | `b5d733b82ae63cd2fbfff773c57c70c0f2c482a254fc7d874b9038e38bcb2030` |
| [deque-retained](artifacts/deque-retained.wasm) | 1,032,165 | `bda37eab6e6737f6fa0c66845c27cd6c2aacc6063fc0101335d54c36ce513574` |
| [deque-stable](artifacts/deque-stable.wasm) | 1,032,210 | `0c05d6772c724e333e963f9847ad68ac720872c0041b6ff1fc1f09688dfeb0c3` |
| [history-ring-retained](artifacts/history-ring-retained.wasm) | 1,028,868 | `c328723a703cd8348b8fbc5c54435f6f9673d700d1fb36053f9f9ff596cf6003` |
| [history-ring-stable](artifacts/history-ring-stable.wasm) | 1,028,913 | `2fc018cc400e8030e7dc668f717520e310e430509ec0d22c9adbad55d7655eec` |
