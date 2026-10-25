# cdk-rsx collection API benchmark — 2026-10-17 03:54:44 UTC

Focused configuration (complete for the selected cases): 1,252 cases, 1,252 verified samples, 5,146 measured canister messages; 1 trial(s) per case. Sizes: 100, 100,000. Placements: retained, stable.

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
| bloom-filter | retained | 100 | capacity | 1 / calls | 1 | 93,185 | 8,263 | 93,185 | 8,263 |
| bloom-filter | retained | 100 | clear | 1 / calls | 1 | 173,989 | 88,567 | 173,989 | 88,567 |
| bloom-filter | retained | 100 | contains_hit_batch32 | 32 / queries | 1 | 172,549 | 87,627 | 5,392.16 | 2,738.34 |
| bloom-filter | retained | 100 | contains_hit_single | 1 / queries | 1 | 96,164 | 11,242 | 96,164 | 11,242 |
| bloom-filter | retained | 100 | contains_miss_batch32 | 32 / absent queries | 1 | 160,009 | 75,087 | 5,000.28 | 2,346.47 |
| bloom-filter | retained | 100 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 8,357,603 | 8,272,427 | 2,040.43 | 2,019.64 |
| bloom-filter | retained | 100 | contains_miss_single | 1 / absent queries | 1 | 95,780 | 10,858 | 95,780 | 10,858 |
| bloom-filter | retained | 100 | extend_duplicates32 | 32 / insertions | 1 | 163,454 | 78,032 | 5,107.94 | 2,438.50 |
| bloom-filter | retained | 100 | extend_new32 | 32 / insertions | 1 | 304,702 | 219,280 | 9,521.94 | 6,852.50 |
| bloom-filter | retained | 100 | info | 1 / calls | 1 | 93,233 | 8,311 | 93,233 | 8,311 |
| bloom-filter | retained | 100 | insert_after_clear | 1 / insertions | 1 | 177,778 | 92,356 | 177,778 | 92,356 |
| bloom-filter | retained | 100 | insert_duplicate_single | 1 / insertions | 1 | 95,852 | 10,430 | 95,852 | 10,430 |
| bloom-filter | retained | 100 | insert_new_single | 1 / insertions | 1 | 177,766 | 92,344 | 177,766 | 92,344 |
| bloom-filter | retained | 100 | is_empty_cleared | 1 / calls | 1 | 93,189 | 8,267 | 93,189 | 8,267 |
| bloom-filter | retained | 100 | is_empty_populated | 1 / calls | 1 | 93,180 | 8,258 | 93,180 | 8,258 |
| bloom-filter | retained | 100 | new_empty | 1 / calls | 1 | 257,712 | 170,405 | 257,712 | 170,405 |
| bloom-filter | retained | 100 | populate | 100 / insertion | 1 | 656,391 | 570,616 | 6,563.91 | 5,706.16 |
| bloom-filter | retained | 100 | with_config | 1 / calls | 1 | 257,808 | 170,501 | 257,808 | 170,501 |
| bloom-filter | retained | 100,000 | capacity | 1 / calls | 1 | 93,194 | 8,272 | 93,194 | 8,272 |
| bloom-filter | retained | 100,000 | clear | 1 / calls | 1 | 173,989 | 88,567 | 173,989 | 88,567 |
| bloom-filter | retained | 100,000 | contains_hit_batch32 | 32 / queries | 1 | 422,086 | 337,164 | 13,190.19 | 10,536.38 |
| bloom-filter | retained | 100,000 | contains_hit_single | 1 / queries | 1 | 176,477 | 91,555 | 176,477 | 91,555 |
| bloom-filter | retained | 100,000 | contains_miss_batch32 | 32 / absent queries | 1 | 409,357 | 324,435 | 12,792.41 | 10,138.59 |
| bloom-filter | retained | 100,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 9,895,349 | 9,810,173 | 2,415.86 | 2,395.06 |
| bloom-filter | retained | 100,000 | contains_miss_single | 1 / absent queries | 1 | 176,030 | 91,108 | 176,030 | 91,108 |
| bloom-filter | retained | 100,000 | extend_duplicates32 | 32 / insertions | 1 | 413,406 | 327,984 | 12,918.94 | 10,249.50 |
| bloom-filter | retained | 100,000 | extend_new32 | 32 / insertions | 1 | 794,654 | 709,232 | 24,832.94 | 22,163.50 |
| bloom-filter | retained | 100,000 | info | 1 / calls | 1 | 93,122 | 8,200 | 93,122 | 8,200 |
| bloom-filter | retained | 100,000 | insert_after_clear | 1 / insertions | 1 | 338,089 | 252,667 | 338,089 | 252,667 |
| bloom-filter | retained | 100,000 | insert_duplicate_single | 1 / insertions | 1 | 176,163 | 90,741 | 176,163 | 90,741 |
| bloom-filter | retained | 100,000 | insert_new_single | 1 / insertions | 1 | 338,077 | 252,655 | 338,077 | 252,655 |
| bloom-filter | retained | 100,000 | is_empty_cleared | 1 / calls | 1 | 93,189 | 8,267 | 93,189 | 8,267 |
| bloom-filter | retained | 100,000 | is_empty_populated | 1 / calls | 1 | 93,189 | 8,267 | 93,189 | 8,267 |
| bloom-filter | retained | 100,000 | new_empty | 1 / calls | 1 | 250,139 | 162,801 | 250,139 | 162,801 |
| bloom-filter | retained | 100,000 | populate | 100,000 / insertion | 196 | 574,827,835 | 558,083,646 | 5,748.28 | 5,580.84 |
| bloom-filter | retained | 100,000 | with_config | 1 / calls | 1 | 250,235 | 162,897 | 250,235 | 162,897 |
| bloom-filter | stable | 100 | capacity | 1 / calls | 1 | 93,185 | 8,263 | 93,185 | 8,263 |
| bloom-filter | stable | 100 | clear | 1 / calls | 1 | 173,989 | 88,567 | 173,989 | 88,567 |
| bloom-filter | stable | 100 | contains_hit_batch32 | 32 / queries | 1 | 247,145 | 162,223 | 7,723.28 | 5,069.47 |
| bloom-filter | stable | 100 | contains_hit_single | 1 / queries | 1 | 175,840 | 90,918 | 175,840 | 90,918 |
| bloom-filter | stable | 100 | contains_miss_batch32 | 32 / absent queries | 1 | 234,605 | 149,683 | 7,331.41 | 4,677.59 |
| bloom-filter | stable | 100 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 7,736,597 | 7,651,421 | 1,888.82 | 1,868.02 |
| bloom-filter | stable | 100 | contains_miss_single | 1 / absent queries | 1 | 175,456 | 90,534 | 175,456 | 90,534 |
| bloom-filter | stable | 100 | extend_duplicates32 | 32 / insertions | 1 | 237,820 | 152,398 | 7,431.88 | 4,762.44 |
| bloom-filter | stable | 100 | extend_new32 | 32 / insertions | 1 | 456,092 | 370,670 | 14,252.88 | 11,583.44 |
| bloom-filter | stable | 100 | info | 1 / calls | 1 | 93,233 | 8,311 | 93,233 | 8,311 |
| bloom-filter | stable | 100 | insert_after_clear | 1 / insertions | 1 | 337,352 | 251,930 | 337,352 | 251,930 |
| bloom-filter | stable | 100 | insert_duplicate_single | 1 / insertions | 1 | 175,528 | 90,106 | 175,528 | 90,106 |
| bloom-filter | stable | 100 | insert_new_single | 1 / insertions | 1 | 337,349 | 251,927 | 337,349 | 251,927 |
| bloom-filter | stable | 100 | is_empty_cleared | 1 / calls | 1 | 93,069 | 8,147 | 93,069 | 8,147 |
| bloom-filter | stable | 100 | is_empty_populated | 1 / calls | 1 | 93,180 | 8,258 | 93,180 | 8,258 |
| bloom-filter | stable | 100 | new_empty | 1 / calls | 1 | 407,867 | 320,329 | 407,867 | 320,329 |
| bloom-filter | stable | 100 | populate | 100 / insertion | 1 | 791,282 | 705,171 | 7,912.82 | 7,051.71 |
| bloom-filter | stable | 100 | with_config | 1 / calls | 1 | 407,963 | 320,425 | 407,963 | 320,425 |
| bloom-filter | stable | 100,000 | capacity | 1 / calls | 1 | 93,185 | 8,263 | 93,185 | 8,263 |
| bloom-filter | stable | 100,000 | clear | 1 / calls | 1 | 173,989 | 88,567 | 173,989 | 88,567 |
| bloom-filter | stable | 100,000 | contains_hit_batch32 | 32 / queries | 1 | 412,803 | 327,881 | 12,900.09 | 10,246.28 |
| bloom-filter | stable | 100,000 | contains_hit_single | 1 / queries | 1 | 176,065 | 91,143 | 176,065 | 91,143 |
| bloom-filter | stable | 100,000 | contains_miss_batch32 | 32 / absent queries | 1 | 480,074 | 395,152 | 15,002.31 | 12,348.50 |
| bloom-filter | stable | 100,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 8,914,304 | 8,829,128 | 2,176.34 | 2,155.55 |
| bloom-filter | stable | 100,000 | contains_miss_single | 1 / absent queries | 1 | 175,618 | 90,696 | 175,618 | 90,696 |
| bloom-filter | stable | 100,000 | extend_duplicates32 | 32 / insertions | 1 | 404,984 | 319,562 | 12,655.75 | 9,986.31 |
| bloom-filter | stable | 100,000 | extend_new32 | 32 / insertions | 1 | 943,256 | 857,834 | 29,476.75 | 26,807.31 |
| bloom-filter | stable | 100,000 | info | 1 / calls | 1 | 93,122 | 8,200 | 93,122 | 8,200 |
| bloom-filter | stable | 100,000 | insert_after_clear | 1 / insertions | 1 | 417,562 | 332,140 | 417,562 | 332,140 |
| bloom-filter | stable | 100,000 | insert_duplicate_single | 1 / insertions | 1 | 175,751 | 90,329 | 175,751 | 90,329 |
| bloom-filter | stable | 100,000 | insert_new_single | 1 / insertions | 1 | 417,572 | 332,150 | 417,572 | 332,150 |
| bloom-filter | stable | 100,000 | is_empty_cleared | 1 / calls | 1 | 93,176 | 8,254 | 93,176 | 8,254 |
| bloom-filter | stable | 100,000 | is_empty_populated | 1 / calls | 1 | 93,180 | 8,258 | 93,180 | 8,258 |
| bloom-filter | stable | 100,000 | new_empty | 1 / calls | 1 | 407,858 | 320,329 | 407,858 | 320,329 |
| bloom-filter | stable | 100,000 | populate | 100,000 / insertion | 196 | 570,728,779 | 553,984,234 | 5,707.29 | 5,539.84 |
| bloom-filter | stable | 100,000 | with_config | 1 / calls | 1 | 407,954 | 320,425 | 407,954 | 320,425 |
| cell | retained | 100 | edit_each_byte | 100 / byte | 1 | 181,120 | 95,638 | 1,811.20 | 956.38 |
| cell | retained | 100 | get | 100 / byte | 1 | 96,692 | 11,763 | 966.92 | 117.63 |
| cell | retained | 100 | populate | 1 / set | 1 | 187,948 | 102,395 | 187,948 | 102,395 |
| cell | retained | 100 | replace_grow | 1 / call | 1 | 198,591 | 112,737 | 198,591 | 112,737 |
| cell | retained | 100 | replace_same_size | 1 / call | 1 | 181,565 | 96,083 | 181,565 | 96,083 |
| cell | retained | 100 | set_empty | 1 / call | 1 | 179,900 | 94,418 | 179,900 | 94,418 |
| cell | retained | 100 | set_grow | 1 / call | 1 | 195,089 | 109,235 | 195,089 | 109,235 |
| cell | retained | 100 | set_same_size | 1 / call | 1 | 178,083 | 92,601 | 178,083 | 92,601 |
| cell | retained | 100 | set_shrink | 1 / call | 1 | 178,652 | 93,170 | 178,652 | 93,170 |
| cell | retained | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,304,021 | 2,218,539 | 23.04 | 22.19 |
| cell | retained | 100,000 | get | 100,000 / byte | 1 | 1,415,437 | 1,330,508 | 14.15 | 13.31 |
| cell | retained | 100,000 | populate | 1 / set | 1 | 1,224,329 | 1,138,776 | 1,224,329 | 1,138,776 |
| cell | retained | 100,000 | replace_grow | 1 / call | 1 | 2,600,719 | 2,514,983 | 2,600,719 | 2,514,983 |
| cell | retained | 100,000 | replace_same_size | 1 / call | 1 | 2,599,804 | 2,514,068 | 2,599,804 | 2,514,068 |
| cell | retained | 100,000 | set_empty | 1 / call | 1 | 339,900 | 254,418 | 339,900 | 254,418 |
| cell | retained | 100,000 | set_grow | 1 / call | 1 | 1,278,326 | 1,192,590 | 1,278,326 | 1,192,590 |
| cell | retained | 100,000 | set_same_size | 1 / call | 1 | 1,277,411 | 1,191,675 | 1,277,411 | 1,191,675 |
| cell | retained | 100,000 | set_shrink | 1 / call | 1 | 968,134 | 882,398 | 968,134 | 882,398 |
| cell | stable | 100 | edit_each_byte | 100 / byte | 1 | 342,106 | 256,402 | 3,421.06 | 2,564.02 |
| cell | stable | 100 | get | 100 / byte | 1 | 177,996 | 92,845 | 1,779.96 | 928.45 |
| cell | stable | 100 | populate | 1 / set | 1 | 349,714 | 263,825 | 349,714 | 263,825 |
| cell | stable | 100 | replace_grow | 1 / call | 1 | 360,294 | 274,104 | 360,294 | 274,104 |
| cell | stable | 100 | replace_same_size | 1 / call | 1 | 342,666 | 256,848 | 342,666 | 256,848 |
| cell | stable | 100 | set_empty | 1 / call | 1 | 341,629 | 256,147 | 341,629 | 256,147 |
| cell | stable | 100 | set_grow | 1 / call | 1 | 355,216 | 269,362 | 355,216 | 269,362 |
| cell | stable | 100 | set_same_size | 1 / call | 1 | 337,828 | 252,346 | 337,828 | 252,346 |
| cell | stable | 100 | set_shrink | 1 / call | 1 | 338,397 | 252,915 | 338,397 | 252,915 |
| cell | stable | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,824,846 | 2,739,014 | 28.25 | 27.39 |
| cell | stable | 100,000 | get | 100,000 / byte | 1 | 1,936,355 | 1,851,076 | 19.36 | 18.51 |
| cell | stable | 100,000 | populate | 1 / set | 1 | 1,382,029 | 1,296,140 | 1,382,029 | 1,296,140 |
| cell | stable | 100,000 | replace_grow | 1 / call | 1 | 2,961,277 | 2,875,340 | 2,961,277 | 2,875,340 |
| cell | stable | 100,000 | replace_same_size | 1 / call | 1 | 2,960,362 | 2,874,425 | 2,960,362 | 2,874,425 |
| cell | stable | 100,000 | set_empty | 1 / call | 1 | 499,331 | 413,849 | 499,331 | 413,849 |
| cell | stable | 100,000 | set_grow | 1 / call | 1 | 1,278,071 | 1,192,335 | 1,278,071 | 1,192,335 |
| cell | stable | 100,000 | set_same_size | 1 / call | 1 | 1,277,156 | 1,191,420 | 1,277,156 | 1,191,420 |
| cell | stable | 100,000 | set_shrink | 1 / call | 1 | 967,879 | 882,143 | 967,879 | 882,143 |
| deque | retained | 100 | back | 1 / entry | 1 | 94,557 | 9,635 | 94,557 | 9,635 |
| deque | retained | 100 | front | 1 / entry | 1 | 94,531 | 9,609 | 94,531 | 9,609 |
| deque | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 169,952 | 85,030 | 5,311 | 2,657.19 |
| deque | retained | 100 | get_hit_single | 1 / entry | 1 | 95,066 | 10,144 | 95,066 | 10,144 |
| deque | retained | 100 | get_miss_single | 1 / entry | 1 | 93,355 | 8,433 | 93,355 | 8,433 |
| deque | retained | 100 | is_empty | 1 / call | 1 | 93,132 | 8,210 | 93,132 | 8,210 |
| deque | retained | 100 | iter_all_false | 51 / entry | 1 | 121,061 | 36,139 | 2,373.75 | 708.61 |
| deque | retained | 100 | iter_all_true | 100 / entry | 1 | 145,990 | 61,068 | 1,459.90 | 610.68 |
| deque | retained | 100 | iter_any_hit | 51 / entry | 1 | 121,054 | 36,132 | 2,373.61 | 708.47 |
| deque | retained | 100 | iter_any_miss | 100 / entry | 1 | 145,983 | 61,061 | 1,459.83 | 610.61 |
| deque | retained | 100 | iter_find_middle | 51 / entry | 1 | 121,083 | 36,161 | 2,374.18 | 709.04 |
| deque | retained | 100 | iter_find_miss | 100 / entry | 1 | 146,012 | 61,090 | 1,460.12 | 610.90 |
| deque | retained | 100 | iter_from_end | 1 / call | 1 | 93,979 | 9,057 | 93,979 | 9,057 |
| deque | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 110,639 | 25,717 | 3,457.47 | 803.66 |
| deque | retained | 100 | iter_full | 100 / entry | 1 | 144,355 | 59,433 | 1,443.55 | 594.33 |
| deque | retained | 100 | iter_prefix32 | 32 / entry | 1 | 110,132 | 25,210 | 3,441.62 | 787.81 |
| deque | retained | 100 | iter_read_page32 | 32 / entry | 1 | 100,024 | 15,102 | 3,125.75 | 471.94 |
| deque | retained | 100 | iter_remaining | 1 / call | 1 | 94,872 | 9,950 | 94,872 | 9,950 |
| deque | retained | 100 | iter_size_hint | 1 / call | 1 | 94,587 | 9,665 | 94,587 | 9,665 |
| deque | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 143,977 | 59,055 | 1,439.77 | 590.55 |
| deque | retained | 100 | iter_try_next32 | 32 / entry | 1 | 110,040 | 25,118 | 3,438.75 | 784.94 |
| deque | retained | 100 | len | 1 / call | 1 | 93,139 | 8,217 | 93,139 | 8,217 |
| deque | retained | 100 | pop_back_batch32 | 32 / entry | 1 | 311,817 | 226,314 | 9,744.28 | 7,072.31 |
| deque | retained | 100 | pop_back_single | 1 / entry | 1 | 176,853 | 91,350 | 176,853 | 91,350 |
| deque | retained | 100 | pop_front_batch32 | 32 / entry | 1 | 320,677 | 235,174 | 10,021.16 | 7,349.19 |
| deque | retained | 100 | pop_front_single | 1 / entry | 1 | 177,163 | 91,660 | 177,163 | 91,660 |
| deque | retained | 100 | populate | 100 / entry | 1 | 641,483 | 556,235 | 6,414.83 | 5,562.35 |
| deque | retained | 100 | push_back_batch32 | 32 / entry | 1 | 315,353 | 229,850 | 9,854.78 | 7,182.81 |
| deque | retained | 100 | push_back_single | 1 / entry | 1 | 176,423 | 90,920 | 176,423 | 90,920 |
| deque | retained | 100 | push_front_batch32 | 32 / entry | 1 | 329,739 | 244,236 | 10,304.34 | 7,632.38 |
| deque | retained | 100 | push_front_single | 1 / entry | 1 | 176,884 | 91,381 | 176,884 | 91,381 |
| deque | retained | 100 | read_page_end | 1 / call | 1 | 94,359 | 9,437 | 94,359 | 9,437 |
| deque | retained | 100 | read_page_middle32 | 32 / entry | 1 | 100,217 | 15,295 | 3,131.78 | 477.97 |
| deque | retained | 100 | read_page_tail32 | 8 / entry | 1 | 96,754 | 11,832 | 12,094.25 | 1,479 |
| deque | retained | 100 | truncate_front_budget256 | 100 / entry | 1 | 217,503 | 132,000 | 2,175.03 | 1,320 |
| deque | retained | 100 | truncate_front_budget32 | 32 / entry | 1 | 186,450 | 100,947 | 5,826.56 | 3,154.59 |
| deque | retained | 100 | truncate_front_single | 1 / entry | 1 | 176,720 | 91,217 | 176,720 | 91,217 |
| deque | retained | 100,000 | back | 1 / entry | 1 | 174,566 | 89,644 | 174,566 | 89,644 |
| deque | retained | 100,000 | front | 1 / entry | 1 | 94,540 | 9,618 | 94,540 | 9,618 |
| deque | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,395,568 | 1,310,646 | 43,611.50 | 40,957.69 |
| deque | retained | 100,000 | get_hit_single | 1 / entry | 1 | 255,790 | 170,868 | 255,790 | 170,868 |
| deque | retained | 100,000 | get_miss_single | 1 / entry | 1 | 93,355 | 8,433 | 93,355 | 8,433 |
| deque | retained | 100,000 | is_empty | 1 / call | 1 | 93,141 | 8,219 | 93,141 | 8,219 |
| deque | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,308,559 | 26,223,637 | 526.16 | 524.46 |
| deque | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,600,986 | 52,516,064 | 526.01 | 525.16 |
| deque | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,308,552 | 26,223,630 | 526.16 | 524.46 |
| deque | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,600,979 | 52,516,057 | 526.01 | 525.16 |
| deque | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,308,590 | 26,223,668 | 526.16 | 524.46 |
| deque | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,601,017 | 52,516,095 | 526.01 | 525.16 |
| deque | retained | 100,000 | iter_from_end | 1 / call | 1 | 93,979 | 9,057 | 93,979 | 9,057 |
| deque | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 271,363 | 186,441 | 8,480.09 | 5,826.28 |
| deque | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,700,251 | 51,615,329 | 517.00 | 516.15 |
| deque | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 110,132 | 25,210 | 3,441.62 | 787.81 |
| deque | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 260,356 | 175,434 | 8,136.12 | 5,482.31 |
| deque | retained | 100,000 | iter_remaining | 1 / call | 1 | 255,596 | 170,674 | 255,596 | 170,674 |
| deque | retained | 100,000 | iter_size_hint | 1 / call | 1 | 255,311 | 170,389 | 255,311 | 170,389 |
| deque | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,600,973 | 50,516,051 | 506.01 | 505.16 |
| deque | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 270,764 | 185,842 | 8,461.38 | 5,807.56 |
| deque | retained | 100,000 | len | 1 / call | 1 | 93,148 | 8,226 | 93,148 | 8,226 |
| deque | retained | 100,000 | pop_back_batch32 | 32 / entry | 1 | 634,343 | 548,840 | 19,823.22 | 17,151.25 |
| deque | retained | 100,000 | pop_back_single | 1 / entry | 1 | 256,862 | 171,359 | 256,862 | 171,359 |
| deque | retained | 100,000 | pop_front_batch32 | 32 / entry | 1 | 404,786 | 319,283 | 12,649.56 | 9,977.59 |
| deque | retained | 100,000 | pop_front_single | 1 / entry | 1 | 177,163 | 91,660 | 177,163 | 91,660 |
| deque | retained | 100,000 | populate | 100,000 / entry | 196 | 540,609,082 | 523,874,163 | 5,406.09 | 5,238.74 |
| deque | retained | 100,000 | push_back_batch32 | 32 / entry | 1 | 636,159 | 550,656 | 19,879.97 | 17,208 |
| deque | retained | 100,000 | push_back_single | 1 / entry | 1 | 336,423 | 250,920 | 336,423 | 250,920 |
| deque | retained | 100,000 | push_front_batch32 | 32 / entry | 1 | 570,545 | 485,042 | 17,829.53 | 15,157.56 |
| deque | retained | 100,000 | push_front_single | 1 / entry | 1 | 176,884 | 91,381 | 176,884 | 91,381 |
| deque | retained | 100,000 | read_page_end | 1 / call | 1 | 94,359 | 9,437 | 94,359 | 9,437 |
| deque | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 260,549 | 175,627 | 8,142.16 | 5,488.34 |
| deque | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 176,868 | 91,946 | 22,108.50 | 11,493.25 |
| deque | retained | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 358,060 | 272,557 | 1,398.67 | 1,064.68 |
| deque | retained | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 269,853 | 184,350 | 8,432.91 | 5,760.94 |
| deque | retained | 100,000 | truncate_front_single | 1 / entry | 1 | 176,720 | 91,217 | 176,720 | 91,217 |
| deque | stable | 100 | back | 1 / entry | 1 | 95,744 | 10,486 | 95,744 | 10,486 |
| deque | stable | 100 | front | 1 / entry | 1 | 95,718 | 10,460 | 95,718 | 10,460 |
| deque | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 249,650 | 164,506 | 7,801.56 | 5,140.81 |
| deque | stable | 100 | get_hit_single | 1 / entry | 1 | 175,940 | 90,796 | 175,940 | 90,796 |
| deque | stable | 100 | get_miss_single | 1 / entry | 1 | 93,355 | 8,433 | 93,355 | 8,433 |
| deque | stable | 100 | is_empty | 1 / call | 1 | 93,132 | 8,210 | 93,132 | 8,210 |
| deque | stable | 100 | iter_all_false | 51 / entry | 1 | 207,047 | 121,903 | 4,059.75 | 2,390.25 |
| deque | stable | 100 | iter_all_true | 100 / entry | 1 | 236,984 | 151,840 | 2,369.84 | 1,518.40 |
| deque | stable | 100 | iter_any_hit | 51 / entry | 1 | 207,040 | 121,896 | 4,059.61 | 2,390.12 |
| deque | stable | 100 | iter_any_miss | 100 / entry | 1 | 236,977 | 151,833 | 2,369.77 | 1,518.33 |
| deque | stable | 100 | iter_find_middle | 51 / entry | 1 | 207,069 | 121,925 | 4,060.18 | 2,390.69 |
| deque | stable | 100 | iter_find_miss | 100 / entry | 1 | 237,006 | 151,862 | 2,370.06 | 1,518.62 |
| deque | stable | 100 | iter_from_end | 1 / call | 1 | 93,891 | 8,969 | 93,891 | 8,969 |
| deque | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 194,649 | 109,505 | 6,082.78 | 3,422.03 |
| deque | stable | 100 | iter_full | 100 / entry | 1 | 235,574 | 150,316 | 2,355.74 | 1,503.16 |
| deque | stable | 100 | iter_prefix32 | 32 / entry | 1 | 194,455 | 109,197 | 6,076.72 | 3,412.41 |
| deque | stable | 100 | iter_read_page32 | 32 / entry | 1 | 181,545 | 96,401 | 5,673.28 | 3,012.53 |
| deque | stable | 100 | iter_remaining | 1 / call | 1 | 94,696 | 9,774 | 94,696 | 9,774 |
| deque | stable | 100 | iter_size_hint | 1 / call | 1 | 94,411 | 9,489 | 94,411 | 9,489 |
| deque | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 234,971 | 149,827 | 2,349.71 | 1,498.27 |
| deque | stable | 100 | iter_try_next32 | 32 / entry | 1 | 194,050 | 108,906 | 6,064.06 | 3,403.31 |
| deque | stable | 100 | len | 1 / call | 1 | 93,139 | 8,217 | 93,139 | 8,217 |
| deque | stable | 100 | pop_back_batch32 | 32 / entry | 1 | 472,471 | 386,632 | 14,764.72 | 12,082.25 |
| deque | stable | 100 | pop_back_single | 1 / entry | 1 | 178,040 | 92,201 | 178,040 | 92,201 |
| deque | stable | 100 | pop_front_batch32 | 32 / entry | 1 | 478,223 | 392,498 | 14,944.47 | 12,265.56 |
| deque | stable | 100 | pop_front_single | 1 / entry | 1 | 338,032 | 252,307 | 338,032 | 252,307 |
| deque | stable | 100 | populate | 100 / entry | 1 | 776,526 | 691,056 | 7,765.26 | 6,910.56 |
| deque | stable | 100 | push_back_batch32 | 32 / entry | 1 | 468,451 | 382,948 | 14,639.09 | 11,967.12 |
| deque | stable | 100 | push_back_single | 1 / entry | 1 | 336,242 | 250,739 | 336,242 | 250,739 |
| deque | stable | 100 | push_front_batch32 | 32 / entry | 1 | 479,954 | 394,451 | 14,998.56 | 12,326.59 |
| deque | stable | 100 | push_front_single | 1 / entry | 1 | 336,610 | 251,107 | 336,610 | 251,107 |
| deque | stable | 100 | read_page_end | 1 / call | 1 | 94,271 | 9,349 | 94,271 | 9,349 |
| deque | stable | 100 | read_page_middle32 | 32 / entry | 1 | 181,738 | 96,594 | 5,679.31 | 3,018.56 |
| deque | stable | 100 | read_page_tail32 | 8 / entry | 1 | 98,047 | 12,795 | 12,255.88 | 1,599.38 |
| deque | stable | 100 | truncate_front_budget256 | 100 / entry | 1 | 373,203 | 287,700 | 3,732.03 | 2,877 |
| deque | stable | 100 | truncate_front_budget32 | 32 / entry | 1 | 345,333 | 259,830 | 10,791.66 | 8,119.69 |
| deque | stable | 100 | truncate_front_single | 1 / entry | 1 | 336,539 | 251,036 | 336,539 | 251,036 |
| deque | stable | 100,000 | back | 1 / entry | 1 | 95,528 | 10,375 | 95,528 | 10,375 |
| deque | stable | 100,000 | front | 1 / entry | 1 | 95,502 | 10,349 | 95,502 | 10,349 |
| deque | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 909,106 | 823,953 | 28,409.56 | 25,748.53 |
| deque | stable | 100,000 | get_hit_single | 1 / entry | 1 | 176,713 | 91,455 | 176,713 | 91,455 |
| deque | stable | 100,000 | get_miss_single | 1 / entry | 1 | 93,355 | 8,433 | 93,355 | 8,433 |
| deque | stable | 100,000 | is_empty | 1 / call | 1 | 93,141 | 8,219 | 93,141 | 8,219 |
| deque | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,452,202 | 31,366,944 | 629.03 | 627.33 |
| deque | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,727,069 | 62,641,811 | 627.27 | 626.42 |
| deque | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,452,195 | 31,366,937 | 629.03 | 627.33 |
| deque | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,727,062 | 62,641,804 | 627.27 | 626.42 |
| deque | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,452,008 | 31,366,855 | 629.03 | 627.32 |
| deque | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,726,875 | 62,641,722 | 627.27 | 626.42 |
| deque | stable | 100,000 | iter_from_end | 1 / call | 1 | 93,891 | 8,969 | 93,891 | 8,969 |
| deque | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 195,422 | 110,164 | 6,106.94 | 3,442.62 |
| deque | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,826,109 | 61,740,965 | 618.26 | 617.41 |
| deque | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 194,230 | 109,086 | 6,069.69 | 3,408.94 |
| deque | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 181,632 | 96,488 | 5,676 | 3,015.25 |
| deque | stable | 100,000 | iter_remaining | 1 / call | 1 | 175,244 | 90,322 | 175,244 | 90,322 |
| deque | stable | 100,000 | iter_size_hint | 1 / call | 1 | 174,959 | 90,037 | 174,959 | 90,037 |
| deque | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,727,056 | 60,641,798 | 607.27 | 606.42 |
| deque | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 194,823 | 109,565 | 6,088.22 | 3,423.91 |
| deque | stable | 100,000 | len | 1 / call | 1 | 93,148 | 8,226 | 93,148 | 8,226 |
| deque | stable | 100,000 | pop_back_batch32 | 32 / entry | 1 | 714,516 | 628,791 | 22,328.62 | 19,649.72 |
| deque | stable | 100,000 | pop_back_single | 1 / entry | 1 | 177,824 | 92,090 | 177,824 | 92,090 |
| deque | stable | 100,000 | pop_front_batch32 | 32 / entry | 1 | 561,969 | 476,130 | 17,561.53 | 14,879.06 |
| deque | stable | 100,000 | pop_front_single | 1 / entry | 1 | 338,257 | 252,418 | 338,257 | 252,418 |
| deque | stable | 100,000 | populate | 100,000 / entry | 196 | 549,481,156 | 532,746,015 | 5,494.81 | 5,327.46 |
| deque | stable | 100,000 | push_back_batch32 | 32 / entry | 1 | 629,081 | 543,578 | 19,658.78 | 16,986.81 |
| deque | stable | 100,000 | push_back_single | 1 / entry | 1 | 336,242 | 250,739 | 336,242 | 250,739 |
| deque | stable | 100,000 | push_front_batch32 | 32 / entry | 1 | 640,584 | 555,081 | 20,018.25 | 17,346.28 |
| deque | stable | 100,000 | push_front_single | 1 / entry | 1 | 336,610 | 251,107 | 336,610 | 251,107 |
| deque | stable | 100,000 | read_page_end | 1 / call | 1 | 94,271 | 9,349 | 94,271 | 9,349 |
| deque | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 181,825 | 96,681 | 5,682.03 | 3,021.28 |
| deque | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 98,053 | 12,909 | 12,256.62 | 1,613.62 |
| deque | stable | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 507,955 | 422,452 | 1,984.20 | 1,650.20 |
| deque | stable | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 428,148 | 342,645 | 13,379.62 | 10,707.66 |
| deque | stable | 100,000 | truncate_front_single | 1 / entry | 1 | 336,539 | 251,036 | 336,539 | 251,036 |
| hash-map | retained | 100 | all_false | 1 / calls | 1 | 106,601 | 21,679 | 106,601 | 21,679 |
| hash-map | retained | 100 | all_true | 1 / calls | 1 | 379,213 | 294,291 | 379,213 | 294,291 |
| hash-map | retained | 100 | any_false | 1 / calls | 1 | 379,265 | 294,343 | 379,265 | 294,343 |
| hash-map | retained | 100 | any_true | 1 / calls | 1 | 118,597 | 33,675 | 118,597 | 33,675 |
| hash-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 2,807,548 | 2,722,126 | 28,075.48 | 27,221.26 |
| hash-map | retained | 100 | clear_step32 | 32 / entries | 1 | 1,048,248 | 962,826 | 32,757.75 | 30,088.31 |
| hash-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 96,756 | 11,834 | 96,756 | 11,834 |
| hash-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 95,908 | 10,986 | 95,908 | 10,986 |
| hash-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 341,065 | 256,143 | 3,410.65 | 2,561.43 |
| hash-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 380,163 | 295,241 | 3,801.63 | 2,952.41 |
| hash-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 186,421 | 100,999 | 186,421 | 100,999 |
| hash-map | retained | 100 | edit_miss_single | 1 / calls | 1 | 99,442 | 14,020 | 99,442 | 14,020 |
| hash-map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 619,512 | 534,090 | 19,359.75 | 16,690.31 |
| hash-map | retained | 100 | find_hit | 1 / calls | 1 | 119,914 | 34,992 | 119,914 | 34,992 |
| hash-map | retained | 100 | find_miss | 1 / calls | 1 | 378,479 | 293,557 | 378,479 | 293,557 |
| hash-map | retained | 100 | fold_full | 100 / entries | 1 | 388,021 | 303,099 | 3,880.21 | 3,030.99 |
| hash-map | retained | 100 | for_each_full | 100 / entries | 1 | 380,775 | 295,853 | 3,807.75 | 2,958.53 |
| hash-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 192,108 | 107,186 | 6,003.38 | 3,349.56 |
| hash-map | retained | 100 | get_hit_single | 1 / calls | 1 | 96,887 | 11,965 | 96,887 | 11,965 |
| hash-map | retained | 100 | get_key_value_hit | 1 / calls | 1 | 97,822 | 12,900 | 97,822 | 12,900 |
| hash-map | retained | 100 | get_key_value_miss | 1 / calls | 1 | 96,533 | 11,611 | 96,533 | 11,611 |
| hash-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 167,596 | 82,674 | 5,237.38 | 2,583.56 |
| hash-map | retained | 100 | get_miss_single | 1 / calls | 1 | 95,953 | 11,031 | 95,953 | 11,031 |
| hash-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 185,170 | 99,748 | 185,170 | 99,748 |
| hash-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 725,522 | 640,100 | 22,672.56 | 20,003.12 |
| hash-map | retained | 100 | insert_new_single | 1 / calls | 1 | 195,934 | 110,512 | 195,934 | 110,512 |
| hash-map | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 196,291 | 110,869 | 196,291 | 110,869 |
| hash-map | retained | 100 | is_empty | 1 / calls | 1 | 93,162 | 8,240 | 93,162 | 8,240 |
| hash-map | retained | 100 | iter_full | 100 / entries | 1 | 380,548 | 295,626 | 3,805.48 | 2,956.26 |
| hash-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 217,262 | 132,210 | 6,789.44 | 4,131.56 |
| hash-map | retained | 100 | keys_full | 100 / entries | 1 | 341,368 | 256,446 | 3,413.68 | 2,564.46 |
| hash-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 340,887 | 255,965 | 3,408.87 | 2,559.65 |
| hash-map | retained | 100 | len | 1 / calls | 1 | 93,169 | 8,247 | 93,169 | 8,247 |
| hash-map | retained | 100 | new_empty | 1 / calls | 1 | 247,423 | 160,116 | 247,423 | 160,116 |
| hash-map | retained | 100 | populate | 100 / entry | 1 | 2,054,319 | 1,968,001 | 20,543.19 | 19,680.01 |
| hash-map | retained | 100 | put_existing_single | 1 / calls | 1 | 184,456 | 99,034 | 184,456 | 99,034 |
| hash-map | retained | 100 | put_new_single | 1 / calls | 1 | 195,220 | 109,798 | 195,220 | 109,798 |
| hash-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 188,073 | 102,651 | 188,073 | 102,651 |
| hash-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 99,305 | 13,883 | 99,305 | 13,883 |
| hash-map | retained | 100 | replace_hit_single | 1 / calls | 1 | 186,431 | 101,009 | 186,431 | 101,009 |
| hash-map | retained | 100 | replace_miss_single | 1 / calls | 1 | 99,476 | 14,054 | 99,476 | 14,054 |
| hash-map | retained | 100 | storage | 1 / calls | 1 | 92,227 | 7,305 | 92,227 | 7,305 |
| hash-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 185,537 | 100,115 | 185,537 | 100,115 |
| hash-map | retained | 100 | swap_new_single | 1 / calls | 1 | 195,925 | 110,503 | 195,925 | 110,503 |
| hash-map | retained | 100 | take_hit_single | 1 / calls | 1 | 188,410 | 102,988 | 188,410 | 102,988 |
| hash-map | retained | 100 | take_miss_single | 1 / calls | 1 | 99,261 | 13,839 | 99,261 | 13,839 |
| hash-map | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 617,053 | 531,631 | 19,282.91 | 16,613.47 |
| hash-map | retained | 100 | try_next_full | 100 / entries | 1 | 380,351 | 295,429 | 3,803.51 | 2,954.29 |
| hash-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 340,557 | 255,635 | 3,405.57 | 2,556.35 |
| hash-map | retained | 100 | upsert_existing_single | 1 / calls | 1 | 186,057 | 100,635 | 186,057 | 100,635 |
| hash-map | retained | 100 | upsert_new_single | 1 / calls | 1 | 196,430 | 111,008 | 196,430 | 111,008 |
| hash-map | retained | 100 | values_full | 100 / entries | 1 | 380,166 | 295,244 | 3,801.66 | 2,952.44 |
| hash-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 379,548 | 294,626 | 3,795.48 | 2,946.26 |
| hash-map | retained | 100,000 | all_false | 1 / calls | 1 | 435,435 | 350,513 | 435,435 | 350,513 |
| hash-map | retained | 100,000 | all_true | 1 / calls | 1 | 392,539,576 | 392,454,654 | 392,539,576 | 392,454,654 |
| hash-map | retained | 100,000 | any_false | 1 / calls | 1 | 392,639,528 | 392,554,606 | 392,639,528 | 392,554,606 |
| hash-map | retained | 100,000 | any_true | 1 / calls | 1 | 125,157,902 | 125,072,980 | 125,157,902 | 125,072,980 |
| hash-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 10,952,086,654 | 10,943,715,298 | 109,520.87 | 109,437.15 |
| hash-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 6,724,056 | 6,638,634 | 210,126.75 | 207,457.31 |
| hash-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 418,052 | 333,130 | 418,052 | 333,130 |
| hash-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 337,330 | 252,408 | 337,330 | 252,408 |
| hash-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 355,938,472 | 355,853,550 | 3,559.38 | 3,558.54 |
| hash-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 395,038,470 | 394,953,548 | 3,950.38 | 3,949.54 |
| hash-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 591,592 | 506,170 | 591,592 | 506,170 |
| hash-map | retained | 100,000 | edit_miss_single | 1 / calls | 1 | 344,837 | 259,415 | 344,837 | 259,415 |
| hash-map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 8,484,117 | 8,398,311 | 265,128.66 | 262,447.22 |
| hash-map | retained | 100,000 | find_hit | 1 / calls | 1 | 125,133,953 | 125,049,031 | 125,133,953 | 125,049,031 |
| hash-map | retained | 100,000 | find_miss | 1 / calls | 1 | 392,538,833 | 392,453,911 | 392,538,833 | 392,453,911 |
| hash-map | retained | 100,000 | fold_full | 100,000 / entries | 1 | 402,138,775 | 402,053,853 | 4,021.39 | 4,020.54 |
| hash-map | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 394,838,829 | 394,753,907 | 3,948.39 | 3,947.54 |
| hash-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 6,636,383 | 6,551,461 | 207,386.97 | 204,733.16 |
| hash-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 418,174 | 333,252 | 418,174 | 333,252 |
| hash-map | retained | 100,000 | get_key_value_hit | 1 / calls | 1 | 419,109 | 334,187 | 419,109 | 334,187 |
| hash-map | retained | 100,000 | get_key_value_miss | 1 / calls | 1 | 337,946 | 253,024 | 337,946 | 253,024 |
| hash-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 4,125,408 | 4,040,486 | 128,919 | 126,265.19 |
| hash-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 337,366 | 252,444 | 337,366 | 252,444 |
| hash-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 590,341 | 504,919 | 590,341 | 504,919 |
| hash-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,549,583 | 7,463,777 | 235,924.47 | 233,243.03 |
| hash-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 681,091 | 595,669 | 681,091 | 595,669 |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 828,850 | 742,925 | 828,850 | 742,925 |
| hash-map | retained | 100,000 | is_empty | 1 / calls | 1 | 93,171 | 8,249 | 93,171 | 8,249 |
| hash-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 395,438,002 | 395,353,080 | 3,954.38 | 3,953.53 |
| hash-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,727,114 | 2,642,062 | 85,222.31 | 82,564.44 |
| hash-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 355,938,322 | 355,853,400 | 3,559.38 | 3,558.53 |
| hash-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 355,438,794 | 355,353,872 | 3,554.39 | 3,553.54 |
| hash-map | retained | 100,000 | len | 1 / calls | 1 | 93,178 | 8,256 | 93,178 | 8,256 |
| hash-map | retained | 100,000 | new_empty | 1 / calls | 1 | 567,339 | 480,001 | 567,339 | 480,001 |
| hash-map | retained | 100,000 | populate | 100,000 / entry | 196 | 6,285,705,765 | 6,268,872,019 | 62,857.06 | 62,688.72 |
| hash-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 589,627 | 504,205 | 589,627 | 504,205 |
| hash-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 680,377 | 594,955 | 680,377 | 594,955 |
| hash-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 673,909 | 588,487 | 673,909 | 588,487 |
| hash-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 344,700 | 259,278 | 344,700 | 259,278 |
| hash-map | retained | 100,000 | replace_hit_single | 1 / calls | 1 | 591,602 | 506,180 | 591,602 | 506,180 |
| hash-map | retained | 100,000 | replace_miss_single | 1 / calls | 1 | 344,871 | 259,449 | 344,871 | 259,449 |
| hash-map | retained | 100,000 | storage | 1 / calls | 1 | 92,227 | 7,305 | 92,227 | 7,305 |
| hash-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 590,708 | 505,286 | 590,708 | 505,286 |
| hash-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 681,082 | 595,660 | 681,082 | 595,660 |
| hash-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 674,246 | 588,824 | 674,246 | 588,824 |
| hash-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 344,656 | 259,234 | 344,656 | 259,234 |
| hash-map | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 8,482,211 | 8,396,405 | 265,069.09 | 262,387.66 |
| hash-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 395,238,005 | 395,153,083 | 3,952.38 | 3,951.53 |
| hash-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 355,438,464 | 355,353,542 | 3,554.38 | 3,553.54 |
| hash-map | retained | 100,000 | upsert_existing_single | 1 / calls | 1 | 591,228 | 505,806 | 591,228 | 505,806 |
| hash-map | retained | 100,000 | upsert_new_single | 1 / calls | 1 | 681,589 | 596,167 | 681,589 | 596,167 |
| hash-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 395,038,020 | 394,953,098 | 3,950.38 | 3,949.53 |
| hash-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 394,438,455 | 394,353,533 | 3,944.38 | 3,943.54 |
| hash-map | stable | 100 | all_false | 1 / calls | 1 | 189,660 | 104,402 | 189,660 | 104,402 |
| hash-map | stable | 100 | all_true | 1 / calls | 1 | 524,585 | 439,327 | 524,585 | 439,327 |
| hash-map | stable | 100 | any_false | 1 / calls | 1 | 524,637 | 439,379 | 524,637 | 439,379 |
| hash-map | stable | 100 | any_true | 1 / calls | 1 | 204,518 | 119,260 | 204,518 | 119,260 |
| hash-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 3,261,681 | 3,175,923 | 32,616.81 | 31,759.23 |
| hash-map | stable | 100 | clear_step32 | 32 / entries | 1 | 1,308,891 | 1,223,133 | 40,902.84 | 38,222.91 |
| hash-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 99,357 | 14,099 | 99,357 | 14,099 |
| hash-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 98,373 | 13,115 | 98,373 | 13,115 |
| hash-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 476,296 | 391,038 | 4,762.96 | 3,910.38 |
| hash-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 525,794 | 440,536 | 5,257.94 | 4,405.36 |
| hash-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 348,994 | 263,236 | 348,994 | 263,236 |
| hash-map | stable | 100 | edit_miss_single | 1 / calls | 1 | 101,868 | 16,110 | 101,868 | 16,110 |
| hash-map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 814,217 | 728,573 | 25,444.28 | 22,767.91 |
| hash-map | stable | 100 | find_hit | 1 / calls | 1 | 205,724 | 120,466 | 205,724 | 120,466 |
| hash-map | stable | 100 | find_miss | 1 / calls | 1 | 523,851 | 438,593 | 523,851 | 438,593 |
| hash-map | stable | 100 | fold_full | 100 / entries | 1 | 533,393 | 448,135 | 5,333.93 | 4,481.35 |
| hash-map | stable | 100 | for_each_full | 100 / entries | 1 | 526,147 | 440,889 | 5,261.47 | 4,408.89 |
| hash-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 324,018 | 238,760 | 10,125.56 | 7,461.25 |
| hash-map | stable | 100 | get_hit_single | 1 / calls | 1 | 99,496 | 14,238 | 99,496 | 14,238 |
| hash-map | stable | 100 | get_key_value_hit | 1 / calls | 1 | 100,422 | 15,164 | 100,422 | 15,164 |
| hash-map | stable | 100 | get_key_value_miss | 1 / calls | 1 | 98,998 | 13,740 | 98,998 | 13,740 |
| hash-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 279,832 | 194,574 | 8,744.75 | 6,080.44 |
| hash-map | stable | 100 | get_miss_single | 1 / calls | 1 | 98,418 | 13,160 | 98,418 | 13,160 |
| hash-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 347,639 | 261,881 | 347,639 | 261,881 |
| hash-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 902,566 | 816,808 | 28,205.19 | 25,525.25 |
| hash-map | stable | 100 | insert_new_single | 1 / calls | 1 | 357,244 | 271,486 | 357,244 | 271,486 |
| hash-map | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 357,586 | 271,828 | 357,586 | 271,828 |
| hash-map | stable | 100 | is_empty | 1 / calls | 1 | 93,162 | 8,240 | 93,162 | 8,240 |
| hash-map | stable | 100 | iter_full | 100 / entries | 1 | 525,920 | 440,662 | 5,259.20 | 4,406.62 |
| hash-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 319,116 | 233,842 | 9,972.38 | 7,307.56 |
| hash-map | stable | 100 | keys_full | 100 / entries | 1 | 476,340 | 391,082 | 4,763.40 | 3,910.82 |
| hash-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 476,118 | 390,860 | 4,761.18 | 3,908.60 |
| hash-map | stable | 100 | len | 1 / calls | 1 | 93,169 | 8,247 | 93,169 | 8,247 |
| hash-map | stable | 100 | new_empty | 1 / calls | 1 | 399,484 | 311,946 | 399,484 | 311,946 |
| hash-map | stable | 100 | populate | 100 / entry | 1 | 2,123,207 | 2,036,769 | 21,232.07 | 20,367.69 |
| hash-map | stable | 100 | put_existing_single | 1 / calls | 1 | 346,916 | 261,158 | 346,916 | 261,158 |
| hash-map | stable | 100 | put_new_single | 1 / calls | 1 | 356,521 | 270,763 | 356,521 | 270,763 |
| hash-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 350,056 | 264,298 | 350,056 | 264,298 |
| hash-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 101,731 | 15,973 | 101,731 | 15,973 |
| hash-map | stable | 100 | replace_hit_single | 1 / calls | 1 | 349,004 | 263,246 | 349,004 | 263,246 |
| hash-map | stable | 100 | replace_miss_single | 1 / calls | 1 | 101,902 | 16,144 | 101,902 | 16,144 |
| hash-map | stable | 100 | storage | 1 / calls | 1 | 92,227 | 7,305 | 92,227 | 7,305 |
| hash-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 348,110 | 262,352 | 348,110 | 262,352 |
| hash-map | stable | 100 | swap_new_single | 1 / calls | 1 | 357,235 | 271,477 | 357,235 | 271,477 |
| hash-map | stable | 100 | take_hit_single | 1 / calls | 1 | 350,497 | 264,739 | 350,497 | 264,739 |
| hash-map | stable | 100 | take_miss_single | 1 / calls | 1 | 101,687 | 15,929 | 101,687 | 15,929 |
| hash-map | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 816,423 | 730,779 | 25,513.22 | 22,836.84 |
| hash-map | stable | 100 | try_next_full | 100 / entries | 1 | 525,723 | 440,465 | 5,257.23 | 4,404.65 |
| hash-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 475,788 | 390,530 | 4,757.88 | 3,905.30 |
| hash-map | stable | 100 | upsert_existing_single | 1 / calls | 1 | 348,630 | 262,872 | 348,630 | 262,872 |
| hash-map | stable | 100 | upsert_new_single | 1 / calls | 1 | 357,740 | 271,982 | 357,740 | 271,982 |
| hash-map | stable | 100 | values_full | 100 / entries | 1 | 525,538 | 440,280 | 5,255.38 | 4,402.80 |
| hash-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 525,179 | 439,921 | 5,251.79 | 4,399.21 |
| hash-map | stable | 100,000 | all_false | 1 / calls | 1 | 199,425 | 114,281 | 199,425 | 114,281 |
| hash-map | stable | 100,000 | all_true | 1 / calls | 1 | 485,425,474 | 485,340,330 | 485,425,474 | 485,340,330 |
| hash-map | stable | 100,000 | any_false | 1 / calls | 1 | 485,525,426 | 485,440,282 | 485,525,426 | 485,440,282 |
| hash-map | stable | 100,000 | any_true | 1 / calls | 1 | 148,519,019 | 148,433,875 | 148,519,019 | 148,433,875 |
| hash-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,505,889,221 | 11,497,496,109 | 115,058.89 | 114,974.96 |
| hash-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 7,230,092 | 7,144,448 | 225,940.38 | 223,264 |
| hash-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 101,874 | 16,730 | 101,874 | 16,730 |
| hash-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 101,016 | 15,872 | 101,016 | 15,872 |
| hash-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 438,424,162 | 438,338,904 | 4,384.24 | 4,383.39 |
| hash-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 487,924,160 | 487,838,902 | 4,879.24 | 4,878.39 |
| hash-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 355,387 | 269,743 | 355,387 | 269,743 |
| hash-map | stable | 100,000 | edit_miss_single | 1 / calls | 1 | 108,489 | 22,845 | 108,489 | 22,845 |
| hash-map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 6,071,908 | 5,985,911 | 189,747.12 | 187,059.72 |
| hash-map | stable | 100,000 | find_hit | 1 / calls | 1 | 148,495,177 | 148,410,033 | 148,495,177 | 148,410,033 |
| hash-map | stable | 100,000 | find_miss | 1 / calls | 1 | 485,424,965 | 485,339,707 | 485,424,965 | 485,339,707 |
| hash-map | stable | 100,000 | fold_full | 100,000 / entries | 1 | 495,024,907 | 494,939,649 | 4,950.25 | 4,949.40 |
| hash-map | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 487,724,961 | 487,639,703 | 4,877.25 | 4,876.40 |
| hash-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 894,032 | 808,774 | 27,938.50 | 25,274.19 |
| hash-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 102,013 | 16,869 | 102,013 | 16,869 |
| hash-map | stable | 100,000 | get_key_value_hit | 1 / calls | 1 | 103,059 | 17,915 | 103,059 | 17,915 |
| hash-map | stable | 100,000 | get_key_value_miss | 1 / calls | 1 | 101,752 | 16,608 | 101,752 | 16,608 |
| hash-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 679,479 | 594,221 | 21,233.72 | 18,569.41 |
| hash-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 101,061 | 15,917 | 101,061 | 15,917 |
| hash-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 354,032 | 268,388 | 354,032 | 268,388 |
| hash-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,714,747 | 6,628,605 | 209,835.84 | 207,143.91 |
| hash-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 763,671 | 678,027 | 763,671 | 678,027 |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,065,060 | 978,934 | 1,065,060 | 978,934 |
| hash-map | stable | 100,000 | is_empty | 1 / calls | 1 | 93,162 | 8,240 | 93,162 | 8,240 |
| hash-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 488,324,134 | 488,238,876 | 4,883.24 | 4,882.39 |
| hash-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,597,574 | 2,512,300 | 81,174.19 | 78,509.38 |
| hash-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 438,424,454 | 438,339,196 | 4,384.24 | 4,383.39 |
| hash-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 437,924,484 | 437,839,226 | 4,379.24 | 4,378.39 |
| hash-map | stable | 100,000 | len | 1 / calls | 1 | 93,169 | 8,247 | 93,169 | 8,247 |
| hash-map | stable | 100,000 | new_empty | 1 / calls | 1 | 399,475 | 311,946 | 399,475 | 311,946 |
| hash-map | stable | 100,000 | populate | 100,000 / entry | 196 | 6,393,546,195 | 6,376,647,123 | 63,935.46 | 63,766.47 |
| hash-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 353,543 | 267,785 | 353,543 | 267,785 |
| hash-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 763,182 | 677,424 | 763,182 | 677,424 |
| hash-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 676,794 | 591,150 | 676,794 | 591,150 |
| hash-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 108,352 | 22,708 | 108,352 | 22,708 |
| hash-map | stable | 100,000 | replace_hit_single | 1 / calls | 1 | 355,397 | 269,753 | 355,397 | 269,753 |
| hash-map | stable | 100,000 | replace_miss_single | 1 / calls | 1 | 108,523 | 22,879 | 108,523 | 22,879 |
| hash-map | stable | 100,000 | storage | 1 / calls | 1 | 92,227 | 7,305 | 92,227 | 7,305 |
| hash-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 354,503 | 268,859 | 354,503 | 268,859 |
| hash-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 763,662 | 678,018 | 763,662 | 678,018 |
| hash-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 677,235 | 591,591 | 677,235 | 591,591 |
| hash-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 108,308 | 22,664 | 108,308 | 22,664 |
| hash-map | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 6,075,234 | 5,989,206 | 189,851.06 | 187,162.69 |
| hash-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 488,124,137 | 488,038,879 | 4,881.24 | 4,880.39 |
| hash-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 437,924,154 | 437,838,896 | 4,379.24 | 4,378.39 |
| hash-map | stable | 100,000 | upsert_existing_single | 1 / calls | 1 | 355,023 | 269,379 | 355,023 | 269,379 |
| hash-map | stable | 100,000 | upsert_new_single | 1 / calls | 1 | 764,169 | 678,525 | 764,169 | 678,525 |
| hash-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 487,924,152 | 487,838,894 | 4,879.24 | 4,878.39 |
| hash-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 487,324,145 | 487,238,887 | 4,873.24 | 4,872.39 |
| map | retained | 100 | all_false_first | 1 / entries | 1 | 111,685 | 26,763 | 111,685 | 26,763 |
| map | retained | 100 | all_true_full | 100 / entries | 1 | 187,110 | 102,188 | 1,871.10 | 1,021.88 |
| map | retained | 100 | any_first | 1 / entries | 1 | 111,714 | 26,792 | 111,714 | 26,792 |
| map | retained | 100 | any_miss_full | 100 / entries | 1 | 188,031 | 103,109 | 1,880.31 | 1,031.09 |
| map | retained | 100 | clear_all_bounded1024 | 100 / entries | 1 | 2,325,187 | 2,239,765 | 23,251.87 | 22,397.65 |
| map | retained | 100 | clear_budget32 | 32 / entries | 1 | 652,454 | 567,032 | 20,389.19 | 17,719.75 |
| map | retained | 100 | collect_seek75_page32 | 25 / entries | 1 | 136,689 | 51,767 | 5,467.56 | 2,070.68 |
| map | retained | 100 | contains_key_hit | 1 / entries | 1 | 97,401 | 12,479 | 97,401 | 12,479 |
| map | retained | 100 | contains_key_miss | 1 / entries | 1 | 100,452 | 15,530 | 100,452 | 15,530 |
| map | retained | 100 | copied | 100 / entries | 1 | 4,869,826 | 4,782,101 | 48,698.26 | 47,821.01 |
| map | retained | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 4,859,480 | 4,773,674 | 48,594.80 | 47,736.74 |
| map | retained | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 121,788 | 36,866 | 4,871.52 | 1,474.64 |
| map | retained | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 131,237 | 46,315 | 5,249.48 | 1,852.60 |
| map | retained | 100 | edit_hit_single | 1 / entries | 1 | 209,453 | 124,031 | 209,453 | 124,031 |
| map | retained | 100 | edit_miss_single | 1 / entries | 1 | 112,713 | 27,291 | 112,713 | 27,291 |
| map | retained | 100 | extend_existing32 | 32 / entries | 1 | 1,352,241 | 1,266,819 | 42,257.53 | 39,588.09 |
| map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,379,451 | 1,294,029 | 43,107.84 | 40,438.41 |
| map | retained | 100 | extend_new32 | 32 / entries | 1 | 1,693,143 | 1,607,721 | 52,910.72 | 50,241.28 |
| map | retained | 100 | filter_map_half | 100 / entries | 1 | 2,564,661 | 2,476,936 | 25,646.61 | 24,769.36 |
| map | retained | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,524,535 | 2,438,729 | 25,245.35 | 24,387.29 |
| map | retained | 100 | find_first | 1 / entries | 1 | 111,704 | 26,782 | 111,704 | 26,782 |
| map | retained | 100 | find_last | 100 / entries | 1 | 187,767 | 102,845 | 1,877.67 | 1,028.45 |
| map | retained | 100 | find_middle | 51 / entries | 1 | 146,773 | 61,851 | 2,877.90 | 1,212.76 |
| map | retained | 100 | find_miss_full | 100 / entries | 1 | 187,914 | 102,992 | 1,879.14 | 1,029.92 |
| map | retained | 100 | first | 1 / calls | 1 | 112,204 | 27,282 | 112,204 | 27,282 |
| map | retained | 100 | fold | 100 / entries | 1 | 195,938 | 111,016 | 1,959.38 | 1,110.16 |
| map | retained | 100 | for_each | 100 / entries | 1 | 188,098 | 103,176 | 1,880.98 | 1,031.76 |
| map | retained | 100 | from_iter | 100 / entries | 1 | 4,750,197 | 4,662,492 | 47,501.97 | 46,624.92 |
| map | retained | 100 | get_hit_batch32 | 32 / entries | 1 | 321,561 | 236,639 | 10,048.78 | 7,394.97 |
| map | retained | 100 | get_hit_single | 1 / entries | 1 | 97,872 | 12,950 | 97,872 | 12,950 |
| map | retained | 100 | get_key_value_hit | 1 / entries | 1 | 97,719 | 12,797 | 97,719 | 12,797 |
| map | retained | 100 | get_key_value_miss | 1 / entries | 1 | 100,394 | 15,472 | 100,394 | 15,472 |
| map | retained | 100 | get_miss_single | 1 / entries | 1 | 100,530 | 15,608 | 100,530 | 15,608 |
| map | retained | 100 | insert_existing_single | 1 / entries | 1 | 205,076 | 119,654 | 205,076 | 119,654 |
| map | retained | 100 | insert_new_single | 1 / entries | 1 | 211,157 | 125,735 | 211,157 | 125,735 |
| map | retained | 100 | is_empty | 1 / calls | 1 | 93,228 | 8,306 | 93,228 | 8,306 |
| map | retained | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 131,404 | 46,482 | 5,256.16 | 1,859.28 |
| map | retained | 100 | iter_full | 100 / entries | 1 | 189,856 | 104,934 | 1,898.56 | 1,049.34 |
| map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 131,703 | 46,781 | 4,115.72 | 1,461.91 |
| map | retained | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 137,502 | 52,580 | 4,296.94 | 1,643.12 |
| map | retained | 100 | iter_rev_full | 100 / entries | 1 | 198,443 | 113,521 | 1,984.43 | 1,135.21 |
| map | retained | 100 | iter_rev_prefix32 | 32 / entries | 1 | 141,475 | 56,553 | 4,421.09 | 1,767.28 |
| map | retained | 100 | keys_full | 100 / entries | 1 | 156,460 | 71,538 | 1,564.60 | 715.38 |
| map | retained | 100 | keys_prefix32 | 32 / entries | 1 | 120,070 | 35,148 | 3,752.19 | 1,098.38 |
| map | retained | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 128,199 | 43,277 | 5,127.96 | 1,731.08 |
| map | retained | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 122,869 | 37,947 | 4,914.76 | 1,517.88 |
| map | retained | 100 | keys_rev_full | 100 / entries | 1 | 163,882 | 78,960 | 1,638.82 | 789.60 |
| map | retained | 100 | keys_rev_prefix32 | 32 / entries | 1 | 127,852 | 42,930 | 3,995.38 | 1,341.56 |
| map | retained | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 122,817 | 37,895 | 4,912.68 | 1,515.80 |
| map | retained | 100 | last | 1 / calls | 1 | 114,806 | 29,884 | 114,806 | 29,884 |
| map | retained | 100 | len | 1 / calls | 1 | 93,226 | 8,304 | 93,226 | 8,304 |
| map | retained | 100 | new | 1 / calls | 1 | 244,279 | 156,972 | 244,279 | 156,972 |
| map | retained | 100 | pop_first | 1 / entries | 1 | 214,887 | 129,465 | 214,887 | 129,465 |
| map | retained | 100 | pop_last | 1 / entries | 1 | 207,722 | 122,300 | 207,722 | 122,300 |
| map | retained | 100 | populate | 100 / entry | 1 | 4,730,642 | 4,645,174 | 47,306.42 | 46,451.74 |
| map | retained | 100 | put_existing_single | 1 / entries | 1 | 204,386 | 118,964 | 204,386 | 118,964 |
| map | retained | 100 | put_new_single | 1 / entries | 1 | 210,467 | 125,045 | 210,467 | 125,045 |
| map | retained | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 142,559 | 57,637 | 5,702.36 | 2,305.48 |
| map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 136,728 | 51,806 | 5,469.12 | 2,072.24 |
| map | retained | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 128,470 | 43,548 | 5,138.80 | 1,741.92 |
| map | retained | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 122,690 | 37,768 | 4,907.60 | 1,510.72 |
| map | retained | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 141,425 | 56,503 | 5,657 | 2,260.12 |
| map | retained | 100 | read_page_seek75_page32 | 25 / entries | 1 | 135,623 | 50,701 | 5,424.92 | 2,028.04 |
| map | retained | 100 | remove_hit_single | 1 / entries | 1 | 288,058 | 202,636 | 288,058 | 202,636 |
| map | retained | 100 | remove_miss_single | 1 / entries | 1 | 112,710 | 27,288 | 112,710 | 27,288 |
| map | retained | 100 | replace_hit_single | 1 / entries | 1 | 209,406 | 123,984 | 209,406 | 123,984 |
| map | retained | 100 | replace_miss_single | 1 / entries | 1 | 112,658 | 27,236 | 112,658 | 27,236 |
| map | retained | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,143,051 | 4,057,629 | 41,430.51 | 40,576.29 |
| map | retained | 100 | retain_budget32 | 32 / entries | 1 | 961,199 | 875,777 | 30,037.47 | 27,368.03 |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 125,124 | 40,202 | 3,910.12 | 1,256.31 |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 137,251 | 52,329 | 4,289.09 | 1,635.28 |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 124,638 | 39,716 | 3,894.94 | 1,241.12 |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 124,628 | 39,706 | 3,894.62 | 1,240.81 |
| map | retained | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 136,380 | 51,458 | 4,261.88 | 1,608.06 |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 136,220 | 51,298 | 4,256.88 | 1,603.06 |
| map | retained | 100 | storage | 1 / calls | 1 | 92,294 | 7,372 | 92,294 | 7,372 |
| map | retained | 100 | swap_existing_single | 1 / entries | 1 | 205,506 | 120,084 | 205,506 | 120,084 |
| map | retained | 100 | swap_new_single | 1 / entries | 1 | 211,188 | 125,766 | 211,188 | 125,766 |
| map | retained | 100 | take_entry_hit_single | 1 / entries | 1 | 288,408 | 202,986 | 288,408 | 202,986 |
| map | retained | 100 | take_entry_miss_single | 1 / entries | 1 | 112,667 | 27,245 | 112,667 | 27,245 |
| map | retained | 100 | take_hit_single | 1 / entries | 1 | 288,447 | 203,025 | 288,447 | 203,025 |
| map | retained | 100 | take_miss_single | 1 / entries | 1 | 112,693 | 27,271 | 112,693 | 27,271 |
| map | retained | 100 | try_extend_new32 | 32 / entries | 1 | 1,701,631 | 1,616,209 | 53,175.97 | 50,506.53 |
| map | retained | 100 | try_fold_full | 100 / entries | 1 | 288,004 | 203,082 | 2,880.04 | 2,030.82 |
| map | retained | 100 | try_fold_prefix32 | 32 / entries | 1 | 163,347 | 78,425 | 5,104.59 | 2,450.78 |
| map | retained | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 121,309 | 36,387 | 4,852.36 | 1,455.48 |
| map | retained | 100 | try_next_seek75_page32 | 25 / entries | 1 | 130,907 | 45,985 | 5,236.28 | 1,839.40 |
| map | retained | 100 | upsert_existing_single | 1 / entries | 1 | 209,457 | 124,035 | 209,457 | 124,035 |
| map | retained | 100 | upsert_new_single | 1 / entries | 1 | 229,923 | 144,501 | 229,923 | 144,501 |
| map | retained | 100 | values_full | 100 / entries | 1 | 188,922 | 104,000 | 1,889.22 | 1,040 |
| map | retained | 100 | values_prefix32 | 32 / entries | 1 | 131,109 | 46,187 | 4,097.16 | 1,443.34 |
| map | retained | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 130,764 | 45,842 | 5,230.56 | 1,833.68 |
| map | retained | 100,000 | all_false_first | 1 / entries | 1 | 189,928 | 105,006 | 189,928 | 105,006 |
| map | retained | 100,000 | all_true_full | 100,000 / entries | 1 | 95,308,718 | 95,223,796 | 953.09 | 952.24 |
| map | retained | 100,000 | any_first | 1 / entries | 1 | 189,957 | 105,035 | 189,957 | 105,035 |
| map | retained | 100,000 | any_miss_full | 100,000 / entries | 1 | 96,208,739 | 96,123,817 | 962.09 | 961.24 |
| map | retained | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 5,549,354,713 | 5,540,983,357 | 55,493.55 | 55,409.83 |
| map | retained | 100,000 | clear_budget32 | 32 / entries | 1 | 3,199,785 | 3,114,363 | 99,993.28 | 97,323.84 |
| map | retained | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 795,546 | 710,624 | 24,860.81 | 22,207 |
| map | retained | 100,000 | contains_key_hit | 1 / entries | 1 | 348,091 | 263,169 | 348,091 | 263,169 |
| map | retained | 100,000 | contains_key_miss | 1 / entries | 1 | 341,175 | 256,253 | 341,175 | 256,253 |
| map | retained | 100,000 | copied | 100,000 / entries | 1 | 5,033,869,406 | 5,033,781,572 | 50,338.69 | 50,337.82 |
| map | retained | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 5,609,165,567 | 5,600,756,579 | 56,091.66 | 56,007.57 |
| map | retained | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 535,074 | 450,152 | 16,721.06 | 14,067.25 |
| map | retained | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 789,118 | 704,196 | 24,659.94 | 22,006.12 |
| map | retained | 100,000 | edit_hit_single | 1 / entries | 1 | 705,245 | 619,823 | 705,245 | 619,823 |
| map | retained | 100,000 | edit_miss_single | 1 / entries | 1 | 353,514 | 268,092 | 353,514 | 268,092 |
| map | retained | 100,000 | extend_existing32 | 32 / entries | 1 | 9,051,341 | 8,965,919 | 282,854.41 | 280,184.97 |
| map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,304,572 | 2,219,150 | 72,017.88 | 69,348.44 |
| map | retained | 100,000 | extend_new32 | 32 / entries | 1 | 2,968,995 | 2,883,573 | 92,781.09 | 90,111.66 |
| map | retained | 100,000 | filter_map_half | 100,000 / entries | 1 | 2,546,777,999 | 2,546,690,057 | 25,467.78 | 25,466.90 |
| map | retained | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 3,089,402,524 | 3,080,993,536 | 30,894.03 | 30,809.94 |
| map | retained | 100,000 | find_first | 1 / entries | 1 | 189,947 | 105,025 | 189,947 | 105,025 |
| map | retained | 100,000 | find_last | 100,000 / entries | 1 | 96,108,575 | 96,023,653 | 961.09 | 960.24 |
| map | retained | 100,000 | find_middle | 50,001 / entries | 1 | 52,512,220 | 52,427,298 | 1,050.22 | 1,048.52 |
| map | retained | 100,000 | find_miss_full | 100,000 / entries | 1 | 96,108,722 | 96,023,800 | 961.09 | 960.24 |
| map | retained | 100,000 | first | 1 / calls | 1 | 190,447 | 105,525 | 190,447 | 105,525 |
| map | retained | 100,000 | fold | 100,000 / entries | 1 | 104,308,559 | 104,223,637 | 1,043.09 | 1,042.24 |
| map | retained | 100,000 | for_each | 100,000 / entries | 1 | 97,008,019 | 96,923,097 | 970.08 | 969.23 |
| map | retained | 100,000 | from_iter | 100,000 / entries | 1 | 4,997,760,693 | 4,997,672,957 | 49,977.61 | 49,976.73 |
| map | retained | 100,000 | get_hit_batch32 | 32 / entries | 1 | 4,526,958 | 4,442,036 | 141,467.44 | 138,813.62 |
| map | retained | 100,000 | get_hit_single | 1 / entries | 1 | 428,429 | 343,507 | 428,429 | 343,507 |
| map | retained | 100,000 | get_key_value_hit | 1 / entries | 1 | 428,406 | 343,484 | 428,406 | 343,484 |
| map | retained | 100,000 | get_key_value_miss | 1 / entries | 1 | 341,114 | 256,192 | 341,114 | 256,192 |
| map | retained | 100,000 | get_miss_single | 1 / entries | 1 | 341,120 | 256,198 | 341,120 | 256,198 |
| map | retained | 100,000 | insert_existing_single | 1 / entries | 1 | 703,865 | 618,443 | 703,865 | 618,443 |
| map | retained | 100,000 | insert_new_single | 1 / entries | 1 | 691,816 | 606,394 | 691,816 | 606,394 |
| map | retained | 100,000 | is_empty | 1 / calls | 1 | 93,215 | 8,293 | 93,215 | 8,293 |
| map | retained | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 789,341 | 704,419 | 24,666.91 | 22,013.09 |
| map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 98,208,577 | 98,123,655 | 982.09 | 981.24 |
| map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 370,737 | 285,815 | 11,585.53 | 8,931.72 |
| map | retained | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 660,651 | 575,729 | 20,645.34 | 17,991.53 |
| map | retained | 100,000 | iter_rev_full | 100,000 / entries | 1 | 101,914,614 | 101,829,692 | 1,019.15 | 1,018.30 |
| map | retained | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 587,879 | 502,957 | 18,371.22 | 15,717.41 |
| map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 67,414,405 | 67,329,483 | 674.14 | 673.29 |
| map | retained | 100,000 | keys_prefix32 | 32 / entries | 1 | 279,105 | 194,183 | 8,722.03 | 6,068.22 |
| map | retained | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 574,885 | 489,963 | 17,965.16 | 15,311.34 |
| map | retained | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 536,204 | 451,282 | 16,756.38 | 14,102.56 |
| map | retained | 100,000 | keys_rev_full | 100,000 / entries | 1 | 70,038,600 | 69,953,678 | 700.39 | 699.54 |
| map | retained | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 493,647 | 408,725 | 15,426.47 | 12,772.66 |
| map | retained | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 536,420 | 451,498 | 16,763.12 | 14,109.31 |
| map | retained | 100,000 | last | 1 / calls | 1 | 363,142 | 278,220 | 363,142 | 278,220 |
| map | retained | 100,000 | len | 1 / calls | 1 | 93,213 | 8,291 | 93,213 | 8,291 |
| map | retained | 100,000 | new | 1 / calls | 1 | 244,330 | 156,992 | 244,330 | 156,992 |
| map | retained | 100,000 | pop_first | 1 / entries | 1 | 288,236 | 202,814 | 288,236 | 202,814 |
| map | retained | 100,000 | pop_last | 1 / entries | 1 | 533,985 | 448,563 | 533,985 | 448,563 |
| map | retained | 100,000 | populate | 100,000 / entry | 196 | 6,882,220,734 | 6,865,227,783 | 68,822.21 | 68,652.28 |
| map | retained | 100,000 | put_existing_single | 1 / entries | 1 | 703,286 | 617,864 | 703,286 | 617,864 |
| map | retained | 100,000 | put_new_single | 1 / entries | 1 | 691,237 | 605,815 | 691,237 | 605,815 |
| map | retained | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 833,065 | 748,143 | 26,033.28 | 23,379.47 |
| map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 793,750 | 708,828 | 24,804.69 | 22,150.88 |
| map | retained | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 576,196 | 491,274 | 18,006.12 | 15,352.31 |
| map | retained | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 536,105 | 451,183 | 16,753.28 | 14,099.47 |
| map | retained | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 832,820 | 747,898 | 26,025.62 | 23,371.81 |
| map | retained | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 792,692 | 707,770 | 24,771.62 | 22,117.81 |
| map | retained | 100,000 | remove_hit_single | 1 / entries | 1 | 542,101 | 456,679 | 542,101 | 456,679 |
| map | retained | 100,000 | remove_miss_single | 1 / entries | 1 | 353,811 | 268,389 | 353,811 | 268,389 |
| map | retained | 100,000 | replace_hit_single | 1 / entries | 1 | 705,198 | 619,776 | 705,198 | 619,776 |
| map | retained | 100,000 | replace_miss_single | 1 / entries | 1 | 353,459 | 268,037 | 353,459 | 268,037 |
| map | retained | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 5,875,530,297 | 5,867,158,941 | 58,755.30 | 58,671.59 |
| map | retained | 100,000 | retain_budget32 | 32 / entries | 1 | 2,025,610 | 1,940,188 | 63,300.31 | 60,630.88 |
| map | retained | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 487,330 | 402,408 | 15,229.06 | 12,575.25 |
| map | retained | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 660,285 | 575,363 | 20,633.91 | 17,980.09 |
| map | retained | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 486,844 | 401,922 | 15,213.88 | 12,560.06 |
| map | retained | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 486,834 | 401,912 | 15,213.56 | 12,559.75 |
| map | retained | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 659,529 | 574,607 | 20,610.28 | 17,956.47 |
| map | retained | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 659,254 | 574,332 | 20,601.69 | 17,947.88 |
| map | retained | 100,000 | storage | 1 / calls | 1 | 92,294 | 7,372 | 92,294 | 7,372 |
| map | retained | 100,000 | swap_existing_single | 1 / entries | 1 | 704,296 | 618,874 | 704,296 | 618,874 |
| map | retained | 100,000 | swap_new_single | 1 / entries | 1 | 691,848 | 606,426 | 691,848 | 606,426 |
| map | retained | 100,000 | take_entry_hit_single | 1 / entries | 1 | 623,083 | 537,661 | 623,083 | 537,661 |
| map | retained | 100,000 | take_entry_miss_single | 1 / entries | 1 | 353,902 | 268,480 | 353,902 | 268,480 |
| map | retained | 100,000 | take_hit_single | 1 / entries | 1 | 622,491 | 537,069 | 622,491 | 537,069 |
| map | retained | 100,000 | take_miss_single | 1 / entries | 1 | 353,795 | 268,373 | 353,795 | 268,373 |
| map | retained | 100,000 | try_extend_new32 | 32 / entries | 1 | 2,968,348 | 2,882,926 | 92,760.88 | 90,091.44 |
| map | retained | 100,000 | try_fold_full | 100,000 / entries | 1 | 196,008,925 | 195,924,003 | 1,960.09 | 1,959.24 |
| map | retained | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 402,381 | 317,459 | 12,574.41 | 9,920.59 |
| map | retained | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 534,566 | 449,644 | 16,705.19 | 14,051.38 |
| map | retained | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 788,750 | 703,828 | 24,648.44 | 21,994.62 |
| map | retained | 100,000 | upsert_existing_single | 1 / entries | 1 | 705,249 | 619,827 | 705,249 | 619,827 |
| map | retained | 100,000 | upsert_new_single | 1 / entries | 1 | 711,494 | 626,072 | 711,494 | 626,072 |
| map | retained | 100,000 | values_full | 100,000 / entries | 1 | 97,708,143 | 97,623,221 | 977.08 | 976.23 |
| map | retained | 100,000 | values_prefix32 | 32 / entries | 1 | 370,143 | 285,221 | 11,566.97 | 8,913.16 |
| map | retained | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 788,628 | 703,706 | 24,644.62 | 21,990.81 |
| map | stable | 100 | all_false_first | 1 / entries | 1 | 200,427 | 115,155 | 200,427 | 115,155 |
| map | stable | 100 | all_true_full | 100 / entries | 1 | 277,760 | 192,488 | 2,777.60 | 1,924.88 |
| map | stable | 100 | any_first | 1 / entries | 1 | 200,456 | 115,184 | 200,456 | 115,184 |
| map | stable | 100 | any_miss_full | 100 / entries | 1 | 278,681 | 193,409 | 2,786.81 | 1,934.09 |
| map | stable | 100 | clear_all_bounded1024 | 100 / entries | 1 | 2,602,865 | 2,517,093 | 26,028.65 | 25,170.93 |
| map | stable | 100 | clear_budget32 | 32 / entries | 1 | 854,946 | 769,174 | 26,717.06 | 24,036.69 |
| map | stable | 100 | collect_seek75_page32 | 25 / entries | 1 | 225,808 | 140,536 | 9,032.32 | 5,621.44 |
| map | stable | 100 | contains_key_hit | 1 / entries | 1 | 105,929 | 20,657 | 105,929 | 20,657 |
| map | stable | 100 | contains_key_miss | 1 / entries | 1 | 108,980 | 23,708 | 108,980 | 23,708 |
| map | stable | 100 | copied | 100 / entries | 1 | 5,310,560 | 5,222,387 | 53,105.60 | 52,223.87 |
| map | stable | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 5,340,798 | 5,254,653 | 53,407.98 | 52,546.53 |
| map | stable | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 211,138 | 125,866 | 8,445.52 | 5,034.64 |
| map | stable | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 220,634 | 135,362 | 8,825.36 | 5,414.48 |
| map | stable | 100 | edit_hit_single | 1 / entries | 1 | 378,225 | 292,453 | 378,225 | 292,453 |
| map | stable | 100 | edit_miss_single | 1 / entries | 1 | 121,104 | 35,332 | 121,104 | 35,332 |
| map | stable | 100 | extend_existing32 | 32 / entries | 1 | 1,733,512 | 1,647,740 | 54,172.25 | 51,491.88 |
| map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,760,722 | 1,674,950 | 55,022.56 | 52,342.19 |
| map | stable | 100 | extend_new32 | 32 / entries | 1 | 2,069,665 | 1,983,893 | 64,677.03 | 61,996.66 |
| map | stable | 100 | filter_map_half | 100 / entries | 1 | 2,675,655 | 2,587,472 | 26,756.55 | 25,874.72 |
| map | stable | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,661,395 | 2,575,250 | 26,613.95 | 25,752.50 |
| map | stable | 100 | find_first | 1 / entries | 1 | 200,446 | 115,174 | 200,446 | 115,174 |
| map | stable | 100 | find_last | 100 / entries | 1 | 278,417 | 193,145 | 2,784.17 | 1,931.45 |
| map | stable | 100 | find_middle | 51 / entries | 1 | 236,907 | 151,635 | 4,645.24 | 2,973.24 |
| map | stable | 100 | find_miss_full | 100 / entries | 1 | 278,564 | 193,292 | 2,785.64 | 1,932.92 |
| map | stable | 100 | first | 1 / calls | 1 | 200,946 | 115,674 | 200,946 | 115,674 |
| map | stable | 100 | fold | 100 / entries | 1 | 286,588 | 201,316 | 2,865.88 | 2,013.16 |
| map | stable | 100 | for_each | 100 / entries | 1 | 278,748 | 193,476 | 2,787.48 | 1,934.76 |
| map | stable | 100 | from_iter | 100 / entries | 1 | 5,142,996 | 5,054,812 | 51,429.96 | 50,548.12 |
| map | stable | 100 | get_hit_batch32 | 32 / entries | 1 | 653,969 | 568,697 | 20,436.53 | 17,771.78 |
| map | stable | 100 | get_hit_single | 1 / entries | 1 | 186,380 | 101,108 | 186,380 | 101,108 |
| map | stable | 100 | get_key_value_hit | 1 / entries | 1 | 186,351 | 101,079 | 186,351 | 101,079 |
| map | stable | 100 | get_key_value_miss | 1 / entries | 1 | 108,922 | 23,650 | 108,922 | 23,650 |
| map | stable | 100 | get_miss_single | 1 / entries | 1 | 108,934 | 23,662 | 108,934 | 23,662 |
| map | stable | 100 | insert_existing_single | 1 / entries | 1 | 373,744 | 287,972 | 373,744 | 287,972 |
| map | stable | 100 | insert_new_single | 1 / entries | 1 | 379,358 | 293,586 | 379,358 | 293,586 |
| map | stable | 100 | is_empty | 1 / calls | 1 | 93,228 | 8,306 | 93,228 | 8,306 |
| map | stable | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 220,801 | 135,529 | 8,832.04 | 5,421.16 |
| map | stable | 100 | iter_full | 100 / entries | 1 | 280,506 | 195,234 | 2,805.06 | 1,952.34 |
| map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 221,141 | 135,869 | 6,910.66 | 4,245.91 |
| map | stable | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 227,349 | 142,077 | 7,104.66 | 4,439.91 |
| map | stable | 100 | iter_rev_full | 100 / entries | 1 | 289,650 | 204,378 | 2,896.50 | 2,043.78 |
| map | stable | 100 | iter_rev_prefix32 | 32 / entries | 1 | 230,594 | 145,322 | 7,206.06 | 4,541.31 |
| map | stable | 100 | keys_full | 100 / entries | 1 | 248,111 | 162,839 | 2,481.11 | 1,628.39 |
| map | stable | 100 | keys_prefix32 | 32 / entries | 1 | 129,369 | 44,097 | 4,042.78 | 1,378.03 |
| map | stable | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 217,746 | 132,474 | 8,709.84 | 5,298.96 |
| map | stable | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 212,393 | 127,121 | 8,495.72 | 5,084.84 |
| map | stable | 100 | keys_rev_full | 100 / entries | 1 | 255,533 | 170,261 | 2,555.33 | 1,702.61 |
| map | stable | 100 | keys_rev_prefix32 | 32 / entries | 1 | 217,151 | 131,879 | 6,785.97 | 4,121.22 |
| map | stable | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 212,167 | 126,895 | 8,486.68 | 5,075.80 |
| map | stable | 100 | last | 1 / calls | 1 | 123,425 | 38,153 | 123,425 | 38,153 |
| map | stable | 100 | len | 1 / calls | 1 | 93,226 | 8,304 | 93,226 | 8,304 |
| map | stable | 100 | new | 1 / calls | 1 | 400,444 | 312,884 | 400,444 | 312,884 |
| map | stable | 100 | pop_first | 1 / entries | 1 | 383,314 | 297,542 | 383,314 | 297,542 |
| map | stable | 100 | pop_last | 1 / entries | 1 | 376,220 | 290,448 | 376,220 | 290,448 |
| map | stable | 100 | populate | 100 / entry | 1 | 5,149,304 | 5,063,611 | 51,493.04 | 50,636.11 |
| map | stable | 100 | put_existing_single | 1 / entries | 1 | 373,165 | 287,393 | 373,165 | 287,393 |
| map | stable | 100 | put_new_single | 1 / entries | 1 | 378,779 | 293,007 | 378,779 | 293,007 |
| map | stable | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 235,528 | 150,256 | 9,421.12 | 6,010.24 |
| map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 229,500 | 144,228 | 9,180 | 5,769.12 |
| map | stable | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 217,792 | 132,520 | 8,711.68 | 5,300.80 |
| map | stable | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 211,989 | 126,717 | 8,479.56 | 5,068.68 |
| map | stable | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 234,169 | 148,897 | 9,366.76 | 5,955.88 |
| map | stable | 100 | read_page_seek75_page32 | 25 / entries | 1 | 228,344 | 143,072 | 9,133.76 | 5,722.88 |
| map | stable | 100 | remove_hit_single | 1 / entries | 1 | 464,128 | 378,356 | 464,128 | 378,356 |
| map | stable | 100 | remove_miss_single | 1 / entries | 1 | 121,101 | 35,329 | 121,101 | 35,329 |
| map | stable | 100 | replace_hit_single | 1 / entries | 1 | 378,178 | 292,406 | 378,178 | 292,406 |
| map | stable | 100 | replace_miss_single | 1 / entries | 1 | 121,049 | 35,277 | 121,049 | 35,277 |
| map | stable | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,870,044 | 4,784,272 | 48,700.44 | 47,842.72 |
| map | stable | 100 | retain_budget32 | 32 / entries | 1 | 1,246,263 | 1,160,491 | 38,945.72 | 36,265.34 |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 214,446 | 129,174 | 6,701.44 | 4,036.69 |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 226,397 | 141,125 | 7,074.91 | 4,410.16 |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 213,960 | 128,688 | 6,686.25 | 4,021.50 |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 213,950 | 128,678 | 6,685.94 | 4,021.19 |
| map | stable | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 226,227 | 140,955 | 7,069.59 | 4,404.84 |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 225,366 | 140,094 | 7,042.69 | 4,377.94 |
| map | stable | 100 | storage | 1 / calls | 1 | 92,294 | 7,372 | 92,294 | 7,372 |
| map | stable | 100 | swap_existing_single | 1 / entries | 1 | 374,278 | 288,506 | 374,278 | 288,506 |
| map | stable | 100 | swap_new_single | 1 / entries | 1 | 379,389 | 293,617 | 379,389 | 293,617 |
| map | stable | 100 | take_entry_hit_single | 1 / entries | 1 | 464,992 | 379,220 | 464,992 | 379,220 |
| map | stable | 100 | take_entry_miss_single | 1 / entries | 1 | 121,167 | 35,395 | 121,167 | 35,395 |
| map | stable | 100 | take_hit_single | 1 / entries | 1 | 465,301 | 379,529 | 465,301 | 379,529 |
| map | stable | 100 | take_miss_single | 1 / entries | 1 | 121,084 | 35,312 | 121,084 | 35,312 |
| map | stable | 100 | try_extend_new32 | 32 / entries | 1 | 2,068,569 | 1,982,797 | 64,642.78 | 61,962.41 |
| map | stable | 100 | try_fold_full | 100 / entries | 1 | 378,654 | 293,382 | 3,786.54 | 2,933.82 |
| map | stable | 100 | try_fold_prefix32 | 32 / entries | 1 | 252,785 | 167,513 | 7,899.53 | 5,234.78 |
| map | stable | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 210,659 | 125,387 | 8,426.36 | 5,015.48 |
| map | stable | 100 | try_next_seek75_page32 | 25 / entries | 1 | 220,026 | 134,754 | 8,801.04 | 5,390.16 |
| map | stable | 100 | upsert_existing_single | 1 / entries | 1 | 378,229 | 292,457 | 378,229 | 292,457 |
| map | stable | 100 | upsert_new_single | 1 / entries | 1 | 405,195 | 319,423 | 405,195 | 319,423 |
| map | stable | 100 | values_full | 100 / entries | 1 | 279,572 | 194,300 | 2,795.72 | 1,943 |
| map | stable | 100 | values_prefix32 | 32 / entries | 1 | 220,547 | 135,275 | 6,892.09 | 4,227.34 |
| map | stable | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 220,161 | 134,889 | 8,806.44 | 5,395.56 |
| map | stable | 100,000 | all_false_first | 1 / entries | 1 | 201,745 | 116,473 | 201,745 | 116,473 |
| map | stable | 100,000 | all_true_full | 100,000 / entries | 1 | 98,517,223 | 98,431,951 | 985.17 | 984.32 |
| map | stable | 100,000 | any_first | 1 / entries | 1 | 201,774 | 116,502 | 201,774 | 116,502 |
| map | stable | 100,000 | any_miss_full | 100,000 / entries | 1 | 99,417,244 | 99,331,972 | 994.17 | 993.32 |
| map | stable | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 6,140,981,001 | 6,132,575,345 | 61,409.81 | 61,325.75 |
| map | stable | 100,000 | clear_budget32 | 32 / entries | 1 | 3,610,417 | 3,524,645 | 112,825.53 | 110,145.16 |
| map | stable | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 167,848 | 82,576 | 5,245.25 | 2,580.50 |
| map | stable | 100,000 | contains_key_hit | 1 / entries | 1 | 120,094 | 34,822 | 120,094 | 34,822 |
| map | stable | 100,000 | contains_key_miss | 1 / entries | 1 | 113,178 | 27,906 | 113,178 | 27,906 |
| map | stable | 100,000 | copied | 100,000 / entries | 1 | 6,005,348,102 | 6,005,259,918 | 60,053.48 | 60,052.60 |
| map | stable | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 6,206,356,323 | 6,197,914,113 | 62,063.56 | 61,979.14 |
| map | stable | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 148,645 | 63,373 | 4,645.16 | 1,980.41 |
| map | stable | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 161,582 | 76,310 | 5,049.44 | 2,384.69 |
| map | stable | 100,000 | edit_hit_single | 1 / entries | 1 | 557,138 | 471,366 | 557,138 | 471,366 |
| map | stable | 100,000 | edit_miss_single | 1 / entries | 1 | 125,489 | 39,717 | 125,489 | 39,717 |
| map | stable | 100,000 | extend_existing32 | 32 / entries | 1 | 8,754,896 | 8,669,124 | 273,590.50 | 270,910.12 |
| map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,647,718 | 2,561,946 | 82,741.19 | 80,060.81 |
| map | stable | 100,000 | extend_new32 | 32 / entries | 1 | 3,466,601 | 3,380,829 | 108,331.28 | 105,650.91 |
| map | stable | 100,000 | filter_map_half | 100,000 / entries | 1 | 3,053,954,254 | 3,053,866,070 | 30,539.54 | 30,538.66 |
| map | stable | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 3,161,922,080 | 3,153,479,870 | 31,619.22 | 31,534.80 |
| map | stable | 100,000 | find_first | 1 / entries | 1 | 201,764 | 116,492 | 201,764 | 116,492 |
| map | stable | 100,000 | find_last | 100,000 / entries | 1 | 99,317,080 | 99,231,808 | 993.17 | 992.32 |
| map | stable | 100,000 | find_middle | 50,001 / entries | 1 | 54,163,773 | 54,078,501 | 1,083.25 | 1,081.55 |
| map | stable | 100,000 | find_miss_full | 100,000 / entries | 1 | 99,317,227 | 99,231,955 | 993.17 | 992.32 |
| map | stable | 100,000 | first | 1 / calls | 1 | 202,264 | 116,992 | 202,264 | 116,992 |
| map | stable | 100,000 | fold | 100,000 / entries | 1 | 107,517,162 | 107,431,890 | 1,075.17 | 1,074.32 |
| map | stable | 100,000 | for_each | 100,000 / entries | 1 | 100,216,622 | 100,131,350 | 1,002.17 | 1,001.31 |
| map | stable | 100,000 | from_iter | 100,000 / entries | 1 | 5,980,681,970 | 5,980,593,817 | 59,806.82 | 59,805.94 |
| map | stable | 100,000 | get_hit_batch32 | 32 / entries | 1 | 1,608,778 | 1,523,506 | 50,274.31 | 47,609.56 |
| map | stable | 100,000 | get_hit_single | 1 / entries | 1 | 120,536 | 35,264 | 120,536 | 35,264 |
| map | stable | 100,000 | get_key_value_hit | 1 / entries | 1 | 120,513 | 35,241 | 120,513 | 35,241 |
| map | stable | 100,000 | get_key_value_miss | 1 / entries | 1 | 113,117 | 27,845 | 113,117 | 27,845 |
| map | stable | 100,000 | get_miss_single | 1 / entries | 1 | 113,123 | 27,851 | 113,123 | 27,851 |
| map | stable | 100,000 | insert_existing_single | 1 / entries | 1 | 555,654 | 469,882 | 555,654 | 469,882 |
| map | stable | 100,000 | insert_new_single | 1 / entries | 1 | 543,605 | 457,833 | 543,605 | 457,833 |
| map | stable | 100,000 | is_empty | 1 / calls | 1 | 93,117 | 8,195 | 93,117 | 8,195 |
| map | stable | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 161,805 | 76,533 | 5,056.41 | 2,391.66 |
| map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 101,417,180 | 101,331,908 | 1,014.17 | 1,013.32 |
| map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 223,348 | 138,076 | 6,979.62 | 4,314.88 |
| map | stable | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 194,019 | 108,747 | 6,063.09 | 3,398.34 |
| map | stable | 100,000 | iter_rev_full | 100,000 / entries | 1 | 105,432,942 | 105,347,670 | 1,054.33 | 1,053.48 |
| map | stable | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 200,260 | 114,988 | 6,258.12 | 3,593.38 |
| map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 71,017,160 | 70,931,888 | 710.17 | 709.32 |
| map | stable | 100,000 | keys_prefix32 | 32 / entries | 1 | 131,892 | 46,620 | 4,121.62 | 1,456.88 |
| map | stable | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 188,536 | 103,264 | 5,891.75 | 3,227 |
| map | stable | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 149,775 | 64,503 | 4,680.47 | 2,015.72 |
| map | stable | 100,000 | keys_rev_full | 100,000 / entries | 1 | 73,951,491 | 73,866,219 | 739.51 | 738.66 |
| map | stable | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 186,204 | 100,932 | 5,818.88 | 3,154.12 |
| map | stable | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 149,991 | 64,719 | 4,687.22 | 2,022.47 |
| map | stable | 100,000 | last | 1 / calls | 1 | 135,151 | 49,879 | 135,151 | 49,879 |
| map | stable | 100,000 | len | 1 / calls | 1 | 93,115 | 8,193 | 93,115 | 8,193 |
| map | stable | 100,000 | new | 1 / calls | 1 | 400,129 | 312,600 | 400,129 | 312,600 |
| map | stable | 100,000 | pop_first | 1 / entries | 1 | 379,870 | 294,098 | 379,870 | 294,098 |
| map | stable | 100,000 | pop_last | 1 / entries | 1 | 385,652 | 299,880 | 385,652 | 299,880 |
| map | stable | 100,000 | populate | 100,000 / entry | 196 | 7,924,268,357 | 7,907,255,026 | 79,242.68 | 79,072.55 |
| map | stable | 100,000 | put_existing_single | 1 / entries | 1 | 555,075 | 469,303 | 555,075 | 469,303 |
| map | stable | 100,000 | put_new_single | 1 / entries | 1 | 543,026 | 457,254 | 543,026 | 457,254 |
| map | stable | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 451,688 | 366,416 | 14,115.25 | 11,450.50 |
| map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 412,293 | 327,021 | 12,884.16 | 10,219.41 |
| map | stable | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 188,625 | 103,353 | 5,894.53 | 3,229.78 |
| map | stable | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 149,398 | 64,126 | 4,668.69 | 2,003.94 |
| map | stable | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 451,443 | 366,171 | 14,107.59 | 11,442.84 |
| map | stable | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 411,235 | 325,963 | 12,851.09 | 10,186.34 |
| map | stable | 100,000 | remove_hit_single | 1 / entries | 1 | 393,983 | 308,211 | 393,983 | 308,211 |
| map | stable | 100,000 | remove_miss_single | 1 / entries | 1 | 125,786 | 40,014 | 125,786 | 40,014 |
| map | stable | 100,000 | replace_hit_single | 1 / entries | 1 | 557,091 | 471,319 | 557,091 | 471,319 |
| map | stable | 100,000 | replace_miss_single | 1 / entries | 1 | 125,434 | 39,662 | 125,434 | 39,662 |
| map | stable | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 6,671,327,703 | 6,662,922,047 | 66,713.28 | 66,629.22 |
| map | stable | 100,000 | retain_budget32 | 32 / entries | 1 | 2,380,374 | 2,294,602 | 74,386.69 | 71,706.31 |
| map | stable | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 181,012 | 95,740 | 5,656.62 | 2,991.88 |
| map | stable | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 193,791 | 108,519 | 6,055.97 | 3,391.22 |
| map | stable | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 180,526 | 95,254 | 5,641.44 | 2,976.69 |
| map | stable | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 180,516 | 95,244 | 5,641.12 | 2,976.38 |
| map | stable | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 192,897 | 107,625 | 6,028.03 | 3,363.28 |
| map | stable | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 192,760 | 107,488 | 6,023.75 | 3,359 |
| map | stable | 100,000 | storage | 1 / calls | 1 | 92,294 | 7,372 | 92,294 | 7,372 |
| map | stable | 100,000 | swap_existing_single | 1 / entries | 1 | 556,189 | 470,417 | 556,189 | 470,417 |
| map | stable | 100,000 | swap_new_single | 1 / entries | 1 | 543,637 | 457,865 | 543,637 | 457,865 |
| map | stable | 100,000 | take_entry_hit_single | 1 / entries | 1 | 395,069 | 309,297 | 395,069 | 309,297 |
| map | stable | 100,000 | take_entry_miss_single | 1 / entries | 1 | 125,877 | 40,105 | 125,877 | 40,105 |
| map | stable | 100,000 | take_hit_single | 1 / entries | 1 | 394,477 | 308,705 | 394,477 | 308,705 |
| map | stable | 100,000 | take_miss_single | 1 / entries | 1 | 125,770 | 39,998 | 125,770 | 39,998 |
| map | stable | 100,000 | try_extend_new32 | 32 / entries | 1 | 3,459,528 | 3,373,756 | 108,110.25 | 105,429.88 |
| map | stable | 100,000 | try_fold_full | 100,000 / entries | 1 | 199,217,528 | 199,132,256 | 1,992.18 | 1,991.32 |
| map | stable | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 254,992 | 169,720 | 7,968.50 | 5,303.75 |
| map | stable | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 148,137 | 62,865 | 4,629.28 | 1,964.53 |
| map | stable | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 161,263 | 75,991 | 5,039.47 | 2,374.72 |
| map | stable | 100,000 | upsert_existing_single | 1 / entries | 1 | 557,142 | 471,370 | 557,142 | 471,370 |
| map | stable | 100,000 | upsert_new_single | 1 / entries | 1 | 733,827 | 648,055 | 733,827 | 648,055 |
| map | stable | 100,000 | values_full | 100,000 / entries | 1 | 100,916,746 | 100,831,474 | 1,009.17 | 1,008.31 |
| map | stable | 100,000 | values_prefix32 | 32 / entries | 1 | 222,754 | 137,482 | 6,961.06 | 4,296.31 |
| map | stable | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 161,092 | 75,820 | 5,034.12 | 2,369.38 |
| node-store | retained | 100 | contains-batch | 32 / call | 1 | 316,032 | 230,770 | 9,876 | 7,211.56 |
| node-store | retained | 100 | contains-missing | 1 / call | 1 | 106,691 | 21,385 | 106,691 | 21,385 |
| node-store | retained | 100 | contains-single | 1 / call | 1 | 100,920 | 15,759 | 100,920 | 15,759 |
| node-store | retained | 100 | edit-batch | 32 / call | 1 | 1,439,747 | 1,353,902 | 44,992.09 | 42,309.44 |
| node-store | retained | 100 | edit-single | 1 / call | 1 | 212,185 | 126,441 | 212,185 | 126,441 |
| node-store | retained | 100 | get-batch | 32 / call | 1 | 331,317 | 246,055 | 10,353.66 | 7,689.22 |
| node-store | retained | 100 | get-missing | 1 / call | 1 | 106,796 | 21,490 | 106,796 | 21,490 |
| node-store | retained | 100 | get-single | 1 / call | 1 | 101,427 | 16,266 | 101,427 | 16,266 |
| node-store | retained | 100 | ids-full | 100 / entry | 1 | 240,272 | 155,111 | 2,402.72 | 1,551.11 |
| node-store | retained | 100 | ids-try-next | 100 / entry | 1 | 238,875 | 153,714 | 2,388.75 | 1,537.14 |
| node-store | retained | 100 | insert-batch | 32 / call | 1 | 1,792,623 | 1,706,282 | 56,019.47 | 53,321.31 |
| node-store | retained | 100 | insert-single | 1 / call | 1 | 222,419 | 136,312 | 222,419 | 136,312 |
| node-store | retained | 100 | is-empty | 1 / call | 1 | 95,391 | 10,469 | 95,391 | 10,469 |
| node-store | retained | 100 | iter-from-after-last | 1 / call | 1 | 112,527 | 27,366 | 112,527 | 27,366 |
| node-store | retained | 100 | iter-from-middle | 32 / entry | 1 | 144,857 | 59,696 | 4,526.78 | 1,865.50 |
| node-store | retained | 100 | iter-full | 100 / entry | 1 | 188,757 | 103,596 | 1,887.57 | 1,035.96 |
| node-store | retained | 100 | iter-ids-full | 100 / entry | 1 | 240,333 | 155,172 | 2,403.33 | 1,551.72 |
| node-store | retained | 100 | iter-try-next | 100 / entry | 1 | 187,404 | 102,243 | 1,874.04 | 1,022.43 |
| node-store | retained | 100 | iter-try-next-id | 100 / entry | 1 | 238,849 | 153,688 | 2,388.49 | 1,536.88 |
| node-store | retained | 100 | len | 1 / call | 1 | 95,400 | 10,478 | 95,400 | 10,478 |
| node-store | retained | 100 | populate | 100 / entry | 1 | 5,043,665 | 4,957,772 | 50,436.65 | 49,577.72 |
| node-store | retained | 100 | remove-batch | 32 / call | 1 | 2,555,270 | 2,469,425 | 79,852.19 | 77,169.53 |
| node-store | retained | 100 | remove-missing | 1 / call | 1 | 126,526 | 40,637 | 126,526 | 40,637 |
| node-store | retained | 100 | remove-single | 1 / call | 1 | 334,491 | 248,747 | 334,491 | 248,747 |
| node-store | retained | 100 | scan-after-last | 1 / call | 1 | 111,618 | 26,457 | 111,618 | 26,457 |
| node-store | retained | 100 | scan-after-removed | 1 / call | 1 | 245,365 | 159,939 | 245,365 | 159,939 |
| node-store | retained | 100 | scan-middle | 1 / call | 1 | 235,237 | 149,811 | 235,237 | 149,811 |
| node-store | retained | 100 | scan-pages-256 | 100 / entry | 1 | 218,222 | 133,061 | 2,182.22 | 1,330.61 |
| node-store | retained | 100 | scan-pages-32 | 100 / entry | 1 | 259,957 | 174,796 | 2,599.57 | 1,747.96 |
| node-store | retained | 100 | scan-prefix | 1 / call | 1 | 233,127 | 147,701 | 233,127 | 147,701 |
| node-store | retained | 100 | scan-zero | 1 / call | 1 | 91,327 | 6,405 | 91,327 | 6,405 |
| node-store | retained | 100,000 | contains-batch | 32 / call | 1 | 4,509,055 | 4,423,525 | 140,907.97 | 138,235.16 |
| node-store | retained | 100,000 | contains-missing | 1 / call | 1 | 267,825 | 182,277 | 267,825 | 182,277 |
| node-store | retained | 100,000 | contains-single | 1 / call | 1 | 342,154 | 256,635 | 342,154 | 256,635 |
| node-store | retained | 100,000 | edit-batch | 32 / call | 1 | 12,326,141 | 12,240,025 | 385,191.91 | 382,500.78 |
| node-store | retained | 100,000 | edit-single | 1 / call | 1 | 695,837 | 609,735 | 695,837 | 609,735 |
| node-store | retained | 100,000 | get-batch | 32 / call | 1 | 6,524,340 | 6,438,810 | 203,885.62 | 201,212.81 |
| node-store | retained | 100,000 | get-missing | 1 / call | 1 | 267,930 | 182,382 | 267,930 | 182,382 |
| node-store | retained | 100,000 | get-single | 1 / call | 1 | 422,652 | 337,133 | 422,652 | 337,133 |
| node-store | retained | 100,000 | ids-full | 100,000 / entry | 1 | 149,767,763 | 149,682,244 | 1,497.68 | 1,496.82 |
| node-store | retained | 100,000 | ids-try-next | 100,000 / entry | 1 | 148,767,604 | 148,682,085 | 1,487.68 | 1,486.82 |
| node-store | retained | 100,000 | insert-batch | 32 / call | 1 | 2,536,376 | 2,450,263 | 79,261.75 | 76,570.72 |
| node-store | retained | 100,000 | insert-single | 1 / call | 1 | 854,952 | 768,487 | 854,952 | 768,487 |
| node-store | retained | 100,000 | is-empty | 1 / call | 1 | 95,867 | 10,701 | 95,867 | 10,701 |
| node-store | retained | 100,000 | iter-from-after-last | 1 / call | 1 | 280,151 | 194,632 | 280,151 | 194,632 |
| node-store | retained | 100,000 | iter-from-middle | 32 / entry | 1 | 461,815 | 376,296 | 14,431.72 | 11,759.25 |
| node-store | retained | 100,000 | iter-full | 100,000 / entry | 1 | 97,287,240 | 97,201,721 | 972.87 | 972.02 |
| node-store | retained | 100,000 | iter-ids-full | 100,000 / entry | 1 | 149,767,824 | 149,682,305 | 1,497.68 | 1,496.82 |
| node-store | retained | 100,000 | iter-try-next | 100,000 / entry | 1 | 96,287,559 | 96,202,040 | 962.88 | 962.02 |
| node-store | retained | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 148,767,578 | 148,682,059 | 1,487.68 | 1,486.82 |
| node-store | retained | 100,000 | len | 1 / call | 1 | 95,876 | 10,710 | 95,876 | 10,710 |
| node-store | retained | 100,000 | populate | 100,000 / entry | 196 | 5,524,620,991 | 5,507,790,147 | 55,246.21 | 55,077.90 |
| node-store | retained | 100,000 | remove-batch | 32 / call | 1 | 24,944,960 | 24,858,844 | 779,530 | 776,838.88 |
| node-store | retained | 100,000 | remove-missing | 1 / call | 1 | 288,975 | 202,844 | 288,975 | 202,844 |
| node-store | retained | 100,000 | remove-single | 1 / call | 1 | 1,751,454 | 1,665,352 | 1,751,454 | 1,665,352 |
| node-store | retained | 100,000 | scan-after-last | 1 / call | 1 | 279,310 | 193,791 | 279,310 | 193,791 |
| node-store | retained | 100,000 | scan-after-removed | 1 / call | 1 | 498,054 | 412,628 | 498,054 | 412,628 |
| node-store | retained | 100,000 | scan-middle | 1 / call | 1 | 574,124 | 488,747 | 574,124 | 488,747 |
| node-store | retained | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 134,608,891 | 134,523,372 | 1,346.09 | 1,345.23 |
| node-store | retained | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 175,333,360 | 175,247,841 | 1,753.33 | 1,752.48 |
| node-store | retained | 100,000 | scan-prefix | 1 / call | 1 | 324,581 | 239,204 | 324,581 | 239,204 |
| node-store | retained | 100,000 | scan-zero | 1 / call | 1 | 91,803 | 6,637 | 91,803 | 6,637 |
| node-store | stable | 100 | contains-batch | 32 / call | 1 | 624,768 | 539,133 | 19,524 | 16,847.91 |
| node-store | stable | 100 | contains-missing | 1 / call | 1 | 196,174 | 110,529 | 196,174 | 110,529 |
| node-store | stable | 100 | contains-single | 1 / call | 1 | 190,674 | 105,039 | 190,674 | 105,039 |
| node-store | stable | 100 | edit-batch | 32 / call | 1 | 2,058,015 | 1,971,797 | 64,312.97 | 61,618.66 |
| node-store | stable | 100 | edit-single | 1 / call | 1 | 389,541 | 303,323 | 389,541 | 303,323 |
| node-store | stable | 100 | get-batch | 32 / call | 1 | 664,461 | 578,826 | 20,764.41 | 18,088.31 |
| node-store | stable | 100 | get-missing | 1 / call | 1 | 196,279 | 110,634 | 196,279 | 110,634 |
| node-store | stable | 100 | get-single | 1 / call | 1 | 191,276 | 105,641 | 191,276 | 105,641 |
| node-store | stable | 100 | ids-full | 100 / entry | 1 | 334,423 | 248,788 | 3,344.23 | 2,487.88 |
| node-store | stable | 100 | ids-try-next | 100 / entry | 1 | 333,030 | 247,395 | 3,330.30 | 2,473.95 |
| node-store | stable | 100 | insert-batch | 32 / call | 1 | 2,165,699 | 2,079,111 | 67,678.09 | 64,972.22 |
| node-store | stable | 100 | insert-single | 1 / call | 1 | 391,440 | 305,103 | 391,440 | 305,103 |
| node-store | stable | 100 | is-empty | 1 / call | 1 | 96,134 | 10,990 | 96,134 | 10,990 |
| node-store | stable | 100 | iter-from-after-last | 1 / call | 1 | 202,263 | 116,628 | 202,263 | 116,628 |
| node-store | stable | 100 | iter-from-middle | 32 / entry | 1 | 235,385 | 149,750 | 7,355.78 | 4,679.69 |
| node-store | stable | 100 | iter-full | 100 / entry | 1 | 282,716 | 197,081 | 2,827.16 | 1,970.81 |
| node-store | stable | 100 | iter-ids-full | 100 / entry | 1 | 334,484 | 248,849 | 3,344.84 | 2,488.49 |
| node-store | stable | 100 | iter-try-next | 100 / entry | 1 | 281,361 | 195,726 | 2,813.61 | 1,957.26 |
| node-store | stable | 100 | iter-try-next-id | 100 / entry | 1 | 333,004 | 247,369 | 3,330.04 | 2,473.69 |
| node-store | stable | 100 | len | 1 / call | 1 | 96,143 | 10,999 | 96,143 | 10,999 |
| node-store | stable | 100 | populate | 100 / entry | 1 | 5,435,958 | 5,349,738 | 54,359.58 | 53,497.38 |
| node-store | stable | 100 | remove-batch | 32 / call | 1 | 3,020,137 | 2,933,919 | 94,379.28 | 91,684.97 |
| node-store | stable | 100 | remove-missing | 1 / call | 1 | 216,475 | 130,247 | 216,475 | 130,247 |
| node-store | stable | 100 | remove-single | 1 / call | 1 | 510,510 | 424,292 | 510,510 | 424,292 |
| node-store | stable | 100 | scan-after-last | 1 / call | 1 | 201,296 | 115,661 | 201,296 | 115,661 |
| node-store | stable | 100 | scan-after-removed | 1 / call | 1 | 355,622 | 269,846 | 355,622 | 269,846 |
| node-store | stable | 100 | scan-middle | 1 / call | 1 | 348,948 | 263,172 | 348,948 | 263,172 |
| node-store | stable | 100 | scan-pages-256 | 100 / entry | 1 | 326,565 | 240,930 | 3,265.65 | 2,409.30 |
| node-store | stable | 100 | scan-pages-32 | 100 / entry | 1 | 390,220 | 304,585 | 3,902.20 | 3,045.85 |
| node-store | stable | 100 | scan-prefix | 1 / call | 1 | 336,066 | 250,290 | 336,066 | 250,290 |
| node-store | stable | 100 | scan-zero | 1 / call | 1 | 92,070 | 6,926 | 92,070 | 6,926 |
| node-store | stable | 100,000 | contains-batch | 32 / call | 1 | 849,067 | 763,325 | 26,533.34 | 23,853.91 |
| node-store | stable | 100,000 | contains-missing | 1 / call | 1 | 201,080 | 115,174 | 201,080 | 115,174 |
| node-store | stable | 100,000 | contains-single | 1 / call | 1 | 195,382 | 109,497 | 195,382 | 109,497 |
| node-store | stable | 100,000 | edit-batch | 32 / call | 1 | 13,100,333 | 13,013,855 | 409,385.41 | 406,682.97 |
| node-store | stable | 100,000 | edit-single | 1 / call | 1 | 800,899 | 714,545 | 800,899 | 714,545 |
| node-store | stable | 100,000 | get-batch | 32 / call | 1 | 888,760 | 803,018 | 27,773.75 | 25,094.31 |
| node-store | stable | 100,000 | get-missing | 1 / call | 1 | 201,419 | 115,513 | 201,419 | 115,513 |
| node-store | stable | 100,000 | get-single | 1 / call | 1 | 196,325 | 110,440 | 196,325 | 110,440 |
| node-store | stable | 100,000 | ids-full | 100,000 / entry | 1 | 154,759,662 | 154,673,777 | 1,547.60 | 1,546.74 |
| node-store | stable | 100,000 | ids-try-next | 100,000 / entry | 1 | 153,759,137 | 153,673,252 | 1,537.59 | 1,536.73 |
| node-store | stable | 100,000 | insert-batch | 32 / call | 1 | 3,036,201 | 2,949,518 | 94,881.28 | 92,172.44 |
| node-store | stable | 100,000 | insert-single | 1 / call | 1 | 952,839 | 866,014 | 952,839 | 866,014 |
| node-store | stable | 100,000 | is-empty | 1 / call | 1 | 96,737 | 11,339 | 96,737 | 11,339 |
| node-store | stable | 100,000 | iter-from-after-last | 1 / call | 1 | 213,387 | 127,616 | 213,387 | 127,616 |
| node-store | stable | 100,000 | iter-from-middle | 32 / entry | 1 | 395,805 | 310,034 | 12,368.91 | 9,688.56 |
| node-store | stable | 100,000 | iter-full | 100,000 / entry | 1 | 101,729,452 | 101,643,567 | 1,017.29 | 1,016.44 |
| node-store | stable | 100,000 | iter-ids-full | 100,000 / entry | 1 | 154,759,723 | 154,673,838 | 1,547.60 | 1,546.74 |
| node-store | stable | 100,000 | iter-try-next | 100,000 / entry | 1 | 100,728,740 | 100,642,855 | 1,007.29 | 1,006.43 |
| node-store | stable | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 153,759,111 | 153,673,226 | 1,537.59 | 1,536.73 |
| node-store | stable | 100,000 | len | 1 / call | 1 | 96,746 | 11,348 | 96,746 | 11,348 |
| node-store | stable | 100,000 | populate | 100,000 / entry | 196 | 6,562,098,014 | 6,545,212,552 | 65,620.98 | 65,452.13 |
| node-store | stable | 100,000 | remove-batch | 32 / call | 1 | 23,611,395 | 23,525,051 | 737,856.09 | 735,157.84 |
| node-store | stable | 100,000 | remove-missing | 1 / call | 1 | 223,133 | 136,661 | 223,133 | 136,661 |
| node-store | stable | 100,000 | remove-single | 1 / call | 1 | 1,867,892 | 1,781,424 | 1,867,892 | 1,781,424 |
| node-store | stable | 100,000 | scan-after-last | 1 / call | 1 | 212,547 | 126,662 | 212,547 | 126,662 |
| node-store | stable | 100,000 | scan-after-removed | 1 / call | 1 | 520,217 | 434,570 | 520,217 | 434,570 |
| node-store | stable | 100,000 | scan-middle | 1 / call | 1 | 508,685 | 423,057 | 508,685 | 423,057 |
| node-store | stable | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 158,927,381 | 158,841,496 | 1,589.27 | 1,588.41 |
| node-store | stable | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 227,025,784 | 226,939,899 | 2,270.26 | 2,269.40 |
| node-store | stable | 100,000 | scan-prefix | 1 / call | 1 | 342,780 | 257,152 | 342,780 | 257,152 |
| node-store | stable | 100,000 | scan-zero | 1 / call | 1 | 92,787 | 7,288 | 92,787 | 7,288 |
| radix-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 7,729,792 | 7,644,370 | 77,297.92 | 76,443.70 |
| radix-map | retained | 100 | clear_step32 | 32 / entries | 1 | 2,857,619 | 2,772,197 | 89,300.59 | 86,631.16 |
| radix-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 174,994 | 90,072 | 174,994 | 90,072 |
| radix-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 174,271 | 89,349 | 174,271 | 89,349 |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 182,121 | 97,199 | 60,707 | 32,399.67 |
| radix-map | retained | 100 | corpus32_longest_prefix | 1 / calls | 1 | 187,595 | 102,289 | 187,595 | 102,289 |
| radix-map | retained | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 422,370 | 336,971 | 16,245 | 12,960.42 |
| radix-map | retained | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 397,537 | 312,138 | 19,876.85 | 15,606.90 |
| radix-map | retained | 100 | corpus32_range | 15 / auxiliary entries | 1 | 340,718 | 255,194 | 22,714.53 | 17,012.93 |
| radix-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 430,914 | 345,992 | 4,309.14 | 3,459.92 |
| radix-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 479,733 | 394,811 | 4,797.33 | 3,948.11 |
| radix-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 379,984 | 294,562 | 379,984 | 294,562 |
| radix-map | retained | 100 | first | 1 / calls | 1 | 197,342 | 112,420 | 197,342 | 112,420 |
| radix-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 268,358 | 183,436 | 8,386.19 | 5,732.38 |
| radix-map | retained | 100 | get_hit_single | 1 / calls | 1 | 175,481 | 90,559 | 175,481 | 90,559 |
| radix-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 229,702 | 144,780 | 7,178.19 | 4,524.38 |
| radix-map | retained | 100 | get_miss_single | 1 / calls | 1 | 174,273 | 89,351 | 174,273 | 89,351 |
| radix-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 377,450 | 292,028 | 377,450 | 292,028 |
| radix-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,598,909 | 1,513,487 | 49,965.91 | 47,296.47 |
| radix-map | retained | 100 | insert_new_single | 1 / calls | 1 | 386,335 | 300,913 | 386,335 | 300,913 |
| radix-map | retained | 100 | is_empty | 1 / calls | 1 | 93,233 | 8,311 | 93,233 | 8,311 |
| radix-map | retained | 100 | iter_full | 100 / entries | 1 | 504,073 | 419,151 | 5,040.73 | 4,191.51 |
| radix-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 292,593 | 207,671 | 9,143.53 | 6,489.72 |
| radix-map | retained | 100 | keys_full | 100 / entries | 1 | 453,690 | 368,768 | 4,536.90 | 3,687.68 |
| radix-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 428,673 | 343,751 | 4,286.73 | 3,437.51 |
| radix-map | retained | 100 | last | 1 / calls | 1 | 193,382 | 108,460 | 193,382 | 108,460 |
| radix-map | retained | 100 | len | 1 / calls | 1 | 93,220 | 8,298 | 93,220 | 8,298 |
| radix-map | retained | 100 | longest_prefix_hit | 1 / calls | 1 | 176,883 | 91,961 | 176,883 | 91,961 |
| radix-map | retained | 100 | longest_prefix_miss | 1 / calls | 1 | 173,849 | 88,927 | 173,849 | 88,927 |
| radix-map | retained | 100 | new_empty | 1 / calls | 1 | 245,136 | 157,829 | 245,136 | 157,829 |
| radix-map | retained | 100 | page_first32 | 32 / entries | 1 | 293,546 | 208,624 | 9,173.31 | 6,519.50 |
| radix-map | retained | 100 | page_seek75_next32 | 24 / entries | 1 | 331,370 | 246,448 | 13,807.08 | 10,268.67 |
| radix-map | retained | 100 | populate | 100 / entry | 1 | 3,387,536 | 3,301,783 | 33,875.36 | 33,017.83 |
| radix-map | retained | 100 | prefix_iter_group | 100 / entries | 1 | 597,979 | 513,057 | 5,979.79 | 5,130.57 |
| radix-map | retained | 100 | prefix_miss | 1 / calls | 1 | 212,417 | 127,495 | 212,417 | 127,495 |
| radix-map | retained | 100 | prefix_page32 | 32 / entries | 1 | 331,742 | 246,820 | 10,366.94 | 7,713.12 |
| radix-map | retained | 100 | put_existing_single | 1 / calls | 1 | 376,737 | 291,315 | 376,737 | 291,315 |
| radix-map | retained | 100 | put_new_single | 1 / calls | 1 | 385,622 | 300,200 | 385,622 | 300,200 |
| radix-map | retained | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 366,439 | 281,517 | 14,657.56 | 11,260.68 |
| radix-map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 370,254 | 285,332 | 14,810.16 | 11,413.28 |
| radix-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 389,578 | 304,156 | 389,578 | 304,156 |
| radix-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 190,589 | 105,167 | 190,589 | 105,167 |
| radix-map | retained | 100 | storage | 1 / calls | 1 | 92,300 | 7,378 | 92,300 | 7,378 |
| radix-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 379,971 | 294,549 | 379,971 | 294,549 |
| radix-map | retained | 100 | swap_new_single | 1 / calls | 1 | 387,685 | 302,263 | 387,685 | 302,263 |
| radix-map | retained | 100 | take_hit_single | 1 / calls | 1 | 392,102 | 306,680 | 392,102 | 306,680 |
| radix-map | retained | 100 | take_miss_single | 1 / calls | 1 | 174,223 | 88,801 | 174,223 | 88,801 |
| radix-map | retained | 100 | try_next_full | 100 / entries | 1 | 501,040 | 416,118 | 5,010.40 | 4,161.18 |
| radix-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 428,357 | 343,435 | 4,283.57 | 3,434.35 |
| radix-map | retained | 100 | values_full | 100 / entries | 1 | 502,591 | 417,669 | 5,025.91 | 4,176.69 |
| radix-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 478,457 | 393,535 | 4,784.57 | 3,935.35 |
| radix-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 17,837,129,285 | 17,828,757,929 | 178,371.29 | 178,287.58 |
| radix-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 10,480,408 | 10,394,986 | 327,512.75 | 324,843.31 |
| radix-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 336,565 | 251,643 | 336,565 | 251,643 |
| radix-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 255,842 | 170,920 | 255,842 | 170,920 |
| radix-map | retained | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 182,108 | 97,186 | 60,702.67 | 32,395.33 |
| radix-map | retained | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 187,641 | 102,347 | 187,641 | 102,347 |
| radix-map | retained | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 424,073 | 338,533 | 16,310.50 | 13,020.50 |
| radix-map | retained | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 395,675 | 310,249 | 19,783.75 | 15,512.45 |
| radix-map | retained | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 342,193 | 257,032 | 22,812.87 | 17,135.47 |
| radix-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 286,586,187 | 286,501,265 | 2,865.86 | 2,865.01 |
| radix-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 335,486,106 | 335,401,184 | 3,354.86 | 3,354.01 |
| radix-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 728,498 | 643,076 | 728,498 | 643,076 |
| radix-map | retained | 100,000 | first | 1 / calls | 1 | 383,682 | 298,760 | 383,682 | 298,760 |
| radix-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 4,637,863 | 4,552,941 | 144,933.22 | 142,279.41 |
| radix-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 337,043 | 252,121 | 337,043 | 252,121 |
| radix-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 359,207 | 274,285 | 11,225.22 | 8,571.41 |
| radix-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 255,835 | 170,913 | 255,835 | 170,913 |
| radix-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 724,402 | 638,980 | 724,402 | 638,980 |
| radix-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 3,626,544 | 3,541,122 | 113,329.50 | 110,660.06 |
| radix-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 757,836 | 672,414 | 757,836 | 672,414 |
| radix-map | retained | 100,000 | is_empty | 1 / calls | 1 | 93,242 | 8,320 | 93,242 | 8,320 |
| radix-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 337,285,948 | 337,201,026 | 3,372.86 | 3,372.01 |
| radix-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,559,029 | 2,474,107 | 79,969.66 | 77,315.84 |
| radix-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 286,586,265 | 286,501,343 | 2,865.86 | 2,865.01 |
| radix-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 284,486,046 | 284,401,124 | 2,844.86 | 2,844.01 |
| radix-map | retained | 100,000 | last | 1 / calls | 1 | 373,805 | 288,883 | 373,805 | 288,883 |
| radix-map | retained | 100,000 | len | 1 / calls | 1 | 93,229 | 8,307 | 93,229 | 8,307 |
| radix-map | retained | 100,000 | longest_prefix_hit | 1 / calls | 1 | 338,436 | 253,514 | 338,436 | 253,514 |
| radix-map | retained | 100,000 | longest_prefix_miss | 1 / calls | 1 | 255,415 | 170,493 | 255,415 | 170,493 |
| radix-map | retained | 100,000 | new_empty | 1 / calls | 1 | 245,187 | 157,849 | 245,187 | 157,849 |
| radix-map | retained | 100,000 | page_first32 | 32 / entries | 1 | 2,561,134 | 2,476,082 | 80,035.44 | 77,377.56 |
| radix-map | retained | 100,000 | page_seek75_next32 | 32 / entries | 1 | 3,086,441 | 3,001,389 | 96,451.28 | 93,793.41 |
| radix-map | retained | 100,000 | populate | 100,000 / entry | 196 | 11,435,137,515 | 11,418,365,303 | 114,351.38 | 114,183.65 |
| radix-map | retained | 100,000 | prefix_iter_group | 256 / entries | 1 | 13,797,337 | 13,712,415 | 53,895.85 | 53,564.12 |
| radix-map | retained | 100,000 | prefix_miss | 1 / calls | 1 | 101,347 | 16,425 | 101,347 | 16,425 |
| radix-map | retained | 100,000 | prefix_page32 | 32 / entries | 1 | 2,907,763 | 2,822,711 | 90,867.59 | 88,209.72 |
| radix-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 723,689 | 638,267 | 723,689 | 638,267 |
| radix-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 757,123 | 671,701 | 757,123 | 671,701 |
| radix-map | retained | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 3,088,289 | 3,003,367 | 96,509.03 | 93,855.22 |
| radix-map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 3,091,272 | 3,006,085 | 96,602.25 | 93,940.16 |
| radix-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 781,263 | 695,841 | 781,263 | 695,841 |
| radix-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 292,484 | 207,062 | 292,484 | 207,062 |
| radix-map | retained | 100,000 | storage | 1 / calls | 1 | 92,300 | 7,378 | 92,300 | 7,378 |
| radix-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 728,485 | 643,063 | 728,485 | 643,063 |
| radix-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 760,748 | 675,326 | 760,748 | 675,326 |
| radix-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 785,349 | 699,927 | 785,349 | 699,927 |
| radix-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 255,785 | 170,363 | 255,785 | 170,363 |
| radix-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 334,685,515 | 334,600,593 | 3,346.86 | 3,346.01 |
| radix-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 284,485,730 | 284,400,808 | 2,844.86 | 2,844.01 |
| radix-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 335,486,266 | 335,401,344 | 3,354.86 | 3,354.01 |
| radix-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 334,685,630 | 334,600,708 | 3,346.86 | 3,346.01 |
| radix-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 8,725,304 | 8,639,532 | 87,253.04 | 86,395.32 |
| radix-map | stable | 100 | clear_step32 | 32 / entries | 1 | 3,180,088 | 3,094,316 | 99,377.75 | 96,697.38 |
| radix-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 100,460 | 15,188 | 100,460 | 15,188 |
| radix-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 99,577 | 14,305 | 99,577 | 14,305 |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 184,413 | 99,269 | 61,471 | 33,089.67 |
| radix-map | stable | 100 | corpus32_longest_prefix | 1 / calls | 1 | 272,698 | 187,056 | 272,698 | 187,056 |
| radix-map | stable | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 526,087 | 440,269 | 20,234.12 | 16,933.42 |
| radix-map | stable | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 497,178 | 411,440 | 24,858.90 | 20,572 |
| radix-map | stable | 100 | corpus32_range | 15 / auxiliary entries | 1 | 438,068 | 352,466 | 29,204.53 | 23,497.73 |
| radix-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 474,709 | 389,437 | 4,747.09 | 3,894.37 |
| radix-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 553,538 | 468,266 | 5,535.38 | 4,682.66 |
| radix-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 387,997 | 302,225 | 387,997 | 302,225 |
| radix-map | stable | 100 | first | 1 / calls | 1 | 202,800 | 117,528 | 202,800 | 117,528 |
| radix-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 420,415 | 335,143 | 13,137.97 | 10,473.22 |
| radix-map | stable | 100 | get_hit_single | 1 / calls | 1 | 181,059 | 95,787 | 181,059 | 95,787 |
| radix-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 303,677 | 218,405 | 9,489.91 | 6,825.16 |
| radix-map | stable | 100 | get_miss_single | 1 / calls | 1 | 99,579 | 14,307 | 99,579 | 14,307 |
| radix-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 380,745 | 294,973 | 380,745 | 294,973 |
| radix-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 1,622,610 | 1,536,838 | 50,706.56 | 48,026.19 |
| radix-map | stable | 100 | insert_new_single | 1 / calls | 1 | 389,429 | 303,657 | 389,429 | 303,657 |
| radix-map | stable | 100 | is_empty | 1 / calls | 1 | 93,233 | 8,311 | 93,233 | 8,311 |
| radix-map | stable | 100 | iter_full | 100 / entries | 1 | 555,380 | 470,108 | 5,553.80 | 4,701.08 |
| radix-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 312,484 | 227,212 | 9,765.12 | 7,100.38 |
| radix-map | stable | 100 | keys_full | 100 / entries | 1 | 474,987 | 389,715 | 4,749.87 | 3,897.15 |
| radix-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 472,468 | 387,196 | 4,724.68 | 3,871.96 |
| radix-map | stable | 100 | last | 1 / calls | 1 | 198,840 | 113,568 | 198,840 | 113,568 |
| radix-map | stable | 100 | len | 1 / calls | 1 | 93,220 | 8,298 | 93,220 | 8,298 |
| radix-map | stable | 100 | longest_prefix_hit | 1 / calls | 1 | 182,563 | 97,291 | 182,563 | 97,291 |
| radix-map | stable | 100 | longest_prefix_miss | 1 / calls | 1 | 99,146 | 13,874 | 99,146 | 13,874 |
| radix-map | stable | 100 | new_empty | 1 / calls | 1 | 406,067 | 318,529 | 406,067 | 318,529 |
| radix-map | stable | 100 | page_first32 | 32 / entries | 1 | 313,228 | 227,945 | 9,788.38 | 7,123.28 |
| radix-map | stable | 100 | page_seek75_next32 | 24 / entries | 1 | 348,314 | 263,031 | 14,513.08 | 10,959.62 |
| radix-map | stable | 100 | populate | 100 / entry | 1 | 3,528,010 | 3,441,907 | 35,280.10 | 34,419.07 |
| radix-map | stable | 100 | prefix_iter_group | 100 / entries | 1 | 649,263 | 563,991 | 6,492.63 | 5,639.91 |
| radix-map | stable | 100 | prefix_miss | 1 / calls | 1 | 137,258 | 51,986 | 137,258 | 51,986 |
| radix-map | stable | 100 | prefix_page32 | 32 / entries | 1 | 352,847 | 267,564 | 11,026.47 | 8,361.38 |
| radix-map | stable | 100 | put_existing_single | 1 / calls | 1 | 380,023 | 294,251 | 380,023 | 294,251 |
| radix-map | stable | 100 | put_new_single | 1 / calls | 1 | 388,707 | 302,935 | 388,707 | 302,935 |
| radix-map | stable | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 383,096 | 297,824 | 15,323.84 | 11,912.96 |
| radix-map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 386,430 | 301,147 | 15,457.20 | 12,045.88 |
| radix-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 398,966 | 313,194 | 398,966 | 313,194 |
| radix-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 116,120 | 30,348 | 116,120 | 30,348 |
| radix-map | stable | 100 | storage | 1 / calls | 1 | 92,300 | 7,378 | 92,300 | 7,378 |
| radix-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 387,984 | 302,212 | 387,984 | 302,212 |
| radix-map | stable | 100 | swap_new_single | 1 / calls | 1 | 392,987 | 307,215 | 392,987 | 307,215 |
| radix-map | stable | 100 | take_hit_single | 1 / calls | 1 | 406,208 | 320,436 | 406,208 | 320,436 |
| radix-map | stable | 100 | take_miss_single | 1 / calls | 1 | 99,529 | 13,757 | 99,529 | 13,757 |
| radix-map | stable | 100 | try_next_full | 100 / entries | 1 | 552,347 | 467,075 | 5,523.47 | 4,670.75 |
| radix-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 472,152 | 386,880 | 4,721.52 | 3,868.80 |
| radix-map | stable | 100 | values_full | 100 / entries | 1 | 553,898 | 468,626 | 5,538.98 | 4,686.26 |
| radix-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 552,262 | 466,990 | 5,522.62 | 4,669.90 |
| radix-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 19,716,673,635 | 19,708,267,979 | 197,166.74 | 197,082.68 |
| radix-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 11,386,258 | 11,300,486 | 355,820.56 | 353,140.19 |
| radix-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 105,911 | 20,639 | 105,911 | 20,639 |
| radix-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 105,028 | 19,756 | 105,028 | 19,756 |
| radix-map | stable | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 184,730 | 99,500 | 61,576.67 | 33,166.67 |
| radix-map | stable | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 272,798 | 187,166 | 272,798 | 187,166 |
| radix-map | stable | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 531,197 | 445,463 | 20,430.65 | 17,133.19 |
| radix-map | stable | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 498,863 | 413,156 | 24,943.15 | 20,657.80 |
| radix-map | stable | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 439,666 | 354,182 | 29,311.07 | 23,612.13 |
| radix-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 304,312,310 | 304,227,038 | 3,043.12 | 3,042.27 |
| radix-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 383,356,659 | 383,271,387 | 3,833.57 | 3,832.71 |
| radix-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 822,174 | 736,402 | 822,174 | 736,402 |
| radix-map | stable | 100,000 | first | 1 / calls | 1 | 233,184 | 147,912 | 233,184 | 147,912 |
| radix-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 3,031,833 | 2,946,561 | 94,744.78 | 92,080.03 |
| radix-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 186,519 | 101,247 | 186,519 | 101,247 |
| radix-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 657,343 | 572,071 | 20,541.97 | 17,877.22 |
| radix-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 105,039 | 19,767 | 105,039 | 19,767 |
| radix-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 730,810 | 645,038 | 730,810 | 645,038 |
| radix-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 4,205,246 | 4,119,474 | 131,413.94 | 128,733.56 |
| radix-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 841,571 | 755,799 | 841,571 | 755,799 |
| radix-map | stable | 100,000 | is_empty | 1 / calls | 1 | 93,233 | 8,311 | 93,233 | 8,311 |
| radix-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 385,156,701 | 385,071,429 | 3,851.57 | 3,850.71 |
| radix-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,582,757 | 2,497,485 | 80,711.16 | 78,046.41 |
| radix-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 304,312,588 | 304,227,316 | 3,043.13 | 3,042.27 |
| radix-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 302,212,169 | 302,126,897 | 3,022.12 | 3,021.27 |
| radix-map | stable | 100,000 | last | 1 / calls | 1 | 222,394 | 137,122 | 222,394 | 137,122 |
| radix-map | stable | 100,000 | len | 1 / calls | 1 | 93,220 | 8,298 | 93,220 | 8,298 |
| radix-map | stable | 100,000 | longest_prefix_hit | 1 / calls | 1 | 188,027 | 102,755 | 188,027 | 102,755 |
| radix-map | stable | 100,000 | longest_prefix_miss | 1 / calls | 1 | 104,610 | 19,338 | 104,610 | 19,338 |
| radix-map | stable | 100,000 | new_empty | 1 / calls | 1 | 406,058 | 318,529 | 406,058 | 318,529 |
| radix-map | stable | 100,000 | page_first32 | 32 / entries | 1 | 2,586,060 | 2,500,658 | 80,814.38 | 78,145.56 |
| radix-map | stable | 100,000 | page_seek75_next32 | 32 / entries | 1 | 2,713,141 | 2,627,739 | 84,785.66 | 82,116.84 |
| radix-map | stable | 100,000 | populate | 100,000 / entry | 196 | 12,224,303,042 | 12,207,490,748 | 122,243.03 | 122,074.91 |
| radix-map | stable | 100,000 | prefix_iter_group | 256 / entries | 1 | 13,284,897 | 13,199,625 | 51,894.13 | 51,561.04 |
| radix-map | stable | 100,000 | prefix_miss | 1 / calls | 1 | 102,107 | 16,849 | 102,107 | 16,849 |
| radix-map | stable | 100,000 | prefix_page32 | 32 / entries | 1 | 3,010,141 | 2,924,739 | 94,066.91 | 91,398.09 |
| radix-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 730,088 | 644,316 | 730,088 | 644,316 |
| radix-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 840,849 | 755,077 | 840,849 | 755,077 |
| radix-map | stable | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 2,796,587 | 2,711,315 | 87,393.34 | 84,728.59 |
| radix-map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 2,799,735 | 2,714,333 | 87,491.72 | 84,822.91 |
| radix-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 794,906 | 709,134 | 794,906 | 709,134 |
| radix-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 140,690 | 54,918 | 140,690 | 54,918 |
| radix-map | stable | 100,000 | storage | 1 / calls | 1 | 92,300 | 7,378 | 92,300 | 7,378 |
| radix-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 822,161 | 736,389 | 822,161 | 736,389 |
| radix-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 851,249 | 765,477 | 851,249 | 765,477 |
| radix-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 806,260 | 720,488 | 806,260 | 720,488 |
| radix-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 104,989 | 19,217 | 104,989 | 19,217 |
| radix-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 382,556,268 | 382,470,996 | 3,825.56 | 3,824.71 |
| radix-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 302,211,853 | 302,126,581 | 3,022.12 | 3,021.27 |
| radix-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 383,357,019 | 383,271,747 | 3,833.57 | 3,832.72 |
| radix-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 382,556,183 | 382,470,911 | 3,825.56 | 3,824.71 |
| rtree | retained | 100 | insert-batch | 32 / call | 1 | 1,562,628 | 1,477,084 | 48,832.12 | 46,158.88 |
| rtree | retained | 100 | insert-duplicate | 1 / call | 1 | 307,223 | 221,679 | 307,223 | 221,679 |
| rtree | retained | 100 | insert-single | 1 / call | 1 | 197,246 | 111,702 | 197,246 | 111,702 |
| rtree | retained | 100 | is-empty | 1 / call | 1 | 93,226 | 8,304 | 93,226 | 8,304 |
| rtree | retained | 100 | len | 1 / call | 1 | 93,232 | 8,310 | 93,232 | 8,310 |
| rtree | retained | 100 | populate | 100 / entry | 1 | 3,003,941 | 2,918,273 | 30,039.41 | 29,182.73 |
| rtree | retained | 100 | remove-batch | 32 / call | 1 | 1,067,273 | 981,729 | 33,352.28 | 30,679.03 |
| rtree | retained | 100 | remove-budget-4096 | 1 / call | 1 | 193,941 | 108,397 | 193,941 | 108,397 |
| rtree | retained | 100 | remove-budget-65536 | 1 / call | 1 | 193,941 | 108,397 | 193,941 | 108,397 |
| rtree | retained | 100 | remove-missing | 1 / call | 1 | 96,949 | 11,405 | 96,949 | 11,405 |
| rtree | retained | 100 | remove-missing-budget-1 | 1 / call | 1 | 96,703 | 11,159 | 96,703 | 11,159 |
| rtree | retained | 100 | remove-single | 1 / call | 1 | 194,187 | 108,643 | 194,187 | 108,643 |
| rtree | retained | 100 | search-boundary | 1 / call | 1 | 104,201 | 19,279 | 104,201 | 19,279 |
| rtree | retained | 100 | search-page-node-budget | 1 / call | 1 | 98,662 | 13,740 | 98,662 | 13,740 |
| rtree | retained | 100 | search-pages-budget-1 | 100 / entry | 1 | 272,637 | 187,715 | 2,726.37 | 1,877.15 |
| rtree | retained | 100 | search-pages-budget-128 | 100 / entry | 1 | 210,938 | 126,016 | 2,109.38 | 1,260.16 |
| rtree | retained | 100 | search-pages-budget-8 | 100 / entry | 1 | 207,112 | 122,190 | 2,071.12 | 1,221.90 |
| rtree | retained | 100 | search-pages-result-1 | 100 / entry | 1 | 658,828 | 573,906 | 6,588.28 | 5,739.06 |
| rtree | retained | 100 | search-pages-result-256 | 100 / entry | 1 | 193,012 | 108,090 | 1,930.12 | 1,080.90 |
| rtree | retained | 100 | search-point-hit | 1 / call | 1 | 108,356 | 23,434 | 108,356 | 23,434 |
| rtree | retained | 100 | search-point-miss | 1 / call | 1 | 97,137 | 12,215 | 97,137 | 12,215 |
| rtree | retained | 100 | search-window | 1 / call | 1 | 137,316 | 52,394 | 137,316 | 52,394 |
| rtree | retained | 100,000 | insert-batch | 32 / call | 1 | 3,666,319 | 3,580,775 | 114,572.47 | 111,899.22 |
| rtree | retained | 100,000 | insert-duplicate | 1 / call | 1 | 1,567,985 | 1,482,441 | 1,567,985 | 1,482,441 |
| rtree | retained | 100,000 | insert-single | 1 / call | 1 | 1,189,227 | 1,103,683 | 1,189,227 | 1,103,683 |
| rtree | retained | 100,000 | is-empty | 1 / call | 1 | 93,235 | 8,313 | 93,235 | 8,313 |
| rtree | retained | 100,000 | len | 1 / call | 1 | 93,241 | 8,319 | 93,241 | 8,319 |
| rtree | retained | 100,000 | populate | 100,000 / entry | 196 | 8,948,928,315 | 8,932,180,728 | 89,489.28 | 89,321.81 |
| rtree | retained | 100,000 | remove-batch | 32 / call | 1 | 22,404,229 | 22,318,685 | 700,132.16 | 697,458.91 |
| rtree | retained | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,706,832 | 2,621,288 | 2,706,832 | 2,621,288 |
| rtree | retained | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,706,832 | 2,621,288 | 2,706,832 | 2,621,288 |
| rtree | retained | 100,000 | remove-missing | 1 / call | 1 | 177,127 | 91,583 | 177,127 | 91,583 |
| rtree | retained | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 177,106 | 91,562 | 177,106 | 91,562 |
| rtree | retained | 100,000 | remove-single | 1 / call | 1 | 2,708,978 | 2,623,434 | 2,708,978 | 2,623,434 |
| rtree | retained | 100,000 | search-boundary | 1 / call | 1 | 785,387 | 700,465 | 785,387 | 700,465 |
| rtree | retained | 100,000 | search-page-node-budget | 1 / call | 1 | 178,768 | 93,846 | 178,768 | 93,846 |
| rtree | retained | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 210,451,441 | 210,366,519 | 2,104.51 | 2,103.67 |
| rtree | retained | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 133,872,975 | 133,788,053 | 1,338.73 | 1,337.88 |
| rtree | retained | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 136,645,771 | 136,560,849 | 1,366.46 | 1,365.61 |
| rtree | retained | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 541,603,225 | 541,518,303 | 5,416.03 | 5,415.18 |
| rtree | retained | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 115,783,521 | 115,698,599 | 1,157.84 | 1,156.99 |
| rtree | retained | 100,000 | search-point-hit | 1 / call | 1 | 2,139,248 | 2,054,326 | 2,139,248 | 2,054,326 |
| rtree | retained | 100,000 | search-point-miss | 1 / call | 1 | 177,274 | 92,352 | 177,274 | 92,352 |
| rtree | retained | 100,000 | search-window | 1 / call | 1 | 975,644 | 890,722 | 975,644 | 890,722 |
| rtree | stable | 100 | insert-batch | 32 / call | 1 | 1,576,766 | 1,490,914 | 49,273.94 | 46,591.06 |
| rtree | stable | 100 | insert-duplicate | 1 / call | 1 | 469,813 | 383,933 | 469,813 | 383,933 |
| rtree | stable | 100 | insert-single | 1 / call | 1 | 358,847 | 272,967 | 358,847 | 272,967 |
| rtree | stable | 100 | is-empty | 1 / call | 1 | 93,226 | 8,304 | 93,226 | 8,304 |
| rtree | stable | 100 | len | 1 / call | 1 | 93,232 | 8,310 | 93,232 | 8,310 |
| rtree | stable | 100 | populate | 100 / entry | 1 | 3,211,825 | 3,125,816 | 32,118.25 | 31,258.16 |
| rtree | stable | 100 | remove-batch | 32 / call | 1 | 1,278,922 | 1,193,070 | 39,966.31 | 37,283.44 |
| rtree | stable | 100 | remove-budget-4096 | 1 / call | 1 | 357,180 | 271,300 | 357,180 | 271,300 |
| rtree | stable | 100 | remove-budget-65536 | 1 / call | 1 | 357,180 | 271,300 | 357,180 | 271,300 |
| rtree | stable | 100 | remove-missing | 1 / call | 1 | 98,894 | 13,014 | 98,894 | 13,014 |
| rtree | stable | 100 | remove-missing-budget-1 | 1 / call | 1 | 98,648 | 12,768 | 98,648 | 12,768 |
| rtree | stable | 100 | remove-single | 1 / call | 1 | 357,426 | 271,546 | 357,426 | 271,546 |
| rtree | stable | 100 | search-boundary | 1 / call | 1 | 187,263 | 102,005 | 187,263 | 102,005 |
| rtree | stable | 100 | search-page-node-budget | 1 / call | 1 | 100,630 | 15,372 | 100,630 | 15,372 |
| rtree | stable | 100 | search-pages-budget-1 | 100 / entry | 1 | 369,230 | 283,972 | 3,692.30 | 2,839.72 |
| rtree | stable | 100 | search-pages-budget-128 | 100 / entry | 1 | 313,704 | 228,446 | 3,137.04 | 2,284.46 |
| rtree | stable | 100 | search-pages-budget-8 | 100 / entry | 1 | 307,577 | 222,319 | 3,075.77 | 2,223.19 |
| rtree | stable | 100 | search-pages-result-1 | 100 / entry | 1 | 782,545 | 697,287 | 7,825.45 | 6,972.87 |
| rtree | stable | 100 | search-pages-result-256 | 100 / entry | 1 | 291,717 | 206,459 | 2,917.17 | 2,064.59 |
| rtree | stable | 100 | search-point-hit | 1 / call | 1 | 191,965 | 106,707 | 191,965 | 106,707 |
| rtree | stable | 100 | search-point-miss | 1 / call | 1 | 99,105 | 13,847 | 99,105 | 13,847 |
| rtree | stable | 100 | search-window | 1 / call | 1 | 223,147 | 137,759 | 223,147 | 137,759 |
| rtree | stable | 100,000 | insert-batch | 32 / call | 1 | 3,914,996 | 3,829,116 | 122,343.62 | 119,659.88 |
| rtree | stable | 100,000 | insert-duplicate | 1 / call | 1 | 1,727,911 | 1,642,000 | 1,727,911 | 1,642,000 |
| rtree | stable | 100,000 | insert-single | 1 / call | 1 | 1,193,497 | 1,107,586 | 1,193,497 | 1,107,586 |
| rtree | stable | 100,000 | is-empty | 1 / call | 1 | 93,235 | 8,313 | 93,235 | 8,313 |
| rtree | stable | 100,000 | len | 1 / call | 1 | 93,241 | 8,319 | 93,241 | 8,319 |
| rtree | stable | 100,000 | populate | 100,000 / entry | 196 | 9,174,197,446 | 9,157,380,019 | 91,741.97 | 91,573.80 |
| rtree | stable | 100,000 | remove-batch | 32 / call | 1 | 19,912,449 | 19,826,569 | 622,264.03 | 619,580.28 |
| rtree | stable | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,245,635 | 2,159,869 | 2,245,635 | 2,159,869 |
| rtree | stable | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,245,635 | 2,159,869 | 2,245,635 | 2,159,869 |
| rtree | stable | 100,000 | remove-missing | 1 / call | 1 | 99,129 | 13,218 | 99,129 | 13,218 |
| rtree | stable | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 98,832 | 13,066 | 98,832 | 13,066 |
| rtree | stable | 100,000 | remove-single | 1 / call | 1 | 2,249,156 | 2,163,245 | 2,249,156 | 2,163,245 |
| rtree | stable | 100,000 | search-boundary | 1 / call | 1 | 476,836 | 391,547 | 476,836 | 391,547 |
| rtree | stable | 100,000 | search-page-node-budget | 1 / call | 1 | 100,793 | 15,504 | 100,793 | 15,504 |
| rtree | stable | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 229,677,082 | 229,591,793 | 2,296.77 | 2,295.92 |
| rtree | stable | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 154,631,641 | 154,546,352 | 1,546.32 | 1,545.46 |
| rtree | stable | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 156,199,665 | 156,114,376 | 1,562.00 | 1,561.14 |
| rtree | stable | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 601,774,162 | 601,688,873 | 6,017.74 | 6,016.89 |
| rtree | stable | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 135,136,880 | 135,051,591 | 1,351.37 | 1,350.52 |
| rtree | stable | 100,000 | search-point-hit | 1 / call | 1 | 1,526,569 | 1,441,280 | 1,526,569 | 1,441,280 |
| rtree | stable | 100,000 | search-point-miss | 1 / call | 1 | 99,299 | 14,010 | 99,299 | 14,010 |
| rtree | stable | 100,000 | search-window | 1 / call | 1 | 590,876 | 505,732 | 590,876 | 505,732 |

## Bloom filter observations

The fixture uses 12 bits per configured item and seed 0. Each row queries 4,096 deterministic keys absent from the inserted set. An independent hash/bit model verifies the membership outputs and reported filter information. Raw 0/1 observations remain in `steps.csv` and `api.json.gz`. This is an observed rate for this fixture, not a false-positive guarantee for other distributions or an exact set size. Repeated deterministic trials are not independent random samples.

| Placement | Configured capacity | Trial | Absent probes | False positives | Observed rate |
|---|---:|---:|---:|---:|---:|
| retained | 100 | 1 | 4,096 | 12 | 0.2930% |
| retained | 100,000 | 1 | 4,096 | 26 | 0.6348% |
| stable | 100 | 1 | 4,096 | 12 | 0.2930% |
| stable | 100,000 | 1 | 4,096 | 26 | 0.6348% |

## Committed memory

Median before → after (net change) for each case. Full counters, all IC capacities and the median of each trial's maximum observed committed snapshot are in the memory CSVs. Missing counters remain unavailable.

| Collection | Placement | Size | Case | Wasm capacity bytes | Stable capacity bytes | Allocated block bytes |
|---|---|---:|---|---:|---:|---:|
| bloom-filter | retained | 100 | capacity | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | clear | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | contains_miss_batch4096 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | extend_duplicates32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | extend_new32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | info | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | insert_after_clear | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | insert_duplicate_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | is_empty_cleared | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | is_empty_populated | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 25,088 (512) |
| bloom-filter | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,712 → 24,576 (4,864) |
| bloom-filter | retained | 100 | with_config | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 25,088 (512) |
| bloom-filter | retained | 100,000 | capacity | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | clear | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | contains_miss_batch4096 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | extend_duplicates32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | extend_new32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | info | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | insert_after_clear | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | insert_duplicate_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | is_empty_cleared | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | is_empty_populated | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 226,048 (512) |
| bloom-filter | retained | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,712 → 225,536 (205,824) |
| bloom-filter | retained | 100,000 | with_config | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 226,048 (512) |
| bloom-filter | stable | 100 | capacity | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | clear | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | contains_miss_batch4096 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | extend_duplicates32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | extend_new32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | info | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | insert_after_clear | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | insert_duplicate_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | is_empty_cleared | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | is_empty_populated | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 25,088 (512) |
| bloom-filter | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 24,576 (4,864) |
| bloom-filter | stable | 100 | with_config | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 25,088 (512) |
| bloom-filter | stable | 100,000 | capacity | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | clear | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | contains_miss_batch4096 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | extend_duplicates32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | extend_new32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | info | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | insert_after_clear | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | insert_duplicate_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | is_empty_cleared | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | is_empty_populated | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 226,048 (512) |
| bloom-filter | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 225,536 (205,824) |
| bloom-filter | stable | 100,000 | with_config | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 226,048 (512) |
| cell | retained | 100 | edit_each_byte | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | get | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,200 → 19,456 (256) |
| cell | retained | 100 | replace_grow | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,456 → 19,712 (256) |
| cell | retained | 100 | replace_same_size | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | set_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,456 → 19,200 (-256) |
| cell | retained | 100 | set_grow | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,456 → 19,712 (256) |
| cell | retained | 100 | set_same_size | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | set_shrink | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100,000 | edit_each_byte | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 281,344 → 281,344 (0) |
| cell | retained | 100,000 | get | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 281,344 → 281,344 (0) |
| cell | retained | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,200 → 281,344 (262,144) |
| cell | retained | 100,000 | replace_grow | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 281,344 → 281,344 (0) |
| cell | retained | 100,000 | replace_same_size | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 281,344 → 281,344 (0) |
| cell | retained | 100,000 | set_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 281,344 → 19,200 (-262,144) |
| cell | retained | 100,000 | set_grow | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 281,344 → 281,344 (0) |
| cell | retained | 100,000 | set_same_size | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 281,344 → 281,344 (0) |
| cell | retained | 100,000 | set_shrink | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 281,344 → 281,344 (0) |
| cell | stable | 100 | edit_each_byte | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | get | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 19,456 (256) |
| cell | stable | 100 | replace_grow | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,712 (256) |
| cell | stable | 100 | replace_same_size | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | set_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,200 (-256) |
| cell | stable | 100 | set_grow | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,712 (256) |
| cell | stable | 100 | set_same_size | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | set_shrink | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100,000 | edit_each_byte | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 281,344 → 281,344 (0) |
| cell | stable | 100,000 | get | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 281,344 → 281,344 (0) |
| cell | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 281,344 (262,144) |
| cell | stable | 100,000 | replace_grow | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 281,344 → 281,344 (0) |
| cell | stable | 100,000 | replace_same_size | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 281,344 → 281,344 (0) |
| cell | stable | 100,000 | set_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 281,344 → 19,200 (-262,144) |
| cell | stable | 100,000 | set_grow | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 281,344 → 281,344 (0) |
| cell | stable | 100,000 | set_same_size | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 281,344 → 281,344 (0) |
| cell | stable | 100,000 | set_shrink | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 281,344 → 281,344 (0) |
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
| node-store | retained | 100 | contains-batch | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | contains-missing | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,512 → 32,512 (0) |
| node-store | retained | 100 | contains-single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | edit-batch | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | edit-single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | get-batch | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | get-missing | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,512 → 32,512 (0) |
| node-store | retained | 100 | get-single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | ids-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | ids-try-next | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | insert-batch | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 37,120 (3,072) |
| node-store | retained | 100 | insert-single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | is-empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-from-after-last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-from-middle | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-ids-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-try-next | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-try-next-id | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 20,224 → 34,048 (13,824) |
| node-store | retained | 100 | remove-batch | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 29,440 (-4,608) |
| node-store | retained | 100 | remove-missing | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,512 → 32,512 (0) |
| node-store | retained | 100 | remove-single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 32,512 (-1,536) |
| node-store | retained | 100 | scan-after-last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | scan-after-removed | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,512 → 32,512 (0) |
| node-store | retained | 100 | scan-middle | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | scan-pages-256 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | scan-pages-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | scan-prefix | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | scan-zero | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100,000 | contains-batch | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | contains-missing | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | retained | 100,000 | contains-single | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | edit-batch | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | edit-single | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | get-batch | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | get-missing | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | retained | 100,000 | get-single | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | ids-full | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | ids-try-next | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | insert-batch | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,019,584 (3,072) |
| node-store | retained | 100,000 | insert-single | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,018,048 (1,536) |
| node-store | retained | 100,000 | is-empty | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | iter-from-after-last | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | iter-from-middle | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | iter-full | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | iter-ids-full | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | iter-try-next | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | iter-try-next-id | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | len | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | populate | 18,153,472 → 27,590,656 (9,437,184) | 65,536 → 65,536 (0) | 20,224 → 10,016,512 (9,996,288) |
| node-store | retained | 100,000 | remove-batch | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 9,841,920 (-174,592) |
| node-store | retained | 100,000 | remove-missing | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | retained | 100,000 | remove-single | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,010,880 (-5,632) |
| node-store | retained | 100,000 | scan-after-last | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | scan-after-removed | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | retained | 100,000 | scan-middle | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | scan-pages-256 | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | scan-pages-32 | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | scan-prefix | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | scan-zero | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100 | contains-batch | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | contains-missing | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,512 → 32,512 (0) |
| node-store | stable | 100 | contains-single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | edit-batch | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | edit-single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | get-batch | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | get-missing | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,512 → 32,512 (0) |
| node-store | stable | 100 | get-single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | ids-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | ids-try-next | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | insert-batch | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 37,120 (3,072) |
| node-store | stable | 100 | insert-single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | is-empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-from-after-last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-from-middle | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-ids-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-try-next | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-try-next-id | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 20,224 → 34,048 (13,824) |
| node-store | stable | 100 | remove-batch | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 29,440 (-4,608) |
| node-store | stable | 100 | remove-missing | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,512 → 32,512 (0) |
| node-store | stable | 100 | remove-single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 32,512 (-1,536) |
| node-store | stable | 100 | scan-after-last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | scan-after-removed | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,512 → 32,512 (0) |
| node-store | stable | 100 | scan-middle | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | scan-pages-256 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | scan-pages-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | scan-prefix | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | scan-zero | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100,000 | contains-batch | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | contains-missing | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | stable | 100,000 | contains-single | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | edit-batch | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | edit-single | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | get-batch | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | get-missing | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | stable | 100,000 | get-single | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | ids-full | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | ids-try-next | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | insert-batch | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,019,584 (3,072) |
| node-store | stable | 100,000 | insert-single | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,018,048 (1,536) |
| node-store | stable | 100,000 | is-empty | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | iter-from-after-last | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | iter-from-middle | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | iter-full | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | iter-ids-full | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | iter-try-next | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | iter-try-next-id | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 10,813,440 (9,437,184) | 20,224 → 10,016,512 (9,996,288) |
| node-store | stable | 100,000 | remove-batch | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 9,841,920 (-174,592) |
| node-store | stable | 100,000 | remove-missing | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | stable | 100,000 | remove-single | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,010,880 (-5,632) |
| node-store | stable | 100,000 | scan-after-last | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | scan-after-removed | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | stable | 100,000 | scan-middle | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | scan-pages-256 | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | scan-pages-32 | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | scan-prefix | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | scan-zero | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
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
| rtree | retained | 100 | insert-batch | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 33,024 (4,096) |
| rtree | retained | 100 | insert-duplicate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 29,952 (1,024) |
| rtree | retained | 100 | insert-single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | is-empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,712 → 28,928 (9,216) |
| rtree | retained | 100 | remove-batch | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 27,904 (-1,024) |
| rtree | retained | 100 | remove-budget-4096 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | remove-budget-65536 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | remove-missing | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | remove-missing-budget-1 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | remove-single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-boundary | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-page-node-budget | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-budget-1 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-budget-128 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-budget-8 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-result-1 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-result-256 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-point-hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-point-miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-window | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100,000 | insert-batch | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,852,096 (4,096) |
| rtree | retained | 100,000 | insert-duplicate | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,512 (512) |
| rtree | retained | 100,000 | insert-single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | is-empty | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | len | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | populate | 18,153,472 → 28,639,232 (10,485,760) | 65,536 → 65,536 (0) | 19,712 → 10,848,000 (10,828,288) |
| rtree | retained | 100,000 | remove-batch | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,846,976 (-1,024) |
| rtree | retained | 100,000 | remove-budget-4096 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | remove-budget-65536 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | remove-missing | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | remove-missing-budget-1 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | remove-single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-boundary | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-page-node-budget | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-pages-budget-1 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-pages-budget-128 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-pages-budget-8 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-pages-result-1 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-pages-result-256 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-point-hit | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-point-miss | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-window | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100 | insert-batch | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 33,024 (4,096) |
| rtree | stable | 100 | insert-duplicate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 29,952 (1,024) |
| rtree | stable | 100 | insert-single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | is-empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 28,928 (9,216) |
| rtree | stable | 100 | remove-batch | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 27,904 (-1,024) |
| rtree | stable | 100 | remove-budget-4096 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | remove-budget-65536 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | remove-missing | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | remove-missing-budget-1 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | remove-single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-boundary | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-page-node-budget | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-budget-1 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-budget-128 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-budget-8 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-result-1 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-result-256 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-point-hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-point-miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-window | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100,000 | insert-batch | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,852,096 (4,096) |
| rtree | stable | 100,000 | insert-duplicate | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,512 (512) |
| rtree | stable | 100,000 | insert-single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | is-empty | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 11,862,016 (10,485,760) | 19,712 → 10,848,000 (10,828,288) |
| rtree | stable | 100,000 | remove-batch | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,846,976 (-1,024) |
| rtree | stable | 100,000 | remove-budget-4096 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | remove-budget-65536 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | remove-missing | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | remove-missing-budget-1 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | remove-single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-boundary | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-page-node-budget | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-pages-budget-1 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-pages-budget-128 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-pages-budget-8 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-pages-result-1 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-pages-result-256 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-point-hit | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-point-miss | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-window | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |

## API coverage

Method names identify the public API exercised by each timed workload. A row can cover collaborating methods; it is not an isolated timing for each method in that row. The mandatory source/catalog check passed with scope **explicit subset/custom configuration**: [coverage.json](coverage.json). The exact authoritative method classifications, case catalog and exclusions are archived in [api-coverage.json](api-coverage.json); the checker is [check-api-coverage.py](check-api-coverage.py). These inputs are hash-bound to the raw run's source manifest.

| Method | Timed case(s) |
|---|---|
| `BloomConfig::new` | bloom-filter/with_config |
| `BloomFilter::capacity` | bloom-filter/capacity |
| `BloomFilter::clear` | bloom-filter/clear |
| `BloomFilter::contains` | bloom-filter/contains_hit_batch32, bloom-filter/contains_hit_single, bloom-filter/contains_miss_batch32, bloom-filter/contains_miss_batch4096, bloom-filter/contains_miss_single |
| `BloomFilter::extend` | bloom-filter/extend_duplicates32, bloom-filter/extend_new32 |
| `BloomFilter::info` | bloom-filter/info |
| `BloomFilter::insert` | bloom-filter/insert_after_clear, bloom-filter/insert_duplicate_single, bloom-filter/insert_new_single |
| `BloomFilter::is_empty` | bloom-filter/is_empty_cleared, bloom-filter/is_empty_populated |
| `BloomFilter::new` | bloom-filter/new_empty |
| `BloomFilter::with_config` | bloom-filter/with_config |
| `Cell::edit` | cell/edit_each_byte |
| `Cell::get` | cell/get |
| `Cell::replace` | cell/replace_grow, cell/replace_same_size |
| `Cell::set` | cell/set_empty, cell/set_grow, cell/set_same_size, cell/set_shrink |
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
| `Iterator::collect` | map/collect_seek75_page32 |
| `Iterator::next` | map/iter_from_seek75_page32, map/iter_full, map/iter_prefix32, map/iter_rev_from_seek75_page32, map/iter_rev_full, map/iter_rev_prefix32, map/keys_full, map/keys_prefix32, map/keys_rev_full, map/keys_rev_prefix32, map/values_full, map/values_prefix32 |
| `Iterator::try_fold` | deque/iter_try_fold_full, map/try_fold_full, map/try_fold_prefix32 |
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
| `MapKeys::next` | map/keys_full, map/keys_prefix32 |
| `MapKeys::try_next` | map/keys_try_next_seek75_page32 |
| `MapReverseCursor::keys` | map/reverse_cursor_keys_seek75_page32 |
| `MapReverseCursor::next` | map/iter_rev_from_seek75_page32, map/iter_rev_full, map/iter_rev_prefix32 |
| `MapReverseCursor::try_next` | map/reverse_try_next_seek75_page32 |
| `MapReverseCursor::try_next_key` | map/reverse_try_next_key_seek75_page32 |
| `MapReverseCursor::values` | map/reverse_cursor_values_seek75_page32, map/reverse_values_try_next_seek75_page32 |
| `MapReverseKeys::next` | map/keys_rev_full, map/keys_rev_prefix32 |
| `MapReverseKeys::try_next` | map/reverse_keys_try_next_seek75_page32 |
| `MapValues::next` | map/values_full, map/values_prefix32 |
| `MapValues::try_next` | map/reverse_values_try_next_seek75_page32, map/values_try_next_seek75_page32 |
| `NodeIds::next` | node-store/ids-full |
| `NodeIds::try_next` | node-store/ids-try-next |
| `NodeIter::ids` | node-store/iter-ids-full |
| `NodeIter::next` | node-store/iter-full |
| `NodeIter::try_next` | node-store/iter-try-next |
| `NodeIter::try_next_id` | node-store/iter-try-next-id |
| `NodeStore::contains` | node-store/contains-batch, node-store/contains-missing, node-store/contains-single |
| `NodeStore::edit` | node-store/edit-batch, node-store/edit-single |
| `NodeStore::get` | node-store/get-batch, node-store/get-missing, node-store/get-single |
| `NodeStore::ids` | node-store/ids-full |
| `NodeStore::insert` | node-store/insert-batch, node-store/insert-single |
| `NodeStore::is_empty` | node-store/is-empty |
| `NodeStore::iter` | node-store/iter-full |
| `NodeStore::iter_from` | node-store/iter-from-after-last, node-store/iter-from-middle |
| `NodeStore::len` | node-store/len |
| `NodeStore::remove` | node-store/remove-batch, node-store/remove-missing, node-store/remove-single |
| `NodeStore::scan` | node-store/scan-after-last, node-store/scan-after-removed, node-store/scan-middle, node-store/scan-pages-256, node-store/scan-pages-32, node-store/scan-prefix, node-store/scan-zero |
| `RTree::insert` | rtree/insert-batch, rtree/insert-duplicate, rtree/insert-single |
| `RTree::is_empty` | rtree/is-empty |
| `RTree::len` | rtree/len |
| `RTree::remove` | rtree/remove-batch, rtree/remove-missing, rtree/remove-single |
| `RTree::remove_with_budget` | rtree/remove-budget-4096, rtree/remove-budget-65536, rtree/remove-missing-budget-1 |
| `RTree::search_page` | rtree/search-boundary, rtree/search-page-node-budget, rtree/search-pages-budget-1, rtree/search-pages-budget-128, rtree/search-pages-budget-8, rtree/search-pages-result-1, rtree/search-pages-result-256, rtree/search-point-hit, rtree/search-point-miss, rtree/search-window |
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
| `SequenceIter::next` | deque/iter_all_false, deque/iter_all_true, deque/iter_any_hit, deque/iter_any_miss, deque/iter_find_middle, deque/iter_find_miss, deque/iter_from_end, deque/iter_from_middle32, deque/iter_full, deque/iter_prefix32, deque/iter_try_fold_full |
| `SequenceIter::read_page` | deque/iter_read_page32 |
| `SequenceIter::remaining` | deque/iter_read_page32, deque/iter_remaining |
| `SequenceIter::size_hint` | deque/iter_size_hint |
| `SequenceIter::try_next` | deque/iter_try_next32 |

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
- Archived raw-file SHA-256: `df4f8b0d85b54e508913266d6a196dde33991165f57e8cac033a477ee9fa5a1c` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [bloom-filter-retained](artifacts/bloom-filter-retained.wasm) | 1,032,917 | `47fd9bd04635a9c05e509a89c4797f6a2d5bbcd0116c9c9b3d5bc81a934dae9a` |
| [bloom-filter-stable](artifacts/bloom-filter-stable.wasm) | 1,032,970 | `dbfcf6c40b3655411f4559c0911db0fef89bb19700d0e73d10b462e1a23a37ec` |
| [cell-retained](artifacts/cell-retained.wasm) | 986,529 | `0bc3b4c5fea1b9bcb109187e8e5dd37fcde041b61e7e22ca84c8c3243584609e` |
| [cell-stable](artifacts/cell-stable.wasm) | 986,574 | `b140369386bacfaf870c26bf7c2f5acecbac9c87819ce7eec4981ebe5066d62b` |
| [deque-retained](artifacts/deque-retained.wasm) | 1,033,801 | `b924f0db3e430a49d68a4e3cb9e47ee77e708fbc339b03bcee1dc32fe32c0fa5` |
| [deque-stable](artifacts/deque-stable.wasm) | 1,033,846 | `9e0eecaf5daa524274437b72f05529be90040a0ea93843a971913dee95423095` |
| [hash-map-retained](artifacts/hash-map-retained.wasm) | 1,090,586 | `c000b8322d61304d998fe0176c1db0bdd6f4bcd98b16cfc404fa3e80874c4d23` |
| [hash-map-stable](artifacts/hash-map-stable.wasm) | 1,090,639 | `a1cf383980fa7ceddcaef727416011e7f10ca5c3e86f8361d824c5f572467e92` |
| [map-retained](artifacts/map-retained.wasm) | 1,252,056 | `66c572e0c1b924652850350a7dc4faebd758ba92079842b25c43eef77fba43bb` |
| [map-stable](artifacts/map-stable.wasm) | 1,251,060 | `293fa06cd14250a89c63f5534fc6bfe2b6b4233d2d941673edb706770dfd9913` |
| [node-store-retained](artifacts/node-store-retained.wasm) | 1,085,227 | `6e7c569845a338e65e8ed3b7bb6b5e475cc1a372d283e004d976d6a4c28fe4e1` |
| [node-store-stable](artifacts/node-store-stable.wasm) | 1,085,282 | `274537ed5c5b0d21efbbecfaeb3701c0575b52ae4a7f54b2a6be18d79c60f88f` |
| [radix-map-retained](artifacts/radix-map-retained.wasm) | 1,087,363 | `032d6176900e5030067e1f7bb3962fa4bc5a5d46582bcfd33192cdab146a061d` |
| [radix-map-stable](artifacts/radix-map-stable.wasm) | 1,087,416 | `185c58b4b4db88b8ef4b750cf38ff1f90c54146537ebed4b38928936fd634ebc` |
| [rtree-retained](artifacts/rtree-retained.wasm) | 1,013,402 | `77a38849f66a83106861c2b903a7928ace48de02c051dafdc6d00983e4dfc69e` |
| [rtree-stable](artifacts/rtree-stable.wasm) | 1,013,426 | `a207977405a5e0ee49dd8b9e2936141ee79df6d6d72942dbd9058cc6257387b3` |
