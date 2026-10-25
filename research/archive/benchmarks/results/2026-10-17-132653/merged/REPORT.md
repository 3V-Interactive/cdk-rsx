# cdk-rsx collection API benchmark — 2026-10-17 13:30:57 UTC

Focused configuration (complete for the selected cases): 2,940 cases, 2,940 verified samples, 10,634 measured canister messages; 1 trial(s) per case. Sizes: 100, 10,000, 100,000. Placements: retained, stable.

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
| append-log | retained | 100 | append_batch32 | 32 / entry | 1 | 323,832 | 238,320 | 10,119.75 | 7,447.50 |
| append-log | retained | 100 | append_single | 1 / entry | 1 | 178,818 | 93,306 | 178,818 | 93,306 |
| append-log | retained | 100 | first_position | 1 / call | 1 | 93,379 | 9,027 | 93,379 | 9,027 |
| append-log | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 170,061 | 85,709 | 5,314.41 | 2,678.41 |
| append-log | retained | 100 | get_hit_single | 1 / entry | 1 | 95,302 | 10,950 | 95,302 | 10,950 |
| append-log | retained | 100 | get_miss_single | 1 / entry | 1 | 93,607 | 9,255 | 93,607 | 9,255 |
| append-log | retained | 100 | is_empty | 1 / call | 1 | 93,261 | 8,909 | 93,261 | 8,909 |
| append-log | retained | 100 | iter_all_false | 51 / entry | 1 | 108,241 | 23,889 | 2,122.37 | 468.41 |
| append-log | retained | 100 | iter_all_true | 100 / entry | 1 | 118,117 | 33,765 | 1,181.17 | 337.65 |
| append-log | retained | 100 | iter_any_hit | 51 / entry | 1 | 108,234 | 23,882 | 2,122.24 | 468.27 |
| append-log | retained | 100 | iter_any_miss | 100 / entry | 1 | 118,110 | 33,758 | 1,181.10 | 337.58 |
| append-log | retained | 100 | iter_find_middle | 51 / entry | 1 | 108,263 | 23,911 | 2,122.80 | 468.84 |
| append-log | retained | 100 | iter_find_miss | 100 / entry | 1 | 118,139 | 33,787 | 1,181.39 | 337.87 |
| append-log | retained | 100 | iter_from_end | 1 / call | 1 | 94,208 | 9,856 | 94,208 | 9,856 |
| append-log | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 103,144 | 18,792 | 3,223.25 | 587.25 |
| append-log | retained | 100 | iter_full | 100 / entry | 1 | 116,544 | 32,192 | 1,165.44 | 321.92 |
| append-log | retained | 100 | iter_prefix32 | 32 / entry | 1 | 102,758 | 18,406 | 3,211.19 | 575.19 |
| append-log | retained | 100 | iter_read_page32 | 32 / entry | 1 | 100,126 | 15,774 | 3,128.94 | 492.94 |
| append-log | retained | 100 | iter_remaining | 1 / call | 1 | 95,090 | 10,738 | 95,090 | 10,738 |
| append-log | retained | 100 | iter_size_hint | 1 / call | 1 | 94,805 | 10,453 | 94,805 | 10,453 |
| append-log | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 116,104 | 31,752 | 1,161.04 | 317.52 |
| append-log | retained | 100 | iter_try_next32 | 32 / entry | 1 | 102,503 | 18,151 | 3,203.22 | 567.22 |
| append-log | retained | 100 | len | 1 / call | 1 | 93,270 | 8,918 | 93,270 | 8,918 |
| append-log | retained | 100 | next_position | 1 / call | 1 | 93,379 | 9,027 | 93,379 | 9,027 |
| append-log | retained | 100 | populate | 100 / entry | 1 | 659,405 | 574,013 | 6,594.05 | 5,740.13 |
| append-log | retained | 100 | prune_before_budget256 | 100 / entry | 1 | 216,082 | 130,570 | 2,160.82 | 1,305.70 |
| append-log | retained | 100 | prune_before_budget32 | 32 / entry | 1 | 188,304 | 102,792 | 5,884.50 | 3,212.25 |
| append-log | retained | 100 | prune_before_noop | 1 / call | 1 | 95,173 | 9,661 | 95,173 | 9,661 |
| append-log | retained | 100 | prune_before_single | 1 / entry | 1 | 178,444 | 92,932 | 178,444 | 92,932 |
| append-log | retained | 100 | read_page_end | 1 / call | 1 | 92,982 | 8,630 | 92,982 | 8,630 |
| append-log | retained | 100 | read_page_middle32 | 32 / entry | 1 | 99,759 | 15,407 | 3,117.47 | 481.47 |
| append-log | retained | 100 | read_page_tail32 | 8 / entry | 1 | 96,523 | 12,171 | 12,065.38 | 1,521.38 |
| append-log | retained | 10,000 | append_batch32 | 32 / entry | 1 | 485,119 | 399,607 | 15,159.97 | 12,487.72 |
| append-log | retained | 10,000 | append_single | 1 / entry | 1 | 348,848 | 263,336 | 348,848 | 263,336 |
| append-log | retained | 10,000 | first_position | 1 / call | 1 | 93,375 | 9,036 | 93,375 | 9,036 |
| append-log | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 345,241 | 261,003 | 10,788.78 | 8,156.34 |
| append-log | retained | 10,000 | get_hit_single | 1 / entry | 1 | 175,660 | 91,321 | 175,660 | 91,321 |
| append-log | retained | 10,000 | get_miss_single | 1 / entry | 1 | 93,603 | 9,264 | 93,603 | 9,264 |
| append-log | retained | 10,000 | is_empty | 1 / call | 1 | 93,377 | 9,038 | 93,377 | 9,038 |
| append-log | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 1,246,397 | 1,162,058 | 249.23 | 232.37 |
| append-log | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 2,395,519 | 2,311,180 | 239.55 | 231.12 |
| append-log | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 1,246,390 | 1,162,051 | 249.23 | 232.36 |
| append-log | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 2,395,512 | 2,311,173 | 239.55 | 231.12 |
| append-log | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 1,246,430 | 1,162,067 | 249.24 | 232.37 |
| append-log | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 2,395,552 | 2,311,189 | 239.56 | 231.12 |
| append-log | retained | 10,000 | iter_from_end | 1 / call | 1 | 94,204 | 9,865 | 94,204 | 9,865 |
| append-log | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 183,595 | 99,256 | 5,737.34 | 3,101.75 |
| append-log | retained | 10,000 | iter_full | 10,000 / entry | 1 | 2,314,742 | 2,230,403 | 231.47 | 223.04 |
| append-log | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 102,754 | 18,415 | 3,211.06 | 575.47 |
| append-log | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 180,474 | 96,236 | 5,639.81 | 3,007.38 |
| append-log | retained | 10,000 | iter_remaining | 1 / call | 1 | 175,448 | 91,109 | 175,448 | 91,109 |
| append-log | retained | 10,000 | iter_size_hint | 1 / call | 1 | 175,163 | 90,824 | 175,163 | 90,824 |
| append-log | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 2,195,506 | 2,111,167 | 219.55 | 211.12 |
| append-log | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 182,954 | 98,615 | 5,717.31 | 3,081.72 |
| append-log | retained | 10,000 | len | 1 / call | 1 | 93,386 | 9,047 | 93,386 | 9,047 |
| append-log | retained | 10,000 | next_position | 1 / call | 1 | 93,375 | 9,036 | 93,375 | 9,036 |
| append-log | retained | 10,000 | populate | 10,000 / entry | 20 | 52,636,288 | 50,928,570 | 5,263.63 | 5,092.86 |
| append-log | retained | 10,000 | prune_before_budget256 | 256 / entry | 1 | 270,371 | 184,859 | 1,056.14 | 722.11 |
| append-log | retained | 10,000 | prune_before_budget32 | 32 / entry | 1 | 191,264 | 105,752 | 5,977 | 3,304.75 |
| append-log | retained | 10,000 | prune_before_noop | 1 / call | 1 | 95,173 | 9,661 | 95,173 | 9,661 |
| append-log | retained | 10,000 | prune_before_single | 1 / entry | 1 | 178,444 | 92,932 | 178,444 | 92,932 |
| append-log | retained | 10,000 | read_page_end | 1 / call | 1 | 92,978 | 8,639 | 92,978 | 8,639 |
| append-log | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 180,107 | 95,869 | 5,628.34 | 2,995.91 |
| append-log | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 176,519 | 92,180 | 22,064.88 | 11,522.50 |
| append-log | retained | 100,000 | append_batch32 | 32 / entry | 1 | 645,519 | 560,007 | 20,172.47 | 17,500.22 |
| append-log | retained | 100,000 | append_single | 1 / entry | 1 | 338,818 | 253,306 | 338,818 | 253,306 |
| append-log | retained | 100,000 | first_position | 1 / call | 1 | 93,375 | 9,036 | 93,375 | 9,036 |
| append-log | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,396,101 | 1,311,863 | 43,628.16 | 40,995.72 |
| append-log | retained | 100,000 | get_hit_single | 1 / entry | 1 | 256,022 | 171,683 | 256,022 | 171,683 |
| append-log | retained | 100,000 | get_miss_single | 1 / entry | 1 | 93,603 | 9,264 | 93,603 | 9,264 |
| append-log | retained | 100,000 | is_empty | 1 / call | 1 | 93,377 | 9,038 | 93,377 | 9,038 |
| append-log | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 11,352,920 | 11,268,581 | 227.05 | 225.37 |
| append-log | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 22,687,443 | 22,603,104 | 226.87 | 226.03 |
| append-log | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 11,352,913 | 11,268,574 | 227.05 | 225.37 |
| append-log | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 22,687,436 | 22,603,097 | 226.87 | 226.03 |
| append-log | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 11,352,953 | 11,268,590 | 227.05 | 225.37 |
| append-log | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 22,687,476 | 22,603,113 | 226.87 | 226.03 |
| append-log | retained | 100,000 | iter_from_end | 1 / call | 1 | 94,204 | 9,865 | 94,204 | 9,865 |
| append-log | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 263,436 | 179,097 | 8,232.38 | 5,596.78 |
| append-log | retained | 100,000 | iter_full | 100,000 / entry | 1 | 21,886,666 | 21,802,327 | 218.87 | 218.02 |
| append-log | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 102,754 | 18,415 | 3,211.06 | 575.47 |
| append-log | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 260,394 | 176,156 | 8,137.31 | 5,504.88 |
| append-log | retained | 100,000 | iter_remaining | 1 / call | 1 | 255,810 | 171,471 | 255,810 | 171,471 |
| append-log | retained | 100,000 | iter_size_hint | 1 / call | 1 | 255,525 | 171,186 | 255,525 | 171,186 |
| append-log | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 20,687,430 | 20,603,091 | 206.87 | 206.03 |
| append-log | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 262,795 | 178,456 | 8,212.34 | 5,576.75 |
| append-log | retained | 100,000 | len | 1 / call | 1 | 93,386 | 9,047 | 93,386 | 9,047 |
| append-log | retained | 100,000 | next_position | 1 / call | 1 | 93,375 | 9,036 | 93,375 | 9,036 |
| append-log | retained | 100,000 | populate | 100,000 / entry | 196 | 556,454,872 | 539,719,570 | 5,564.55 | 5,397.20 |
| append-log | retained | 100,000 | prune_before_budget256 | 256 / entry | 1 | 353,747 | 268,235 | 1,381.82 | 1,047.79 |
| append-log | retained | 100,000 | prune_before_budget32 | 32 / entry | 1 | 271,686 | 186,174 | 8,490.19 | 5,817.94 |
| append-log | retained | 100,000 | prune_before_noop | 1 / call | 1 | 95,173 | 9,661 | 95,173 | 9,661 |
| append-log | retained | 100,000 | prune_before_single | 1 / entry | 1 | 178,444 | 92,932 | 178,444 | 92,932 |
| append-log | retained | 100,000 | read_page_end | 1 / call | 1 | 92,978 | 8,639 | 92,978 | 8,639 |
| append-log | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 260,027 | 175,789 | 8,125.84 | 5,493.41 |
| append-log | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 176,519 | 92,180 | 22,064.88 | 11,522.50 |
| append-log | stable | 100 | append_batch32 | 32 / entry | 1 | 478,960 | 393,112 | 14,967.50 | 12,284.75 |
| append-log | stable | 100 | append_single | 1 / entry | 1 | 339,581 | 253,847 | 339,581 | 253,847 |
| append-log | stable | 100 | first_position | 1 / call | 1 | 94,156 | 9,582 | 94,156 | 9,582 |
| append-log | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 249,708 | 164,995 | 7,803.38 | 5,156.09 |
| append-log | stable | 100 | get_hit_single | 1 / entry | 1 | 176,006 | 91,432 | 176,006 | 91,432 |
| append-log | stable | 100 | get_miss_single | 1 / entry | 1 | 94,384 | 9,810 | 94,384 | 9,810 |
| append-log | stable | 100 | is_empty | 1 / call | 1 | 94,149 | 9,575 | 94,149 | 9,575 |
| append-log | stable | 100 | iter_all_false | 51 / entry | 1 | 188,494 | 103,920 | 3,695.96 | 2,037.65 |
| append-log | stable | 100 | iter_all_true | 100 / entry | 1 | 198,194 | 113,620 | 1,981.94 | 1,136.20 |
| append-log | stable | 100 | iter_any_hit | 51 / entry | 1 | 188,487 | 103,913 | 3,695.82 | 2,037.51 |
| append-log | stable | 100 | iter_any_miss | 100 / entry | 1 | 198,187 | 113,613 | 1,981.87 | 1,136.13 |
| append-log | stable | 100 | iter_find_middle | 51 / entry | 1 | 188,508 | 103,925 | 3,696.24 | 2,037.75 |
| append-log | stable | 100 | iter_find_miss | 100 / entry | 1 | 198,208 | 113,625 | 1,982.08 | 1,136.25 |
| append-log | stable | 100 | iter_from_end | 1 / call | 1 | 175,122 | 90,434 | 175,122 | 90,434 |
| append-log | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 183,710 | 99,022 | 5,740.94 | 3,094.44 |
| append-log | stable | 100 | iter_full | 100 / entry | 1 | 196,846 | 112,158 | 1,968.46 | 1,121.58 |
| append-log | stable | 100 | iter_prefix32 | 32 / entry | 1 | 183,412 | 98,724 | 5,731.62 | 3,085.12 |
| append-log | stable | 100 | iter_read_page32 | 32 / entry | 1 | 182,830 | 98,142 | 5,713.44 | 3,066.94 |
| append-log | stable | 100 | iter_remaining | 1 / call | 1 | 175,691 | 91,117 | 175,691 | 91,117 |
| append-log | stable | 100 | iter_size_hint | 1 / call | 1 | 175,631 | 90,943 | 175,631 | 90,943 |
| append-log | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 196,181 | 111,607 | 1,961.81 | 1,116.07 |
| append-log | stable | 100 | iter_try_next32 | 32 / entry | 1 | 183,069 | 98,381 | 5,720.91 | 3,074.41 |
| append-log | stable | 100 | len | 1 / call | 1 | 94,158 | 9,584 | 94,158 | 9,584 |
| append-log | stable | 100 | next_position | 1 / call | 1 | 94,156 | 9,582 | 94,156 | 9,582 |
| append-log | stable | 100 | populate | 100 / entry | 1 | 794,566 | 708,838 | 7,945.66 | 7,088.38 |
| append-log | stable | 100 | prune_before_budget256 | 100 / entry | 1 | 373,361 | 287,627 | 3,733.61 | 2,876.27 |
| append-log | stable | 100 | prune_before_budget32 | 32 / entry | 1 | 348,125 | 262,391 | 10,878.91 | 8,199.72 |
| append-log | stable | 100 | prune_before_noop | 1 / call | 1 | 96,117 | 10,383 | 96,117 | 10,383 |
| append-log | stable | 100 | prune_before_single | 1 / entry | 1 | 339,207 | 253,473 | 339,207 | 253,473 |
| append-log | stable | 100 | read_page_end | 1 / call | 1 | 93,984 | 9,296 | 93,984 | 9,296 |
| append-log | stable | 100 | read_page_middle32 | 32 / entry | 1 | 182,463 | 97,775 | 5,701.97 | 3,055.47 |
| append-log | stable | 100 | read_page_tail32 | 8 / entry | 1 | 177,367 | 92,692 | 22,170.88 | 11,586.50 |
| append-log | stable | 10,000 | append_batch32 | 32 / entry | 1 | 640,020 | 554,172 | 20,000.62 | 17,317.88 |
| append-log | stable | 10,000 | append_single | 1 / entry | 1 | 508,638 | 422,790 | 508,638 | 422,790 |
| append-log | stable | 10,000 | first_position | 1 / call | 1 | 94,377 | 9,702 | 94,377 | 9,702 |
| append-log | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 342,165 | 257,591 | 10,692.66 | 8,049.72 |
| append-log | stable | 10,000 | get_hit_single | 1 / entry | 1 | 176,501 | 91,826 | 176,501 | 91,826 |
| append-log | stable | 10,000 | get_miss_single | 1 / entry | 1 | 94,605 | 9,930 | 94,605 | 9,930 |
| append-log | stable | 10,000 | is_empty | 1 / call | 1 | 94,379 | 9,704 | 94,379 | 9,704 |
| append-log | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 1,299,767 | 1,215,092 | 259.90 | 242.97 |
| append-log | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 2,341,433 | 2,256,758 | 234.14 | 225.68 |
| append-log | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 1,299,760 | 1,215,085 | 259.90 | 242.97 |
| append-log | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 2,341,426 | 2,256,751 | 234.14 | 225.68 |
| append-log | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 1,299,575 | 1,214,990 | 259.86 | 242.95 |
| append-log | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 2,341,241 | 2,256,656 | 234.12 | 225.67 |
| append-log | stable | 10,000 | iter_from_end | 1 / call | 1 | 175,118 | 90,443 | 175,118 | 90,443 |
| append-log | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 264,069 | 179,394 | 8,252.16 | 5,606.06 |
| append-log | stable | 10,000 | iter_full | 10,000 / entry | 1 | 2,260,660 | 2,175,985 | 226.07 | 217.60 |
| append-log | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 183,408 | 98,733 | 5,731.50 | 3,085.41 |
| append-log | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 262,450 | 177,876 | 8,201.56 | 5,558.62 |
| append-log | stable | 10,000 | iter_remaining | 1 / call | 1 | 176,186 | 91,511 | 176,186 | 91,511 |
| append-log | stable | 10,000 | iter_size_hint | 1 / call | 1 | 175,901 | 91,226 | 175,901 | 91,226 |
| append-log | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 2,141,420 | 2,056,745 | 214.14 | 205.67 |
| append-log | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 263,428 | 178,753 | 8,232.12 | 5,586.03 |
| append-log | stable | 10,000 | len | 1 / call | 1 | 94,388 | 9,713 | 94,388 | 9,713 |
| append-log | stable | 10,000 | next_position | 1 / call | 1 | 94,377 | 9,702 | 94,377 | 9,702 |
| append-log | stable | 10,000 | populate | 10,000 / entry | 20 | 52,743,250 | 51,028,472 | 5,274.32 | 5,102.85 |
| append-log | stable | 10,000 | prune_before_budget256 | 256 / entry | 1 | 423,253 | 337,405 | 1,653.33 | 1,317.99 |
| append-log | stable | 10,000 | prune_before_budget32 | 32 / entry | 1 | 350,810 | 264,962 | 10,962.81 | 8,280.06 |
| append-log | stable | 10,000 | prune_before_noop | 1 / call | 1 | 96,342 | 10,494 | 96,342 | 10,494 |
| append-log | stable | 10,000 | prune_before_single | 1 / entry | 1 | 339,432 | 253,584 | 339,432 | 253,584 |
| append-log | stable | 10,000 | read_page_end | 1 / call | 1 | 93,980 | 9,305 | 93,980 | 9,305 |
| append-log | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 262,083 | 177,509 | 8,190.09 | 5,547.16 |
| append-log | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 177,478 | 92,917 | 22,184.75 | 11,614.62 |
| append-log | stable | 100,000 | append_batch32 | 32 / entry | 1 | 640,332 | 554,484 | 20,010.38 | 17,327.62 |
| append-log | stable | 100,000 | append_single | 1 / entry | 1 | 419,806 | 333,958 | 419,806 | 333,958 |
| append-log | stable | 100,000 | first_position | 1 / call | 1 | 94,377 | 9,702 | 94,377 | 9,702 |
| append-log | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 910,385 | 825,811 | 28,449.53 | 25,806.59 |
| append-log | stable | 100,000 | get_hit_single | 1 / entry | 1 | 256,775 | 172,100 | 256,775 | 172,100 |
| append-log | stable | 100,000 | get_miss_single | 1 / entry | 1 | 94,605 | 9,930 | 94,605 | 9,930 |
| append-log | stable | 100,000 | is_empty | 1 / call | 1 | 94,379 | 9,704 | 94,379 | 9,704 |
| append-log | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 11,158,658 | 11,073,983 | 223.17 | 221.48 |
| append-log | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 22,138,269 | 22,053,594 | 221.38 | 220.54 |
| append-log | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 11,158,651 | 11,073,976 | 223.17 | 221.48 |
| append-log | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 22,138,262 | 22,053,587 | 221.38 | 220.54 |
| append-log | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 11,158,466 | 11,073,881 | 223.16 | 221.47 |
| append-log | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 22,138,077 | 22,053,492 | 221.38 | 220.53 |
| append-log | stable | 100,000 | iter_from_end | 1 / call | 1 | 175,118 | 90,443 | 175,118 | 90,443 |
| append-log | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 263,910 | 179,235 | 8,247.19 | 5,601.09 |
| append-log | stable | 100,000 | iter_full | 100,000 / entry | 1 | 21,337,496 | 21,252,821 | 213.37 | 212.53 |
| append-log | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 183,408 | 98,733 | 5,731.50 | 3,085.41 |
| append-log | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 262,251 | 177,677 | 8,195.34 | 5,552.41 |
| append-log | stable | 100,000 | iter_remaining | 1 / call | 1 | 256,460 | 171,785 | 256,460 | 171,785 |
| append-log | stable | 100,000 | iter_size_hint | 1 / call | 1 | 256,175 | 171,500 | 256,175 | 171,500 |
| append-log | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 20,138,256 | 20,053,581 | 201.38 | 200.54 |
| append-log | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 263,269 | 178,594 | 8,227.16 | 5,581.06 |
| append-log | stable | 100,000 | len | 1 / call | 1 | 94,388 | 9,713 | 94,388 | 9,713 |
| append-log | stable | 100,000 | next_position | 1 / call | 1 | 94,377 | 9,702 | 94,377 | 9,702 |
| append-log | stable | 100,000 | populate | 100,000 / entry | 196 | 565,568,699 | 548,763,681 | 5,655.69 | 5,487.64 |
| append-log | stable | 100,000 | prune_before_budget256 | 256 / entry | 1 | 505,925 | 420,077 | 1,976.27 | 1,640.93 |
| append-log | stable | 100,000 | prune_before_budget32 | 32 / entry | 1 | 431,144 | 345,296 | 13,473.25 | 10,790.50 |
| append-log | stable | 100,000 | prune_before_noop | 1 / call | 1 | 96,342 | 10,494 | 96,342 | 10,494 |
| append-log | stable | 100,000 | prune_before_single | 1 / entry | 1 | 339,432 | 253,584 | 339,432 | 253,584 |
| append-log | stable | 100,000 | read_page_end | 1 / call | 1 | 93,980 | 9,305 | 93,980 | 9,305 |
| append-log | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 261,884 | 177,310 | 8,183.88 | 5,540.94 |
| append-log | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 177,478 | 92,917 | 22,184.75 | 11,614.62 |
| blob | retained | 100 | append_byte | 1 / byte | 1 | 182,529 | 97,130 | 182,529 | 97,130 |
| blob | retained | 100 | append_chunk16000 | 16,000 / byte | 1 | 391,853 | 306,189 | 24.49 | 19.14 |
| blob | retained | 100 | append_empty | 1 / call | 1 | 93,485 | 8,449 | 93,485 | 8,449 |
| blob | retained | 100 | builder_stats | 1 / call | 1 | 92,577 | 8,544 | 92,577 | 8,544 |
| blob | retained | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 117,128 | 32,614 | 1,171.28 | 326.14 |
| blob | retained | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 105,224 | 20,710 | 1,052.24 | 207.10 |
| blob | retained | 100 | cursor_prefix64 | 64 / byte | 1 | 100,972 | 16,576 | 1,577.69 | 259 |
| blob | retained | 100 | cursor_seek_eof | 1 / call | 1 | 94,607 | 10,319 | 94,607 | 10,319 |
| blob | retained | 100 | cursor_seek_middle128 | 50 / byte | 1 | 101,692 | 17,285 | 2,033.84 | 345.70 |
| blob | retained | 100 | cursor_seek_past_eof | 1 / call | 1 | 93,446 | 9,158 | 93,446 | 9,158 |
| blob | retained | 100 | finish | 1 / call | 1 | 174,909 | 89,873 | 174,909 | 89,873 |
| blob | retained | 100 | finish_idempotent | 1 / call | 1 | 93,449 | 8,413 | 93,449 | 8,413 |
| blob | retained | 100 | is_empty | 1 / call | 1 | 93,339 | 9,062 | 93,339 | 9,062 |
| blob | retained | 100 | len | 1 / call | 1 | 93,347 | 9,070 | 93,347 | 9,070 |
| blob | retained | 100 | populate | 100 / byte | 1 | 381,588 | 296,079 | 3,815.88 | 2,960.79 |
| blob | retained | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 100,464 | 16,068 | 6,279 | 1,004.25 |
| blob | retained | 100 | read_range_eof | 1 / call | 1 | 93,744 | 9,467 | 93,744 | 9,467 |
| blob | retained | 100 | read_range_first64 | 64 / byte | 1 | 100,923 | 16,527 | 1,576.92 | 258.23 |
| blob | retained | 100 | read_range_full | 100 / byte | 1 | 101,379 | 16,983 | 1,013.79 | 169.83 |
| blob | retained | 100 | read_range_middle128 | 50 / byte | 1 | 100,842 | 16,446 | 2,016.84 | 328.92 |
| blob | retained | 100 | read_range_past_eof | 1 / call | 1 | 94,424 | 10,136 | 94,424 | 10,136 |
| blob | retained | 100 | stats | 1 / call | 1 | 93,272 | 8,995 | 93,272 | 8,995 |
| blob | retained | 10,000 | append_byte | 1 / byte | 1 | 343,008 | 257,361 | 343,008 | 257,361 |
| blob | retained | 10,000 | append_chunk16000 | 16,000 / byte | 1 | 391,836 | 306,189 | 24.49 | 19.14 |
| blob | retained | 10,000 | append_empty | 1 / call | 1 | 93,981 | 8,691 | 93,981 | 8,691 |
| blob | retained | 10,000 | builder_stats | 1 / call | 1 | 93,053 | 8,776 | 93,053 | 8,776 |
| blob | retained | 10,000 | cursor_full_chunk16000 | 10,000 / byte | 1 | 296,358 | 211,708 | 29.64 | 21.17 |
| blob | retained | 10,000 | cursor_full_chunk4096 | 10,000 / byte | 1 | 293,644 | 208,994 | 29.36 | 20.90 |
| blob | retained | 10,000 | cursor_prefix64 | 64 / byte | 1 | 101,496 | 16,846 | 1,585.88 | 263.22 |
| blob | retained | 10,000 | cursor_seek_eof | 1 / call | 1 | 94,585 | 10,308 | 94,585 | 10,308 |
| blob | retained | 10,000 | cursor_seek_middle128 | 128 / byte | 1 | 102,966 | 18,316 | 804.42 | 143.09 |
| blob | retained | 10,000 | cursor_seek_past_eof | 1 / call | 1 | 93,424 | 9,147 | 93,424 | 9,147 |
| blob | retained | 10,000 | finish | 1 / call | 1 | 175,405 | 90,115 | 175,405 | 90,115 |
| blob | retained | 10,000 | finish_idempotent | 1 / call | 1 | 93,449 | 8,413 | 93,449 | 8,413 |
| blob | retained | 10,000 | is_empty | 1 / call | 1 | 93,328 | 9,051 | 93,328 | 9,051 |
| blob | retained | 10,000 | len | 1 / call | 1 | 93,336 | 9,059 | 93,336 | 9,059 |
| blob | retained | 10,000 | populate | 10,000 / byte | 1 | 391,622 | 305,848 | 39.16 | 30.58 |
| blob | retained | 10,000 | read_range_chunk_boundary128 | 16 / byte | 1 | 180,988 | 96,338 | 11,311.75 | 6,021.12 |
| blob | retained | 10,000 | read_range_eof | 1 / call | 1 | 93,733 | 9,456 | 93,733 | 9,456 |
| blob | retained | 10,000 | read_range_first64 | 64 / byte | 1 | 101,447 | 16,797 | 1,585.11 | 262.45 |
| blob | retained | 10,000 | read_range_full | 10,000 / byte | 1 | 295,277 | 210,627 | 29.53 | 21.06 |
| blob | retained | 10,000 | read_range_middle128 | 128 / byte | 1 | 102,164 | 17,514 | 798.16 | 136.83 |
| blob | retained | 10,000 | read_range_past_eof | 1 / call | 1 | 94,393 | 10,116 | 94,393 | 10,116 |
| blob | retained | 10,000 | stats | 1 / call | 1 | 93,261 | 8,984 | 93,261 | 8,984 |
| blob | retained | 100,000 | append_byte | 1 / byte | 1 | 343,044 | 257,381 | 343,044 | 257,381 |
| blob | retained | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 391,872 | 306,209 | 24.49 | 19.14 |
| blob | retained | 100,000 | append_empty | 1 / call | 1 | 93,981 | 8,691 | 93,981 | 8,691 |
| blob | retained | 100,000 | builder_stats | 1 / call | 1 | 93,049 | 8,785 | 93,049 | 8,785 |
| blob | retained | 100,000 | cursor_full_chunk16000 | 100,000 / byte | 1 | 1,332,035 | 1,247,374 | 13.32 | 12.47 |
| blob | retained | 100,000 | cursor_full_chunk4096 | 100,000 / byte | 1 | 1,463,896 | 1,379,128 | 14.64 | 13.79 |
| blob | retained | 100,000 | cursor_prefix64 | 64 / byte | 1 | 101,498 | 16,837 | 1,585.91 | 263.08 |
| blob | retained | 100,000 | cursor_seek_eof | 1 / call | 1 | 94,601 | 10,314 | 94,601 | 10,314 |
| blob | retained | 100,000 | cursor_seek_middle128 | 128 / byte | 1 | 182,757 | 98,096 | 1,427.79 | 766.38 |
| blob | retained | 100,000 | cursor_seek_past_eof | 1 / call | 1 | 93,435 | 9,148 | 93,435 | 9,148 |
| blob | retained | 100,000 | finish | 1 / call | 1 | 175,405 | 90,115 | 175,405 | 90,115 |
| blob | retained | 100,000 | finish_idempotent | 1 / call | 1 | 93,945 | 8,655 | 93,945 | 8,655 |
| blob | retained | 100,000 | is_empty | 1 / call | 1 | 93,326 | 9,039 | 93,326 | 9,039 |
| blob | retained | 100,000 | len | 1 / call | 1 | 93,334 | 9,047 | 93,334 | 9,047 |
| blob | retained | 100,000 | populate | 100,000 / byte | 7 | 3,191,465 | 2,591,085 | 31.91 | 25.91 |
| blob | retained | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 188,299 | 103,638 | 1,471.09 | 809.67 |
| blob | retained | 100,000 | read_range_eof | 1 / call | 1 | 93,745 | 9,458 | 93,745 | 9,458 |
| blob | retained | 100,000 | read_range_first64 | 64 / byte | 1 | 101,449 | 16,788 | 1,585.14 | 262.31 |
| blob | retained | 100,000 | read_range_full | 100,000 / byte | 1 | 1,780,152 | 1,695,491 | 17.80 | 16.95 |
| blob | retained | 100,000 | read_range_middle128 | 128 / byte | 1 | 182,199 | 97,538 | 1,423.43 | 762.02 |
| blob | retained | 100,000 | read_range_past_eof | 1 / call | 1 | 94,426 | 10,139 | 94,426 | 10,139 |
| blob | retained | 100,000 | stats | 1 / call | 1 | 93,259 | 8,972 | 93,259 | 8,972 |
| blob | stable | 100 | append_byte | 1 / byte | 1 | 343,002 | 257,381 | 343,002 | 257,381 |
| blob | stable | 100 | append_chunk16000 | 16,000 / byte | 1 | 551,473 | 465,473 | 34.47 | 29.09 |
| blob | stable | 100 | append_empty | 1 / call | 1 | 94,456 | 9,198 | 94,456 | 9,198 |
| blob | stable | 100 | builder_stats | 1 / call | 1 | 93,381 | 9,126 | 93,381 | 9,126 |
| blob | stable | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 197,543 | 112,782 | 1,975.43 | 1,127.82 |
| blob | stable | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 185,639 | 100,878 | 1,856.39 | 1,008.78 |
| blob | stable | 100 | cursor_prefix64 | 64 / byte | 1 | 181,387 | 96,744 | 2,834.17 | 1,511.62 |
| blob | stable | 100 | cursor_seek_eof | 1 / call | 1 | 95,700 | 11,076 | 95,700 | 11,076 |
| blob | stable | 100 | cursor_seek_middle128 | 50 / byte | 1 | 182,307 | 97,564 | 3,646.14 | 1,951.28 |
| blob | stable | 100 | cursor_seek_past_eof | 1 / call | 1 | 94,539 | 9,915 | 94,539 | 9,915 |
| blob | stable | 100 | finish | 1 / call | 1 | 175,880 | 90,622 | 175,880 | 90,622 |
| blob | stable | 100 | finish_idempotent | 1 / call | 1 | 94,645 | 9,273 | 94,645 | 9,273 |
| blob | stable | 100 | is_empty | 1 / call | 1 | 94,232 | 9,708 | 94,232 | 9,708 |
| blob | stable | 100 | len | 1 / call | 1 | 94,240 | 9,716 | 94,240 | 9,716 |
| blob | stable | 100 | populate | 100 / byte | 1 | 375,340 | 289,495 | 3,753.40 | 2,894.95 |
| blob | stable | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 180,894 | 96,251 | 11,305.88 | 6,015.69 |
| blob | stable | 100 | read_range_eof | 1 / call | 1 | 94,637 | 10,113 | 94,637 | 10,113 |
| blob | stable | 100 | read_range_first64 | 64 / byte | 1 | 181,338 | 96,695 | 2,833.41 | 1,510.86 |
| blob | stable | 100 | read_range_full | 100 / byte | 1 | 181,794 | 97,151 | 1,817.94 | 971.51 |
| blob | stable | 100 | read_range_middle128 | 50 / byte | 1 | 181,272 | 96,629 | 3,625.44 | 1,932.58 |
| blob | stable | 100 | read_range_past_eof | 1 / call | 1 | 95,517 | 10,893 | 95,517 | 10,893 |
| blob | stable | 100 | stats | 1 / call | 1 | 94,165 | 9,641 | 94,165 | 9,641 |
| blob | stable | 10,000 | append_byte | 1 / byte | 1 | 343,706 | 257,723 | 343,706 | 257,723 |
| blob | stable | 10,000 | append_chunk16000 | 16,000 / byte | 1 | 551,456 | 465,473 | 34.47 | 29.09 |
| blob | stable | 10,000 | append_empty | 1 / call | 1 | 95,177 | 9,551 | 95,177 | 9,551 |
| blob | stable | 10,000 | builder_stats | 1 / call | 1 | 94,082 | 9,469 | 94,082 | 9,469 |
| blob | stable | 10,000 | cursor_full_chunk16000 | 10,000 / byte | 1 | 296,762 | 211,876 | 29.68 | 21.19 |
| blob | stable | 10,000 | cursor_full_chunk4096 | 10,000 / byte | 1 | 293,574 | 208,688 | 29.36 | 20.87 |
| blob | stable | 10,000 | cursor_prefix64 | 64 / byte | 1 | 181,900 | 97,014 | 2,842.19 | 1,515.84 |
| blob | stable | 10,000 | cursor_seek_eof | 1 / call | 1 | 95,692 | 11,065 | 95,692 | 11,065 |
| blob | stable | 10,000 | cursor_seek_middle128 | 128 / byte | 1 | 183,595 | 98,595 | 1,434.34 | 770.27 |
| blob | stable | 10,000 | cursor_seek_past_eof | 1 / call | 1 | 94,531 | 9,904 | 94,531 | 9,904 |
| blob | stable | 10,000 | finish | 1 / call | 1 | 176,601 | 90,975 | 176,601 | 90,975 |
| blob | stable | 10,000 | finish_idempotent | 1 / call | 1 | 94,645 | 9,273 | 94,645 | 9,273 |
| blob | stable | 10,000 | is_empty | 1 / call | 1 | 94,210 | 9,697 | 94,210 | 9,697 |
| blob | stable | 10,000 | len | 1 / call | 1 | 94,218 | 9,705 | 94,218 | 9,705 |
| blob | stable | 10,000 | populate | 10,000 / byte | 1 | 385,374 | 299,264 | 38.54 | 29.93 |
| blob | stable | 10,000 | read_range_chunk_boundary128 | 16 / byte | 1 | 181,407 | 96,521 | 11,337.94 | 6,032.56 |
| blob | stable | 10,000 | read_range_eof | 1 / call | 1 | 94,615 | 10,102 | 94,615 | 10,102 |
| blob | stable | 10,000 | read_range_first64 | 64 / byte | 1 | 181,851 | 96,965 | 2,841.42 | 1,515.08 |
| blob | stable | 10,000 | read_range_full | 10,000 / byte | 1 | 295,681 | 210,795 | 29.57 | 21.08 |
| blob | stable | 10,000 | read_range_middle128 | 128 / byte | 1 | 182,583 | 97,697 | 1,426.43 | 763.26 |
| blob | stable | 10,000 | read_range_past_eof | 1 / call | 1 | 95,481 | 10,882 | 95,481 | 10,882 |
| blob | stable | 10,000 | stats | 1 / call | 1 | 94,143 | 9,630 | 94,143 | 9,630 |
| blob | stable | 100,000 | append_byte | 1 / byte | 1 | 423,742 | 337,743 | 423,742 | 337,743 |
| blob | stable | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 714,644 | 628,645 | 44.67 | 39.29 |
| blob | stable | 100,000 | append_empty | 1 / call | 1 | 95,177 | 9,551 | 95,177 | 9,551 |
| blob | stable | 100,000 | builder_stats | 1 / call | 1 | 94,078 | 9,478 | 94,078 | 9,478 |
| blob | stable | 100,000 | cursor_full_chunk16000 | 100,000 / byte | 1 | 1,410,252 | 1,325,268 | 14.10 | 13.25 |
| blob | stable | 100,000 | cursor_full_chunk4096 | 100,000 / byte | 1 | 1,536,425 | 1,451,334 | 15.36 | 14.51 |
| blob | stable | 100,000 | cursor_prefix64 | 64 / byte | 1 | 182,109 | 97,125 | 2,845.45 | 1,517.58 |
| blob | stable | 100,000 | cursor_seek_eof | 1 / call | 1 | 95,465 | 10,947 | 95,465 | 10,947 |
| blob | stable | 100,000 | cursor_seek_middle128 | 128 / byte | 1 | 263,147 | 178,255 | 2,055.84 | 1,392.62 |
| blob | stable | 100,000 | cursor_seek_past_eof | 1 / call | 1 | 94,299 | 9,781 | 94,299 | 9,781 |
| blob | stable | 100,000 | finish | 1 / call | 1 | 176,601 | 90,975 | 176,601 | 90,975 |
| blob | stable | 100,000 | finish_idempotent | 1 / call | 1 | 95,141 | 9,515 | 95,141 | 9,515 |
| blob | stable | 100,000 | is_empty | 1 / call | 1 | 94,314 | 9,805 | 94,314 | 9,805 |
| blob | stable | 100,000 | len | 1 / call | 1 | 94,322 | 9,813 | 94,322 | 9,813 |
| blob | stable | 100,000 | populate | 100,000 / byte | 7 | 3,971,185 | 3,368,362 | 39.71 | 33.68 |
| blob | stable | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 188,543 | 103,546 | 1,472.99 | 808.95 |
| blob | stable | 100,000 | read_range_eof | 1 / call | 1 | 94,828 | 10,224 | 94,828 | 10,224 |
| blob | stable | 100,000 | read_range_first64 | 64 / byte | 1 | 182,054 | 97,076 | 2,844.59 | 1,516.81 |
| blob | stable | 100,000 | read_range_full | 100,000 / byte | 1 | 1,858,369 | 1,773,385 | 18.58 | 17.73 |
| blob | stable | 100,000 | read_range_middle128 | 128 / byte | 1 | 262,842 | 177,845 | 2,053.45 | 1,389.41 |
| blob | stable | 100,000 | read_range_past_eof | 1 / call | 1 | 95,290 | 10,772 | 95,290 | 10,772 |
| blob | stable | 100,000 | stats | 1 / call | 1 | 94,247 | 9,738 | 94,247 | 9,738 |
| bloom-filter | retained | 100 | capacity | 1 / calls | 1 | 93,261 | 8,909 | 93,261 | 8,909 |
| bloom-filter | retained | 100 | clear | 1 / calls | 1 | 175,511 | 90,133 | 175,511 | 90,133 |
| bloom-filter | retained | 100 | contains_hit_batch32 | 32 / queries | 1 | 182,022 | 97,317 | 5,688.19 | 3,041.16 |
| bloom-filter | retained | 100 | contains_hit_single | 1 / queries | 1 | 96,579 | 12,108 | 96,579 | 12,108 |
| bloom-filter | retained | 100 | contains_miss_batch32 | 32 / absent queries | 1 | 169,482 | 84,777 | 5,296.31 | 2,649.28 |
| bloom-filter | retained | 100 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 9,471,365 | 9,386,640 | 2,312.34 | 2,291.66 |
| bloom-filter | retained | 100 | contains_miss_single | 1 / absent queries | 1 | 96,195 | 11,724 | 96,195 | 11,724 |
| bloom-filter | retained | 100 | extend_duplicates32 | 32 / insertions | 1 | 175,288 | 89,671 | 5,477.75 | 2,802.22 |
| bloom-filter | retained | 100 | extend_new32 | 32 / insertions | 1 | 316,824 | 231,207 | 9,900.75 | 7,225.22 |
| bloom-filter | retained | 100 | info | 1 / calls | 1 | 93,309 | 8,957 | 93,309 | 8,957 |
| bloom-filter | retained | 100 | insert_after_clear | 1 / insertions | 1 | 180,080 | 94,329 | 180,080 | 94,329 |
| bloom-filter | retained | 100 | insert_duplicate_single | 1 / insertions | 1 | 98,156 | 12,394 | 98,156 | 12,394 |
| bloom-filter | retained | 100 | insert_new_single | 1 / insertions | 1 | 180,079 | 94,317 | 180,079 | 94,317 |
| bloom-filter | retained | 100 | is_empty_cleared | 1 / calls | 1 | 93,376 | 9,024 | 93,376 | 9,024 |
| bloom-filter | retained | 100 | is_empty_populated | 1 / calls | 1 | 93,256 | 8,904 | 93,256 | 8,904 |
| bloom-filter | retained | 100 | new_empty | 1 / calls | 1 | 256,780 | 169,517 | 256,780 | 169,517 |
| bloom-filter | retained | 100 | populate | 100 / insertion | 1 | 658,120 | 572,389 | 6,581.20 | 5,723.89 |
| bloom-filter | retained | 100 | with_config | 1 / calls | 1 | 256,877 | 169,614 | 256,877 | 169,614 |
| bloom-filter | retained | 10,000 | capacity | 1 / calls | 1 | 93,377 | 9,038 | 93,377 | 9,038 |
| bloom-filter | retained | 10,000 | clear | 1 / calls | 1 | 175,511 | 90,133 | 175,511 | 90,133 |
| bloom-filter | retained | 10,000 | contains_hit_batch32 | 32 / queries | 1 | 181,215 | 96,485 | 5,662.97 | 3,015.16 |
| bloom-filter | retained | 10,000 | contains_hit_single | 1 / queries | 1 | 96,575 | 12,117 | 96,575 | 12,117 |
| bloom-filter | retained | 10,000 | contains_miss_batch32 | 32 / absent queries | 1 | 168,801 | 84,071 | 5,275.03 | 2,627.22 |
| bloom-filter | retained | 10,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 9,554,744 | 9,470,019 | 2,332.70 | 2,312.02 |
| bloom-filter | retained | 10,000 | contains_miss_single | 1 / absent queries | 1 | 96,128 | 11,670 | 96,128 | 11,670 |
| bloom-filter | retained | 10,000 | extend_duplicates32 | 32 / insertions | 1 | 175,492 | 89,730 | 5,484.12 | 2,804.06 |
| bloom-filter | retained | 10,000 | extend_new32 | 32 / insertions | 1 | 317,028 | 231,266 | 9,907.12 | 7,227.06 |
| bloom-filter | retained | 10,000 | info | 1 / calls | 1 | 93,305 | 8,966 | 93,305 | 8,966 |
| bloom-filter | retained | 10,000 | insert_after_clear | 1 / insertions | 1 | 180,089 | 94,338 | 180,089 | 94,338 |
| bloom-filter | retained | 10,000 | insert_duplicate_single | 1 / insertions | 1 | 98,156 | 12,394 | 98,156 | 12,394 |
| bloom-filter | retained | 10,000 | insert_new_single | 1 / insertions | 1 | 180,079 | 94,317 | 180,079 | 94,317 |
| bloom-filter | retained | 10,000 | is_empty_cleared | 1 / calls | 1 | 93,363 | 9,024 | 93,363 | 9,024 |
| bloom-filter | retained | 10,000 | is_empty_populated | 1 / calls | 1 | 93,372 | 9,033 | 93,372 | 9,033 |
| bloom-filter | retained | 10,000 | new_empty | 1 / calls | 1 | 416,780 | 329,517 | 416,780 | 329,517 |
| bloom-filter | retained | 10,000 | populate | 10,000 / insertion | 20 | 51,521,741 | 49,807,055 | 5,152.17 | 4,980.71 |
| bloom-filter | retained | 10,000 | with_config | 1 / calls | 1 | 416,877 | 329,614 | 416,877 | 329,614 |
| bloom-filter | retained | 100,000 | capacity | 1 / calls | 1 | 93,377 | 9,038 | 93,377 | 9,038 |
| bloom-filter | retained | 100,000 | clear | 1 / calls | 1 | 175,511 | 90,133 | 175,511 | 90,133 |
| bloom-filter | retained | 100,000 | contains_hit_batch32 | 32 / queries | 1 | 431,231 | 346,501 | 13,475.97 | 10,828.16 |
| bloom-filter | retained | 100,000 | contains_hit_single | 1 / queries | 1 | 176,888 | 92,430 | 176,888 | 92,430 |
| bloom-filter | retained | 100,000 | contains_miss_batch32 | 32 / absent queries | 1 | 418,502 | 333,772 | 13,078.19 | 10,430.38 |
| bloom-filter | retained | 100,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 11,007,064 | 10,922,339 | 2,687.27 | 2,666.59 |
| bloom-filter | retained | 100,000 | contains_miss_single | 1 / absent queries | 1 | 176,441 | 91,983 | 176,441 | 91,983 |
| bloom-filter | retained | 100,000 | extend_duplicates32 | 32 / insertions | 1 | 425,444 | 339,682 | 13,295.12 | 10,615.06 |
| bloom-filter | retained | 100,000 | extend_new32 | 32 / insertions | 1 | 806,980 | 721,218 | 25,218.12 | 22,538.06 |
| bloom-filter | retained | 100,000 | info | 1 / calls | 1 | 93,305 | 8,966 | 93,305 | 8,966 |
| bloom-filter | retained | 100,000 | insert_after_clear | 1 / insertions | 1 | 340,400 | 254,649 | 340,400 | 254,649 |
| bloom-filter | retained | 100,000 | insert_duplicate_single | 1 / insertions | 1 | 178,467 | 92,705 | 178,467 | 92,705 |
| bloom-filter | retained | 100,000 | insert_new_single | 1 / insertions | 1 | 340,390 | 254,628 | 340,390 | 254,628 |
| bloom-filter | retained | 100,000 | is_empty_cleared | 1 / calls | 1 | 93,363 | 9,024 | 93,363 | 9,024 |
| bloom-filter | retained | 100,000 | is_empty_populated | 1 / calls | 1 | 93,372 | 9,033 | 93,372 | 9,033 |
| bloom-filter | retained | 100,000 | new_empty | 1 / calls | 1 | 249,156 | 161,893 | 249,156 | 161,893 |
| bloom-filter | retained | 100,000 | populate | 100,000 / insertion | 196 | 607,430,102 | 590,625,895 | 6,074.30 | 5,906.26 |
| bloom-filter | retained | 100,000 | with_config | 1 / calls | 1 | 249,253 | 161,990 | 249,253 | 161,990 |
| bloom-filter | stable | 100 | capacity | 1 / calls | 1 | 94,370 | 9,682 | 94,370 | 9,682 |
| bloom-filter | stable | 100 | clear | 1 / calls | 1 | 176,787 | 91,073 | 176,787 | 91,073 |
| bloom-filter | stable | 100 | contains_hit_batch32 | 32 / queries | 1 | 257,501 | 172,435 | 8,046.91 | 5,388.59 |
| bloom-filter | stable | 100 | contains_hit_single | 1 / queries | 1 | 177,438 | 92,631 | 177,438 | 92,631 |
| bloom-filter | stable | 100 | contains_miss_batch32 | 32 / absent queries | 1 | 244,961 | 159,895 | 7,655.03 | 4,996.72 |
| bloom-filter | stable | 100 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 8,851,263 | 8,766,201 | 2,160.95 | 2,140.19 |
| bloom-filter | stable | 100 | contains_miss_single | 1 / absent queries | 1 | 177,054 | 92,247 | 177,054 | 92,247 |
| bloom-filter | stable | 100 | extend_duplicates32 | 32 / insertions | 1 | 251,052 | 165,099 | 7,845.38 | 5,159.34 |
| bloom-filter | stable | 100 | extend_new32 | 32 / insertions | 1 | 469,612 | 383,659 | 14,675.38 | 11,989.34 |
| bloom-filter | stable | 100 | info | 1 / calls | 1 | 94,418 | 9,730 | 94,418 | 9,730 |
| bloom-filter | stable | 100 | insert_after_clear | 1 / insertions | 1 | 341,013 | 254,926 | 341,013 | 254,926 |
| bloom-filter | stable | 100 | insert_duplicate_single | 1 / insertions | 1 | 179,182 | 93,084 | 179,182 | 93,084 |
| bloom-filter | stable | 100 | insert_new_single | 1 / insertions | 1 | 341,012 | 254,914 | 341,012 | 254,914 |
| bloom-filter | stable | 100 | is_empty_cleared | 1 / calls | 1 | 94,285 | 9,686 | 94,285 | 9,686 |
| bloom-filter | stable | 100 | is_empty_populated | 1 / calls | 1 | 94,365 | 9,677 | 94,365 | 9,677 |
| bloom-filter | stable | 100 | new_empty | 1 / calls | 1 | 407,383 | 319,784 | 407,383 | 319,784 |
| bloom-filter | stable | 100 | populate | 100 / insertion | 1 | 792,299 | 706,232 | 7,922.99 | 7,062.32 |
| bloom-filter | stable | 100 | with_config | 1 / calls | 1 | 407,480 | 319,881 | 407,480 | 319,881 |
| bloom-filter | stable | 10,000 | capacity | 1 / calls | 1 | 94,486 | 9,811 | 94,486 | 9,811 |
| bloom-filter | stable | 10,000 | clear | 1 / calls | 1 | 176,787 | 91,073 | 176,787 | 91,073 |
| bloom-filter | stable | 10,000 | contains_hit_batch32 | 32 / queries | 1 | 257,261 | 172,195 | 8,039.41 | 5,381.09 |
| bloom-filter | stable | 10,000 | contains_hit_single | 1 / queries | 1 | 177,434 | 92,640 | 177,434 | 92,640 |
| bloom-filter | stable | 10,000 | contains_miss_batch32 | 32 / absent queries | 1 | 244,847 | 159,781 | 7,651.47 | 4,993.16 |
| bloom-filter | stable | 10,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 8,855,024 | 8,769,963 | 2,161.87 | 2,141.10 |
| bloom-filter | stable | 10,000 | contains_miss_single | 1 / absent queries | 1 | 176,987 | 92,193 | 176,987 | 92,193 |
| bloom-filter | stable | 10,000 | extend_duplicates32 | 32 / insertions | 1 | 251,103 | 165,119 | 7,846.97 | 5,159.97 |
| bloom-filter | stable | 10,000 | extend_new32 | 32 / insertions | 1 | 469,663 | 383,679 | 14,676.97 | 11,989.97 |
| bloom-filter | stable | 10,000 | info | 1 / calls | 1 | 94,414 | 9,739 | 94,414 | 9,739 |
| bloom-filter | stable | 10,000 | insert_after_clear | 1 / insertions | 1 | 340,793 | 254,811 | 340,793 | 254,811 |
| bloom-filter | stable | 10,000 | insert_duplicate_single | 1 / insertions | 1 | 179,182 | 93,084 | 179,182 | 93,084 |
| bloom-filter | stable | 10,000 | insert_new_single | 1 / insertions | 1 | 341,012 | 254,914 | 341,012 | 254,914 |
| bloom-filter | stable | 10,000 | is_empty_cleared | 1 / calls | 1 | 94,272 | 9,673 | 94,272 | 9,673 |
| bloom-filter | stable | 10,000 | is_empty_populated | 1 / calls | 1 | 94,481 | 9,806 | 94,481 | 9,806 |
| bloom-filter | stable | 10,000 | new_empty | 1 / calls | 1 | 407,387 | 319,788 | 407,387 | 319,788 |
| bloom-filter | stable | 10,000 | populate | 10,000 / insertion | 20 | 48,880,319 | 47,158,562 | 4,888.03 | 4,715.86 |
| bloom-filter | stable | 10,000 | with_config | 1 / calls | 1 | 407,484 | 319,885 | 407,484 | 319,885 |
| bloom-filter | stable | 100,000 | capacity | 1 / calls | 1 | 94,486 | 9,811 | 94,486 | 9,811 |
| bloom-filter | stable | 100,000 | clear | 1 / calls | 1 | 176,787 | 91,073 | 176,787 | 91,073 |
| bloom-filter | stable | 100,000 | contains_hit_batch32 | 32 / queries | 1 | 424,461 | 339,395 | 13,264.41 | 10,606.09 |
| bloom-filter | stable | 100,000 | contains_hit_single | 1 / queries | 1 | 177,659 | 92,865 | 177,659 | 92,865 |
| bloom-filter | stable | 100,000 | contains_miss_batch32 | 32 / absent queries | 1 | 491,732 | 406,666 | 15,366.62 | 12,708.31 |
| bloom-filter | stable | 100,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 10,026,896 | 9,941,835 | 2,447.97 | 2,427.21 |
| bloom-filter | stable | 100,000 | contains_miss_single | 1 / absent queries | 1 | 177,212 | 92,418 | 177,212 | 92,418 |
| bloom-filter | stable | 100,000 | extend_duplicates32 | 32 / insertions | 1 | 418,239 | 332,255 | 13,069.97 | 10,382.97 |
| bloom-filter | stable | 100,000 | extend_new32 | 32 / insertions | 1 | 956,799 | 870,815 | 29,899.97 | 27,212.97 |
| bloom-filter | stable | 100,000 | info | 1 / calls | 1 | 94,414 | 9,739 | 94,414 | 9,739 |
| bloom-filter | stable | 100,000 | insert_after_clear | 1 / insertions | 1 | 421,016 | 335,034 | 421,016 | 335,034 |
| bloom-filter | stable | 100,000 | insert_duplicate_single | 1 / insertions | 1 | 179,405 | 93,307 | 179,405 | 93,307 |
| bloom-filter | stable | 100,000 | insert_new_single | 1 / insertions | 1 | 421,235 | 335,137 | 421,235 | 335,137 |
| bloom-filter | stable | 100,000 | is_empty_cleared | 1 / calls | 1 | 94,272 | 9,673 | 94,272 | 9,673 |
| bloom-filter | stable | 100,000 | is_empty_populated | 1 / calls | 1 | 94,481 | 9,806 | 94,481 | 9,806 |
| bloom-filter | stable | 100,000 | new_empty | 1 / calls | 1 | 407,387 | 319,788 | 407,387 | 319,788 |
| bloom-filter | stable | 100,000 | populate | 100,000 / insertion | 196 | 603,560,013 | 586,686,090 | 6,035.60 | 5,866.86 |
| bloom-filter | stable | 100,000 | with_config | 1 / calls | 1 | 407,484 | 319,885 | 407,484 | 319,885 |
| cell | retained | 100 | edit_each_byte | 100 / byte | 1 | 184,130 | 98,329 | 1,841.30 | 983.29 |
| cell | retained | 100 | get | 100 / byte | 1 | 97,298 | 12,820 | 972.98 | 128.20 |
| cell | retained | 100 | populate | 1 / set | 1 | 186,409 | 100,900 | 186,409 | 100,900 |
| cell | retained | 100 | replace_grow | 1 / call | 1 | 201,472 | 115,681 | 201,472 | 115,681 |
| cell | retained | 100 | replace_same_size | 1 / call | 1 | 184,457 | 98,666 | 184,457 | 98,666 |
| cell | retained | 100 | set_empty | 1 / call | 1 | 181,525 | 96,087 | 181,525 | 96,087 |
| cell | retained | 100 | set_grow | 1 / call | 1 | 197,767 | 111,976 | 197,767 | 111,976 |
| cell | retained | 100 | set_same_size | 1 / call | 1 | 180,627 | 94,849 | 180,627 | 94,849 |
| cell | retained | 100 | set_shrink | 1 / call | 1 | 181,257 | 95,456 | 181,257 | 95,456 |
| cell | retained | 10,000 | edit_each_byte | 10,000 / byte | 1 | 474,442 | 388,641 | 47.44 | 38.86 |
| cell | retained | 10,000 | get | 10,000 / byte | 1 | 275,932 | 191,454 | 27.59 | 19.15 |
| cell | retained | 10,000 | populate | 1 / set | 1 | 373,455 | 287,946 | 373,455 | 287,946 |
| cell | retained | 10,000 | replace_grow | 1 / call | 1 | 473,640 | 387,574 | 473,640 | 387,574 |
| cell | retained | 10,000 | replace_same_size | 1 / call | 1 | 472,716 | 386,650 | 472,716 | 386,650 |
| cell | retained | 10,000 | set_empty | 1 / call | 1 | 181,525 | 96,087 | 181,525 | 96,087 |
| cell | retained | 10,000 | set_grow | 1 / call | 1 | 370,942 | 284,876 | 370,942 | 284,876 |
| cell | retained | 10,000 | set_same_size | 1 / call | 1 | 370,018 | 283,952 | 370,018 | 283,952 |
| cell | retained | 10,000 | set_shrink | 1 / call | 1 | 195,750 | 109,684 | 195,750 | 109,684 |
| cell | retained | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,306,942 | 2,221,141 | 23.07 | 22.21 |
| cell | retained | 100,000 | get | 100,000 / byte | 1 | 1,415,932 | 1,331,454 | 14.16 | 13.31 |
| cell | retained | 100,000 | populate | 1 / set | 1 | 1,222,685 | 1,137,176 | 1,222,685 | 1,137,176 |
| cell | retained | 100,000 | replace_grow | 1 / call | 1 | 2,603,640 | 2,517,574 | 2,603,640 | 2,517,574 |
| cell | retained | 100,000 | replace_same_size | 1 / call | 1 | 2,602,716 | 2,516,650 | 2,602,716 | 2,516,650 |
| cell | retained | 100,000 | set_empty | 1 / call | 1 | 341,525 | 256,087 | 341,525 | 256,087 |
| cell | retained | 100,000 | set_grow | 1 / call | 1 | 1,280,942 | 1,194,876 | 1,280,942 | 1,194,876 |
| cell | retained | 100,000 | set_same_size | 1 / call | 1 | 1,280,018 | 1,193,952 | 1,280,018 | 1,193,952 |
| cell | retained | 100,000 | set_shrink | 1 / call | 1 | 970,750 | 884,684 | 970,750 | 884,684 |
| cell | stable | 100 | edit_each_byte | 100 / byte | 1 | 346,134 | 259,997 | 3,461.34 | 2,599.97 |
| cell | stable | 100 | get | 100 / byte | 1 | 179,199 | 94,385 | 1,791.99 | 943.85 |
| cell | stable | 100 | populate | 1 / set | 1 | 348,165 | 262,320 | 348,165 | 262,320 |
| cell | stable | 100 | replace_grow | 1 / call | 1 | 364,503 | 278,376 | 364,503 | 278,376 |
| cell | stable | 100 | replace_same_size | 1 / call | 1 | 347,115 | 260,988 | 347,115 | 260,988 |
| cell | stable | 100 | set_empty | 1 / call | 1 | 344,414 | 258,640 | 344,414 | 258,640 |
| cell | stable | 100 | set_grow | 1 / call | 1 | 359,133 | 273,006 | 359,133 | 273,006 |
| cell | stable | 100 | set_same_size | 1 / call | 1 | 341,388 | 255,274 | 341,388 | 255,274 |
| cell | stable | 100 | set_shrink | 1 / call | 1 | 342,239 | 256,115 | 342,239 | 256,115 |
| cell | stable | 10,000 | edit_each_byte | 10,000 / byte | 1 | 656,733 | 570,582 | 65.67 | 57.06 |
| cell | stable | 10,000 | get | 10,000 / byte | 1 | 378,148 | 293,320 | 37.81 | 29.33 |
| cell | stable | 10,000 | populate | 1 / set | 1 | 533,137 | 447,292 | 533,137 | 447,292 |
| cell | stable | 10,000 | replace_grow | 1 / call | 1 | 815,419 | 729,163 | 815,419 | 729,163 |
| cell | stable | 10,000 | replace_same_size | 1 / call | 1 | 814,495 | 728,239 | 814,495 | 728,239 |
| cell | stable | 10,000 | set_empty | 1 / call | 1 | 342,114 | 256,340 | 342,114 | 256,340 |
| cell | stable | 10,000 | set_grow | 1 / call | 1 | 531,703 | 445,415 | 531,703 | 445,415 |
| cell | stable | 10,000 | set_same_size | 1 / call | 1 | 530,779 | 444,491 | 530,779 | 444,491 |
| cell | stable | 10,000 | set_shrink | 1 / call | 1 | 356,511 | 270,223 | 356,511 | 270,223 |
| cell | stable | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,829,233 | 2,743,082 | 28.29 | 27.43 |
| cell | stable | 100,000 | get | 100,000 / byte | 1 | 1,938,148 | 1,853,320 | 19.38 | 18.53 |
| cell | stable | 100,000 | populate | 1 / set | 1 | 1,380,375 | 1,294,530 | 1,380,375 | 1,294,530 |
| cell | stable | 100,000 | replace_grow | 1 / call | 1 | 2,965,419 | 2,879,163 | 2,965,419 | 2,879,163 |
| cell | stable | 100,000 | replace_same_size | 1 / call | 1 | 2,964,495 | 2,878,239 | 2,964,495 | 2,878,239 |
| cell | stable | 100,000 | set_empty | 1 / call | 1 | 502,114 | 416,340 | 502,114 | 416,340 |
| cell | stable | 100,000 | set_grow | 1 / call | 1 | 1,281,703 | 1,195,415 | 1,281,703 | 1,195,415 |
| cell | stable | 100,000 | set_same_size | 1 / call | 1 | 1,280,779 | 1,194,491 | 1,280,779 | 1,194,491 |
| cell | stable | 100,000 | set_shrink | 1 / call | 1 | 971,511 | 885,223 | 971,511 | 885,223 |
| deque | retained | 100 | back | 1 / entry | 1 | 94,662 | 10,310 | 94,662 | 10,310 |
| deque | retained | 100 | front | 1 / entry | 1 | 94,636 | 10,284 | 94,636 | 10,284 |
| deque | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 169,111 | 84,759 | 5,284.72 | 2,648.72 |
| deque | retained | 100 | get_hit_single | 1 / entry | 1 | 95,282 | 10,930 | 95,282 | 10,930 |
| deque | retained | 100 | get_miss_single | 1 / entry | 1 | 93,570 | 9,218 | 93,570 | 9,218 |
| deque | retained | 100 | is_empty | 1 / call | 1 | 93,236 | 8,884 | 93,236 | 8,884 |
| deque | retained | 100 | iter_all_false | 51 / entry | 1 | 108,288 | 23,936 | 2,123.29 | 469.33 |
| deque | retained | 100 | iter_all_true | 100 / entry | 1 | 118,164 | 33,812 | 1,181.64 | 338.12 |
| deque | retained | 100 | iter_any_hit | 51 / entry | 1 | 108,281 | 23,929 | 2,123.16 | 469.20 |
| deque | retained | 100 | iter_any_miss | 100 / entry | 1 | 118,157 | 33,805 | 1,181.57 | 338.05 |
| deque | retained | 100 | iter_find_middle | 51 / entry | 1 | 108,310 | 23,958 | 2,123.73 | 469.76 |
| deque | retained | 100 | iter_find_miss | 100 / entry | 1 | 118,186 | 33,834 | 1,181.86 | 338.34 |
| deque | retained | 100 | iter_from_end | 1 / call | 1 | 94,257 | 9,905 | 94,257 | 9,905 |
| deque | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 103,195 | 18,843 | 3,224.84 | 588.84 |
| deque | retained | 100 | iter_full | 100 / entry | 1 | 116,627 | 32,275 | 1,166.27 | 322.75 |
| deque | retained | 100 | iter_prefix32 | 32 / entry | 1 | 102,841 | 18,489 | 3,213.78 | 577.78 |
| deque | retained | 100 | iter_read_page32 | 32 / entry | 1 | 100,161 | 15,809 | 3,130.03 | 494.03 |
| deque | retained | 100 | iter_remaining | 1 / call | 1 | 95,120 | 10,768 | 95,120 | 10,768 |
| deque | retained | 100 | iter_size_hint | 1 / call | 1 | 94,835 | 10,483 | 94,835 | 10,483 |
| deque | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 116,153 | 31,801 | 1,161.53 | 318.01 |
| deque | retained | 100 | iter_try_next32 | 32 / entry | 1 | 102,534 | 18,182 | 3,204.19 | 568.19 |
| deque | retained | 100 | len | 1 / call | 1 | 93,243 | 8,891 | 93,243 | 8,891 |
| deque | retained | 100 | pop_back_batch32 | 32 / entry | 1 | 314,146 | 228,687 | 9,817.06 | 7,146.47 |
| deque | retained | 100 | pop_back_single | 1 / entry | 1 | 178,288 | 92,829 | 178,288 | 92,829 |
| deque | retained | 100 | pop_front_batch32 | 32 / entry | 1 | 323,240 | 237,781 | 10,101.25 | 7,430.66 |
| deque | retained | 100 | pop_front_single | 1 / entry | 1 | 178,709 | 93,250 | 178,709 | 93,250 |
| deque | retained | 100 | populate | 100 / entry | 1 | 639,922 | 554,718 | 6,399.22 | 5,547.18 |
| deque | retained | 100 | push_back_batch32 | 32 / entry | 1 | 317,234 | 231,775 | 9,913.56 | 7,242.97 |
| deque | retained | 100 | push_back_single | 1 / entry | 1 | 177,968 | 92,509 | 177,968 | 92,509 |
| deque | retained | 100 | push_front_batch32 | 32 / entry | 1 | 331,620 | 246,161 | 10,363.12 | 7,692.53 |
| deque | retained | 100 | push_front_single | 1 / entry | 1 | 178,429 | 92,970 | 178,429 | 92,970 |
| deque | retained | 100 | read_page_end | 1 / call | 1 | 94,755 | 10,403 | 94,755 | 10,403 |
| deque | retained | 100 | read_page_middle32 | 32 / entry | 1 | 100,502 | 16,150 | 3,140.69 | 504.69 |
| deque | retained | 100 | read_page_tail32 | 8 / entry | 1 | 97,267 | 12,915 | 12,158.38 | 1,614.38 |
| deque | retained | 100 | truncate_front_budget256 | 100 / entry | 1 | 216,263 | 130,804 | 2,162.63 | 1,308.04 |
| deque | retained | 100 | truncate_front_budget32 | 32 / entry | 1 | 188,255 | 102,796 | 5,882.97 | 3,212.38 |
| deque | retained | 100 | truncate_front_single | 1 / entry | 1 | 178,265 | 92,806 | 178,265 | 92,806 |
| deque | retained | 10,000 | back | 1 / entry | 1 | 174,778 | 90,439 | 174,778 | 90,439 |
| deque | retained | 10,000 | front | 1 / entry | 1 | 94,752 | 10,413 | 94,752 | 10,413 |
| deque | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 344,291 | 260,053 | 10,759.09 | 8,126.66 |
| deque | retained | 10,000 | get_hit_single | 1 / entry | 1 | 175,640 | 91,301 | 175,640 | 91,301 |
| deque | retained | 10,000 | get_miss_single | 1 / entry | 1 | 93,566 | 9,227 | 93,566 | 9,227 |
| deque | retained | 10,000 | is_empty | 1 / call | 1 | 93,352 | 9,013 | 93,352 | 9,013 |
| deque | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 1,246,444 | 1,162,105 | 249.24 | 232.37 |
| deque | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 2,395,566 | 2,311,227 | 239.56 | 231.12 |
| deque | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 1,246,437 | 1,162,098 | 249.24 | 232.37 |
| deque | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 2,395,559 | 2,311,220 | 239.56 | 231.12 |
| deque | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 1,246,477 | 1,162,114 | 249.25 | 232.38 |
| deque | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 2,395,599 | 2,311,236 | 239.56 | 231.12 |
| deque | retained | 10,000 | iter_from_end | 1 / call | 1 | 94,253 | 9,914 | 94,253 | 9,914 |
| deque | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 183,646 | 99,307 | 5,738.94 | 3,103.34 |
| deque | retained | 10,000 | iter_full | 10,000 / entry | 1 | 2,314,825 | 2,230,486 | 231.48 | 223.05 |
| deque | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 102,837 | 18,498 | 3,213.66 | 578.06 |
| deque | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 180,509 | 96,271 | 5,640.91 | 3,008.47 |
| deque | retained | 10,000 | iter_remaining | 1 / call | 1 | 175,478 | 91,139 | 175,478 | 91,139 |
| deque | retained | 10,000 | iter_size_hint | 1 / call | 1 | 175,193 | 90,854 | 175,193 | 90,854 |
| deque | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 2,195,555 | 2,111,216 | 219.56 | 211.12 |
| deque | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 182,985 | 98,646 | 5,718.28 | 3,082.69 |
| deque | retained | 10,000 | len | 1 / call | 1 | 93,359 | 9,020 | 93,359 | 9,020 |
| deque | retained | 10,000 | pop_back_batch32 | 32 / entry | 1 | 475,989 | 390,530 | 14,874.66 | 12,204.06 |
| deque | retained | 10,000 | pop_back_single | 1 / entry | 1 | 258,408 | 172,949 | 258,408 | 172,949 |
| deque | retained | 10,000 | pop_front_batch32 | 32 / entry | 1 | 326,411 | 240,952 | 10,200.34 | 7,529.75 |
| deque | retained | 10,000 | pop_front_single | 1 / entry | 1 | 178,709 | 93,250 | 178,709 | 93,250 |
| deque | retained | 10,000 | populate | 10,000 / entry | 20 | 51,171,185 | 49,464,775 | 5,117.12 | 4,946.48 |
| deque | retained | 10,000 | push_back_batch32 | 32 / entry | 1 | 477,640 | 392,181 | 14,926.25 | 12,255.66 |
| deque | retained | 10,000 | push_back_single | 1 / entry | 1 | 347,998 | 262,539 | 347,998 | 262,539 |
| deque | retained | 10,000 | push_front_batch32 | 32 / entry | 1 | 492,026 | 406,567 | 15,375.81 | 12,705.22 |
| deque | retained | 10,000 | push_front_single | 1 / entry | 1 | 178,429 | 92,970 | 178,429 | 92,970 |
| deque | retained | 10,000 | read_page_end | 1 / call | 1 | 94,751 | 10,412 | 94,751 | 10,412 |
| deque | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 180,850 | 96,612 | 5,651.56 | 3,019.12 |
| deque | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 177,263 | 92,924 | 22,157.88 | 11,615.50 |
| deque | retained | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 271,232 | 185,773 | 1,059.50 | 725.68 |
| deque | retained | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 191,215 | 105,756 | 5,975.47 | 3,304.88 |
| deque | retained | 10,000 | truncate_front_single | 1 / entry | 1 | 178,265 | 92,806 | 178,265 | 92,806 |
| deque | retained | 100,000 | back | 1 / entry | 1 | 174,778 | 90,439 | 174,778 | 90,439 |
| deque | retained | 100,000 | front | 1 / entry | 1 | 94,752 | 10,413 | 94,752 | 10,413 |
| deque | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,395,151 | 1,310,913 | 43,598.47 | 40,966.03 |
| deque | retained | 100,000 | get_hit_single | 1 / entry | 1 | 256,002 | 171,663 | 256,002 | 171,663 |
| deque | retained | 100,000 | get_miss_single | 1 / entry | 1 | 93,566 | 9,227 | 93,566 | 9,227 |
| deque | retained | 100,000 | is_empty | 1 / call | 1 | 93,352 | 9,013 | 93,352 | 9,013 |
| deque | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 11,352,967 | 11,268,628 | 227.05 | 225.37 |
| deque | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 22,687,490 | 22,603,151 | 226.87 | 226.03 |
| deque | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 11,352,960 | 11,268,621 | 227.05 | 225.37 |
| deque | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 22,687,483 | 22,603,144 | 226.87 | 226.03 |
| deque | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 11,353,000 | 11,268,637 | 227.06 | 225.37 |
| deque | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 22,687,523 | 22,603,160 | 226.88 | 226.03 |
| deque | retained | 100,000 | iter_from_end | 1 / call | 1 | 94,253 | 9,914 | 94,253 | 9,914 |
| deque | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 263,487 | 179,148 | 8,233.97 | 5,598.38 |
| deque | retained | 100,000 | iter_full | 100,000 / entry | 1 | 21,886,749 | 21,802,410 | 218.87 | 218.02 |
| deque | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 102,837 | 18,498 | 3,213.66 | 578.06 |
| deque | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 260,430 | 176,192 | 8,138.44 | 5,506 |
| deque | retained | 100,000 | iter_remaining | 1 / call | 1 | 255,840 | 171,501 | 255,840 | 171,501 |
| deque | retained | 100,000 | iter_size_hint | 1 / call | 1 | 255,555 | 171,216 | 255,555 | 171,216 |
| deque | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 20,687,479 | 20,603,140 | 206.87 | 206.03 |
| deque | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 262,826 | 178,487 | 8,213.31 | 5,577.72 |
| deque | retained | 100,000 | len | 1 / call | 1 | 93,359 | 9,020 | 93,359 | 9,020 |
| deque | retained | 100,000 | pop_back_batch32 | 32 / entry | 1 | 636,411 | 550,952 | 19,887.84 | 17,217.25 |
| deque | retained | 100,000 | pop_back_single | 1 / entry | 1 | 258,408 | 172,949 | 258,408 | 172,949 |
| deque | retained | 100,000 | pop_front_batch32 | 32 / entry | 1 | 406,833 | 321,374 | 12,713.53 | 10,042.94 |
| deque | retained | 100,000 | pop_front_single | 1 / entry | 1 | 178,709 | 93,250 | 178,709 | 93,250 |
| deque | retained | 100,000 | populate | 100,000 / entry | 196 | 541,885,668 | 525,161,882 | 5,418.86 | 5,251.62 |
| deque | retained | 100,000 | push_back_batch32 | 32 / entry | 1 | 638,040 | 552,581 | 19,938.75 | 17,268.16 |
| deque | retained | 100,000 | push_back_single | 1 / entry | 1 | 337,968 | 252,509 | 337,968 | 252,509 |
| deque | retained | 100,000 | push_front_batch32 | 32 / entry | 1 | 572,426 | 486,967 | 17,888.31 | 15,217.72 |
| deque | retained | 100,000 | push_front_single | 1 / entry | 1 | 178,429 | 92,970 | 178,429 | 92,970 |
| deque | retained | 100,000 | read_page_end | 1 / call | 1 | 94,751 | 10,412 | 94,751 | 10,412 |
| deque | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 260,771 | 176,533 | 8,149.09 | 5,516.66 |
| deque | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 177,263 | 92,924 | 22,157.88 | 11,615.50 |
| deque | retained | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 354,608 | 269,149 | 1,385.19 | 1,051.36 |
| deque | retained | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 271,637 | 186,178 | 8,488.66 | 5,818.06 |
| deque | retained | 100,000 | truncate_front_single | 1 / entry | 1 | 178,265 | 92,806 | 178,265 | 92,806 |
| deque | stable | 100 | back | 1 / entry | 1 | 175,565 | 90,991 | 175,565 | 90,991 |
| deque | stable | 100 | front | 1 / entry | 1 | 175,539 | 90,965 | 175,539 | 90,965 |
| deque | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 248,758 | 164,045 | 7,773.69 | 5,126.41 |
| deque | stable | 100 | get_hit_single | 1 / entry | 1 | 175,986 | 91,412 | 175,986 | 91,412 |
| deque | stable | 100 | get_miss_single | 1 / entry | 1 | 94,347 | 9,773 | 94,347 | 9,773 |
| deque | stable | 100 | is_empty | 1 / call | 1 | 94,124 | 9,550 | 94,124 | 9,550 |
| deque | stable | 100 | iter_all_false | 51 / entry | 1 | 188,541 | 103,967 | 3,696.88 | 2,038.57 |
| deque | stable | 100 | iter_all_true | 100 / entry | 1 | 198,241 | 113,667 | 1,982.41 | 1,136.67 |
| deque | stable | 100 | iter_any_hit | 51 / entry | 1 | 188,534 | 103,960 | 3,696.75 | 2,038.43 |
| deque | stable | 100 | iter_any_miss | 100 / entry | 1 | 198,234 | 113,660 | 1,982.34 | 1,136.60 |
| deque | stable | 100 | iter_find_middle | 51 / entry | 1 | 188,555 | 103,972 | 3,697.16 | 2,038.67 |
| deque | stable | 100 | iter_find_miss | 100 / entry | 1 | 198,255 | 113,672 | 1,982.55 | 1,136.72 |
| deque | stable | 100 | iter_from_end | 1 / call | 1 | 175,171 | 90,483 | 175,171 | 90,483 |
| deque | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 183,761 | 99,073 | 5,742.53 | 3,096.03 |
| deque | stable | 100 | iter_full | 100 / entry | 1 | 196,929 | 112,241 | 1,969.29 | 1,122.41 |
| deque | stable | 100 | iter_prefix32 | 32 / entry | 1 | 183,495 | 98,807 | 5,734.22 | 3,087.72 |
| deque | stable | 100 | iter_read_page32 | 32 / entry | 1 | 182,865 | 98,177 | 5,714.53 | 3,068.03 |
| deque | stable | 100 | iter_remaining | 1 / call | 1 | 175,721 | 91,147 | 175,721 | 91,147 |
| deque | stable | 100 | iter_size_hint | 1 / call | 1 | 175,661 | 90,973 | 175,661 | 90,973 |
| deque | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 196,230 | 111,656 | 1,962.30 | 1,116.56 |
| deque | stable | 100 | iter_try_next32 | 32 / entry | 1 | 183,100 | 98,412 | 5,721.88 | 3,075.38 |
| deque | stable | 100 | len | 1 / call | 1 | 94,131 | 9,557 | 94,131 | 9,557 |
| deque | stable | 100 | pop_back_batch32 | 32 / entry | 1 | 474,760 | 388,965 | 14,836.25 | 12,155.16 |
| deque | stable | 100 | pop_back_single | 1 / entry | 1 | 259,358 | 173,677 | 259,358 | 173,677 |
| deque | stable | 100 | pop_front_batch32 | 32 / entry | 1 | 480,718 | 394,923 | 15,022.44 | 12,341.34 |
| deque | stable | 100 | pop_front_single | 1 / entry | 1 | 339,575 | 253,894 | 339,575 | 253,894 |
| deque | stable | 100 | populate | 100 / entry | 1 | 775,180 | 689,640 | 7,751.80 | 6,896.40 |
| deque | stable | 100 | push_back_batch32 | 32 / entry | 1 | 471,529 | 385,734 | 14,735.28 | 12,054.19 |
| deque | stable | 100 | push_back_single | 1 / entry | 1 | 338,731 | 253,050 | 338,731 | 253,050 |
| deque | stable | 100 | push_front_batch32 | 32 / entry | 1 | 483,032 | 397,237 | 15,094.75 | 12,413.66 |
| deque | stable | 100 | push_front_single | 1 / entry | 1 | 339,099 | 253,418 | 339,099 | 253,418 |
| deque | stable | 100 | read_page_end | 1 / call | 1 | 175,669 | 90,981 | 175,669 | 90,981 |
| deque | stable | 100 | read_page_middle32 | 32 / entry | 1 | 183,206 | 98,518 | 5,725.19 | 3,078.69 |
| deque | stable | 100 | read_page_tail32 | 8 / entry | 1 | 178,111 | 93,436 | 22,263.88 | 11,679.50 |
| deque | stable | 100 | truncate_front_budget256 | 100 / entry | 1 | 373,542 | 287,861 | 3,735.42 | 2,878.61 |
| deque | stable | 100 | truncate_front_budget32 | 32 / entry | 1 | 348,076 | 262,395 | 10,877.38 | 8,199.84 |
| deque | stable | 100 | truncate_front_single | 1 / entry | 1 | 339,028 | 253,347 | 339,028 | 253,347 |
| deque | stable | 10,000 | back | 1 / entry | 1 | 175,795 | 91,120 | 175,795 | 91,120 |
| deque | stable | 10,000 | front | 1 / entry | 1 | 175,769 | 91,094 | 175,769 | 91,094 |
| deque | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 341,215 | 256,641 | 10,662.97 | 8,020.03 |
| deque | stable | 10,000 | get_hit_single | 1 / entry | 1 | 176,481 | 91,806 | 176,481 | 91,806 |
| deque | stable | 10,000 | get_miss_single | 1 / entry | 1 | 94,568 | 9,893 | 94,568 | 9,893 |
| deque | stable | 10,000 | is_empty | 1 / call | 1 | 94,354 | 9,679 | 94,354 | 9,679 |
| deque | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 1,299,814 | 1,215,139 | 259.91 | 242.98 |
| deque | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 2,341,480 | 2,256,805 | 234.15 | 225.68 |
| deque | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 1,299,807 | 1,215,132 | 259.91 | 242.98 |
| deque | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 2,341,473 | 2,256,798 | 234.15 | 225.68 |
| deque | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 1,299,622 | 1,215,037 | 259.87 | 242.96 |
| deque | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 2,341,288 | 2,256,703 | 234.13 | 225.67 |
| deque | stable | 10,000 | iter_from_end | 1 / call | 1 | 175,167 | 90,492 | 175,167 | 90,492 |
| deque | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 264,120 | 179,445 | 8,253.75 | 5,607.66 |
| deque | stable | 10,000 | iter_full | 10,000 / entry | 1 | 2,260,743 | 2,176,068 | 226.07 | 217.61 |
| deque | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 183,491 | 98,816 | 5,734.09 | 3,088 |
| deque | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 262,485 | 177,911 | 8,202.66 | 5,559.72 |
| deque | stable | 10,000 | iter_remaining | 1 / call | 1 | 176,216 | 91,541 | 176,216 | 91,541 |
| deque | stable | 10,000 | iter_size_hint | 1 / call | 1 | 175,931 | 91,256 | 175,931 | 91,256 |
| deque | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 2,141,469 | 2,056,794 | 214.15 | 205.68 |
| deque | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 263,459 | 178,784 | 8,233.09 | 5,587 |
| deque | stable | 10,000 | len | 1 / call | 1 | 94,361 | 9,686 | 94,361 | 9,686 |
| deque | stable | 10,000 | pop_back_batch32 | 32 / entry | 1 | 637,153 | 551,358 | 19,911.03 | 17,229.94 |
| deque | stable | 10,000 | pop_back_single | 1 / entry | 1 | 259,592 | 173,797 | 259,592 | 173,797 |
| deque | stable | 10,000 | pop_front_batch32 | 32 / entry | 1 | 484,364 | 398,569 | 15,136.38 | 12,455.28 |
| deque | stable | 10,000 | pop_front_single | 1 / entry | 1 | 339,800 | 254,005 | 339,800 | 254,005 |
| deque | stable | 10,000 | populate | 10,000 / entry | 20 | 51,278,827 | 49,565,357 | 5,127.88 | 4,956.54 |
| deque | stable | 10,000 | push_back_batch32 | 32 / entry | 1 | 631,819 | 546,024 | 19,744.34 | 17,063.25 |
| deque | stable | 10,000 | push_back_single | 1 / entry | 1 | 507,563 | 421,882 | 507,563 | 421,882 |
| deque | stable | 10,000 | push_front_batch32 | 32 / entry | 1 | 643,322 | 557,527 | 20,103.81 | 17,422.72 |
| deque | stable | 10,000 | push_front_single | 1 / entry | 1 | 339,099 | 253,418 | 339,099 | 253,418 |
| deque | stable | 10,000 | read_page_end | 1 / call | 1 | 175,665 | 90,990 | 175,665 | 90,990 |
| deque | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 262,826 | 178,252 | 8,213.31 | 5,570.38 |
| deque | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 178,222 | 93,661 | 22,277.75 | 11,707.62 |
| deque | stable | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 424,114 | 338,319 | 1,656.70 | 1,321.56 |
| deque | stable | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 350,761 | 264,966 | 10,961.28 | 8,280.19 |
| deque | stable | 10,000 | truncate_front_single | 1 / entry | 1 | 339,253 | 253,458 | 339,253 | 253,458 |
| deque | stable | 100,000 | back | 1 / entry | 1 | 175,795 | 91,120 | 175,795 | 91,120 |
| deque | stable | 100,000 | front | 1 / entry | 1 | 175,769 | 91,094 | 175,769 | 91,094 |
| deque | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 909,435 | 824,861 | 28,419.84 | 25,776.91 |
| deque | stable | 100,000 | get_hit_single | 1 / entry | 1 | 256,755 | 172,080 | 256,755 | 172,080 |
| deque | stable | 100,000 | get_miss_single | 1 / entry | 1 | 94,568 | 9,893 | 94,568 | 9,893 |
| deque | stable | 100,000 | is_empty | 1 / call | 1 | 94,354 | 9,679 | 94,354 | 9,679 |
| deque | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 11,158,705 | 11,074,030 | 223.17 | 221.48 |
| deque | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 22,138,316 | 22,053,641 | 221.38 | 220.54 |
| deque | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 11,158,698 | 11,074,023 | 223.17 | 221.48 |
| deque | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 22,138,309 | 22,053,634 | 221.38 | 220.54 |
| deque | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 11,158,513 | 11,073,928 | 223.17 | 221.47 |
| deque | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 22,138,124 | 22,053,539 | 221.38 | 220.54 |
| deque | stable | 100,000 | iter_from_end | 1 / call | 1 | 175,167 | 90,492 | 175,167 | 90,492 |
| deque | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 263,961 | 179,286 | 8,248.78 | 5,602.69 |
| deque | stable | 100,000 | iter_full | 100,000 / entry | 1 | 21,337,579 | 21,252,904 | 213.38 | 212.53 |
| deque | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 183,491 | 98,816 | 5,734.09 | 3,088 |
| deque | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 262,287 | 177,713 | 8,196.47 | 5,553.53 |
| deque | stable | 100,000 | iter_remaining | 1 / call | 1 | 256,490 | 171,815 | 256,490 | 171,815 |
| deque | stable | 100,000 | iter_size_hint | 1 / call | 1 | 256,205 | 171,530 | 256,205 | 171,530 |
| deque | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 20,138,305 | 20,053,630 | 201.38 | 200.54 |
| deque | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 263,300 | 178,625 | 8,228.12 | 5,582.03 |
| deque | stable | 100,000 | len | 1 / call | 1 | 94,361 | 9,686 | 94,361 | 9,686 |
| deque | stable | 100,000 | pop_back_batch32 | 32 / entry | 1 | 717,487 | 631,692 | 22,421.47 | 19,740.38 |
| deque | stable | 100,000 | pop_back_single | 1 / entry | 1 | 259,592 | 173,797 | 259,592 | 173,797 |
| deque | stable | 100,000 | pop_front_batch32 | 32 / entry | 1 | 564,698 | 478,903 | 17,646.81 | 14,965.72 |
| deque | stable | 100,000 | pop_front_single | 1 / entry | 1 | 339,800 | 254,005 | 339,800 | 254,005 |
| deque | stable | 100,000 | populate | 100,000 / entry | 196 | 550,999,064 | 534,205,562 | 5,509.99 | 5,342.06 |
| deque | stable | 100,000 | push_back_batch32 | 32 / entry | 1 | 632,131 | 546,336 | 19,754.09 | 17,073 |
| deque | stable | 100,000 | push_back_single | 1 / entry | 1 | 418,731 | 333,050 | 418,731 | 333,050 |
| deque | stable | 100,000 | push_front_batch32 | 32 / entry | 1 | 643,634 | 557,839 | 20,113.56 | 17,432.47 |
| deque | stable | 100,000 | push_front_single | 1 / entry | 1 | 339,099 | 253,418 | 339,099 | 253,418 |
| deque | stable | 100,000 | read_page_end | 1 / call | 1 | 175,665 | 90,990 | 175,665 | 90,990 |
| deque | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 262,628 | 178,054 | 8,207.12 | 5,564.19 |
| deque | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 178,222 | 93,661 | 22,277.75 | 11,707.62 |
| deque | stable | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 506,786 | 420,991 | 1,979.63 | 1,644.50 |
| deque | stable | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 431,095 | 345,300 | 13,471.72 | 10,790.62 |
| deque | stable | 100,000 | truncate_front_single | 1 / entry | 1 | 339,253 | 253,458 | 339,253 | 253,458 |
| hash-map | retained | 100 | all_false | 1 / calls | 1 | 106,437 | 21,966 | 106,437 | 21,966 |
| hash-map | retained | 100 | all_true | 1 / calls | 1 | 237,638 | 153,167 | 237,638 | 153,167 |
| hash-map | retained | 100 | any_false | 1 / calls | 1 | 237,690 | 153,219 | 237,690 | 153,219 |
| hash-map | retained | 100 | any_true | 1 / calls | 1 | 112,933 | 28,462 | 112,933 | 28,462 |
| hash-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 468,196 | 382,434 | 4,681.96 | 3,824.34 |
| hash-map | retained | 100 | clear_step32 | 32 / entries | 1 | 222,589 | 136,827 | 6,955.91 | 4,275.84 |
| hash-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 96,661 | 12,190 | 96,661 | 12,190 |
| hash-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 96,513 | 12,042 | 96,513 | 12,042 |
| hash-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 236,784 | 152,313 | 2,367.84 | 1,523.13 |
| hash-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 238,282 | 153,811 | 2,382.82 | 1,538.11 |
| hash-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 188,818 | 103,056 | 188,818 | 103,056 |
| hash-map | retained | 100 | edit_miss_single | 1 / calls | 1 | 102,125 | 16,363 | 102,125 | 16,363 |
| hash-map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 609,641 | 524,024 | 19,051.28 | 16,375.75 |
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
| hash-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 187,831 | 102,069 | 187,831 | 102,069 |
| hash-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 655,567 | 569,836 | 20,486.47 | 17,807.38 |
| hash-map | retained | 100 | insert_new_single | 1 / calls | 1 | 190,233 | 104,471 | 190,233 | 104,471 |
| hash-map | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 190,609 | 104,847 | 190,609 | 104,847 |
| hash-map | retained | 100 | is_empty | 1 / calls | 1 | 93,304 | 8,952 | 93,304 | 8,952 |
| hash-map | retained | 100 | iter_full | 100 / entries | 1 | 239,103 | 154,632 | 2,391.03 | 1,546.32 |
| hash-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 171,187 | 86,461 | 5,349.59 | 2,701.91 |
| hash-map | retained | 100 | keys_full | 100 / entries | 1 | 237,523 | 153,052 | 2,375.23 | 1,530.52 |
| hash-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 236,606 | 152,135 | 2,366.06 | 1,521.35 |
| hash-map | retained | 100 | len | 1 / calls | 1 | 93,311 | 8,959 | 93,311 | 8,959 |
| hash-map | retained | 100 | new_empty | 1 / calls | 1 | 246,682 | 159,419 | 246,682 | 159,419 |
| hash-map | retained | 100 | populate | 100 / entry | 1 | 1,991,826 | 1,906,118 | 19,918.26 | 19,061.18 |
| hash-map | retained | 100 | put_existing_single | 1 / calls | 1 | 187,117 | 101,355 | 187,117 | 101,355 |
| hash-map | retained | 100 | put_new_single | 1 / calls | 1 | 189,519 | 103,757 | 189,519 | 103,757 |
| hash-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 188,240 | 102,478 | 188,240 | 102,478 |
| hash-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,016 | 16,254 | 102,016 | 16,254 |
| hash-map | retained | 100 | replace_hit_single | 1 / calls | 1 | 188,781 | 103,019 | 188,781 | 103,019 |
| hash-map | retained | 100 | replace_miss_single | 1 / calls | 1 | 102,149 | 16,387 | 102,149 | 16,387 |
| hash-map | retained | 100 | storage | 1 / calls | 1 | 92,651 | 8,299 | 92,651 | 8,299 |
| hash-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 187,826 | 102,064 | 187,826 | 102,064 |
| hash-map | retained | 100 | swap_new_single | 1 / calls | 1 | 190,224 | 104,462 | 190,224 | 104,462 |
| hash-map | retained | 100 | take_hit_single | 1 / calls | 1 | 188,200 | 102,438 | 188,200 | 102,438 |
| hash-map | retained | 100 | take_miss_single | 1 / calls | 1 | 101,972 | 16,210 | 101,972 | 16,210 |
| hash-map | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 609,551 | 523,934 | 19,048.47 | 16,372.94 |
| hash-map | retained | 100 | try_next_full | 100 / entries | 1 | 238,906 | 154,435 | 2,389.06 | 1,544.35 |
| hash-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 236,276 | 151,805 | 2,362.76 | 1,518.05 |
| hash-map | retained | 100 | upsert_existing_single | 1 / calls | 1 | 188,378 | 102,616 | 188,378 | 102,616 |
| hash-map | retained | 100 | upsert_new_single | 1 / calls | 1 | 190,771 | 105,009 | 190,771 | 105,009 |
| hash-map | retained | 100 | values_full | 100 / entries | 1 | 238,721 | 154,250 | 2,387.21 | 1,542.50 |
| hash-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 237,667 | 153,196 | 2,376.67 | 1,531.96 |
| hash-map | retained | 10,000 | all_false | 1 / calls | 1 | 195,515 | 111,057 | 195,515 | 111,057 |
| hash-map | retained | 10,000 | all_true | 1 / calls | 1 | 21,413,276 | 21,328,818 | 21,413,276 | 21,328,818 |
| hash-map | retained | 10,000 | any_false | 1 / calls | 1 | 21,423,228 | 21,338,770 | 21,423,228 | 21,338,770 |
| hash-map | retained | 10,000 | any_true | 1 / calls | 1 | 14,523,088 | 14,438,630 | 14,523,088 | 14,438,630 |
| hash-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 87,676,215 | 86,818,606 | 8,767.62 | 8,681.86 |
| hash-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 360,247 | 274,485 | 11,257.72 | 8,577.66 |
| hash-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 257,927 | 173,197 | 257,927 | 173,197 |
| hash-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 258,009 | 173,279 | 258,009 | 173,279 |
| hash-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 21,514,315 | 21,429,857 | 2,151.43 | 2,142.99 |
| hash-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 21,664,313 | 21,579,855 | 2,166.43 | 2,157.99 |
| hash-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 431,297 | 345,535 | 431,297 | 345,535 |
| hash-map | retained | 10,000 | edit_miss_single | 1 / calls | 1 | 265,859 | 180,097 | 265,859 | 180,097 |
| hash-map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 4,267,905 | 4,182,143 | 133,372.03 | 130,691.97 |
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
| hash-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 430,310 | 344,548 | 430,310 | 344,548 |
| hash-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,461,047 | 4,375,430 | 139,407.72 | 136,732.19 |
| hash-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 433,206 | 347,444 | 433,206 | 347,444 |
| hash-map | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 433,318 | 347,556 | 433,318 | 347,556 |
| hash-map | retained | 10,000 | is_empty | 1 / calls | 1 | 93,420 | 9,081 | 93,420 | 9,081 |
| hash-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 21,701,721 | 21,617,263 | 2,170.17 | 2,161.73 |
| hash-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 244,517 | 159,781 | 7,641.16 | 4,993.16 |
| hash-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 21,512,041 | 21,427,583 | 2,151.20 | 2,142.76 |
| hash-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 21,464,637 | 21,380,179 | 2,146.46 | 2,138.02 |
| hash-map | retained | 10,000 | len | 1 / calls | 1 | 93,427 | 9,088 | 93,427 | 9,088 |
| hash-map | retained | 10,000 | new_empty | 1 / calls | 1 | 566,511 | 479,248 | 566,511 | 479,248 |
| hash-map | retained | 10,000 | populate | 10,000 / entry | 20 | 274,335,988 | 272,619,310 | 27,433.60 | 27,261.93 |
| hash-map | retained | 10,000 | put_existing_single | 1 / calls | 1 | 429,596 | 343,834 | 429,596 | 343,834 |
| hash-map | retained | 10,000 | put_new_single | 1 / calls | 1 | 432,492 | 346,730 | 432,492 | 346,730 |
| hash-map | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 529,669 | 443,907 | 529,669 | 443,907 |
| hash-map | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 265,750 | 179,988 | 265,750 | 179,988 |
| hash-map | retained | 10,000 | replace_hit_single | 1 / calls | 1 | 431,260 | 345,498 | 431,260 | 345,498 |
| hash-map | retained | 10,000 | replace_miss_single | 1 / calls | 1 | 265,883 | 180,121 | 265,883 | 180,121 |
| hash-map | retained | 10,000 | storage | 1 / calls | 1 | 92,647 | 8,308 | 92,647 | 8,308 |
| hash-map | retained | 10,000 | swap_existing_single | 1 / calls | 1 | 430,305 | 344,543 | 430,305 | 344,543 |
| hash-map | retained | 10,000 | swap_new_single | 1 / calls | 1 | 433,197 | 347,435 | 433,197 | 347,435 |
| hash-map | retained | 10,000 | take_hit_single | 1 / calls | 1 | 529,629 | 443,867 | 529,629 | 443,867 |
| hash-map | retained | 10,000 | take_miss_single | 1 / calls | 1 | 265,706 | 179,944 | 265,706 | 179,944 |
| hash-map | retained | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 4,272,093 | 4,186,331 | 133,502.91 | 130,822.84 |
| hash-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 21,681,724 | 21,597,266 | 2,168.17 | 2,159.73 |
| hash-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 21,464,307 | 21,379,849 | 2,146.43 | 2,137.98 |
| hash-map | retained | 10,000 | upsert_existing_single | 1 / calls | 1 | 430,857 | 345,095 | 430,857 | 345,095 |
| hash-map | retained | 10,000 | upsert_new_single | 1 / calls | 1 | 433,744 | 347,982 | 433,744 | 347,982 |
| hash-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 21,661,739 | 21,577,281 | 2,166.17 | 2,157.73 |
| hash-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 21,604,298 | 21,519,840 | 2,160.43 | 2,151.98 |
| hash-map | retained | 100,000 | all_false | 1 / calls | 1 | 275,667 | 191,209 | 275,667 | 191,209 |
| hash-map | retained | 100,000 | all_true | 1 / calls | 1 | 124,072,661 | 123,988,203 | 124,072,661 | 123,988,203 |
| hash-map | retained | 100,000 | any_false | 1 / calls | 1 | 124,172,613 | 124,088,155 | 124,172,613 | 124,088,155 |
| hash-map | retained | 100,000 | any_true | 1 / calls | 1 | 36,233,979 | 36,149,536 | 36,233,979 | 36,149,536 |
| hash-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 586,872,431 | 578,467,766 | 5,868.72 | 5,784.68 |
| hash-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 691,921 | 606,159 | 21,622.53 | 18,942.47 |
| hash-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 258,203 | 173,473 | 258,203 | 173,473 |
| hash-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 258,837 | 174,107 | 258,837 | 174,107 |
| hash-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 125,073,956 | 124,989,498 | 1,250.74 | 1,249.89 |
| hash-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 126,573,954 | 126,489,496 | 1,265.74 | 1,264.89 |
| hash-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 437,854 | 352,092 | 437,854 | 352,092 |
| hash-map | retained | 100,000 | edit_miss_single | 1 / calls | 1 | 269,104 | 183,342 | 269,104 | 183,342 |
| hash-map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 6,285,924 | 6,200,162 | 196,435.12 | 193,755.06 |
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
| hash-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 436,867 | 351,105 | 436,867 | 351,105 |
| hash-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,090,533 | 6,004,916 | 190,329.16 | 187,653.62 |
| hash-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 439,054 | 353,292 | 439,054 | 353,292 |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 597,663 | 511,901 | 597,663 | 511,901 |
| hash-map | retained | 100,000 | is_empty | 1 / calls | 1 | 93,420 | 9,081 | 93,420 | 9,081 |
| hash-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 126,971,106 | 126,886,648 | 1,269.71 | 1,268.87 |
| hash-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 411,694 | 326,977 | 12,865.44 | 10,218.03 |
| hash-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 125,071,426 | 124,986,968 | 1,250.71 | 1,249.87 |
| hash-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 124,574,278 | 124,489,820 | 1,245.74 | 1,244.90 |
| hash-map | retained | 100,000 | len | 1 / calls | 1 | 93,427 | 9,088 | 93,427 | 9,088 |
| hash-map | retained | 100,000 | new_empty | 1 / calls | 1 | 568,390 | 481,127 | 568,390 | 481,127 |
| hash-map | retained | 100,000 | populate | 100,000 / entry | 196 | 3,787,058,415 | 3,770,233,731 | 37,870.58 | 37,702.34 |
| hash-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 436,153 | 350,391 | 436,153 | 350,391 |
| hash-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 438,340 | 352,578 | 438,340 | 352,578 |
| hash-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 437,276 | 351,514 | 437,276 | 351,514 |
| hash-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 268,995 | 183,233 | 268,995 | 183,233 |
| hash-map | retained | 100,000 | replace_hit_single | 1 / calls | 1 | 437,817 | 352,055 | 437,817 | 352,055 |
| hash-map | retained | 100,000 | replace_miss_single | 1 / calls | 1 | 269,128 | 183,366 | 269,128 | 183,366 |
| hash-map | retained | 100,000 | storage | 1 / calls | 1 | 92,647 | 8,308 | 92,647 | 8,308 |
| hash-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 436,862 | 351,100 | 436,862 | 351,100 |
| hash-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 439,045 | 353,283 | 439,045 | 353,283 |
| hash-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 437,236 | 351,474 | 437,236 | 351,474 |
| hash-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 268,951 | 183,189 | 268,951 | 183,189 |
| hash-map | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 6,296,056 | 6,210,294 | 196,751.75 | 194,071.69 |
| hash-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 126,771,109 | 126,686,651 | 1,267.71 | 1,266.87 |
| hash-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 124,573,948 | 124,489,490 | 1,245.74 | 1,244.89 |
| hash-map | retained | 100,000 | upsert_existing_single | 1 / calls | 1 | 437,414 | 351,652 | 437,414 | 351,652 |
| hash-map | retained | 100,000 | upsert_new_single | 1 / calls | 1 | 439,592 | 353,830 | 439,592 | 353,830 |
| hash-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 126,571,124 | 126,486,666 | 1,265.71 | 1,264.87 |
| hash-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 125,973,939 | 125,889,481 | 1,259.74 | 1,258.89 |
| hash-map | stable | 100 | all_false | 1 / calls | 1 | 190,884 | 106,311 | 190,884 | 106,311 |
| hash-map | stable | 100 | all_true | 1 / calls | 1 | 335,150 | 250,577 | 335,150 | 250,577 |
| hash-map | stable | 100 | any_false | 1 / calls | 1 | 335,202 | 250,629 | 335,202 | 250,629 |
| hash-map | stable | 100 | any_true | 1 / calls | 1 | 198,251 | 113,678 | 198,251 | 113,678 |
| hash-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 473,898 | 387,803 | 4,738.98 | 3,878.03 |
| hash-map | stable | 100 | clear_step32 | 32 / entries | 1 | 389,569 | 303,474 | 12,174.03 | 9,483.56 |
| hash-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 181,119 | 96,546 | 181,119 | 96,546 |
| hash-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 180,971 | 96,398 | 180,971 | 96,398 |
| hash-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 334,296 | 249,723 | 3,342.96 | 2,497.23 |
| hash-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 335,794 | 251,221 | 3,357.94 | 2,512.21 |
| hash-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 353,829 | 267,734 | 353,829 | 267,734 |
| hash-map | stable | 100 | edit_miss_single | 1 / calls | 1 | 187,229 | 101,134 | 187,229 | 101,134 |
| hash-map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 823,757 | 737,773 | 25,742.41 | 23,055.41 |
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
| hash-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 352,842 | 266,747 | 352,842 | 266,747 |
| hash-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 868,859 | 782,761 | 27,151.84 | 24,461.28 |
| hash-map | stable | 100 | insert_new_single | 1 / calls | 1 | 355,229 | 269,134 | 355,229 | 269,134 |
| hash-map | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 355,605 | 269,510 | 355,605 | 269,510 |
| hash-map | stable | 100 | is_empty | 1 / calls | 1 | 94,347 | 9,659 | 94,347 | 9,659 |
| hash-map | stable | 100 | iter_full | 100 / entries | 1 | 336,615 | 252,042 | 3,366.15 | 2,520.42 |
| hash-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 260,243 | 175,161 | 8,132.59 | 5,473.78 |
| hash-map | stable | 100 | keys_full | 100 / entries | 1 | 335,035 | 250,462 | 3,350.35 | 2,504.62 |
| hash-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 334,118 | 249,545 | 3,341.18 | 2,495.45 |
| hash-map | stable | 100 | len | 1 / calls | 1 | 94,354 | 9,666 | 94,354 | 9,666 |
| hash-map | stable | 100 | new_empty | 1 / calls | 1 | 402,277 | 314,678 | 402,277 | 314,678 |
| hash-map | stable | 100 | populate | 100 / entry | 1 | 2,101,607 | 2,015,553 | 21,016.07 | 20,155.53 |
| hash-map | stable | 100 | put_existing_single | 1 / calls | 1 | 352,128 | 266,033 | 352,128 | 266,033 |
| hash-map | stable | 100 | put_new_single | 1 / calls | 1 | 354,515 | 268,420 | 354,515 | 268,420 |
| hash-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 353,251 | 267,156 | 353,251 | 267,156 |
| hash-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 187,120 | 101,025 | 187,120 | 101,025 |
| hash-map | stable | 100 | replace_hit_single | 1 / calls | 1 | 353,792 | 267,697 | 353,792 | 267,697 |
| hash-map | stable | 100 | replace_miss_single | 1 / calls | 1 | 187,253 | 101,158 | 187,253 | 101,158 |
| hash-map | stable | 100 | storage | 1 / calls | 1 | 93,694 | 9,006 | 93,694 | 9,006 |
| hash-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 352,837 | 266,742 | 352,837 | 266,742 |
| hash-map | stable | 100 | swap_new_single | 1 / calls | 1 | 355,220 | 269,125 | 355,220 | 269,125 |
| hash-map | stable | 100 | take_hit_single | 1 / calls | 1 | 353,211 | 267,116 | 353,211 | 267,116 |
| hash-map | stable | 100 | take_miss_single | 1 / calls | 1 | 187,076 | 100,981 | 187,076 | 100,981 |
| hash-map | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 823,667 | 737,683 | 25,739.59 | 23,052.59 |
| hash-map | stable | 100 | try_next_full | 100 / entries | 1 | 336,418 | 251,845 | 3,364.18 | 2,518.45 |
| hash-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 333,788 | 249,215 | 3,337.88 | 2,492.15 |
| hash-map | stable | 100 | upsert_existing_single | 1 / calls | 1 | 353,389 | 267,294 | 353,389 | 267,294 |
| hash-map | stable | 100 | upsert_new_single | 1 / calls | 1 | 355,767 | 269,672 | 355,767 | 269,672 |
| hash-map | stable | 100 | values_full | 100 / entries | 1 | 336,233 | 251,660 | 3,362.33 | 2,516.60 |
| hash-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 335,179 | 250,606 | 3,351.79 | 2,506.06 |
| hash-map | stable | 10,000 | all_false | 1 / calls | 1 | 200,848 | 116,288 | 200,848 | 116,288 |
| hash-map | stable | 10,000 | all_true | 1 / calls | 1 | 24,447,076 | 24,362,516 | 24,447,076 | 24,362,516 |
| hash-map | stable | 10,000 | any_false | 1 / calls | 1 | 24,457,028 | 24,372,468 | 24,457,028 | 24,372,468 |
| hash-map | stable | 10,000 | any_true | 1 / calls | 1 | 16,459,296 | 16,374,736 | 16,459,296 | 16,374,736 |
| hash-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 89,764,244 | 88,903,195 | 8,976.42 | 8,890.32 |
| hash-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 524,831 | 438,723 | 16,400.97 | 13,710.09 |
| hash-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 184,131 | 99,299 | 184,131 | 99,299 |
| hash-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 184,213 | 99,381 | 184,213 | 99,381 |
| hash-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 24,548,115 | 24,463,555 | 2,454.81 | 2,446.36 |
| hash-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 24,698,113 | 24,613,553 | 2,469.81 | 2,461.36 |
| hash-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 438,054 | 351,946 | 438,054 | 351,946 |
| hash-map | stable | 10,000 | edit_miss_single | 1 / calls | 1 | 192,709 | 106,601 | 192,709 | 106,601 |
| hash-map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 4,293,155 | 4,207,026 | 134,161.09 | 131,469.56 |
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
| hash-map | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 437,067 | 350,959 | 437,067 | 350,959 |
| hash-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,882,214 | 4,796,255 | 152,569.19 | 149,882.97 |
| hash-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 439,963 | 353,855 | 439,963 | 353,855 |
| hash-map | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 440,075 | 353,967 | 440,075 | 353,967 |
| hash-map | stable | 10,000 | is_empty | 1 / calls | 1 | 94,463 | 9,788 | 94,463 | 9,788 |
| hash-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 24,735,521 | 24,650,961 | 2,473.55 | 2,465.10 |
| hash-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 250,104 | 165,012 | 7,815.75 | 5,156.62 |
| hash-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 24,545,841 | 24,461,281 | 2,454.58 | 2,446.13 |
| hash-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 24,498,437 | 24,413,877 | 2,449.84 | 2,441.39 |
| hash-map | stable | 10,000 | len | 1 / calls | 1 | 94,470 | 9,795 | 94,470 | 9,795 |
| hash-map | stable | 10,000 | new_empty | 1 / calls | 1 | 402,281 | 314,682 | 402,281 | 314,682 |
| hash-map | stable | 10,000 | populate | 10,000 / entry | 20 | 302,027,595 | 300,303,710 | 30,202.76 | 30,030.37 |
| hash-map | stable | 10,000 | put_existing_single | 1 / calls | 1 | 436,353 | 350,245 | 436,353 | 350,245 |
| hash-map | stable | 10,000 | put_new_single | 1 / calls | 1 | 439,249 | 353,141 | 439,249 | 353,141 |
| hash-map | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 698,937 | 612,829 | 698,937 | 612,829 |
| hash-map | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 192,600 | 106,492 | 192,600 | 106,492 |
| hash-map | stable | 10,000 | replace_hit_single | 1 / calls | 1 | 438,017 | 351,909 | 438,017 | 351,909 |
| hash-map | stable | 10,000 | replace_miss_single | 1 / calls | 1 | 192,733 | 106,625 | 192,733 | 106,625 |
| hash-map | stable | 10,000 | storage | 1 / calls | 1 | 93,690 | 9,015 | 93,690 | 9,015 |
| hash-map | stable | 10,000 | swap_existing_single | 1 / calls | 1 | 437,062 | 350,954 | 437,062 | 350,954 |
| hash-map | stable | 10,000 | swap_new_single | 1 / calls | 1 | 439,954 | 353,846 | 439,954 | 353,846 |
| hash-map | stable | 10,000 | take_hit_single | 1 / calls | 1 | 698,897 | 612,789 | 698,897 | 612,789 |
| hash-map | stable | 10,000 | take_miss_single | 1 / calls | 1 | 192,556 | 106,448 | 192,556 | 106,448 |
| hash-map | stable | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 4,282,952 | 4,196,844 | 133,842.25 | 131,151.38 |
| hash-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 24,715,524 | 24,630,964 | 2,471.55 | 2,463.10 |
| hash-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 24,498,107 | 24,413,547 | 2,449.81 | 2,441.35 |
| hash-map | stable | 10,000 | upsert_existing_single | 1 / calls | 1 | 437,614 | 351,506 | 437,614 | 351,506 |
| hash-map | stable | 10,000 | upsert_new_single | 1 / calls | 1 | 440,501 | 354,393 | 440,501 | 354,393 |
| hash-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 24,695,539 | 24,610,979 | 2,469.55 | 2,461.10 |
| hash-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 24,638,098 | 24,553,538 | 2,463.81 | 2,455.35 |
| hash-map | stable | 100,000 | all_false | 1 / calls | 1 | 201,871 | 117,311 | 201,871 | 117,311 |
| hash-map | stable | 100,000 | all_true | 1 / calls | 1 | 130,849,887 | 130,765,327 | 130,849,887 | 130,765,327 |
| hash-map | stable | 100,000 | any_false | 1 / calls | 1 | 130,949,839 | 130,865,279 | 130,949,839 | 130,865,279 |
| hash-map | stable | 100,000 | any_true | 1 / calls | 1 | 37,537,630 | 37,453,085 | 37,537,630 | 37,453,085 |
| hash-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 597,362,057 | 588,923,504 | 5,973.62 | 5,889.24 |
| hash-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 858,067 | 771,959 | 26,814.59 | 24,123.72 |
| hash-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 184,407 | 99,575 | 184,407 | 99,575 |
| hash-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 185,041 | 100,209 | 185,041 | 100,209 |
| hash-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 131,851,182 | 131,766,622 | 1,318.51 | 1,317.67 |
| hash-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 133,351,180 | 133,266,620 | 1,333.51 | 1,332.67 |
| hash-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 444,096 | 357,988 | 444,096 | 357,988 |
| hash-map | stable | 100,000 | edit_miss_single | 1 / calls | 1 | 195,439 | 109,331 | 195,439 | 109,331 |
| hash-map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 6,156,299 | 6,070,170 | 192,384.34 | 189,692.81 |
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
| hash-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 443,109 | 357,001 | 443,109 | 357,001 |
| hash-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,341,933 | 6,255,974 | 198,185.41 | 195,499.19 |
| hash-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 444,220 | 358,112 | 444,220 | 358,112 |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 443,922 | 357,814 | 443,922 | 357,814 |
| hash-map | stable | 100,000 | is_empty | 1 / calls | 1 | 94,463 | 9,788 | 94,463 | 9,788 |
| hash-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 133,748,332 | 133,663,772 | 1,337.48 | 1,336.64 |
| hash-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 259,023 | 173,950 | 8,094.47 | 5,435.94 |
| hash-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 131,848,652 | 131,764,092 | 1,318.49 | 1,317.64 |
| hash-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 131,351,504 | 131,266,944 | 1,313.52 | 1,312.67 |
| hash-map | stable | 100,000 | len | 1 / calls | 1 | 94,470 | 9,795 | 94,470 | 9,795 |
| hash-map | stable | 100,000 | new_empty | 1 / calls | 1 | 402,281 | 314,682 | 402,281 | 314,682 |
| hash-map | stable | 100,000 | populate | 100,000 / entry | 196 | 4,153,052,859 | 4,136,157,090 | 41,530.53 | 41,361.57 |
| hash-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 442,395 | 356,287 | 442,395 | 356,287 |
| hash-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 443,506 | 357,398 | 443,506 | 357,398 |
| hash-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 443,518 | 357,410 | 443,518 | 357,410 |
| hash-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 195,330 | 109,222 | 195,330 | 109,222 |
| hash-map | stable | 100,000 | replace_hit_single | 1 / calls | 1 | 444,059 | 357,951 | 444,059 | 357,951 |
| hash-map | stable | 100,000 | replace_miss_single | 1 / calls | 1 | 195,463 | 109,355 | 195,463 | 109,355 |
| hash-map | stable | 100,000 | storage | 1 / calls | 1 | 93,690 | 9,015 | 93,690 | 9,015 |
| hash-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 443,104 | 356,996 | 443,104 | 356,996 |
| hash-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 444,211 | 358,103 | 444,211 | 358,103 |
| hash-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 443,478 | 357,370 | 443,478 | 357,370 |
| hash-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 195,286 | 109,178 | 195,286 | 109,178 |
| hash-map | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 6,125,681 | 6,039,573 | 191,427.53 | 188,736.66 |
| hash-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 133,548,335 | 133,463,775 | 1,335.48 | 1,334.64 |
| hash-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 131,351,174 | 131,266,614 | 1,313.51 | 1,312.67 |
| hash-map | stable | 100,000 | upsert_existing_single | 1 / calls | 1 | 443,656 | 357,548 | 443,656 | 357,548 |
| hash-map | stable | 100,000 | upsert_new_single | 1 / calls | 1 | 444,758 | 358,650 | 444,758 | 358,650 |
| hash-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 133,348,350 | 133,263,790 | 1,333.48 | 1,332.64 |
| hash-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 132,751,165 | 132,666,605 | 1,327.51 | 1,326.67 |
| hash-set | retained | 100 | all_false | 1 / calls | 1 | 106,381 | 21,910 | 106,381 | 21,910 |
| hash-set | retained | 100 | all_true | 1 / calls | 1 | 229,480 | 145,009 | 229,480 | 145,009 |
| hash-set | retained | 100 | any_false | 1 / calls | 1 | 229,522 | 145,051 | 229,522 | 145,051 |
| hash-set | retained | 100 | any_true | 1 / calls | 1 | 112,541 | 28,070 | 112,541 | 28,070 |
| hash-set | retained | 100 | clear_all_bounded | 100 / entries | 1 | 468,248 | 382,486 | 4,682.48 | 3,824.86 |
| hash-set | retained | 100 | clear_step32 | 32 / entries | 1 | 222,641 | 136,879 | 6,957.53 | 4,277.47 |
| hash-set | retained | 100 | contains_hit_batch32 | 32 / keys | 1 | 178,869 | 94,164 | 5,589.66 | 2,942.62 |
| hash-set | retained | 100 | contains_hit_single | 1 / calls | 1 | 96,681 | 12,210 | 96,681 | 12,210 |
| hash-set | retained | 100 | contains_miss_batch32 | 32 / keys | 1 | 180,021 | 95,316 | 5,625.66 | 2,978.62 |
| hash-set | retained | 100 | contains_miss_single | 1 / calls | 1 | 96,533 | 12,062 | 96,533 | 12,062 |
| hash-set | retained | 100 | extend_mixed32 | 32 / entries | 1 | 509,313 | 423,696 | 15,916.03 | 13,240.50 |
| hash-set | retained | 100 | find_hit | 1 / calls | 1 | 112,546 | 28,075 | 112,546 | 28,075 |
| hash-set | retained | 100 | find_miss | 1 / calls | 1 | 229,530 | 145,059 | 229,530 | 145,059 |
| hash-set | retained | 100 | fold_full | 100 / entries | 1 | 228,791 | 144,320 | 2,287.91 | 1,443.20 |
| hash-set | retained | 100 | for_each_full | 100 / entries | 1 | 229,674 | 145,203 | 2,296.74 | 1,452.03 |
| hash-set | retained | 100 | get_hit_single | 1 / calls | 1 | 96,725 | 12,254 | 96,725 | 12,254 |
| hash-set | retained | 100 | get_miss_single | 1 / calls | 1 | 96,551 | 12,080 | 96,551 | 12,080 |
| hash-set | retained | 100 | insert_existing_single | 1 / calls | 1 | 102,156 | 16,394 | 102,156 | 16,394 |
| hash-set | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 639,233 | 553,502 | 19,976.03 | 17,296.94 |
| hash-set | retained | 100 | insert_new_single | 1 / calls | 1 | 189,740 | 103,978 | 189,740 | 103,978 |
| hash-set | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 190,116 | 104,354 | 190,116 | 104,354 |
| hash-set | retained | 100 | is_empty | 1 / calls | 1 | 93,306 | 8,954 | 93,306 | 8,954 |
| hash-set | retained | 100 | iter_full | 100 / entries | 1 | 229,619 | 145,148 | 2,296.19 | 1,451.48 |
| hash-set | retained | 100 | iter_prefix32 | 32 / entries | 1 | 149,403 | 64,932 | 4,668.84 | 2,029.12 |
| hash-set | retained | 100 | len | 1 / calls | 1 | 93,315 | 8,963 | 93,315 | 8,963 |
| hash-set | retained | 100 | new_empty | 1 / calls | 1 | 246,708 | 159,445 | 246,708 | 159,445 |
| hash-set | retained | 100 | populate | 100 / entry | 1 | 1,948,003 | 1,862,272 | 19,480.03 | 18,622.72 |
| hash-set | retained | 100 | remove_hit_single | 1 / calls | 1 | 188,239 | 102,477 | 188,239 | 102,477 |
| hash-set | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,017 | 16,255 | 102,017 | 16,255 |
| hash-set | retained | 100 | storage | 1 / calls | 1 | 92,671 | 8,319 | 92,671 | 8,319 |
| hash-set | retained | 100 | take_hit_single | 1 / calls | 1 | 190,707 | 104,945 | 190,707 | 104,945 |
| hash-set | retained | 100 | take_miss_single | 1 / calls | 1 | 98,129 | 12,367 | 98,129 | 12,367 |
| hash-set | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 509,311 | 423,694 | 15,915.97 | 13,240.44 |
| hash-set | retained | 100 | try_next_full | 100 / entries | 1 | 228,629 | 144,158 | 2,286.29 | 1,441.58 |
| hash-set | retained | 10,000 | all_false | 1 / calls | 1 | 195,326 | 110,868 | 195,326 | 110,868 |
| hash-set | retained | 10,000 | all_true | 1 / calls | 1 | 20,599,781 | 20,515,323 | 20,599,781 | 20,515,323 |
| hash-set | retained | 10,000 | any_false | 1 / calls | 1 | 20,609,723 | 20,525,265 | 20,609,723 | 20,525,265 |
| hash-set | retained | 10,000 | any_true | 1 / calls | 1 | 14,020,428 | 13,935,970 | 14,020,428 | 13,935,970 |
| hash-set | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 87,676,735 | 86,819,126 | 8,767.67 | 8,681.91 |
| hash-set | retained | 10,000 | clear_step32 | 32 / entries | 1 | 360,299 | 274,537 | 11,259.34 | 8,579.28 |
| hash-set | retained | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 2,126,894 | 2,042,164 | 66,465.44 | 63,817.62 |
| hash-set | retained | 10,000 | contains_hit_single | 1 / calls | 1 | 257,451 | 172,993 | 257,451 | 172,993 |
| hash-set | retained | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 1,889,272 | 1,804,542 | 59,039.75 | 56,391.94 |
| hash-set | retained | 10,000 | contains_miss_single | 1 / calls | 1 | 257,533 | 173,075 | 257,533 | 173,075 |
| hash-set | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,439,289 | 3,353,527 | 107,477.78 | 104,797.72 |
| hash-set | retained | 10,000 | find_hit | 1 / calls | 1 | 14,020,433 | 13,935,975 | 14,020,433 | 13,935,975 |
| hash-set | retained | 10,000 | find_miss | 1 / calls | 1 | 20,609,731 | 20,525,273 | 20,609,731 | 20,525,273 |
| hash-set | retained | 10,000 | fold_full | 10,000 / entries | 1 | 20,598,972 | 20,514,514 | 2,059.90 | 2,051.45 |
| hash-set | retained | 10,000 | for_each_full | 10,000 / entries | 1 | 20,679,055 | 20,594,597 | 2,067.91 | 2,059.46 |
| hash-set | retained | 10,000 | get_hit_single | 1 / calls | 1 | 257,495 | 173,037 | 257,495 | 173,037 |
| hash-set | retained | 10,000 | get_miss_single | 1 / calls | 1 | 257,551 | 173,093 | 257,551 | 173,093 |
| hash-set | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 265,005 | 179,243 | 265,005 | 179,243 |
| hash-set | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,444,433 | 4,358,816 | 138,888.53 | 136,213 |
| hash-set | retained | 10,000 | insert_new_single | 1 / calls | 1 | 432,713 | 346,951 | 432,713 | 346,951 |
| hash-set | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 432,825 | 347,063 | 432,825 | 347,063 |
| hash-set | retained | 10,000 | is_empty | 1 / calls | 1 | 93,422 | 9,083 | 93,422 | 9,083 |
| hash-set | retained | 10,000 | iter_full | 10,000 / entries | 1 | 20,748,300 | 20,663,842 | 2,074.83 | 2,066.38 |
| hash-set | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 221,986 | 137,629 | 6,937.06 | 4,300.91 |
| hash-set | retained | 10,000 | len | 1 / calls | 1 | 93,431 | 9,092 | 93,431 | 9,092 |
| hash-set | retained | 10,000 | new_empty | 1 / calls | 1 | 566,537 | 479,274 | 566,537 | 479,274 |
| hash-set | retained | 10,000 | populate | 10,000 / entry | 20 | 269,655,401 | 267,940,715 | 26,965.54 | 26,794.07 |
| hash-set | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 529,697 | 443,935 | 529,697 | 443,935 |
| hash-set | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 265,751 | 179,989 | 265,751 | 179,989 |
| hash-set | retained | 10,000 | storage | 1 / calls | 1 | 92,667 | 8,328 | 92,667 | 8,328 |
| hash-set | retained | 10,000 | take_hit_single | 1 / calls | 1 | 532,943 | 447,181 | 532,943 | 447,181 |
| hash-set | retained | 10,000 | take_miss_single | 1 / calls | 1 | 259,137 | 173,375 | 259,137 | 173,375 |
| hash-set | retained | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,443,565 | 3,357,803 | 107,611.41 | 104,931.34 |
| hash-set | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 20,648,310 | 20,563,852 | 2,064.83 | 2,056.39 |
| hash-set | retained | 100,000 | all_false | 1 / calls | 1 | 275,588 | 191,130 | 275,588 | 191,130 |
| hash-set | retained | 100,000 | all_true | 1 / calls | 1 | 115,964,980 | 115,880,522 | 115,964,980 | 115,880,522 |
| hash-set | retained | 100,000 | any_false | 1 / calls | 1 | 116,064,922 | 115,980,464 | 116,064,922 | 115,980,464 |
| hash-set | retained | 100,000 | any_true | 1 / calls | 1 | 34,195,111 | 34,110,668 | 34,195,111 | 34,110,668 |
| hash-set | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 586,877,527 | 578,472,862 | 5,868.78 | 5,784.73 |
| hash-set | retained | 100,000 | clear_step32 | 32 / entries | 1 | 691,973 | 606,211 | 21,624.16 | 18,944.09 |
| hash-set | retained | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 2,302,096 | 2,217,366 | 71,940.50 | 69,292.69 |
| hash-set | retained | 100,000 | contains_hit_single | 1 / calls | 1 | 257,727 | 173,269 | 257,727 | 173,269 |
| hash-set | retained | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 2,556,960 | 2,472,230 | 79,905 | 77,257.19 |
| hash-set | retained | 100,000 | contains_miss_single | 1 / calls | 1 | 258,361 | 173,903 | 258,361 | 173,903 |
| hash-set | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 5,049,617 | 4,963,855 | 157,800.53 | 155,120.47 |
| hash-set | retained | 100,000 | find_hit | 1 / calls | 1 | 34,195,116 | 34,110,673 | 34,195,116 | 34,110,673 |
| hash-set | retained | 100,000 | find_miss | 1 / calls | 1 | 116,064,930 | 115,980,472 | 116,064,930 | 115,980,472 |
| hash-set | retained | 100,000 | fold_full | 100,000 / entries | 1 | 115,964,171 | 115,879,713 | 1,159.64 | 1,158.80 |
| hash-set | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 116,764,254 | 116,679,796 | 1,167.64 | 1,166.80 |
| hash-set | retained | 100,000 | get_hit_single | 1 / calls | 1 | 257,771 | 173,313 | 257,771 | 173,313 |
| hash-set | retained | 100,000 | get_miss_single | 1 / calls | 1 | 258,379 | 173,921 | 258,379 | 173,921 |
| hash-set | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 269,564 | 183,802 | 269,564 | 183,802 |
| hash-set | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,074,209 | 5,988,592 | 189,819.03 | 187,143.50 |
| hash-set | retained | 100,000 | insert_new_single | 1 / calls | 1 | 438,561 | 352,799 | 438,561 | 352,799 |
| hash-set | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 597,170 | 511,408 | 597,170 | 511,408 |
| hash-set | retained | 100,000 | is_empty | 1 / calls | 1 | 93,422 | 9,083 | 93,422 | 9,083 |
| hash-set | retained | 100,000 | iter_full | 100,000 / entries | 1 | 117,463,499 | 117,379,041 | 1,174.63 | 1,173.79 |
| hash-set | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 389,467 | 305,110 | 12,170.84 | 9,534.69 |
| hash-set | retained | 100,000 | len | 1 / calls | 1 | 93,431 | 9,092 | 93,431 | 9,092 |
| hash-set | retained | 100,000 | new_empty | 1 / calls | 1 | 568,416 | 481,153 | 568,416 | 481,153 |
| hash-set | retained | 100,000 | populate | 100,000 / entry | 196 | 3,740,402,228 | 3,723,598,368 | 37,404.02 | 37,235.98 |
| hash-set | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 437,275 | 351,513 | 437,275 | 351,513 |
| hash-set | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 268,996 | 183,234 | 268,996 | 183,234 |
| hash-set | retained | 100,000 | storage | 1 / calls | 1 | 92,667 | 8,328 | 92,667 | 8,328 |
| hash-set | retained | 100,000 | take_hit_single | 1 / calls | 1 | 440,797 | 355,035 | 440,797 | 355,035 |
| hash-set | retained | 100,000 | take_miss_single | 1 / calls | 1 | 259,965 | 174,203 | 259,965 | 174,203 |
| hash-set | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 5,059,837 | 4,974,075 | 158,119.91 | 155,439.84 |
| hash-set | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 116,463,509 | 116,379,051 | 1,164.64 | 1,163.79 |
| hash-set | stable | 100 | all_false | 1 / calls | 1 | 190,828 | 106,255 | 190,828 | 106,255 |
| hash-set | stable | 100 | all_true | 1 / calls | 1 | 326,992 | 242,419 | 326,992 | 242,419 |
| hash-set | stable | 100 | any_false | 1 / calls | 1 | 327,034 | 242,461 | 327,034 | 242,461 |
| hash-set | stable | 100 | any_true | 1 / calls | 1 | 197,859 | 113,286 | 197,859 | 113,286 |
| hash-set | stable | 100 | clear_all_bounded | 100 / entries | 1 | 473,961 | 387,866 | 4,739.61 | 3,878.66 |
| hash-set | stable | 100 | clear_step32 | 32 / entries | 1 | 389,632 | 303,537 | 12,176 | 9,485.53 |
| hash-set | stable | 100 | contains_hit_batch32 | 32 / keys | 1 | 316,155 | 231,348 | 9,879.84 | 7,229.62 |
| hash-set | stable | 100 | contains_hit_single | 1 / calls | 1 | 181,143 | 96,570 | 181,143 | 96,570 |
| hash-set | stable | 100 | contains_miss_batch32 | 32 / keys | 1 | 317,307 | 232,500 | 9,915.84 | 7,265.62 |
| hash-set | stable | 100 | contains_miss_single | 1 / calls | 1 | 180,995 | 96,422 | 180,995 | 96,422 |
| hash-set | stable | 100 | extend_mixed32 | 32 / entries | 1 | 724,928 | 638,944 | 22,654 | 19,967 |
| hash-set | stable | 100 | find_hit | 1 / calls | 1 | 197,864 | 113,291 | 197,864 | 113,291 |
| hash-set | stable | 100 | find_miss | 1 / calls | 1 | 327,042 | 242,469 | 327,042 | 242,469 |
| hash-set | stable | 100 | fold_full | 100 / entries | 1 | 326,303 | 241,730 | 3,263.03 | 2,417.30 |
| hash-set | stable | 100 | for_each_full | 100 / entries | 1 | 327,186 | 242,613 | 3,271.86 | 2,426.13 |
| hash-set | stable | 100 | get_hit_single | 1 / calls | 1 | 181,187 | 96,614 | 181,187 | 96,614 |
| hash-set | stable | 100 | get_miss_single | 1 / calls | 1 | 181,013 | 96,440 | 181,013 | 96,440 |
| hash-set | stable | 100 | insert_existing_single | 1 / calls | 1 | 187,271 | 101,176 | 187,271 | 101,176 |
| hash-set | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 852,536 | 766,438 | 26,641.75 | 23,951.19 |
| hash-set | stable | 100 | insert_new_single | 1 / calls | 1 | 354,747 | 268,652 | 354,747 | 268,652 |
| hash-set | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 355,123 | 269,028 | 355,123 | 269,028 |
| hash-set | stable | 100 | is_empty | 1 / calls | 1 | 94,349 | 9,661 | 94,349 | 9,661 |
| hash-set | stable | 100 | iter_full | 100 / entries | 1 | 327,131 | 242,558 | 3,271.31 | 2,425.58 |
| hash-set | stable | 100 | iter_prefix32 | 32 / entries | 1 | 238,205 | 153,632 | 7,443.91 | 4,801 |
| hash-set | stable | 100 | len | 1 / calls | 1 | 94,358 | 9,670 | 94,358 | 9,670 |
| hash-set | stable | 100 | new_empty | 1 / calls | 1 | 402,303 | 314,704 | 402,303 | 314,704 |
| hash-set | stable | 100 | populate | 100 / entry | 1 | 2,056,596 | 1,970,519 | 20,565.96 | 19,705.19 |
| hash-set | stable | 100 | remove_hit_single | 1 / calls | 1 | 353,261 | 267,166 | 353,261 | 267,166 |
| hash-set | stable | 100 | remove_miss_single | 1 / calls | 1 | 187,132 | 101,037 | 187,132 | 101,037 |
| hash-set | stable | 100 | storage | 1 / calls | 1 | 93,714 | 9,026 | 93,714 | 9,026 |
| hash-set | stable | 100 | take_hit_single | 1 / calls | 1 | 357,406 | 271,311 | 357,406 | 271,311 |
| hash-set | stable | 100 | take_miss_single | 1 / calls | 1 | 183,244 | 97,149 | 183,244 | 97,149 |
| hash-set | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 724,926 | 638,942 | 22,653.94 | 19,966.94 |
| hash-set | stable | 100 | try_next_full | 100 / entries | 1 | 326,141 | 241,568 | 3,261.41 | 2,415.68 |
| hash-set | stable | 10,000 | all_false | 1 / calls | 1 | 200,659 | 116,099 | 200,659 | 116,099 |
| hash-set | stable | 10,000 | all_true | 1 / calls | 1 | 23,633,581 | 23,549,021 | 23,633,581 | 23,549,021 |
| hash-set | stable | 10,000 | any_false | 1 / calls | 1 | 23,643,523 | 23,558,963 | 23,643,523 | 23,558,963 |
| hash-set | stable | 10,000 | any_true | 1 / calls | 1 | 15,956,636 | 15,872,076 | 15,956,636 | 15,872,076 |
| hash-set | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 89,764,874 | 88,903,825 | 8,976.49 | 8,890.38 |
| hash-set | stable | 10,000 | clear_step32 | 32 / entries | 1 | 524,894 | 438,786 | 16,402.94 | 13,712.06 |
| hash-set | stable | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 556,560 | 471,608 | 17,392.50 | 14,737.75 |
| hash-set | stable | 10,000 | contains_hit_single | 1 / calls | 1 | 183,655 | 99,095 | 183,655 | 99,095 |
| hash-set | stable | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 715,454 | 630,502 | 22,357.94 | 19,703.19 |
| hash-set | stable | 10,000 | contains_miss_single | 1 / calls | 1 | 183,737 | 99,177 | 183,737 | 99,177 |
| hash-set | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 2,826,038 | 2,739,909 | 88,313.69 | 85,622.16 |
| hash-set | stable | 10,000 | find_hit | 1 / calls | 1 | 15,956,641 | 15,872,081 | 15,956,641 | 15,872,081 |
| hash-set | stable | 10,000 | find_miss | 1 / calls | 1 | 23,643,531 | 23,558,971 | 23,643,531 | 23,558,971 |
| hash-set | stable | 10,000 | fold_full | 10,000 / entries | 1 | 23,632,772 | 23,548,212 | 2,363.28 | 2,354.82 |
| hash-set | stable | 10,000 | for_each_full | 10,000 / entries | 1 | 23,712,855 | 23,628,295 | 2,371.29 | 2,362.83 |
| hash-set | stable | 10,000 | get_hit_single | 1 / calls | 1 | 183,699 | 99,139 | 183,699 | 99,139 |
| hash-set | stable | 10,000 | get_miss_single | 1 / calls | 1 | 183,755 | 99,195 | 183,755 | 99,195 |
| hash-set | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 191,866 | 105,758 | 191,866 | 105,758 |
| hash-set | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,865,611 | 4,779,652 | 152,050.34 | 149,364.12 |
| hash-set | stable | 10,000 | insert_new_single | 1 / calls | 1 | 439,481 | 353,373 | 439,481 | 353,373 |
| hash-set | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 439,593 | 353,485 | 439,593 | 353,485 |
| hash-set | stable | 10,000 | is_empty | 1 / calls | 1 | 94,465 | 9,790 | 94,465 | 9,790 |
| hash-set | stable | 10,000 | iter_full | 10,000 / entries | 1 | 23,782,100 | 23,697,540 | 2,378.21 | 2,369.75 |
| hash-set | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 227,319 | 142,860 | 7,103.72 | 4,464.38 |
| hash-set | stable | 10,000 | len | 1 / calls | 1 | 94,474 | 9,799 | 94,474 | 9,799 |
| hash-set | stable | 10,000 | new_empty | 1 / calls | 1 | 402,307 | 314,708 | 402,307 | 314,708 |
| hash-set | stable | 10,000 | populate | 10,000 / entry | 20 | 297,099,726 | 295,377,833 | 29,709.97 | 29,537.78 |
| hash-set | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 698,976 | 612,868 | 698,976 | 612,868 |
| hash-set | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 192,612 | 106,504 | 192,612 | 106,504 |
| hash-set | stable | 10,000 | storage | 1 / calls | 1 | 93,710 | 9,035 | 93,710 | 9,035 |
| hash-set | stable | 10,000 | take_hit_single | 1 / calls | 1 | 705,641 | 619,533 | 705,641 | 619,533 |
| hash-set | stable | 10,000 | take_miss_single | 1 / calls | 1 | 185,998 | 99,890 | 185,998 | 99,890 |
| hash-set | stable | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 2,815,923 | 2,729,815 | 87,997.59 | 85,306.72 |
| hash-set | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 23,682,110 | 23,597,550 | 2,368.21 | 2,359.76 |
| hash-set | stable | 100,000 | all_false | 1 / calls | 1 | 201,792 | 117,232 | 201,792 | 117,232 |
| hash-set | stable | 100,000 | all_true | 1 / calls | 1 | 122,742,206 | 122,657,646 | 122,742,206 | 122,657,646 |
| hash-set | stable | 100,000 | any_false | 1 / calls | 1 | 122,842,148 | 122,757,588 | 122,842,148 | 122,757,588 |
| hash-set | stable | 100,000 | any_true | 1 / calls | 1 | 35,498,762 | 35,414,217 | 35,498,762 | 35,414,217 |
| hash-set | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 597,368,231 | 588,929,678 | 5,973.68 | 5,889.30 |
| hash-set | stable | 100,000 | clear_step32 | 32 / entries | 1 | 858,130 | 772,022 | 26,816.56 | 24,125.69 |
| hash-set | stable | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 896,988 | 812,036 | 28,030.88 | 25,376.12 |
| hash-set | stable | 100,000 | contains_hit_single | 1 / calls | 1 | 183,931 | 99,371 | 183,931 | 99,371 |
| hash-set | stable | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 670,981 | 586,029 | 20,968.16 | 18,313.41 |
| hash-set | stable | 100,000 | contains_miss_single | 1 / calls | 1 | 184,565 | 100,005 | 184,565 | 100,005 |
| hash-set | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 3,961,491 | 3,875,362 | 123,796.59 | 121,105.06 |
| hash-set | stable | 100,000 | find_hit | 1 / calls | 1 | 35,498,767 | 35,414,222 | 35,498,767 | 35,414,222 |
| hash-set | stable | 100,000 | find_miss | 1 / calls | 1 | 122,842,156 | 122,757,596 | 122,842,156 | 122,757,596 |
| hash-set | stable | 100,000 | fold_full | 100,000 / entries | 1 | 122,741,397 | 122,656,837 | 1,227.41 | 1,226.57 |
| hash-set | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 123,541,480 | 123,456,920 | 1,235.41 | 1,234.57 |
| hash-set | stable | 100,000 | get_hit_single | 1 / calls | 1 | 183,975 | 99,415 | 183,975 | 99,415 |
| hash-set | stable | 100,000 | get_miss_single | 1 / calls | 1 | 184,583 | 100,023 | 184,583 | 100,023 |
| hash-set | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 195,910 | 109,802 | 195,910 | 109,802 |
| hash-set | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,325,620 | 6,239,661 | 197,675.62 | 194,989.41 |
| hash-set | stable | 100,000 | insert_new_single | 1 / calls | 1 | 443,738 | 357,630 | 443,738 | 357,630 |
| hash-set | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 443,440 | 357,332 | 443,440 | 357,332 |
| hash-set | stable | 100,000 | is_empty | 1 / calls | 1 | 94,465 | 9,790 | 94,465 | 9,790 |
| hash-set | stable | 100,000 | iter_full | 100,000 / entries | 1 | 124,240,725 | 124,156,165 | 1,242.41 | 1,241.56 |
| hash-set | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 236,542 | 152,083 | 7,391.94 | 4,752.59 |
| hash-set | stable | 100,000 | len | 1 / calls | 1 | 94,474 | 9,799 | 94,474 | 9,799 |
| hash-set | stable | 100,000 | new_empty | 1 / calls | 1 | 402,307 | 314,708 | 402,307 | 314,708 |
| hash-set | stable | 100,000 | populate | 100,000 / entry | 196 | 4,103,766,924 | 4,086,891,979 | 41,037.67 | 40,868.92 |
| hash-set | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 443,528 | 357,420 | 443,528 | 357,420 |
| hash-set | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 195,342 | 109,234 | 195,342 | 109,234 |
| hash-set | stable | 100,000 | storage | 1 / calls | 1 | 93,710 | 9,035 | 93,710 | 9,035 |
| hash-set | stable | 100,000 | take_hit_single | 1 / calls | 1 | 530,469 | 444,361 | 530,469 | 444,361 |
| hash-set | stable | 100,000 | take_miss_single | 1 / calls | 1 | 186,826 | 100,718 | 186,826 | 100,718 |
| hash-set | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 3,930,961 | 3,844,853 | 122,842.53 | 120,151.66 |
| hash-set | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 123,240,735 | 123,156,175 | 1,232.41 | 1,231.56 |
| history-ring | retained | 100 | capacity | 1 / call | 1 | 93,288 | 8,936 | 93,288 | 8,936 |
| history-ring | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 169,419 | 85,067 | 5,294.34 | 2,658.34 |
| history-ring | retained | 100 | get_hit_single | 1 / entry | 1 | 95,280 | 10,928 | 95,280 | 10,928 |
| history-ring | retained | 100 | get_miss_single | 1 / entry | 1 | 93,575 | 9,223 | 93,575 | 9,223 |
| history-ring | retained | 100 | is_empty | 1 / call | 1 | 93,236 | 8,884 | 93,236 | 8,884 |
| history-ring | retained | 100 | iter_all_false | 51 / entry | 1 | 108,322 | 23,970 | 2,123.96 | 470 |
| history-ring | retained | 100 | iter_all_true | 100 / entry | 1 | 118,198 | 33,846 | 1,181.98 | 338.46 |
| history-ring | retained | 100 | iter_any_hit | 51 / entry | 1 | 108,315 | 23,963 | 2,123.82 | 469.86 |
| history-ring | retained | 100 | iter_any_miss | 100 / entry | 1 | 118,191 | 33,839 | 1,181.91 | 338.39 |
| history-ring | retained | 100 | iter_find_middle | 51 / entry | 1 | 108,337 | 23,985 | 2,124.25 | 470.29 |
| history-ring | retained | 100 | iter_find_miss | 100 / entry | 1 | 118,213 | 33,861 | 1,182.13 | 338.61 |
| history-ring | retained | 100 | iter_from_end | 1 / call | 1 | 94,282 | 9,930 | 94,282 | 9,930 |
| history-ring | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 103,218 | 18,866 | 3,225.56 | 589.56 |
| history-ring | retained | 100 | iter_full | 100 / entry | 1 | 116,507 | 32,155 | 1,165.07 | 321.55 |
| history-ring | retained | 100 | iter_prefix32 | 32 / entry | 1 | 102,721 | 18,369 | 3,210.03 | 574.03 |
| history-ring | retained | 100 | iter_read_page32 | 32 / entry | 1 | 100,188 | 15,836 | 3,130.88 | 494.88 |
| history-ring | retained | 100 | iter_remaining | 1 / call | 1 | 95,149 | 10,797 | 95,149 | 10,797 |
| history-ring | retained | 100 | iter_size_hint | 1 / call | 1 | 94,864 | 10,512 | 94,864 | 10,512 |
| history-ring | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 116,178 | 31,826 | 1,161.78 | 318.26 |
| history-ring | retained | 100 | iter_try_next32 | 32 / entry | 1 | 102,577 | 18,225 | 3,205.53 | 569.53 |
| history-ring | retained | 100 | len | 1 / call | 1 | 93,243 | 8,891 | 93,243 | 8,891 |
| history-ring | retained | 100 | next_sequence | 1 / call | 1 | 93,355 | 9,003 | 93,355 | 9,003 |
| history-ring | retained | 100 | oldest_sequence | 1 / call | 1 | 93,364 | 9,012 | 93,364 | 9,012 |
| history-ring | retained | 100 | populate | 100 / entry | 1 | 587,910 | 502,516 | 5,879.10 | 5,025.16 |
| history-ring | retained | 100 | push_overwrite_batch32 | 32 / entry | 1 | 323,904 | 238,382 | 10,122 | 7,449.44 |
| history-ring | retained | 100 | push_overwrite_single | 1 / entry | 1 | 178,530 | 93,008 | 178,530 | 93,008 |
| history-ring | retained | 100 | read_page_end | 1 / call | 1 | 94,765 | 10,413 | 94,765 | 10,413 |
| history-ring | retained | 100 | read_page_middle32 | 32 / entry | 1 | 100,510 | 16,158 | 3,140.94 | 504.94 |
| history-ring | retained | 100 | read_page_tail32 | 8 / entry | 1 | 97,274 | 12,922 | 12,159.25 | 1,615.25 |
| history-ring | retained | 10,000 | capacity | 1 / call | 1 | 93,404 | 9,065 | 93,404 | 9,065 |
| history-ring | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 344,599 | 260,361 | 10,768.72 | 8,136.28 |
| history-ring | retained | 10,000 | get_hit_single | 1 / entry | 1 | 175,638 | 91,299 | 175,638 | 91,299 |
| history-ring | retained | 10,000 | get_miss_single | 1 / entry | 1 | 93,571 | 9,232 | 93,571 | 9,232 |
| history-ring | retained | 10,000 | is_empty | 1 / call | 1 | 93,352 | 9,013 | 93,352 | 9,013 |
| history-ring | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 1,246,478 | 1,162,139 | 249.25 | 232.38 |
| history-ring | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 2,395,600 | 2,311,261 | 239.56 | 231.13 |
| history-ring | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 1,246,471 | 1,162,132 | 249.24 | 232.38 |
| history-ring | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 2,395,593 | 2,311,254 | 239.56 | 231.13 |
| history-ring | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 1,246,504 | 1,162,141 | 249.25 | 232.38 |
| history-ring | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 2,395,626 | 2,311,263 | 239.56 | 231.13 |
| history-ring | retained | 10,000 | iter_from_end | 1 / call | 1 | 94,278 | 9,939 | 94,278 | 9,939 |
| history-ring | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 183,669 | 99,330 | 5,739.66 | 3,104.06 |
| history-ring | retained | 10,000 | iter_full | 10,000 / entry | 1 | 2,314,705 | 2,230,366 | 231.47 | 223.04 |
| history-ring | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 102,717 | 18,378 | 3,209.91 | 574.31 |
| history-ring | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 180,536 | 96,298 | 5,641.75 | 3,009.31 |
| history-ring | retained | 10,000 | iter_remaining | 1 / call | 1 | 175,507 | 91,168 | 175,507 | 91,168 |
| history-ring | retained | 10,000 | iter_size_hint | 1 / call | 1 | 175,222 | 90,883 | 175,222 | 90,883 |
| history-ring | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 2,195,580 | 2,111,241 | 219.56 | 211.12 |
| history-ring | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 183,028 | 98,689 | 5,719.62 | 3,084.03 |
| history-ring | retained | 10,000 | len | 1 / call | 1 | 93,359 | 9,020 | 93,359 | 9,020 |
| history-ring | retained | 10,000 | next_sequence | 1 / call | 1 | 93,351 | 9,012 | 93,351 | 9,012 |
| history-ring | retained | 10,000 | oldest_sequence | 1 / call | 1 | 93,360 | 9,021 | 93,360 | 9,021 |
| history-ring | retained | 10,000 | populate | 10,000 / entry | 20 | 45,470,743 | 43,762,985 | 4,547.07 | 4,376.30 |
| history-ring | retained | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 488,151 | 402,629 | 15,254.72 | 12,582.16 |
| history-ring | retained | 10,000 | push_overwrite_single | 1 / entry | 1 | 348,111 | 262,589 | 348,111 | 262,589 |
| history-ring | retained | 10,000 | read_page_end | 1 / call | 1 | 94,761 | 10,422 | 94,761 | 10,422 |
| history-ring | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 180,858 | 96,620 | 5,651.81 | 3,019.38 |
| history-ring | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 177,270 | 92,931 | 22,158.75 | 11,616.38 |
| history-ring | retained | 100,000 | capacity | 1 / call | 1 | 93,404 | 9,065 | 93,404 | 9,065 |
| history-ring | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,395,459 | 1,311,221 | 43,608.09 | 40,975.66 |
| history-ring | retained | 100,000 | get_hit_single | 1 / entry | 1 | 256,000 | 171,661 | 256,000 | 171,661 |
| history-ring | retained | 100,000 | get_miss_single | 1 / entry | 1 | 93,571 | 9,232 | 93,571 | 9,232 |
| history-ring | retained | 100,000 | is_empty | 1 / call | 1 | 93,352 | 9,013 | 93,352 | 9,013 |
| history-ring | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 11,353,001 | 11,268,662 | 227.06 | 225.37 |
| history-ring | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 22,687,524 | 22,603,185 | 226.88 | 226.03 |
| history-ring | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 11,352,994 | 11,268,655 | 227.06 | 225.37 |
| history-ring | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 22,687,517 | 22,603,178 | 226.88 | 226.03 |
| history-ring | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 11,353,027 | 11,268,664 | 227.06 | 225.37 |
| history-ring | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 22,687,550 | 22,603,187 | 226.88 | 226.03 |
| history-ring | retained | 100,000 | iter_from_end | 1 / call | 1 | 94,278 | 9,939 | 94,278 | 9,939 |
| history-ring | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 263,510 | 179,171 | 8,234.69 | 5,599.09 |
| history-ring | retained | 100,000 | iter_full | 100,000 / entry | 1 | 21,886,629 | 21,802,290 | 218.87 | 218.02 |
| history-ring | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 102,717 | 18,378 | 3,209.91 | 574.31 |
| history-ring | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 260,456 | 176,218 | 8,139.25 | 5,506.81 |
| history-ring | retained | 100,000 | iter_remaining | 1 / call | 1 | 255,869 | 171,530 | 255,869 | 171,530 |
| history-ring | retained | 100,000 | iter_size_hint | 1 / call | 1 | 255,584 | 171,245 | 255,584 | 171,245 |
| history-ring | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 20,687,504 | 20,603,165 | 206.88 | 206.03 |
| history-ring | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 262,869 | 178,530 | 8,214.66 | 5,579.06 |
| history-ring | retained | 100,000 | len | 1 / call | 1 | 93,359 | 9,020 | 93,359 | 9,020 |
| history-ring | retained | 100,000 | next_sequence | 1 / call | 1 | 93,351 | 9,012 | 93,351 | 9,012 |
| history-ring | retained | 100,000 | oldest_sequence | 1 / call | 1 | 93,360 | 9,021 | 93,360 | 9,021 |
| history-ring | retained | 100,000 | populate | 100,000 / entry | 196 | 484,798,005 | 468,062,311 | 4,847.98 | 4,680.62 |
| history-ring | retained | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 647,230 | 561,708 | 20,225.94 | 17,553.38 |
| history-ring | retained | 100,000 | push_overwrite_single | 1 / entry | 1 | 338,530 | 253,008 | 338,530 | 253,008 |
| history-ring | retained | 100,000 | read_page_end | 1 / call | 1 | 94,761 | 10,422 | 94,761 | 10,422 |
| history-ring | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 260,778 | 176,540 | 8,149.31 | 5,516.88 |
| history-ring | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 177,270 | 92,931 | 22,158.75 | 11,616.38 |
| history-ring | stable | 100 | capacity | 1 / call | 1 | 94,176 | 9,602 | 94,176 | 9,602 |
| history-ring | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 249,066 | 164,353 | 7,783.31 | 5,136.03 |
| history-ring | stable | 100 | get_hit_single | 1 / entry | 1 | 175,984 | 91,410 | 175,984 | 91,410 |
| history-ring | stable | 100 | get_miss_single | 1 / entry | 1 | 94,352 | 9,778 | 94,352 | 9,778 |
| history-ring | stable | 100 | is_empty | 1 / call | 1 | 94,124 | 9,550 | 94,124 | 9,550 |
| history-ring | stable | 100 | iter_all_false | 51 / entry | 1 | 188,575 | 104,001 | 3,697.55 | 2,039.24 |
| history-ring | stable | 100 | iter_all_true | 100 / entry | 1 | 198,275 | 113,701 | 1,982.75 | 1,137.01 |
| history-ring | stable | 100 | iter_any_hit | 51 / entry | 1 | 188,568 | 103,994 | 3,697.41 | 2,039.10 |
| history-ring | stable | 100 | iter_any_miss | 100 / entry | 1 | 198,268 | 113,694 | 1,982.68 | 1,136.94 |
| history-ring | stable | 100 | iter_find_middle | 51 / entry | 1 | 188,582 | 103,999 | 3,697.69 | 2,039.20 |
| history-ring | stable | 100 | iter_find_miss | 100 / entry | 1 | 198,282 | 113,699 | 1,982.82 | 1,136.99 |
| history-ring | stable | 100 | iter_from_end | 1 / call | 1 | 175,196 | 90,508 | 175,196 | 90,508 |
| history-ring | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 183,784 | 99,096 | 5,743.25 | 3,096.75 |
| history-ring | stable | 100 | iter_full | 100 / entry | 1 | 196,809 | 112,121 | 1,968.09 | 1,121.21 |
| history-ring | stable | 100 | iter_prefix32 | 32 / entry | 1 | 183,375 | 98,687 | 5,730.47 | 3,083.97 |
| history-ring | stable | 100 | iter_read_page32 | 32 / entry | 1 | 182,892 | 98,204 | 5,715.38 | 3,068.88 |
| history-ring | stable | 100 | iter_remaining | 1 / call | 1 | 175,750 | 91,176 | 175,750 | 91,176 |
| history-ring | stable | 100 | iter_size_hint | 1 / call | 1 | 175,690 | 91,002 | 175,690 | 91,002 |
| history-ring | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 196,255 | 111,681 | 1,962.55 | 1,116.81 |
| history-ring | stable | 100 | iter_try_next32 | 32 / entry | 1 | 183,143 | 98,455 | 5,723.22 | 3,076.72 |
| history-ring | stable | 100 | len | 1 / call | 1 | 94,131 | 9,557 | 94,131 | 9,557 |
| history-ring | stable | 100 | next_sequence | 1 / call | 1 | 94,132 | 9,558 | 94,132 | 9,558 |
| history-ring | stable | 100 | oldest_sequence | 1 / call | 1 | 94,141 | 9,567 | 94,141 | 9,567 |
| history-ring | stable | 100 | populate | 100 / entry | 1 | 723,071 | 637,341 | 7,230.71 | 6,373.41 |
| history-ring | stable | 100 | push_overwrite_batch32 | 32 / entry | 1 | 475,373 | 389,515 | 14,855.41 | 12,172.34 |
| history-ring | stable | 100 | push_overwrite_single | 1 / entry | 1 | 339,200 | 253,456 | 339,200 | 253,456 |
| history-ring | stable | 100 | read_page_end | 1 / call | 1 | 175,679 | 90,991 | 175,679 | 90,991 |
| history-ring | stable | 100 | read_page_middle32 | 32 / entry | 1 | 183,214 | 98,526 | 5,725.44 | 3,078.94 |
| history-ring | stable | 100 | read_page_tail32 | 8 / entry | 1 | 178,118 | 93,443 | 22,264.75 | 11,680.38 |
| history-ring | stable | 10,000 | capacity | 1 / call | 1 | 94,406 | 9,731 | 94,406 | 9,731 |
| history-ring | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 341,523 | 256,949 | 10,672.59 | 8,029.66 |
| history-ring | stable | 10,000 | get_hit_single | 1 / entry | 1 | 176,479 | 91,804 | 176,479 | 91,804 |
| history-ring | stable | 10,000 | get_miss_single | 1 / entry | 1 | 94,573 | 9,898 | 94,573 | 9,898 |
| history-ring | stable | 10,000 | is_empty | 1 / call | 1 | 94,354 | 9,679 | 94,354 | 9,679 |
| history-ring | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 1,299,848 | 1,215,173 | 259.92 | 242.99 |
| history-ring | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 2,341,514 | 2,256,839 | 234.15 | 225.68 |
| history-ring | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 1,299,841 | 1,215,166 | 259.92 | 242.98 |
| history-ring | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 2,341,507 | 2,256,832 | 234.15 | 225.68 |
| history-ring | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 1,299,649 | 1,215,064 | 259.88 | 242.96 |
| history-ring | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 2,341,315 | 2,256,730 | 234.13 | 225.67 |
| history-ring | stable | 10,000 | iter_from_end | 1 / call | 1 | 175,192 | 90,517 | 175,192 | 90,517 |
| history-ring | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 264,143 | 179,468 | 8,254.47 | 5,608.38 |
| history-ring | stable | 10,000 | iter_full | 10,000 / entry | 1 | 2,260,623 | 2,175,948 | 226.06 | 217.59 |
| history-ring | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 183,371 | 98,696 | 5,730.34 | 3,084.25 |
| history-ring | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 262,512 | 177,938 | 8,203.50 | 5,560.56 |
| history-ring | stable | 10,000 | iter_remaining | 1 / call | 1 | 176,245 | 91,570 | 176,245 | 91,570 |
| history-ring | stable | 10,000 | iter_size_hint | 1 / call | 1 | 175,960 | 91,285 | 175,960 | 91,285 |
| history-ring | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 2,141,494 | 2,056,819 | 214.15 | 205.68 |
| history-ring | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 263,502 | 178,827 | 8,234.44 | 5,588.34 |
| history-ring | stable | 10,000 | len | 1 / call | 1 | 94,361 | 9,686 | 94,361 | 9,686 |
| history-ring | stable | 10,000 | next_sequence | 1 / call | 1 | 94,353 | 9,678 | 94,353 | 9,678 |
| history-ring | stable | 10,000 | oldest_sequence | 1 / call | 1 | 94,362 | 9,687 | 94,362 | 9,687 |
| history-ring | stable | 10,000 | populate | 10,000 / entry | 20 | 45,577,705 | 43,862,887 | 4,557.77 | 4,386.29 |
| history-ring | stable | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 638,893 | 553,035 | 19,965.41 | 17,282.34 |
| history-ring | stable | 10,000 | push_overwrite_single | 1 / entry | 1 | 507,901 | 422,043 | 507,901 | 422,043 |
| history-ring | stable | 10,000 | read_page_end | 1 / call | 1 | 175,675 | 91,000 | 175,675 | 91,000 |
| history-ring | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 262,834 | 178,260 | 8,213.56 | 5,570.62 |
| history-ring | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 178,229 | 93,668 | 22,278.62 | 11,708.50 |
| history-ring | stable | 100,000 | capacity | 1 / call | 1 | 94,406 | 9,731 | 94,406 | 9,731 |
| history-ring | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 909,743 | 825,169 | 28,429.47 | 25,786.53 |
| history-ring | stable | 100,000 | get_hit_single | 1 / entry | 1 | 256,753 | 172,078 | 256,753 | 172,078 |
| history-ring | stable | 100,000 | get_miss_single | 1 / entry | 1 | 94,573 | 9,898 | 94,573 | 9,898 |
| history-ring | stable | 100,000 | is_empty | 1 / call | 1 | 94,354 | 9,679 | 94,354 | 9,679 |
| history-ring | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 11,158,739 | 11,074,064 | 223.17 | 221.48 |
| history-ring | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 22,138,350 | 22,053,675 | 221.38 | 220.54 |
| history-ring | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 11,158,732 | 11,074,057 | 223.17 | 221.48 |
| history-ring | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 22,138,343 | 22,053,668 | 221.38 | 220.54 |
| history-ring | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 11,158,540 | 11,073,955 | 223.17 | 221.47 |
| history-ring | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 22,138,151 | 22,053,566 | 221.38 | 220.54 |
| history-ring | stable | 100,000 | iter_from_end | 1 / call | 1 | 175,192 | 90,517 | 175,192 | 90,517 |
| history-ring | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 263,984 | 179,309 | 8,249.50 | 5,603.41 |
| history-ring | stable | 100,000 | iter_full | 100,000 / entry | 1 | 21,337,459 | 21,252,784 | 213.37 | 212.53 |
| history-ring | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 183,371 | 98,696 | 5,730.34 | 3,084.25 |
| history-ring | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 262,313 | 177,739 | 8,197.28 | 5,554.34 |
| history-ring | stable | 100,000 | iter_remaining | 1 / call | 1 | 256,519 | 171,844 | 256,519 | 171,844 |
| history-ring | stable | 100,000 | iter_size_hint | 1 / call | 1 | 256,234 | 171,559 | 256,234 | 171,559 |
| history-ring | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 20,138,330 | 20,053,655 | 201.38 | 200.54 |
| history-ring | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 263,343 | 178,668 | 8,229.47 | 5,583.38 |
| history-ring | stable | 100,000 | len | 1 / call | 1 | 94,361 | 9,686 | 94,361 | 9,686 |
| history-ring | stable | 100,000 | next_sequence | 1 / call | 1 | 94,353 | 9,678 | 94,353 | 9,678 |
| history-ring | stable | 100,000 | oldest_sequence | 1 / call | 1 | 94,362 | 9,687 | 94,362 | 9,687 |
| history-ring | stable | 100,000 | populate | 100,000 / entry | 196 | 493,911,832 | 477,106,422 | 4,939.12 | 4,771.06 |
| history-ring | stable | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 717,875 | 632,017 | 22,433.59 | 19,750.53 |
| history-ring | stable | 100,000 | push_overwrite_single | 1 / entry | 1 | 499,425 | 413,567 | 499,425 | 413,567 |
| history-ring | stable | 100,000 | read_page_end | 1 / call | 1 | 175,675 | 91,000 | 175,675 | 91,000 |
| history-ring | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 262,635 | 178,061 | 8,207.34 | 5,564.41 |
| history-ring | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 178,229 | 93,668 | 22,278.62 | 11,708.50 |
| map | retained | 100 | all_false_first | 1 / entries | 1 | 112,143 | 27,685 | 112,143 | 27,685 |
| map | retained | 100 | all_true_full | 100 / entries | 1 | 186,665 | 102,207 | 1,866.65 | 1,022.07 |
| map | retained | 100 | any_first | 1 / entries | 1 | 112,172 | 27,714 | 112,172 | 27,714 |
| map | retained | 100 | any_miss_full | 100 / entries | 1 | 187,586 | 103,128 | 1,875.86 | 1,031.28 |
| map | retained | 100 | clear_all_bounded1024 | 100 / entries | 1 | 1,342,662 | 1,256,900 | 13,426.62 | 12,569 |
| map | retained | 100 | clear_budget32 | 32 / entries | 1 | 640,055 | 554,293 | 20,001.72 | 17,321.66 |
| map | retained | 100 | collect_seek75_page32 | 25 / entries | 1 | 137,936 | 53,493 | 5,517.44 | 2,139.72 |
| map | retained | 100 | contains_key_hit | 1 / entries | 1 | 97,571 | 13,113 | 97,571 | 13,113 |
| map | retained | 100 | contains_key_miss | 1 / entries | 1 | 97,467 | 13,009 | 97,467 | 13,009 |
| map | retained | 100 | copied | 100 / entries | 1 | 2,515,558 | 2,427,897 | 25,155.58 | 24,278.97 |
| map | retained | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 2,458,083 | 2,372,321 | 24,580.83 | 23,723.21 |
| map | retained | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 122,219 | 37,761 | 4,888.76 | 1,510.44 |
| map | retained | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 131,923 | 47,465 | 5,276.92 | 1,898.60 |
| map | retained | 100 | edit_hit_single | 1 / entries | 1 | 211,634 | 125,872 | 211,634 | 125,872 |
| map | retained | 100 | edit_miss_single | 1 / entries | 1 | 114,603 | 28,841 | 114,603 | 28,841 |
| map | retained | 100 | extend_existing32 | 32 / entries | 1 | 552,746 | 466,984 | 17,273.31 | 14,593.25 |
| map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 587,138 | 501,376 | 18,348.06 | 15,668 |
| map | retained | 100 | extend_new32 | 32 / entries | 1 | 817,528 | 731,766 | 25,547.75 | 22,867.69 |
| map | retained | 100 | filter_map_half | 100 / entries | 1 | 1,497,513 | 1,409,852 | 14,975.13 | 14,098.52 |
| map | retained | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 1,440,775 | 1,355,013 | 14,407.75 | 13,550.13 |
| map | retained | 100 | find_first | 1 / entries | 1 | 112,162 | 27,704 | 112,162 | 27,704 |
| map | retained | 100 | find_last | 100 / entries | 1 | 187,322 | 102,864 | 1,873.22 | 1,028.64 |
| map | retained | 100 | find_middle | 51 / entries | 1 | 147,233 | 62,775 | 2,886.92 | 1,230.88 |
| map | retained | 100 | find_miss_full | 100 / entries | 1 | 187,469 | 103,011 | 1,874.69 | 1,030.11 |
| map | retained | 100 | first | 1 / calls | 1 | 112,643 | 28,185 | 112,643 | 28,185 |
| map | retained | 100 | fold | 100 / entries | 1 | 195,493 | 111,035 | 1,954.93 | 1,110.35 |
| map | retained | 100 | for_each | 100 / entries | 1 | 187,653 | 103,195 | 1,876.53 | 1,031.95 |
| map | retained | 100 | from_iter | 100 / entries | 1 | 2,323,513 | 2,235,865 | 23,235.13 | 22,358.65 |
| map | retained | 100 | get_hit_batch32 | 32 / entries | 1 | 221,932 | 137,575 | 6,935.38 | 4,299.22 |
| map | retained | 100 | get_hit_single | 1 / entries | 1 | 98,030 | 13,572 | 98,030 | 13,572 |
| map | retained | 100 | get_key_value_hit | 1 / entries | 1 | 97,885 | 13,427 | 97,885 | 13,427 |
| map | retained | 100 | get_key_value_miss | 1 / entries | 1 | 97,395 | 12,937 | 97,395 | 12,937 |
| map | retained | 100 | get_miss_single | 1 / entries | 1 | 97,532 | 13,074 | 97,532 | 13,074 |
| map | retained | 100 | insert_existing_single | 1 / entries | 1 | 187,553 | 101,791 | 187,553 | 101,791 |
| map | retained | 100 | insert_new_single | 1 / entries | 1 | 189,359 | 103,597 | 189,359 | 103,597 |
| map | retained | 100 | is_empty | 1 / calls | 1 | 93,477 | 9,138 | 93,477 | 9,138 |
| map | retained | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 132,090 | 47,632 | 5,283.60 | 1,905.28 |
| map | retained | 100 | iter_full | 100 / entries | 1 | 189,411 | 104,953 | 1,894.11 | 1,049.53 |
| map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 132,162 | 47,704 | 4,130.06 | 1,490.75 |
| map | retained | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 137,885 | 53,442 | 4,308.91 | 1,670.06 |
| map | retained | 100 | iter_rev_full | 100 / entries | 1 | 198,578 | 114,120 | 1,985.78 | 1,141.20 |
| map | retained | 100 | iter_rev_prefix32 | 32 / entries | 1 | 141,607 | 57,149 | 4,425.22 | 1,785.91 |
| map | retained | 100 | keys_full | 100 / entries | 1 | 156,673 | 72,215 | 1,566.73 | 722.15 |
| map | retained | 100 | keys_prefix32 | 32 / entries | 1 | 120,280 | 35,822 | 3,758.75 | 1,119.44 |
| map | retained | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 128,129 | 43,671 | 5,125.16 | 1,746.84 |
| map | retained | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 123,304 | 38,846 | 4,932.16 | 1,553.84 |
| map | retained | 100 | keys_rev_full | 100 / entries | 1 | 164,017 | 79,559 | 1,640.17 | 795.59 |
| map | retained | 100 | keys_rev_prefix32 | 32 / entries | 1 | 127,984 | 43,526 | 3,999.50 | 1,360.19 |
| map | retained | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 123,248 | 38,790 | 4,929.92 | 1,551.60 |
| map | retained | 100 | last | 1 / calls | 1 | 115,018 | 30,560 | 115,018 | 30,560 |
| map | retained | 100 | len | 1 / calls | 1 | 93,475 | 9,136 | 93,475 | 9,136 |
| map | retained | 100 | new | 1 / calls | 1 | 243,250 | 156,000 | 243,250 | 156,000 |
| map | retained | 100 | pop_first | 1 / entries | 1 | 217,200 | 131,438 | 217,200 | 131,438 |
| map | retained | 100 | pop_last | 1 / entries | 1 | 210,094 | 124,332 | 210,094 | 124,332 |
| map | retained | 100 | populate | 100 / entry | 1 | 2,337,169 | 2,251,735 | 23,371.69 | 22,517.35 |
| map | retained | 100 | put_existing_single | 1 / entries | 1 | 186,863 | 101,101 | 186,863 | 101,101 |
| map | retained | 100 | put_new_single | 1 / entries | 1 | 188,669 | 102,907 | 188,669 | 102,907 |
| map | retained | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 142,514 | 58,056 | 5,700.56 | 2,322.24 |
| map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 136,959 | 52,501 | 5,478.36 | 2,100.04 |
| map | retained | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 128,330 | 43,887 | 5,133.20 | 1,755.48 |
| map | retained | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 123,059 | 38,601 | 4,922.36 | 1,544.04 |
| map | retained | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 141,293 | 56,850 | 5,651.72 | 2,274 |
| map | retained | 100 | read_page_seek75_page32 | 25 / entries | 1 | 135,985 | 51,527 | 5,439.40 | 2,061.08 |
| map | retained | 100 | remove_hit_single | 1 / entries | 1 | 290,455 | 204,693 | 290,455 | 204,693 |
| map | retained | 100 | remove_miss_single | 1 / entries | 1 | 114,590 | 28,828 | 114,590 | 28,828 |
| map | retained | 100 | replace_hit_single | 1 / entries | 1 | 211,587 | 125,825 | 211,587 | 125,825 |
| map | retained | 100 | replace_miss_single | 1 / entries | 1 | 114,548 | 28,786 | 114,548 | 28,786 |
| map | retained | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,174,283 | 4,088,521 | 41,742.83 | 40,885.21 |
| map | retained | 100 | retain_budget32 | 32 / entries | 1 | 963,092 | 877,330 | 30,096.62 | 27,416.56 |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 125,600 | 41,142 | 3,925 | 1,285.69 |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 137,661 | 53,218 | 4,301.91 | 1,663.06 |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 125,114 | 40,656 | 3,909.81 | 1,270.50 |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 125,104 | 40,646 | 3,909.50 | 1,270.19 |
| map | retained | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 136,763 | 52,320 | 4,273.84 | 1,635 |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 136,630 | 52,187 | 4,269.69 | 1,630.84 |
| map | retained | 100 | storage | 1 / calls | 1 | 92,711 | 8,372 | 92,711 | 8,372 |
| map | retained | 100 | swap_existing_single | 1 / entries | 1 | 187,970 | 102,208 | 187,970 | 102,208 |
| map | retained | 100 | swap_new_single | 1 / entries | 1 | 189,396 | 103,634 | 189,396 | 103,634 |
| map | retained | 100 | take_entry_hit_single | 1 / entries | 1 | 291,071 | 205,309 | 291,071 | 205,309 |
| map | retained | 100 | take_entry_miss_single | 1 / entries | 1 | 114,564 | 28,802 | 114,564 | 28,802 |
| map | retained | 100 | take_hit_single | 1 / entries | 1 | 290,845 | 205,083 | 290,845 | 205,083 |
| map | retained | 100 | take_miss_single | 1 / entries | 1 | 114,573 | 28,811 | 114,573 | 28,811 |
| map | retained | 100 | try_extend_new32 | 32 / entries | 1 | 816,800 | 731,038 | 25,525 | 22,844.94 |
| map | retained | 100 | try_fold_full | 100 / entries | 1 | 287,559 | 203,101 | 2,875.59 | 2,031.01 |
| map | retained | 100 | try_fold_prefix32 | 32 / entries | 1 | 163,806 | 79,348 | 5,118.94 | 2,479.62 |
| map | retained | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 121,740 | 37,282 | 4,869.60 | 1,491.28 |
| map | retained | 100 | try_next_seek75_page32 | 25 / entries | 1 | 131,597 | 47,139 | 5,263.88 | 1,885.56 |
| map | retained | 100 | upsert_existing_single | 1 / entries | 1 | 211,638 | 125,876 | 211,638 | 125,876 |
| map | retained | 100 | upsert_new_single | 1 / entries | 1 | 207,981 | 122,219 | 207,981 | 122,219 |
| map | retained | 100 | values_full | 100 / entries | 1 | 188,477 | 104,019 | 1,884.77 | 1,040.19 |
| map | retained | 100 | values_prefix32 | 32 / entries | 1 | 131,568 | 47,110 | 4,111.50 | 1,472.19 |
| map | retained | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 131,450 | 46,992 | 5,258 | 1,879.68 |
| map | retained | 10,000 | all_false_first | 1 / entries | 1 | 191,515 | 107,033 | 191,515 | 107,033 |
| map | retained | 10,000 | all_true_full | 10,000 / entries | 1 | 9,716,737 | 9,632,255 | 971.67 | 963.23 |
| map | retained | 10,000 | any_first | 1 / entries | 1 | 191,544 | 107,062 | 191,544 | 107,062 |
| map | retained | 10,000 | any_miss_full | 10,000 / entries | 1 | 9,806,758 | 9,722,276 | 980.68 | 972.23 |
| map | retained | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 155,700,656 | 154,843,036 | 15,570.07 | 15,484.30 |
| map | retained | 10,000 | clear_budget32 | 32 / entries | 1 | 1,174,272 | 1,088,510 | 36,696 | 34,015.94 |
| map | retained | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 630,250 | 545,768 | 19,695.31 | 17,055.25 |
| map | retained | 10,000 | contains_key_hit | 1 / entries | 1 | 339,170 | 254,440 | 339,170 | 254,440 |
| map | retained | 10,000 | contains_key_miss | 1 / entries | 1 | 339,160 | 254,430 | 339,160 | 254,430 |
| map | retained | 10,000 | copied | 10,000 / entries | 1 | 237,847,407 | 237,759,752 | 23,784.74 | 23,775.98 |
| map | retained | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 257,605,229 | 256,747,609 | 25,760.52 | 25,674.76 |
| map | retained | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 450,971 | 366,489 | 14,092.84 | 11,452.78 |
| map | retained | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 624,048 | 539,566 | 19,501.50 | 16,861.44 |
| map | retained | 10,000 | edit_hit_single | 1 / entries | 1 | 692,870 | 607,108 | 692,870 | 607,108 |
| map | retained | 10,000 | edit_miss_single | 1 / entries | 1 | 358,512 | 272,750 | 358,512 | 272,750 |
| map | retained | 10,000 | extend_existing32 | 32 / entries | 1 | 2,555,835 | 2,470,073 | 79,869.84 | 77,189.78 |
| map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 1,312,303 | 1,226,541 | 41,009.47 | 38,329.41 |
| map | retained | 10,000 | extend_new32 | 32 / entries | 1 | 1,458,133 | 1,372,371 | 45,566.66 | 42,886.59 |
| map | retained | 10,000 | filter_map_half | 10,000 / entries | 1 | 121,321,725 | 121,234,070 | 12,132.17 | 12,123.41 |
| map | retained | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 135,803,980 | 134,946,360 | 13,580.40 | 13,494.64 |
| map | retained | 10,000 | find_first | 1 / entries | 1 | 191,534 | 107,052 | 191,534 | 107,052 |
| map | retained | 10,000 | find_last | 10,000 / entries | 1 | 9,796,594 | 9,712,112 | 979.66 | 971.21 |
| map | retained | 10,000 | find_middle | 5,001 / entries | 1 | 5,434,874 | 5,350,392 | 1,086.76 | 1,069.86 |
| map | retained | 10,000 | find_miss_full | 10,000 / entries | 1 | 9,796,741 | 9,712,259 | 979.67 | 971.23 |
| map | retained | 10,000 | first | 1 / calls | 1 | 192,015 | 107,533 | 192,015 | 107,533 |
| map | retained | 10,000 | fold | 10,000 / entries | 1 | 10,616,556 | 10,532,074 | 1,061.66 | 1,053.21 |
| map | retained | 10,000 | for_each | 10,000 / entries | 1 | 9,886,016 | 9,801,534 | 988.60 | 980.15 |
| map | retained | 10,000 | from_iter | 10,000 / entries | 1 | 235,554,849 | 235,467,157 | 23,555.48 | 23,546.72 |
| map | retained | 10,000 | get_hit_batch32 | 32 / entries | 1 | 1,219,773 | 1,135,416 | 38,117.91 | 35,481.75 |
| map | retained | 10,000 | get_hit_single | 1 / entries | 1 | 419,139 | 334,657 | 419,139 | 334,657 |
| map | retained | 10,000 | get_key_value_hit | 1 / entries | 1 | 419,479 | 334,749 | 419,479 | 334,749 |
| map | retained | 10,000 | get_key_value_miss | 1 / entries | 1 | 339,083 | 254,353 | 339,083 | 254,353 |
| map | retained | 10,000 | get_miss_single | 1 / entries | 1 | 338,735 | 254,253 | 338,735 | 254,253 |
| map | retained | 10,000 | insert_existing_single | 1 / entries | 1 | 670,283 | 584,521 | 670,283 | 584,521 |
| map | retained | 10,000 | insert_new_single | 1 / entries | 1 | 672,787 | 587,025 | 672,787 | 587,025 |
| map | retained | 10,000 | is_empty | 1 / calls | 1 | 93,501 | 9,138 | 93,501 | 9,138 |
| map | retained | 10,000 | iter_from_seek75_page32 | 32 / entries | 1 | 624,271 | 539,789 | 19,508.47 | 16,868.41 |
| map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 10,006,574 | 9,922,092 | 1,000.66 | 992.21 |
| map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 300,778 | 216,296 | 9,399.31 | 6,759.25 |
| map | retained | 10,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 567,719 | 483,237 | 17,741.22 | 15,101.16 |
| map | retained | 10,000 | iter_rev_full | 10,000 / entries | 1 | 10,388,040 | 10,303,558 | 1,038.80 | 1,030.36 |
| map | retained | 10,000 | iter_rev_prefix32 | 32 / entries | 1 | 565,422 | 480,940 | 17,669.44 | 15,029.38 |
| map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 6,918,864 | 6,834,382 | 691.89 | 683.44 |
| map | retained | 10,000 | keys_prefix32 | 32 / entries | 1 | 287,589 | 203,107 | 8,987.16 | 6,347.09 |
| map | retained | 10,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 480,004 | 395,274 | 15,000.12 | 12,352.31 |
| map | retained | 10,000 | keys_range_seek75_page32 | 32 / entries | 1 | 452,126 | 367,396 | 14,128.94 | 11,481.12 |
| map | retained | 10,000 | keys_rev_full | 10,000 / entries | 1 | 7,198,360 | 7,113,878 | 719.84 | 711.39 |
| map | retained | 10,000 | keys_rev_prefix32 | 32 / entries | 1 | 392,813 | 308,331 | 12,275.41 | 9,635.34 |
| map | retained | 10,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 452,317 | 367,835 | 14,134.91 | 11,494.84 |
| map | retained | 10,000 | last | 1 / calls | 1 | 360,102 | 275,620 | 360,102 | 275,620 |
| map | retained | 10,000 | len | 1 / calls | 1 | 93,499 | 9,136 | 93,499 | 9,136 |
| map | retained | 10,000 | new | 1 / calls | 1 | 243,305 | 156,011 | 243,305 | 156,011 |
| map | retained | 10,000 | pop_first | 1 / entries | 1 | 294,508 | 208,746 | 294,508 | 208,746 |
| map | retained | 10,000 | pop_last | 1 / entries | 1 | 532,700 | 446,938 | 532,700 | 446,938 |
| map | retained | 10,000 | populate | 10,000 / entry | 20 | 244,548,977 | 242,809,480 | 24,454.90 | 24,280.95 |
| map | retained | 10,000 | put_existing_single | 1 / entries | 1 | 669,593 | 583,831 | 669,593 | 583,831 |
| map | retained | 10,000 | put_new_single | 1 / entries | 1 | 672,097 | 586,335 | 672,097 | 586,335 |
| map | retained | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 658,216 | 573,486 | 20,569.25 | 17,921.44 |
| map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 629,679 | 545,197 | 19,677.47 | 17,037.41 |
| map | retained | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 480,371 | 395,641 | 15,011.59 | 12,363.78 |
| map | retained | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 451,749 | 367,019 | 14,117.16 | 11,469.34 |
| map | retained | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 657,032 | 572,302 | 20,532.25 | 17,884.44 |
| map | retained | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 628,365 | 543,635 | 19,636.41 | 16,988.59 |
| map | retained | 10,000 | remove_hit_single | 1 / entries | 1 | 529,322 | 443,560 | 529,322 | 443,560 |
| map | retained | 10,000 | remove_miss_single | 1 / entries | 1 | 358,791 | 273,029 | 358,791 | 273,029 |
| map | retained | 10,000 | replace_hit_single | 1 / entries | 1 | 692,823 | 607,061 | 692,823 | 607,061 |
| map | retained | 10,000 | replace_miss_single | 1 / entries | 1 | 358,457 | 272,695 | 358,457 | 272,695 |
| map | retained | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 497,387,629 | 496,530,009 | 49,738.76 | 49,653.00 |
| map | retained | 10,000 | retain_budget32 | 32 / entries | 1 | 1,936,542 | 1,850,780 | 60,516.94 | 57,836.88 |
| map | retained | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 394,320 | 309,838 | 12,322.50 | 9,682.44 |
| map | retained | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 567,237 | 482,755 | 17,726.16 | 15,086.09 |
| map | retained | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 393,834 | 309,352 | 12,307.31 | 9,667.25 |
| map | retained | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 393,824 | 309,342 | 12,307 | 9,666.94 |
| map | retained | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 566,597 | 482,115 | 17,706.16 | 15,066.09 |
| map | retained | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 566,206 | 481,724 | 17,693.94 | 15,053.88 |
| map | retained | 10,000 | storage | 1 / calls | 1 | 92,726 | 8,363 | 92,726 | 8,363 |
| map | retained | 10,000 | swap_existing_single | 1 / entries | 1 | 670,701 | 584,939 | 670,701 | 584,939 |
| map | retained | 10,000 | swap_new_single | 1 / entries | 1 | 672,825 | 587,063 | 672,825 | 587,063 |
| map | retained | 10,000 | take_entry_hit_single | 1 / entries | 1 | 609,936 | 524,174 | 609,936 | 524,174 |
| map | retained | 10,000 | take_entry_miss_single | 1 / entries | 1 | 358,777 | 273,015 | 358,777 | 273,015 |
| map | retained | 10,000 | take_hit_single | 1 / entries | 1 | 609,713 | 523,951 | 609,713 | 523,951 |
| map | retained | 10,000 | take_miss_single | 1 / entries | 1 | 358,775 | 273,013 | 358,775 | 273,013 |
| map | retained | 10,000 | try_extend_new32 | 32 / entries | 1 | 1,464,831 | 1,379,069 | 45,775.97 | 43,095.91 |
| map | retained | 10,000 | try_fold_full | 10,000 / entries | 1 | 19,786,922 | 19,702,440 | 1,978.69 | 1,970.24 |
| map | retained | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 332,422 | 247,940 | 10,388.19 | 7,748.12 |
| map | retained | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 450,463 | 365,981 | 14,076.97 | 11,436.91 |
| map | retained | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 623,495 | 539,013 | 19,484.22 | 16,844.16 |
| map | retained | 10,000 | upsert_existing_single | 1 / entries | 1 | 692,874 | 607,112 | 692,874 | 607,112 |
| map | retained | 10,000 | upsert_new_single | 1 / entries | 1 | 695,318 | 609,556 | 695,318 | 609,556 |
| map | retained | 10,000 | values_full | 10,000 / entries | 1 | 9,956,140 | 9,871,658 | 995.61 | 987.17 |
| map | retained | 10,000 | values_prefix32 | 32 / entries | 1 | 300,184 | 215,702 | 9,380.75 | 6,740.69 |
| map | retained | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 623,558 | 539,076 | 19,486.19 | 16,846.12 |
| map | retained | 100,000 | all_false_first | 1 / entries | 1 | 190,345 | 105,863 | 190,345 | 105,863 |
| map | retained | 100,000 | all_true_full | 100,000 / entries | 1 | 95,313,067 | 95,228,585 | 953.13 | 952.29 |
| map | retained | 100,000 | any_first | 1 / entries | 1 | 190,374 | 105,892 | 190,374 | 105,892 |
| map | retained | 100,000 | any_miss_full | 100,000 / entries | 1 | 96,213,088 | 96,128,606 | 962.13 | 961.29 |
| map | retained | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 2,785,526,047 | 2,777,121,371 | 27,855.26 | 27,771.21 |
| map | retained | 100,000 | clear_budget32 | 32 / entries | 1 | 1,943,599 | 1,857,837 | 60,737.47 | 58,057.41 |
| map | retained | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 795,283 | 710,801 | 24,852.59 | 22,212.53 |
| map | retained | 100,000 | contains_key_hit | 1 / entries | 1 | 339,430 | 254,700 | 339,430 | 254,700 |
| map | retained | 100,000 | contains_key_miss | 1 / entries | 1 | 339,306 | 254,576 | 339,306 | 254,576 |
| map | retained | 100,000 | copied | 100,000 / entries | 1 | 2,444,450,446 | 2,444,362,791 | 24,444.50 | 24,443.63 |
| map | retained | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 3,013,467,214 | 3,005,062,538 | 30,134.67 | 30,050.63 |
| map | retained | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 535,514 | 451,032 | 16,734.81 | 14,094.75 |
| map | retained | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 788,715 | 704,233 | 24,647.34 | 22,007.28 |
| map | retained | 100,000 | edit_hit_single | 1 / entries | 1 | 707,950 | 622,188 | 707,950 | 622,188 |
| map | retained | 100,000 | edit_miss_single | 1 / entries | 1 | 355,515 | 269,753 | 355,515 | 269,753 |
| map | retained | 100,000 | extend_existing32 | 32 / entries | 1 | 8,162,126 | 8,076,364 | 255,066.44 | 252,386.38 |
| map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 1,474,919 | 1,389,157 | 46,091.22 | 43,411.16 |
| map | retained | 100,000 | extend_new32 | 32 / entries | 1 | 2,083,509 | 1,997,747 | 65,109.66 | 62,429.59 |
| map | retained | 100,000 | filter_map_half | 100,000 / entries | 1 | 1,262,058,518 | 1,261,970,863 | 12,620.59 | 12,619.71 |
| map | retained | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 1,791,193,206 | 1,782,788,530 | 17,911.93 | 17,827.89 |
| map | retained | 100,000 | find_first | 1 / entries | 1 | 190,364 | 105,882 | 190,364 | 105,882 |
| map | retained | 100,000 | find_last | 100,000 / entries | 1 | 96,112,924 | 96,028,442 | 961.13 | 960.28 |
| map | retained | 100,000 | find_middle | 50,001 / entries | 1 | 52,514,332 | 52,429,850 | 1,050.27 | 1,048.58 |
| map | retained | 100,000 | find_miss_full | 100,000 / entries | 1 | 96,113,071 | 96,028,589 | 961.13 | 960.29 |
| map | retained | 100,000 | first | 1 / calls | 1 | 190,845 | 106,363 | 190,845 | 106,363 |
| map | retained | 100,000 | fold | 100,000 / entries | 1 | 104,312,886 | 104,228,404 | 1,043.13 | 1,042.28 |
| map | retained | 100,000 | for_each | 100,000 / entries | 1 | 97,012,346 | 96,927,864 | 970.12 | 969.28 |
| map | retained | 100,000 | from_iter | 100,000 / entries | 1 | 2,407,347,752 | 2,407,260,060 | 24,073.48 | 24,072.60 |
| map | retained | 100,000 | get_hit_batch32 | 32 / entries | 1 | 4,425,371 | 4,341,014 | 138,292.84 | 135,656.69 |
| map | retained | 100,000 | get_hit_single | 1 / entries | 1 | 419,399 | 334,917 | 419,399 | 334,917 |
| map | retained | 100,000 | get_key_value_hit | 1 / entries | 1 | 419,739 | 335,009 | 419,739 | 335,009 |
| map | retained | 100,000 | get_key_value_miss | 1 / entries | 1 | 339,229 | 254,499 | 339,229 | 254,499 |
| map | retained | 100,000 | get_miss_single | 1 / entries | 1 | 338,881 | 254,399 | 338,881 | 254,399 |
| map | retained | 100,000 | insert_existing_single | 1 / entries | 1 | 671,041 | 585,279 | 671,041 | 585,279 |
| map | retained | 100,000 | insert_new_single | 1 / entries | 1 | 672,422 | 586,660 | 672,422 | 586,660 |
| map | retained | 100,000 | is_empty | 1 / calls | 1 | 93,501 | 9,138 | 93,501 | 9,138 |
| map | retained | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 788,938 | 704,456 | 24,654.31 | 22,014.25 |
| map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 98,212,904 | 98,128,422 | 982.13 | 981.28 |
| map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 371,133 | 286,651 | 11,597.91 | 8,957.84 |
| map | retained | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 664,347 | 579,865 | 20,760.84 | 18,120.78 |
| map | retained | 100,000 | iter_rev_full | 100,000 / entries | 1 | 101,898,244 | 101,813,762 | 1,018.98 | 1,018.14 |
| map | retained | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 588,351 | 503,869 | 18,385.97 | 15,745.91 |
| map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 67,418,826 | 67,334,344 | 674.19 | 673.34 |
| map | retained | 100,000 | keys_prefix32 | 32 / entries | 1 | 279,595 | 195,113 | 8,737.34 | 6,097.28 |
| map | retained | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 575,974 | 491,244 | 17,999.19 | 15,351.38 |
| map | retained | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 536,630 | 451,900 | 16,769.69 | 14,121.88 |
| map | retained | 100,000 | keys_rev_full | 100,000 / entries | 1 | 70,017,124 | 69,932,642 | 700.17 | 699.33 |
| map | retained | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 494,938 | 410,456 | 15,466.81 | 12,826.75 |
| map | retained | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 536,860 | 452,378 | 16,776.88 | 14,136.81 |
| map | retained | 100,000 | last | 1 / calls | 1 | 363,156 | 278,674 | 363,156 | 278,674 |
| map | retained | 100,000 | len | 1 / calls | 1 | 93,499 | 9,136 | 93,499 | 9,136 |
| map | retained | 100,000 | new | 1 / calls | 1 | 243,305 | 156,011 | 243,305 | 156,011 |
| map | retained | 100,000 | pop_first | 1 / entries | 1 | 290,596 | 204,834 | 290,596 | 204,834 |
| map | retained | 100,000 | pop_last | 1 / entries | 1 | 536,324 | 450,562 | 536,324 | 450,562 |
| map | retained | 100,000 | populate | 100,000 / entry | 196 | 4,073,022,994 | 4,055,968,238 | 40,730.23 | 40,559.68 |
| map | retained | 100,000 | put_existing_single | 1 / entries | 1 | 670,351 | 584,589 | 670,351 | 584,589 |
| map | retained | 100,000 | put_new_single | 1 / entries | 1 | 671,732 | 585,970 | 671,732 | 585,970 |
| map | retained | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 834,186 | 749,456 | 26,068.31 | 23,420.50 |
| map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 794,222 | 709,740 | 24,819.44 | 22,179.38 |
| map | retained | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 576,063 | 491,333 | 18,001.97 | 15,354.16 |
| map | retained | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 536,253 | 451,523 | 16,757.91 | 14,110.09 |
| map | retained | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 833,640 | 748,910 | 26,051.25 | 23,403.44 |
| map | retained | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 792,869 | 708,139 | 24,777.16 | 22,129.34 |
| map | retained | 100,000 | remove_hit_single | 1 / entries | 1 | 544,786 | 459,024 | 544,786 | 459,024 |
| map | retained | 100,000 | remove_miss_single | 1 / entries | 1 | 355,794 | 270,032 | 355,794 | 270,032 |
| map | retained | 100,000 | replace_hit_single | 1 / entries | 1 | 707,903 | 622,141 | 707,903 | 622,141 |
| map | retained | 100,000 | replace_miss_single | 1 / entries | 1 | 355,460 | 269,698 | 355,460 | 269,698 |
| map | retained | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 5,884,468,652 | 5,876,063,976 | 58,844.69 | 58,760.64 |
| map | retained | 100,000 | retain_budget32 | 32 / entries | 1 | 2,026,248 | 1,940,486 | 63,320.25 | 60,640.19 |
| map | retained | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 491,905 | 407,423 | 15,372.03 | 12,731.97 |
| map | retained | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 664,860 | 580,378 | 20,776.88 | 18,136.81 |
| map | retained | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 491,419 | 406,937 | 15,356.84 | 12,716.78 |
| map | retained | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 491,409 | 406,927 | 15,356.53 | 12,716.47 |
| map | retained | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 663,225 | 578,743 | 20,725.78 | 18,085.72 |
| map | retained | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 663,829 | 579,347 | 20,744.66 | 18,104.59 |
| map | retained | 100,000 | storage | 1 / calls | 1 | 92,726 | 8,363 | 92,726 | 8,363 |
| map | retained | 100,000 | swap_existing_single | 1 / entries | 1 | 671,459 | 585,697 | 671,459 | 585,697 |
| map | retained | 100,000 | swap_new_single | 1 / entries | 1 | 672,460 | 586,698 | 672,460 | 586,698 |
| map | retained | 100,000 | take_entry_hit_single | 1 / entries | 1 | 625,459 | 539,697 | 625,459 | 539,697 |
| map | retained | 100,000 | take_entry_miss_single | 1 / entries | 1 | 356,267 | 270,505 | 356,267 | 270,505 |
| map | retained | 100,000 | take_hit_single | 1 / entries | 1 | 625,177 | 539,415 | 625,177 | 539,415 |
| map | retained | 100,000 | take_miss_single | 1 / entries | 1 | 355,778 | 270,016 | 355,778 | 270,016 |
| map | retained | 100,000 | try_extend_new32 | 32 / entries | 1 | 2,090,230 | 2,004,468 | 65,319.69 | 62,639.62 |
| map | retained | 100,000 | try_fold_full | 100,000 / entries | 1 | 196,013,252 | 195,928,770 | 1,960.13 | 1,959.29 |
| map | retained | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 402,777 | 318,295 | 12,586.78 | 9,946.72 |
| map | retained | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 535,006 | 450,524 | 16,718.94 | 14,078.88 |
| map | retained | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 788,392 | 703,910 | 24,637.25 | 21,997.19 |
| map | retained | 100,000 | upsert_existing_single | 1 / entries | 1 | 707,954 | 622,192 | 707,954 | 622,192 |
| map | retained | 100,000 | upsert_new_single | 1 / entries | 1 | 691,956 | 606,194 | 691,956 | 606,194 |
| map | retained | 100,000 | values_full | 100,000 / entries | 1 | 97,712,470 | 97,627,988 | 977.12 | 976.28 |
| map | retained | 100,000 | values_prefix32 | 32 / entries | 1 | 370,539 | 286,057 | 11,579.34 | 8,939.28 |
| map | retained | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 788,225 | 703,743 | 24,632.03 | 21,991.97 |
| map | stable | 100 | all_false_first | 1 / entries | 1 | 201,688 | 117,128 | 201,688 | 117,128 |
| map | stable | 100 | all_true_full | 100 / entries | 1 | 278,990 | 194,430 | 2,789.90 | 1,944.30 |
| map | stable | 100 | any_first | 1 / entries | 1 | 201,717 | 117,157 | 201,717 | 117,157 |
| map | stable | 100 | any_miss_full | 100 / entries | 1 | 279,911 | 195,351 | 2,799.11 | 1,953.51 |
| map | stable | 100 | clear_all_bounded1024 | 100 / entries | 1 | 1,450,583 | 1,364,482 | 14,505.83 | 13,644.82 |
| map | stable | 100 | clear_budget32 | 32 / entries | 1 | 829,834 | 743,733 | 25,932.31 | 23,241.66 |
| map | stable | 100 | collect_seek75_page32 | 25 / entries | 1 | 228,176 | 143,631 | 9,127.04 | 5,745.24 |
| map | stable | 100 | contains_key_hit | 1 / entries | 1 | 107,204 | 22,644 | 107,204 | 22,644 |
| map | stable | 100 | contains_key_miss | 1 / entries | 1 | 107,100 | 22,540 | 107,100 | 22,540 |
| map | stable | 100 | copied | 100 / entries | 1 | 2,788,556 | 2,700,556 | 27,885.56 | 27,005.56 |
| map | stable | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 2,735,164 | 2,649,063 | 27,351.64 | 26,490.63 |
| map | stable | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 212,635 | 128,075 | 8,505.40 | 5,123 |
| map | stable | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 222,163 | 137,603 | 8,886.52 | 5,504.12 |
| map | stable | 100 | edit_hit_single | 1 / entries | 1 | 381,563 | 295,462 | 381,563 | 295,462 |
| map | stable | 100 | edit_miss_single | 1 / entries | 1 | 124,615 | 38,514 | 124,615 | 38,514 |
| map | stable | 100 | extend_existing32 | 32 / entries | 1 | 847,161 | 761,060 | 26,473.78 | 23,783.12 |
| map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 881,553 | 795,452 | 27,548.53 | 24,857.88 |
| map | stable | 100 | extend_new32 | 32 / entries | 1 | 1,109,622 | 1,023,521 | 34,675.69 | 31,985.03 |
| map | stable | 100 | filter_map_half | 100 / entries | 1 | 1,571,653 | 1,483,653 | 15,716.53 | 14,836.53 |
| map | stable | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 1,517,092 | 1,430,991 | 15,170.92 | 14,309.91 |
| map | stable | 100 | find_first | 1 / entries | 1 | 201,707 | 117,147 | 201,707 | 117,147 |
| map | stable | 100 | find_last | 100 / entries | 1 | 279,647 | 195,087 | 2,796.47 | 1,950.87 |
| map | stable | 100 | find_middle | 51 / entries | 1 | 238,168 | 153,608 | 4,669.96 | 3,011.92 |
| map | stable | 100 | find_miss_full | 100 / entries | 1 | 279,794 | 195,234 | 2,797.94 | 1,952.34 |
| map | stable | 100 | first | 1 / calls | 1 | 202,188 | 117,628 | 202,188 | 117,628 |
| map | stable | 100 | fold | 100 / entries | 1 | 287,818 | 203,258 | 2,878.18 | 2,032.58 |
| map | stable | 100 | for_each | 100 / entries | 1 | 279,978 | 195,418 | 2,799.78 | 1,954.18 |
| map | stable | 100 | from_iter | 100 / entries | 1 | 2,591,263 | 2,503,263 | 25,912.63 | 25,032.63 |
| map | stable | 100 | get_hit_batch32 | 32 / entries | 1 | 446,053 | 361,594 | 13,939.16 | 11,299.81 |
| map | stable | 100 | get_hit_single | 1 / entries | 1 | 187,766 | 103,206 | 187,766 | 103,206 |
| map | stable | 100 | get_key_value_hit | 1 / entries | 1 | 187,621 | 103,061 | 187,621 | 103,061 |
| map | stable | 100 | get_key_value_miss | 1 / entries | 1 | 107,028 | 22,468 | 107,028 | 22,468 |
| map | stable | 100 | get_miss_single | 1 / entries | 1 | 107,165 | 22,605 | 107,165 | 22,605 |
| map | stable | 100 | insert_existing_single | 1 / entries | 1 | 357,379 | 271,278 | 357,379 | 271,278 |
| map | stable | 100 | insert_new_single | 1 / entries | 1 | 359,185 | 273,084 | 359,185 | 273,084 |
| map | stable | 100 | is_empty | 1 / calls | 1 | 94,406 | 9,845 | 94,406 | 9,845 |
| map | stable | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 222,330 | 137,770 | 8,893.20 | 5,510.80 |
| map | stable | 100 | iter_full | 100 / entries | 1 | 281,736 | 197,176 | 2,817.36 | 1,971.76 |
| map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 222,402 | 137,842 | 6,950.06 | 4,307.56 |
| map | stable | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 228,125 | 143,580 | 7,128.91 | 4,486.88 |
| map | stable | 100 | iter_rev_full | 100 / entries | 1 | 290,903 | 206,343 | 2,909.03 | 2,063.43 |
| map | stable | 100 | iter_rev_prefix32 | 32 / entries | 1 | 231,847 | 147,287 | 7,245.22 | 4,602.72 |
| map | stable | 100 | keys_full | 100 / entries | 1 | 249,438 | 164,878 | 2,494.38 | 1,648.78 |
| map | stable | 100 | keys_prefix32 | 32 / entries | 1 | 210,696 | 126,136 | 6,584.25 | 3,941.75 |
| map | stable | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 218,545 | 133,985 | 8,741.80 | 5,359.40 |
| map | stable | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 213,720 | 129,160 | 8,548.80 | 5,166.40 |
| map | stable | 100 | keys_rev_full | 100 / entries | 1 | 256,782 | 172,222 | 2,567.82 | 1,722.22 |
| map | stable | 100 | keys_rev_prefix32 | 32 / entries | 1 | 218,400 | 133,840 | 6,825 | 4,182.50 |
| map | stable | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 213,664 | 129,104 | 8,546.56 | 5,164.16 |
| map | stable | 100 | last | 1 / calls | 1 | 124,754 | 40,194 | 124,754 | 40,194 |
| map | stable | 100 | len | 1 / calls | 1 | 94,404 | 9,843 | 94,404 | 9,843 |
| map | stable | 100 | new | 1 / calls | 1 | 399,763 | 312,164 | 399,763 | 312,164 |
| map | stable | 100 | pop_first | 1 / entries | 1 | 387,222 | 301,121 | 387,222 | 301,121 |
| map | stable | 100 | pop_last | 1 / entries | 1 | 380,116 | 294,015 | 380,116 | 294,015 |
| map | stable | 100 | populate | 100 / entry | 1 | 2,598,087 | 2,512,195 | 25,980.87 | 25,121.95 |
| map | stable | 100 | put_existing_single | 1 / entries | 1 | 356,689 | 270,588 | 356,689 | 270,588 |
| map | stable | 100 | put_new_single | 1 / entries | 1 | 358,495 | 272,394 | 358,495 | 272,394 |
| map | stable | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 235,505 | 150,945 | 9,420.20 | 6,037.80 |
| map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 229,950 | 145,390 | 9,198 | 5,815.60 |
| map | stable | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 218,746 | 134,201 | 8,749.84 | 5,368.04 |
| map | stable | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 213,475 | 128,915 | 8,539 | 5,156.60 |
| map | stable | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 234,284 | 149,739 | 9,371.36 | 5,989.56 |
| map | stable | 100 | read_page_seek75_page32 | 25 / entries | 1 | 228,976 | 144,416 | 9,159.04 | 5,776.64 |
| map | stable | 100 | remove_hit_single | 1 / entries | 1 | 464,638 | 378,537 | 464,638 | 378,537 |
| map | stable | 100 | remove_miss_single | 1 / entries | 1 | 124,602 | 38,501 | 124,602 | 38,501 |
| map | stable | 100 | replace_hit_single | 1 / entries | 1 | 381,516 | 295,415 | 381,516 | 295,415 |
| map | stable | 100 | replace_miss_single | 1 / entries | 1 | 124,560 | 38,459 | 124,560 | 38,459 |
| map | stable | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,663,080 | 4,576,979 | 46,630.80 | 45,769.79 |
| map | stable | 100 | retain_budget32 | 32 / entries | 1 | 1,201,879 | 1,115,778 | 37,558.72 | 34,868.06 |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 216,016 | 131,456 | 6,750.50 | 4,108 |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 227,901 | 143,356 | 7,121.91 | 4,479.88 |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 215,530 | 130,970 | 6,735.31 | 4,092.81 |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 215,520 | 130,960 | 6,735 | 4,092.50 |
| map | stable | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 227,003 | 142,458 | 7,093.84 | 4,451.81 |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 226,870 | 142,325 | 7,089.69 | 4,447.66 |
| map | stable | 100 | storage | 1 / calls | 1 | 93,754 | 9,079 | 93,754 | 9,079 |
| map | stable | 100 | swap_existing_single | 1 / entries | 1 | 357,899 | 271,798 | 357,899 | 271,798 |
| map | stable | 100 | swap_new_single | 1 / entries | 1 | 359,222 | 273,121 | 359,222 | 273,121 |
| map | stable | 100 | take_entry_hit_single | 1 / entries | 1 | 465,357 | 379,256 | 465,357 | 379,256 |
| map | stable | 100 | take_entry_miss_single | 1 / entries | 1 | 124,576 | 38,475 | 124,576 | 38,475 |
| map | stable | 100 | take_hit_single | 1 / entries | 1 | 465,131 | 379,030 | 465,131 | 379,030 |
| map | stable | 100 | take_miss_single | 1 / entries | 1 | 124,585 | 38,484 | 124,585 | 38,484 |
| map | stable | 100 | try_extend_new32 | 32 / entries | 1 | 1,108,894 | 1,022,793 | 34,652.94 | 31,962.28 |
| map | stable | 100 | try_fold_full | 100 / entries | 1 | 379,884 | 295,324 | 3,798.84 | 2,953.24 |
| map | stable | 100 | try_fold_prefix32 | 32 / entries | 1 | 254,046 | 169,486 | 7,938.94 | 5,296.44 |
| map | stable | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 212,156 | 127,596 | 8,486.24 | 5,103.84 |
| map | stable | 100 | try_next_seek75_page32 | 25 / entries | 1 | 221,837 | 137,277 | 8,873.48 | 5,491.08 |
| map | stable | 100 | upsert_existing_single | 1 / entries | 1 | 381,567 | 295,466 | 381,567 | 295,466 |
| map | stable | 100 | upsert_new_single | 1 / entries | 1 | 382,012 | 295,911 | 382,012 | 295,911 |
| map | stable | 100 | values_full | 100 / entries | 1 | 280,802 | 196,242 | 2,808.02 | 1,962.42 |
| map | stable | 100 | values_prefix32 | 32 / entries | 1 | 221,808 | 137,248 | 6,931.50 | 4,289 |
| map | stable | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 221,690 | 137,130 | 8,867.60 | 5,485.20 |
| map | stable | 10,000 | all_false_first | 1 / entries | 1 | 204,543 | 119,959 | 204,543 | 119,959 |
| map | stable | 10,000 | all_true_full | 10,000 / entries | 1 | 10,126,685 | 10,042,101 | 1,012.67 | 1,004.21 |
| map | stable | 10,000 | any_first | 1 / entries | 1 | 204,572 | 119,988 | 204,572 | 119,988 |
| map | stable | 10,000 | any_miss_full | 10,000 / entries | 1 | 10,216,706 | 10,132,122 | 1,021.67 | 1,013.21 |
| map | stable | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 166,168,407 | 165,307,397 | 16,616.84 | 16,530.74 |
| map | stable | 10,000 | clear_budget32 | 32 / entries | 1 | 1,369,642 | 1,283,541 | 42,801.31 | 40,110.66 |
| map | stable | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 164,668 | 80,084 | 5,145.88 | 2,502.62 |
| map | stable | 10,000 | contains_key_hit | 1 / entries | 1 | 112,290 | 27,458 | 112,290 | 27,458 |
| map | stable | 10,000 | contains_key_miss | 1 / entries | 1 | 112,280 | 27,448 | 112,280 | 27,448 |
| map | stable | 10,000 | copied | 10,000 / entries | 1 | 304,984,008 | 304,895,992 | 30,498.40 | 30,489.60 |
| map | stable | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 324,789,116 | 323,928,106 | 32,478.91 | 32,392.81 |
| map | stable | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 145,653 | 61,069 | 4,551.66 | 1,908.41 |
| map | stable | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 158,466 | 73,882 | 4,952.06 | 2,308.81 |
| map | stable | 10,000 | edit_hit_single | 1 / entries | 1 | 546,282 | 460,181 | 546,282 | 460,181 |
| map | stable | 10,000 | edit_miss_single | 1 / entries | 1 | 132,007 | 45,906 | 132,007 | 45,906 |
| map | stable | 10,000 | extend_existing32 | 32 / entries | 1 | 2,961,834 | 2,875,733 | 92,557.31 | 89,866.66 |
| map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 1,558,302 | 1,472,201 | 48,696.94 | 46,006.28 |
| map | stable | 10,000 | extend_new32 | 32 / entries | 1 | 1,861,353 | 1,775,252 | 58,167.28 | 55,476.62 |
| map | stable | 10,000 | filter_map_half | 10,000 / entries | 1 | 151,445,373 | 151,357,357 | 15,144.54 | 15,135.74 |
| map | stable | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 164,855,184 | 163,994,174 | 16,485.52 | 16,399.42 |
| map | stable | 10,000 | find_first | 1 / entries | 1 | 204,562 | 119,978 | 204,562 | 119,978 |
| map | stable | 10,000 | find_last | 10,000 / entries | 1 | 10,206,542 | 10,121,958 | 1,020.65 | 1,012.20 |
| map | stable | 10,000 | find_middle | 5,001 / entries | 1 | 5,684,972 | 5,600,388 | 1,136.77 | 1,119.85 |
| map | stable | 10,000 | find_miss_full | 10,000 / entries | 1 | 10,206,689 | 10,122,105 | 1,020.67 | 1,012.21 |
| map | stable | 10,000 | first | 1 / calls | 1 | 205,043 | 120,459 | 205,043 | 120,459 |
| map | stable | 10,000 | fold | 10,000 / entries | 1 | 11,026,504 | 10,941,920 | 1,102.65 | 1,094.19 |
| map | stable | 10,000 | for_each | 10,000 / entries | 1 | 10,295,964 | 10,211,380 | 1,029.60 | 1,021.14 |
| map | stable | 10,000 | from_iter | 10,000 / entries | 1 | 302,386,880 | 302,298,838 | 30,238.69 | 30,229.88 |
| map | stable | 10,000 | get_hit_batch32 | 32 / entries | 1 | 1,395,478 | 1,311,019 | 43,608.69 | 40,969.34 |
| map | stable | 10,000 | get_hit_single | 1 / entries | 1 | 112,358 | 27,774 | 112,358 | 27,774 |
| map | stable | 10,000 | get_key_value_hit | 1 / entries | 1 | 112,702 | 27,870 | 112,702 | 27,870 |
| map | stable | 10,000 | get_key_value_miss | 1 / entries | 1 | 112,203 | 27,371 | 112,203 | 27,371 |
| map | stable | 10,000 | get_miss_single | 1 / entries | 1 | 111,851 | 27,267 | 111,851 | 27,267 |
| map | stable | 10,000 | insert_existing_single | 1 / entries | 1 | 523,577 | 437,476 | 523,577 | 437,476 |
| map | stable | 10,000 | insert_new_single | 1 / entries | 1 | 526,081 | 439,980 | 526,081 | 439,980 |
| map | stable | 10,000 | is_empty | 1 / calls | 1 | 94,540 | 9,854 | 94,540 | 9,854 |
| map | stable | 10,000 | iter_from_seek75_page32 | 32 / entries | 1 | 158,689 | 74,105 | 4,959.03 | 2,315.78 |
| map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 10,416,522 | 10,331,938 | 1,041.65 | 1,033.19 |
| map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 234,501 | 149,917 | 7,328.16 | 4,684.91 |
| map | stable | 10,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 181,442 | 96,858 | 5,670.06 | 3,026.81 |
| map | stable | 10,000 | iter_rev_full | 10,000 / entries | 1 | 10,815,423 | 10,730,839 | 1,081.54 | 1,073.08 |
| map | stable | 10,000 | iter_rev_prefix32 | 32 / entries | 1 | 179,145 | 94,561 | 5,598.28 | 2,955.03 |
| map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 7,369,028 | 7,284,444 | 736.90 | 728.44 |
| map | stable | 10,000 | keys_prefix32 | 32 / entries | 1 | 221,488 | 136,904 | 6,921.50 | 4,278.25 |
| map | stable | 10,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 174,779 | 89,833 | 5,461.84 | 2,807.28 |
| map | stable | 10,000 | keys_range_seek75_page32 | 32 / entries | 1 | 146,812 | 61,980 | 4,587.88 | 1,936.88 |
| map | stable | 10,000 | keys_rev_full | 10,000 / entries | 1 | 7,665,959 | 7,581,375 | 766.60 | 758.14 |
| map | stable | 10,000 | keys_rev_prefix32 | 32 / entries | 1 | 166,712 | 82,128 | 5,209.75 | 2,566.50 |
| map | stable | 10,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 146,999 | 62,415 | 4,593.72 | 1,950.47 |
| map | stable | 10,000 | last | 1 / calls | 1 | 133,321 | 48,737 | 133,321 | 48,737 |
| map | stable | 10,000 | len | 1 / calls | 1 | 94,538 | 9,852 | 94,538 | 9,852 |
| map | stable | 10,000 | new | 1 / calls | 1 | 399,810 | 312,193 | 399,810 | 312,193 |
| map | stable | 10,000 | pop_first | 1 / entries | 1 | 388,013 | 301,912 | 388,013 | 301,912 |
| map | stable | 10,000 | pop_last | 1 / entries | 1 | 386,205 | 300,104 | 386,205 | 300,104 |
| map | stable | 10,000 | populate | 10,000 / entry | 20 | 304,046,147 | 302,299,645 | 30,404.61 | 30,229.96 |
| map | stable | 10,000 | put_existing_single | 1 / entries | 1 | 522,887 | 436,786 | 522,887 | 436,786 |
| map | stable | 10,000 | put_new_single | 1 / entries | 1 | 525,391 | 439,290 | 525,391 | 439,290 |
| map | stable | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 356,287 | 271,341 | 11,133.97 | 8,479.41 |
| map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 327,653 | 243,069 | 10,239.16 | 7,595.91 |
| map | stable | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 175,146 | 90,200 | 5,473.31 | 2,818.75 |
| map | stable | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 146,435 | 61,603 | 4,576.09 | 1,925.09 |
| map | stable | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 355,103 | 270,157 | 11,096.97 | 8,442.41 |
| map | stable | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 326,347 | 241,515 | 10,198.34 | 7,547.34 |
| map | stable | 10,000 | remove_hit_single | 1 / entries | 1 | 382,724 | 296,623 | 382,724 | 296,623 |
| map | stable | 10,000 | remove_miss_single | 1 / entries | 1 | 132,286 | 46,185 | 132,286 | 46,185 |
| map | stable | 10,000 | replace_hit_single | 1 / entries | 1 | 546,235 | 460,134 | 546,235 | 460,134 |
| map | stable | 10,000 | replace_miss_single | 1 / entries | 1 | 131,952 | 45,851 | 131,952 | 45,851 |
| map | stable | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 552,246,207 | 551,385,197 | 55,224.62 | 55,138.52 |
| map | stable | 10,000 | retain_budget32 | 32 / entries | 1 | 2,278,912 | 2,192,811 | 71,216 | 68,525.34 |
| map | stable | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 168,223 | 83,639 | 5,256.97 | 2,613.72 |
| map | stable | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 180,964 | 96,380 | 5,655.12 | 3,011.88 |
| map | stable | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 167,737 | 83,153 | 5,241.78 | 2,598.53 |
| map | stable | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 167,727 | 83,143 | 5,241.47 | 2,598.22 |
| map | stable | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 180,320 | 95,736 | 5,635 | 2,991.75 |
| map | stable | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 179,933 | 95,349 | 5,622.91 | 2,979.66 |
| map | stable | 10,000 | storage | 1 / calls | 1 | 93,765 | 9,079 | 93,765 | 9,079 |
| map | stable | 10,000 | swap_existing_single | 1 / entries | 1 | 524,098 | 437,997 | 524,098 | 437,997 |
| map | stable | 10,000 | swap_new_single | 1 / entries | 1 | 526,119 | 440,018 | 526,119 | 440,018 |
| map | stable | 10,000 | take_entry_hit_single | 1 / entries | 1 | 383,445 | 297,344 | 383,445 | 297,344 |
| map | stable | 10,000 | take_entry_miss_single | 1 / entries | 1 | 132,276 | 46,175 | 132,276 | 46,175 |
| map | stable | 10,000 | take_hit_single | 1 / entries | 1 | 383,218 | 297,117 | 383,218 | 297,117 |
| map | stable | 10,000 | take_miss_single | 1 / entries | 1 | 132,270 | 46,169 | 132,270 | 46,169 |
| map | stable | 10,000 | try_extend_new32 | 32 / entries | 1 | 1,867,811 | 1,781,710 | 58,369.09 | 55,678.44 |
| map | stable | 10,000 | try_fold_full | 10,000 / entries | 1 | 20,196,870 | 20,112,286 | 2,019.69 | 2,011.23 |
| map | stable | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 266,145 | 181,561 | 8,317.03 | 5,673.78 |
| map | stable | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 145,145 | 60,561 | 4,535.78 | 1,892.53 |
| map | stable | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 157,913 | 73,329 | 4,934.78 | 2,291.53 |
| map | stable | 10,000 | upsert_existing_single | 1 / entries | 1 | 546,286 | 460,185 | 546,286 | 460,185 |
| map | stable | 10,000 | upsert_new_single | 1 / entries | 1 | 716,319 | 630,218 | 716,319 | 630,218 |
| map | stable | 10,000 | values_full | 10,000 / entries | 1 | 10,366,088 | 10,281,504 | 1,036.61 | 1,028.15 |
| map | stable | 10,000 | values_prefix32 | 32 / entries | 1 | 233,907 | 149,323 | 7,309.59 | 4,666.34 |
| map | stable | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 157,976 | 73,392 | 4,936.75 | 2,293.50 |
| map | stable | 100,000 | all_false_first | 1 / entries | 1 | 203,373 | 118,789 | 203,373 | 118,789 |
| map | stable | 100,000 | all_true_full | 100,000 / entries | 1 | 98,518,305 | 98,433,721 | 985.18 | 984.34 |
| map | stable | 100,000 | any_first | 1 / entries | 1 | 203,402 | 118,818 | 203,402 | 118,818 |
| map | stable | 100,000 | any_miss_full | 100,000 / entries | 1 | 99,418,326 | 99,333,742 | 994.18 | 993.34 |
| map | stable | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 2,902,223,204 | 2,893,785,306 | 29,022.23 | 28,937.85 |
| map | stable | 100,000 | clear_budget32 | 32 / entries | 1 | 2,153,338 | 2,067,237 | 67,291.81 | 64,601.16 |
| map | stable | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 169,701 | 85,117 | 5,303.16 | 2,659.91 |
| map | stable | 100,000 | contains_key_hit | 1 / entries | 1 | 112,550 | 27,718 | 112,550 | 27,718 |
| map | stable | 100,000 | contains_key_miss | 1 / entries | 1 | 112,426 | 27,594 | 112,426 | 27,594 |
| map | stable | 100,000 | copied | 100,000 / entries | 1 | 3,180,140,836 | 3,180,052,820 | 31,801.41 | 31,800.53 |
| map | stable | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 3,324,953,673 | 3,316,515,775 | 33,249.54 | 33,165.16 |
| map | stable | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 150,196 | 65,612 | 4,693.62 | 2,050.38 |
| map | stable | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 163,133 | 78,549 | 5,097.91 | 2,454.66 |
| map | stable | 100,000 | edit_hit_single | 1 / entries | 1 | 561,362 | 475,261 | 561,362 | 475,261 |
| map | stable | 100,000 | edit_miss_single | 1 / entries | 1 | 129,010 | 42,909 | 129,010 | 42,909 |
| map | stable | 100,000 | extend_existing32 | 32 / entries | 1 | 7,768,125 | 7,682,024 | 242,753.91 | 240,063.25 |
| map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 1,720,918 | 1,634,817 | 53,778.69 | 51,088.03 |
| map | stable | 100,000 | extend_new32 | 32 / entries | 1 | 2,488,981 | 2,402,880 | 77,780.66 | 75,090 |
| map | stable | 100,000 | filter_map_half | 100,000 / entries | 1 | 1,627,883,301 | 1,627,795,285 | 16,278.83 | 16,277.95 |
| map | stable | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 1,721,056,704 | 1,712,618,806 | 17,210.57 | 17,126.19 |
| map | stable | 100,000 | find_first | 1 / entries | 1 | 203,392 | 118,808 | 203,392 | 118,808 |
| map | stable | 100,000 | find_last | 100,000 / entries | 1 | 99,318,162 | 99,233,578 | 993.18 | 992.34 |
| map | stable | 100,000 | find_middle | 50,001 / entries | 1 | 54,164,855 | 54,080,271 | 1,083.28 | 1,081.58 |
| map | stable | 100,000 | find_miss_full | 100,000 / entries | 1 | 99,318,309 | 99,233,725 | 993.18 | 992.34 |
| map | stable | 100,000 | first | 1 / calls | 1 | 203,873 | 119,289 | 203,873 | 119,289 |
| map | stable | 100,000 | fold | 100,000 / entries | 1 | 107,518,124 | 107,433,540 | 1,075.18 | 1,074.34 |
| map | stable | 100,000 | for_each | 100,000 / entries | 1 | 100,217,584 | 100,133,000 | 1,002.18 | 1,001.33 |
| map | stable | 100,000 | from_iter | 100,000 / entries | 1 | 3,139,939,399 | 3,139,851,357 | 31,399.39 | 31,398.51 |
| map | stable | 100,000 | get_hit_batch32 | 32 / entries | 1 | 1,401,076 | 1,316,617 | 43,783.62 | 41,144.28 |
| map | stable | 100,000 | get_hit_single | 1 / entries | 1 | 112,618 | 28,034 | 112,618 | 28,034 |
| map | stable | 100,000 | get_key_value_hit | 1 / entries | 1 | 112,962 | 28,130 | 112,962 | 28,130 |
| map | stable | 100,000 | get_key_value_miss | 1 / entries | 1 | 112,349 | 27,517 | 112,349 | 27,517 |
| map | stable | 100,000 | get_miss_single | 1 / entries | 1 | 111,997 | 27,413 | 111,997 | 27,413 |
| map | stable | 100,000 | insert_existing_single | 1 / entries | 1 | 524,335 | 438,234 | 524,335 | 438,234 |
| map | stable | 100,000 | insert_new_single | 1 / entries | 1 | 525,716 | 439,615 | 525,716 | 439,615 |
| map | stable | 100,000 | is_empty | 1 / calls | 1 | 94,540 | 9,854 | 94,540 | 9,854 |
| map | stable | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 163,356 | 78,772 | 5,104.88 | 2,461.62 |
| map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 101,418,142 | 101,333,558 | 1,014.18 | 1,013.34 |
| map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 224,856 | 140,272 | 7,026.75 | 4,383.50 |
| map | stable | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 196,437 | 111,853 | 6,138.66 | 3,495.41 |
| map | stable | 100,000 | iter_rev_full | 100,000 / entries | 1 | 105,272,715 | 105,188,131 | 1,052.73 | 1,051.88 |
| map | stable | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 200,444 | 115,860 | 6,263.88 | 3,620.62 |
| map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 71,018,216 | 70,933,632 | 710.18 | 709.34 |
| map | stable | 100,000 | keys_prefix32 | 32 / entries | 1 | 213,494 | 128,910 | 6,671.69 | 4,028.44 |
| map | stable | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 191,434 | 106,602 | 5,982.31 | 3,331.31 |
| map | stable | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 151,316 | 66,484 | 4,728.62 | 2,077.62 |
| map | stable | 100,000 | keys_rev_full | 100,000 / entries | 1 | 73,785,747 | 73,701,163 | 737.86 | 737.01 |
| map | stable | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 187,207 | 102,623 | 5,850.22 | 3,206.97 |
| map | stable | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 151,542 | 66,958 | 4,735.69 | 2,092.44 |
| map | stable | 100,000 | last | 1 / calls | 1 | 136,623 | 51,921 | 136,623 | 51,921 |
| map | stable | 100,000 | len | 1 / calls | 1 | 94,538 | 9,852 | 94,538 | 9,852 |
| map | stable | 100,000 | new | 1 / calls | 1 | 399,810 | 312,193 | 399,810 | 312,193 |
| map | stable | 100,000 | pop_first | 1 / entries | 1 | 384,101 | 298,000 | 384,101 | 298,000 |
| map | stable | 100,000 | pop_last | 1 / entries | 1 | 389,829 | 303,728 | 389,829 | 303,728 |
| map | stable | 100,000 | populate | 100,000 / entry | 196 | 4,756,345,554 | 4,739,220,961 | 47,563.46 | 47,392.21 |
| map | stable | 100,000 | put_existing_single | 1 / entries | 1 | 523,645 | 437,544 | 523,645 | 437,544 |
| map | stable | 100,000 | put_new_single | 1 / entries | 1 | 525,026 | 438,925 | 525,026 | 438,925 |
| map | stable | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 452,942 | 368,110 | 14,154.44 | 11,503.44 |
| map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 412,196 | 327,612 | 12,881.12 | 10,237.88 |
| map | stable | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 191,523 | 106,691 | 5,985.09 | 3,334.09 |
| map | stable | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 150,939 | 66,107 | 4,716.84 | 2,065.84 |
| map | stable | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 452,396 | 367,564 | 14,137.38 | 11,486.38 |
| map | stable | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 410,851 | 326,019 | 12,839.09 | 10,188.09 |
| map | stable | 100,000 | remove_hit_single | 1 / entries | 1 | 398,188 | 312,087 | 398,188 | 312,087 |
| map | stable | 100,000 | remove_miss_single | 1 / entries | 1 | 129,289 | 43,188 | 129,289 | 43,188 |
| map | stable | 100,000 | replace_hit_single | 1 / entries | 1 | 561,315 | 475,214 | 561,315 | 475,214 |
| map | stable | 100,000 | replace_miss_single | 1 / entries | 1 | 128,955 | 42,854 | 128,955 | 42,854 |
| map | stable | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 6,434,904,152 | 6,426,466,254 | 64,349.04 | 64,264.66 |
| map | stable | 100,000 | retain_budget32 | 32 / entries | 1 | 2,333,033 | 2,246,932 | 72,907.28 | 70,216.62 |
| map | stable | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 184,175 | 99,591 | 5,755.47 | 3,112.22 |
| map | stable | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 196,954 | 112,370 | 6,154.81 | 3,511.56 |
| map | stable | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 183,689 | 99,105 | 5,740.28 | 3,097.03 |
| map | stable | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 183,679 | 99,095 | 5,739.97 | 3,096.72 |
| map | stable | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 195,315 | 110,731 | 6,103.59 | 3,460.34 |
| map | stable | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 195,923 | 111,339 | 6,122.59 | 3,479.34 |
| map | stable | 100,000 | storage | 1 / calls | 1 | 93,765 | 9,079 | 93,765 | 9,079 |
| map | stable | 100,000 | swap_existing_single | 1 / entries | 1 | 524,856 | 438,755 | 524,856 | 438,755 |
| map | stable | 100,000 | swap_new_single | 1 / entries | 1 | 525,754 | 439,653 | 525,754 | 439,653 |
| map | stable | 100,000 | take_entry_hit_single | 1 / entries | 1 | 398,968 | 312,867 | 398,968 | 312,867 |
| map | stable | 100,000 | take_entry_miss_single | 1 / entries | 1 | 129,766 | 43,665 | 129,766 | 43,665 |
| map | stable | 100,000 | take_hit_single | 1 / entries | 1 | 398,682 | 312,581 | 398,682 | 312,581 |
| map | stable | 100,000 | take_miss_single | 1 / entries | 1 | 129,273 | 43,172 | 129,273 | 43,172 |
| map | stable | 100,000 | try_extend_new32 | 32 / entries | 1 | 2,495,462 | 2,409,361 | 77,983.19 | 75,292.53 |
| map | stable | 100,000 | try_fold_full | 100,000 / entries | 1 | 199,218,490 | 199,133,906 | 1,992.18 | 1,991.34 |
| map | stable | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 256,500 | 171,916 | 8,015.62 | 5,372.38 |
| map | stable | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 149,688 | 65,104 | 4,677.75 | 2,034.50 |
| map | stable | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 162,810 | 78,226 | 5,087.81 | 2,444.56 |
| map | stable | 100,000 | upsert_existing_single | 1 / entries | 1 | 561,366 | 475,265 | 561,366 | 475,265 |
| map | stable | 100,000 | upsert_new_single | 1 / entries | 1 | 712,957 | 626,856 | 712,957 | 626,856 |
| map | stable | 100,000 | values_full | 100,000 / entries | 1 | 100,917,708 | 100,833,124 | 1,009.18 | 1,008.33 |
| map | stable | 100,000 | values_prefix32 | 32 / entries | 1 | 224,262 | 139,678 | 7,008.19 | 4,364.94 |
| map | stable | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 162,643 | 78,059 | 5,082.59 | 2,439.34 |
| node-store | retained | 100 | contains-batch | 32 / call | 1 | 213,399 | 128,821 | 6,668.72 | 4,025.66 |
| node-store | retained | 100 | contains-missing | 1 / call | 1 | 97,710 | 13,239 | 97,710 | 13,239 |
| node-store | retained | 100 | contains-single | 1 / call | 1 | 97,530 | 13,183 | 97,530 | 13,183 |
| node-store | retained | 100 | edit-batch | 32 / call | 1 | 664,196 | 578,395 | 20,756.12 | 18,074.84 |
| node-store | retained | 100 | edit-single | 1 / call | 1 | 190,814 | 105,114 | 190,814 | 105,114 |
| node-store | retained | 100 | get-batch | 32 / call | 1 | 228,716 | 144,138 | 7,147.38 | 4,504.31 |
| node-store | retained | 100 | get-missing | 1 / call | 1 | 97,815 | 13,344 | 97,815 | 13,344 |
| node-store | retained | 100 | get-single | 1 / call | 1 | 98,038 | 13,691 | 98,038 | 13,691 |
| node-store | retained | 100 | ids-full | 100 / entry | 1 | 237,602 | 153,255 | 2,376.02 | 1,532.55 |
| node-store | retained | 100 | ids-try-next | 100 / entry | 1 | 236,205 | 151,858 | 2,362.05 | 1,518.58 |
| node-store | retained | 100 | insert-batch | 32 / call | 1 | 933,303 | 847,006 | 29,165.72 | 26,468.94 |
| node-store | retained | 100 | insert-single | 1 / call | 1 | 197,265 | 111,202 | 197,265 | 111,202 |
| node-store | retained | 100 | is-empty | 1 / call | 1 | 92,911 | 8,803 | 92,911 | 8,803 |
| node-store | retained | 100 | iter-from-after-last | 1 / call | 1 | 109,852 | 25,505 | 109,852 | 25,505 |
| node-store | retained | 100 | iter-from-middle | 32 / entry | 1 | 142,184 | 57,837 | 4,443.25 | 1,807.41 |
| node-store | retained | 100 | iter-full | 100 / entry | 1 | 186,087 | 101,740 | 1,860.87 | 1,017.40 |
| node-store | retained | 100 | iter-ids-full | 100 / entry | 1 | 237,663 | 153,316 | 2,376.63 | 1,533.16 |
| node-store | retained | 100 | iter-try-next | 100 / entry | 1 | 184,734 | 100,387 | 1,847.34 | 1,003.87 |
| node-store | retained | 100 | iter-try-next-id | 100 / entry | 1 | 236,179 | 151,832 | 2,361.79 | 1,518.32 |
| node-store | retained | 100 | len | 1 / call | 1 | 92,920 | 8,812 | 92,920 | 8,812 |
| node-store | retained | 100 | populate | 100 / entry | 1 | 2,627,322 | 2,541,473 | 26,273.22 | 25,414.73 |
| node-store | retained | 100 | remove-batch | 32 / call | 1 | 2,519,858 | 2,434,057 | 78,745.56 | 76,064.28 |
| node-store | retained | 100 | remove-missing | 1 / call | 1 | 125,556 | 39,711 | 125,556 | 39,711 |
| node-store | retained | 100 | remove-single | 1 / call | 1 | 325,479 | 239,779 | 325,479 | 239,779 |
| node-store | retained | 100 | scan-after-last | 1 / call | 1 | 108,943 | 24,596 | 108,943 | 24,596 |
| node-store | retained | 100 | scan-after-removed | 1 / call | 1 | 241,940 | 157,454 | 241,940 | 157,454 |
| node-store | retained | 100 | scan-middle | 1 / call | 1 | 232,596 | 147,984 | 232,596 | 147,984 |
| node-store | retained | 100 | scan-pages-256 | 100 / entry | 1 | 215,652 | 131,305 | 2,156.52 | 1,313.05 |
| node-store | retained | 100 | scan-pages-32 | 100 / entry | 1 | 257,342 | 172,995 | 2,573.42 | 1,729.95 |
| node-store | retained | 100 | scan-prefix | 1 / call | 1 | 230,485 | 145,873 | 230,485 | 145,873 |
| node-store | retained | 100 | scan-zero | 1 / call | 1 | 89,625 | 5,517 | 89,625 | 5,517 |
| node-store | retained | 10,000 | contains-batch | 32 / call | 1 | 1,610,633 | 1,525,918 | 50,332.28 | 47,684.94 |
| node-store | retained | 10,000 | contains-missing | 1 / call | 1 | 339,422 | 254,707 | 339,422 | 254,707 |
| node-store | retained | 10,000 | contains-single | 1 / call | 1 | 259,267 | 174,562 | 259,267 | 174,562 |
| node-store | retained | 10,000 | edit-batch | 32 / call | 1 | 3,499,057 | 3,412,989 | 109,345.53 | 106,655.91 |
| node-store | retained | 10,000 | edit-single | 1 / call | 1 | 594,650 | 508,582 | 594,650 | 508,582 |
| node-store | retained | 10,000 | get-batch | 32 / call | 1 | 1,625,950 | 1,541,235 | 50,810.94 | 48,163.59 |
| node-store | retained | 10,000 | get-missing | 1 / call | 1 | 339,518 | 254,803 | 339,518 | 254,803 |
| node-store | retained | 10,000 | get-single | 1 / call | 1 | 339,757 | 255,052 | 339,757 | 255,052 |
| node-store | retained | 10,000 | ids-full | 10,000 / entry | 1 | 15,196,792 | 15,112,087 | 1,519.68 | 1,511.21 |
| node-store | retained | 10,000 | ids-try-next | 10,000 / entry | 1 | 15,096,510 | 15,011,805 | 1,509.65 | 1,501.18 |
| node-store | retained | 10,000 | insert-batch | 32 / call | 1 | 1,590,700 | 1,504,631 | 49,709.38 | 47,019.72 |
| node-store | retained | 10,000 | insert-single | 1 / call | 1 | 864,871 | 778,430 | 864,871 | 778,430 |
| node-store | retained | 10,000 | is-empty | 1 / call | 1 | 93,387 | 9,035 | 93,387 | 9,035 |
| node-store | retained | 10,000 | iter-from-after-last | 1 / call | 1 | 357,444 | 272,739 | 357,444 | 272,739 |
| node-store | retained | 10,000 | iter-from-middle | 32 / entry | 1 | 379,173 | 294,468 | 11,849.16 | 9,202.12 |
| node-store | retained | 10,000 | iter-full | 10,000 / entry | 1 | 9,949,394 | 9,864,689 | 994.94 | 986.47 |
| node-store | retained | 10,000 | iter-ids-full | 10,000 / entry | 1 | 15,196,853 | 15,112,148 | 1,519.69 | 1,511.21 |
| node-store | retained | 10,000 | iter-try-next | 10,000 / entry | 1 | 9,849,150 | 9,764,445 | 984.91 | 976.44 |
| node-store | retained | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 15,096,484 | 15,011,779 | 1,509.65 | 1,501.18 |
| node-store | retained | 10,000 | len | 1 / call | 1 | 93,396 | 9,044 | 93,396 | 9,044 |
| node-store | retained | 10,000 | populate | 10,000 / entry | 20 | 269,884,748 | 268,167,123 | 26,988.47 | 26,816.71 |
| node-store | retained | 10,000 | remove-batch | 32 / call | 1 | 8,246,494 | 8,160,426 | 257,702.94 | 255,013.31 |
| node-store | retained | 10,000 | remove-missing | 1 / call | 1 | 367,653 | 281,585 | 367,653 | 281,585 |
| node-store | retained | 10,000 | remove-single | 1 / call | 1 | 1,090,428 | 1,004,360 | 1,090,428 | 1,004,360 |
| node-store | retained | 10,000 | scan-after-last | 1 / call | 1 | 356,481 | 271,776 | 356,481 | 271,776 |
| node-store | retained | 10,000 | scan-after-removed | 1 / call | 1 | 578,402 | 493,801 | 578,402 | 493,801 |
| node-store | retained | 10,000 | scan-middle | 1 / call | 1 | 490,799 | 406,313 | 490,799 | 406,313 |
| node-store | retained | 10,000 | scan-pages-256 | 10,000 / entry | 1 | 13,523,509 | 13,438,804 | 1,352.35 | 1,343.88 |
| node-store | retained | 10,000 | scan-pages-32 | 10,000 / entry | 1 | 17,712,066 | 17,627,361 | 1,771.21 | 1,762.74 |
| node-store | retained | 10,000 | scan-prefix | 1 / call | 1 | 307,064 | 222,578 | 307,064 | 222,578 |
| node-store | retained | 10,000 | scan-zero | 1 / call | 1 | 90,101 | 5,749 | 90,101 | 5,749 |
| node-store | retained | 100,000 | contains-batch | 32 / call | 1 | 4,416,936 | 4,332,221 | 138,029.25 | 135,381.91 |
| node-store | retained | 100,000 | contains-missing | 1 / call | 1 | 259,576 | 174,842 | 259,576 | 174,842 |
| node-store | retained | 100,000 | contains-single | 1 / call | 1 | 339,567 | 254,852 | 339,567 | 254,852 |
| node-store | retained | 100,000 | edit-batch | 32 / call | 1 | 11,583,977 | 11,497,905 | 361,999.28 | 359,309.53 |
| node-store | retained | 100,000 | edit-single | 1 / call | 1 | 675,296 | 589,238 | 675,296 | 589,238 |
| node-store | retained | 100,000 | get-batch | 32 / call | 1 | 6,432,253 | 6,347,538 | 201,007.91 | 198,360.56 |
| node-store | retained | 100,000 | get-missing | 1 / call | 1 | 259,681 | 174,947 | 259,681 | 174,947 |
| node-store | retained | 100,000 | get-single | 1 / call | 1 | 420,066 | 335,351 | 420,066 | 335,351 |
| node-store | retained | 100,000 | ids-full | 100,000 / entry | 1 | 149,771,368 | 149,686,653 | 1,497.71 | 1,496.87 |
| node-store | retained | 100,000 | ids-try-next | 100,000 / entry | 1 | 148,771,198 | 148,686,483 | 1,487.71 | 1,486.86 |
| node-store | retained | 100,000 | insert-batch | 32 / call | 1 | 1,591,684 | 1,505,615 | 49,740.12 | 47,050.47 |
| node-store | retained | 100,000 | insert-single | 1 / call | 1 | 855,309 | 768,888 | 855,309 | 768,888 |
| node-store | retained | 100,000 | is-empty | 1 / call | 1 | 93,407 | 9,045 | 93,407 | 9,045 |
| node-store | retained | 100,000 | iter-from-after-last | 1 / call | 1 | 277,508 | 192,793 | 277,508 | 192,793 |
| node-store | retained | 100,000 | iter-from-middle | 32 / entry | 1 | 459,163 | 374,448 | 14,348.84 | 11,701.50 |
| node-store | retained | 100,000 | iter-full | 100,000 / entry | 1 | 97,290,845 | 97,206,130 | 972.91 | 972.06 |
| node-store | retained | 100,000 | iter-ids-full | 100,000 / entry | 1 | 149,771,429 | 149,686,714 | 1,497.71 | 1,496.87 |
| node-store | retained | 100,000 | iter-try-next | 100,000 / entry | 1 | 96,291,153 | 96,206,438 | 962.91 | 962.06 |
| node-store | retained | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 148,771,172 | 148,686,457 | 1,487.71 | 1,486.86 |
| node-store | retained | 100,000 | len | 1 / call | 1 | 93,416 | 9,054 | 93,416 | 9,054 |
| node-store | retained | 100,000 | populate | 100,000 / entry | 196 | 2,810,028,512 | 2,793,206,292 | 28,100.29 | 27,932.06 |
| node-store | retained | 100,000 | remove-batch | 32 / call | 1 | 24,553,476 | 24,467,404 | 767,296.12 | 764,606.38 |
| node-store | retained | 100,000 | remove-missing | 1 / call | 1 | 287,822 | 201,735 | 287,822 | 201,735 |
| node-store | retained | 100,000 | remove-single | 1 / call | 1 | 1,738,231 | 1,652,173 | 1,738,231 | 1,652,173 |
| node-store | retained | 100,000 | scan-after-last | 1 / call | 1 | 276,708 | 191,993 | 276,708 | 191,993 |
| node-store | retained | 100,000 | scan-after-removed | 1 / call | 1 | 495,713 | 411,112 | 495,713 | 411,112 |
| node-store | retained | 100,000 | scan-middle | 1 / call | 1 | 571,573 | 486,858 | 571,573 | 486,858 |
| node-store | retained | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 134,712,890 | 134,628,175 | 1,347.13 | 1,346.28 |
| node-store | retained | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 175,330,733 | 175,246,018 | 1,753.31 | 1,752.46 |
| node-store | retained | 100,000 | scan-prefix | 1 / call | 1 | 322,135 | 237,420 | 322,135 | 237,420 |
| node-store | retained | 100,000 | scan-zero | 1 / call | 1 | 90,121 | 5,759 | 90,121 | 5,759 |
| node-store | stable | 100 | contains-batch | 32 / call | 1 | 434,200 | 349,379 | 13,568.75 | 10,918.09 |
| node-store | stable | 100 | contains-missing | 1 / call | 1 | 107,104 | 22,520 | 107,104 | 22,520 |
| node-store | stable | 100 | contains-single | 1 / call | 1 | 107,677 | 22,856 | 107,677 | 22,856 |
| node-store | stable | 100 | edit-batch | 32 / call | 1 | 1,100,628 | 1,014,454 | 34,394.62 | 31,701.69 |
| node-store | stable | 100 | edit-single | 1 / call | 1 | 365,207 | 279,033 | 365,207 | 279,033 |
| node-store | stable | 100 | get-batch | 32 / call | 1 | 452,813 | 367,992 | 14,150.41 | 11,499.75 |
| node-store | stable | 100 | get-missing | 1 / call | 1 | 107,207 | 22,634 | 107,207 | 22,634 |
| node-store | stable | 100 | get-single | 1 / call | 1 | 108,036 | 23,215 | 108,036 | 23,215 |
| node-store | stable | 100 | ids-full | 100 / entry | 1 | 331,798 | 246,977 | 3,317.98 | 2,469.77 |
| node-store | stable | 100 | ids-try-next | 100 / entry | 1 | 330,396 | 245,575 | 3,303.96 | 2,455.75 |
| node-store | stable | 100 | insert-batch | 32 / call | 1 | 1,213,301 | 1,126,871 | 37,915.66 | 35,214.72 |
| node-store | stable | 100 | insert-single | 1 / call | 1 | 366,885 | 280,592 | 366,885 | 280,592 |
| node-store | stable | 100 | is-empty | 1 / call | 1 | 93,829 | 9,490 | 93,829 | 9,490 |
| node-store | stable | 100 | iter-from-after-last | 1 / call | 1 | 119,981 | 35,160 | 119,981 | 35,160 |
| node-store | stable | 100 | iter-from-middle | 32 / entry | 1 | 232,396 | 147,575 | 7,262.38 | 4,611.72 |
| node-store | stable | 100 | iter-full | 100 / entry | 1 | 280,083 | 195,262 | 2,800.83 | 1,952.62 |
| node-store | stable | 100 | iter-ids-full | 100 / entry | 1 | 331,859 | 247,038 | 3,318.59 | 2,470.38 |
| node-store | stable | 100 | iter-try-next | 100 / entry | 1 | 278,719 | 193,898 | 2,787.19 | 1,938.98 |
| node-store | stable | 100 | iter-try-next-id | 100 / entry | 1 | 330,370 | 245,549 | 3,303.70 | 2,455.49 |
| node-store | stable | 100 | len | 1 / call | 1 | 93,838 | 9,499 | 93,838 | 9,499 |
| node-store | stable | 100 | populate | 100 / entry | 1 | 2,852,557 | 2,766,381 | 28,525.57 | 27,663.81 |
| node-store | stable | 100 | remove-batch | 32 / call | 1 | 2,854,295 | 2,768,121 | 89,196.72 | 86,503.78 |
| node-store | stable | 100 | remove-missing | 1 / call | 1 | 135,327 | 49,143 | 135,327 | 49,143 |
| node-store | stable | 100 | remove-single | 1 / call | 1 | 499,949 | 413,775 | 499,949 | 413,775 |
| node-store | stable | 100 | scan-after-last | 1 / call | 1 | 118,795 | 33,974 | 118,795 | 33,974 |
| node-store | stable | 100 | scan-after-removed | 1 / call | 1 | 349,751 | 264,908 | 349,751 | 264,908 |
| node-store | stable | 100 | scan-middle | 1 / call | 1 | 330,401 | 245,458 | 330,401 | 245,458 |
| node-store | stable | 100 | scan-pages-256 | 100 / entry | 1 | 319,583 | 234,762 | 3,195.83 | 2,347.62 |
| node-store | stable | 100 | scan-pages-32 | 100 / entry | 1 | 374,262 | 289,441 | 3,742.62 | 2,894.41 |
| node-store | stable | 100 | scan-prefix | 1 / call | 1 | 320,705 | 235,762 | 320,705 | 235,762 |
| node-store | stable | 100 | scan-zero | 1 / call | 1 | 90,423 | 6,084 | 90,423 | 6,084 |
| node-store | stable | 10,000 | contains-batch | 32 / call | 1 | 1,223,777 | 1,138,695 | 38,243.03 | 35,584.22 |
| node-store | stable | 10,000 | contains-missing | 1 / call | 1 | 113,053 | 27,976 | 113,053 | 27,976 |
| node-store | stable | 10,000 | contains-single | 1 / call | 1 | 112,636 | 27,679 | 112,636 | 27,679 |
| node-store | stable | 10,000 | edit-batch | 32 / call | 1 | 4,148,756 | 4,062,576 | 129,648.62 | 126,955.50 |
| node-store | stable | 10,000 | edit-single | 1 / call | 1 | 615,772 | 529,472 | 615,772 | 529,472 |
| node-store | stable | 10,000 | get-batch | 32 / call | 1 | 1,242,390 | 1,157,308 | 38,824.69 | 36,165.88 |
| node-store | stable | 10,000 | get-missing | 1 / call | 1 | 113,158 | 28,081 | 113,158 | 28,081 |
| node-store | stable | 10,000 | get-single | 1 / call | 1 | 113,238 | 28,281 | 113,238 | 28,281 |
| node-store | stable | 10,000 | ids-full | 10,000 / entry | 1 | 15,777,759 | 15,692,802 | 1,577.78 | 1,569.28 |
| node-store | stable | 10,000 | ids-try-next | 10,000 / entry | 1 | 15,677,366 | 15,592,409 | 1,567.74 | 1,559.24 |
| node-store | stable | 10,000 | insert-batch | 32 / call | 1 | 1,990,783 | 1,904,354 | 62,211.97 | 59,511.06 |
| node-store | stable | 10,000 | insert-single | 1 / call | 1 | 950,911 | 864,264 | 950,911 | 864,264 |
| node-store | stable | 10,000 | is-empty | 1 / call | 1 | 94,430 | 9,723 | 94,430 | 9,723 |
| node-store | stable | 10,000 | iter-from-after-last | 1 / call | 1 | 130,827 | 45,870 | 130,827 | 45,870 |
| node-store | stable | 10,000 | iter-from-middle | 32 / entry | 1 | 314,303 | 229,346 | 9,821.97 | 7,167.06 |
| node-store | stable | 10,000 | iter-full | 10,000 / entry | 1 | 10,475,896 | 10,390,939 | 1,047.59 | 1,039.09 |
| node-store | stable | 10,000 | iter-ids-full | 10,000 / entry | 1 | 15,777,820 | 15,692,863 | 1,577.78 | 1,569.29 |
| node-store | stable | 10,000 | iter-try-next | 10,000 / entry | 1 | 10,375,541 | 10,290,584 | 1,037.55 | 1,029.06 |
| node-store | stable | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 15,677,340 | 15,592,383 | 1,567.73 | 1,559.24 |
| node-store | stable | 10,000 | len | 1 / call | 1 | 94,439 | 9,732 | 94,439 | 9,732 |
| node-store | stable | 10,000 | populate | 10,000 / entry | 20 | 340,208,491 | 338,486,717 | 34,020.85 | 33,848.67 |
| node-store | stable | 10,000 | remove-batch | 32 / call | 1 | 9,093,997 | 9,007,806 | 284,187.41 | 281,493.94 |
| node-store | stable | 10,000 | remove-missing | 1 / call | 1 | 141,896 | 55,494 | 141,896 | 55,494 |
| node-store | stable | 10,000 | remove-single | 1 / call | 1 | 1,198,673 | 1,112,373 | 1,198,673 | 1,112,373 |
| node-store | stable | 10,000 | scan-after-last | 1 / call | 1 | 129,883 | 44,926 | 129,883 | 44,926 |
| node-store | stable | 10,000 | scan-after-removed | 1 / call | 1 | 423,053 | 338,210 | 423,053 | 338,210 |
| node-store | stable | 10,000 | scan-middle | 1 / call | 1 | 428,871 | 343,914 | 428,871 | 343,914 |
| node-store | stable | 10,000 | scan-pages-256 | 10,000 / entry | 1 | 15,527,827 | 15,442,870 | 1,552.78 | 1,544.29 |
| node-store | stable | 10,000 | scan-pages-32 | 10,000 / entry | 1 | 21,715,875 | 21,630,918 | 2,171.59 | 2,163.09 |
| node-store | stable | 10,000 | scan-prefix | 1 / call | 1 | 339,564 | 254,607 | 339,564 | 254,607 |
| node-store | stable | 10,000 | scan-zero | 1 / call | 1 | 91,144 | 6,437 | 91,144 | 6,437 |
| node-store | stable | 100,000 | contains-batch | 32 / call | 1 | 669,540 | 584,625 | 20,923.12 | 18,269.53 |
| node-store | stable | 100,000 | contains-missing | 1 / call | 1 | 112,696 | 27,749 | 112,696 | 27,749 |
| node-store | stable | 100,000 | contains-single | 1 / call | 1 | 112,997 | 27,906 | 112,997 | 27,906 |
| node-store | stable | 100,000 | edit-batch | 32 / call | 1 | 12,159,710 | 12,073,400 | 379,990.94 | 377,293.75 |
| node-store | stable | 100,000 | edit-single | 1 / call | 1 | 696,490 | 610,062 | 696,490 | 610,062 |
| node-store | stable | 100,000 | get-batch | 32 / call | 1 | 688,153 | 603,238 | 21,504.78 | 18,851.19 |
| node-store | stable | 100,000 | get-missing | 1 / call | 1 | 113,046 | 27,975 | 113,046 | 27,975 |
| node-store | stable | 100,000 | get-single | 1 / call | 1 | 113,710 | 28,619 | 113,710 | 28,619 |
| node-store | stable | 100,000 | ids-full | 100,000 / entry | 1 | 154,757,304 | 154,672,213 | 1,547.57 | 1,546.72 |
| node-store | stable | 100,000 | ids-try-next | 100,000 / entry | 1 | 153,756,924 | 153,671,833 | 1,537.57 | 1,536.72 |
| node-store | stable | 100,000 | insert-batch | 32 / call | 1 | 1,982,982 | 1,896,681 | 61,968.19 | 59,271.28 |
| node-store | stable | 100,000 | insert-single | 1 / call | 1 | 946,033 | 859,252 | 946,033 | 859,252 |
| node-store | stable | 100,000 | is-empty | 1 / call | 1 | 94,528 | 9,843 | 94,528 | 9,843 |
| node-store | stable | 100,000 | iter-from-after-last | 1 / call | 1 | 130,914 | 45,823 | 130,914 | 45,823 |
| node-store | stable | 100,000 | iter-from-middle | 32 / entry | 1 | 314,129 | 229,038 | 9,816.53 | 7,157.44 |
| node-store | stable | 100,000 | iter-full | 100,000 / entry | 1 | 101,727,316 | 101,642,225 | 1,017.27 | 1,016.42 |
| node-store | stable | 100,000 | iter-ids-full | 100,000 / entry | 1 | 154,757,365 | 154,672,274 | 1,547.57 | 1,546.72 |
| node-store | stable | 100,000 | iter-try-next | 100,000 / entry | 1 | 100,726,978 | 100,641,887 | 1,007.27 | 1,006.42 |
| node-store | stable | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 153,756,898 | 153,671,807 | 1,537.57 | 1,536.72 |
| node-store | stable | 100,000 | len | 1 / call | 1 | 94,537 | 9,852 | 94,537 | 9,852 |
| node-store | stable | 100,000 | populate | 100,000 / entry | 196 | 3,568,430,568 | 3,551,553,106 | 35,684.31 | 35,515.53 |
| node-store | stable | 100,000 | remove-batch | 32 / call | 1 | 23,332,805 | 23,246,495 | 729,150.16 | 726,452.97 |
| node-store | stable | 100,000 | remove-missing | 1 / call | 1 | 141,792 | 55,391 | 141,792 | 55,391 |
| node-store | stable | 100,000 | remove-single | 1 / call | 1 | 1,851,277 | 1,764,849 | 1,851,277 | 1,764,849 |
| node-store | stable | 100,000 | scan-after-last | 1 / call | 1 | 130,083 | 44,992 | 130,083 | 44,992 |
| node-store | stable | 100,000 | scan-after-removed | 1 / call | 1 | 436,935 | 352,102 | 436,935 | 352,102 |
| node-store | stable | 100,000 | scan-middle | 1 / call | 1 | 414,240 | 329,293 | 414,240 | 329,293 |
| node-store | stable | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 152,280,597 | 152,195,506 | 1,522.81 | 1,521.96 |
| node-store | stable | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 214,077,704 | 213,992,613 | 2,140.78 | 2,139.93 |
| node-store | stable | 100,000 | scan-prefix | 1 / call | 1 | 339,249 | 254,302 | 339,249 | 254,302 |
| node-store | stable | 100,000 | scan-zero | 1 / call | 1 | 91,144 | 6,459 | 91,144 | 6,459 |
| radix-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 7,177,768 | 7,092,006 | 71,777.68 | 70,920.06 |
| radix-map | retained | 100 | clear_step32 | 32 / entries | 1 | 2,682,084 | 2,596,706 | 83,815.12 | 81,147.06 |
| radix-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 175,250 | 90,898 | 175,250 | 90,898 |
| radix-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 174,522 | 90,170 | 174,522 | 90,170 |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 179,371 | 95,008 | 59,790.33 | 31,669.33 |
| radix-map | retained | 100 | corpus32_longest_prefix | 1 / calls | 1 | 184,937 | 100,466 | 184,937 | 100,466 |
| radix-map | retained | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 409,868 | 325,296 | 15,764.15 | 12,511.38 |
| radix-map | retained | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 386,783 | 302,084 | 19,339.15 | 15,104.20 |
| radix-map | retained | 100 | corpus32_range | 15 / auxiliary entries | 1 | 333,984 | 249,412 | 22,265.60 | 16,627.47 |
| radix-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 431,176 | 346,824 | 4,311.76 | 3,468.24 |
| radix-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 356,795 | 272,443 | 3,567.95 | 2,724.43 |
| radix-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 359,068 | 273,690 | 359,068 | 273,690 |
| radix-map | retained | 100 | first | 1 / calls | 1 | 196,275 | 111,923 | 196,275 | 111,923 |
| radix-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 252,867 | 168,515 | 7,902.09 | 5,266.09 |
| radix-map | retained | 100 | get_hit_single | 1 / calls | 1 | 175,276 | 90,924 | 175,276 | 90,924 |
| radix-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 228,707 | 144,355 | 7,147.09 | 4,511.09 |
| radix-map | retained | 100 | get_miss_single | 1 / calls | 1 | 174,521 | 90,169 | 174,521 | 90,169 |
| radix-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 356,962 | 271,584 | 356,962 | 271,584 |
| radix-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,510,245 | 1,424,867 | 47,195.16 | 44,527.09 |
| radix-map | retained | 100 | insert_new_single | 1 / calls | 1 | 383,874 | 298,496 | 383,874 | 298,496 |
| radix-map | retained | 100 | is_empty | 1 / calls | 1 | 93,375 | 9,023 | 93,375 | 9,023 |
| radix-map | retained | 100 | iter_full | 100 / entries | 1 | 435,823 | 351,471 | 4,358.23 | 3,514.71 |
| radix-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 270,583 | 186,231 | 8,455.72 | 5,819.72 |
| radix-map | retained | 100 | keys_full | 100 / entries | 1 | 431,460 | 347,108 | 4,314.60 | 3,471.08 |
| radix-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 428,935 | 344,583 | 4,289.35 | 3,445.83 |
| radix-map | retained | 100 | last | 1 / calls | 1 | 192,573 | 108,221 | 192,573 | 108,221 |
| radix-map | retained | 100 | len | 1 / calls | 1 | 93,362 | 9,010 | 93,362 | 9,010 |
| radix-map | retained | 100 | longest_prefix_hit | 1 / calls | 1 | 176,783 | 92,431 | 176,783 | 92,431 |
| radix-map | retained | 100 | longest_prefix_miss | 1 / calls | 1 | 174,099 | 89,747 | 174,099 | 89,747 |
| radix-map | retained | 100 | new_empty | 1 / calls | 1 | 244,173 | 156,910 | 244,173 | 156,910 |
| radix-map | retained | 100 | page_first32 | 32 / entries | 1 | 278,539 | 194,301 | 8,704.34 | 6,071.91 |
| radix-map | retained | 100 | page_seek75_next32 | 24 / entries | 1 | 319,303 | 234,951 | 13,304.29 | 9,789.62 |
| radix-map | retained | 100 | populate | 100 / entry | 1 | 2,919,916 | 2,834,315 | 29,199.16 | 28,343.15 |
| radix-map | retained | 100 | prefix_iter_group | 100 / entries | 1 | 552,443 | 468,091 | 5,524.43 | 4,680.91 |
| radix-map | retained | 100 | prefix_miss | 1 / calls | 1 | 212,177 | 127,825 | 212,177 | 127,825 |
| radix-map | retained | 100 | prefix_page32 | 32 / entries | 1 | 318,208 | 233,970 | 9,944 | 7,311.56 |
| radix-map | retained | 100 | put_existing_single | 1 / calls | 1 | 356,249 | 270,871 | 356,249 | 270,871 |
| radix-map | retained | 100 | put_new_single | 1 / calls | 1 | 383,161 | 297,783 | 383,161 | 297,783 |
| radix-map | retained | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 354,916 | 270,564 | 14,196.64 | 10,822.56 |
| radix-map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 358,312 | 274,074 | 14,332.48 | 10,962.96 |
| radix-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 387,755 | 302,377 | 387,755 | 302,377 |
| radix-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 192,386 | 107,008 | 192,386 | 107,008 |
| radix-map | retained | 100 | storage | 1 / calls | 1 | 92,721 | 8,369 | 92,721 | 8,369 |
| radix-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 359,055 | 273,677 | 359,055 | 273,677 |
| radix-map | retained | 100 | swap_new_single | 1 / calls | 1 | 385,222 | 299,844 | 385,222 | 299,844 |
| radix-map | retained | 100 | take_hit_single | 1 / calls | 1 | 389,851 | 304,473 | 389,851 | 304,473 |
| radix-map | retained | 100 | take_miss_single | 1 / calls | 1 | 175,794 | 90,416 | 175,794 | 90,416 |
| radix-map | retained | 100 | try_next_full | 100 / entries | 1 | 432,306 | 347,954 | 4,323.06 | 3,479.54 |
| radix-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 428,619 | 344,267 | 4,286.19 | 3,442.67 |
| radix-map | retained | 100 | values_full | 100 / entries | 1 | 357,161 | 272,809 | 3,571.61 | 2,728.09 |
| radix-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 355,719 | 271,367 | 3,557.19 | 2,713.67 |
| radix-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 875,208,148 | 874,350,528 | 87,520.81 | 87,435.05 |
| radix-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 5,410,134 | 5,324,756 | 169,066.69 | 166,398.62 |
| radix-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 256,210 | 171,847 | 256,210 | 171,847 |
| radix-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 95,614 | 11,251 | 95,614 | 11,251 |
| radix-map | retained | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 178,873 | 94,765 | 59,624.33 | 31,588.33 |
| radix-map | retained | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 184,813 | 100,342 | 184,813 | 100,342 |
| radix-map | retained | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 410,869 | 326,143 | 15,802.65 | 12,543.96 |
| radix-map | retained | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 386,351 | 301,625 | 19,317.55 | 15,081.25 |
| radix-map | retained | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 333,834 | 249,487 | 22,255.60 | 16,632.47 |
| radix-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 28,011,041 | 27,926,702 | 2,801.10 | 2,792.67 |
| radix-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 18,334,600 | 18,250,261 | 1,833.46 | 1,825.03 |
| radix-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 449,431 | 364,053 | 449,431 | 364,053 |
| radix-map | retained | 10,000 | first | 1 / calls | 1 | 285,956 | 201,617 | 285,956 | 201,617 |
| radix-map | retained | 10,000 | get_hit_batch32 | 32 / keys | 1 | 1,163,345 | 1,079,107 | 36,354.53 | 33,722.09 |
| radix-map | retained | 10,000 | get_hit_single | 1 / calls | 1 | 256,221 | 171,882 | 256,221 | 171,882 |
| radix-map | retained | 10,000 | get_miss_batch32 | 32 / keys | 1 | 183,244 | 99,006 | 5,726.38 | 3,093.94 |
| radix-map | retained | 10,000 | get_miss_single | 1 / calls | 1 | 95,598 | 11,259 | 95,598 | 11,259 |
| radix-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 446,376 | 360,998 | 446,376 | 360,998 |
| radix-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 1,275,058 | 1,189,302 | 39,845.56 | 37,165.69 |
| radix-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 547,408 | 461,559 | 547,408 | 461,559 |
| radix-map | retained | 10,000 | is_empty | 1 / calls | 1 | 93,491 | 9,152 | 93,491 | 9,152 |
| radix-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 26,234,588 | 26,150,249 | 2,623.46 | 2,615.02 |
| radix-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,160,144 | 1,075,805 | 36,254.50 | 33,618.91 |
| radix-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 25,764,925 | 25,680,586 | 2,576.49 | 2,568.06 |
| radix-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 27,800,900 | 27,716,561 | 2,780.09 | 2,771.66 |
| radix-map | retained | 10,000 | last | 1 / calls | 1 | 185,109 | 100,770 | 185,109 | 100,770 |
| radix-map | retained | 10,000 | len | 1 / calls | 1 | 93,478 | 9,139 | 93,478 | 9,139 |
| radix-map | retained | 10,000 | longest_prefix_hit | 1 / calls | 1 | 257,634 | 173,271 | 257,634 | 173,271 |
| radix-map | retained | 10,000 | longest_prefix_miss | 1 / calls | 1 | 95,193 | 10,830 | 95,193 | 10,830 |
| radix-map | retained | 10,000 | new_empty | 1 / calls | 1 | 244,173 | 156,910 | 244,173 | 156,910 |
| radix-map | retained | 10,000 | page_first32 | 32 / entries | 1 | 1,168,089 | 1,083,737 | 36,502.78 | 33,866.78 |
| radix-map | retained | 10,000 | page_seek75_next32 | 32 / entries | 1 | 1,169,051 | 1,084,813 | 36,532.84 | 33,900.41 |
| radix-map | retained | 10,000 | populate | 10,000 / entry | 20 | 416,328,828 | 414,619,135 | 41,632.88 | 41,461.91 |
| radix-map | retained | 10,000 | prefix_iter_group | 256 / entries | 1 | 2,091,170 | 2,006,807 | 8,168.63 | 7,839.09 |
| radix-map | retained | 10,000 | prefix_miss | 1 / calls | 1 | 110,861 | 26,522 | 110,861 | 26,522 |
| radix-map | retained | 10,000 | prefix_page32 | 32 / entries | 1 | 1,223,193 | 1,138,841 | 38,224.78 | 35,588.78 |
| radix-map | retained | 10,000 | put_existing_single | 1 / calls | 1 | 445,663 | 360,285 | 445,663 | 360,285 |
| radix-map | retained | 10,000 | put_new_single | 1 / calls | 1 | 546,695 | 460,846 | 546,695 | 460,846 |
| radix-map | retained | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 1,213,800 | 1,129,437 | 37,931.25 | 35,294.91 |
| radix-map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 1,216,469 | 1,132,117 | 38,014.66 | 35,378.66 |
| radix-map | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 566,944 | 481,566 | 566,944 | 481,566 |
| radix-map | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 106,031 | 20,653 | 106,031 | 20,653 |
| radix-map | retained | 10,000 | storage | 1 / calls | 1 | 92,717 | 8,378 | 92,717 | 8,378 |
| radix-map | retained | 10,000 | swap_existing_single | 1 / calls | 1 | 449,418 | 364,040 | 449,418 | 364,040 |
| radix-map | retained | 10,000 | swap_new_single | 1 / calls | 1 | 549,837 | 463,988 | 549,837 | 463,988 |
| radix-map | retained | 10,000 | take_hit_single | 1 / calls | 1 | 569,989 | 484,611 | 569,989 | 484,611 |
| radix-map | retained | 10,000 | take_miss_single | 1 / calls | 1 | 96,875 | 11,497 | 96,875 | 11,497 |
| radix-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 25,924,171 | 25,839,832 | 2,592.42 | 2,583.98 |
| radix-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 27,800,584 | 27,716,245 | 2,780.06 | 2,771.62 |
| radix-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 18,334,966 | 18,250,627 | 1,833.50 | 1,825.06 |
| radix-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 18,274,124 | 18,189,785 | 1,827.41 | 1,818.98 |
| radix-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 13,283,412,819 | 13,275,008,143 | 132,834.13 | 132,750.08 |
| radix-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 8,974,558 | 8,889,180 | 280,454.94 | 277,786.88 |
| radix-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 336,819 | 252,456 | 336,819 | 252,456 |
| radix-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 256,091 | 171,728 | 256,091 | 171,728 |
| radix-map | retained | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 178,873 | 94,765 | 59,624.33 | 31,588.33 |
| radix-map | retained | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 184,813 | 100,342 | 184,813 | 100,342 |
| radix-map | retained | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 410,869 | 326,143 | 15,802.65 | 12,543.96 |
| radix-map | retained | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 386,351 | 301,625 | 19,317.55 | 15,081.25 |
| radix-map | retained | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 333,834 | 249,487 | 22,255.60 | 16,632.47 |
| radix-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 279,005,354 | 278,921,015 | 2,790.05 | 2,789.21 |
| radix-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 182,205,666 | 182,121,327 | 1,822.06 | 1,821.21 |
| radix-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 546,644 | 461,266 | 546,644 | 461,266 |
| radix-map | retained | 100,000 | first | 1 / calls | 1 | 383,355 | 299,003 | 383,355 | 299,003 |
| radix-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 4,062,668 | 3,978,430 | 126,958.38 | 124,325.94 |
| radix-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 336,830 | 252,491 | 336,830 | 252,491 |
| radix-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 358,508 | 274,270 | 11,203.38 | 8,570.94 |
| radix-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 256,075 | 171,736 | 256,075 | 171,736 |
| radix-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 542,980 | 457,602 | 542,980 | 457,602 |
| radix-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 2,818,088 | 2,732,710 | 88,065.25 | 85,397.19 |
| radix-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 643,651 | 558,273 | 643,651 | 558,273 |
| radix-map | retained | 100,000 | is_empty | 1 / calls | 1 | 93,491 | 9,152 | 93,491 | 9,152 |
| radix-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 283,705,095 | 283,620,756 | 2,837.05 | 2,836.21 |
| radix-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,464,637 | 2,380,298 | 77,019.91 | 74,384.31 |
| radix-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 279,005,432 | 278,921,093 | 2,790.05 | 2,789.21 |
| radix-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 276,905,213 | 276,820,874 | 2,769.05 | 2,768.21 |
| radix-map | retained | 100,000 | last | 1 / calls | 1 | 372,601 | 288,262 | 372,601 | 288,262 |
| radix-map | retained | 100,000 | len | 1 / calls | 1 | 93,478 | 9,139 | 93,478 | 9,139 |
| radix-map | retained | 100,000 | longest_prefix_hit | 1 / calls | 1 | 338,245 | 253,882 | 338,245 | 253,882 |
| radix-map | retained | 100,000 | longest_prefix_miss | 1 / calls | 1 | 255,672 | 171,309 | 255,672 | 171,309 |
| radix-map | retained | 100,000 | new_empty | 1 / calls | 1 | 244,173 | 156,910 | 244,173 | 156,910 |
| radix-map | retained | 100,000 | page_first32 | 32 / entries | 1 | 2,465,404 | 2,381,052 | 77,043.88 | 74,407.88 |
| radix-map | retained | 100,000 | page_seek75_next32 | 32 / entries | 1 | 2,910,135 | 2,825,783 | 90,941.72 | 88,305.72 |
| radix-map | retained | 100,000 | populate | 100,000 / entry | 196 | 7,096,648,307 | 7,079,887,149 | 70,966.48 | 70,798.87 |
| radix-map | retained | 100,000 | prefix_iter_group | 256 / entries | 1 | 10,001,141 | 9,916,778 | 39,066.96 | 38,737.41 |
| radix-map | retained | 100,000 | prefix_miss | 1 / calls | 1 | 101,524 | 17,185 | 101,524 | 17,185 |
| radix-map | retained | 100,000 | prefix_page32 | 32 / entries | 1 | 2,653,933 | 2,569,581 | 82,935.41 | 80,299.41 |
| radix-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 542,267 | 456,889 | 542,267 | 456,889 |
| radix-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 642,938 | 557,560 | 642,938 | 557,560 |
| radix-map | retained | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 2,913,995 | 2,829,632 | 91,062.34 | 88,426 |
| radix-map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 2,917,551 | 2,833,199 | 91,173.47 | 88,537.47 |
| radix-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 664,457 | 579,079 | 664,457 | 579,079 |
| radix-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 293,355 | 207,977 | 293,355 | 207,977 |
| radix-map | retained | 100,000 | storage | 1 / calls | 1 | 92,717 | 8,378 | 92,717 | 8,378 |
| radix-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 546,631 | 461,253 | 546,631 | 461,253 |
| radix-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 646,557 | 561,179 | 646,557 | 561,179 |
| radix-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 668,111 | 582,733 | 668,111 | 582,733 |
| radix-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 257,352 | 171,974 | 257,352 | 171,974 |
| radix-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 280,604,678 | 280,520,339 | 2,806.05 | 2,805.20 |
| radix-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 276,904,897 | 276,820,558 | 2,769.05 | 2,768.21 |
| radix-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 182,205,826 | 182,121,487 | 1,822.06 | 1,821.21 |
| radix-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 181,605,190 | 181,520,851 | 1,816.05 | 1,815.21 |
| radix-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 7,825,027 | 7,738,915 | 78,250.27 | 77,389.15 |
| radix-map | stable | 100 | clear_step32 | 32 / entries | 1 | 2,894,759 | 2,809,031 | 90,461.22 | 87,782.22 |
| radix-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 101,722 | 17,268 | 101,722 | 17,268 |
| radix-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 100,835 | 16,381 | 100,835 | 16,381 |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 181,144 | 96,559 | 60,381.33 | 32,186.33 |
| radix-map | stable | 100 | corpus32_longest_prefix | 1 / calls | 1 | 189,723 | 105,030 | 189,723 | 105,030 |
| radix-map | stable | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 507,393 | 422,519 | 19,515.12 | 16,250.73 |
| radix-map | stable | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 479,910 | 394,912 | 23,995.50 | 19,745.60 |
| radix-map | stable | 100 | corpus32_range | 15 / auxiliary entries | 1 | 425,954 | 340,865 | 28,396.93 | 22,724.33 |
| radix-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 453,393 | 368,939 | 4,533.93 | 3,689.39 |
| radix-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 379,012 | 294,558 | 3,790.12 | 2,945.58 |
| radix-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 368,232 | 282,504 | 368,232 | 282,504 |
| radix-map | stable | 100 | first | 1 / calls | 1 | 122,751 | 38,297 | 122,751 | 38,297 |
| radix-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 332,689 | 248,235 | 10,396.53 | 7,757.34 |
| radix-map | stable | 100 | get_hit_single | 1 / calls | 1 | 101,752 | 17,298 | 101,752 | 17,298 |
| radix-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 303,441 | 218,987 | 9,482.53 | 6,843.34 |
| radix-map | stable | 100 | get_miss_single | 1 / calls | 1 | 100,838 | 16,384 | 100,838 | 16,384 |
| radix-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 363,760 | 278,032 | 363,760 | 278,032 |
| radix-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 1,562,903 | 1,477,175 | 48,840.72 | 46,161.72 |
| radix-map | stable | 100 | insert_new_single | 1 / calls | 1 | 388,873 | 303,145 | 388,873 | 303,145 |
| radix-map | stable | 100 | is_empty | 1 / calls | 1 | 94,418 | 9,730 | 94,418 | 9,730 |
| radix-map | stable | 100 | iter_full | 100 / entries | 1 | 458,040 | 373,586 | 4,580.40 | 3,735.86 |
| radix-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 281,988 | 197,534 | 8,812.12 | 6,172.94 |
| radix-map | stable | 100 | keys_full | 100 / entries | 1 | 453,677 | 369,223 | 4,536.77 | 3,692.23 |
| radix-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 451,152 | 366,698 | 4,511.52 | 3,666.98 |
| radix-map | stable | 100 | last | 1 / calls | 1 | 119,049 | 34,595 | 119,049 | 34,595 |
| radix-map | stable | 100 | len | 1 / calls | 1 | 94,405 | 9,717 | 94,405 | 9,717 |
| radix-map | stable | 100 | longest_prefix_hit | 1 / calls | 1 | 103,259 | 18,805 | 103,259 | 18,805 |
| radix-map | stable | 100 | longest_prefix_miss | 1 / calls | 1 | 100,416 | 15,962 | 100,416 | 15,962 |
| radix-map | stable | 100 | new_empty | 1 / calls | 1 | 405,486 | 317,887 | 405,486 | 317,887 |
| radix-map | stable | 100 | page_first32 | 32 / entries | 1 | 290,074 | 205,604 | 9,064.81 | 6,425.12 |
| radix-map | stable | 100 | page_seek75_next32 | 24 / entries | 1 | 329,259 | 244,675 | 13,719.12 | 10,194.79 |
| radix-map | stable | 100 | populate | 100 / entry | 1 | 2,969,347 | 2,883,288 | 29,693.47 | 28,832.88 |
| radix-map | stable | 100 | prefix_iter_group | 100 / entries | 1 | 596,516 | 512,062 | 5,965.16 | 5,120.62 |
| radix-map | stable | 100 | prefix_miss | 1 / calls | 1 | 138,023 | 53,569 | 138,023 | 53,569 |
| radix-map | stable | 100 | prefix_page32 | 32 / entries | 1 | 329,303 | 244,833 | 10,290.72 | 7,651.03 |
| radix-map | stable | 100 | put_existing_single | 1 / calls | 1 | 363,047 | 277,319 | 363,047 | 277,319 |
| radix-map | stable | 100 | put_new_single | 1 / calls | 1 | 388,160 | 302,432 | 388,160 | 302,432 |
| radix-map | stable | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 365,080 | 280,626 | 14,603.20 | 11,225.04 |
| radix-map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 368,523 | 283,939 | 14,740.92 | 11,357.56 |
| radix-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 396,268 | 310,540 | 396,268 | 310,540 |
| radix-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 119,118 | 33,390 | 119,118 | 33,390 |
| radix-map | stable | 100 | storage | 1 / calls | 1 | 93,764 | 9,076 | 93,764 | 9,076 |
| radix-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 368,219 | 282,491 | 368,219 | 282,491 |
| radix-map | stable | 100 | swap_new_single | 1 / calls | 1 | 392,428 | 306,700 | 392,428 | 306,700 |
| radix-map | stable | 100 | take_hit_single | 1 / calls | 1 | 400,730 | 315,002 | 400,730 | 315,002 |
| radix-map | stable | 100 | take_miss_single | 1 / calls | 1 | 102,526 | 16,798 | 102,526 | 16,798 |
| radix-map | stable | 100 | try_next_full | 100 / entries | 1 | 454,523 | 370,069 | 4,545.23 | 3,700.69 |
| radix-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 450,836 | 366,382 | 4,508.36 | 3,663.82 |
| radix-map | stable | 100 | values_full | 100 / entries | 1 | 379,378 | 294,924 | 3,793.78 | 2,949.24 |
| radix-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 377,936 | 293,482 | 3,779.36 | 2,934.82 |
| radix-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 955,870,244 | 955,009,124 | 95,587.02 | 95,500.91 |
| radix-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 5,980,945 | 5,895,217 | 186,904.53 | 184,225.53 |
| radix-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 105,450 | 20,985 | 105,450 | 20,985 |
| radix-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 99,738 | 15,025 | 99,738 | 15,025 |
| radix-map | stable | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 180,852 | 96,436 | 60,284 | 32,145.33 |
| radix-map | stable | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 269,595 | 184,902 | 269,595 | 184,902 |
| radix-map | stable | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 510,866 | 425,946 | 19,648.69 | 16,382.54 |
| radix-map | stable | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 481,633 | 396,934 | 24,081.65 | 19,846.70 |
| radix-map | stable | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 427,241 | 342,423 | 28,482.73 | 22,828.20 |
| radix-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 29,774,291 | 29,689,732 | 2,977.43 | 2,968.97 |
| radix-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 20,097,850 | 20,013,291 | 2,009.79 | 2,001.33 |
| radix-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 542,173 | 456,445 | 542,173 | 456,445 |
| radix-map | stable | 10,000 | first | 1 / calls | 1 | 134,968 | 50,409 | 134,968 | 50,409 |
| radix-map | stable | 10,000 | get_hit_batch32 | 32 / keys | 1 | 626,871 | 542,531 | 19,589.72 | 16,954.09 |
| radix-map | stable | 10,000 | get_hit_single | 1 / calls | 1 | 103,982 | 19,541 | 103,982 | 19,541 |
| radix-map | stable | 10,000 | get_miss_batch32 | 32 / keys | 1 | 299,446 | 214,847 | 9,357.69 | 6,713.97 |
| radix-map | stable | 10,000 | get_miss_single | 1 / calls | 1 | 99,241 | 14,800 | 99,241 | 14,800 |
| radix-map | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 375,986 | 290,258 | 375,986 | 290,258 |
| radix-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 1,440,010 | 1,353,958 | 45,000.31 | 42,311.19 |
| radix-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 707,654 | 621,438 | 707,654 | 621,438 |
| radix-map | stable | 10,000 | is_empty | 1 / calls | 1 | 94,534 | 9,859 | 94,534 | 9,859 |
| radix-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 27,997,838 | 27,913,279 | 2,799.78 | 2,791.33 |
| radix-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 534,085 | 449,526 | 16,690.16 | 14,047.69 |
| radix-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 27,528,175 | 27,443,616 | 2,752.82 | 2,744.36 |
| radix-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 29,564,150 | 29,479,591 | 2,956.41 | 2,947.96 |
| radix-map | stable | 10,000 | last | 1 / calls | 1 | 108,911 | 24,470 | 108,911 | 24,470 |
| radix-map | stable | 10,000 | len | 1 / calls | 1 | 94,521 | 9,846 | 94,521 | 9,846 |
| radix-map | stable | 10,000 | longest_prefix_hit | 1 / calls | 1 | 106,870 | 22,405 | 106,870 | 22,405 |
| radix-map | stable | 10,000 | longest_prefix_miss | 1 / calls | 1 | 99,313 | 14,600 | 99,313 | 14,600 |
| radix-map | stable | 10,000 | new_empty | 1 / calls | 1 | 405,490 | 317,891 | 405,490 | 317,891 |
| radix-map | stable | 10,000 | page_first32 | 32 / entries | 1 | 541,979 | 457,406 | 16,936.84 | 14,293.94 |
| radix-map | stable | 10,000 | page_seek75_next32 | 32 / entries | 1 | 625,246 | 540,798 | 19,538.94 | 16,899.94 |
| radix-map | stable | 10,000 | populate | 10,000 / entry | 20 | 439,216,440 | 437,501,884 | 43,921.64 | 43,750.19 |
| radix-map | stable | 10,000 | prefix_iter_group | 256 / entries | 1 | 2,140,751 | 2,056,168 | 8,362.31 | 8,031.91 |
| radix-map | stable | 10,000 | prefix_miss | 1 / calls | 1 | 114,201 | 29,760 | 114,201 | 29,760 |
| radix-map | stable | 10,000 | prefix_page32 | 32 / entries | 1 | 516,794 | 432,340 | 16,149.81 | 13,510.62 |
| radix-map | stable | 10,000 | put_existing_single | 1 / calls | 1 | 375,273 | 289,545 | 375,273 | 289,545 |
| radix-map | stable | 10,000 | put_new_single | 1 / calls | 1 | 706,941 | 620,725 | 706,941 | 620,725 |
| radix-map | stable | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 667,751 | 583,168 | 20,867.22 | 18,224 |
| radix-map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 670,070 | 585,616 | 20,939.69 | 18,300.50 |
| radix-map | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 737,945 | 652,217 | 737,945 | 652,217 |
| radix-map | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 110,356 | 24,611 | 110,356 | 24,611 |
| radix-map | stable | 10,000 | storage | 1 / calls | 1 | 93,760 | 9,085 | 93,760 | 9,085 |
| radix-map | stable | 10,000 | swap_existing_single | 1 / calls | 1 | 542,160 | 456,432 | 542,160 | 456,432 |
| radix-map | stable | 10,000 | swap_new_single | 1 / calls | 1 | 711,121 | 624,905 | 711,121 | 624,905 |
| radix-map | stable | 10,000 | take_hit_single | 1 / calls | 1 | 744,122 | 658,394 | 744,122 | 658,394 |
| radix-map | stable | 10,000 | take_miss_single | 1 / calls | 1 | 101,231 | 15,486 | 101,231 | 15,486 |
| radix-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 27,687,421 | 27,602,862 | 2,768.74 | 2,760.29 |
| radix-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 29,563,834 | 29,479,275 | 2,956.38 | 2,947.93 |
| radix-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 20,098,216 | 20,013,657 | 2,009.82 | 2,001.37 |
| radix-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 20,037,374 | 19,952,815 | 2,003.74 | 1,995.28 |
| radix-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 14,397,521,641 | 14,389,082,665 | 143,975.22 | 143,890.83 |
| radix-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 9,569,085 | 9,483,357 | 299,033.91 | 296,354.91 |
| radix-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 105,701 | 21,236 | 105,701 | 21,236 |
| radix-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 104,814 | 20,349 | 104,814 | 20,349 |
| radix-map | stable | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 180,852 | 96,436 | 60,284 | 32,145.33 |
| radix-map | stable | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 269,595 | 184,902 | 269,595 | 184,902 |
| radix-map | stable | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 590,848 | 505,928 | 22,724.92 | 19,458.77 |
| radix-map | stable | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 561,615 | 476,916 | 28,080.75 | 23,845.80 |
| radix-map | stable | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 507,232 | 422,414 | 33,815.47 | 28,160.93 |
| radix-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 295,777,014 | 295,692,573 | 2,957.77 | 2,956.93 |
| radix-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 198,977,326 | 198,892,885 | 1,989.77 | 1,988.93 |
| radix-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 560,620 | 474,892 | 560,620 | 474,892 |
| radix-map | stable | 100,000 | first | 1 / calls | 1 | 152,237 | 67,783 | 152,237 | 67,783 |
| radix-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 539,482 | 455,142 | 16,858.81 | 14,223.19 |
| radix-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 105,712 | 21,271 | 105,712 | 21,271 |
| radix-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 590,234 | 505,894 | 18,444.81 | 15,809.19 |
| radix-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 104,798 | 20,357 | 104,798 | 20,357 |
| radix-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 392,184 | 306,456 | 392,184 | 306,456 |
| radix-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 2,854,019 | 2,768,409 | 89,188.09 | 86,512.78 |
| radix-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 651,056 | 565,328 | 651,056 | 565,328 |
| radix-map | stable | 100,000 | is_empty | 1 / calls | 1 | 94,534 | 9,859 | 94,534 | 9,859 |
| radix-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 300,476,755 | 300,392,314 | 3,004.77 | 3,003.92 |
| radix-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 318,448 | 234,007 | 9,951.50 | 7,312.72 |
| radix-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 295,777,092 | 295,692,651 | 2,957.77 | 2,956.93 |
| radix-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 293,676,873 | 293,592,432 | 2,936.77 | 2,935.92 |
| radix-map | stable | 100,000 | last | 1 / calls | 1 | 141,483 | 57,042 | 141,483 | 57,042 |
| radix-map | stable | 100,000 | len | 1 / calls | 1 | 94,521 | 9,846 | 94,521 | 9,846 |
| radix-map | stable | 100,000 | longest_prefix_hit | 1 / calls | 1 | 107,123 | 22,658 | 107,123 | 22,658 |
| radix-map | stable | 100,000 | longest_prefix_miss | 1 / calls | 1 | 104,391 | 19,926 | 104,391 | 19,926 |
| radix-map | stable | 100,000 | new_empty | 1 / calls | 1 | 405,490 | 317,891 | 405,490 | 317,891 |
| radix-map | stable | 100,000 | page_first32 | 32 / entries | 1 | 319,345 | 234,761 | 9,979.53 | 7,336.28 |
| radix-map | stable | 100,000 | page_seek75_next32 | 32 / entries | 1 | 526,209 | 441,625 | 16,444.03 | 13,800.78 |
| radix-map | stable | 100,000 | populate | 100,000 / entry | 196 | 7,498,254,876 | 7,481,450,398 | 74,982.55 | 74,814.50 |
| radix-map | stable | 100,000 | prefix_iter_group | 256 / entries | 1 | 2,530,330 | 2,445,865 | 9,884.10 | 9,554.16 |
| radix-map | stable | 100,000 | prefix_miss | 1 / calls | 1 | 102,766 | 18,091 | 102,766 | 18,091 |
| radix-map | stable | 100,000 | prefix_page32 | 32 / entries | 1 | 427,754 | 343,056 | 13,367.31 | 10,720.50 |
| radix-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 391,471 | 305,743 | 391,471 | 305,743 |
| radix-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 650,343 | 564,615 | 650,343 | 564,615 |
| radix-map | stable | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 602,792 | 518,327 | 18,837.25 | 16,197.72 |
| radix-map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 613,813 | 529,115 | 19,181.66 | 16,534.84 |
| radix-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 754,812 | 669,084 | 754,812 | 669,084 |
| radix-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 142,253 | 56,525 | 142,253 | 56,525 |
| radix-map | stable | 100,000 | storage | 1 / calls | 1 | 93,760 | 9,085 | 93,760 | 9,085 |
| radix-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 560,607 | 474,879 | 560,607 | 474,879 |
| radix-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 738,575 | 652,847 | 738,575 | 652,847 |
| radix-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 763,478 | 677,750 | 763,478 | 677,750 |
| radix-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 106,490 | 20,762 | 106,490 | 20,762 |
| radix-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 297,376,338 | 297,291,897 | 2,973.76 | 2,972.92 |
| radix-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 293,676,557 | 293,592,116 | 2,936.77 | 2,935.92 |
| radix-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 198,977,486 | 198,893,045 | 1,989.77 | 1,988.93 |
| radix-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 198,376,850 | 198,292,409 | 1,983.77 | 1,982.92 |
| rtree | retained | 100 | insert-batch | 32 / call | 1 | 1,490,049 | 1,404,190 | 46,564.03 | 43,880.94 |
| rtree | retained | 100 | insert-duplicate | 1 / call | 1 | 312,394 | 226,504 | 312,394 | 226,504 |
| rtree | retained | 100 | insert-single | 1 / call | 1 | 196,391 | 110,501 | 196,391 | 110,501 |
| rtree | retained | 100 | is-empty | 1 / call | 1 | 93,350 | 8,998 | 93,350 | 8,998 |
| rtree | retained | 100 | len | 1 / call | 1 | 93,356 | 9,004 | 93,356 | 9,004 |
| rtree | retained | 100 | populate | 100 / entry | 1 | 2,810,027 | 2,724,397 | 28,100.27 | 27,243.97 |
| rtree | retained | 100 | remove-batch | 32 / call | 1 | 1,166,754 | 1,080,895 | 36,461.06 | 33,777.97 |
| rtree | retained | 100 | remove-budget-4096 | 1 / call | 1 | 199,678 | 113,788 | 199,678 | 113,788 |
| rtree | retained | 100 | remove-budget-65536 | 1 / call | 1 | 199,678 | 113,788 | 199,678 | 113,788 |
| rtree | retained | 100 | remove-missing | 1 / call | 1 | 99,382 | 13,492 | 99,382 | 13,492 |
| rtree | retained | 100 | remove-missing-budget-1 | 1 / call | 1 | 99,361 | 13,471 | 99,361 | 13,471 |
| rtree | retained | 100 | remove-single | 1 / call | 1 | 199,699 | 113,809 | 199,699 | 113,809 |
| rtree | retained | 100 | search-boundary | 1 / call | 1 | 102,115 | 17,644 | 102,115 | 17,644 |
| rtree | retained | 100 | search-page-node-budget | 1 / call | 1 | 98,704 | 14,233 | 98,704 | 14,233 |
| rtree | retained | 100 | search-pages-budget-1 | 100 / entry | 1 | 252,361 | 167,890 | 2,523.61 | 1,678.90 |
| rtree | retained | 100 | search-pages-budget-128 | 100 / entry | 1 | 176,193 | 91,722 | 1,761.93 | 917.22 |
| rtree | retained | 100 | search-pages-budget-8 | 100 / entry | 1 | 175,193 | 90,722 | 1,751.93 | 907.22 |
| rtree | retained | 100 | search-pages-result-1 | 100 / entry | 1 | 556,127 | 471,656 | 5,561.27 | 4,716.56 |
| rtree | retained | 100 | search-pages-result-256 | 100 / entry | 1 | 158,475 | 74,004 | 1,584.75 | 740.04 |
| rtree | retained | 100 | search-point-hit | 1 / call | 1 | 105,010 | 20,539 | 105,010 | 20,539 |
| rtree | retained | 100 | search-point-miss | 1 / call | 1 | 97,162 | 12,691 | 97,162 | 12,691 |
| rtree | retained | 100 | search-window | 1 / call | 1 | 127,411 | 42,677 | 127,411 | 42,677 |
| rtree | retained | 10,000 | insert-batch | 32 / call | 1 | 3,112,809 | 3,027,064 | 97,275.28 | 94,595.75 |
| rtree | retained | 10,000 | insert-duplicate | 1 / call | 1 | 1,019,585 | 933,695 | 1,019,585 | 933,695 |
| rtree | retained | 10,000 | insert-single | 1 / call | 1 | 1,016,873 | 930,983 | 1,016,873 | 930,983 |
| rtree | retained | 10,000 | is-empty | 1 / call | 1 | 93,466 | 9,127 | 93,466 | 9,127 |
| rtree | retained | 10,000 | len | 1 / call | 1 | 93,472 | 9,133 | 93,472 | 9,133 |
| rtree | retained | 10,000 | populate | 10,000 / entry | 20 | 519,307,785 | 517,592,667 | 51,930.78 | 51,759.27 |
| rtree | retained | 10,000 | remove-batch | 32 / call | 1 | 5,250,528 | 5,164,783 | 164,079 | 161,399.47 |
| rtree | retained | 10,000 | remove-budget-4096 | 1 / call | 1 | 939,093 | 853,203 | 939,093 | 853,203 |
| rtree | retained | 10,000 | remove-budget-65536 | 1 / call | 1 | 939,093 | 853,203 | 939,093 | 853,203 |
| rtree | retained | 10,000 | remove-missing | 1 / call | 1 | 179,391 | 93,501 | 179,391 | 93,501 |
| rtree | retained | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 179,370 | 93,480 | 179,370 | 93,480 |
| rtree | retained | 10,000 | remove-single | 1 / call | 1 | 939,114 | 853,224 | 939,114 | 853,224 |
| rtree | retained | 10,000 | search-boundary | 1 / call | 1 | 768,901 | 684,171 | 768,901 | 684,171 |
| rtree | retained | 10,000 | search-page-node-budget | 1 / call | 1 | 179,192 | 94,462 | 179,192 | 94,462 |
| rtree | retained | 10,000 | search-pages-budget-1 | 10,000 / entry | 1 | 18,731,247 | 18,646,517 | 1,873.12 | 1,864.65 |
| rtree | retained | 10,000 | search-pages-budget-128 | 10,000 / entry | 1 | 9,417,258 | 9,332,528 | 941.73 | 933.25 |
| rtree | retained | 10,000 | search-pages-budget-8 | 10,000 / entry | 1 | 9,894,629 | 9,809,899 | 989.46 | 980.99 |
| rtree | retained | 10,000 | search-pages-result-1 | 10,000 / entry | 1 | 47,048,856 | 46,964,126 | 4,704.89 | 4,696.41 |
| rtree | retained | 10,000 | search-pages-result-256 | 10,000 / entry | 1 | 7,901,725 | 7,816,995 | 790.17 | 781.70 |
| rtree | retained | 10,000 | search-point-hit | 1 / call | 1 | 851,121 | 766,391 | 851,121 | 766,391 |
| rtree | retained | 10,000 | search-point-miss | 1 / call | 1 | 177,654 | 92,924 | 177,654 | 92,924 |
| rtree | retained | 10,000 | search-window | 1 / call | 1 | 865,781 | 781,062 | 865,781 | 781,062 |
| rtree | retained | 100,000 | insert-batch | 32 / call | 1 | 3,544,977 | 3,459,232 | 110,780.53 | 108,101 |
| rtree | retained | 100,000 | insert-duplicate | 1 / call | 1 | 1,567,991 | 1,482,101 | 1,567,991 | 1,482,101 |
| rtree | retained | 100,000 | insert-single | 1 / call | 1 | 1,186,476 | 1,100,586 | 1,186,476 | 1,100,586 |
| rtree | retained | 100,000 | is-empty | 1 / call | 1 | 93,466 | 9,127 | 93,466 | 9,127 |
| rtree | retained | 100,000 | len | 1 / call | 1 | 93,472 | 9,133 | 93,472 | 9,133 |
| rtree | retained | 100,000 | populate | 100,000 / entry | 196 | 8,561,954,745 | 8,545,145,349 | 85,619.55 | 85,451.45 |
| rtree | retained | 100,000 | remove-batch | 32 / call | 1 | 22,592,174 | 22,506,429 | 706,005.44 | 703,325.91 |
| rtree | retained | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,707,356 | 2,621,466 | 2,707,356 | 2,621,466 |
| rtree | retained | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,707,356 | 2,621,466 | 2,707,356 | 2,621,466 |
| rtree | retained | 100,000 | remove-missing | 1 / call | 1 | 179,542 | 93,652 | 179,542 | 93,652 |
| rtree | retained | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 179,521 | 93,631 | 179,521 | 93,631 |
| rtree | retained | 100,000 | remove-single | 1 / call | 1 | 2,707,373 | 2,621,483 | 2,707,373 | 2,621,483 |
| rtree | retained | 100,000 | search-boundary | 1 / call | 1 | 766,529 | 681,799 | 766,529 | 681,799 |
| rtree | retained | 100,000 | search-page-node-budget | 1 / call | 1 | 179,278 | 94,548 | 179,278 | 94,548 |
| rtree | retained | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 184,764,050 | 184,679,320 | 1,847.64 | 1,846.79 |
| rtree | retained | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 92,019,235 | 91,934,505 | 920.19 | 919.35 |
| rtree | retained | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 96,716,433 | 96,631,703 | 967.16 | 966.32 |
| rtree | retained | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 468,635,946 | 468,551,216 | 4,686.36 | 4,685.51 |
| rtree | retained | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 76,897,422 | 76,812,692 | 768.97 | 768.13 |
| rtree | retained | 100,000 | search-point-hit | 1 / call | 1 | 2,087,908 | 2,003,178 | 2,087,908 | 2,003,178 |
| rtree | retained | 100,000 | search-point-miss | 1 / call | 1 | 177,770 | 93,040 | 177,770 | 93,040 |
| rtree | retained | 100,000 | search-window | 1 / call | 1 | 947,730 | 863,011 | 947,730 | 863,011 |
| rtree | stable | 100 | insert-batch | 32 / call | 1 | 1,513,249 | 1,427,054 | 47,289.03 | 44,595.44 |
| rtree | stable | 100 | insert-duplicate | 1 / call | 1 | 475,783 | 389,570 | 475,783 | 389,570 |
| rtree | stable | 100 | insert-single | 1 / call | 1 | 360,490 | 274,277 | 360,490 | 274,277 |
| rtree | stable | 100 | is-empty | 1 / call | 1 | 94,199 | 9,625 | 94,199 | 9,625 |
| rtree | stable | 100 | len | 1 / call | 1 | 94,205 | 9,631 | 94,205 | 9,631 |
| rtree | stable | 100 | populate | 100 / entry | 1 | 3,037,293 | 2,951,322 | 30,372.93 | 29,513.22 |
| rtree | stable | 100 | remove-batch | 32 / call | 1 | 1,375,956 | 1,289,761 | 42,998.62 | 40,305.03 |
| rtree | stable | 100 | remove-budget-4096 | 1 / call | 1 | 364,008 | 277,761 | 364,008 | 277,761 |
| rtree | stable | 100 | remove-budget-65536 | 1 / call | 1 | 364,008 | 277,761 | 364,008 | 277,761 |
| rtree | stable | 100 | remove-missing | 1 / call | 1 | 102,764 | 16,551 | 102,764 | 16,551 |
| rtree | stable | 100 | remove-missing-budget-1 | 1 / call | 1 | 102,544 | 16,297 | 102,544 | 16,297 |
| rtree | stable | 100 | remove-single | 1 / call | 1 | 364,228 | 278,015 | 364,228 | 278,015 |
| rtree | stable | 100 | search-boundary | 1 / call | 1 | 185,846 | 101,273 | 185,846 | 101,273 |
| rtree | stable | 100 | search-page-node-budget | 1 / call | 1 | 101,445 | 16,872 | 101,445 | 16,872 |
| rtree | stable | 100 | search-pages-budget-1 | 100 / entry | 1 | 350,447 | 265,874 | 3,504.47 | 2,658.74 |
| rtree | stable | 100 | search-pages-budget-128 | 100 / entry | 1 | 275,764 | 191,191 | 2,757.64 | 1,911.91 |
| rtree | stable | 100 | search-pages-budget-8 | 100 / entry | 1 | 273,279 | 188,706 | 2,732.79 | 1,887.06 |
| rtree | stable | 100 | search-pages-result-1 | 100 / entry | 1 | 696,288 | 611,715 | 6,962.88 | 6,117.15 |
| rtree | stable | 100 | search-pages-result-256 | 100 / entry | 1 | 256,561 | 171,988 | 2,565.61 | 1,719.88 |
| rtree | stable | 100 | search-point-hit | 1 / call | 1 | 189,236 | 104,663 | 189,236 | 104,663 |
| rtree | stable | 100 | search-point-miss | 1 / call | 1 | 99,903 | 15,330 | 99,903 | 15,330 |
| rtree | stable | 100 | search-window | 1 / call | 1 | 215,343 | 130,266 | 215,343 | 130,266 |
| rtree | stable | 10,000 | insert-batch | 32 / call | 1 | 3,340,819 | 3,254,728 | 104,400.59 | 101,710.25 |
| rtree | stable | 10,000 | insert-duplicate | 1 / call | 1 | 1,024,675 | 938,563 | 1,024,675 | 938,563 |
| rtree | stable | 10,000 | insert-single | 1 / call | 1 | 1,021,963 | 935,851 | 1,021,963 | 935,851 |
| rtree | stable | 10,000 | is-empty | 1 / call | 1 | 94,429 | 9,754 | 94,429 | 9,754 |
| rtree | stable | 10,000 | len | 1 / call | 1 | 94,435 | 9,760 | 94,435 | 9,760 |
| rtree | stable | 10,000 | populate | 10,000 / entry | 20 | 537,885,327 | 536,163,484 | 53,788.53 | 53,616.35 |
| rtree | stable | 10,000 | remove-batch | 32 / call | 1 | 5,425,072 | 5,338,981 | 169,533.50 | 166,843.16 |
| rtree | stable | 10,000 | remove-budget-4096 | 1 / call | 1 | 865,150 | 778,893 | 865,150 | 778,893 |
| rtree | stable | 10,000 | remove-budget-65536 | 1 / call | 1 | 865,150 | 778,893 | 865,150 | 778,893 |
| rtree | stable | 10,000 | remove-missing | 1 / call | 1 | 102,552 | 16,440 | 102,552 | 16,440 |
| rtree | stable | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 102,573 | 16,316 | 102,573 | 16,316 |
| rtree | stable | 10,000 | remove-single | 1 / call | 1 | 865,129 | 779,017 | 865,129 | 779,017 |
| rtree | stable | 10,000 | search-boundary | 1 / call | 1 | 462,061 | 377,229 | 462,061 | 377,229 |
| rtree | stable | 10,000 | search-page-node-budget | 1 / call | 1 | 101,957 | 17,125 | 101,957 | 17,125 |
| rtree | stable | 10,000 | search-pages-budget-1 | 10,000 / entry | 1 | 21,303,905 | 21,219,073 | 2,130.39 | 2,121.91 |
| rtree | stable | 10,000 | search-pages-budget-128 | 10,000 / entry | 1 | 11,815,821 | 11,730,989 | 1,181.58 | 1,173.10 |
| rtree | stable | 10,000 | search-pages-budget-8 | 10,000 / entry | 1 | 12,356,543 | 12,271,711 | 1,235.65 | 1,227.17 |
| rtree | stable | 10,000 | search-pages-result-1 | 10,000 / entry | 1 | 53,050,031 | 52,965,199 | 5,305.00 | 5,296.52 |
| rtree | stable | 10,000 | search-pages-result-256 | 10,000 / entry | 1 | 9,879,040 | 9,794,208 | 987.90 | 979.42 |
| rtree | stable | 10,000 | search-point-hit | 1 / call | 1 | 625,271 | 540,439 | 625,271 | 540,439 |
| rtree | stable | 10,000 | search-point-miss | 1 / call | 1 | 100,419 | 15,587 | 100,419 | 15,587 |
| rtree | stable | 10,000 | search-window | 1 / call | 1 | 482,796 | 397,721 | 482,796 | 397,721 |
| rtree | stable | 100,000 | insert-batch | 32 / call | 1 | 3,789,349 | 3,703,258 | 118,417.16 | 115,726.81 |
| rtree | stable | 100,000 | insert-duplicate | 1 / call | 1 | 1,730,304 | 1,644,192 | 1,730,304 | 1,644,192 |
| rtree | stable | 100,000 | insert-single | 1 / call | 1 | 1,191,976 | 1,105,864 | 1,191,976 | 1,105,864 |
| rtree | stable | 100,000 | is-empty | 1 / call | 1 | 94,429 | 9,754 | 94,429 | 9,754 |
| rtree | stable | 100,000 | len | 1 / call | 1 | 94,435 | 9,760 | 94,435 | 9,760 |
| rtree | stable | 100,000 | populate | 100,000 / entry | 196 | 8,804,573,872 | 8,787,698,626 | 88,045.74 | 87,876.99 |
| rtree | stable | 100,000 | remove-batch | 32 / call | 1 | 20,101,098 | 20,015,007 | 628,159.31 | 625,468.97 |
| rtree | stable | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,247,423 | 2,161,166 | 2,247,423 | 2,161,166 |
| rtree | stable | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,247,423 | 2,161,166 | 2,247,423 | 2,161,166 |
| rtree | stable | 100,000 | remove-missing | 1 / call | 1 | 102,709 | 16,597 | 102,709 | 16,597 |
| rtree | stable | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 102,730 | 16,473 | 102,730 | 16,473 |
| rtree | stable | 100,000 | remove-single | 1 / call | 1 | 2,247,398 | 2,161,286 | 2,247,398 | 2,161,286 |
| rtree | stable | 100,000 | search-boundary | 1 / call | 1 | 458,705 | 373,873 | 458,705 | 373,873 |
| rtree | stable | 100,000 | search-page-node-budget | 1 / call | 1 | 102,049 | 17,217 | 102,049 | 17,217 |
| rtree | stable | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 210,392,841 | 210,308,009 | 2,103.93 | 2,103.08 |
| rtree | stable | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 115,998,421 | 115,913,589 | 1,159.98 | 1,159.14 |
| rtree | stable | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 121,335,834 | 121,251,002 | 1,213.36 | 1,212.51 |
| rtree | stable | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 528,686,482 | 528,601,650 | 5,286.86 | 5,286.02 |
| rtree | stable | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 96,686,354 | 96,601,522 | 966.86 | 966.02 |
| rtree | stable | 100,000 | search-point-hit | 1 / call | 1 | 1,475,924 | 1,391,092 | 1,475,924 | 1,391,092 |
| rtree | stable | 100,000 | search-point-miss | 1 / call | 1 | 100,541 | 15,709 | 100,541 | 15,709 |
| rtree | stable | 100,000 | search-window | 1 / call | 1 | 565,246 | 480,171 | 565,246 | 480,171 |
| set | retained | 100 | all-false-first | 1 / keys | 1 | 107,379 | 22,908 | 107,379 | 22,908 |
| set | retained | 100 | all-true-full | 100 / keys | 1 | 159,242 | 74,771 | 1,592.42 | 747.71 |
| set | retained | 100 | any-first | 1 / keys | 1 | 107,361 | 22,890 | 107,361 | 22,890 |
| set | retained | 100 | any-miss | 100 / keys | 1 | 159,222 | 74,751 | 1,592.22 | 747.51 |
| set | retained | 100 | clear-full-bounded | 100 / keys | 1 | 1,087,004 | 1,001,242 | 10,870.04 | 10,012.42 |
| set | retained | 100 | clear-prefix-32 | 32 / keys | 1 | 569,259 | 483,497 | 17,789.34 | 15,109.28 |
| set | retained | 100 | clear-zero | 1 / call | 1 | 91,472 | 6,094 | 91,472 | 6,094 |
| set | retained | 100 | contains-hit-32 | 32 / keys | 1 | 205,184 | 120,479 | 6,412 | 3,764.97 |
| set | retained | 100 | contains-miss-32 | 32 / keys | 1 | 203,020 | 118,315 | 6,344.38 | 3,697.34 |
| set | retained | 100 | copied-full | 100 / keys | 1 | 2,099,901 | 2,012,267 | 20,999.01 | 20,122.67 |
| set | retained | 100 | copy-into-full-bounded | 100 / keys | 1 | 1,995,893 | 1,910,142 | 19,958.93 | 19,101.42 |
| set | retained | 100 | difference-half-overlap | 100 / keys | 1 | 1,317,912 | 1,230,164 | 13,179.12 | 12,301.64 |
| set | retained | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 1,589,393 | 1,503,631 | 15,893.93 | 15,036.31 |
| set | retained | 100 | extend-existing-32 | 32 / keys | 1 | 499,937 | 414,320 | 15,623.03 | 12,947.50 |
| set | retained | 100 | extend-new-32 | 32 / keys | 1 | 837,022 | 751,405 | 26,156.94 | 23,481.41 |
| set | retained | 100 | find-first | 1 / keys | 1 | 107,327 | 22,856 | 107,327 | 22,856 |
| set | retained | 100 | find-last | 100 / keys | 1 | 158,903 | 74,432 | 1,589.03 | 744.32 |
| set | retained | 100 | find-miss | 100 / keys | 1 | 158,991 | 74,520 | 1,589.91 | 745.20 |
| set | retained | 100 | first | 1 / call | 1 | 107,709 | 23,238 | 107,709 | 23,238 |
| set | retained | 100 | fold-full | 100 / keys | 1 | 158,226 | 73,755 | 1,582.26 | 737.55 |
| set | retained | 100 | for-each-full | 100 / keys | 1 | 158,917 | 74,446 | 1,589.17 | 744.46 |
| set | retained | 100 | from-iter-full | 100 / keys | 1 | 1,989,021 | 1,901,360 | 19,890.21 | 19,013.60 |
| set | retained | 100 | get-hit-32 | 32 / keys | 1 | 204,833 | 120,128 | 6,401.03 | 3,754 |
| set | retained | 100 | get-miss-32 | 32 / keys | 1 | 201,965 | 117,260 | 6,311.41 | 3,664.38 |
| set | retained | 100 | insert-existing-32 | 32 / keys | 1 | 505,004 | 419,273 | 15,781.38 | 13,102.28 |
| set | retained | 100 | insert-new-32 | 32 / keys | 1 | 840,976 | 755,245 | 26,280.50 | 23,601.41 |
| set | retained | 100 | insert-new-one | 1 / keys | 1 | 186,737 | 100,975 | 186,737 | 100,975 |
| set | retained | 100 | intersection-half-overlap | 100 / keys | 1 | 1,323,825 | 1,236,077 | 13,238.25 | 12,360.77 |
| set | retained | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 1,580,337 | 1,494,575 | 15,803.37 | 14,945.75 |
| set | retained | 100 | is-empty | 1 / call | 1 | 93,346 | 8,994 | 93,346 | 8,994 |
| set | retained | 100 | iter-from-75pct-32 | 25 / keys | 1 | 118,999 | 34,528 | 4,759.96 | 1,381.12 |
| set | retained | 100 | iter-full | 100 / keys | 1 | 160,103 | 75,632 | 1,601.03 | 756.32 |
| set | retained | 100 | iter-prefix-32 | 32 / keys | 1 | 121,270 | 36,799 | 3,789.69 | 1,149.97 |
| set | retained | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 129,630 | 45,159 | 4,050.94 | 1,411.22 |
| set | retained | 100 | iter-reverse-full | 100 / keys | 1 | 166,908 | 82,437 | 1,669.08 | 824.37 |
| set | retained | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 123,864 | 39,393 | 3,870.75 | 1,231.03 |
| set | retained | 100 | last | 1 / call | 1 | 111,491 | 27,020 | 111,491 | 27,020 |
| set | retained | 100 | len | 1 / call | 1 | 93,355 | 9,003 | 93,355 | 9,003 |
| set | retained | 100 | new-empty | 1 / call | 1 | 254,564 | 167,301 | 254,564 | 167,301 |
| set | retained | 100 | pop-first-32 | 32 / keys | 1 | 2,326,956 | 2,241,194 | 72,717.38 | 70,037.31 |
| set | retained | 100 | pop-last-32 | 32 / keys | 1 | 2,323,283 | 2,237,521 | 72,602.59 | 69,922.53 |
| set | retained | 100 | populate | 100 / entry | 1 | 1,654,114 | 1,568,529 | 16,541.14 | 15,685.29 |
| set | retained | 100 | range-empty | 1 / call | 1 | 107,376 | 22,905 | 107,376 | 22,905 |
| set | retained | 100 | range-middle-32 | 32 / keys | 1 | 132,932 | 48,461 | 4,154.12 | 1,514.41 |
| set | retained | 100 | range-reverse-middle-32 | 32 / keys | 1 | 139,911 | 55,440 | 4,372.22 | 1,732.50 |
| set | retained | 100 | read-page-middle-32 | 32 / keys | 1 | 132,460 | 47,989 | 4,139.38 | 1,499.66 |
| set | retained | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 139,001 | 54,530 | 4,343.78 | 1,704.06 |
| set | retained | 100 | read-page-zero | 1 / call | 1 | 89,930 | 5,578 | 89,930 | 5,578 |
| set | retained | 100 | remove-miss-32 | 32 / keys | 1 | 709,147 | 623,416 | 22,160.84 | 19,481.75 |
| set | retained | 100 | remove-present-32 | 32 / keys | 1 | 2,319,920 | 2,234,189 | 72,497.50 | 69,818.41 |
| set | retained | 100 | retain-even-full-bounded | 100 / keys | 1 | 3,490,778 | 3,405,016 | 34,907.78 | 34,050.16 |
| set | retained | 100 | take-miss-32 | 32 / keys | 1 | 708,623 | 622,892 | 22,144.47 | 19,465.38 |
| set | retained | 100 | take-present-32 | 32 / keys | 1 | 2,328,524 | 2,242,793 | 72,766.38 | 70,087.28 |
| set | retained | 100 | try-extend-existing-32 | 32 / keys | 1 | 499,775 | 414,158 | 15,617.97 | 12,942.44 |
| set | retained | 100 | try-extend-new-32 | 32 / keys | 1 | 836,860 | 751,243 | 26,151.88 | 23,476.34 |
| set | retained | 100 | try-fold-full | 100 / keys | 1 | 236,179 | 151,708 | 2,361.79 | 1,517.08 |
| set | retained | 100 | try-next-prefix-32 | 32 / keys | 1 | 120,467 | 35,996 | 3,764.59 | 1,124.88 |
| set | retained | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 122,927 | 38,456 | 3,841.47 | 1,201.75 |
| set | retained | 100 | union-half-overlap | 100 / keys | 1 | 2,996,342 | 2,908,594 | 29,963.42 | 29,085.94 |
| set | retained | 100 | union-half-overlap-bounded | 200 / keys | 2 | 3,762,995 | 3,591,471 | 18,814.97 | 17,957.35 |
| set | retained | 10,000 | all-false-first | 1 / keys | 1 | 188,436 | 103,978 | 188,436 | 103,978 |
| set | retained | 10,000 | all-true-full | 10,000 / keys | 1 | 6,689,549 | 6,605,091 | 668.95 | 660.51 |
| set | retained | 10,000 | any-first | 1 / keys | 1 | 188,418 | 103,960 | 188,418 | 103,960 |
| set | retained | 10,000 | any-miss | 10,000 / keys | 1 | 6,689,529 | 6,605,071 | 668.95 | 660.51 |
| set | retained | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 126,292,808 | 125,435,199 | 12,629.28 | 12,543.52 |
| set | retained | 10,000 | clear-prefix-32 | 32 / keys | 1 | 1,103,301 | 1,017,539 | 34,478.16 | 31,798.09 |
| set | retained | 10,000 | clear-zero | 1 / call | 1 | 91,592 | 6,214 | 91,592 | 6,214 |
| set | retained | 10,000 | contains-hit-32 | 32 / keys | 1 | 398,520 | 313,790 | 12,453.75 | 9,805.94 |
| set | retained | 10,000 | contains-miss-32 | 32 / keys | 1 | 478,213 | 393,483 | 14,944.16 | 12,296.34 |
| set | retained | 10,000 | copied-full | 10,000 / keys | 1 | 200,445,611 | 200,357,950 | 20,044.56 | 20,035.79 |
| set | retained | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 205,406,348 | 204,548,739 | 20,540.63 | 20,454.87 |
| set | retained | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 104,194,876 | 104,107,128 | 10,419.49 | 10,410.71 |
| set | retained | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 159,681,320 | 158,823,700 | 15,968.13 | 15,882.37 |
| set | retained | 10,000 | extend-existing-32 | 32 / keys | 1 | 818,028 | 732,266 | 25,563.38 | 22,883.31 |
| set | retained | 10,000 | extend-new-32 | 32 / keys | 1 | 1,315,259 | 1,229,497 | 41,101.84 | 38,421.78 |
| set | retained | 10,000 | find-first | 1 / keys | 1 | 188,384 | 103,926 | 188,384 | 103,926 |
| set | retained | 10,000 | find-last | 10,000 / keys | 1 | 6,669,410 | 6,584,952 | 666.94 | 658.50 |
| set | retained | 10,000 | find-miss | 10,000 / keys | 1 | 6,669,498 | 6,585,040 | 666.95 | 658.50 |
| set | retained | 10,000 | first | 1 / call | 1 | 188,766 | 104,308 | 188,766 | 104,308 |
| set | retained | 10,000 | fold-full | 10,000 / keys | 1 | 6,658,713 | 6,574,255 | 665.87 | 657.43 |
| set | retained | 10,000 | for-each-full | 10,000 / keys | 1 | 6,718,804 | 6,634,346 | 671.88 | 663.43 |
| set | retained | 10,000 | from-iter-full | 10,000 / keys | 1 | 189,715,584 | 189,627,923 | 18,971.56 | 18,962.79 |
| set | retained | 10,000 | get-hit-32 | 32 / keys | 1 | 398,489 | 313,759 | 12,452.78 | 9,804.97 |
| set | retained | 10,000 | get-miss-32 | 32 / keys | 1 | 477,478 | 392,748 | 14,921.19 | 12,273.38 |
| set | retained | 10,000 | insert-existing-32 | 32 / keys | 1 | 821,671 | 736,054 | 25,677.22 | 23,001.69 |
| set | retained | 10,000 | insert-new-32 | 32 / keys | 1 | 1,316,437 | 1,230,820 | 41,138.66 | 38,463.12 |
| set | retained | 10,000 | insert-new-one | 1 / keys | 1 | 509,558 | 423,796 | 509,558 | 423,796 |
| set | retained | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 104,136,331 | 104,048,583 | 10,413.63 | 10,404.86 |
| set | retained | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 159,501,868 | 158,644,248 | 15,950.19 | 15,864.42 |
| set | retained | 10,000 | is-empty | 1 / call | 1 | 93,462 | 9,123 | 93,462 | 9,123 |
| set | retained | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 453,198 | 368,740 | 14,162.44 | 11,523.12 |
| set | retained | 10,000 | iter-full | 10,000 / keys | 1 | 6,779,390 | 6,694,932 | 677.94 | 669.49 |
| set | retained | 10,000 | iter-prefix-32 | 32 / keys | 1 | 282,626 | 198,168 | 8,832.06 | 6,192.75 |
| set | retained | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 482,544 | 398,086 | 15,079.50 | 12,440.19 |
| set | retained | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 7,097,775 | 7,013,317 | 709.78 | 701.33 |
| set | retained | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 473,855 | 389,397 | 14,807.97 | 12,168.66 |
| set | retained | 10,000 | last | 1 / call | 1 | 378,250 | 293,792 | 378,250 | 293,792 |
| set | retained | 10,000 | len | 1 / call | 1 | 93,471 | 9,132 | 93,471 | 9,132 |
| set | retained | 10,000 | new-empty | 1 / call | 1 | 254,564 | 167,301 | 254,564 | 167,301 |
| set | retained | 10,000 | pop-first-32 | 32 / keys | 1 | 2,572,892 | 2,487,130 | 80,402.88 | 77,722.81 |
| set | retained | 10,000 | pop-last-32 | 32 / keys | 1 | 2,663,989 | 2,578,227 | 83,249.66 | 80,569.59 |
| set | retained | 10,000 | populate | 10,000 / entry | 20 | 184,237,190 | 182,522,972 | 18,423.72 | 18,252.30 |
| set | retained | 10,000 | range-empty | 1 / call | 1 | 353,317 | 268,859 | 353,317 | 268,859 |
| set | retained | 10,000 | range-middle-32 | 32 / keys | 1 | 452,913 | 368,455 | 14,153.53 | 11,514.22 |
| set | retained | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 478,471 | 393,741 | 14,952.22 | 12,304.41 |
| set | retained | 10,000 | read-page-middle-32 | 32 / keys | 1 | 452,442 | 367,712 | 14,138.81 | 11,491 |
| set | retained | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 477,814 | 393,084 | 14,931.69 | 12,283.88 |
| set | retained | 10,000 | read-page-zero | 1 / call | 1 | 89,926 | 5,587 | 89,926 | 5,587 |
| set | retained | 10,000 | remove-miss-32 | 32 / keys | 1 | 1,243,896 | 1,158,279 | 38,871.75 | 36,196.22 |
| set | retained | 10,000 | remove-present-32 | 32 / keys | 1 | 2,574,376 | 2,488,759 | 80,449.25 | 77,773.72 |
| set | retained | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 449,547,498 | 448,689,889 | 44,954.75 | 44,868.99 |
| set | retained | 10,000 | take-miss-32 | 32 / keys | 1 | 1,243,468 | 1,157,851 | 38,858.38 | 36,182.84 |
| set | retained | 10,000 | take-present-32 | 32 / keys | 1 | 2,582,980 | 2,497,363 | 80,718.12 | 78,042.59 |
| set | retained | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 816,225 | 730,463 | 25,507.03 | 22,826.97 |
| set | retained | 10,000 | try-extend-new-32 | 32 / keys | 1 | 1,309,356 | 1,223,594 | 40,917.38 | 38,237.31 |
| set | retained | 10,000 | try-fold-full | 10,000 / keys | 1 | 14,409,166 | 14,324,708 | 1,440.92 | 1,432.47 |
| set | retained | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 281,823 | 197,365 | 8,806.97 | 6,167.66 |
| set | retained | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 472,696 | 388,238 | 14,771.75 | 12,132.44 |
| set | retained | 10,000 | union-half-overlap | 10,000 / keys | 1 | 305,242,191 | 305,154,443 | 30,524.22 | 30,515.44 |
| set | retained | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 385,789,638 | 384,074,398 | 19,289.48 | 19,203.72 |
| set | retained | 100,000 | all-false-first | 1 / keys | 1 | 191,618 | 107,160 | 191,618 | 107,160 |
| set | retained | 100,000 | all-true-full | 100,000 / keys | 1 | 65,577,117 | 65,492,659 | 655.77 | 654.93 |
| set | retained | 100,000 | any-first | 1 / keys | 1 | 191,600 | 107,142 | 191,600 | 107,142 |
| set | retained | 100,000 | any-miss | 100,000 / keys | 1 | 65,577,097 | 65,492,639 | 655.77 | 654.93 |
| set | retained | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 2,052,205,268 | 2,043,800,603 | 20,522.05 | 20,438.01 |
| set | retained | 100,000 | clear-prefix-32 | 32 / keys | 1 | 1,198,270 | 1,112,508 | 37,445.94 | 34,765.88 |
| set | retained | 100,000 | clear-zero | 1 / call | 1 | 91,592 | 6,214 | 91,592 | 6,214 |
| set | retained | 100,000 | contains-hit-32 | 32 / keys | 1 | 403,085 | 318,355 | 12,596.41 | 9,948.59 |
| set | retained | 100,000 | contains-miss-32 | 32 / keys | 1 | 482,821 | 398,091 | 15,088.16 | 12,440.34 |
| set | retained | 100,000 | copied-full | 100,000 / keys | 1 | 2,036,566,981 | 2,036,479,337 | 20,365.67 | 20,364.79 |
| set | retained | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 2,334,659,397 | 2,326,254,732 | 23,346.59 | 23,262.55 |
| set | retained | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 1,094,431,912 | 1,094,344,164 | 10,944.32 | 10,943.44 |
| set | retained | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 1,876,583,549 | 1,868,178,873 | 18,765.84 | 18,681.79 |
| set | retained | 100,000 | extend-existing-32 | 32 / keys | 1 | 990,581 | 904,819 | 30,955.66 | 28,275.59 |
| set | retained | 100,000 | extend-new-32 | 32 / keys | 1 | 1,478,434 | 1,392,672 | 46,201.06 | 43,521 |
| set | retained | 100,000 | find-first | 1 / keys | 1 | 191,566 | 107,108 | 191,566 | 107,108 |
| set | retained | 100,000 | find-last | 100,000 / keys | 1 | 65,376,978 | 65,292,520 | 653.77 | 652.93 |
| set | retained | 100,000 | find-miss | 100,000 / keys | 1 | 65,377,066 | 65,292,608 | 653.77 | 652.93 |
| set | retained | 100,000 | first | 1 / call | 1 | 191,948 | 107,490 | 191,948 | 107,490 |
| set | retained | 100,000 | fold-full | 100,000 / keys | 1 | 65,276,281 | 65,191,823 | 652.76 | 651.92 |
| set | retained | 100,000 | for-each-full | 100,000 / keys | 1 | 65,876,372 | 65,791,914 | 658.76 | 657.92 |
| set | retained | 100,000 | from-iter-full | 100,000 / keys | 1 | 1,947,859,660 | 1,947,771,999 | 19,478.60 | 19,477.72 |
| set | retained | 100,000 | get-hit-32 | 32 / keys | 1 | 403,054 | 318,324 | 12,595.44 | 9,947.62 |
| set | retained | 100,000 | get-miss-32 | 32 / keys | 1 | 482,086 | 397,356 | 15,065.19 | 12,417.38 |
| set | retained | 100,000 | insert-existing-32 | 32 / keys | 1 | 994,004 | 908,387 | 31,062.62 | 28,387.09 |
| set | retained | 100,000 | insert-new-32 | 32 / keys | 1 | 1,482,433 | 1,396,816 | 46,326.03 | 43,650.50 |
| set | retained | 100,000 | insert-new-one | 1 / keys | 1 | 509,662 | 423,900 | 509,662 | 423,900 |
| set | retained | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 1,094,028,265 | 1,093,940,517 | 10,940.28 | 10,939.41 |
| set | retained | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 1,881,212,460 | 1,872,807,784 | 18,812.12 | 18,728.08 |
| set | retained | 100,000 | is-empty | 1 / call | 1 | 93,462 | 9,123 | 93,462 | 9,123 |
| set | retained | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 530,210 | 445,752 | 16,569.06 | 13,929.75 |
| set | retained | 100,000 | iter-full | 100,000 / keys | 1 | 66,476,958 | 66,392,500 | 664.77 | 663.92 |
| set | retained | 100,000 | iter-prefix-32 | 32 / keys | 1 | 366,227 | 281,769 | 11,444.59 | 8,805.28 |
| set | retained | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 495,224 | 410,766 | 15,475.75 | 12,836.44 |
| set | retained | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 69,653,363 | 69,568,905 | 696.53 | 695.69 |
| set | retained | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 497,862 | 413,404 | 15,558.19 | 12,918.88 |
| set | retained | 100,000 | last | 1 / call | 1 | 399,129 | 314,671 | 399,129 | 314,671 |
| set | retained | 100,000 | len | 1 / call | 1 | 93,471 | 9,132 | 93,471 | 9,132 |
| set | retained | 100,000 | new-empty | 1 / call | 1 | 254,564 | 167,301 | 254,564 | 167,301 |
| set | retained | 100,000 | pop-first-32 | 32 / keys | 1 | 2,783,725 | 2,697,963 | 86,991.41 | 84,311.34 |
| set | retained | 100,000 | pop-last-32 | 32 / keys | 1 | 3,288,239 | 3,202,477 | 102,757.47 | 100,077.41 |
| set | retained | 100,000 | populate | 100,000 / entry | 196 | 2,974,922,404 | 2,958,121,828 | 29,749.22 | 29,581.22 |
| set | retained | 100,000 | range-empty | 1 / call | 1 | 352,985 | 268,527 | 352,985 | 268,527 |
| set | retained | 100,000 | range-middle-32 | 32 / keys | 1 | 537,205 | 452,747 | 16,787.66 | 14,148.34 |
| set | retained | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 584,604 | 499,874 | 18,268.88 | 15,621.06 |
| set | retained | 100,000 | read-page-middle-32 | 32 / keys | 1 | 536,706 | 451,976 | 16,772.06 | 14,124.25 |
| set | retained | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 583,888 | 499,158 | 18,246.50 | 15,598.69 |
| set | retained | 100,000 | read-page-zero | 1 / call | 1 | 89,926 | 5,587 | 89,926 | 5,587 |
| set | retained | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,223,192 | 1,137,575 | 38,224.75 | 35,549.22 |
| set | retained | 100,000 | remove-present-32 | 32 / keys | 1 | 2,789,732 | 2,704,115 | 87,179.12 | 84,503.59 |
| set | retained | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 5,115,929,969 | 5,107,525,304 | 51,159.30 | 51,075.25 |
| set | retained | 100,000 | take-miss-32 | 32 / keys | 1 | 1,222,764 | 1,137,147 | 38,211.38 | 35,535.84 |
| set | retained | 100,000 | take-present-32 | 32 / keys | 1 | 2,798,320 | 2,712,703 | 87,447.50 | 84,771.97 |
| set | retained | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 989,322 | 903,560 | 30,916.31 | 28,236.25 |
| set | retained | 100,000 | try-extend-new-32 | 32 / keys | 1 | 1,478,147 | 1,392,385 | 46,192.09 | 43,512.03 |
| set | retained | 100,000 | try-fold-full | 100,000 / keys | 1 | 142,776,734 | 142,692,276 | 1,427.77 | 1,426.92 |
| set | retained | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 365,424 | 280,966 | 11,419.50 | 8,780.19 |
| set | retained | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 496,703 | 412,245 | 15,521.97 | 12,882.66 |
| set | retained | 100,000 | union-half-overlap | 100,000 / keys | 1 | 3,178,001,720 | 3,177,913,972 | 31,780.02 | 31,779.14 |
| set | retained | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 4,165,246,266 | 4,148,436,914 | 20,826.23 | 20,742.18 |
| set | stable | 100 | all-false-first | 1 / keys | 1 | 196,842 | 112,269 | 196,842 | 112,269 |
| set | stable | 100 | all-true-full | 100 / keys | 1 | 251,837 | 167,264 | 2,518.37 | 1,672.64 |
| set | stable | 100 | any-first | 1 / keys | 1 | 196,824 | 112,251 | 196,824 | 112,251 |
| set | stable | 100 | any-miss | 100 / keys | 1 | 251,817 | 167,244 | 2,518.17 | 1,672.44 |
| set | stable | 100 | clear-full-bounded | 100 / keys | 1 | 1,300,570 | 1,214,469 | 13,005.70 | 12,144.69 |
| set | stable | 100 | clear-prefix-32 | 32 / keys | 1 | 764,437 | 678,336 | 23,888.66 | 21,198 |
| set | stable | 100 | clear-zero | 1 / call | 1 | 92,521 | 6,921 | 92,521 | 6,921 |
| set | stable | 100 | contains-hit-32 | 32 / keys | 1 | 426,073 | 341,266 | 13,314.78 | 10,664.56 |
| set | stable | 100 | contains-miss-32 | 32 / keys | 1 | 423,909 | 339,102 | 13,247.16 | 10,596.94 |
| set | stable | 100 | copied-full | 100 / keys | 1 | 2,385,540 | 2,297,545 | 23,855.40 | 22,975.45 |
| set | stable | 100 | copy-into-full-bounded | 100 / keys | 1 | 2,291,237 | 2,205,136 | 22,912.37 | 22,051.36 |
| set | stable | 100 | difference-half-overlap | 100 / keys | 1 | 1,580,870 | 1,492,761 | 15,808.70 | 14,927.61 |
| set | stable | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 2,269,517 | 2,183,416 | 22,695.17 | 21,834.16 |
| set | stable | 100 | extend-existing-32 | 32 / keys | 1 | 797,431 | 711,464 | 24,919.72 | 22,233.25 |
| set | stable | 100 | extend-new-32 | 32 / keys | 1 | 970,134 | 884,167 | 30,316.69 | 27,630.22 |
| set | stable | 100 | find-first | 1 / keys | 1 | 196,790 | 112,217 | 196,790 | 112,217 |
| set | stable | 100 | find-last | 100 / keys | 1 | 251,498 | 166,925 | 2,514.98 | 1,669.25 |
| set | stable | 100 | find-miss | 100 / keys | 1 | 251,586 | 167,013 | 2,515.86 | 1,670.13 |
| set | stable | 100 | first | 1 / call | 1 | 197,172 | 112,599 | 197,172 | 112,599 |
| set | stable | 100 | fold-full | 100 / keys | 1 | 250,821 | 166,248 | 2,508.21 | 1,662.48 |
| set | stable | 100 | for-each-full | 100 / keys | 1 | 251,512 | 166,939 | 2,515.12 | 1,669.39 |
| set | stable | 100 | from-iter-full | 100 / keys | 1 | 2,268,192 | 2,180,192 | 22,681.92 | 21,801.92 |
| set | stable | 100 | get-hit-32 | 32 / keys | 1 | 425,722 | 340,915 | 13,303.81 | 10,653.59 |
| set | stable | 100 | get-miss-32 | 32 / keys | 1 | 422,854 | 338,047 | 13,214.19 | 10,563.97 |
| set | stable | 100 | insert-existing-32 | 32 / keys | 1 | 802,498 | 716,417 | 25,078.06 | 22,388.03 |
| set | stable | 100 | insert-new-32 | 32 / keys | 1 | 974,088 | 888,007 | 30,440.25 | 27,750.22 |
| set | stable | 100 | insert-new-one | 1 / keys | 1 | 356,486 | 270,385 | 356,486 | 270,385 |
| set | stable | 100 | intersection-half-overlap | 100 / keys | 1 | 1,586,783 | 1,498,674 | 15,867.83 | 14,986.74 |
| set | stable | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 2,260,461 | 2,174,360 | 22,604.61 | 21,743.60 |
| set | stable | 100 | is-empty | 1 / call | 1 | 94,228 | 9,654 | 94,228 | 9,654 |
| set | stable | 100 | iter-from-75pct-32 | 25 / keys | 1 | 209,245 | 124,672 | 8,369.80 | 4,986.88 |
| set | stable | 100 | iter-full | 100 / keys | 1 | 252,698 | 168,125 | 2,526.98 | 1,681.25 |
| set | stable | 100 | iter-prefix-32 | 32 / keys | 1 | 211,516 | 126,943 | 6,609.88 | 3,966.97 |
| set | stable | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 219,876 | 135,303 | 6,871.12 | 4,228.22 |
| set | stable | 100 | iter-reverse-full | 100 / keys | 1 | 259,503 | 174,930 | 2,595.03 | 1,749.30 |
| set | stable | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 214,110 | 129,537 | 6,690.94 | 4,048.03 |
| set | stable | 100 | last | 1 / call | 1 | 120,954 | 36,381 | 120,954 | 36,381 |
| set | stable | 100 | len | 1 / call | 1 | 94,237 | 9,663 | 94,237 | 9,663 |
| set | stable | 100 | new-empty | 1 / call | 1 | 408,104 | 320,619 | 408,104 | 320,619 |
| set | stable | 100 | pop-first-32 | 32 / keys | 1 | 2,682,600 | 2,596,499 | 83,831.25 | 81,140.59 |
| set | stable | 100 | pop-last-32 | 32 / keys | 1 | 2,677,594 | 2,591,493 | 83,674.81 | 80,984.16 |
| set | stable | 100 | populate | 100 / entry | 1 | 2,104,079 | 2,018,144 | 21,040.79 | 20,181.44 |
| set | stable | 100 | range-empty | 1 / call | 1 | 116,839 | 32,266 | 116,839 | 32,266 |
| set | stable | 100 | range-middle-32 | 32 / keys | 1 | 223,961 | 139,388 | 6,998.78 | 4,355.88 |
| set | stable | 100 | range-reverse-middle-32 | 32 / keys | 1 | 230,936 | 146,363 | 7,216.75 | 4,573.84 |
| set | stable | 100 | read-page-middle-32 | 32 / keys | 1 | 223,485 | 138,912 | 6,983.91 | 4,341 |
| set | stable | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 230,026 | 145,453 | 7,188.31 | 4,545.41 |
| set | stable | 100 | read-page-zero | 1 / call | 1 | 90,812 | 6,238 | 90,812 | 6,238 |
| set | stable | 100 | remove-miss-32 | 32 / keys | 1 | 929,617 | 843,536 | 29,050.53 | 26,360.50 |
| set | stable | 100 | remove-present-32 | 32 / keys | 1 | 2,675,837 | 2,589,756 | 83,619.91 | 80,929.88 |
| set | stable | 100 | retain-even-full-bounded | 100 / keys | 1 | 3,946,062 | 3,859,961 | 39,460.62 | 38,599.61 |
| set | stable | 100 | take-miss-32 | 32 / keys | 1 | 929,093 | 843,012 | 29,034.16 | 26,344.12 |
| set | stable | 100 | take-present-32 | 32 / keys | 1 | 2,684,441 | 2,598,360 | 83,888.78 | 81,198.75 |
| set | stable | 100 | try-extend-existing-32 | 32 / keys | 1 | 797,269 | 711,302 | 24,914.66 | 22,228.19 |
| set | stable | 100 | try-extend-new-32 | 32 / keys | 1 | 969,972 | 884,005 | 30,311.62 | 27,625.16 |
| set | stable | 100 | try-fold-full | 100 / keys | 1 | 328,774 | 244,201 | 3,287.74 | 2,442.01 |
| set | stable | 100 | try-next-prefix-32 | 32 / keys | 1 | 210,713 | 126,140 | 6,584.78 | 3,941.88 |
| set | stable | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 213,173 | 128,600 | 6,661.66 | 4,018.75 |
| set | stable | 100 | union-half-overlap | 100 / keys | 1 | 3,677,716 | 3,589,607 | 36,777.16 | 35,896.07 |
| set | stable | 100 | union-half-overlap-bounded | 200 / keys | 2 | 4,659,266 | 4,487,064 | 23,296.33 | 22,435.32 |
| set | stable | 10,000 | all-false-first | 1 / keys | 1 | 201,620 | 117,060 | 201,620 | 117,060 |
| set | stable | 10,000 | all-true-full | 10,000 / keys | 1 | 7,123,338 | 7,038,778 | 712.33 | 703.88 |
| set | stable | 10,000 | any-first | 1 / keys | 1 | 201,602 | 117,042 | 201,602 | 117,042 |
| set | stable | 10,000 | any-miss | 10,000 / keys | 1 | 7,123,318 | 7,038,758 | 712.33 | 703.88 |
| set | stable | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 137,906,218 | 137,045,208 | 13,790.62 | 13,704.52 |
| set | stable | 10,000 | clear-prefix-32 | 32 / keys | 1 | 1,324,628 | 1,238,527 | 41,394.62 | 38,703.97 |
| set | stable | 10,000 | clear-zero | 1 / call | 1 | 92,866 | 7,152 | 92,866 | 7,152 |
| set | stable | 10,000 | contains-hit-32 | 32 / keys | 1 | 731,123 | 646,161 | 22,847.59 | 20,192.53 |
| set | stable | 10,000 | contains-miss-32 | 32 / keys | 1 | 730,816 | 645,854 | 22,838 | 20,182.94 |
| set | stable | 10,000 | copied-full | 10,000 / keys | 1 | 270,029,493 | 269,941,493 | 27,002.95 | 26,994.15 |
| set | stable | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 273,845,017 | 272,984,007 | 27,384.50 | 27,298.40 |
| set | stable | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 135,829,204 | 135,741,095 | 13,582.92 | 13,574.11 |
| set | stable | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 266,753,184 | 265,892,174 | 26,675.32 | 26,589.22 |
| set | stable | 10,000 | extend-existing-32 | 32 / keys | 1 | 1,227,067 | 1,140,966 | 38,345.84 | 35,655.19 |
| set | stable | 10,000 | extend-new-32 | 32 / keys | 1 | 1,726,585 | 1,640,484 | 53,955.78 | 51,265.12 |
| set | stable | 10,000 | find-first | 1 / keys | 1 | 201,568 | 117,008 | 201,568 | 117,008 |
| set | stable | 10,000 | find-last | 10,000 / keys | 1 | 7,103,199 | 7,018,639 | 710.32 | 701.86 |
| set | stable | 10,000 | find-miss | 10,000 / keys | 1 | 7,103,287 | 7,018,727 | 710.33 | 701.87 |
| set | stable | 10,000 | first | 1 / call | 1 | 201,950 | 117,390 | 201,950 | 117,390 |
| set | stable | 10,000 | fold-full | 10,000 / keys | 1 | 7,092,502 | 7,007,942 | 709.25 | 700.79 |
| set | stable | 10,000 | for-each-full | 10,000 / keys | 1 | 7,152,593 | 7,068,033 | 715.26 | 706.80 |
| set | stable | 10,000 | from-iter-full | 10,000 / keys | 1 | 258,953,567 | 258,865,567 | 25,895.36 | 25,886.56 |
| set | stable | 10,000 | get-hit-32 | 32 / keys | 1 | 731,092 | 646,130 | 22,846.62 | 20,191.56 |
| set | stable | 10,000 | get-miss-32 | 32 / keys | 1 | 730,081 | 645,119 | 22,815.03 | 20,159.97 |
| set | stable | 10,000 | insert-existing-32 | 32 / keys | 1 | 1,230,721 | 1,144,754 | 38,460.03 | 35,773.56 |
| set | stable | 10,000 | insert-new-32 | 32 / keys | 1 | 1,727,774 | 1,641,807 | 53,992.94 | 51,306.47 |
| set | stable | 10,000 | insert-new-one | 1 / keys | 1 | 363,028 | 276,927 | 363,028 | 276,927 |
| set | stable | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 135,770,659 | 135,682,550 | 13,577.07 | 13,568.25 |
| set | stable | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 266,573,288 | 265,712,278 | 26,657.33 | 26,571.23 |
| set | stable | 10,000 | is-empty | 1 / call | 1 | 94,569 | 9,894 | 94,569 | 9,894 |
| set | stable | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 147,948 | 63,388 | 4,623.38 | 1,980.88 |
| set | stable | 10,000 | iter-full | 10,000 / keys | 1 | 7,213,179 | 7,128,619 | 721.32 | 712.86 |
| set | stable | 10,000 | iter-prefix-32 | 32 / keys | 1 | 216,593 | 132,033 | 6,768.53 | 4,126.03 |
| set | stable | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 177,294 | 92,734 | 5,540.44 | 2,897.94 |
| set | stable | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 7,545,512 | 7,460,952 | 754.55 | 746.10 |
| set | stable | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 167,822 | 83,262 | 5,244.44 | 2,601.94 |
| set | stable | 10,000 | last | 1 / call | 1 | 151,434 | 66,874 | 151,434 | 66,874 |
| set | stable | 10,000 | len | 1 / call | 1 | 94,578 | 9,903 | 94,578 | 9,903 |
| set | stable | 10,000 | new-empty | 1 / call | 1 | 408,104 | 320,505 | 408,104 | 320,505 |
| set | stable | 10,000 | pop-first-32 | 32 / keys | 1 | 3,022,382 | 2,936,281 | 94,449.44 | 91,758.78 |
| set | stable | 10,000 | pop-last-32 | 32 / keys | 1 | 3,113,985 | 3,027,884 | 97,312.03 | 94,621.38 |
| set | stable | 10,000 | populate | 10,000 / entry | 20 | 253,387,493 | 251,668,783 | 25,338.75 | 25,166.88 |
| set | stable | 10,000 | range-empty | 1 / call | 1 | 126,501 | 41,941 | 126,501 | 41,941 |
| set | stable | 10,000 | range-middle-32 | 32 / keys | 1 | 147,663 | 63,103 | 4,614.47 | 1,971.97 |
| set | stable | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 172,495 | 87,663 | 5,390.47 | 2,739.47 |
| set | stable | 10,000 | read-page-middle-32 | 32 / keys | 1 | 146,958 | 62,126 | 4,592.44 | 1,941.44 |
| set | stable | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 172,066 | 87,234 | 5,377.06 | 2,726.06 |
| set | stable | 10,000 | read-page-zero | 1 / call | 1 | 91,033 | 6,358 | 91,033 | 6,358 |
| set | stable | 10,000 | remove-miss-32 | 32 / keys | 1 | 1,495,922 | 1,409,955 | 46,747.56 | 44,061.09 |
| set | stable | 10,000 | remove-present-32 | 32 / keys | 1 | 3,023,877 | 2,937,910 | 94,496.16 | 91,809.69 |
| set | stable | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 504,618,497 | 503,757,487 | 50,461.85 | 50,375.75 |
| set | stable | 10,000 | take-miss-32 | 32 / keys | 1 | 1,495,494 | 1,409,527 | 46,734.19 | 44,047.72 |
| set | stable | 10,000 | take-present-32 | 32 / keys | 1 | 3,032,481 | 2,946,514 | 94,765.03 | 92,078.56 |
| set | stable | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 1,225,264 | 1,139,163 | 38,289.50 | 35,598.84 |
| set | stable | 10,000 | try-extend-new-32 | 32 / keys | 1 | 1,720,682 | 1,634,581 | 53,771.31 | 51,080.66 |
| set | stable | 10,000 | try-fold-full | 10,000 / keys | 1 | 14,842,955 | 14,758,395 | 1,484.30 | 1,475.84 |
| set | stable | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 215,790 | 131,230 | 6,743.44 | 4,100.94 |
| set | stable | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 166,663 | 82,103 | 5,208.22 | 2,565.72 |
| set | stable | 10,000 | union-half-overlap | 10,000 / keys | 1 | 413,605,004 | 413,516,895 | 41,360.50 | 41,351.69 |
| set | stable | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 531,934,200 | 530,212,180 | 26,596.71 | 26,510.61 |
| set | stable | 100,000 | all-false-first | 1 / keys | 1 | 204,802 | 120,242 | 204,802 | 120,242 |
| set | stable | 100,000 | all-true-full | 100,000 / keys | 1 | 69,142,123 | 69,057,563 | 691.42 | 690.58 |
| set | stable | 100,000 | any-first | 1 / keys | 1 | 204,784 | 120,224 | 204,784 | 120,224 |
| set | stable | 100,000 | any-miss | 100,000 / keys | 1 | 69,142,103 | 69,057,543 | 691.42 | 690.58 |
| set | stable | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 2,181,484,775 | 2,173,046,877 | 21,814.85 | 21,730.47 |
| set | stable | 100,000 | clear-prefix-32 | 32 / keys | 1 | 1,395,628 | 1,309,527 | 43,613.38 | 40,922.72 |
| set | stable | 100,000 | clear-zero | 1 / call | 1 | 92,866 | 7,152 | 92,866 | 7,152 |
| set | stable | 100,000 | contains-hit-32 | 32 / keys | 1 | 815,688 | 730,726 | 25,490.25 | 22,835.19 |
| set | stable | 100,000 | contains-miss-32 | 32 / keys | 1 | 735,424 | 650,462 | 22,982 | 20,326.94 |
| set | stable | 100,000 | copied-full | 100,000 / keys | 1 | 2,797,792,668 | 2,797,704,663 | 27,977.93 | 27,977.05 |
| set | stable | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 2,839,311,809 | 2,830,873,911 | 28,393.12 | 28,308.74 |
| set | stable | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 1,475,655,557 | 1,475,567,448 | 14,756.56 | 14,755.67 |
| set | stable | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 2,766,303,539 | 2,757,865,641 | 27,663.04 | 27,578.66 |
| set | stable | 100,000 | extend-existing-32 | 32 / keys | 1 | 1,399,620 | 1,313,519 | 43,738.12 | 41,047.47 |
| set | stable | 100,000 | extend-new-32 | 32 / keys | 1 | 1,889,760 | 1,803,659 | 59,055 | 56,364.34 |
| set | stable | 100,000 | find-first | 1 / keys | 1 | 204,750 | 120,190 | 204,750 | 120,190 |
| set | stable | 100,000 | find-last | 100,000 / keys | 1 | 68,941,984 | 68,857,424 | 689.42 | 688.57 |
| set | stable | 100,000 | find-miss | 100,000 / keys | 1 | 68,942,072 | 68,857,512 | 689.42 | 688.58 |
| set | stable | 100,000 | first | 1 / call | 1 | 205,132 | 120,572 | 205,132 | 120,572 |
| set | stable | 100,000 | fold-full | 100,000 / keys | 1 | 68,841,287 | 68,756,727 | 688.41 | 687.57 |
| set | stable | 100,000 | for-each-full | 100,000 / keys | 1 | 69,441,378 | 69,356,818 | 694.41 | 693.57 |
| set | stable | 100,000 | from-iter-full | 100,000 / keys | 1 | 2,705,608,209 | 2,705,520,209 | 27,056.08 | 27,055.20 |
| set | stable | 100,000 | get-hit-32 | 32 / keys | 1 | 815,657 | 730,695 | 25,489.28 | 22,834.22 |
| set | stable | 100,000 | get-miss-32 | 32 / keys | 1 | 734,689 | 649,727 | 22,959.03 | 20,303.97 |
| set | stable | 100,000 | insert-existing-32 | 32 / keys | 1 | 1,403,054 | 1,317,087 | 43,845.44 | 41,158.97 |
| set | stable | 100,000 | insert-new-32 | 32 / keys | 1 | 1,893,770 | 1,807,803 | 59,180.31 | 56,493.84 |
| set | stable | 100,000 | insert-new-one | 1 / keys | 1 | 363,132 | 277,031 | 363,132 | 277,031 |
| set | stable | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 1,475,251,910 | 1,475,163,801 | 14,752.52 | 14,751.64 |
| set | stable | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 2,770,848,574 | 2,762,410,676 | 27,708.49 | 27,624.11 |
| set | stable | 100,000 | is-empty | 1 / call | 1 | 94,569 | 9,894 | 94,569 | 9,894 |
| set | stable | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 144,960 | 60,400 | 4,530 | 1,887.50 |
| set | stable | 100,000 | iter-full | 100,000 / keys | 1 | 70,041,964 | 69,957,404 | 700.42 | 699.57 |
| set | stable | 100,000 | iter-prefix-32 | 32 / keys | 1 | 220,194 | 135,634 | 6,881.06 | 4,238.56 |
| set | stable | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 186,890 | 102,330 | 5,840.31 | 3,197.81 |
| set | stable | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 73,356,586 | 73,272,026 | 733.57 | 732.72 |
| set | stable | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 189,995 | 105,435 | 5,937.34 | 3,294.84 |
| set | stable | 100,000 | last | 1 / call | 1 | 170,231 | 85,671 | 170,231 | 85,671 |
| set | stable | 100,000 | len | 1 / call | 1 | 94,578 | 9,903 | 94,578 | 9,903 |
| set | stable | 100,000 | new-empty | 1 / call | 1 | 408,104 | 320,505 | 408,104 | 320,505 |
| set | stable | 100,000 | pop-first-32 | 32 / keys | 1 | 3,224,444 | 3,138,343 | 100,763.88 | 98,073.22 |
| set | stable | 100,000 | pop-last-32 | 32 / keys | 1 | 3,756,546 | 3,670,445 | 117,392.06 | 114,701.41 |
| set | stable | 100,000 | populate | 100,000 / entry | 196 | 3,760,484,825 | 3,743,641,037 | 37,604.85 | 37,436.41 |
| set | stable | 100,000 | range-empty | 1 / call | 1 | 126,169 | 41,609 | 126,169 | 41,609 |
| set | stable | 100,000 | range-middle-32 | 32 / keys | 1 | 151,955 | 67,395 | 4,748.59 | 2,106.09 |
| set | stable | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 200,471 | 115,639 | 6,264.72 | 3,613.72 |
| set | stable | 100,000 | read-page-middle-32 | 32 / keys | 1 | 151,222 | 66,390 | 4,725.69 | 2,074.69 |
| set | stable | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 199,755 | 114,923 | 6,242.34 | 3,591.34 |
| set | stable | 100,000 | read-page-zero | 1 / call | 1 | 91,033 | 6,358 | 91,033 | 6,358 |
| set | stable | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,475,218 | 1,389,251 | 46,100.56 | 43,414.09 |
| set | stable | 100,000 | remove-present-32 | 32 / keys | 1 | 3,230,462 | 3,144,495 | 100,951.94 | 98,265.47 |
| set | stable | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 5,672,982,939 | 5,664,545,041 | 56,729.83 | 56,645.45 |
| set | stable | 100,000 | take-miss-32 | 32 / keys | 1 | 1,474,790 | 1,388,823 | 46,087.19 | 43,400.72 |
| set | stable | 100,000 | take-present-32 | 32 / keys | 1 | 3,239,050 | 3,153,083 | 101,220.31 | 98,533.84 |
| set | stable | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 1,398,361 | 1,312,260 | 43,698.78 | 41,008.12 |
| set | stable | 100,000 | try-extend-new-32 | 32 / keys | 1 | 1,889,473 | 1,803,372 | 59,046.03 | 56,355.38 |
| set | stable | 100,000 | try-fold-full | 100,000 / keys | 1 | 146,341,740 | 146,257,180 | 1,463.42 | 1,462.57 |
| set | stable | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 219,391 | 134,831 | 6,855.97 | 4,213.47 |
| set | stable | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 188,836 | 104,276 | 5,901.12 | 3,258.62 |
| set | stable | 100,000 | union-half-overlap | 100,000 / keys | 1 | 4,378,314,195 | 4,378,226,086 | 43,783.14 | 43,782.26 |
| set | stable | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 5,494,039,038 | 5,477,163,242 | 27,470.20 | 27,385.82 |

## Bloom filter observations

The fixture uses 12 bits per configured item and seed 0. Each row queries 4,096 deterministic keys absent from the inserted set. An independent hash/bit model verifies the membership outputs and reported filter information. Raw 0/1 observations remain in `steps.csv` and `api.json.gz`. This is an observed rate for this fixture, not a false-positive guarantee for other distributions or an exact set size. Repeated deterministic trials are not independent random samples.

| Placement | Configured capacity | Trial | Absent probes | False positives | Observed rate |
|---|---:|---:|---:|---:|---:|
| retained | 100 | 1 | 4,096 | 12 | 0.2930% |
| retained | 10,000 | 1 | 4,096 | 15 | 0.3662% |
| retained | 100,000 | 1 | 4,096 | 26 | 0.6348% |
| stable | 100 | 1 | 4,096 | 12 | 0.2930% |
| stable | 10,000 | 1 | 4,096 | 15 | 0.3662% |
| stable | 100,000 | 1 | 4,096 | 26 | 0.6348% |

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
| blob | retained | 100 | append_byte | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | append_chunk16000 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 54,528 (16,384) |
| blob | retained | 100 | append_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | builder_stats | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_full_chunk16000 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_full_chunk4096 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_prefix64 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_seek_eof | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_seek_middle128 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_seek_past_eof | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | finish | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | finish_idempotent | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,712 → 38,144 (18,432) |
| blob | retained | 100 | read_range_chunk_boundary128 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | read_range_eof | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | read_range_first64 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | read_range_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | read_range_middle128 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | read_range_past_eof | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | stats | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | append_byte | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | append_chunk16000 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 54,528 (16,384) |
| blob | retained | 10,000 | append_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | builder_stats | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | cursor_full_chunk16000 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | cursor_full_chunk4096 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | cursor_prefix64 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | cursor_seek_eof | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | cursor_seek_middle128 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | cursor_seek_past_eof | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | finish | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | finish_idempotent | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,712 → 38,144 (18,432) |
| blob | retained | 10,000 | read_range_chunk_boundary128 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | read_range_eof | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | read_range_first64 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | read_range_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | read_range_middle128 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | read_range_past_eof | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | stats | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100,000 | append_byte | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | append_chunk16000 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 152,832 (16,384) |
| blob | retained | 100,000 | append_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | builder_stats | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | cursor_full_chunk16000 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | cursor_full_chunk4096 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | cursor_prefix64 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | cursor_seek_eof | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | cursor_seek_middle128 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | cursor_seek_past_eof | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | finish | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | finish_idempotent | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,712 → 136,448 (116,736) |
| blob | retained | 100,000 | read_range_chunk_boundary128 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | read_range_eof | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | read_range_first64 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | read_range_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | read_range_middle128 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | read_range_past_eof | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | stats | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100 | append_byte | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | append_chunk16000 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 54,528 (16,384) |
| blob | stable | 100 | append_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | builder_stats | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_full_chunk16000 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_full_chunk4096 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_prefix64 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_seek_eof | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_seek_middle128 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_seek_past_eof | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | finish | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | finish_idempotent | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 38,144 (18,432) |
| blob | stable | 100 | read_range_chunk_boundary128 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | read_range_eof | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | read_range_first64 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | read_range_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | read_range_middle128 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | read_range_past_eof | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | stats | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | append_byte | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | append_chunk16000 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 54,528 (16,384) |
| blob | stable | 10,000 | append_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | builder_stats | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | cursor_full_chunk16000 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | cursor_full_chunk4096 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | cursor_prefix64 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | cursor_seek_eof | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | cursor_seek_middle128 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | cursor_seek_past_eof | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | finish | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | finish_idempotent | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 38,144 (18,432) |
| blob | stable | 10,000 | read_range_chunk_boundary128 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | read_range_eof | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | read_range_first64 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | read_range_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | read_range_middle128 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | read_range_past_eof | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | stats | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100,000 | append_byte | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | append_chunk16000 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 152,832 (16,384) |
| blob | stable | 100,000 | append_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | builder_stats | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | cursor_full_chunk16000 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | cursor_full_chunk4096 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | cursor_prefix64 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | cursor_seek_eof | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | cursor_seek_middle128 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | cursor_seek_past_eof | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | finish | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | finish_idempotent | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 136,448 (116,736) |
| blob | stable | 100,000 | read_range_chunk_boundary128 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | read_range_eof | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | read_range_first64 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | read_range_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | read_range_middle128 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | read_range_past_eof | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | stats | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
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
| bloom-filter | retained | 10,000 | capacity | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 40,960 → 40,960 (0) |
| bloom-filter | retained | 10,000 | clear | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 40,960 → 40,960 (0) |
| bloom-filter | retained | 10,000 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 40,960 → 40,960 (0) |
| bloom-filter | retained | 10,000 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 40,960 → 40,960 (0) |
| bloom-filter | retained | 10,000 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 40,960 → 40,960 (0) |
| bloom-filter | retained | 10,000 | contains_miss_batch4096 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 40,960 → 40,960 (0) |
| bloom-filter | retained | 10,000 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 40,960 → 40,960 (0) |
| bloom-filter | retained | 10,000 | extend_duplicates32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 40,960 → 40,960 (0) |
| bloom-filter | retained | 10,000 | extend_new32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 40,960 → 40,960 (0) |
| bloom-filter | retained | 10,000 | info | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 40,960 → 40,960 (0) |
| bloom-filter | retained | 10,000 | insert_after_clear | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 40,960 → 40,960 (0) |
| bloom-filter | retained | 10,000 | insert_duplicate_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 40,960 → 40,960 (0) |
| bloom-filter | retained | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 40,960 → 40,960 (0) |
| bloom-filter | retained | 10,000 | is_empty_cleared | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 40,960 → 40,960 (0) |
| bloom-filter | retained | 10,000 | is_empty_populated | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 40,960 → 40,960 (0) |
| bloom-filter | retained | 10,000 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 40,960 → 41,472 (512) |
| bloom-filter | retained | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,712 → 40,960 (21,248) |
| bloom-filter | retained | 10,000 | with_config | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 40,960 → 41,472 (512) |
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
| bloom-filter | stable | 10,000 | capacity | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 40,960 → 40,960 (0) |
| bloom-filter | stable | 10,000 | clear | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 40,960 → 40,960 (0) |
| bloom-filter | stable | 10,000 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 40,960 → 40,960 (0) |
| bloom-filter | stable | 10,000 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 40,960 → 40,960 (0) |
| bloom-filter | stable | 10,000 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 40,960 → 40,960 (0) |
| bloom-filter | stable | 10,000 | contains_miss_batch4096 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 40,960 → 40,960 (0) |
| bloom-filter | stable | 10,000 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 40,960 → 40,960 (0) |
| bloom-filter | stable | 10,000 | extend_duplicates32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 40,960 → 40,960 (0) |
| bloom-filter | stable | 10,000 | extend_new32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 40,960 → 40,960 (0) |
| bloom-filter | stable | 10,000 | info | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 40,960 → 40,960 (0) |
| bloom-filter | stable | 10,000 | insert_after_clear | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 40,960 → 40,960 (0) |
| bloom-filter | stable | 10,000 | insert_duplicate_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 40,960 → 40,960 (0) |
| bloom-filter | stable | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 40,960 → 40,960 (0) |
| bloom-filter | stable | 10,000 | is_empty_cleared | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 40,960 → 40,960 (0) |
| bloom-filter | stable | 10,000 | is_empty_populated | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 40,960 → 40,960 (0) |
| bloom-filter | stable | 10,000 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 40,960 → 41,472 (512) |
| bloom-filter | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 40,960 (21,248) |
| bloom-filter | stable | 10,000 | with_config | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 40,960 → 41,472 (512) |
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
| cell | retained | 10,000 | edit_each_byte | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 51,968 → 51,968 (0) |
| cell | retained | 10,000 | get | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 51,968 → 51,968 (0) |
| cell | retained | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,200 → 51,968 (32,768) |
| cell | retained | 10,000 | replace_grow | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 51,968 → 51,968 (0) |
| cell | retained | 10,000 | replace_same_size | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 51,968 → 51,968 (0) |
| cell | retained | 10,000 | set_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 51,968 → 19,200 (-32,768) |
| cell | retained | 10,000 | set_grow | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 51,968 → 51,968 (0) |
| cell | retained | 10,000 | set_same_size | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 51,968 → 51,968 (0) |
| cell | retained | 10,000 | set_shrink | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 51,968 → 51,968 (0) |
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
| cell | stable | 10,000 | edit_each_byte | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 51,968 → 51,968 (0) |
| cell | stable | 10,000 | get | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 51,968 → 51,968 (0) |
| cell | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 51,968 (32,768) |
| cell | stable | 10,000 | replace_grow | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 51,968 → 51,968 (0) |
| cell | stable | 10,000 | replace_same_size | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 51,968 → 51,968 (0) |
| cell | stable | 10,000 | set_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 51,968 → 19,200 (-32,768) |
| cell | stable | 10,000 | set_grow | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 51,968 → 51,968 (0) |
| cell | stable | 10,000 | set_same_size | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 51,968 → 51,968 (0) |
| cell | stable | 10,000 | set_shrink | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 51,968 → 51,968 (0) |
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
| map | retained | 10,000 | all_false_first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | all_true_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | any_first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | any_miss_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | clear_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 20,224 (-730,624) |
| map | retained | 10,000 | clear_budget32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 749,312 (-1,536) |
| map | retained | 10,000 | collect_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | copied | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 750,848 → 1,751,296 (1,000,448) |
| map | retained | 10,000 | copy_into_all_bounded1024 | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 751,360 → 1,751,296 (999,936) |
| map | retained | 10,000 | cursor_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | cursor_values_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | extend_existing32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | extend_new32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 753,920 (3,072) |
| map | retained | 10,000 | filter_map_half | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 750,848 → 1,251,584 (500,736) |
| map | retained | 10,000 | filter_map_into_all_bounded1024 | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 751,360 → 1,251,584 (500,224) |
| map | retained | 10,000 | find_first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | find_last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | find_middle | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | find_miss_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | fold | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | for_each | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | from_iter | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 750,848 → 1,747,200 (996,352) |
| map | retained | 10,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | iter_from_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | iter_rev_from_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | iter_rev_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | iter_rev_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | keys_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | keys_range_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | keys_range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | keys_rev_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | keys_rev_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | keys_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | new | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 751,360 (512) |
| map | retained | 10,000 | pop_first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | pop_last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,712 → 750,848 (731,136) |
| map | retained | 10,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | range_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | read_keys_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | read_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | read_page_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | read_page_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | retain_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 445,184 (-305,664) |
| map | retained | 10,000 | retain_budget32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | reverse_cursor_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | reverse_cursor_values_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | reverse_keys_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | reverse_try_next_key_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | reverse_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | reverse_values_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | take_entry_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | take_entry_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | try_extend_new32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 753,920 (3,072) |
| map | retained | 10,000 | try_fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | try_fold_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | try_next_key_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | values_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | values_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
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
| map | stable | 10,000 | all_false_first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | all_true_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | any_first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | any_miss_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | clear_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 20,224 (-730,624) |
| map | stable | 10,000 | clear_budget32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 749,312 (-1,536) |
| map | stable | 10,000 | collect_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | copied | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 750,848 → 1,751,296 (1,000,448) |
| map | stable | 10,000 | copy_into_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 751,360 → 1,751,296 (999,936) |
| map | stable | 10,000 | cursor_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | cursor_values_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | extend_existing32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | extend_new32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 753,920 (3,072) |
| map | stable | 10,000 | filter_map_half | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 750,848 → 1,251,584 (500,736) |
| map | stable | 10,000 | filter_map_into_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 751,360 → 1,251,584 (500,224) |
| map | stable | 10,000 | find_first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | find_last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | find_middle | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | find_miss_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | fold | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | for_each | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | from_iter | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 750,848 → 1,747,200 (996,352) |
| map | stable | 10,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | iter_from_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | iter_rev_from_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | iter_rev_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | iter_rev_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | keys_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | keys_range_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | keys_range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | keys_rev_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | keys_rev_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | keys_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | new | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 751,360 (512) |
| map | stable | 10,000 | pop_first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | pop_last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 750,848 (731,136) |
| map | stable | 10,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | range_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | read_keys_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | read_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | read_page_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | read_page_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | retain_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 445,184 (-305,664) |
| map | stable | 10,000 | retain_budget32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | reverse_cursor_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | reverse_cursor_values_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | reverse_keys_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | reverse_try_next_key_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | reverse_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | reverse_values_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | take_entry_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | take_entry_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | try_extend_new32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 753,920 (3,072) |
| map | stable | 10,000 | try_fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | try_fold_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | try_next_key_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | values_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | values_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 750,848 → 750,848 (0) |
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
| node-store | retained | 10,000 | contains-batch | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | contains-missing | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | retained | 10,000 | contains-single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | edit-batch | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | edit-single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | get-batch | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | get-missing | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | retained | 10,000 | get-single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | ids-full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | ids-try-next | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | insert-batch | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,023,232 (3,072) |
| node-store | retained | 10,000 | insert-single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,021,696 (1,536) |
| node-store | retained | 10,000 | is-empty | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | iter-from-after-last | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | iter-from-middle | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | iter-full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | iter-ids-full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | iter-try-next | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | iter-try-next-id | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | len | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | populate | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 20,224 → 1,020,160 (999,936) |
| node-store | retained | 10,000 | remove-batch | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 960,256 (-59,904) |
| node-store | retained | 10,000 | remove-missing | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | retained | 10,000 | remove-single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,014,528 (-5,632) |
| node-store | retained | 10,000 | scan-after-last | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | scan-after-removed | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | retained | 10,000 | scan-middle | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | scan-pages-256 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | scan-pages-32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | scan-prefix | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | scan-zero | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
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
| node-store | stable | 10,000 | contains-batch | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | contains-missing | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | stable | 10,000 | contains-single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | edit-batch | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | edit-single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | get-batch | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | get-missing | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | stable | 10,000 | get-single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | ids-full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | ids-try-next | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | insert-batch | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,023,232 (3,072) |
| node-store | stable | 10,000 | insert-single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,021,696 (1,536) |
| node-store | stable | 10,000 | is-empty | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | iter-from-after-last | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | iter-from-middle | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | iter-full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | iter-ids-full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | iter-try-next | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | iter-try-next-id | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 20,224 → 1,020,160 (999,936) |
| node-store | stable | 10,000 | remove-batch | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 960,256 (-59,904) |
| node-store | stable | 10,000 | remove-missing | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | stable | 10,000 | remove-single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,014,528 (-5,632) |
| node-store | stable | 10,000 | scan-after-last | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | scan-after-removed | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | stable | 10,000 | scan-middle | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | scan-pages-256 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | scan-pages-32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | scan-prefix | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | scan-zero | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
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
| rtree | retained | 10,000 | insert-batch | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,109,248 (4,096) |
| rtree | retained | 10,000 | insert-duplicate | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | insert-single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | is-empty | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | len | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | populate | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 19,712 → 1,105,152 (1,085,440) |
| rtree | retained | 10,000 | remove-batch | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,102,592 (-2,560) |
| rtree | retained | 10,000 | remove-budget-4096 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | remove-budget-65536 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | remove-missing | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | remove-missing-budget-1 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | remove-single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-boundary | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-page-node-budget | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-pages-budget-1 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-pages-budget-128 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-pages-budget-8 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-pages-result-1 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-pages-result-256 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-point-hit | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-point-miss | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-window | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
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
| rtree | stable | 10,000 | insert-batch | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,109,248 (4,096) |
| rtree | stable | 10,000 | insert-duplicate | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | insert-single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | is-empty | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 19,712 → 1,105,152 (1,085,440) |
| rtree | stable | 10,000 | remove-batch | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,102,592 (-2,560) |
| rtree | stable | 10,000 | remove-budget-4096 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | remove-budget-65536 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | remove-missing | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | remove-missing-budget-1 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | remove-single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-boundary | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-page-node-budget | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-pages-budget-1 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-pages-budget-128 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-pages-budget-8 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-pages-result-1 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-pages-result-256 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-point-hit | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-point-miss | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-window | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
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
| set | retained | 10,000 | all-false-first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | all-true-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | any-first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | any-miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | clear-full-bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 20,480 (-471,040) |
| set | retained | 10,000 | clear-prefix-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 489,472 (-2,048) |
| set | retained | 10,000 | clear-zero | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | contains-hit-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | contains-miss-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | copied-full | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 491,520 → 1,172,224 (680,704) |
| set | retained | 10,000 | copy-into-full-bounded | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 492,032 → 1,172,224 (680,192) |
| set | retained | 10,000 | difference-half-overlap | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,171,712 → 1,512,448 (340,736) |
| set | retained | 10,000 | difference-into-half-overlap-bounded | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,172,224 → 1,512,448 (340,224) |
| set | retained | 10,000 | extend-existing-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | extend-new-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 493,568 (2,048) |
| set | retained | 10,000 | find-first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | find-last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | find-miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | fold-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | for-each-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | from-iter-full | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 491,520 → 1,172,224 (680,704) |
| set | retained | 10,000 | get-hit-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | get-miss-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | insert-existing-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | insert-new-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 493,568 (2,048) |
| set | retained | 10,000 | insert-new-one | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | intersection-half-overlap | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,171,712 → 1,512,448 (340,736) |
| set | retained | 10,000 | intersection-into-half-overlap-bounded | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,172,224 → 1,512,448 (340,224) |
| set | retained | 10,000 | is-empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | iter-from-75pct-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | iter-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | iter-prefix-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | iter-reverse-from-75pct-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | iter-reverse-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | iter-reverse-prefix-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | new-empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 492,032 (512) |
| set | retained | 10,000 | pop-first-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 489,472 (-2,048) |
| set | retained | 10,000 | pop-last-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 490,496 (-1,024) |
| set | retained | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 20,224 → 491,520 (471,296) |
| set | retained | 10,000 | range-empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | range-middle-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | range-reverse-middle-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | read-page-middle-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | read-page-reverse-middle-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | read-page-zero | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | remove-miss-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | remove-present-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 489,472 (-2,048) |
| set | retained | 10,000 | retain-even-full-bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 307,200 (-184,320) |
| set | retained | 10,000 | take-miss-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | take-present-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 489,472 (-2,048) |
| set | retained | 10,000 | try-extend-existing-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | try-extend-new-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 493,568 (2,048) |
| set | retained | 10,000 | try-fold-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | try-next-prefix-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | try-next-reverse-prefix-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | union-half-overlap | 19,202,048 → 20,250,624 (1,048,576) | 65,536 → 65,536 (0) | 1,171,712 → 2,193,408 (1,021,696) |
| set | retained | 10,000 | union-half-overlap-bounded | 19,202,048 → 20,250,624 (1,048,576) | 65,536 → 65,536 (0) | 1,172,224 → 2,193,408 (1,021,184) |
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
| set | stable | 10,000 | all-false-first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | all-true-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | any-first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | any-miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | clear-full-bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 20,480 (-471,040) |
| set | stable | 10,000 | clear-prefix-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 489,472 (-2,048) |
| set | stable | 10,000 | clear-zero | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | contains-hit-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | contains-miss-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | copied-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 491,520 → 1,172,224 (680,704) |
| set | stable | 10,000 | copy-into-full-bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 492,032 → 1,172,224 (680,192) |
| set | stable | 10,000 | difference-half-overlap | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,171,712 → 1,512,448 (340,736) |
| set | stable | 10,000 | difference-into-half-overlap-bounded | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,172,224 → 1,512,448 (340,224) |
| set | stable | 10,000 | extend-existing-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | extend-new-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 493,568 (2,048) |
| set | stable | 10,000 | find-first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | find-last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | find-miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | fold-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | for-each-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | from-iter-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 491,520 → 1,172,224 (680,704) |
| set | stable | 10,000 | get-hit-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | get-miss-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | insert-existing-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | insert-new-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 493,568 (2,048) |
| set | stable | 10,000 | insert-new-one | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | intersection-half-overlap | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,171,712 → 1,512,448 (340,736) |
| set | stable | 10,000 | intersection-into-half-overlap-bounded | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,172,224 → 1,512,448 (340,224) |
| set | stable | 10,000 | is-empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | iter-from-75pct-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | iter-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | iter-prefix-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | iter-reverse-from-75pct-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | iter-reverse-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | iter-reverse-prefix-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | new-empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 492,032 (512) |
| set | stable | 10,000 | pop-first-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 489,472 (-2,048) |
| set | stable | 10,000 | pop-last-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 490,496 (-1,024) |
| set | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 20,224 → 491,520 (471,296) |
| set | stable | 10,000 | range-empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | range-middle-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | range-reverse-middle-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | read-page-middle-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | read-page-reverse-middle-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | read-page-zero | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | remove-miss-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | remove-present-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 489,472 (-2,048) |
| set | stable | 10,000 | retain-even-full-bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 307,200 (-184,320) |
| set | stable | 10,000 | take-miss-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | take-present-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 489,472 (-2,048) |
| set | stable | 10,000 | try-extend-existing-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | try-extend-new-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 493,568 (2,048) |
| set | stable | 10,000 | try-fold-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | try-next-prefix-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | try-next-reverse-prefix-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | union-half-overlap | 18,153,472 → 18,153,472 (0) | 2,424,832 → 3,473,408 (1,048,576) | 1,171,712 → 2,193,408 (1,021,696) |
| set | stable | 10,000 | union-half-overlap-bounded | 18,153,472 → 18,153,472 (0) | 2,424,832 → 3,473,408 (1,048,576) | 1,172,224 → 2,193,408 (1,021,184) |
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

Method names identify the public API exercised by each timed workload. A row can cover collaborating methods; it is not an isolated timing for each method in that row. The mandatory source/catalog check passed with scope **explicit subset/custom configuration**: [coverage.json](coverage.json). The exact authoritative method classifications, case catalog and exclusions are archived in [api-coverage.json](api-coverage.json); the checker is [check-api-coverage.py](check-api-coverage.py). The measured source manifest and worker bytes remain unchanged. This run uses the separately pinned 132653 publication-policy successor: only the checker and inventory classify two new HashMap policy APIs outside ordinary timing; their dedicated timings are pending. The exact old/new hashes and failed publication are retained in the raw orchestration publication_policy_successor receipt.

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
| `Blob::cursor` | blob/cursor_full_chunk16000, blob/cursor_full_chunk4096, blob/cursor_prefix64, blob/cursor_seek_eof, blob/cursor_seek_middle128, blob/cursor_seek_past_eof |
| `Blob::is_empty` | blob/is_empty |
| `Blob::len` | blob/len |
| `Blob::read_range` | blob/read_range_chunk_boundary128, blob/read_range_eof, blob/read_range_first64, blob/read_range_full, blob/read_range_middle128, blob/read_range_past_eof |
| `Blob::stats` | blob/stats |
| `BlobBuilder::append` | blob/append_byte, blob/append_chunk16000, blob/append_empty |
| `BlobBuilder::finish` | blob/finish, blob/finish_idempotent |
| `BlobBuilder::stats` | blob/builder_stats |
| `BlobCursor::position` | blob/cursor_full_chunk16000, blob/cursor_full_chunk4096, blob/cursor_prefix64, blob/cursor_seek_eof, blob/cursor_seek_middle128, blob/cursor_seek_past_eof |
| `BlobCursor::read` | blob/cursor_full_chunk16000, blob/cursor_full_chunk4096, blob/cursor_prefix64, blob/cursor_seek_eof, blob/cursor_seek_middle128 |
| `BlobCursor::seek` | blob/cursor_seek_eof, blob/cursor_seek_middle128, blob/cursor_seek_past_eof |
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
| `Iterator::collect` | map/collect_seek75_page32 |
| `Iterator::next` | map/iter_from_seek75_page32, map/iter_full, map/iter_prefix32, map/iter_rev_from_seek75_page32, map/iter_rev_full, map/iter_rev_prefix32, map/keys_full, map/keys_prefix32, map/keys_rev_full, map/keys_rev_prefix32, map/values_full, map/values_prefix32 |
| `Iterator::take` | set/iter-prefix-32 |
| `Iterator::try_fold` | append-log/iter_try_fold_full, deque/iter_try_fold_full, history-ring/iter_try_fold_full, map/try_fold_full, map/try_fold_prefix32, set/try-fold-full |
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
| `SequenceIter::next` | append-log/iter_all_false, append-log/iter_all_true, append-log/iter_any_hit, append-log/iter_any_miss, append-log/iter_find_middle, append-log/iter_find_miss, append-log/iter_from_end, append-log/iter_from_middle32, append-log/iter_full, append-log/iter_prefix32, append-log/iter_try_fold_full, deque/iter_all_false, deque/iter_all_true, deque/iter_any_hit, deque/iter_any_miss, deque/iter_find_middle, deque/iter_find_miss, deque/iter_from_end, deque/iter_from_middle32, deque/iter_full, deque/iter_prefix32, deque/iter_try_fold_full, history-ring/iter_all_false, history-ring/iter_all_true, history-ring/iter_any_hit, history-ring/iter_any_miss, history-ring/iter_find_middle, history-ring/iter_find_miss, history-ring/iter_from_end, history-ring/iter_from_middle32, history-ring/iter_full, history-ring/iter_prefix32, history-ring/iter_try_fold_full |
| `SequenceIter::read_page` | append-log/iter_read_page32, deque/iter_read_page32, history-ring/iter_read_page32 |
| `SequenceIter::remaining` | append-log/iter_read_page32, append-log/iter_remaining, deque/iter_read_page32, deque/iter_remaining, history-ring/iter_read_page32, history-ring/iter_remaining |
| `SequenceIter::size_hint` | append-log/iter_size_hint, deque/iter_size_hint, history-ring/iter_size_hint |
| `SequenceIter::try_next` | append-log/iter_try_next32, deque/iter_try_next32, history-ring/iter_try_next32 |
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
| HashMap::expected_len, HashMap::set_expected_len | configuration_policy | The ordinary matrix retains its exact timed catalog. These two APIs currently have native correctness evidence only; their dedicated policy timings are pending, not inferred from population or insertion costs. |
| Collection::bind | capability_projection | Zero-storage capability projection; used when binding newly built output handles, not reported as a standalone storage operation. |

## Provenance and reproduction

- Run `bash bench/run.sh` from the repository root. The command builds, runs, verifies and renders the configured matrix.
- Runner: `ce03990df38bb87586fa003e54721f078957ac32d97a2917ade2cd578191182a`.
- PocketIC: `pocket-ic-server 16.0.0`; SHA-256 `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
- Toolchain: `rustc 1.101.0-nightly (7df81381d 2026-10-14) binary: rustc commit-hash: 7df81381d027710708209f36b98d11b1c88f8d2e commit-date: 2026-10-14 host: x86_64-unknown-linux-gnu release: 1.101.0-nightly LLVM version: 23.1.3`.
- Archived raw-file SHA-256: `73f6fd6d2e5cea299d44f5606f555ae2befba093145b5219b15c403d83a192b0` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [append-log-retained](artifacts/append-log-retained.wasm) | 1,032,323 | `7ad1caed79c8cb01d4dd4e2b187e73b2abee8e293bbc53f3bb32a107cf4310d6` |
| [append-log-stable](artifacts/append-log-stable.wasm) | 1,032,368 | `c14345605afe653d301276f57e0ead9c839d529308ad4690851e5242aa45e9f2` |
| [blob-retained](artifacts/blob-retained.wasm) | 983,641 | `a8d824edf59bfd336f540733ef4850fc5444832a5ff08036bb4508449e06ade8` |
| [blob-stable](artifacts/blob-stable.wasm) | 983,665 | `4d8d669c84752fc1e474d239755f87400da9ef2929ba69fbd285a902fff8e3b1` |
| [bloom-filter-retained](artifacts/bloom-filter-retained.wasm) | 1,026,848 | `9beb9cec55ee10a75dcb78dec038e0eba283f3f9a06b898e7dceb0533e4dfe88` |
| [bloom-filter-stable](artifacts/bloom-filter-stable.wasm) | 1,026,901 | `511f017667db424a15651c05b86383efcb585cc24fb7049cb8b7b10ca7c6346b` |
| [cell-retained](artifacts/cell-retained.wasm) | 982,743 | `51b33297c5e9adba14265ec47249e31a454f067710429556d4e82d4269524a3c` |
| [cell-stable](artifacts/cell-stable.wasm) | 982,788 | `4a8b4c71e2f628551785b4c839be71def373061d0ecff89689a65b5e692cb1f3` |
| [deque-retained](artifacts/deque-retained.wasm) | 1,031,882 | `a4ce48b44ce84b7370bca3a5703f70deea5718b679d0cc16a15ab5504f210146` |
| [deque-stable](artifacts/deque-stable.wasm) | 1,031,927 | `82fe3b851318cd0f0ba57c27cef4efc46e00b7a07e021783b5409b81e548b4a4` |
| [hash-map-retained](artifacts/hash-map-retained.wasm) | 1,096,579 | `fa9e5d41d70942f7893a7cdb581e35b86152da2338a2858413e2fec565adf51c` |
| [hash-map-stable](artifacts/hash-map-stable.wasm) | 1,096,632 | `eddf5281d6824bc761a1cbea714c23f86fc66858bc634d061dc8395aea97fdba` |
| [hash-set-retained](artifacts/hash-set-retained.wasm) | 1,076,984 | `59a2377933ba0f429018f894e7dac21f4aff0fb2f3ce5f47712a7235321f1658` |
| [hash-set-stable](artifacts/hash-set-stable.wasm) | 1,077,037 | `8e8bf9a0f486aa6df6a4278c57bff579d349e3f6c06c965740af94b9fe3b334d` |
| [history-ring-retained](artifacts/history-ring-retained.wasm) | 1,028,585 | `9c35fba7f603294fcc48defbfffac02632e12ba8321a410ae1f39b23ecc0f864` |
| [history-ring-stable](artifacts/history-ring-stable.wasm) | 1,028,630 | `f231d6ee892208599af25b2431c2df5a3ae20aab2f4410a62f4faa45605a8f01` |
| [map-retained](artifacts/map-retained.wasm) | 1,261,409 | `3c1079cd9bc6fb75517dea56c00e4eacee8f8f157876aac355a3a6aec04b5188` |
| [map-stable](artifacts/map-stable.wasm) | 1,260,401 | `dc20a96812431f5c9acd71abac9b17d6b6f7ae31d0b6a03c68895d703ac8aa52` |
| [node-store-retained](artifacts/node-store-retained.wasm) | 1,092,985 | `68583b1e7332e0357a44a5c9a690404daa91164daf29495ea3cdeda8bc037416` |
| [node-store-stable](artifacts/node-store-stable.wasm) | 1,093,040 | `39714b71b27924b6290d3740ab9bf1a86f55c6c5b5d6a867033c03c60c623b76` |
| [radix-map-retained](artifacts/radix-map-retained.wasm) | 1,080,706 | `a5c88acaaad4a84b656d6263ec93bb6d9f632d5215a1555117ed45db369e1cd8` |
| [radix-map-stable](artifacts/radix-map-stable.wasm) | 1,080,759 | `e793b16547cbbb0d4fe759c946c68246f18432cc8864b6e0590007b353ebee6b` |
| [rtree-retained](artifacts/rtree-retained.wasm) | 1,011,333 | `30bb1380b3ff4c210e2eb4b58ace536887ed76af76044043fea7eee9ff409155` |
| [rtree-stable](artifacts/rtree-stable.wasm) | 1,011,357 | `152a2215c6f686f6869dde69b363ed31de98e0ed6fe41dd16f63cd5a6b8cb52b` |
| [set-retained](artifacts/set-retained.wasm) | 1,185,389 | `eb03f2806830f7de06ccac5dd2ecdb60126f31a7fe74e0e170505b3f3a2aa208` |
| [set-stable](artifacts/set-stable.wasm) | 1,185,461 | `7648f35d54a7606c2e336903601fc9cc5c37ef8ab71c14c22eded323d2506ae1` |
