# cdk-rsx collection API benchmark — 2026-10-18 01:00:06 UTC

Full default matrix: 3,072 cases, 9,216 verified samples, 32,298 measured canister messages; 3 trial(s) per case. Sizes: 100, 10,000, 100,000. Placements: retained, stable.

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
| append-log | retained | 100 | append_batch32 | 32 / entry | 1 | 323,668 | 238,152 | 10,114.62 | 7,442.25 |
| append-log | retained | 100 | append_single | 1 / entry | 1 | 178,822 | 93,306 | 178,822 | 93,306 |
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
| append-log | retained | 100 | populate | 100 / entry | 1 | 657,680 | 572,284 | 6,576.80 | 5,722.84 |
| append-log | retained | 100 | prune_before_budget256 | 100 / entry | 1 | 216,086 | 130,570 | 2,160.86 | 1,305.70 |
| append-log | retained | 100 | prune_before_budget32 | 32 / entry | 1 | 188,308 | 102,792 | 5,884.62 | 3,212.25 |
| append-log | retained | 100 | prune_before_noop | 1 / call | 1 | 95,177 | 9,661 | 95,177 | 9,661 |
| append-log | retained | 100 | prune_before_single | 1 / entry | 1 | 178,448 | 92,932 | 178,448 | 92,932 |
| append-log | retained | 100 | read_page_end | 1 / call | 1 | 92,982 | 8,630 | 92,982 | 8,630 |
| append-log | retained | 100 | read_page_middle32 | 32 / entry | 1 | 99,759 | 15,407 | 3,117.47 | 481.47 |
| append-log | retained | 100 | read_page_tail32 | 8 / entry | 1 | 96,523 | 12,171 | 12,065.38 | 1,521.38 |
| append-log | retained | 10,000 | append_batch32 | 32 / entry | 1 | 484,955 | 399,439 | 15,154.84 | 12,482.47 |
| append-log | retained | 10,000 | append_single | 1 / entry | 1 | 348,684 | 263,168 | 348,684 | 263,168 |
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
| append-log | retained | 10,000 | populate | 10,000 / entry | 20 | 52,613,657 | 50,905,859 | 5,261.37 | 5,090.59 |
| append-log | retained | 10,000 | prune_before_budget256 | 256 / entry | 1 | 270,375 | 184,859 | 1,056.15 | 722.11 |
| append-log | retained | 10,000 | prune_before_budget32 | 32 / entry | 1 | 191,268 | 105,752 | 5,977.12 | 3,304.75 |
| append-log | retained | 10,000 | prune_before_noop | 1 / call | 1 | 95,177 | 9,661 | 95,177 | 9,661 |
| append-log | retained | 10,000 | prune_before_single | 1 / entry | 1 | 178,448 | 92,932 | 178,448 | 92,932 |
| append-log | retained | 10,000 | read_page_end | 1 / call | 1 | 92,978 | 8,639 | 92,978 | 8,639 |
| append-log | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 180,107 | 95,869 | 5,628.34 | 2,995.91 |
| append-log | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 176,519 | 92,180 | 22,064.88 | 11,522.50 |
| append-log | retained | 100,000 | append_batch32 | 32 / entry | 1 | 645,355 | 559,839 | 20,167.34 | 17,494.97 |
| append-log | retained | 100,000 | append_single | 1 / entry | 1 | 338,822 | 253,306 | 338,822 | 253,306 |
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
| append-log | retained | 100,000 | populate | 100,000 / entry | 196 | 556,243,333 | 539,507,247 | 5,562.43 | 5,395.07 |
| append-log | retained | 100,000 | prune_before_budget256 | 256 / entry | 1 | 353,751 | 268,235 | 1,381.84 | 1,047.79 |
| append-log | retained | 100,000 | prune_before_budget32 | 32 / entry | 1 | 271,690 | 186,174 | 8,490.31 | 5,817.94 |
| append-log | retained | 100,000 | prune_before_noop | 1 / call | 1 | 95,177 | 9,661 | 95,177 | 9,661 |
| append-log | retained | 100,000 | prune_before_single | 1 / entry | 1 | 178,448 | 92,932 | 178,448 | 92,932 |
| append-log | retained | 100,000 | read_page_end | 1 / call | 1 | 92,978 | 8,639 | 92,978 | 8,639 |
| append-log | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 260,027 | 175,789 | 8,125.84 | 5,493.41 |
| append-log | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 176,519 | 92,180 | 22,064.88 | 11,522.50 |
| append-log | stable | 100 | append_batch32 | 32 / entry | 1 | 478,796 | 392,944 | 14,962.38 | 12,279.50 |
| append-log | stable | 100 | append_single | 1 / entry | 1 | 339,585 | 253,847 | 339,585 | 253,847 |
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
| append-log | stable | 100 | populate | 100 / entry | 1 | 793,320 | 707,588 | 7,933.20 | 7,075.88 |
| append-log | stable | 100 | prune_before_budget256 | 100 / entry | 1 | 373,365 | 287,627 | 3,733.65 | 2,876.27 |
| append-log | stable | 100 | prune_before_budget32 | 32 / entry | 1 | 348,129 | 262,391 | 10,879.03 | 8,199.72 |
| append-log | stable | 100 | prune_before_noop | 1 / call | 1 | 96,121 | 10,383 | 96,121 | 10,383 |
| append-log | stable | 100 | prune_before_single | 1 / entry | 1 | 339,211 | 253,473 | 339,211 | 253,473 |
| append-log | stable | 100 | read_page_end | 1 / call | 1 | 93,984 | 9,296 | 93,984 | 9,296 |
| append-log | stable | 100 | read_page_middle32 | 32 / entry | 1 | 182,463 | 97,775 | 5,701.97 | 3,055.47 |
| append-log | stable | 100 | read_page_tail32 | 8 / entry | 1 | 177,367 | 92,692 | 22,170.88 | 11,586.50 |
| append-log | stable | 10,000 | append_batch32 | 32 / entry | 1 | 639,856 | 554,004 | 19,995.50 | 17,312.62 |
| append-log | stable | 10,000 | append_single | 1 / entry | 1 | 508,474 | 422,622 | 508,474 | 422,622 |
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
| append-log | stable | 10,000 | populate | 10,000 / entry | 20 | 52,726,733 | 51,011,875 | 5,272.67 | 5,101.19 |
| append-log | stable | 10,000 | prune_before_budget256 | 256 / entry | 1 | 423,257 | 337,405 | 1,653.35 | 1,317.99 |
| append-log | stable | 10,000 | prune_before_budget32 | 32 / entry | 1 | 350,814 | 264,962 | 10,962.94 | 8,280.06 |
| append-log | stable | 10,000 | prune_before_noop | 1 / call | 1 | 96,346 | 10,494 | 96,346 | 10,494 |
| append-log | stable | 10,000 | prune_before_single | 1 / entry | 1 | 339,436 | 253,584 | 339,436 | 253,584 |
| append-log | stable | 10,000 | read_page_end | 1 / call | 1 | 93,980 | 9,305 | 93,980 | 9,305 |
| append-log | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 262,083 | 177,509 | 8,190.09 | 5,547.16 |
| append-log | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 177,478 | 92,917 | 22,184.75 | 11,614.62 |
| append-log | stable | 100,000 | append_batch32 | 32 / entry | 1 | 640,168 | 554,316 | 20,005.25 | 17,322.38 |
| append-log | stable | 100,000 | append_single | 1 / entry | 1 | 419,810 | 333,958 | 419,810 | 333,958 |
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
| append-log | stable | 100,000 | populate | 100,000 / entry | 196 | 565,413,978 | 548,608,176 | 5,654.14 | 5,486.08 |
| append-log | stable | 100,000 | prune_before_budget256 | 256 / entry | 1 | 505,929 | 420,077 | 1,976.29 | 1,640.93 |
| append-log | stable | 100,000 | prune_before_budget32 | 32 / entry | 1 | 431,148 | 345,296 | 13,473.38 | 10,790.50 |
| append-log | stable | 100,000 | prune_before_noop | 1 / call | 1 | 96,346 | 10,494 | 96,346 | 10,494 |
| append-log | stable | 100,000 | prune_before_single | 1 / entry | 1 | 339,436 | 253,584 | 339,436 | 253,584 |
| append-log | stable | 100,000 | read_page_end | 1 / call | 1 | 93,980 | 9,305 | 93,980 | 9,305 |
| append-log | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 261,884 | 177,310 | 8,183.88 | 5,540.94 |
| append-log | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 177,478 | 92,917 | 22,184.75 | 11,614.62 |
| blob | retained | 100 | append_byte | 1 / byte | 1 | 182,533 | 97,130 | 182,533 | 97,130 |
| blob | retained | 100 | append_chunk16000 | 16,000 / byte | 1 | 391,069 | 305,401 | 24.44 | 19.09 |
| blob | retained | 100 | append_empty | 1 / call | 1 | 93,489 | 8,449 | 93,489 | 8,449 |
| blob | retained | 100 | builder_stats | 1 / call | 1 | 92,577 | 8,544 | 92,577 | 8,544 |
| blob | retained | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 117,128 | 32,614 | 1,171.28 | 326.14 |
| blob | retained | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 105,224 | 20,710 | 1,052.24 | 207.10 |
| blob | retained | 100 | cursor_prefix64 | 64 / byte | 1 | 100,972 | 16,576 | 1,577.69 | 259 |
| blob | retained | 100 | cursor_seek_eof | 1 / call | 1 | 94,607 | 10,319 | 94,607 | 10,319 |
| blob | retained | 100 | cursor_seek_middle128 | 50 / byte | 1 | 101,692 | 17,285 | 2,033.84 | 345.70 |
| blob | retained | 100 | cursor_seek_past_eof | 1 / call | 1 | 93,446 | 9,158 | 93,446 | 9,158 |
| blob | retained | 100 | finish | 1 / call | 1 | 174,913 | 89,873 | 174,913 | 89,873 |
| blob | retained | 100 | finish_idempotent | 1 / call | 1 | 93,453 | 8,413 | 93,453 | 8,413 |
| blob | retained | 100 | is_empty | 1 / call | 1 | 93,339 | 9,062 | 93,339 | 9,062 |
| blob | retained | 100 | len | 1 / call | 1 | 93,347 | 9,070 | 93,347 | 9,070 |
| blob | retained | 100 | populate | 100 / byte | 1 | 380,038 | 294,525 | 3,800.38 | 2,945.25 |
| blob | retained | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 100,464 | 16,068 | 6,279 | 1,004.25 |
| blob | retained | 100 | read_range_eof | 1 / call | 1 | 93,744 | 9,467 | 93,744 | 9,467 |
| blob | retained | 100 | read_range_first64 | 64 / byte | 1 | 100,923 | 16,527 | 1,576.92 | 258.23 |
| blob | retained | 100 | read_range_full | 100 / byte | 1 | 101,379 | 16,983 | 1,013.79 | 169.83 |
| blob | retained | 100 | read_range_middle128 | 50 / byte | 1 | 100,842 | 16,446 | 2,016.84 | 328.92 |
| blob | retained | 100 | read_range_past_eof | 1 / call | 1 | 94,424 | 10,136 | 94,424 | 10,136 |
| blob | retained | 100 | stats | 1 / call | 1 | 93,272 | 8,995 | 93,272 | 8,995 |
| blob | retained | 10,000 | append_byte | 1 / byte | 1 | 343,012 | 257,361 | 343,012 | 257,361 |
| blob | retained | 10,000 | append_chunk16000 | 16,000 / byte | 1 | 391,052 | 305,401 | 24.44 | 19.09 |
| blob | retained | 10,000 | append_empty | 1 / call | 1 | 93,985 | 8,691 | 93,985 | 8,691 |
| blob | retained | 10,000 | builder_stats | 1 / call | 1 | 93,053 | 8,776 | 93,053 | 8,776 |
| blob | retained | 10,000 | cursor_full_chunk16000 | 10,000 / byte | 1 | 296,358 | 211,708 | 29.64 | 21.17 |
| blob | retained | 10,000 | cursor_full_chunk4096 | 10,000 / byte | 1 | 293,644 | 208,994 | 29.36 | 20.90 |
| blob | retained | 10,000 | cursor_prefix64 | 64 / byte | 1 | 101,496 | 16,846 | 1,585.88 | 263.22 |
| blob | retained | 10,000 | cursor_seek_eof | 1 / call | 1 | 94,585 | 10,308 | 94,585 | 10,308 |
| blob | retained | 10,000 | cursor_seek_middle128 | 128 / byte | 1 | 102,966 | 18,316 | 804.42 | 143.09 |
| blob | retained | 10,000 | cursor_seek_past_eof | 1 / call | 1 | 93,424 | 9,147 | 93,424 | 9,147 |
| blob | retained | 10,000 | finish | 1 / call | 1 | 175,409 | 90,115 | 175,409 | 90,115 |
| blob | retained | 10,000 | finish_idempotent | 1 / call | 1 | 93,453 | 8,413 | 93,453 | 8,413 |
| blob | retained | 10,000 | is_empty | 1 / call | 1 | 93,328 | 9,051 | 93,328 | 9,051 |
| blob | retained | 10,000 | len | 1 / call | 1 | 93,336 | 9,059 | 93,336 | 9,059 |
| blob | retained | 10,000 | populate | 10,000 / byte | 1 | 390,072 | 304,294 | 39.01 | 30.43 |
| blob | retained | 10,000 | read_range_chunk_boundary128 | 16 / byte | 1 | 180,988 | 96,338 | 11,311.75 | 6,021.12 |
| blob | retained | 10,000 | read_range_eof | 1 / call | 1 | 93,733 | 9,456 | 93,733 | 9,456 |
| blob | retained | 10,000 | read_range_first64 | 64 / byte | 1 | 101,447 | 16,797 | 1,585.11 | 262.45 |
| blob | retained | 10,000 | read_range_full | 10,000 / byte | 1 | 295,277 | 210,627 | 29.53 | 21.06 |
| blob | retained | 10,000 | read_range_middle128 | 128 / byte | 1 | 102,164 | 17,514 | 798.16 | 136.83 |
| blob | retained | 10,000 | read_range_past_eof | 1 / call | 1 | 94,393 | 10,116 | 94,393 | 10,116 |
| blob | retained | 10,000 | stats | 1 / call | 1 | 93,261 | 8,984 | 93,261 | 8,984 |
| blob | retained | 100,000 | append_byte | 1 / byte | 1 | 343,048 | 257,381 | 343,048 | 257,381 |
| blob | retained | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 391,088 | 305,421 | 24.44 | 19.09 |
| blob | retained | 100,000 | append_empty | 1 / call | 1 | 93,985 | 8,691 | 93,985 | 8,691 |
| blob | retained | 100,000 | builder_stats | 1 / call | 1 | 93,049 | 8,785 | 93,049 | 8,785 |
| blob | retained | 100,000 | cursor_full_chunk16000 | 100,000 / byte | 1 | 1,332,035 | 1,247,374 | 13.32 | 12.47 |
| blob | retained | 100,000 | cursor_full_chunk4096 | 100,000 / byte | 1 | 1,463,896 | 1,379,128 | 14.64 | 13.79 |
| blob | retained | 100,000 | cursor_prefix64 | 64 / byte | 1 | 101,498 | 16,837 | 1,585.91 | 263.08 |
| blob | retained | 100,000 | cursor_seek_eof | 1 / call | 1 | 94,601 | 10,314 | 94,601 | 10,314 |
| blob | retained | 100,000 | cursor_seek_middle128 | 128 / byte | 1 | 182,757 | 98,096 | 1,427.79 | 766.38 |
| blob | retained | 100,000 | cursor_seek_past_eof | 1 / call | 1 | 93,435 | 9,148 | 93,435 | 9,148 |
| blob | retained | 100,000 | finish | 1 / call | 1 | 175,409 | 90,115 | 175,409 | 90,115 |
| blob | retained | 100,000 | finish_idempotent | 1 / call | 1 | 93,949 | 8,655 | 93,949 | 8,655 |
| blob | retained | 100,000 | is_empty | 1 / call | 1 | 93,326 | 9,039 | 93,326 | 9,039 |
| blob | retained | 100,000 | len | 1 / call | 1 | 93,334 | 9,047 | 93,334 | 9,047 |
| blob | retained | 100,000 | populate | 100,000 / byte | 7 | 3,185,277 | 2,584,869 | 31.85 | 25.85 |
| blob | retained | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 188,299 | 103,638 | 1,471.09 | 809.67 |
| blob | retained | 100,000 | read_range_eof | 1 / call | 1 | 93,745 | 9,458 | 93,745 | 9,458 |
| blob | retained | 100,000 | read_range_first64 | 64 / byte | 1 | 101,449 | 16,788 | 1,585.14 | 262.31 |
| blob | retained | 100,000 | read_range_full | 100,000 / byte | 1 | 1,780,152 | 1,695,491 | 17.80 | 16.95 |
| blob | retained | 100,000 | read_range_middle128 | 128 / byte | 1 | 182,199 | 97,538 | 1,423.43 | 762.02 |
| blob | retained | 100,000 | read_range_past_eof | 1 / call | 1 | 94,426 | 10,139 | 94,426 | 10,139 |
| blob | retained | 100,000 | stats | 1 / call | 1 | 93,259 | 8,972 | 93,259 | 8,972 |
| blob | stable | 100 | append_byte | 1 / byte | 1 | 343,006 | 257,381 | 343,006 | 257,381 |
| blob | stable | 100 | append_chunk16000 | 16,000 / byte | 1 | 550,945 | 464,941 | 34.43 | 29.06 |
| blob | stable | 100 | append_empty | 1 / call | 1 | 94,460 | 9,198 | 94,460 | 9,198 |
| blob | stable | 100 | builder_stats | 1 / call | 1 | 93,381 | 9,126 | 93,381 | 9,126 |
| blob | stable | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 197,543 | 112,782 | 1,975.43 | 1,127.82 |
| blob | stable | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 185,639 | 100,878 | 1,856.39 | 1,008.78 |
| blob | stable | 100 | cursor_prefix64 | 64 / byte | 1 | 181,387 | 96,744 | 2,834.17 | 1,511.62 |
| blob | stable | 100 | cursor_seek_eof | 1 / call | 1 | 95,700 | 11,076 | 95,700 | 11,076 |
| blob | stable | 100 | cursor_seek_middle128 | 50 / byte | 1 | 182,307 | 97,564 | 3,646.14 | 1,951.28 |
| blob | stable | 100 | cursor_seek_past_eof | 1 / call | 1 | 94,539 | 9,915 | 94,539 | 9,915 |
| blob | stable | 100 | finish | 1 / call | 1 | 175,884 | 90,622 | 175,884 | 90,622 |
| blob | stable | 100 | finish_idempotent | 1 / call | 1 | 94,649 | 9,273 | 94,649 | 9,273 |
| blob | stable | 100 | is_empty | 1 / call | 1 | 94,232 | 9,708 | 94,232 | 9,708 |
| blob | stable | 100 | len | 1 / call | 1 | 94,240 | 9,716 | 94,240 | 9,716 |
| blob | stable | 100 | populate | 100 / byte | 1 | 374,258 | 288,409 | 3,742.58 | 2,884.09 |
| blob | stable | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 180,894 | 96,251 | 11,305.88 | 6,015.69 |
| blob | stable | 100 | read_range_eof | 1 / call | 1 | 94,637 | 10,113 | 94,637 | 10,113 |
| blob | stable | 100 | read_range_first64 | 64 / byte | 1 | 181,338 | 96,695 | 2,833.41 | 1,510.86 |
| blob | stable | 100 | read_range_full | 100 / byte | 1 | 181,794 | 97,151 | 1,817.94 | 971.51 |
| blob | stable | 100 | read_range_middle128 | 50 / byte | 1 | 181,272 | 96,629 | 3,625.44 | 1,932.58 |
| blob | stable | 100 | read_range_past_eof | 1 / call | 1 | 95,517 | 10,893 | 95,517 | 10,893 |
| blob | stable | 100 | stats | 1 / call | 1 | 94,165 | 9,641 | 94,165 | 9,641 |
| blob | stable | 10,000 | append_byte | 1 / byte | 1 | 343,710 | 257,723 | 343,710 | 257,723 |
| blob | stable | 10,000 | append_chunk16000 | 16,000 / byte | 1 | 550,928 | 464,941 | 34.43 | 29.06 |
| blob | stable | 10,000 | append_empty | 1 / call | 1 | 95,181 | 9,551 | 95,181 | 9,551 |
| blob | stable | 10,000 | builder_stats | 1 / call | 1 | 94,082 | 9,469 | 94,082 | 9,469 |
| blob | stable | 10,000 | cursor_full_chunk16000 | 10,000 / byte | 1 | 296,762 | 211,876 | 29.68 | 21.19 |
| blob | stable | 10,000 | cursor_full_chunk4096 | 10,000 / byte | 1 | 293,574 | 208,688 | 29.36 | 20.87 |
| blob | stable | 10,000 | cursor_prefix64 | 64 / byte | 1 | 181,900 | 97,014 | 2,842.19 | 1,515.84 |
| blob | stable | 10,000 | cursor_seek_eof | 1 / call | 1 | 95,692 | 11,065 | 95,692 | 11,065 |
| blob | stable | 10,000 | cursor_seek_middle128 | 128 / byte | 1 | 183,595 | 98,595 | 1,434.34 | 770.27 |
| blob | stable | 10,000 | cursor_seek_past_eof | 1 / call | 1 | 94,531 | 9,904 | 94,531 | 9,904 |
| blob | stable | 10,000 | finish | 1 / call | 1 | 176,605 | 90,975 | 176,605 | 90,975 |
| blob | stable | 10,000 | finish_idempotent | 1 / call | 1 | 94,649 | 9,273 | 94,649 | 9,273 |
| blob | stable | 10,000 | is_empty | 1 / call | 1 | 94,210 | 9,697 | 94,210 | 9,697 |
| blob | stable | 10,000 | len | 1 / call | 1 | 94,218 | 9,705 | 94,218 | 9,705 |
| blob | stable | 10,000 | populate | 10,000 / byte | 1 | 384,292 | 298,178 | 38.43 | 29.82 |
| blob | stable | 10,000 | read_range_chunk_boundary128 | 16 / byte | 1 | 181,407 | 96,521 | 11,337.94 | 6,032.56 |
| blob | stable | 10,000 | read_range_eof | 1 / call | 1 | 94,615 | 10,102 | 94,615 | 10,102 |
| blob | stable | 10,000 | read_range_first64 | 64 / byte | 1 | 181,851 | 96,965 | 2,841.42 | 1,515.08 |
| blob | stable | 10,000 | read_range_full | 10,000 / byte | 1 | 295,681 | 210,795 | 29.57 | 21.08 |
| blob | stable | 10,000 | read_range_middle128 | 128 / byte | 1 | 182,583 | 97,697 | 1,426.43 | 763.26 |
| blob | stable | 10,000 | read_range_past_eof | 1 / call | 1 | 95,481 | 10,882 | 95,481 | 10,882 |
| blob | stable | 10,000 | stats | 1 / call | 1 | 94,143 | 9,630 | 94,143 | 9,630 |
| blob | stable | 100,000 | append_byte | 1 / byte | 1 | 423,746 | 337,743 | 423,746 | 337,743 |
| blob | stable | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 714,138 | 628,135 | 44.63 | 39.26 |
| blob | stable | 100,000 | append_empty | 1 / call | 1 | 95,181 | 9,551 | 95,181 | 9,551 |
| blob | stable | 100,000 | builder_stats | 1 / call | 1 | 94,078 | 9,478 | 94,078 | 9,478 |
| blob | stable | 100,000 | cursor_full_chunk16000 | 100,000 / byte | 1 | 1,410,252 | 1,325,268 | 14.10 | 13.25 |
| blob | stable | 100,000 | cursor_full_chunk4096 | 100,000 / byte | 1 | 1,536,425 | 1,451,334 | 15.36 | 14.51 |
| blob | stable | 100,000 | cursor_prefix64 | 64 / byte | 1 | 182,109 | 97,125 | 2,845.45 | 1,517.58 |
| blob | stable | 100,000 | cursor_seek_eof | 1 / call | 1 | 95,465 | 10,947 | 95,465 | 10,947 |
| blob | stable | 100,000 | cursor_seek_middle128 | 128 / byte | 1 | 263,147 | 178,255 | 2,055.84 | 1,392.62 |
| blob | stable | 100,000 | cursor_seek_past_eof | 1 / call | 1 | 94,299 | 9,781 | 94,299 | 9,781 |
| blob | stable | 100,000 | finish | 1 / call | 1 | 176,605 | 90,975 | 176,605 | 90,975 |
| blob | stable | 100,000 | finish_idempotent | 1 / call | 1 | 95,145 | 9,515 | 95,145 | 9,515 |
| blob | stable | 100,000 | is_empty | 1 / call | 1 | 94,314 | 9,805 | 94,314 | 9,805 |
| blob | stable | 100,000 | len | 1 / call | 1 | 94,322 | 9,813 | 94,322 | 9,813 |
| blob | stable | 100,000 | populate | 100,000 / byte | 7 | 3,966,913 | 3,364,062 | 39.67 | 33.64 |
| blob | stable | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 188,543 | 103,546 | 1,472.99 | 808.95 |
| blob | stable | 100,000 | read_range_eof | 1 / call | 1 | 94,828 | 10,224 | 94,828 | 10,224 |
| blob | stable | 100,000 | read_range_first64 | 64 / byte | 1 | 182,054 | 97,076 | 2,844.59 | 1,516.81 |
| blob | stable | 100,000 | read_range_full | 100,000 / byte | 1 | 1,858,369 | 1,773,385 | 18.58 | 17.73 |
| blob | stable | 100,000 | read_range_middle128 | 128 / byte | 1 | 262,842 | 177,845 | 2,053.45 | 1,389.41 |
| blob | stable | 100,000 | read_range_past_eof | 1 / call | 1 | 95,290 | 10,772 | 95,290 | 10,772 |
| blob | stable | 100,000 | stats | 1 / call | 1 | 94,247 | 9,738 | 94,247 | 9,738 |
| bloom-filter | retained | 100 | capacity | 1 / calls | 1 | 93,261 | 8,909 | 93,261 | 8,909 |
| bloom-filter | retained | 100 | clear | 1 / calls | 1 | 175,516 | 90,133 | 175,516 | 90,133 |
| bloom-filter | retained | 100 | contains_hit_batch32 | 32 / queries | 1 | 182,022 | 97,317 | 5,688.19 | 3,041.16 |
| bloom-filter | retained | 100 | contains_hit_single | 1 / queries | 1 | 96,579 | 12,108 | 96,579 | 12,108 |
| bloom-filter | retained | 100 | contains_miss_batch32 | 32 / absent queries | 1 | 169,482 | 84,777 | 5,296.31 | 2,649.28 |
| bloom-filter | retained | 100 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 9,471,365 | 9,386,640 | 2,312.34 | 2,291.66 |
| bloom-filter | retained | 100 | contains_miss_single | 1 / absent queries | 1 | 96,195 | 11,724 | 96,195 | 11,724 |
| bloom-filter | retained | 100 | extend_duplicates32 | 32 / insertions | 1 | 175,293 | 89,671 | 5,477.91 | 2,802.22 |
| bloom-filter | retained | 100 | extend_new32 | 32 / insertions | 1 | 316,829 | 231,207 | 9,900.91 | 7,225.22 |
| bloom-filter | retained | 100 | info | 1 / calls | 1 | 93,309 | 8,957 | 93,309 | 8,957 |
| bloom-filter | retained | 100 | insert_after_clear | 1 / insertions | 1 | 180,085 | 94,329 | 180,085 | 94,329 |
| bloom-filter | retained | 100 | insert_duplicate_single | 1 / insertions | 1 | 98,161 | 12,394 | 98,161 | 12,394 |
| bloom-filter | retained | 100 | insert_new_single | 1 / insertions | 1 | 180,084 | 94,317 | 180,084 | 94,317 |
| bloom-filter | retained | 100 | is_empty_cleared | 1 / calls | 1 | 93,376 | 9,024 | 93,376 | 9,024 |
| bloom-filter | retained | 100 | is_empty_populated | 1 / calls | 1 | 93,256 | 8,904 | 93,256 | 8,904 |
| bloom-filter | retained | 100 | new_empty | 1 / calls | 1 | 255,242 | 167,974 | 255,242 | 167,974 |
| bloom-filter | retained | 100 | populate | 100 / insertion | 1 | 655,595 | 569,859 | 6,555.95 | 5,698.59 |
| bloom-filter | retained | 100 | with_config | 1 / calls | 1 | 255,339 | 168,071 | 255,339 | 168,071 |
| bloom-filter | retained | 10,000 | capacity | 1 / calls | 1 | 93,377 | 9,038 | 93,377 | 9,038 |
| bloom-filter | retained | 10,000 | clear | 1 / calls | 1 | 175,516 | 90,133 | 175,516 | 90,133 |
| bloom-filter | retained | 10,000 | contains_hit_batch32 | 32 / queries | 1 | 181,215 | 96,485 | 5,662.97 | 3,015.16 |
| bloom-filter | retained | 10,000 | contains_hit_single | 1 / queries | 1 | 96,575 | 12,117 | 96,575 | 12,117 |
| bloom-filter | retained | 10,000 | contains_miss_batch32 | 32 / absent queries | 1 | 168,801 | 84,071 | 5,275.03 | 2,627.22 |
| bloom-filter | retained | 10,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 9,554,744 | 9,470,019 | 2,332.70 | 2,312.02 |
| bloom-filter | retained | 10,000 | contains_miss_single | 1 / absent queries | 1 | 96,128 | 11,670 | 96,128 | 11,670 |
| bloom-filter | retained | 10,000 | extend_duplicates32 | 32 / insertions | 1 | 175,497 | 89,730 | 5,484.28 | 2,804.06 |
| bloom-filter | retained | 10,000 | extend_new32 | 32 / insertions | 1 | 317,033 | 231,266 | 9,907.28 | 7,227.06 |
| bloom-filter | retained | 10,000 | info | 1 / calls | 1 | 93,305 | 8,966 | 93,305 | 8,966 |
| bloom-filter | retained | 10,000 | insert_after_clear | 1 / insertions | 1 | 180,094 | 94,338 | 180,094 | 94,338 |
| bloom-filter | retained | 10,000 | insert_duplicate_single | 1 / insertions | 1 | 98,161 | 12,394 | 98,161 | 12,394 |
| bloom-filter | retained | 10,000 | insert_new_single | 1 / insertions | 1 | 180,084 | 94,317 | 180,084 | 94,317 |
| bloom-filter | retained | 10,000 | is_empty_cleared | 1 / calls | 1 | 93,363 | 9,024 | 93,363 | 9,024 |
| bloom-filter | retained | 10,000 | is_empty_populated | 1 / calls | 1 | 93,372 | 9,033 | 93,372 | 9,033 |
| bloom-filter | retained | 10,000 | new_empty | 1 / calls | 1 | 415,242 | 327,974 | 415,242 | 327,974 |
| bloom-filter | retained | 10,000 | populate | 10,000 / insertion | 20 | 51,516,211 | 49,801,425 | 5,151.62 | 4,980.14 |
| bloom-filter | retained | 10,000 | with_config | 1 / calls | 1 | 415,339 | 328,071 | 415,339 | 328,071 |
| bloom-filter | retained | 100,000 | capacity | 1 / calls | 1 | 93,377 | 9,038 | 93,377 | 9,038 |
| bloom-filter | retained | 100,000 | clear | 1 / calls | 1 | 175,516 | 90,133 | 175,516 | 90,133 |
| bloom-filter | retained | 100,000 | contains_hit_batch32 | 32 / queries | 1 | 431,231 | 346,501 | 13,475.97 | 10,828.16 |
| bloom-filter | retained | 100,000 | contains_hit_single | 1 / queries | 1 | 176,888 | 92,430 | 176,888 | 92,430 |
| bloom-filter | retained | 100,000 | contains_miss_batch32 | 32 / absent queries | 1 | 418,502 | 333,772 | 13,078.19 | 10,430.38 |
| bloom-filter | retained | 100,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 11,007,064 | 10,922,339 | 2,687.27 | 2,666.59 |
| bloom-filter | retained | 100,000 | contains_miss_single | 1 / absent queries | 1 | 176,441 | 91,983 | 176,441 | 91,983 |
| bloom-filter | retained | 100,000 | extend_duplicates32 | 32 / insertions | 1 | 425,449 | 339,682 | 13,295.28 | 10,615.06 |
| bloom-filter | retained | 100,000 | extend_new32 | 32 / insertions | 1 | 806,985 | 721,218 | 25,218.28 | 22,538.06 |
| bloom-filter | retained | 100,000 | info | 1 / calls | 1 | 93,305 | 8,966 | 93,305 | 8,966 |
| bloom-filter | retained | 100,000 | insert_after_clear | 1 / insertions | 1 | 340,405 | 254,649 | 340,405 | 254,649 |
| bloom-filter | retained | 100,000 | insert_duplicate_single | 1 / insertions | 1 | 178,472 | 92,705 | 178,472 | 92,705 |
| bloom-filter | retained | 100,000 | insert_new_single | 1 / insertions | 1 | 340,395 | 254,628 | 340,395 | 254,628 |
| bloom-filter | retained | 100,000 | is_empty_cleared | 1 / calls | 1 | 93,363 | 9,024 | 93,363 | 9,024 |
| bloom-filter | retained | 100,000 | is_empty_populated | 1 / calls | 1 | 93,372 | 9,033 | 93,372 | 9,033 |
| bloom-filter | retained | 100,000 | new_empty | 1 / calls | 1 | 247,574 | 160,306 | 247,574 | 160,306 |
| bloom-filter | retained | 100,000 | populate | 100,000 / insertion | 196 | 607,388,803 | 590,583,616 | 6,073.89 | 5,905.84 |
| bloom-filter | retained | 100,000 | with_config | 1 / calls | 1 | 247,671 | 160,403 | 247,671 | 160,403 |
| bloom-filter | stable | 100 | capacity | 1 / calls | 1 | 94,370 | 9,682 | 94,370 | 9,682 |
| bloom-filter | stable | 100 | clear | 1 / calls | 1 | 176,792 | 91,073 | 176,792 | 91,073 |
| bloom-filter | stable | 100 | contains_hit_batch32 | 32 / queries | 1 | 257,501 | 172,435 | 8,046.91 | 5,388.59 |
| bloom-filter | stable | 100 | contains_hit_single | 1 / queries | 1 | 177,438 | 92,631 | 177,438 | 92,631 |
| bloom-filter | stable | 100 | contains_miss_batch32 | 32 / absent queries | 1 | 244,961 | 159,895 | 7,655.03 | 4,996.72 |
| bloom-filter | stable | 100 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 8,851,263 | 8,766,201 | 2,160.95 | 2,140.19 |
| bloom-filter | stable | 100 | contains_miss_single | 1 / absent queries | 1 | 177,054 | 92,247 | 177,054 | 92,247 |
| bloom-filter | stable | 100 | extend_duplicates32 | 32 / insertions | 1 | 251,057 | 165,099 | 7,845.53 | 5,159.34 |
| bloom-filter | stable | 100 | extend_new32 | 32 / insertions | 1 | 469,617 | 383,659 | 14,675.53 | 11,989.34 |
| bloom-filter | stable | 100 | info | 1 / calls | 1 | 94,418 | 9,730 | 94,418 | 9,730 |
| bloom-filter | stable | 100 | insert_after_clear | 1 / insertions | 1 | 341,018 | 254,926 | 341,018 | 254,926 |
| bloom-filter | stable | 100 | insert_duplicate_single | 1 / insertions | 1 | 179,187 | 93,084 | 179,187 | 93,084 |
| bloom-filter | stable | 100 | insert_new_single | 1 / insertions | 1 | 341,017 | 254,914 | 341,017 | 254,914 |
| bloom-filter | stable | 100 | is_empty_cleared | 1 / calls | 1 | 94,285 | 9,686 | 94,285 | 9,686 |
| bloom-filter | stable | 100 | is_empty_populated | 1 / calls | 1 | 94,365 | 9,677 | 94,365 | 9,677 |
| bloom-filter | stable | 100 | new_empty | 1 / calls | 1 | 406,291 | 318,687 | 406,291 | 318,687 |
| bloom-filter | stable | 100 | populate | 100 / insertion | 1 | 790,531 | 704,459 | 7,905.31 | 7,044.59 |
| bloom-filter | stable | 100 | with_config | 1 / calls | 1 | 406,388 | 318,784 | 406,388 | 318,784 |
| bloom-filter | stable | 10,000 | capacity | 1 / calls | 1 | 94,486 | 9,811 | 94,486 | 9,811 |
| bloom-filter | stable | 10,000 | clear | 1 / calls | 1 | 176,792 | 91,073 | 176,792 | 91,073 |
| bloom-filter | stable | 10,000 | contains_hit_batch32 | 32 / queries | 1 | 257,261 | 172,195 | 8,039.41 | 5,381.09 |
| bloom-filter | stable | 10,000 | contains_hit_single | 1 / queries | 1 | 177,434 | 92,640 | 177,434 | 92,640 |
| bloom-filter | stable | 10,000 | contains_miss_batch32 | 32 / absent queries | 1 | 244,847 | 159,781 | 7,651.47 | 4,993.16 |
| bloom-filter | stable | 10,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 8,855,024 | 8,769,963 | 2,161.87 | 2,141.10 |
| bloom-filter | stable | 10,000 | contains_miss_single | 1 / absent queries | 1 | 176,987 | 92,193 | 176,987 | 92,193 |
| bloom-filter | stable | 10,000 | extend_duplicates32 | 32 / insertions | 1 | 251,108 | 165,119 | 7,847.12 | 5,159.97 |
| bloom-filter | stable | 10,000 | extend_new32 | 32 / insertions | 1 | 469,668 | 383,679 | 14,677.12 | 11,989.97 |
| bloom-filter | stable | 10,000 | info | 1 / calls | 1 | 94,414 | 9,739 | 94,414 | 9,739 |
| bloom-filter | stable | 10,000 | insert_after_clear | 1 / insertions | 1 | 340,798 | 254,811 | 340,798 | 254,811 |
| bloom-filter | stable | 10,000 | insert_duplicate_single | 1 / insertions | 1 | 179,187 | 93,084 | 179,187 | 93,084 |
| bloom-filter | stable | 10,000 | insert_new_single | 1 / insertions | 1 | 341,017 | 254,914 | 341,017 | 254,914 |
| bloom-filter | stable | 10,000 | is_empty_cleared | 1 / calls | 1 | 94,272 | 9,673 | 94,272 | 9,673 |
| bloom-filter | stable | 10,000 | is_empty_populated | 1 / calls | 1 | 94,481 | 9,806 | 94,481 | 9,806 |
| bloom-filter | stable | 10,000 | new_empty | 1 / calls | 1 | 406,295 | 318,691 | 406,295 | 318,691 |
| bloom-filter | stable | 10,000 | populate | 10,000 / insertion | 20 | 48,876,515 | 47,154,658 | 4,887.65 | 4,715.47 |
| bloom-filter | stable | 10,000 | with_config | 1 / calls | 1 | 406,392 | 318,788 | 406,392 | 318,788 |
| bloom-filter | stable | 100,000 | capacity | 1 / calls | 1 | 94,486 | 9,811 | 94,486 | 9,811 |
| bloom-filter | stable | 100,000 | clear | 1 / calls | 1 | 176,792 | 91,073 | 176,792 | 91,073 |
| bloom-filter | stable | 100,000 | contains_hit_batch32 | 32 / queries | 1 | 424,461 | 339,395 | 13,264.41 | 10,606.09 |
| bloom-filter | stable | 100,000 | contains_hit_single | 1 / queries | 1 | 177,659 | 92,865 | 177,659 | 92,865 |
| bloom-filter | stable | 100,000 | contains_miss_batch32 | 32 / absent queries | 1 | 491,732 | 406,666 | 15,366.62 | 12,708.31 |
| bloom-filter | stable | 100,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 10,026,896 | 9,941,835 | 2,447.97 | 2,427.21 |
| bloom-filter | stable | 100,000 | contains_miss_single | 1 / absent queries | 1 | 177,212 | 92,418 | 177,212 | 92,418 |
| bloom-filter | stable | 100,000 | extend_duplicates32 | 32 / insertions | 1 | 418,244 | 332,255 | 13,070.12 | 10,382.97 |
| bloom-filter | stable | 100,000 | extend_new32 | 32 / insertions | 1 | 956,804 | 870,815 | 29,900.12 | 27,212.97 |
| bloom-filter | stable | 100,000 | info | 1 / calls | 1 | 94,414 | 9,739 | 94,414 | 9,739 |
| bloom-filter | stable | 100,000 | insert_after_clear | 1 / insertions | 1 | 421,021 | 335,034 | 421,021 | 335,034 |
| bloom-filter | stable | 100,000 | insert_duplicate_single | 1 / insertions | 1 | 179,410 | 93,307 | 179,410 | 93,307 |
| bloom-filter | stable | 100,000 | insert_new_single | 1 / insertions | 1 | 421,240 | 335,137 | 421,240 | 335,137 |
| bloom-filter | stable | 100,000 | is_empty_cleared | 1 / calls | 1 | 94,272 | 9,673 | 94,272 | 9,673 |
| bloom-filter | stable | 100,000 | is_empty_populated | 1 / calls | 1 | 94,481 | 9,806 | 94,481 | 9,806 |
| bloom-filter | stable | 100,000 | new_empty | 1 / calls | 1 | 406,295 | 318,691 | 406,295 | 318,691 |
| bloom-filter | stable | 100,000 | populate | 100,000 / insertion | 196 | 603,531,677 | 586,656,774 | 6,035.32 | 5,866.57 |
| bloom-filter | stable | 100,000 | with_config | 1 / calls | 1 | 406,392 | 318,788 | 406,392 | 318,788 |
| cell | retained | 100 | edit_each_byte | 100 / byte | 1 | 184,135 | 98,329 | 1,841.35 | 983.29 |
| cell | retained | 100 | get | 100 / byte | 1 | 97,298 | 12,820 | 972.98 | 128.20 |
| cell | retained | 100 | populate | 1 / set | 1 | 185,736 | 100,222 | 185,736 | 100,222 |
| cell | retained | 100 | replace_grow | 1 / call | 1 | 185,304 | 99,508 | 185,304 | 99,508 |
| cell | retained | 100 | replace_same_size | 1 / call | 1 | 184,462 | 98,666 | 184,462 | 98,666 |
| cell | retained | 100 | set_empty | 1 / call | 1 | 181,539 | 96,096 | 181,539 | 96,096 |
| cell | retained | 100 | set_grow | 1 / call | 1 | 181,599 | 95,803 | 181,599 | 95,803 |
| cell | retained | 100 | set_same_size | 1 / call | 1 | 180,632 | 94,849 | 180,632 | 94,849 |
| cell | retained | 100 | set_shrink | 1 / call | 1 | 181,262 | 95,456 | 181,262 | 95,456 |
| cell | retained | 10,000 | edit_each_byte | 10,000 / byte | 1 | 474,447 | 388,641 | 47.44 | 38.86 |
| cell | retained | 10,000 | get | 10,000 / byte | 1 | 275,932 | 191,454 | 27.59 | 19.15 |
| cell | retained | 10,000 | populate | 1 / set | 1 | 374,639 | 289,125 | 374,639 | 289,125 |
| cell | retained | 10,000 | replace_grow | 1 / call | 1 | 473,645 | 387,574 | 473,645 | 387,574 |
| cell | retained | 10,000 | replace_same_size | 1 / call | 1 | 472,721 | 386,650 | 472,721 | 386,650 |
| cell | retained | 10,000 | set_empty | 1 / call | 1 | 183,209 | 97,766 | 183,209 | 97,766 |
| cell | retained | 10,000 | set_grow | 1 / call | 1 | 370,947 | 284,876 | 370,947 | 284,876 |
| cell | retained | 10,000 | set_same_size | 1 / call | 1 | 370,023 | 283,952 | 370,023 | 283,952 |
| cell | retained | 10,000 | set_shrink | 1 / call | 1 | 195,755 | 109,684 | 195,755 | 109,684 |
| cell | retained | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,306,947 | 2,221,141 | 23.07 | 22.21 |
| cell | retained | 100,000 | get | 100,000 / byte | 1 | 1,415,932 | 1,331,454 | 14.16 | 13.31 |
| cell | retained | 100,000 | populate | 1 / set | 1 | 1,221,991 | 1,136,477 | 1,221,991 | 1,136,477 |
| cell | retained | 100,000 | replace_grow | 1 / call | 1 | 2,603,645 | 2,517,574 | 2,603,645 | 2,517,574 |
| cell | retained | 100,000 | replace_same_size | 1 / call | 1 | 2,602,721 | 2,516,650 | 2,602,721 | 2,516,650 |
| cell | retained | 100,000 | set_empty | 1 / call | 1 | 341,539 | 256,096 | 341,539 | 256,096 |
| cell | retained | 100,000 | set_grow | 1 / call | 1 | 1,280,947 | 1,194,876 | 1,280,947 | 1,194,876 |
| cell | retained | 100,000 | set_same_size | 1 / call | 1 | 1,280,023 | 1,193,952 | 1,280,023 | 1,193,952 |
| cell | retained | 100,000 | set_shrink | 1 / call | 1 | 970,755 | 884,684 | 970,755 | 884,684 |
| cell | stable | 100 | edit_each_byte | 100 / byte | 1 | 346,139 | 259,997 | 3,461.39 | 2,599.97 |
| cell | stable | 100 | get | 100 / byte | 1 | 179,199 | 94,385 | 1,791.99 | 943.85 |
| cell | stable | 100 | populate | 1 / set | 1 | 347,748 | 261,898 | 347,748 | 261,898 |
| cell | stable | 100 | replace_grow | 1 / call | 1 | 347,951 | 261,819 | 347,951 | 261,819 |
| cell | stable | 100 | replace_same_size | 1 / call | 1 | 347,120 | 260,988 | 347,120 | 260,988 |
| cell | stable | 100 | set_empty | 1 / call | 1 | 343,466 | 257,687 | 343,466 | 257,687 |
| cell | stable | 100 | set_grow | 1 / call | 1 | 342,581 | 256,449 | 342,581 | 256,449 |
| cell | stable | 100 | set_same_size | 1 / call | 1 | 341,393 | 255,274 | 341,393 | 255,274 |
| cell | stable | 100 | set_shrink | 1 / call | 1 | 342,244 | 256,115 | 342,244 | 256,115 |
| cell | stable | 10,000 | edit_each_byte | 10,000 / byte | 1 | 496,738 | 410,582 | 49.67 | 41.06 |
| cell | stable | 10,000 | get | 10,000 / byte | 1 | 298,148 | 213,320 | 29.81 | 21.33 |
| cell | stable | 10,000 | populate | 1 / set | 1 | 372,649 | 286,799 | 372,649 | 286,799 |
| cell | stable | 10,000 | replace_grow | 1 / call | 1 | 655,424 | 569,163 | 655,424 | 569,163 |
| cell | stable | 10,000 | replace_same_size | 1 / call | 1 | 654,500 | 568,239 | 654,500 | 568,239 |
| cell | stable | 10,000 | set_empty | 1 / call | 1 | 342,128 | 256,349 | 342,128 | 256,349 |
| cell | stable | 10,000 | set_grow | 1 / call | 1 | 371,708 | 285,415 | 371,708 | 285,415 |
| cell | stable | 10,000 | set_same_size | 1 / call | 1 | 370,784 | 284,491 | 370,784 | 284,491 |
| cell | stable | 10,000 | set_shrink | 1 / call | 1 | 356,516 | 270,223 | 356,516 | 270,223 |
| cell | stable | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,829,238 | 2,743,082 | 28.29 | 27.43 |
| cell | stable | 100,000 | get | 100,000 / byte | 1 | 1,938,148 | 1,853,320 | 19.38 | 18.53 |
| cell | stable | 100,000 | populate | 1 / set | 1 | 1,379,926 | 1,294,076 | 1,379,926 | 1,294,076 |
| cell | stable | 100,000 | replace_grow | 1 / call | 1 | 2,965,424 | 2,879,163 | 2,965,424 | 2,879,163 |
| cell | stable | 100,000 | replace_same_size | 1 / call | 1 | 2,964,500 | 2,878,239 | 2,964,500 | 2,878,239 |
| cell | stable | 100,000 | set_empty | 1 / call | 1 | 502,128 | 416,349 | 502,128 | 416,349 |
| cell | stable | 100,000 | set_grow | 1 / call | 1 | 1,281,708 | 1,195,415 | 1,281,708 | 1,195,415 |
| cell | stable | 100,000 | set_same_size | 1 / call | 1 | 1,280,784 | 1,194,491 | 1,280,784 | 1,194,491 |
| cell | stable | 100,000 | set_shrink | 1 / call | 1 | 971,516 | 885,223 | 971,516 | 885,223 |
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
| deque | retained | 100 | pop_back_batch32 | 32 / entry | 1 | 314,151 | 228,687 | 9,817.22 | 7,146.47 |
| deque | retained | 100 | pop_back_single | 1 / entry | 1 | 178,293 | 92,829 | 178,293 | 92,829 |
| deque | retained | 100 | pop_front_batch32 | 32 / entry | 1 | 323,245 | 237,781 | 10,101.41 | 7,430.66 |
| deque | retained | 100 | pop_front_single | 1 / entry | 1 | 178,714 | 93,250 | 178,714 | 93,250 |
| deque | retained | 100 | populate | 100 / entry | 1 | 638,198 | 552,989 | 6,381.98 | 5,529.89 |
| deque | retained | 100 | push_back_batch32 | 32 / entry | 1 | 317,071 | 231,607 | 9,908.47 | 7,237.72 |
| deque | retained | 100 | push_back_single | 1 / entry | 1 | 177,973 | 92,509 | 177,973 | 92,509 |
| deque | retained | 100 | push_front_batch32 | 32 / entry | 1 | 331,457 | 245,993 | 10,358.03 | 7,687.28 |
| deque | retained | 100 | push_front_single | 1 / entry | 1 | 178,434 | 92,970 | 178,434 | 92,970 |
| deque | retained | 100 | read_page_end | 1 / call | 1 | 94,755 | 10,403 | 94,755 | 10,403 |
| deque | retained | 100 | read_page_middle32 | 32 / entry | 1 | 100,502 | 16,150 | 3,140.69 | 504.69 |
| deque | retained | 100 | read_page_tail32 | 8 / entry | 1 | 97,267 | 12,915 | 12,158.38 | 1,614.38 |
| deque | retained | 100 | truncate_front_budget256 | 100 / entry | 1 | 216,268 | 130,804 | 2,162.68 | 1,308.04 |
| deque | retained | 100 | truncate_front_budget32 | 32 / entry | 1 | 188,260 | 102,796 | 5,883.12 | 3,212.38 |
| deque | retained | 100 | truncate_front_single | 1 / entry | 1 | 178,270 | 92,806 | 178,270 | 92,806 |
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
| deque | retained | 10,000 | pop_back_batch32 | 32 / entry | 1 | 475,994 | 390,530 | 14,874.81 | 12,204.06 |
| deque | retained | 10,000 | pop_back_single | 1 / entry | 1 | 258,413 | 172,949 | 258,413 | 172,949 |
| deque | retained | 10,000 | pop_front_batch32 | 32 / entry | 1 | 326,416 | 240,952 | 10,200.50 | 7,529.75 |
| deque | retained | 10,000 | pop_front_single | 1 / entry | 1 | 178,714 | 93,250 | 178,714 | 93,250 |
| deque | retained | 10,000 | populate | 10,000 / entry | 20 | 51,148,574 | 49,442,064 | 5,114.86 | 4,944.21 |
| deque | retained | 10,000 | push_back_batch32 | 32 / entry | 1 | 477,477 | 392,013 | 14,921.16 | 12,250.41 |
| deque | retained | 10,000 | push_back_single | 1 / entry | 1 | 347,835 | 262,371 | 347,835 | 262,371 |
| deque | retained | 10,000 | push_front_batch32 | 32 / entry | 1 | 491,863 | 406,399 | 15,370.72 | 12,699.97 |
| deque | retained | 10,000 | push_front_single | 1 / entry | 1 | 178,434 | 92,970 | 178,434 | 92,970 |
| deque | retained | 10,000 | read_page_end | 1 / call | 1 | 94,751 | 10,412 | 94,751 | 10,412 |
| deque | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 180,850 | 96,612 | 5,651.56 | 3,019.12 |
| deque | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 177,263 | 92,924 | 22,157.88 | 11,615.50 |
| deque | retained | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 271,237 | 185,773 | 1,059.52 | 725.68 |
| deque | retained | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 191,220 | 105,756 | 5,975.62 | 3,304.88 |
| deque | retained | 10,000 | truncate_front_single | 1 / entry | 1 | 178,270 | 92,806 | 178,270 | 92,806 |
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
| deque | retained | 100,000 | pop_back_batch32 | 32 / entry | 1 | 636,416 | 550,952 | 19,888 | 17,217.25 |
| deque | retained | 100,000 | pop_back_single | 1 / entry | 1 | 258,413 | 172,949 | 258,413 | 172,949 |
| deque | retained | 100,000 | pop_front_batch32 | 32 / entry | 1 | 406,838 | 321,374 | 12,713.69 | 10,042.94 |
| deque | retained | 100,000 | pop_front_single | 1 / entry | 1 | 178,714 | 93,250 | 178,714 | 93,250 |
| deque | retained | 100,000 | populate | 100,000 / entry | 196 | 541,674,325 | 524,949,559 | 5,416.74 | 5,249.50 |
| deque | retained | 100,000 | push_back_batch32 | 32 / entry | 1 | 637,877 | 552,413 | 19,933.66 | 17,262.91 |
| deque | retained | 100,000 | push_back_single | 1 / entry | 1 | 337,973 | 252,509 | 337,973 | 252,509 |
| deque | retained | 100,000 | push_front_batch32 | 32 / entry | 1 | 572,263 | 486,799 | 17,883.22 | 15,212.47 |
| deque | retained | 100,000 | push_front_single | 1 / entry | 1 | 178,434 | 92,970 | 178,434 | 92,970 |
| deque | retained | 100,000 | read_page_end | 1 / call | 1 | 94,751 | 10,412 | 94,751 | 10,412 |
| deque | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 260,771 | 176,533 | 8,149.09 | 5,516.66 |
| deque | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 177,263 | 92,924 | 22,157.88 | 11,615.50 |
| deque | retained | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 354,613 | 269,149 | 1,385.21 | 1,051.36 |
| deque | retained | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 271,642 | 186,178 | 8,488.81 | 5,818.06 |
| deque | retained | 100,000 | truncate_front_single | 1 / entry | 1 | 178,270 | 92,806 | 178,270 | 92,806 |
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
| deque | stable | 100 | pop_back_batch32 | 32 / entry | 1 | 474,765 | 388,965 | 14,836.41 | 12,155.16 |
| deque | stable | 100 | pop_back_single | 1 / entry | 1 | 259,363 | 173,677 | 259,363 | 173,677 |
| deque | stable | 100 | pop_front_batch32 | 32 / entry | 1 | 480,723 | 394,923 | 15,022.59 | 12,341.34 |
| deque | stable | 100 | pop_front_single | 1 / entry | 1 | 339,580 | 253,894 | 339,580 | 253,894 |
| deque | stable | 100 | populate | 100 / entry | 1 | 773,935 | 688,390 | 7,739.35 | 6,883.90 |
| deque | stable | 100 | push_back_batch32 | 32 / entry | 1 | 471,366 | 385,566 | 14,730.19 | 12,048.94 |
| deque | stable | 100 | push_back_single | 1 / entry | 1 | 338,736 | 253,050 | 338,736 | 253,050 |
| deque | stable | 100 | push_front_batch32 | 32 / entry | 1 | 482,869 | 397,069 | 15,089.66 | 12,408.41 |
| deque | stable | 100 | push_front_single | 1 / entry | 1 | 339,104 | 253,418 | 339,104 | 253,418 |
| deque | stable | 100 | read_page_end | 1 / call | 1 | 175,669 | 90,981 | 175,669 | 90,981 |
| deque | stable | 100 | read_page_middle32 | 32 / entry | 1 | 183,206 | 98,518 | 5,725.19 | 3,078.69 |
| deque | stable | 100 | read_page_tail32 | 8 / entry | 1 | 178,111 | 93,436 | 22,263.88 | 11,679.50 |
| deque | stable | 100 | truncate_front_budget256 | 100 / entry | 1 | 373,547 | 287,861 | 3,735.47 | 2,878.61 |
| deque | stable | 100 | truncate_front_budget32 | 32 / entry | 1 | 348,081 | 262,395 | 10,877.53 | 8,199.84 |
| deque | stable | 100 | truncate_front_single | 1 / entry | 1 | 339,033 | 253,347 | 339,033 | 253,347 |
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
| deque | stable | 10,000 | pop_back_batch32 | 32 / entry | 1 | 637,158 | 551,358 | 19,911.19 | 17,229.94 |
| deque | stable | 10,000 | pop_back_single | 1 / entry | 1 | 259,597 | 173,797 | 259,597 | 173,797 |
| deque | stable | 10,000 | pop_front_batch32 | 32 / entry | 1 | 484,369 | 398,569 | 15,136.53 | 12,455.28 |
| deque | stable | 10,000 | pop_front_single | 1 / entry | 1 | 339,805 | 254,005 | 339,805 | 254,005 |
| deque | stable | 10,000 | populate | 10,000 / entry | 20 | 51,262,330 | 49,548,760 | 5,126.23 | 4,954.88 |
| deque | stable | 10,000 | push_back_batch32 | 32 / entry | 1 | 631,656 | 545,856 | 19,739.25 | 17,058 |
| deque | stable | 10,000 | push_back_single | 1 / entry | 1 | 507,400 | 421,714 | 507,400 | 421,714 |
| deque | stable | 10,000 | push_front_batch32 | 32 / entry | 1 | 643,159 | 557,359 | 20,098.72 | 17,417.47 |
| deque | stable | 10,000 | push_front_single | 1 / entry | 1 | 339,104 | 253,418 | 339,104 | 253,418 |
| deque | stable | 10,000 | read_page_end | 1 / call | 1 | 175,665 | 90,990 | 175,665 | 90,990 |
| deque | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 262,826 | 178,252 | 8,213.31 | 5,570.38 |
| deque | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 178,222 | 93,661 | 22,277.75 | 11,707.62 |
| deque | stable | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 424,119 | 338,319 | 1,656.71 | 1,321.56 |
| deque | stable | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 350,766 | 264,966 | 10,961.44 | 8,280.19 |
| deque | stable | 10,000 | truncate_front_single | 1 / entry | 1 | 339,258 | 253,458 | 339,258 | 253,458 |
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
| deque | stable | 100,000 | pop_back_batch32 | 32 / entry | 1 | 717,492 | 631,692 | 22,421.62 | 19,740.38 |
| deque | stable | 100,000 | pop_back_single | 1 / entry | 1 | 259,597 | 173,797 | 259,597 | 173,797 |
| deque | stable | 100,000 | pop_front_batch32 | 32 / entry | 1 | 564,703 | 478,903 | 17,646.97 | 14,965.72 |
| deque | stable | 100,000 | pop_front_single | 1 / entry | 1 | 339,805 | 254,005 | 339,805 | 254,005 |
| deque | stable | 100,000 | populate | 100,000 / entry | 196 | 550,844,539 | 534,050,057 | 5,508.45 | 5,340.50 |
| deque | stable | 100,000 | push_back_batch32 | 32 / entry | 1 | 631,968 | 546,168 | 19,749 | 17,067.75 |
| deque | stable | 100,000 | push_back_single | 1 / entry | 1 | 418,736 | 333,050 | 418,736 | 333,050 |
| deque | stable | 100,000 | push_front_batch32 | 32 / entry | 1 | 643,471 | 557,671 | 20,108.47 | 17,427.22 |
| deque | stable | 100,000 | push_front_single | 1 / entry | 1 | 339,104 | 253,418 | 339,104 | 253,418 |
| deque | stable | 100,000 | read_page_end | 1 / call | 1 | 175,665 | 90,990 | 175,665 | 90,990 |
| deque | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 262,628 | 178,054 | 8,207.12 | 5,564.19 |
| deque | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 178,222 | 93,661 | 22,277.75 | 11,707.62 |
| deque | stable | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 506,791 | 420,991 | 1,979.65 | 1,644.50 |
| deque | stable | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 431,100 | 345,300 | 13,471.88 | 10,790.62 |
| deque | stable | 100,000 | truncate_front_single | 1 / entry | 1 | 339,258 | 253,458 | 339,258 | 253,458 |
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
| history-ring | retained | 100 | populate | 100 / entry | 1 | 586,185 | 500,787 | 5,861.85 | 5,007.87 |
| history-ring | retained | 100 | push_overwrite_batch32 | 32 / entry | 1 | 323,740 | 238,214 | 10,116.88 | 7,444.19 |
| history-ring | retained | 100 | push_overwrite_single | 1 / entry | 1 | 178,534 | 93,008 | 178,534 | 93,008 |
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
| history-ring | retained | 10,000 | populate | 10,000 / entry | 20 | 45,448,112 | 43,740,274 | 4,544.81 | 4,374.03 |
| history-ring | retained | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 487,987 | 402,461 | 15,249.59 | 12,576.91 |
| history-ring | retained | 10,000 | push_overwrite_single | 1 / entry | 1 | 347,947 | 262,421 | 347,947 | 262,421 |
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
| history-ring | retained | 100,000 | populate | 100,000 / entry | 196 | 484,586,466 | 467,849,988 | 4,845.86 | 4,678.50 |
| history-ring | retained | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 647,234 | 561,708 | 20,226.06 | 17,553.38 |
| history-ring | retained | 100,000 | push_overwrite_single | 1 / entry | 1 | 338,534 | 253,008 | 338,534 | 253,008 |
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
| history-ring | stable | 100 | populate | 100 / entry | 1 | 721,825 | 636,091 | 7,218.25 | 6,360.91 |
| history-ring | stable | 100 | push_overwrite_batch32 | 32 / entry | 1 | 475,209 | 389,347 | 14,850.28 | 12,167.09 |
| history-ring | stable | 100 | push_overwrite_single | 1 / entry | 1 | 339,204 | 253,456 | 339,204 | 253,456 |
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
| history-ring | stable | 10,000 | populate | 10,000 / entry | 20 | 45,561,188 | 43,846,290 | 4,556.12 | 4,384.63 |
| history-ring | stable | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 638,729 | 552,867 | 19,960.28 | 17,277.09 |
| history-ring | stable | 10,000 | push_overwrite_single | 1 / entry | 1 | 507,737 | 421,875 | 507,737 | 421,875 |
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
| history-ring | stable | 100,000 | populate | 100,000 / entry | 196 | 493,757,111 | 476,950,917 | 4,937.57 | 4,769.51 |
| history-ring | stable | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 717,879 | 632,017 | 22,433.72 | 19,750.53 |
| history-ring | stable | 100,000 | push_overwrite_single | 1 / entry | 1 | 499,429 | 413,567 | 499,429 | 413,567 |
| history-ring | stable | 100,000 | read_page_end | 1 / call | 1 | 175,675 | 91,000 | 175,675 | 91,000 |
| history-ring | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 262,635 | 178,061 | 8,207.34 | 5,564.41 |
| history-ring | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 178,229 | 93,668 | 22,278.62 | 11,708.50 |
| map | retained | 100 | all_false_first | 1 / entries | 1 | 112,143 | 27,685 | 112,143 | 27,685 |
| map | retained | 100 | all_true_full | 100 / entries | 1 | 186,665 | 102,207 | 1,866.65 | 1,022.07 |
| map | retained | 100 | any_first | 1 / entries | 1 | 112,172 | 27,714 | 112,172 | 27,714 |
| map | retained | 100 | any_miss_full | 100 / entries | 1 | 187,586 | 103,128 | 1,875.86 | 1,031.28 |
| map | retained | 100 | clear_all_bounded1024 | 100 / entries | 1 | 1,250,535 | 1,164,768 | 12,505.35 | 11,647.68 |
| map | retained | 100 | clear_budget32 | 32 / entries | 1 | 638,960 | 553,193 | 19,967.50 | 17,287.28 |
| map | retained | 100 | collect_seek75_page32 | 25 / entries | 1 | 137,936 | 53,493 | 5,517.44 | 2,139.72 |
| map | retained | 100 | contains_key_hit | 1 / entries | 1 | 97,571 | 13,113 | 97,571 | 13,113 |
| map | retained | 100 | contains_key_miss | 1 / entries | 1 | 97,467 | 13,009 | 97,467 | 13,009 |
| map | retained | 100 | copied | 100 / entries | 1 | 1,519,725 | 1,432,059 | 15,197.25 | 14,320.59 |
| map | retained | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 2,450,411 | 2,364,644 | 24,504.11 | 23,646.44 |
| map | retained | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 122,219 | 37,761 | 4,888.76 | 1,510.44 |
| map | retained | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 131,923 | 47,465 | 5,276.92 | 1,898.60 |
| map | retained | 100 | edit_hit_single | 1 / entries | 1 | 182,030 | 96,263 | 182,030 | 96,263 |
| map | retained | 100 | edit_miss_single | 1 / entries | 1 | 99,521 | 13,754 | 99,521 | 13,754 |
| map | retained | 100 | extend_existing32 | 32 / entries | 1 | 552,751 | 466,984 | 17,273.47 | 14,593.25 |
| map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 587,143 | 501,376 | 18,348.22 | 15,668 |
| map | retained | 100 | extend_new32 | 32 / entries | 1 | 816,023 | 730,256 | 25,500.72 | 22,820.50 |
| map | retained | 100 | filter_map_half | 100 / entries | 1 | 1,489,707 | 1,402,041 | 14,897.07 | 14,020.41 |
| map | retained | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 1,433,820 | 1,348,053 | 14,338.20 | 13,480.53 |
| map | retained | 100 | find_first | 1 / entries | 1 | 112,162 | 27,704 | 112,162 | 27,704 |
| map | retained | 100 | find_last | 100 / entries | 1 | 187,322 | 102,864 | 1,873.22 | 1,028.64 |
| map | retained | 100 | find_middle | 51 / entries | 1 | 147,233 | 62,775 | 2,886.92 | 1,230.88 |
| map | retained | 100 | find_miss_full | 100 / entries | 1 | 187,469 | 103,011 | 1,874.69 | 1,030.11 |
| map | retained | 100 | first | 1 / calls | 1 | 112,643 | 28,185 | 112,643 | 28,185 |
| map | retained | 100 | fold | 100 / entries | 1 | 195,493 | 111,035 | 1,954.93 | 1,110.35 |
| map | retained | 100 | for_each | 100 / entries | 1 | 187,653 | 103,195 | 1,876.53 | 1,031.95 |
| map | retained | 100 | from_iter | 100 / entries | 1 | 2,314,982 | 2,227,329 | 23,149.82 | 22,273.29 |
| map | retained | 100 | get_hit_batch32 | 32 / entries | 1 | 221,932 | 137,575 | 6,935.38 | 4,299.22 |
| map | retained | 100 | get_hit_single | 1 / entries | 1 | 98,030 | 13,572 | 98,030 | 13,572 |
| map | retained | 100 | get_key_value_hit | 1 / entries | 1 | 97,885 | 13,427 | 97,885 | 13,427 |
| map | retained | 100 | get_key_value_miss | 1 / entries | 1 | 97,395 | 12,937 | 97,395 | 12,937 |
| map | retained | 100 | get_miss_single | 1 / entries | 1 | 97,532 | 13,074 | 97,532 | 13,074 |
| map | retained | 100 | insert_existing_single | 1 / entries | 1 | 187,512 | 101,745 | 187,512 | 101,745 |
| map | retained | 100 | insert_new_single | 1 / entries | 1 | 189,318 | 103,551 | 189,318 | 103,551 |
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
| map | retained | 100 | new | 1 / calls | 1 | 242,426 | 155,171 | 242,426 | 155,171 |
| map | retained | 100 | pop_first | 1 / entries | 1 | 217,205 | 131,438 | 217,205 | 131,438 |
| map | retained | 100 | pop_last | 1 / entries | 1 | 210,099 | 124,332 | 210,099 | 124,332 |
| map | retained | 100 | populate | 100 / entry | 1 | 2,328,766 | 2,243,327 | 23,287.66 | 22,433.27 |
| map | retained | 100 | put_existing_single | 1 / entries | 1 | 186,822 | 101,055 | 186,822 | 101,055 |
| map | retained | 100 | put_new_single | 1 / entries | 1 | 188,628 | 102,861 | 188,628 | 102,861 |
| map | retained | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 142,514 | 58,056 | 5,700.56 | 2,322.24 |
| map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 136,959 | 52,501 | 5,478.36 | 2,100.04 |
| map | retained | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 128,330 | 43,887 | 5,133.20 | 1,755.48 |
| map | retained | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 123,059 | 38,601 | 4,922.36 | 1,544.04 |
| map | retained | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 141,293 | 56,850 | 5,651.72 | 2,274 |
| map | retained | 100 | read_page_seek75_page32 | 25 / entries | 1 | 135,985 | 51,527 | 5,439.40 | 2,061.08 |
| map | retained | 100 | remove_hit_single | 1 / entries | 1 | 290,422 | 204,655 | 290,422 | 204,655 |
| map | retained | 100 | remove_miss_single | 1 / entries | 1 | 114,549 | 28,782 | 114,549 | 28,782 |
| map | retained | 100 | replace_hit_single | 1 / entries | 1 | 182,594 | 96,827 | 182,594 | 96,827 |
| map | retained | 100 | replace_miss_single | 1 / entries | 1 | 99,452 | 13,685 | 99,452 | 13,685 |
| map | retained | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,174,544 | 4,088,777 | 41,745.44 | 40,887.77 |
| map | retained | 100 | retain_budget32 | 32 / entries | 1 | 963,127 | 877,360 | 30,097.72 | 27,417.50 |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 125,600 | 41,142 | 3,925 | 1,285.69 |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 137,661 | 53,218 | 4,301.91 | 1,663.06 |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 125,114 | 40,656 | 3,909.81 | 1,270.50 |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 125,104 | 40,646 | 3,909.50 | 1,270.19 |
| map | retained | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 136,763 | 52,320 | 4,273.84 | 1,635 |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 136,630 | 52,187 | 4,269.69 | 1,630.84 |
| map | retained | 100 | storage | 1 / calls | 1 | 92,711 | 8,372 | 92,711 | 8,372 |
| map | retained | 100 | swap_existing_single | 1 / entries | 1 | 187,943 | 102,176 | 187,943 | 102,176 |
| map | retained | 100 | swap_new_single | 1 / entries | 1 | 189,369 | 103,602 | 189,369 | 103,602 |
| map | retained | 100 | take_entry_hit_single | 1 / entries | 1 | 291,038 | 205,271 | 291,038 | 205,271 |
| map | retained | 100 | take_entry_miss_single | 1 / entries | 1 | 114,523 | 28,756 | 114,523 | 28,756 |
| map | retained | 100 | take_hit_single | 1 / entries | 1 | 290,828 | 205,061 | 290,828 | 205,061 |
| map | retained | 100 | take_miss_single | 1 / entries | 1 | 114,548 | 28,781 | 114,548 | 28,781 |
| map | retained | 100 | try_extend_new32 | 32 / entries | 1 | 815,295 | 729,528 | 25,477.97 | 22,797.75 |
| map | retained | 100 | try_fold_full | 100 / entries | 1 | 287,559 | 203,101 | 2,875.59 | 2,031.01 |
| map | retained | 100 | try_fold_prefix32 | 32 / entries | 1 | 163,806 | 79,348 | 5,118.94 | 2,479.62 |
| map | retained | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 121,740 | 37,282 | 4,869.60 | 1,491.28 |
| map | retained | 100 | try_next_seek75_page32 | 25 / entries | 1 | 131,597 | 47,139 | 5,263.88 | 1,885.56 |
| map | retained | 100 | upsert_existing_single | 1 / entries | 1 | 182,630 | 96,863 | 182,630 | 96,863 |
| map | retained | 100 | upsert_new_single | 1 / entries | 1 | 192,902 | 107,135 | 192,902 | 107,135 |
| map | retained | 100 | values_full | 100 / entries | 1 | 188,477 | 104,019 | 1,884.77 | 1,040.19 |
| map | retained | 100 | values_prefix32 | 32 / entries | 1 | 131,568 | 47,110 | 4,111.50 | 1,472.19 |
| map | retained | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 131,450 | 46,992 | 5,258 | 1,879.68 |
| map | retained | 10,000 | all_false_first | 1 / entries | 1 | 191,515 | 107,033 | 191,515 | 107,033 |
| map | retained | 10,000 | all_true_full | 10,000 / entries | 1 | 9,716,737 | 9,632,255 | 971.67 | 963.23 |
| map | retained | 10,000 | any_first | 1 / entries | 1 | 191,544 | 107,062 | 191,544 | 107,062 |
| map | retained | 10,000 | any_miss_full | 10,000 / entries | 1 | 9,806,758 | 9,722,276 | 980.68 | 972.23 |
| map | retained | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 155,097,068 | 154,239,398 | 15,509.71 | 15,423.94 |
| map | retained | 10,000 | clear_budget32 | 32 / entries | 1 | 1,174,315 | 1,088,548 | 36,697.34 | 34,017.12 |
| map | retained | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 630,250 | 545,768 | 19,695.31 | 17,055.25 |
| map | retained | 10,000 | contains_key_hit | 1 / entries | 1 | 339,170 | 254,440 | 339,170 | 254,440 |
| map | retained | 10,000 | contains_key_miss | 1 / entries | 1 | 339,160 | 254,430 | 339,160 | 254,430 |
| map | retained | 10,000 | copied | 10,000 / entries | 1 | 116,924,720 | 116,837,060 | 11,692.47 | 11,683.71 |
| map | retained | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 257,592,949 | 256,735,279 | 25,759.29 | 25,673.53 |
| map | retained | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 450,971 | 366,489 | 14,092.84 | 11,452.78 |
| map | retained | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 624,048 | 539,566 | 19,501.50 | 16,861.44 |
| map | retained | 10,000 | edit_hit_single | 1 / entries | 1 | 583,434 | 497,667 | 583,434 | 497,667 |
| map | retained | 10,000 | edit_miss_single | 1 / entries | 1 | 340,794 | 255,027 | 340,794 | 255,027 |
| map | retained | 10,000 | extend_existing32 | 32 / entries | 1 | 2,555,840 | 2,470,073 | 79,870 | 77,189.78 |
| map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 1,312,308 | 1,226,541 | 41,009.62 | 38,329.41 |
| map | retained | 10,000 | extend_new32 | 32 / entries | 1 | 1,458,209 | 1,372,442 | 45,569.03 | 42,888.81 |
| map | retained | 10,000 | filter_map_half | 10,000 / entries | 1 | 121,301,262 | 121,213,602 | 12,130.13 | 12,121.36 |
| map | retained | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 135,784,402 | 134,926,732 | 13,578.44 | 13,492.67 |
| map | retained | 10,000 | find_first | 1 / entries | 1 | 191,534 | 107,052 | 191,534 | 107,052 |
| map | retained | 10,000 | find_last | 10,000 / entries | 1 | 9,796,594 | 9,712,112 | 979.66 | 971.21 |
| map | retained | 10,000 | find_middle | 5,001 / entries | 1 | 5,434,874 | 5,350,392 | 1,086.76 | 1,069.86 |
| map | retained | 10,000 | find_miss_full | 10,000 / entries | 1 | 9,796,741 | 9,712,259 | 979.67 | 971.23 |
| map | retained | 10,000 | first | 1 / calls | 1 | 192,015 | 107,533 | 192,015 | 107,533 |
| map | retained | 10,000 | fold | 10,000 / entries | 1 | 10,616,556 | 10,532,074 | 1,061.66 | 1,053.21 |
| map | retained | 10,000 | for_each | 10,000 / entries | 1 | 9,886,016 | 9,801,534 | 988.60 | 980.15 |
| map | retained | 10,000 | from_iter | 10,000 / entries | 1 | 235,541,675 | 235,453,978 | 23,554.17 | 23,545.40 |
| map | retained | 10,000 | get_hit_batch32 | 32 / entries | 1 | 1,219,773 | 1,135,416 | 38,117.91 | 35,481.75 |
| map | retained | 10,000 | get_hit_single | 1 / entries | 1 | 419,139 | 334,657 | 419,139 | 334,657 |
| map | retained | 10,000 | get_key_value_hit | 1 / entries | 1 | 419,479 | 334,749 | 419,479 | 334,749 |
| map | retained | 10,000 | get_key_value_miss | 1 / entries | 1 | 339,083 | 254,353 | 339,083 | 254,353 |
| map | retained | 10,000 | get_miss_single | 1 / entries | 1 | 338,735 | 254,253 | 338,735 | 254,253 |
| map | retained | 10,000 | insert_existing_single | 1 / entries | 1 | 670,242 | 584,475 | 670,242 | 584,475 |
| map | retained | 10,000 | insert_new_single | 1 / entries | 1 | 672,746 | 586,979 | 672,746 | 586,979 |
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
| map | retained | 10,000 | new | 1 / calls | 1 | 242,481 | 155,182 | 242,481 | 155,182 |
| map | retained | 10,000 | pop_first | 1 / entries | 1 | 294,513 | 208,746 | 294,513 | 208,746 |
| map | retained | 10,000 | pop_last | 1 / entries | 1 | 532,705 | 446,938 | 532,705 | 446,938 |
| map | retained | 10,000 | populate | 10,000 / entry | 20 | 244,532,301 | 242,792,704 | 24,453.23 | 24,279.27 |
| map | retained | 10,000 | put_existing_single | 1 / entries | 1 | 669,552 | 583,785 | 669,552 | 583,785 |
| map | retained | 10,000 | put_new_single | 1 / entries | 1 | 672,056 | 586,289 | 672,056 | 586,289 |
| map | retained | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 658,216 | 573,486 | 20,569.25 | 17,921.44 |
| map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 629,679 | 545,197 | 19,677.47 | 17,037.41 |
| map | retained | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 480,371 | 395,641 | 15,011.59 | 12,363.78 |
| map | retained | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 451,749 | 367,019 | 14,117.16 | 11,469.34 |
| map | retained | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 657,032 | 572,302 | 20,532.25 | 17,884.44 |
| map | retained | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 628,365 | 543,635 | 19,636.41 | 16,988.59 |
| map | retained | 10,000 | remove_hit_single | 1 / entries | 1 | 529,281 | 443,514 | 529,281 | 443,514 |
| map | retained | 10,000 | remove_miss_single | 1 / entries | 1 | 358,750 | 272,983 | 358,750 | 272,983 |
| map | retained | 10,000 | replace_hit_single | 1 / entries | 1 | 663,998 | 578,231 | 663,998 | 578,231 |
| map | retained | 10,000 | replace_miss_single | 1 / entries | 1 | 340,725 | 254,958 | 340,725 | 254,958 |
| map | retained | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 497,350,969 | 496,493,299 | 49,735.10 | 49,649.33 |
| map | retained | 10,000 | retain_budget32 | 32 / entries | 1 | 1,936,647 | 1,850,880 | 60,520.22 | 57,840 |
| map | retained | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 394,320 | 309,838 | 12,322.50 | 9,682.44 |
| map | retained | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 567,237 | 482,755 | 17,726.16 | 15,086.09 |
| map | retained | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 393,834 | 309,352 | 12,307.31 | 9,667.25 |
| map | retained | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 393,824 | 309,342 | 12,307 | 9,666.94 |
| map | retained | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 566,597 | 482,115 | 17,706.16 | 15,066.09 |
| map | retained | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 566,206 | 481,724 | 17,693.94 | 15,053.88 |
| map | retained | 10,000 | storage | 1 / calls | 1 | 92,726 | 8,363 | 92,726 | 8,363 |
| map | retained | 10,000 | swap_existing_single | 1 / entries | 1 | 670,674 | 584,907 | 670,674 | 584,907 |
| map | retained | 10,000 | swap_new_single | 1 / entries | 1 | 672,798 | 587,031 | 672,798 | 587,031 |
| map | retained | 10,000 | take_entry_hit_single | 1 / entries | 1 | 609,895 | 524,128 | 609,895 | 524,128 |
| map | retained | 10,000 | take_entry_miss_single | 1 / entries | 1 | 358,736 | 272,969 | 358,736 | 272,969 |
| map | retained | 10,000 | take_hit_single | 1 / entries | 1 | 609,688 | 523,921 | 609,688 | 523,921 |
| map | retained | 10,000 | take_miss_single | 1 / entries | 1 | 358,750 | 272,983 | 358,750 | 272,983 |
| map | retained | 10,000 | try_extend_new32 | 32 / entries | 1 | 1,464,907 | 1,379,140 | 45,778.34 | 43,098.12 |
| map | retained | 10,000 | try_fold_full | 10,000 / entries | 1 | 19,786,922 | 19,702,440 | 1,978.69 | 1,970.24 |
| map | retained | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 332,422 | 247,940 | 10,388.19 | 7,748.12 |
| map | retained | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 450,463 | 365,981 | 14,076.97 | 11,436.91 |
| map | retained | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 623,495 | 539,013 | 19,484.22 | 16,844.16 |
| map | retained | 10,000 | upsert_existing_single | 1 / entries | 1 | 664,034 | 578,267 | 664,034 | 578,267 |
| map | retained | 10,000 | upsert_new_single | 1 / entries | 1 | 677,603 | 591,836 | 677,603 | 591,836 |
| map | retained | 10,000 | values_full | 10,000 / entries | 1 | 9,956,140 | 9,871,658 | 995.61 | 987.17 |
| map | retained | 10,000 | values_prefix32 | 32 / entries | 1 | 300,184 | 215,702 | 9,380.75 | 6,740.69 |
| map | retained | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 623,558 | 539,076 | 19,486.19 | 16,846.12 |
| map | retained | 100,000 | all_false_first | 1 / entries | 1 | 190,345 | 105,863 | 190,345 | 105,863 |
| map | retained | 100,000 | all_true_full | 100,000 / entries | 1 | 95,313,067 | 95,228,585 | 953.13 | 952.29 |
| map | retained | 100,000 | any_first | 1 / entries | 1 | 190,374 | 105,892 | 190,374 | 105,892 |
| map | retained | 100,000 | any_miss_full | 100,000 / entries | 1 | 96,213,088 | 96,128,606 | 962.13 | 961.29 |
| map | retained | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 2,780,447,755 | 2,772,042,589 | 27,804.48 | 27,720.43 |
| map | retained | 100,000 | clear_budget32 | 32 / entries | 1 | 1,943,680 | 1,857,913 | 60,740 | 58,059.78 |
| map | retained | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 795,283 | 710,801 | 24,852.59 | 22,212.53 |
| map | retained | 100,000 | contains_key_hit | 1 / entries | 1 | 339,430 | 254,700 | 339,430 | 254,700 |
| map | retained | 100,000 | contains_key_miss | 1 / entries | 1 | 339,306 | 254,576 | 339,306 | 254,576 |
| map | retained | 100,000 | copied | 100,000 / entries | 1 | 1,178,718,970 | 1,178,631,310 | 11,787.19 | 11,786.31 |
| map | retained | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 3,013,578,731 | 3,005,173,565 | 30,135.79 | 30,051.74 |
| map | retained | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 535,514 | 451,032 | 16,734.81 | 14,094.75 |
| map | retained | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 788,715 | 704,233 | 24,647.34 | 22,007.28 |
| map | retained | 100,000 | edit_hit_single | 1 / entries | 1 | 583,694 | 497,927 | 583,694 | 497,927 |
| map | retained | 100,000 | edit_miss_single | 1 / entries | 1 | 340,940 | 255,173 | 340,940 | 255,173 |
| map | retained | 100,000 | extend_existing32 | 32 / entries | 1 | 8,162,131 | 8,076,364 | 255,066.59 | 252,386.38 |
| map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 1,474,924 | 1,389,157 | 46,091.38 | 43,411.16 |
| map | retained | 100,000 | extend_new32 | 32 / entries | 1 | 2,083,533 | 1,997,766 | 65,110.41 | 62,430.19 |
| map | retained | 100,000 | filter_map_half | 100,000 / entries | 1 | 1,262,100,099 | 1,262,012,439 | 12,621.00 | 12,620.12 |
| map | retained | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 1,791,236,112 | 1,782,830,946 | 17,912.36 | 17,828.31 |
| map | retained | 100,000 | find_first | 1 / entries | 1 | 190,364 | 105,882 | 190,364 | 105,882 |
| map | retained | 100,000 | find_last | 100,000 / entries | 1 | 96,112,924 | 96,028,442 | 961.13 | 960.28 |
| map | retained | 100,000 | find_middle | 50,001 / entries | 1 | 52,514,332 | 52,429,850 | 1,050.27 | 1,048.58 |
| map | retained | 100,000 | find_miss_full | 100,000 / entries | 1 | 96,113,071 | 96,028,589 | 961.13 | 960.29 |
| map | retained | 100,000 | first | 1 / calls | 1 | 190,845 | 106,363 | 190,845 | 106,363 |
| map | retained | 100,000 | fold | 100,000 / entries | 1 | 104,312,886 | 104,228,404 | 1,043.13 | 1,042.28 |
| map | retained | 100,000 | for_each | 100,000 / entries | 1 | 97,012,346 | 96,927,864 | 970.12 | 969.28 |
| map | retained | 100,000 | from_iter | 100,000 / entries | 1 | 2,407,457,944 | 2,407,370,247 | 24,074.58 | 24,073.70 |
| map | retained | 100,000 | get_hit_batch32 | 32 / entries | 1 | 4,425,371 | 4,341,014 | 138,292.84 | 135,656.69 |
| map | retained | 100,000 | get_hit_single | 1 / entries | 1 | 419,399 | 334,917 | 419,399 | 334,917 |
| map | retained | 100,000 | get_key_value_hit | 1 / entries | 1 | 419,739 | 335,009 | 419,739 | 335,009 |
| map | retained | 100,000 | get_key_value_miss | 1 / entries | 1 | 339,229 | 254,499 | 339,229 | 254,499 |
| map | retained | 100,000 | get_miss_single | 1 / entries | 1 | 338,881 | 254,399 | 338,881 | 254,399 |
| map | retained | 100,000 | insert_existing_single | 1 / entries | 1 | 671,000 | 585,233 | 671,000 | 585,233 |
| map | retained | 100,000 | insert_new_single | 1 / entries | 1 | 672,381 | 586,614 | 672,381 | 586,614 |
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
| map | retained | 100,000 | new | 1 / calls | 1 | 242,481 | 155,182 | 242,481 | 155,182 |
| map | retained | 100,000 | pop_first | 1 / entries | 1 | 290,601 | 204,834 | 290,601 | 204,834 |
| map | retained | 100,000 | pop_last | 1 / entries | 1 | 536,329 | 450,562 | 536,329 | 450,562 |
| map | retained | 100,000 | populate | 100,000 / entry | 196 | 4,073,095,724 | 4,056,039,988 | 40,730.96 | 40,560.40 |
| map | retained | 100,000 | put_existing_single | 1 / entries | 1 | 670,310 | 584,543 | 670,310 | 584,543 |
| map | retained | 100,000 | put_new_single | 1 / entries | 1 | 671,691 | 585,924 | 671,691 | 585,924 |
| map | retained | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 834,186 | 749,456 | 26,068.31 | 23,420.50 |
| map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 794,222 | 709,740 | 24,819.44 | 22,179.38 |
| map | retained | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 576,063 | 491,333 | 18,001.97 | 15,354.16 |
| map | retained | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 536,253 | 451,523 | 16,757.91 | 14,110.09 |
| map | retained | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 833,640 | 748,910 | 26,051.25 | 23,403.44 |
| map | retained | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 792,869 | 708,139 | 24,777.16 | 22,129.34 |
| map | retained | 100,000 | remove_hit_single | 1 / entries | 1 | 544,745 | 458,978 | 544,745 | 458,978 |
| map | retained | 100,000 | remove_miss_single | 1 / entries | 1 | 355,753 | 269,986 | 355,753 | 269,986 |
| map | retained | 100,000 | replace_hit_single | 1 / entries | 1 | 664,258 | 578,491 | 664,258 | 578,491 |
| map | retained | 100,000 | replace_miss_single | 1 / entries | 1 | 340,871 | 255,104 | 340,871 | 255,104 |
| map | retained | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 5,884,299,472 | 5,875,894,306 | 58,842.99 | 58,758.94 |
| map | retained | 100,000 | retain_budget32 | 32 / entries | 1 | 2,026,303 | 1,940,536 | 63,321.97 | 60,641.75 |
| map | retained | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 491,905 | 407,423 | 15,372.03 | 12,731.97 |
| map | retained | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 664,860 | 580,378 | 20,776.88 | 18,136.81 |
| map | retained | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 491,419 | 406,937 | 15,356.84 | 12,716.78 |
| map | retained | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 491,409 | 406,927 | 15,356.53 | 12,716.47 |
| map | retained | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 663,225 | 578,743 | 20,725.78 | 18,085.72 |
| map | retained | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 663,829 | 579,347 | 20,744.66 | 18,104.59 |
| map | retained | 100,000 | storage | 1 / calls | 1 | 92,726 | 8,363 | 92,726 | 8,363 |
| map | retained | 100,000 | swap_existing_single | 1 / entries | 1 | 671,432 | 585,665 | 671,432 | 585,665 |
| map | retained | 100,000 | swap_new_single | 1 / entries | 1 | 672,433 | 586,666 | 672,433 | 586,666 |
| map | retained | 100,000 | take_entry_hit_single | 1 / entries | 1 | 625,418 | 539,651 | 625,418 | 539,651 |
| map | retained | 100,000 | take_entry_miss_single | 1 / entries | 1 | 356,226 | 270,459 | 356,226 | 270,459 |
| map | retained | 100,000 | take_hit_single | 1 / entries | 1 | 625,152 | 539,385 | 625,152 | 539,385 |
| map | retained | 100,000 | take_miss_single | 1 / entries | 1 | 355,753 | 269,986 | 355,753 | 269,986 |
| map | retained | 100,000 | try_extend_new32 | 32 / entries | 1 | 2,090,254 | 2,004,487 | 65,320.44 | 62,640.22 |
| map | retained | 100,000 | try_fold_full | 100,000 / entries | 1 | 196,013,252 | 195,928,770 | 1,960.13 | 1,959.29 |
| map | retained | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 402,777 | 318,295 | 12,586.78 | 9,946.72 |
| map | retained | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 535,006 | 450,524 | 16,718.94 | 14,078.88 |
| map | retained | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 788,392 | 703,910 | 24,637.25 | 21,997.19 |
| map | retained | 100,000 | upsert_existing_single | 1 / entries | 1 | 664,294 | 578,527 | 664,294 | 578,527 |
| map | retained | 100,000 | upsert_new_single | 1 / entries | 1 | 677,384 | 591,617 | 677,384 | 591,617 |
| map | retained | 100,000 | values_full | 100,000 / entries | 1 | 97,712,470 | 97,627,988 | 977.12 | 976.28 |
| map | retained | 100,000 | values_prefix32 | 32 / entries | 1 | 370,539 | 286,057 | 11,579.34 | 8,939.28 |
| map | retained | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 788,225 | 703,743 | 24,632.03 | 21,991.97 |
| map | stable | 100 | all_false_first | 1 / entries | 1 | 201,688 | 117,128 | 201,688 | 117,128 |
| map | stable | 100 | all_true_full | 100 / entries | 1 | 278,990 | 194,430 | 2,789.90 | 1,944.30 |
| map | stable | 100 | any_first | 1 / entries | 1 | 201,717 | 117,157 | 201,717 | 117,157 |
| map | stable | 100 | any_miss_full | 100 / entries | 1 | 279,911 | 195,351 | 2,799.11 | 1,953.51 |
| map | stable | 100 | clear_all_bounded1024 | 100 / entries | 1 | 1,446,605 | 1,360,499 | 14,466.05 | 13,604.99 |
| map | stable | 100 | clear_budget32 | 32 / entries | 1 | 829,092 | 742,986 | 25,909.12 | 23,218.31 |
| map | stable | 100 | collect_seek75_page32 | 25 / entries | 1 | 228,176 | 143,631 | 9,127.04 | 5,745.24 |
| map | stable | 100 | contains_key_hit | 1 / entries | 1 | 107,204 | 22,644 | 107,204 | 22,644 |
| map | stable | 100 | contains_key_miss | 1 / entries | 1 | 107,100 | 22,540 | 107,100 | 22,540 |
| map | stable | 100 | copied | 100 / entries | 1 | 1,496,750 | 1,408,745 | 14,967.50 | 14,087.45 |
| map | stable | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 2,729,475 | 2,643,369 | 27,294.75 | 26,433.69 |
| map | stable | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 212,635 | 128,075 | 8,505.40 | 5,123 |
| map | stable | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 222,163 | 137,603 | 8,886.52 | 5,504.12 |
| map | stable | 100 | edit_hit_single | 1 / entries | 1 | 352,052 | 265,946 | 352,052 | 265,946 |
| map | stable | 100 | edit_miss_single | 1 / entries | 1 | 109,533 | 23,427 | 109,533 | 23,427 |
| map | stable | 100 | extend_existing32 | 32 / entries | 1 | 847,166 | 761,060 | 26,473.94 | 23,783.12 |
| map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 881,558 | 795,452 | 27,548.69 | 24,857.88 |
| map | stable | 100 | extend_new32 | 32 / entries | 1 | 1,108,620 | 1,022,514 | 34,644.38 | 31,953.56 |
| map | stable | 100 | filter_map_half | 100 / entries | 1 | 1,567,339 | 1,479,334 | 15,673.39 | 14,793.34 |
| map | stable | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 1,511,859 | 1,425,753 | 15,118.59 | 14,257.53 |
| map | stable | 100 | find_first | 1 / entries | 1 | 201,707 | 117,147 | 201,707 | 117,147 |
| map | stable | 100 | find_last | 100 / entries | 1 | 279,647 | 195,087 | 2,796.47 | 1,950.87 |
| map | stable | 100 | find_middle | 51 / entries | 1 | 238,168 | 153,608 | 4,669.96 | 3,011.92 |
| map | stable | 100 | find_miss_full | 100 / entries | 1 | 279,794 | 195,234 | 2,797.94 | 1,952.34 |
| map | stable | 100 | first | 1 / calls | 1 | 202,188 | 117,628 | 202,188 | 117,628 |
| map | stable | 100 | fold | 100 / entries | 1 | 287,818 | 203,258 | 2,878.18 | 2,032.58 |
| map | stable | 100 | for_each | 100 / entries | 1 | 279,978 | 195,418 | 2,799.78 | 1,954.18 |
| map | stable | 100 | from_iter | 100 / entries | 1 | 2,586,478 | 2,498,473 | 25,864.78 | 24,984.73 |
| map | stable | 100 | get_hit_batch32 | 32 / entries | 1 | 446,053 | 361,594 | 13,939.16 | 11,299.81 |
| map | stable | 100 | get_hit_single | 1 / entries | 1 | 187,766 | 103,206 | 187,766 | 103,206 |
| map | stable | 100 | get_key_value_hit | 1 / entries | 1 | 187,621 | 103,061 | 187,621 | 103,061 |
| map | stable | 100 | get_key_value_miss | 1 / entries | 1 | 107,028 | 22,468 | 107,028 | 22,468 |
| map | stable | 100 | get_miss_single | 1 / entries | 1 | 107,165 | 22,605 | 107,165 | 22,605 |
| map | stable | 100 | insert_existing_single | 1 / entries | 1 | 357,338 | 271,232 | 357,338 | 271,232 |
| map | stable | 100 | insert_new_single | 1 / entries | 1 | 359,144 | 273,038 | 359,144 | 273,038 |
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
| map | stable | 100 | new | 1 / calls | 1 | 399,680 | 312,076 | 399,680 | 312,076 |
| map | stable | 100 | pop_first | 1 / entries | 1 | 387,227 | 301,121 | 387,227 | 301,121 |
| map | stable | 100 | pop_last | 1 / entries | 1 | 380,121 | 294,015 | 380,121 | 294,015 |
| map | stable | 100 | populate | 100 / entry | 1 | 2,592,350 | 2,506,453 | 25,923.50 | 25,064.53 |
| map | stable | 100 | put_existing_single | 1 / entries | 1 | 356,648 | 270,542 | 356,648 | 270,542 |
| map | stable | 100 | put_new_single | 1 / entries | 1 | 358,454 | 272,348 | 358,454 | 272,348 |
| map | stable | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 235,505 | 150,945 | 9,420.20 | 6,037.80 |
| map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 229,950 | 145,390 | 9,198 | 5,815.60 |
| map | stable | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 218,746 | 134,201 | 8,749.84 | 5,368.04 |
| map | stable | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 213,475 | 128,915 | 8,539 | 5,156.60 |
| map | stable | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 234,284 | 149,739 | 9,371.36 | 5,989.56 |
| map | stable | 100 | read_page_seek75_page32 | 25 / entries | 1 | 228,976 | 144,416 | 9,159.04 | 5,776.64 |
| map | stable | 100 | remove_hit_single | 1 / entries | 1 | 464,605 | 378,499 | 464,605 | 378,499 |
| map | stable | 100 | remove_miss_single | 1 / entries | 1 | 124,561 | 38,455 | 124,561 | 38,455 |
| map | stable | 100 | replace_hit_single | 1 / entries | 1 | 352,523 | 266,417 | 352,523 | 266,417 |
| map | stable | 100 | replace_miss_single | 1 / entries | 1 | 109,464 | 23,358 | 109,464 | 23,358 |
| map | stable | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,663,349 | 4,577,243 | 46,633.49 | 45,772.43 |
| map | stable | 100 | retain_budget32 | 32 / entries | 1 | 1,201,918 | 1,115,812 | 37,559.94 | 34,869.12 |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 216,016 | 131,456 | 6,750.50 | 4,108 |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 227,901 | 143,356 | 7,121.91 | 4,479.88 |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 215,530 | 130,970 | 6,735.31 | 4,092.81 |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 215,520 | 130,960 | 6,735 | 4,092.50 |
| map | stable | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 227,003 | 142,458 | 7,093.84 | 4,451.81 |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 226,870 | 142,325 | 7,089.69 | 4,447.66 |
| map | stable | 100 | storage | 1 / calls | 1 | 93,754 | 9,079 | 93,754 | 9,079 |
| map | stable | 100 | swap_existing_single | 1 / entries | 1 | 357,872 | 271,766 | 357,872 | 271,766 |
| map | stable | 100 | swap_new_single | 1 / entries | 1 | 359,195 | 273,089 | 359,195 | 273,089 |
| map | stable | 100 | take_entry_hit_single | 1 / entries | 1 | 465,324 | 379,218 | 465,324 | 379,218 |
| map | stable | 100 | take_entry_miss_single | 1 / entries | 1 | 124,535 | 38,429 | 124,535 | 38,429 |
| map | stable | 100 | take_hit_single | 1 / entries | 1 | 465,114 | 379,008 | 465,114 | 379,008 |
| map | stable | 100 | take_miss_single | 1 / entries | 1 | 124,560 | 38,454 | 124,560 | 38,454 |
| map | stable | 100 | try_extend_new32 | 32 / entries | 1 | 1,107,892 | 1,021,786 | 34,621.62 | 31,930.81 |
| map | stable | 100 | try_fold_full | 100 / entries | 1 | 379,884 | 295,324 | 3,798.84 | 2,953.24 |
| map | stable | 100 | try_fold_prefix32 | 32 / entries | 1 | 254,046 | 169,486 | 7,938.94 | 5,296.44 |
| map | stable | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 212,156 | 127,596 | 8,486.24 | 5,103.84 |
| map | stable | 100 | try_next_seek75_page32 | 25 / entries | 1 | 221,837 | 137,277 | 8,873.48 | 5,491.08 |
| map | stable | 100 | upsert_existing_single | 1 / entries | 1 | 352,559 | 266,453 | 352,559 | 266,453 |
| map | stable | 100 | upsert_new_single | 1 / entries | 1 | 366,933 | 280,827 | 366,933 | 280,827 |
| map | stable | 100 | values_full | 100 / entries | 1 | 280,802 | 196,242 | 2,808.02 | 1,962.42 |
| map | stable | 100 | values_prefix32 | 32 / entries | 1 | 221,808 | 137,248 | 6,931.50 | 4,289 |
| map | stable | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 221,690 | 137,130 | 8,867.60 | 5,485.20 |
| map | stable | 10,000 | all_false_first | 1 / entries | 1 | 204,543 | 119,959 | 204,543 | 119,959 |
| map | stable | 10,000 | all_true_full | 10,000 / entries | 1 | 10,126,685 | 10,042,101 | 1,012.67 | 1,004.21 |
| map | stable | 10,000 | any_first | 1 / entries | 1 | 204,572 | 119,988 | 204,572 | 119,988 |
| map | stable | 10,000 | any_miss_full | 10,000 / entries | 1 | 10,216,706 | 10,132,122 | 1,021.67 | 1,013.21 |
| map | stable | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 165,637,674 | 164,776,614 | 16,563.77 | 16,477.66 |
| map | stable | 10,000 | clear_budget32 | 32 / entries | 1 | 1,369,689 | 1,283,583 | 42,802.78 | 40,111.97 |
| map | stable | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 164,668 | 80,084 | 5,145.88 | 2,502.62 |
| map | stable | 10,000 | contains_key_hit | 1 / entries | 1 | 112,290 | 27,458 | 112,290 | 27,458 |
| map | stable | 10,000 | contains_key_miss | 1 / entries | 1 | 112,280 | 27,448 | 112,280 | 27,448 |
| map | stable | 10,000 | copied | 10,000 / entries | 1 | 114,082,946 | 113,994,925 | 11,408.29 | 11,399.49 |
| map | stable | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 324,788,104 | 323,927,044 | 32,478.81 | 32,392.70 |
| map | stable | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 145,653 | 61,069 | 4,551.66 | 1,908.41 |
| map | stable | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 158,466 | 73,882 | 4,952.06 | 2,308.81 |
| map | stable | 10,000 | edit_hit_single | 1 / entries | 1 | 356,939 | 270,833 | 356,939 | 270,833 |
| map | stable | 10,000 | edit_miss_single | 1 / entries | 1 | 114,289 | 28,183 | 114,289 | 28,183 |
| map | stable | 10,000 | extend_existing32 | 32 / entries | 1 | 2,961,839 | 2,875,733 | 92,557.47 | 89,866.66 |
| map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 1,558,307 | 1,472,201 | 48,697.09 | 46,006.28 |
| map | stable | 10,000 | extend_new32 | 32 / entries | 1 | 1,861,427 | 1,775,321 | 58,169.59 | 55,478.78 |
| map | stable | 10,000 | filter_map_half | 10,000 / entries | 1 | 151,436,226 | 151,348,205 | 15,143.62 | 15,134.82 |
| map | stable | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 164,845,163 | 163,984,103 | 16,484.52 | 16,398.41 |
| map | stable | 10,000 | find_first | 1 / entries | 1 | 204,562 | 119,978 | 204,562 | 119,978 |
| map | stable | 10,000 | find_last | 10,000 / entries | 1 | 10,206,542 | 10,121,958 | 1,020.65 | 1,012.20 |
| map | stable | 10,000 | find_middle | 5,001 / entries | 1 | 5,684,972 | 5,600,388 | 1,136.77 | 1,119.85 |
| map | stable | 10,000 | find_miss_full | 10,000 / entries | 1 | 10,206,689 | 10,122,105 | 1,020.67 | 1,012.21 |
| map | stable | 10,000 | first | 1 / calls | 1 | 205,043 | 120,459 | 205,043 | 120,459 |
| map | stable | 10,000 | fold | 10,000 / entries | 1 | 11,026,504 | 10,941,920 | 1,102.65 | 1,094.19 |
| map | stable | 10,000 | for_each | 10,000 / entries | 1 | 10,295,964 | 10,211,380 | 1,029.60 | 1,021.14 |
| map | stable | 10,000 | from_iter | 10,000 / entries | 1 | 302,386,735 | 302,298,688 | 30,238.67 | 30,229.87 |
| map | stable | 10,000 | get_hit_batch32 | 32 / entries | 1 | 1,395,478 | 1,311,019 | 43,608.69 | 40,969.34 |
| map | stable | 10,000 | get_hit_single | 1 / entries | 1 | 112,358 | 27,774 | 112,358 | 27,774 |
| map | stable | 10,000 | get_key_value_hit | 1 / entries | 1 | 112,702 | 27,870 | 112,702 | 27,870 |
| map | stable | 10,000 | get_key_value_miss | 1 / entries | 1 | 112,203 | 27,371 | 112,203 | 27,371 |
| map | stable | 10,000 | get_miss_single | 1 / entries | 1 | 111,851 | 27,267 | 111,851 | 27,267 |
| map | stable | 10,000 | insert_existing_single | 1 / entries | 1 | 523,536 | 437,430 | 523,536 | 437,430 |
| map | stable | 10,000 | insert_new_single | 1 / entries | 1 | 526,040 | 439,934 | 526,040 | 439,934 |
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
| map | stable | 10,000 | new | 1 / calls | 1 | 399,727 | 312,105 | 399,727 | 312,105 |
| map | stable | 10,000 | pop_first | 1 / entries | 1 | 388,018 | 301,912 | 388,018 | 301,912 |
| map | stable | 10,000 | pop_last | 1 / entries | 1 | 386,210 | 300,104 | 386,210 | 300,104 |
| map | stable | 10,000 | populate | 10,000 / entry | 20 | 304,040,503 | 302,293,901 | 30,404.05 | 30,229.39 |
| map | stable | 10,000 | put_existing_single | 1 / entries | 1 | 522,846 | 436,740 | 522,846 | 436,740 |
| map | stable | 10,000 | put_new_single | 1 / entries | 1 | 525,350 | 439,244 | 525,350 | 439,244 |
| map | stable | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 356,287 | 271,341 | 11,133.97 | 8,479.41 |
| map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 327,653 | 243,069 | 10,239.16 | 7,595.91 |
| map | stable | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 175,146 | 90,200 | 5,473.31 | 2,818.75 |
| map | stable | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 146,435 | 61,603 | 4,576.09 | 1,925.09 |
| map | stable | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 355,103 | 270,157 | 11,096.97 | 8,442.41 |
| map | stable | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 326,347 | 241,515 | 10,198.34 | 7,547.34 |
| map | stable | 10,000 | remove_hit_single | 1 / entries | 1 | 382,683 | 296,577 | 382,683 | 296,577 |
| map | stable | 10,000 | remove_miss_single | 1 / entries | 1 | 132,245 | 46,139 | 132,245 | 46,139 |
| map | stable | 10,000 | replace_hit_single | 1 / entries | 1 | 517,410 | 431,304 | 517,410 | 431,304 |
| map | stable | 10,000 | replace_miss_single | 1 / entries | 1 | 114,220 | 28,114 | 114,220 | 28,114 |
| map | stable | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 552,229,039 | 551,367,979 | 55,222.90 | 55,136.80 |
| map | stable | 10,000 | retain_budget32 | 32 / entries | 1 | 2,279,017 | 2,192,911 | 71,219.28 | 68,528.47 |
| map | stable | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 168,223 | 83,639 | 5,256.97 | 2,613.72 |
| map | stable | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 180,964 | 96,380 | 5,655.12 | 3,011.88 |
| map | stable | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 167,737 | 83,153 | 5,241.78 | 2,598.53 |
| map | stable | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 167,727 | 83,143 | 5,241.47 | 2,598.22 |
| map | stable | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 180,320 | 95,736 | 5,635 | 2,991.75 |
| map | stable | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 179,933 | 95,349 | 5,622.91 | 2,979.66 |
| map | stable | 10,000 | storage | 1 / calls | 1 | 93,765 | 9,079 | 93,765 | 9,079 |
| map | stable | 10,000 | swap_existing_single | 1 / entries | 1 | 524,071 | 437,965 | 524,071 | 437,965 |
| map | stable | 10,000 | swap_new_single | 1 / entries | 1 | 526,092 | 439,986 | 526,092 | 439,986 |
| map | stable | 10,000 | take_entry_hit_single | 1 / entries | 1 | 383,404 | 297,298 | 383,404 | 297,298 |
| map | stable | 10,000 | take_entry_miss_single | 1 / entries | 1 | 132,235 | 46,129 | 132,235 | 46,129 |
| map | stable | 10,000 | take_hit_single | 1 / entries | 1 | 383,193 | 297,087 | 383,193 | 297,087 |
| map | stable | 10,000 | take_miss_single | 1 / entries | 1 | 132,245 | 46,139 | 132,245 | 46,139 |
| map | stable | 10,000 | try_extend_new32 | 32 / entries | 1 | 1,867,885 | 1,781,779 | 58,371.41 | 55,680.59 |
| map | stable | 10,000 | try_fold_full | 10,000 / entries | 1 | 20,196,870 | 20,112,286 | 2,019.69 | 2,011.23 |
| map | stable | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 266,145 | 181,561 | 8,317.03 | 5,673.78 |
| map | stable | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 145,145 | 60,561 | 4,535.78 | 1,892.53 |
| map | stable | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 157,913 | 73,329 | 4,934.78 | 2,291.53 |
| map | stable | 10,000 | upsert_existing_single | 1 / entries | 1 | 517,446 | 431,340 | 517,446 | 431,340 |
| map | stable | 10,000 | upsert_new_single | 1 / entries | 1 | 698,604 | 612,498 | 698,604 | 612,498 |
| map | stable | 10,000 | values_full | 10,000 / entries | 1 | 10,366,088 | 10,281,504 | 1,036.61 | 1,028.15 |
| map | stable | 10,000 | values_prefix32 | 32 / entries | 1 | 233,907 | 149,323 | 7,309.59 | 4,666.34 |
| map | stable | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 157,976 | 73,392 | 4,936.75 | 2,293.50 |
| map | stable | 100,000 | all_false_first | 1 / entries | 1 | 203,373 | 118,789 | 203,373 | 118,789 |
| map | stable | 100,000 | all_true_full | 100,000 / entries | 1 | 98,518,305 | 98,433,721 | 985.18 | 984.34 |
| map | stable | 100,000 | any_first | 1 / entries | 1 | 203,402 | 118,818 | 203,402 | 118,818 |
| map | stable | 100,000 | any_miss_full | 100,000 / entries | 1 | 99,418,326 | 99,333,742 | 994.18 | 993.34 |
| map | stable | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 2,898,640,417 | 2,890,202,029 | 28,986.40 | 28,902.02 |
| map | stable | 100,000 | clear_budget32 | 32 / entries | 1 | 2,153,427 | 2,067,321 | 67,294.59 | 64,603.78 |
| map | stable | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 169,701 | 85,117 | 5,303.16 | 2,659.91 |
| map | stable | 100,000 | contains_key_hit | 1 / entries | 1 | 112,550 | 27,718 | 112,550 | 27,718 |
| map | stable | 100,000 | contains_key_miss | 1 / entries | 1 | 112,426 | 27,594 | 112,426 | 27,594 |
| map | stable | 100,000 | copied | 100,000 / entries | 1 | 1,147,938,092 | 1,147,850,071 | 11,479.38 | 11,478.50 |
| map | stable | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 3,325,110,029 | 3,316,671,641 | 33,251.10 | 33,166.72 |
| map | stable | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 150,196 | 65,612 | 4,693.62 | 2,050.38 |
| map | stable | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 163,133 | 78,549 | 5,097.91 | 2,454.66 |
| map | stable | 100,000 | edit_hit_single | 1 / entries | 1 | 357,199 | 271,093 | 357,199 | 271,093 |
| map | stable | 100,000 | edit_miss_single | 1 / entries | 1 | 114,435 | 28,329 | 114,435 | 28,329 |
| map | stable | 100,000 | extend_existing32 | 32 / entries | 1 | 7,768,130 | 7,682,024 | 242,754.06 | 240,063.25 |
| map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 1,720,923 | 1,634,817 | 53,778.84 | 51,088.03 |
| map | stable | 100,000 | extend_new32 | 32 / entries | 1 | 2,489,001 | 2,402,895 | 77,781.28 | 75,090.47 |
| map | stable | 100,000 | filter_map_half | 100,000 / entries | 1 | 1,627,952,856 | 1,627,864,835 | 16,279.53 | 16,278.65 |
| map | stable | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 1,721,125,825 | 1,712,687,437 | 17,211.26 | 17,126.87 |
| map | stable | 100,000 | find_first | 1 / entries | 1 | 203,392 | 118,808 | 203,392 | 118,808 |
| map | stable | 100,000 | find_last | 100,000 / entries | 1 | 99,318,162 | 99,233,578 | 993.18 | 992.34 |
| map | stable | 100,000 | find_middle | 50,001 / entries | 1 | 54,164,855 | 54,080,271 | 1,083.28 | 1,081.58 |
| map | stable | 100,000 | find_miss_full | 100,000 / entries | 1 | 99,318,309 | 99,233,725 | 993.18 | 992.34 |
| map | stable | 100,000 | first | 1 / calls | 1 | 203,873 | 119,289 | 203,873 | 119,289 |
| map | stable | 100,000 | fold | 100,000 / entries | 1 | 107,518,124 | 107,433,540 | 1,075.18 | 1,074.34 |
| map | stable | 100,000 | for_each | 100,000 / entries | 1 | 100,217,584 | 100,133,000 | 1,002.18 | 1,001.33 |
| map | stable | 100,000 | from_iter | 100,000 / entries | 1 | 3,140,096,189 | 3,140,008,142 | 31,400.96 | 31,400.08 |
| map | stable | 100,000 | get_hit_batch32 | 32 / entries | 1 | 1,401,076 | 1,316,617 | 43,783.62 | 41,144.28 |
| map | stable | 100,000 | get_hit_single | 1 / entries | 1 | 112,618 | 28,034 | 112,618 | 28,034 |
| map | stable | 100,000 | get_key_value_hit | 1 / entries | 1 | 112,962 | 28,130 | 112,962 | 28,130 |
| map | stable | 100,000 | get_key_value_miss | 1 / entries | 1 | 112,349 | 27,517 | 112,349 | 27,517 |
| map | stable | 100,000 | get_miss_single | 1 / entries | 1 | 111,997 | 27,413 | 111,997 | 27,413 |
| map | stable | 100,000 | insert_existing_single | 1 / entries | 1 | 524,294 | 438,188 | 524,294 | 438,188 |
| map | stable | 100,000 | insert_new_single | 1 / entries | 1 | 525,675 | 439,569 | 525,675 | 439,569 |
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
| map | stable | 100,000 | new | 1 / calls | 1 | 399,727 | 312,105 | 399,727 | 312,105 |
| map | stable | 100,000 | pop_first | 1 / entries | 1 | 384,106 | 298,000 | 384,106 | 298,000 |
| map | stable | 100,000 | pop_last | 1 / entries | 1 | 389,834 | 303,728 | 389,834 | 303,728 |
| map | stable | 100,000 | populate | 100,000 / entry | 196 | 4,756,453,075 | 4,739,327,502 | 47,564.53 | 47,393.28 |
| map | stable | 100,000 | put_existing_single | 1 / entries | 1 | 523,604 | 437,498 | 523,604 | 437,498 |
| map | stable | 100,000 | put_new_single | 1 / entries | 1 | 524,985 | 438,879 | 524,985 | 438,879 |
| map | stable | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 452,942 | 368,110 | 14,154.44 | 11,503.44 |
| map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 412,196 | 327,612 | 12,881.12 | 10,237.88 |
| map | stable | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 191,523 | 106,691 | 5,985.09 | 3,334.09 |
| map | stable | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 150,939 | 66,107 | 4,716.84 | 2,065.84 |
| map | stable | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 452,396 | 367,564 | 14,137.38 | 11,486.38 |
| map | stable | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 410,851 | 326,019 | 12,839.09 | 10,188.09 |
| map | stable | 100,000 | remove_hit_single | 1 / entries | 1 | 398,147 | 312,041 | 398,147 | 312,041 |
| map | stable | 100,000 | remove_miss_single | 1 / entries | 1 | 129,248 | 43,142 | 129,248 | 43,142 |
| map | stable | 100,000 | replace_hit_single | 1 / entries | 1 | 517,670 | 431,564 | 517,670 | 431,564 |
| map | stable | 100,000 | replace_miss_single | 1 / entries | 1 | 114,366 | 28,260 | 114,366 | 28,260 |
| map | stable | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 6,434,875,810 | 6,426,437,422 | 64,348.76 | 64,264.37 |
| map | stable | 100,000 | retain_budget32 | 32 / entries | 1 | 2,333,092 | 2,246,986 | 72,909.12 | 70,218.31 |
| map | stable | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 184,175 | 99,591 | 5,755.47 | 3,112.22 |
| map | stable | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 196,954 | 112,370 | 6,154.81 | 3,511.56 |
| map | stable | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 183,689 | 99,105 | 5,740.28 | 3,097.03 |
| map | stable | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 183,679 | 99,095 | 5,739.97 | 3,096.72 |
| map | stable | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 195,315 | 110,731 | 6,103.59 | 3,460.34 |
| map | stable | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 195,923 | 111,339 | 6,122.59 | 3,479.34 |
| map | stable | 100,000 | storage | 1 / calls | 1 | 93,765 | 9,079 | 93,765 | 9,079 |
| map | stable | 100,000 | swap_existing_single | 1 / entries | 1 | 524,829 | 438,723 | 524,829 | 438,723 |
| map | stable | 100,000 | swap_new_single | 1 / entries | 1 | 525,727 | 439,621 | 525,727 | 439,621 |
| map | stable | 100,000 | take_entry_hit_single | 1 / entries | 1 | 398,927 | 312,821 | 398,927 | 312,821 |
| map | stable | 100,000 | take_entry_miss_single | 1 / entries | 1 | 129,725 | 43,619 | 129,725 | 43,619 |
| map | stable | 100,000 | take_hit_single | 1 / entries | 1 | 398,657 | 312,551 | 398,657 | 312,551 |
| map | stable | 100,000 | take_miss_single | 1 / entries | 1 | 129,248 | 43,142 | 129,248 | 43,142 |
| map | stable | 100,000 | try_extend_new32 | 32 / entries | 1 | 2,495,482 | 2,409,376 | 77,983.81 | 75,293 |
| map | stable | 100,000 | try_fold_full | 100,000 / entries | 1 | 199,218,490 | 199,133,906 | 1,992.18 | 1,991.34 |
| map | stable | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 256,500 | 171,916 | 8,015.62 | 5,372.38 |
| map | stable | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 149,688 | 65,104 | 4,677.75 | 2,034.50 |
| map | stable | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 162,810 | 78,226 | 5,087.81 | 2,444.56 |
| map | stable | 100,000 | upsert_existing_single | 1 / entries | 1 | 517,706 | 431,600 | 517,706 | 431,600 |
| map | stable | 100,000 | upsert_new_single | 1 / entries | 1 | 698,385 | 612,279 | 698,385 | 612,279 |
| map | stable | 100,000 | values_full | 100,000 / entries | 1 | 100,917,708 | 100,833,124 | 1,009.18 | 1,008.33 |
| map | stable | 100,000 | values_prefix32 | 32 / entries | 1 | 224,262 | 139,678 | 7,008.19 | 4,364.94 |
| map | stable | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 162,643 | 78,059 | 5,082.59 | 2,439.34 |
| node-store | retained | 100 | contains-batch | 32 / call | 1 | 213,399 | 128,821 | 6,668.72 | 4,025.66 |
| node-store | retained | 100 | contains-missing | 1 / call | 1 | 97,710 | 13,239 | 97,710 | 13,239 |
| node-store | retained | 100 | contains-single | 1 / call | 1 | 97,530 | 13,183 | 97,530 | 13,183 |
| node-store | retained | 100 | edit-batch | 32 / call | 1 | 378,505 | 292,699 | 11,828.28 | 9,146.84 |
| node-store | retained | 100 | edit-single | 1 / call | 1 | 181,950 | 96,245 | 181,950 | 96,245 |
| node-store | retained | 100 | get-batch | 32 / call | 1 | 228,716 | 144,138 | 7,147.38 | 4,504.31 |
| node-store | retained | 100 | get-missing | 1 / call | 1 | 97,815 | 13,344 | 97,815 | 13,344 |
| node-store | retained | 100 | get-single | 1 / call | 1 | 98,038 | 13,691 | 98,038 | 13,691 |
| node-store | retained | 100 | ids-full | 100 / entry | 1 | 237,602 | 153,255 | 2,376.02 | 1,532.55 |
| node-store | retained | 100 | ids-try-next | 100 / entry | 1 | 236,205 | 151,858 | 2,362.05 | 1,518.58 |
| node-store | retained | 100 | insert-batch | 32 / call | 1 | 930,644 | 844,342 | 29,082.62 | 26,385.69 |
| node-store | retained | 100 | insert-single | 1 / call | 1 | 197,234 | 111,166 | 197,234 | 111,166 |
| node-store | retained | 100 | is-empty | 1 / call | 1 | 92,911 | 8,803 | 92,911 | 8,803 |
| node-store | retained | 100 | iter-from-after-last | 1 / call | 1 | 109,852 | 25,505 | 109,852 | 25,505 |
| node-store | retained | 100 | iter-from-middle | 32 / entry | 1 | 142,184 | 57,837 | 4,443.25 | 1,807.41 |
| node-store | retained | 100 | iter-full | 100 / entry | 1 | 186,087 | 101,740 | 1,860.87 | 1,017.40 |
| node-store | retained | 100 | iter-ids-full | 100 / entry | 1 | 237,663 | 153,316 | 2,376.63 | 1,533.16 |
| node-store | retained | 100 | iter-try-next | 100 / entry | 1 | 184,734 | 100,387 | 1,847.34 | 1,003.87 |
| node-store | retained | 100 | iter-try-next-id | 100 / entry | 1 | 236,179 | 151,832 | 2,361.79 | 1,518.32 |
| node-store | retained | 100 | len | 1 / call | 1 | 92,920 | 8,812 | 92,920 | 8,812 |
| node-store | retained | 100 | populate | 100 / entry | 1 | 2,615,311 | 2,529,457 | 26,153.11 | 25,294.57 |
| node-store | retained | 100 | remove-batch | 32 / call | 1 | 2,519,929 | 2,434,123 | 78,747.78 | 76,066.34 |
| node-store | retained | 100 | remove-missing | 1 / call | 1 | 125,561 | 39,711 | 125,561 | 39,711 |
| node-store | retained | 100 | remove-single | 1 / call | 1 | 325,506 | 239,801 | 325,506 | 239,801 |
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
| node-store | retained | 10,000 | edit-batch | 32 / call | 1 | 2,665,790 | 2,579,717 | 83,305.94 | 80,616.16 |
| node-store | retained | 10,000 | edit-single | 1 / call | 1 | 503,774 | 417,701 | 503,774 | 417,701 |
| node-store | retained | 10,000 | get-batch | 32 / call | 1 | 1,625,950 | 1,541,235 | 50,810.94 | 48,163.59 |
| node-store | retained | 10,000 | get-missing | 1 / call | 1 | 339,518 | 254,803 | 339,518 | 254,803 |
| node-store | retained | 10,000 | get-single | 1 / call | 1 | 339,757 | 255,052 | 339,757 | 255,052 |
| node-store | retained | 10,000 | ids-full | 10,000 / entry | 1 | 15,196,792 | 15,112,087 | 1,519.68 | 1,511.21 |
| node-store | retained | 10,000 | ids-try-next | 10,000 / entry | 1 | 15,096,510 | 15,011,805 | 1,509.65 | 1,501.18 |
| node-store | retained | 10,000 | insert-batch | 32 / call | 1 | 1,589,644 | 1,503,570 | 49,676.38 | 46,986.56 |
| node-store | retained | 10,000 | insert-single | 1 / call | 1 | 864,913 | 778,467 | 864,913 | 778,467 |
| node-store | retained | 10,000 | is-empty | 1 / call | 1 | 93,387 | 9,035 | 93,387 | 9,035 |
| node-store | retained | 10,000 | iter-from-after-last | 1 / call | 1 | 357,444 | 272,739 | 357,444 | 272,739 |
| node-store | retained | 10,000 | iter-from-middle | 32 / entry | 1 | 379,173 | 294,468 | 11,849.16 | 9,202.12 |
| node-store | retained | 10,000 | iter-full | 10,000 / entry | 1 | 9,949,394 | 9,864,689 | 994.94 | 986.47 |
| node-store | retained | 10,000 | iter-ids-full | 10,000 / entry | 1 | 15,196,853 | 15,112,148 | 1,519.69 | 1,511.21 |
| node-store | retained | 10,000 | iter-try-next | 10,000 / entry | 1 | 9,849,150 | 9,764,445 | 984.91 | 976.44 |
| node-store | retained | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 15,096,484 | 15,011,779 | 1,509.65 | 1,501.18 |
| node-store | retained | 10,000 | len | 1 / call | 1 | 93,396 | 9,044 | 93,396 | 9,044 |
| node-store | retained | 10,000 | populate | 10,000 / entry | 20 | 269,511,117 | 267,793,392 | 26,951.11 | 26,779.34 |
| node-store | retained | 10,000 | remove-batch | 32 / call | 1 | 8,247,214 | 8,161,141 | 257,725.44 | 255,035.66 |
| node-store | retained | 10,000 | remove-missing | 1 / call | 1 | 367,658 | 281,585 | 367,658 | 281,585 |
| node-store | retained | 10,000 | remove-single | 1 / call | 1 | 1,090,466 | 1,004,393 | 1,090,466 | 1,004,393 |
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
| node-store | retained | 100,000 | edit-batch | 32 / call | 1 | 9,064,835 | 8,978,758 | 283,276.09 | 280,586.19 |
| node-store | retained | 100,000 | edit-single | 1 / call | 1 | 584,043 | 497,980 | 584,043 | 497,980 |
| node-store | retained | 100,000 | get-batch | 32 / call | 1 | 6,432,253 | 6,347,538 | 201,007.91 | 198,360.56 |
| node-store | retained | 100,000 | get-missing | 1 / call | 1 | 259,681 | 174,947 | 259,681 | 174,947 |
| node-store | retained | 100,000 | get-single | 1 / call | 1 | 420,066 | 335,351 | 420,066 | 335,351 |
| node-store | retained | 100,000 | ids-full | 100,000 / entry | 1 | 149,771,368 | 149,686,653 | 1,497.71 | 1,496.87 |
| node-store | retained | 100,000 | ids-try-next | 100,000 / entry | 1 | 148,771,198 | 148,686,483 | 1,487.71 | 1,486.86 |
| node-store | retained | 100,000 | insert-batch | 32 / call | 1 | 1,590,606 | 1,504,532 | 49,706.44 | 47,016.62 |
| node-store | retained | 100,000 | insert-single | 1 / call | 1 | 855,296 | 768,870 | 855,296 | 768,870 |
| node-store | retained | 100,000 | is-empty | 1 / call | 1 | 93,407 | 9,045 | 93,407 | 9,045 |
| node-store | retained | 100,000 | iter-from-after-last | 1 / call | 1 | 277,508 | 192,793 | 277,508 | 192,793 |
| node-store | retained | 100,000 | iter-from-middle | 32 / entry | 1 | 459,163 | 374,448 | 14,348.84 | 11,701.50 |
| node-store | retained | 100,000 | iter-full | 100,000 / entry | 1 | 97,290,845 | 97,206,130 | 972.91 | 972.06 |
| node-store | retained | 100,000 | iter-ids-full | 100,000 / entry | 1 | 149,771,429 | 149,686,714 | 1,497.71 | 1,496.87 |
| node-store | retained | 100,000 | iter-try-next | 100,000 / entry | 1 | 96,291,153 | 96,206,438 | 962.91 | 962.06 |
| node-store | retained | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 148,771,172 | 148,686,457 | 1,487.71 | 1,486.86 |
| node-store | retained | 100,000 | len | 1 / call | 1 | 93,416 | 9,054 | 93,416 | 9,054 |
| node-store | retained | 100,000 | populate | 100,000 / entry | 196 | 2,806,533,460 | 2,789,710,260 | 28,065.33 | 27,897.10 |
| node-store | retained | 100,000 | remove-batch | 32 / call | 1 | 24,554,504 | 24,468,427 | 767,328.25 | 764,638.34 |
| node-store | retained | 100,000 | remove-missing | 1 / call | 1 | 287,827 | 201,735 | 287,827 | 201,735 |
| node-store | retained | 100,000 | remove-single | 1 / call | 1 | 1,738,269 | 1,652,206 | 1,738,269 | 1,652,206 |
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
| node-store | stable | 100 | edit-batch | 32 / call | 1 | 685,497 | 599,318 | 21,421.78 | 18,728.69 |
| node-store | stable | 100 | edit-single | 1 / call | 1 | 352,456 | 266,277 | 352,456 | 266,277 |
| node-store | stable | 100 | get-batch | 32 / call | 1 | 452,813 | 367,992 | 14,150.41 | 11,499.75 |
| node-store | stable | 100 | get-missing | 1 / call | 1 | 107,207 | 22,634 | 107,207 | 22,634 |
| node-store | stable | 100 | get-single | 1 / call | 1 | 108,036 | 23,215 | 108,036 | 23,215 |
| node-store | stable | 100 | ids-full | 100 / entry | 1 | 331,798 | 246,977 | 3,317.98 | 2,469.77 |
| node-store | stable | 100 | ids-try-next | 100 / entry | 1 | 330,396 | 245,575 | 3,303.96 | 2,455.75 |
| node-store | stable | 100 | insert-batch | 32 / call | 1 | 1,211,167 | 1,124,732 | 37,848.97 | 35,147.88 |
| node-store | stable | 100 | insert-single | 1 / call | 1 | 366,854 | 280,556 | 366,854 | 280,556 |
| node-store | stable | 100 | is-empty | 1 / call | 1 | 93,829 | 9,490 | 93,829 | 9,490 |
| node-store | stable | 100 | iter-from-after-last | 1 / call | 1 | 119,981 | 35,160 | 119,981 | 35,160 |
| node-store | stable | 100 | iter-from-middle | 32 / entry | 1 | 232,396 | 147,575 | 7,262.38 | 4,611.72 |
| node-store | stable | 100 | iter-full | 100 / entry | 1 | 280,083 | 195,262 | 2,800.83 | 1,952.62 |
| node-store | stable | 100 | iter-ids-full | 100 / entry | 1 | 331,859 | 247,038 | 3,318.59 | 2,470.38 |
| node-store | stable | 100 | iter-try-next | 100 / entry | 1 | 278,719 | 193,898 | 2,787.19 | 1,938.98 |
| node-store | stable | 100 | iter-try-next-id | 100 / entry | 1 | 330,370 | 245,549 | 3,303.70 | 2,455.49 |
| node-store | stable | 100 | len | 1 / call | 1 | 93,838 | 9,499 | 93,838 | 9,499 |
| node-store | stable | 100 | populate | 100 / entry | 1 | 2,843,219 | 2,757,038 | 28,432.19 | 27,570.38 |
| node-store | stable | 100 | remove-batch | 32 / call | 1 | 2,854,378 | 2,768,199 | 89,199.31 | 86,506.22 |
| node-store | stable | 100 | remove-missing | 1 / call | 1 | 135,332 | 49,143 | 135,332 | 49,143 |
| node-store | stable | 100 | remove-single | 1 / call | 1 | 499,980 | 413,801 | 499,980 | 413,801 |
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
| node-store | stable | 10,000 | edit-batch | 32 / call | 1 | 2,910,985 | 2,824,800 | 90,968.28 | 88,275 |
| node-store | stable | 10,000 | edit-single | 1 / call | 1 | 357,273 | 270,968 | 357,273 | 270,968 |
| node-store | stable | 10,000 | get-batch | 32 / call | 1 | 1,242,390 | 1,157,308 | 38,824.69 | 36,165.88 |
| node-store | stable | 10,000 | get-missing | 1 / call | 1 | 113,158 | 28,081 | 113,158 | 28,081 |
| node-store | stable | 10,000 | get-single | 1 / call | 1 | 113,238 | 28,281 | 113,238 | 28,281 |
| node-store | stable | 10,000 | ids-full | 10,000 / entry | 1 | 15,777,759 | 15,692,802 | 1,577.78 | 1,569.28 |
| node-store | stable | 10,000 | ids-try-next | 10,000 / entry | 1 | 15,677,366 | 15,592,409 | 1,567.74 | 1,559.24 |
| node-store | stable | 10,000 | insert-batch | 32 / call | 1 | 1,989,729 | 1,903,295 | 62,179.03 | 59,477.97 |
| node-store | stable | 10,000 | insert-single | 1 / call | 1 | 950,959 | 864,307 | 950,959 | 864,307 |
| node-store | stable | 10,000 | is-empty | 1 / call | 1 | 94,430 | 9,723 | 94,430 | 9,723 |
| node-store | stable | 10,000 | iter-from-after-last | 1 / call | 1 | 130,827 | 45,870 | 130,827 | 45,870 |
| node-store | stable | 10,000 | iter-from-middle | 32 / entry | 1 | 314,303 | 229,346 | 9,821.97 | 7,167.06 |
| node-store | stable | 10,000 | iter-full | 10,000 / entry | 1 | 10,475,896 | 10,390,939 | 1,047.59 | 1,039.09 |
| node-store | stable | 10,000 | iter-ids-full | 10,000 / entry | 1 | 15,777,820 | 15,692,863 | 1,577.78 | 1,569.29 |
| node-store | stable | 10,000 | iter-try-next | 10,000 / entry | 1 | 10,375,541 | 10,290,584 | 1,037.55 | 1,029.06 |
| node-store | stable | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 15,677,340 | 15,592,383 | 1,567.73 | 1,559.24 |
| node-store | stable | 10,000 | len | 1 / call | 1 | 94,439 | 9,732 | 94,439 | 9,732 |
| node-store | stable | 10,000 | populate | 10,000 / entry | 20 | 339,846,895 | 338,125,021 | 33,984.69 | 33,812.50 |
| node-store | stable | 10,000 | remove-batch | 32 / call | 1 | 9,094,847 | 9,008,651 | 284,213.97 | 281,520.34 |
| node-store | stable | 10,000 | remove-missing | 1 / call | 1 | 141,901 | 55,494 | 141,901 | 55,494 |
| node-store | stable | 10,000 | remove-single | 1 / call | 1 | 1,198,717 | 1,112,412 | 1,198,717 | 1,112,412 |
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
| node-store | stable | 100,000 | edit-batch | 32 / call | 1 | 5,797,673 | 5,711,358 | 181,177.28 | 178,479.94 |
| node-store | stable | 100,000 | edit-single | 1 / call | 1 | 357,619 | 271,186 | 357,619 | 271,186 |
| node-store | stable | 100,000 | get-batch | 32 / call | 1 | 688,153 | 603,238 | 21,504.78 | 18,851.19 |
| node-store | stable | 100,000 | get-missing | 1 / call | 1 | 113,046 | 27,975 | 113,046 | 27,975 |
| node-store | stable | 100,000 | get-single | 1 / call | 1 | 113,710 | 28,619 | 113,710 | 28,619 |
| node-store | stable | 100,000 | ids-full | 100,000 / entry | 1 | 154,757,304 | 154,672,213 | 1,547.57 | 1,546.72 |
| node-store | stable | 100,000 | ids-try-next | 100,000 / entry | 1 | 153,756,924 | 153,671,833 | 1,537.57 | 1,536.72 |
| node-store | stable | 100,000 | insert-batch | 32 / call | 1 | 1,981,902 | 1,895,596 | 61,934.44 | 59,237.38 |
| node-store | stable | 100,000 | insert-single | 1 / call | 1 | 946,016 | 859,230 | 946,016 | 859,230 |
| node-store | stable | 100,000 | is-empty | 1 / call | 1 | 94,528 | 9,843 | 94,528 | 9,843 |
| node-store | stable | 100,000 | iter-from-after-last | 1 / call | 1 | 130,914 | 45,823 | 130,914 | 45,823 |
| node-store | stable | 100,000 | iter-from-middle | 32 / entry | 1 | 314,129 | 229,038 | 9,816.53 | 7,157.44 |
| node-store | stable | 100,000 | iter-full | 100,000 / entry | 1 | 101,727,316 | 101,642,225 | 1,017.27 | 1,016.42 |
| node-store | stable | 100,000 | iter-ids-full | 100,000 / entry | 1 | 154,757,365 | 154,672,274 | 1,547.57 | 1,546.72 |
| node-store | stable | 100,000 | iter-try-next | 100,000 / entry | 1 | 100,726,978 | 100,641,887 | 1,007.27 | 1,006.42 |
| node-store | stable | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 153,756,898 | 153,671,807 | 1,537.57 | 1,536.72 |
| node-store | stable | 100,000 | len | 1 / call | 1 | 94,537 | 9,852 | 94,537 | 9,852 |
| node-store | stable | 100,000 | populate | 100,000 / entry | 196 | 3,564,981,122 | 3,548,102,680 | 35,649.81 | 35,481.03 |
| node-store | stable | 100,000 | remove-batch | 32 / call | 1 | 23,334,019 | 23,247,704 | 729,188.09 | 726,490.75 |
| node-store | stable | 100,000 | remove-missing | 1 / call | 1 | 141,797 | 55,391 | 141,797 | 55,391 |
| node-store | stable | 100,000 | remove-single | 1 / call | 1 | 1,851,321 | 1,764,888 | 1,851,321 | 1,764,888 |
| node-store | stable | 100,000 | scan-after-last | 1 / call | 1 | 130,083 | 44,992 | 130,083 | 44,992 |
| node-store | stable | 100,000 | scan-after-removed | 1 / call | 1 | 436,935 | 352,102 | 436,935 | 352,102 |
| node-store | stable | 100,000 | scan-middle | 1 / call | 1 | 414,240 | 329,293 | 414,240 | 329,293 |
| node-store | stable | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 152,280,597 | 152,195,506 | 1,522.81 | 1,521.96 |
| node-store | stable | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 214,077,704 | 213,992,613 | 2,140.78 | 2,139.93 |
| node-store | stable | 100,000 | scan-prefix | 1 / call | 1 | 339,249 | 254,302 | 339,249 | 254,302 |
| node-store | stable | 100,000 | scan-zero | 1 / call | 1 | 91,144 | 6,459 | 91,144 | 6,459 |
| radix-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 5,875,378 | 5,789,611 | 58,753.78 | 57,896.11 |
| radix-map | retained | 100 | clear_step32 | 32 / entries | 1 | 2,229,993 | 2,144,610 | 69,687.28 | 67,019.06 |
| radix-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 175,250 | 90,898 | 175,250 | 90,898 |
| radix-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 174,522 | 90,170 | 174,522 | 90,170 |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 179,371 | 95,008 | 59,790.33 | 31,669.33 |
| radix-map | retained | 100 | corpus32_longest_prefix | 1 / calls | 1 | 184,937 | 100,466 | 184,937 | 100,466 |
| radix-map | retained | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 409,830 | 325,258 | 15,762.69 | 12,509.92 |
| radix-map | retained | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 386,750 | 302,051 | 19,337.50 | 15,102.55 |
| radix-map | retained | 100 | corpus32_range | 15 / auxiliary entries | 1 | 333,959 | 249,387 | 22,263.93 | 16,625.80 |
| radix-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 431,075 | 346,723 | 4,310.75 | 3,467.23 |
| radix-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 356,694 | 272,342 | 3,566.94 | 2,723.42 |
| radix-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 342,264 | 256,881 | 342,264 | 256,881 |
| radix-map | retained | 100 | first | 1 / calls | 1 | 196,273 | 111,921 | 196,273 | 111,921 |
| radix-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 252,867 | 168,515 | 7,902.09 | 5,266.09 |
| radix-map | retained | 100 | get_hit_single | 1 / calls | 1 | 175,276 | 90,924 | 175,276 | 90,924 |
| radix-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 228,707 | 144,355 | 7,147.09 | 4,511.09 |
| radix-map | retained | 100 | get_miss_single | 1 / calls | 1 | 174,521 | 90,169 | 174,521 | 90,169 |
| radix-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 340,158 | 254,775 | 340,158 | 254,775 |
| radix-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,530,888 | 1,445,505 | 47,840.25 | 45,172.03 |
| radix-map | retained | 100 | insert_new_single | 1 / calls | 1 | 383,734 | 298,351 | 383,734 | 298,351 |
| radix-map | retained | 100 | is_empty | 1 / calls | 1 | 93,375 | 9,023 | 93,375 | 9,023 |
| radix-map | retained | 100 | iter_full | 100 / entries | 1 | 435,722 | 351,370 | 4,357.22 | 3,513.70 |
| radix-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 270,550 | 186,198 | 8,454.69 | 5,818.69 |
| radix-map | retained | 100 | keys_full | 100 / entries | 1 | 431,359 | 347,007 | 4,313.59 | 3,470.07 |
| radix-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 428,834 | 344,482 | 4,288.34 | 3,444.82 |
| radix-map | retained | 100 | last | 1 / calls | 1 | 192,571 | 108,219 | 192,571 | 108,219 |
| radix-map | retained | 100 | len | 1 / calls | 1 | 93,362 | 9,010 | 93,362 | 9,010 |
| radix-map | retained | 100 | longest_prefix_hit | 1 / calls | 1 | 176,783 | 92,431 | 176,783 | 92,431 |
| radix-map | retained | 100 | longest_prefix_miss | 1 / calls | 1 | 174,099 | 89,747 | 174,099 | 89,747 |
| radix-map | retained | 100 | new_empty | 1 / calls | 1 | 242,591 | 155,323 | 242,591 | 155,323 |
| radix-map | retained | 100 | page_first32 | 32 / entries | 1 | 278,506 | 194,268 | 8,703.31 | 6,070.88 |
| radix-map | retained | 100 | page_seek75_next32 | 24 / entries | 1 | 319,277 | 234,925 | 13,303.21 | 9,788.54 |
| radix-map | retained | 100 | populate | 100 / entry | 1 | 2,987,564 | 2,901,958 | 29,875.64 | 29,019.58 |
| radix-map | retained | 100 | prefix_iter_group | 100 / entries | 1 | 552,342 | 467,990 | 5,523.42 | 4,679.90 |
| radix-map | retained | 100 | prefix_miss | 1 / calls | 1 | 212,176 | 127,824 | 212,176 | 127,824 |
| radix-map | retained | 100 | prefix_page32 | 32 / entries | 1 | 318,175 | 233,937 | 9,942.97 | 7,310.53 |
| radix-map | retained | 100 | put_existing_single | 1 / calls | 1 | 339,445 | 254,062 | 339,445 | 254,062 |
| radix-map | retained | 100 | put_new_single | 1 / calls | 1 | 383,021 | 297,638 | 383,021 | 297,638 |
| radix-map | retained | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 354,890 | 270,538 | 14,195.60 | 10,821.52 |
| radix-map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 358,286 | 274,048 | 14,331.44 | 10,961.92 |
| radix-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 372,971 | 287,588 | 372,971 | 287,588 |
| radix-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 176,544 | 91,161 | 176,544 | 91,161 |
| radix-map | retained | 100 | storage | 1 / calls | 1 | 92,721 | 8,369 | 92,721 | 8,369 |
| radix-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 342,251 | 256,868 | 342,251 | 256,868 |
| radix-map | retained | 100 | swap_new_single | 1 / calls | 1 | 385,082 | 299,699 | 385,082 | 299,699 |
| radix-map | retained | 100 | take_hit_single | 1 / calls | 1 | 375,067 | 289,684 | 375,067 | 289,684 |
| radix-map | retained | 100 | take_miss_single | 1 / calls | 1 | 175,799 | 90,416 | 175,799 | 90,416 |
| radix-map | retained | 100 | try_next_full | 100 / entries | 1 | 432,205 | 347,853 | 4,322.05 | 3,478.53 |
| radix-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 428,518 | 344,166 | 4,285.18 | 3,441.66 |
| radix-map | retained | 100 | values_full | 100 / entries | 1 | 357,060 | 272,708 | 3,570.60 | 2,727.08 |
| radix-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 355,618 | 271,266 | 3,556.18 | 2,712.66 |
| radix-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 700,682,818 | 699,825,148 | 70,068.28 | 69,982.51 |
| radix-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 4,705,147 | 4,619,764 | 147,035.84 | 144,367.62 |
| radix-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 256,210 | 171,847 | 256,210 | 171,847 |
| radix-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 95,614 | 11,251 | 95,614 | 11,251 |
| radix-map | retained | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 178,873 | 94,765 | 59,624.33 | 31,588.33 |
| radix-map | retained | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 184,813 | 100,342 | 184,813 | 100,342 |
| radix-map | retained | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 410,831 | 326,105 | 15,801.19 | 12,542.50 |
| radix-map | retained | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 386,318 | 301,592 | 19,315.90 | 15,079.60 |
| radix-map | retained | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 333,809 | 249,462 | 22,253.93 | 16,630.80 |
| radix-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 28,001,000 | 27,916,661 | 2,800.10 | 2,791.67 |
| radix-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 18,324,559 | 18,240,220 | 1,832.46 | 1,824.02 |
| radix-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 424,747 | 339,364 | 424,747 | 339,364 |
| radix-map | retained | 10,000 | first | 1 / calls | 1 | 285,953 | 201,614 | 285,953 | 201,614 |
| radix-map | retained | 10,000 | get_hit_batch32 | 32 / keys | 1 | 1,163,345 | 1,079,107 | 36,354.53 | 33,722.09 |
| radix-map | retained | 10,000 | get_hit_single | 1 / calls | 1 | 256,221 | 171,882 | 256,221 | 171,882 |
| radix-map | retained | 10,000 | get_miss_batch32 | 32 / keys | 1 | 183,244 | 99,006 | 5,726.38 | 3,093.94 |
| radix-map | retained | 10,000 | get_miss_single | 1 / calls | 1 | 95,598 | 11,259 | 95,598 | 11,259 |
| radix-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 421,692 | 336,309 | 421,692 | 336,309 |
| radix-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 1,153,881 | 1,068,120 | 36,058.78 | 33,378.75 |
| radix-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 542,187 | 456,333 | 542,187 | 456,333 |
| radix-map | retained | 10,000 | is_empty | 1 / calls | 1 | 93,491 | 9,152 | 93,491 | 9,152 |
| radix-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 26,224,547 | 26,140,208 | 2,622.45 | 2,614.02 |
| radix-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,160,110 | 1,075,771 | 36,253.44 | 33,617.84 |
| radix-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 25,754,884 | 25,670,545 | 2,575.49 | 2,567.05 |
| radix-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 27,790,859 | 27,706,520 | 2,779.09 | 2,770.65 |
| radix-map | retained | 10,000 | last | 1 / calls | 1 | 185,106 | 100,767 | 185,106 | 100,767 |
| radix-map | retained | 10,000 | len | 1 / calls | 1 | 93,478 | 9,139 | 93,478 | 9,139 |
| radix-map | retained | 10,000 | longest_prefix_hit | 1 / calls | 1 | 257,634 | 173,271 | 257,634 | 173,271 |
| radix-map | retained | 10,000 | longest_prefix_miss | 1 / calls | 1 | 95,193 | 10,830 | 95,193 | 10,830 |
| radix-map | retained | 10,000 | new_empty | 1 / calls | 1 | 242,591 | 155,323 | 242,591 | 155,323 |
| radix-map | retained | 10,000 | page_first32 | 32 / entries | 1 | 1,168,055 | 1,083,703 | 36,501.72 | 33,865.72 |
| radix-map | retained | 10,000 | page_seek75_next32 | 32 / entries | 1 | 1,169,016 | 1,084,778 | 36,531.75 | 33,899.31 |
| radix-map | retained | 10,000 | populate | 10,000 / entry | 20 | 377,792,911 | 376,083,118 | 37,779.29 | 37,608.31 |
| radix-map | retained | 10,000 | prefix_iter_group | 256 / entries | 1 | 2,090,912 | 2,006,549 | 8,167.62 | 7,838.08 |
| radix-map | retained | 10,000 | prefix_miss | 1 / calls | 1 | 110,860 | 26,521 | 110,860 | 26,521 |
| radix-map | retained | 10,000 | prefix_page32 | 32 / entries | 1 | 1,223,159 | 1,138,807 | 38,223.72 | 35,587.72 |
| radix-map | retained | 10,000 | put_existing_single | 1 / calls | 1 | 420,979 | 335,596 | 420,979 | 335,596 |
| radix-map | retained | 10,000 | put_new_single | 1 / calls | 1 | 541,474 | 455,620 | 541,474 | 455,620 |
| radix-map | retained | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 1,213,766 | 1,129,403 | 37,930.19 | 35,293.84 |
| radix-map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 1,216,435 | 1,132,083 | 38,013.59 | 35,377.59 |
| radix-map | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 544,258 | 458,875 | 544,258 | 458,875 |
| radix-map | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 99,166 | 13,783 | 99,166 | 13,783 |
| radix-map | retained | 10,000 | storage | 1 / calls | 1 | 92,717 | 8,378 | 92,717 | 8,378 |
| radix-map | retained | 10,000 | swap_existing_single | 1 / calls | 1 | 424,734 | 339,351 | 424,734 | 339,351 |
| radix-map | retained | 10,000 | swap_new_single | 1 / calls | 1 | 544,616 | 458,762 | 544,616 | 458,762 |
| radix-map | retained | 10,000 | take_hit_single | 1 / calls | 1 | 547,303 | 461,920 | 547,303 | 461,920 |
| radix-map | retained | 10,000 | take_miss_single | 1 / calls | 1 | 96,880 | 11,497 | 96,880 | 11,497 |
| radix-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 25,914,130 | 25,829,791 | 2,591.41 | 2,582.98 |
| radix-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 27,790,543 | 27,706,204 | 2,779.05 | 2,770.62 |
| radix-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 18,324,925 | 18,240,586 | 1,832.49 | 1,824.06 |
| radix-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 18,264,083 | 18,179,744 | 1,826.41 | 1,817.97 |
| radix-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 10,251,366,585 | 10,242,961,419 | 102,513.67 | 102,429.61 |
| radix-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 7,774,051 | 7,688,668 | 242,939.09 | 240,270.88 |
| radix-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 336,819 | 252,456 | 336,819 | 252,456 |
| radix-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 256,091 | 171,728 | 256,091 | 171,728 |
| radix-map | retained | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 178,873 | 94,765 | 59,624.33 | 31,588.33 |
| radix-map | retained | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 184,813 | 100,342 | 184,813 | 100,342 |
| radix-map | retained | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 410,831 | 326,105 | 15,801.19 | 12,542.50 |
| radix-map | retained | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 386,318 | 301,592 | 19,315.90 | 15,079.60 |
| radix-map | retained | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 333,809 | 249,462 | 22,253.93 | 16,630.80 |
| radix-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 278,904,960 | 278,820,621 | 2,789.05 | 2,788.21 |
| radix-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 182,105,272 | 182,020,933 | 1,821.05 | 1,820.21 |
| radix-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 506,540 | 421,157 | 506,540 | 421,157 |
| radix-map | retained | 100,000 | first | 1 / calls | 1 | 383,351 | 298,999 | 383,351 | 298,999 |
| radix-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 4,062,668 | 3,978,430 | 126,958.38 | 124,325.94 |
| radix-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 336,830 | 252,491 | 336,830 | 252,491 |
| radix-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 358,508 | 274,270 | 11,203.38 | 8,570.94 |
| radix-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 256,075 | 171,736 | 256,075 | 171,736 |
| radix-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 502,876 | 417,493 | 502,876 | 417,493 |
| radix-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 2,289,169 | 2,203,786 | 71,536.53 | 68,868.31 |
| radix-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 626,604 | 541,221 | 626,604 | 541,221 |
| radix-map | retained | 100,000 | is_empty | 1 / calls | 1 | 93,491 | 9,152 | 93,491 | 9,152 |
| radix-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 283,604,701 | 283,520,362 | 2,836.05 | 2,835.20 |
| radix-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,464,602 | 2,380,263 | 77,018.81 | 74,383.22 |
| radix-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 278,905,038 | 278,820,699 | 2,789.05 | 2,788.21 |
| radix-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 276,804,819 | 276,720,480 | 2,768.05 | 2,767.20 |
| radix-map | retained | 100,000 | last | 1 / calls | 1 | 372,597 | 288,258 | 372,597 | 288,258 |
| radix-map | retained | 100,000 | len | 1 / calls | 1 | 93,478 | 9,139 | 93,478 | 9,139 |
| radix-map | retained | 100,000 | longest_prefix_hit | 1 / calls | 1 | 338,245 | 253,882 | 338,245 | 253,882 |
| radix-map | retained | 100,000 | longest_prefix_miss | 1 / calls | 1 | 255,672 | 171,309 | 255,672 | 171,309 |
| radix-map | retained | 100,000 | new_empty | 1 / calls | 1 | 242,591 | 155,323 | 242,591 | 155,323 |
| radix-map | retained | 100,000 | page_first32 | 32 / entries | 1 | 2,465,369 | 2,381,017 | 77,042.78 | 74,406.78 |
| radix-map | retained | 100,000 | page_seek75_next32 | 32 / entries | 1 | 2,910,098 | 2,825,746 | 90,940.56 | 88,304.56 |
| radix-map | retained | 100,000 | populate | 100,000 / entry | 196 | 5,286,544,981 | 5,269,782,843 | 52,865.45 | 52,697.83 |
| radix-map | retained | 100,000 | prefix_iter_group | 256 / entries | 1 | 10,000,882 | 9,916,519 | 39,065.95 | 38,736.40 |
| radix-map | retained | 100,000 | prefix_miss | 1 / calls | 1 | 101,523 | 17,184 | 101,523 | 17,184 |
| radix-map | retained | 100,000 | prefix_page32 | 32 / entries | 1 | 2,653,898 | 2,569,546 | 82,934.31 | 80,298.31 |
| radix-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 502,163 | 416,780 | 502,163 | 416,780 |
| radix-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 625,891 | 540,508 | 625,891 | 540,508 |
| radix-map | retained | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 2,913,959 | 2,829,596 | 91,061.22 | 88,424.88 |
| radix-map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 2,917,515 | 2,833,163 | 91,172.34 | 88,536.34 |
| radix-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 626,291 | 540,908 | 626,291 | 540,908 |
| radix-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 260,173 | 174,790 | 260,173 | 174,790 |
| radix-map | retained | 100,000 | storage | 1 / calls | 1 | 92,717 | 8,378 | 92,717 | 8,378 |
| radix-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 506,527 | 421,144 | 506,527 | 421,144 |
| radix-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 629,510 | 544,127 | 629,510 | 544,127 |
| radix-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 629,945 | 544,562 | 629,945 | 544,562 |
| radix-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 257,357 | 171,974 | 257,357 | 171,974 |
| radix-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 280,504,284 | 280,419,945 | 2,805.04 | 2,804.20 |
| radix-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 276,804,503 | 276,720,164 | 2,768.05 | 2,767.20 |
| radix-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 182,105,432 | 182,021,093 | 1,821.05 | 1,820.21 |
| radix-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 181,504,796 | 181,420,457 | 1,815.05 | 1,814.20 |
| radix-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 6,522,637 | 6,436,520 | 65,226.37 | 64,365.20 |
| radix-map | stable | 100 | clear_step32 | 32 / entries | 1 | 2,442,668 | 2,356,935 | 76,333.38 | 73,654.22 |
| radix-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 101,722 | 17,268 | 101,722 | 17,268 |
| radix-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 100,835 | 16,381 | 100,835 | 16,381 |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 181,144 | 96,559 | 60,381.33 | 32,186.33 |
| radix-map | stable | 100 | corpus32_longest_prefix | 1 / calls | 1 | 189,723 | 105,030 | 189,723 | 105,030 |
| radix-map | stable | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 507,355 | 422,481 | 19,513.65 | 16,249.27 |
| radix-map | stable | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 479,877 | 394,879 | 23,993.85 | 19,743.95 |
| radix-map | stable | 100 | corpus32_range | 15 / auxiliary entries | 1 | 425,929 | 340,840 | 28,395.27 | 22,722.67 |
| radix-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 453,292 | 368,838 | 4,532.92 | 3,688.38 |
| radix-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 378,911 | 294,457 | 3,789.11 | 2,944.57 |
| radix-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 351,428 | 265,695 | 351,428 | 265,695 |
| radix-map | stable | 100 | first | 1 / calls | 1 | 122,749 | 38,295 | 122,749 | 38,295 |
| radix-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 332,689 | 248,235 | 10,396.53 | 7,757.34 |
| radix-map | stable | 100 | get_hit_single | 1 / calls | 1 | 101,752 | 17,298 | 101,752 | 17,298 |
| radix-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 303,441 | 218,987 | 9,482.53 | 6,843.34 |
| radix-map | stable | 100 | get_miss_single | 1 / calls | 1 | 100,838 | 16,384 | 100,838 | 16,384 |
| radix-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 346,956 | 261,223 | 346,956 | 261,223 |
| radix-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 1,583,769 | 1,498,036 | 49,492.78 | 46,813.62 |
| radix-map | stable | 100 | insert_new_single | 1 / calls | 1 | 388,733 | 303,000 | 388,733 | 303,000 |
| radix-map | stable | 100 | is_empty | 1 / calls | 1 | 94,418 | 9,730 | 94,418 | 9,730 |
| radix-map | stable | 100 | iter_full | 100 / entries | 1 | 457,939 | 373,485 | 4,579.39 | 3,734.85 |
| radix-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 281,955 | 197,501 | 8,811.09 | 6,171.91 |
| radix-map | stable | 100 | keys_full | 100 / entries | 1 | 453,576 | 369,122 | 4,535.76 | 3,691.22 |
| radix-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 451,051 | 366,597 | 4,510.51 | 3,665.97 |
| radix-map | stable | 100 | last | 1 / calls | 1 | 119,047 | 34,593 | 119,047 | 34,593 |
| radix-map | stable | 100 | len | 1 / calls | 1 | 94,405 | 9,717 | 94,405 | 9,717 |
| radix-map | stable | 100 | longest_prefix_hit | 1 / calls | 1 | 103,259 | 18,805 | 103,259 | 18,805 |
| radix-map | stable | 100 | longest_prefix_miss | 1 / calls | 1 | 100,416 | 15,962 | 100,416 | 15,962 |
| radix-map | stable | 100 | new_empty | 1 / calls | 1 | 404,416 | 316,812 | 404,416 | 316,812 |
| radix-map | stable | 100 | page_first32 | 32 / entries | 1 | 290,041 | 205,571 | 9,063.78 | 6,424.09 |
| radix-map | stable | 100 | page_seek75_next32 | 24 / entries | 1 | 329,233 | 244,649 | 13,718.04 | 10,193.71 |
| radix-map | stable | 100 | populate | 100 / entry | 1 | 3,039,668 | 2,953,604 | 30,396.68 | 29,536.04 |
| radix-map | stable | 100 | prefix_iter_group | 100 / entries | 1 | 596,415 | 511,961 | 5,964.15 | 5,119.61 |
| radix-map | stable | 100 | prefix_miss | 1 / calls | 1 | 138,022 | 53,568 | 138,022 | 53,568 |
| radix-map | stable | 100 | prefix_page32 | 32 / entries | 1 | 329,270 | 244,800 | 10,289.69 | 7,650 |
| radix-map | stable | 100 | put_existing_single | 1 / calls | 1 | 346,243 | 260,510 | 346,243 | 260,510 |
| radix-map | stable | 100 | put_new_single | 1 / calls | 1 | 388,020 | 302,287 | 388,020 | 302,287 |
| radix-map | stable | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 365,054 | 280,600 | 14,602.16 | 11,224 |
| radix-map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 368,497 | 283,913 | 14,739.88 | 11,356.52 |
| radix-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 381,484 | 295,751 | 381,484 | 295,751 |
| radix-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 103,276 | 17,543 | 103,276 | 17,543 |
| radix-map | stable | 100 | storage | 1 / calls | 1 | 93,764 | 9,076 | 93,764 | 9,076 |
| radix-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 351,415 | 265,682 | 351,415 | 265,682 |
| radix-map | stable | 100 | swap_new_single | 1 / calls | 1 | 392,288 | 306,555 | 392,288 | 306,555 |
| radix-map | stable | 100 | take_hit_single | 1 / calls | 1 | 385,946 | 300,213 | 385,946 | 300,213 |
| radix-map | stable | 100 | take_miss_single | 1 / calls | 1 | 102,531 | 16,798 | 102,531 | 16,798 |
| radix-map | stable | 100 | try_next_full | 100 / entries | 1 | 454,422 | 369,968 | 4,544.22 | 3,699.68 |
| radix-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 450,735 | 366,281 | 4,507.35 | 3,662.81 |
| radix-map | stable | 100 | values_full | 100 / entries | 1 | 379,277 | 294,823 | 3,792.77 | 2,948.23 |
| radix-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 377,835 | 293,381 | 3,778.35 | 2,933.81 |
| radix-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 781,373,710 | 780,512,540 | 78,137.37 | 78,051.25 |
| radix-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 5,275,958 | 5,190,225 | 164,873.69 | 162,194.53 |
| radix-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 105,450 | 20,985 | 105,450 | 20,985 |
| radix-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 99,738 | 15,025 | 99,738 | 15,025 |
| radix-map | stable | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 180,852 | 96,436 | 60,284 | 32,145.33 |
| radix-map | stable | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 269,595 | 184,902 | 269,595 | 184,902 |
| radix-map | stable | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 510,828 | 425,908 | 19,647.23 | 16,381.08 |
| radix-map | stable | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 481,600 | 396,901 | 24,080 | 19,845.05 |
| radix-map | stable | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 427,216 | 342,398 | 28,481.07 | 22,826.53 |
| radix-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 29,764,250 | 29,679,691 | 2,976.43 | 2,967.97 |
| radix-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 20,087,809 | 20,003,250 | 2,008.78 | 2,000.33 |
| radix-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 517,489 | 431,756 | 517,489 | 431,756 |
| radix-map | stable | 10,000 | first | 1 / calls | 1 | 134,965 | 50,406 | 134,965 | 50,406 |
| radix-map | stable | 10,000 | get_hit_batch32 | 32 / keys | 1 | 626,871 | 542,531 | 19,589.72 | 16,954.09 |
| radix-map | stable | 10,000 | get_hit_single | 1 / calls | 1 | 103,982 | 19,541 | 103,982 | 19,541 |
| radix-map | stable | 10,000 | get_miss_batch32 | 32 / keys | 1 | 299,446 | 214,847 | 9,357.69 | 6,713.97 |
| radix-map | stable | 10,000 | get_miss_single | 1 / calls | 1 | 99,241 | 14,800 | 99,241 | 14,800 |
| radix-map | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 351,333 | 265,600 | 351,333 | 265,600 |
| radix-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 1,322,469 | 1,236,412 | 41,327.16 | 38,637.88 |
| radix-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 702,464 | 616,243 | 702,464 | 616,243 |
| radix-map | stable | 10,000 | is_empty | 1 / calls | 1 | 94,534 | 9,859 | 94,534 | 9,859 |
| radix-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 27,987,797 | 27,903,238 | 2,798.78 | 2,790.32 |
| radix-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 534,051 | 449,492 | 16,689.09 | 14,046.62 |
| radix-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 27,518,134 | 27,433,575 | 2,751.81 | 2,743.36 |
| radix-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 29,554,109 | 29,469,550 | 2,955.41 | 2,946.95 |
| radix-map | stable | 10,000 | last | 1 / calls | 1 | 108,908 | 24,467 | 108,908 | 24,467 |
| radix-map | stable | 10,000 | len | 1 / calls | 1 | 94,521 | 9,846 | 94,521 | 9,846 |
| radix-map | stable | 10,000 | longest_prefix_hit | 1 / calls | 1 | 106,870 | 22,405 | 106,870 | 22,405 |
| radix-map | stable | 10,000 | longest_prefix_miss | 1 / calls | 1 | 99,313 | 14,600 | 99,313 | 14,600 |
| radix-map | stable | 10,000 | new_empty | 1 / calls | 1 | 404,420 | 316,816 | 404,420 | 316,816 |
| radix-map | stable | 10,000 | page_first32 | 32 / entries | 1 | 541,945 | 457,372 | 16,935.78 | 14,292.88 |
| radix-map | stable | 10,000 | page_seek75_next32 | 32 / entries | 1 | 625,211 | 540,763 | 19,537.84 | 16,898.84 |
| radix-map | stable | 10,000 | populate | 10,000 / entry | 20 | 400,933,948 | 399,219,292 | 40,093.39 | 39,921.93 |
| radix-map | stable | 10,000 | prefix_iter_group | 256 / entries | 1 | 2,140,493 | 2,055,910 | 8,361.30 | 8,030.90 |
| radix-map | stable | 10,000 | prefix_miss | 1 / calls | 1 | 114,200 | 29,759 | 114,200 | 29,759 |
| radix-map | stable | 10,000 | prefix_page32 | 32 / entries | 1 | 516,760 | 432,306 | 16,148.75 | 13,509.56 |
| radix-map | stable | 10,000 | put_existing_single | 1 / calls | 1 | 350,620 | 264,887 | 350,620 | 264,887 |
| radix-map | stable | 10,000 | put_new_single | 1 / calls | 1 | 701,751 | 615,530 | 701,751 | 615,530 |
| radix-map | stable | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 667,717 | 583,134 | 20,866.16 | 18,222.94 |
| radix-map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 670,036 | 585,582 | 20,938.62 | 18,299.44 |
| radix-map | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 715,290 | 629,557 | 715,290 | 629,557 |
| radix-map | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 103,522 | 17,772 | 103,522 | 17,772 |
| radix-map | stable | 10,000 | storage | 1 / calls | 1 | 93,760 | 9,085 | 93,760 | 9,085 |
| radix-map | stable | 10,000 | swap_existing_single | 1 / calls | 1 | 517,476 | 431,743 | 517,476 | 431,743 |
| radix-map | stable | 10,000 | swap_new_single | 1 / calls | 1 | 705,931 | 619,710 | 705,931 | 619,710 |
| radix-map | stable | 10,000 | take_hit_single | 1 / calls | 1 | 721,436 | 635,703 | 721,436 | 635,703 |
| radix-map | stable | 10,000 | take_miss_single | 1 / calls | 1 | 101,236 | 15,486 | 101,236 | 15,486 |
| radix-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 27,677,380 | 27,592,821 | 2,767.74 | 2,759.28 |
| radix-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 29,553,793 | 29,469,234 | 2,955.38 | 2,946.92 |
| radix-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 20,088,175 | 20,003,616 | 2,008.82 | 2,000.36 |
| radix-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 20,027,333 | 19,942,774 | 2,002.73 | 1,994.28 |
| radix-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,365,797,613 | 11,357,358,147 | 113,657.98 | 113,573.58 |
| radix-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 8,368,578 | 8,282,845 | 261,518.06 | 258,838.91 |
| radix-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 105,701 | 21,236 | 105,701 | 21,236 |
| radix-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 104,814 | 20,349 | 104,814 | 20,349 |
| radix-map | stable | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 180,852 | 96,436 | 60,284 | 32,145.33 |
| radix-map | stable | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 269,595 | 184,902 | 269,595 | 184,902 |
| radix-map | stable | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 590,810 | 505,890 | 22,723.46 | 19,457.31 |
| radix-map | stable | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 561,582 | 476,883 | 28,079.10 | 23,844.15 |
| radix-map | stable | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 507,207 | 422,389 | 33,813.80 | 28,159.27 |
| radix-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 295,676,620 | 295,592,179 | 2,956.77 | 2,955.92 |
| radix-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 198,876,932 | 198,792,491 | 1,988.77 | 1,987.92 |
| radix-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 520,516 | 434,783 | 520,516 | 434,783 |
| radix-map | stable | 100,000 | first | 1 / calls | 1 | 152,233 | 67,779 | 152,233 | 67,779 |
| radix-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 539,482 | 455,142 | 16,858.81 | 14,223.19 |
| radix-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 105,712 | 21,271 | 105,712 | 21,271 |
| radix-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 590,234 | 505,894 | 18,444.81 | 15,809.19 |
| radix-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 104,798 | 20,357 | 104,798 | 20,357 |
| radix-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 352,080 | 266,347 | 352,080 | 266,347 |
| radix-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 2,341,061 | 2,255,446 | 73,158.16 | 70,482.69 |
| radix-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 634,009 | 548,276 | 634,009 | 548,276 |
| radix-map | stable | 100,000 | is_empty | 1 / calls | 1 | 94,534 | 9,859 | 94,534 | 9,859 |
| radix-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 300,376,361 | 300,291,920 | 3,003.76 | 3,002.92 |
| radix-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 318,413 | 233,972 | 9,950.41 | 7,311.62 |
| radix-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 295,676,698 | 295,592,257 | 2,956.77 | 2,955.92 |
| radix-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 293,576,479 | 293,492,038 | 2,935.76 | 2,934.92 |
| radix-map | stable | 100,000 | last | 1 / calls | 1 | 141,479 | 57,038 | 141,479 | 57,038 |
| radix-map | stable | 100,000 | len | 1 / calls | 1 | 94,521 | 9,846 | 94,521 | 9,846 |
| radix-map | stable | 100,000 | longest_prefix_hit | 1 / calls | 1 | 107,123 | 22,658 | 107,123 | 22,658 |
| radix-map | stable | 100,000 | longest_prefix_miss | 1 / calls | 1 | 104,391 | 19,926 | 104,391 | 19,926 |
| radix-map | stable | 100,000 | new_empty | 1 / calls | 1 | 404,420 | 316,816 | 404,420 | 316,816 |
| radix-map | stable | 100,000 | page_first32 | 32 / entries | 1 | 319,310 | 234,726 | 9,978.44 | 7,335.19 |
| radix-map | stable | 100,000 | page_seek75_next32 | 32 / entries | 1 | 526,172 | 441,588 | 16,442.88 | 13,799.62 |
| radix-map | stable | 100,000 | populate | 100,000 / entry | 196 | 5,688,646,721 | 5,671,841,263 | 56,886.47 | 56,718.41 |
| radix-map | stable | 100,000 | prefix_iter_group | 256 / entries | 1 | 2,530,071 | 2,445,606 | 9,883.09 | 9,553.15 |
| radix-map | stable | 100,000 | prefix_miss | 1 / calls | 1 | 102,765 | 18,090 | 102,765 | 18,090 |
| radix-map | stable | 100,000 | prefix_page32 | 32 / entries | 1 | 427,719 | 343,021 | 13,366.22 | 10,719.41 |
| radix-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 351,367 | 265,634 | 351,367 | 265,634 |
| radix-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 633,296 | 547,563 | 633,296 | 547,563 |
| radix-map | stable | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 602,756 | 518,291 | 18,836.12 | 16,196.59 |
| radix-map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 613,777 | 529,079 | 19,180.53 | 16,533.72 |
| radix-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 716,646 | 630,913 | 716,646 | 630,913 |
| radix-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 109,071 | 23,338 | 109,071 | 23,338 |
| radix-map | stable | 100,000 | storage | 1 / calls | 1 | 93,760 | 9,085 | 93,760 | 9,085 |
| radix-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 520,503 | 434,770 | 520,503 | 434,770 |
| radix-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 721,528 | 635,795 | 721,528 | 635,795 |
| radix-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 725,312 | 639,579 | 725,312 | 639,579 |
| radix-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 106,495 | 20,762 | 106,495 | 20,762 |
| radix-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 297,275,944 | 297,191,503 | 2,972.76 | 2,971.92 |
| radix-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 293,576,163 | 293,491,722 | 2,935.76 | 2,934.92 |
| radix-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 198,877,092 | 198,792,651 | 1,988.77 | 1,987.93 |
| radix-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 198,276,456 | 198,192,015 | 1,982.76 | 1,981.92 |
| rtree | retained | 100 | insert-batch | 32 / call | 1 | 1,483,859 | 1,397,996 | 46,370.59 | 43,687.38 |
| rtree | retained | 100 | insert-duplicate | 1 / call | 1 | 310,833 | 224,939 | 310,833 | 224,939 |
| rtree | retained | 100 | insert-single | 1 / call | 1 | 196,395 | 110,501 | 196,395 | 110,501 |
| rtree | retained | 100 | is-empty | 1 / call | 1 | 93,350 | 8,998 | 93,350 | 8,998 |
| rtree | retained | 100 | len | 1 / call | 1 | 93,356 | 9,004 | 93,356 | 9,004 |
| rtree | retained | 100 | populate | 100 / entry | 1 | 2,796,045 | 2,710,411 | 27,960.45 | 27,104.11 |
| rtree | retained | 100 | remove-batch | 32 / call | 1 | 984,145 | 898,282 | 30,754.53 | 28,071.31 |
| rtree | retained | 100 | remove-budget-4096 | 1 / call | 1 | 194,120 | 108,226 | 194,120 | 108,226 |
| rtree | retained | 100 | remove-budget-65536 | 1 / call | 1 | 194,120 | 108,226 | 194,120 | 108,226 |
| rtree | retained | 100 | remove-missing | 1 / call | 1 | 99,376 | 13,482 | 99,376 | 13,482 |
| rtree | retained | 100 | remove-missing-budget-1 | 1 / call | 1 | 99,355 | 13,461 | 99,355 | 13,461 |
| rtree | retained | 100 | remove-single | 1 / call | 1 | 194,141 | 108,247 | 194,141 | 108,247 |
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
| rtree | retained | 10,000 | insert-batch | 32 / call | 1 | 3,106,597 | 3,020,848 | 97,081.16 | 94,401.50 |
| rtree | retained | 10,000 | insert-duplicate | 1 / call | 1 | 1,019,589 | 933,695 | 1,019,589 | 933,695 |
| rtree | retained | 10,000 | insert-single | 1 / call | 1 | 1,016,877 | 930,983 | 1,016,877 | 930,983 |
| rtree | retained | 10,000 | is-empty | 1 / call | 1 | 93,466 | 9,127 | 93,466 | 9,127 |
| rtree | retained | 10,000 | len | 1 / call | 1 | 93,472 | 9,133 | 93,472 | 9,133 |
| rtree | retained | 10,000 | populate | 10,000 / entry | 20 | 517,660,603 | 515,945,405 | 51,766.06 | 51,594.54 |
| rtree | retained | 10,000 | remove-batch | 32 / call | 1 | 4,842,355 | 4,756,606 | 151,323.59 | 148,643.94 |
| rtree | retained | 10,000 | remove-budget-4096 | 1 / call | 1 | 927,973 | 842,079 | 927,973 | 842,079 |
| rtree | retained | 10,000 | remove-budget-65536 | 1 / call | 1 | 927,973 | 842,079 | 927,973 | 842,079 |
| rtree | retained | 10,000 | remove-missing | 1 / call | 1 | 179,385 | 93,491 | 179,385 | 93,491 |
| rtree | retained | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 179,364 | 93,470 | 179,364 | 93,470 |
| rtree | retained | 10,000 | remove-single | 1 / call | 1 | 927,994 | 842,100 | 927,994 | 842,100 |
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
| rtree | retained | 100,000 | insert-batch | 32 / call | 1 | 3,538,754 | 3,453,005 | 110,586.06 | 107,906.41 |
| rtree | retained | 100,000 | insert-duplicate | 1 / call | 1 | 1,567,229 | 1,481,335 | 1,567,229 | 1,481,335 |
| rtree | retained | 100,000 | insert-single | 1 / call | 1 | 1,186,480 | 1,100,586 | 1,186,480 | 1,100,586 |
| rtree | retained | 100,000 | is-empty | 1 / call | 1 | 93,466 | 9,127 | 93,466 | 9,127 |
| rtree | retained | 100,000 | len | 1 / call | 1 | 93,472 | 9,133 | 93,472 | 9,133 |
| rtree | retained | 100,000 | populate | 100,000 / entry | 196 | 8,545,522,734 | 8,528,712,554 | 85,455.23 | 85,287.13 |
| rtree | retained | 100,000 | remove-batch | 32 / call | 1 | 21,975,309 | 21,889,560 | 686,728.41 | 684,048.75 |
| rtree | retained | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,683,705 | 2,597,811 | 2,683,705 | 2,597,811 |
| rtree | retained | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,683,705 | 2,597,811 | 2,683,705 | 2,597,811 |
| rtree | retained | 100,000 | remove-missing | 1 / call | 1 | 179,534 | 93,640 | 179,534 | 93,640 |
| rtree | retained | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 179,513 | 93,619 | 179,513 | 93,619 |
| rtree | retained | 100,000 | remove-single | 1 / call | 1 | 2,683,722 | 2,597,828 | 2,683,722 | 2,597,828 |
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
| rtree | stable | 100 | insert-batch | 32 / call | 1 | 1,508,986 | 1,422,787 | 47,155.81 | 44,462.09 |
| rtree | stable | 100 | insert-duplicate | 1 / call | 1 | 474,723 | 388,506 | 474,723 | 388,506 |
| rtree | stable | 100 | insert-single | 1 / call | 1 | 360,494 | 274,277 | 360,494 | 274,277 |
| rtree | stable | 100 | is-empty | 1 / call | 1 | 94,199 | 9,625 | 94,199 | 9,625 |
| rtree | stable | 100 | len | 1 / call | 1 | 94,205 | 9,631 | 94,205 | 9,631 |
| rtree | stable | 100 | populate | 100 / entry | 1 | 3,027,699 | 2,941,724 | 30,276.99 | 29,417.24 |
| rtree | stable | 100 | remove-batch | 32 / call | 1 | 1,196,727 | 1,110,528 | 37,397.72 | 34,704 |
| rtree | stable | 100 | remove-budget-4096 | 1 / call | 1 | 358,450 | 272,199 | 358,450 | 272,199 |
| rtree | stable | 100 | remove-budget-65536 | 1 / call | 1 | 358,450 | 272,199 | 358,450 | 272,199 |
| rtree | stable | 100 | remove-missing | 1 / call | 1 | 102,758 | 16,541 | 102,758 | 16,541 |
| rtree | stable | 100 | remove-missing-budget-1 | 1 / call | 1 | 102,538 | 16,287 | 102,538 | 16,287 |
| rtree | stable | 100 | remove-single | 1 / call | 1 | 358,670 | 272,453 | 358,670 | 272,453 |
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
| rtree | stable | 10,000 | insert-batch | 32 / call | 1 | 3,336,567 | 3,250,472 | 104,267.72 | 101,577.25 |
| rtree | stable | 10,000 | insert-duplicate | 1 / call | 1 | 1,024,679 | 938,563 | 1,024,679 | 938,563 |
| rtree | stable | 10,000 | insert-single | 1 / call | 1 | 1,021,967 | 935,851 | 1,021,967 | 935,851 |
| rtree | stable | 10,000 | is-empty | 1 / call | 1 | 94,429 | 9,754 | 94,429 | 9,754 |
| rtree | stable | 10,000 | len | 1 / call | 1 | 94,435 | 9,760 | 94,435 | 9,760 |
| rtree | stable | 10,000 | populate | 10,000 / entry | 20 | 536,757,545 | 535,035,622 | 53,675.75 | 53,503.56 |
| rtree | stable | 10,000 | remove-batch | 32 / call | 1 | 5,016,899 | 4,930,804 | 156,778.09 | 154,087.62 |
| rtree | stable | 10,000 | remove-budget-4096 | 1 / call | 1 | 854,030 | 767,769 | 854,030 | 767,769 |
| rtree | stable | 10,000 | remove-budget-65536 | 1 / call | 1 | 854,030 | 767,769 | 854,030 | 767,769 |
| rtree | stable | 10,000 | remove-missing | 1 / call | 1 | 102,546 | 16,430 | 102,546 | 16,430 |
| rtree | stable | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 102,567 | 16,306 | 102,567 | 16,306 |
| rtree | stable | 10,000 | remove-single | 1 / call | 1 | 854,009 | 767,893 | 854,009 | 767,893 |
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
| rtree | stable | 100,000 | insert-batch | 32 / call | 1 | 3,785,108 | 3,699,013 | 118,284.62 | 115,594.16 |
| rtree | stable | 100,000 | insert-duplicate | 1 / call | 1 | 1,729,776 | 1,643,660 | 1,729,776 | 1,643,660 |
| rtree | stable | 100,000 | insert-single | 1 / call | 1 | 1,191,980 | 1,105,864 | 1,191,980 | 1,105,864 |
| rtree | stable | 100,000 | is-empty | 1 / call | 1 | 94,429 | 9,754 | 94,429 | 9,754 |
| rtree | stable | 100,000 | len | 1 / call | 1 | 94,435 | 9,760 | 94,435 | 9,760 |
| rtree | stable | 100,000 | populate | 100,000 / entry | 196 | 8,793,323,322 | 8,776,447,292 | 87,933.23 | 87,764.47 |
| rtree | stable | 100,000 | remove-batch | 32 / call | 1 | 19,484,391 | 19,398,296 | 608,887.22 | 606,196.75 |
| rtree | stable | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,224,017 | 2,137,756 | 2,224,017 | 2,137,756 |
| rtree | stable | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,224,017 | 2,137,756 | 2,224,017 | 2,137,756 |
| rtree | stable | 100,000 | remove-missing | 1 / call | 1 | 102,701 | 16,585 | 102,701 | 16,585 |
| rtree | stable | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 102,722 | 16,461 | 102,722 | 16,461 |
| rtree | stable | 100,000 | remove-single | 1 / call | 1 | 2,223,992 | 2,137,876 | 2,223,992 | 2,137,876 |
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
| set | retained | 100 | clear-full-bounded | 100 / keys | 1 | 1,083,126 | 997,359 | 10,831.26 | 9,973.59 |
| set | retained | 100 | clear-prefix-32 | 32 / keys | 1 | 569,299 | 483,532 | 17,790.59 | 15,110.38 |
| set | retained | 100 | clear-zero | 1 / call | 1 | 91,477 | 6,094 | 91,477 | 6,094 |
| set | retained | 100 | contains-hit-32 | 32 / keys | 1 | 205,184 | 120,479 | 6,412 | 3,764.97 |
| set | retained | 100 | contains-miss-32 | 32 / keys | 1 | 203,020 | 118,315 | 6,344.38 | 3,697.34 |
| set | retained | 100 | copied-full | 100 / keys | 1 | 1,210,833 | 1,123,194 | 12,108.33 | 11,231.94 |
| set | retained | 100 | copy-into-full-bounded | 100 / keys | 1 | 1,991,342 | 1,905,586 | 19,913.42 | 19,055.86 |
| set | retained | 100 | difference-half-overlap | 100 / keys | 1 | 887,683 | 799,930 | 8,876.83 | 7,999.30 |
| set | retained | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 1,585,502 | 1,499,735 | 15,855.02 | 14,997.35 |
| set | retained | 100 | extend-existing-32 | 32 / keys | 1 | 499,942 | 414,320 | 15,623.19 | 12,947.50 |
| set | retained | 100 | extend-new-32 | 32 / keys | 1 | 836,306 | 750,684 | 26,134.56 | 23,458.88 |
| set | retained | 100 | find-first | 1 / keys | 1 | 107,327 | 22,856 | 107,327 | 22,856 |
| set | retained | 100 | find-last | 100 / keys | 1 | 158,903 | 74,432 | 1,589.03 | 744.32 |
| set | retained | 100 | find-miss | 100 / keys | 1 | 158,991 | 74,520 | 1,589.91 | 745.20 |
| set | retained | 100 | first | 1 / call | 1 | 107,709 | 23,238 | 107,709 | 23,238 |
| set | retained | 100 | fold-full | 100 / keys | 1 | 158,226 | 73,755 | 1,582.26 | 737.55 |
| set | retained | 100 | for-each-full | 100 / keys | 1 | 158,917 | 74,446 | 1,589.17 | 744.46 |
| set | retained | 100 | from-iter-full | 100 / keys | 1 | 1,982,896 | 1,895,230 | 19,828.96 | 18,952.30 |
| set | retained | 100 | get-hit-32 | 32 / keys | 1 | 204,833 | 120,128 | 6,401.03 | 3,754 |
| set | retained | 100 | get-miss-32 | 32 / keys | 1 | 201,965 | 117,260 | 6,311.41 | 3,664.38 |
| set | retained | 100 | insert-existing-32 | 32 / keys | 1 | 505,009 | 419,273 | 15,781.53 | 13,102.28 |
| set | retained | 100 | insert-new-32 | 32 / keys | 1 | 840,260 | 754,524 | 26,258.12 | 23,578.88 |
| set | retained | 100 | insert-new-one | 1 / keys | 1 | 186,742 | 100,975 | 186,742 | 100,975 |
| set | retained | 100 | intersection-half-overlap | 100 / keys | 1 | 887,775 | 800,022 | 8,877.75 | 8,000.22 |
| set | retained | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 1,576,446 | 1,490,679 | 15,764.46 | 14,906.79 |
| set | retained | 100 | is-empty | 1 / call | 1 | 93,346 | 8,994 | 93,346 | 8,994 |
| set | retained | 100 | iter-from-75pct-32 | 25 / keys | 1 | 118,999 | 34,528 | 4,759.96 | 1,381.12 |
| set | retained | 100 | iter-full | 100 / keys | 1 | 160,103 | 75,632 | 1,601.03 | 756.32 |
| set | retained | 100 | iter-prefix-32 | 32 / keys | 1 | 121,270 | 36,799 | 3,789.69 | 1,149.97 |
| set | retained | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 129,630 | 45,159 | 4,050.94 | 1,411.22 |
| set | retained | 100 | iter-reverse-full | 100 / keys | 1 | 166,908 | 82,437 | 1,669.08 | 824.37 |
| set | retained | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 123,864 | 39,393 | 3,870.75 | 1,231.03 |
| set | retained | 100 | last | 1 / call | 1 | 111,491 | 27,020 | 111,491 | 27,020 |
| set | retained | 100 | len | 1 / call | 1 | 93,355 | 9,003 | 93,355 | 9,003 |
| set | retained | 100 | new-empty | 1 / call | 1 | 253,006 | 165,738 | 253,006 | 165,738 |
| set | retained | 100 | pop-first-32 | 32 / keys | 1 | 2,327,076 | 2,241,309 | 72,721.12 | 70,040.91 |
| set | retained | 100 | pop-last-32 | 32 / keys | 1 | 2,322,805 | 2,237,038 | 72,587.66 | 69,907.44 |
| set | retained | 100 | populate | 100 / entry | 1 | 1,648,136 | 1,562,546 | 16,481.36 | 15,625.46 |
| set | retained | 100 | range-empty | 1 / call | 1 | 107,376 | 22,905 | 107,376 | 22,905 |
| set | retained | 100 | range-middle-32 | 32 / keys | 1 | 132,932 | 48,461 | 4,154.12 | 1,514.41 |
| set | retained | 100 | range-reverse-middle-32 | 32 / keys | 1 | 139,911 | 55,440 | 4,372.22 | 1,732.50 |
| set | retained | 100 | read-page-middle-32 | 32 / keys | 1 | 132,460 | 47,989 | 4,139.38 | 1,499.66 |
| set | retained | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 139,001 | 54,530 | 4,343.78 | 1,704.06 |
| set | retained | 100 | read-page-zero | 1 / call | 1 | 89,930 | 5,578 | 89,930 | 5,578 |
| set | retained | 100 | remove-miss-32 | 32 / keys | 1 | 709,152 | 623,416 | 22,161 | 19,481.75 |
| set | retained | 100 | remove-present-32 | 32 / keys | 1 | 2,320,040 | 2,234,304 | 72,501.25 | 69,822 |
| set | retained | 100 | retain-even-full-bounded | 100 / keys | 1 | 3,490,332 | 3,404,565 | 34,903.32 | 34,045.65 |
| set | retained | 100 | take-miss-32 | 32 / keys | 1 | 708,628 | 622,892 | 22,144.62 | 19,465.38 |
| set | retained | 100 | take-present-32 | 32 / keys | 1 | 2,328,644 | 2,242,908 | 72,770.12 | 70,090.88 |
| set | retained | 100 | try-extend-existing-32 | 32 / keys | 1 | 499,780 | 414,158 | 15,618.12 | 12,942.44 |
| set | retained | 100 | try-extend-new-32 | 32 / keys | 1 | 836,144 | 750,522 | 26,129.50 | 23,453.81 |
| set | retained | 100 | try-fold-full | 100 / keys | 1 | 236,179 | 151,708 | 2,361.79 | 1,517.08 |
| set | retained | 100 | try-next-prefix-32 | 32 / keys | 1 | 120,467 | 35,996 | 3,764.59 | 1,124.88 |
| set | retained | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 122,927 | 38,456 | 3,841.47 | 1,201.75 |
| set | retained | 100 | union-half-overlap | 100 / keys | 1 | 1,618,538 | 1,530,785 | 16,185.38 | 15,307.85 |
| set | retained | 100 | union-half-overlap-bounded | 200 / keys | 2 | 3,758,417 | 3,586,883 | 18,792.08 | 17,934.42 |
| set | retained | 10,000 | all-false-first | 1 / keys | 1 | 188,436 | 103,978 | 188,436 | 103,978 |
| set | retained | 10,000 | all-true-full | 10,000 / keys | 1 | 6,689,549 | 6,605,091 | 668.95 | 660.51 |
| set | retained | 10,000 | any-first | 1 / keys | 1 | 188,418 | 103,960 | 188,418 | 103,960 |
| set | retained | 10,000 | any-miss | 10,000 / keys | 1 | 6,689,529 | 6,605,071 | 668.95 | 660.51 |
| set | retained | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 125,879,175 | 125,021,516 | 12,587.92 | 12,502.15 |
| set | retained | 10,000 | clear-prefix-32 | 32 / keys | 1 | 1,103,360 | 1,017,593 | 34,480 | 31,799.78 |
| set | retained | 10,000 | clear-zero | 1 / call | 1 | 91,597 | 6,214 | 91,597 | 6,214 |
| set | retained | 10,000 | contains-hit-32 | 32 / keys | 1 | 398,520 | 313,790 | 12,453.75 | 9,805.94 |
| set | retained | 10,000 | contains-miss-32 | 32 / keys | 1 | 478,213 | 393,483 | 14,944.16 | 12,296.34 |
| set | retained | 10,000 | copied-full | 10,000 / keys | 1 | 84,550,036 | 84,462,370 | 8,455.00 | 8,446.24 |
| set | retained | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 205,398,295 | 204,540,636 | 20,539.83 | 20,454.06 |
| set | retained | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 48,733,804 | 48,646,051 | 4,873.38 | 4,864.61 |
| set | retained | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 159,671,329 | 158,813,659 | 15,967.13 | 15,881.37 |
| set | retained | 10,000 | extend-existing-32 | 32 / keys | 1 | 818,033 | 732,266 | 25,563.53 | 22,883.31 |
| set | retained | 10,000 | extend-new-32 | 32 / keys | 1 | 1,315,295 | 1,229,528 | 41,102.97 | 38,422.75 |
| set | retained | 10,000 | find-first | 1 / keys | 1 | 188,384 | 103,926 | 188,384 | 103,926 |
| set | retained | 10,000 | find-last | 10,000 / keys | 1 | 6,669,410 | 6,584,952 | 666.94 | 658.50 |
| set | retained | 10,000 | find-miss | 10,000 / keys | 1 | 6,669,498 | 6,585,040 | 666.95 | 658.50 |
| set | retained | 10,000 | first | 1 / call | 1 | 188,766 | 104,308 | 188,766 | 104,308 |
| set | retained | 10,000 | fold-full | 10,000 / keys | 1 | 6,658,713 | 6,574,255 | 665.87 | 657.43 |
| set | retained | 10,000 | for-each-full | 10,000 / keys | 1 | 6,718,804 | 6,634,346 | 671.88 | 663.43 |
| set | retained | 10,000 | from-iter-full | 10,000 / keys | 1 | 189,705,912 | 189,618,246 | 18,970.59 | 18,961.82 |
| set | retained | 10,000 | get-hit-32 | 32 / keys | 1 | 398,489 | 313,759 | 12,452.78 | 9,804.97 |
| set | retained | 10,000 | get-miss-32 | 32 / keys | 1 | 477,478 | 392,748 | 14,921.19 | 12,273.38 |
| set | retained | 10,000 | insert-existing-32 | 32 / keys | 1 | 821,676 | 736,054 | 25,677.38 | 23,001.69 |
| set | retained | 10,000 | insert-new-32 | 32 / keys | 1 | 1,316,473 | 1,230,851 | 41,139.78 | 38,464.09 |
| set | retained | 10,000 | insert-new-one | 1 / keys | 1 | 509,563 | 423,796 | 509,563 | 423,796 |
| set | retained | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 48,811,342 | 48,723,589 | 4,881.13 | 4,872.36 |
| set | retained | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 159,491,877 | 158,634,207 | 15,949.19 | 15,863.42 |
| set | retained | 10,000 | is-empty | 1 / call | 1 | 93,462 | 9,123 | 93,462 | 9,123 |
| set | retained | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 453,198 | 368,740 | 14,162.44 | 11,523.12 |
| set | retained | 10,000 | iter-full | 10,000 / keys | 1 | 6,779,390 | 6,694,932 | 677.94 | 669.49 |
| set | retained | 10,000 | iter-prefix-32 | 32 / keys | 1 | 282,626 | 198,168 | 8,832.06 | 6,192.75 |
| set | retained | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 482,544 | 398,086 | 15,079.50 | 12,440.19 |
| set | retained | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 7,097,775 | 7,013,317 | 709.78 | 701.33 |
| set | retained | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 473,855 | 389,397 | 14,807.97 | 12,168.66 |
| set | retained | 10,000 | last | 1 / call | 1 | 378,250 | 293,792 | 378,250 | 293,792 |
| set | retained | 10,000 | len | 1 / call | 1 | 93,471 | 9,132 | 93,471 | 9,132 |
| set | retained | 10,000 | new-empty | 1 / call | 1 | 253,006 | 165,738 | 253,006 | 165,738 |
| set | retained | 10,000 | pop-first-32 | 32 / keys | 1 | 2,572,991 | 2,487,224 | 80,405.97 | 77,725.75 |
| set | retained | 10,000 | pop-last-32 | 32 / keys | 1 | 2,664,077 | 2,578,310 | 83,252.41 | 80,572.19 |
| set | retained | 10,000 | populate | 10,000 / entry | 20 | 184,226,163 | 182,511,845 | 18,422.62 | 18,251.18 |
| set | retained | 10,000 | range-empty | 1 / call | 1 | 353,317 | 268,859 | 353,317 | 268,859 |
| set | retained | 10,000 | range-middle-32 | 32 / keys | 1 | 452,913 | 368,455 | 14,153.53 | 11,514.22 |
| set | retained | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 478,471 | 393,741 | 14,952.22 | 12,304.41 |
| set | retained | 10,000 | read-page-middle-32 | 32 / keys | 1 | 452,442 | 367,712 | 14,138.81 | 11,491 |
| set | retained | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 477,814 | 393,084 | 14,931.69 | 12,283.88 |
| set | retained | 10,000 | read-page-zero | 1 / call | 1 | 89,926 | 5,587 | 89,926 | 5,587 |
| set | retained | 10,000 | remove-miss-32 | 32 / keys | 1 | 1,243,901 | 1,158,279 | 38,871.91 | 36,196.22 |
| set | retained | 10,000 | remove-present-32 | 32 / keys | 1 | 2,574,475 | 2,488,853 | 80,452.34 | 77,776.66 |
| set | retained | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 449,551,100 | 448,693,441 | 44,955.11 | 44,869.34 |
| set | retained | 10,000 | take-miss-32 | 32 / keys | 1 | 1,243,473 | 1,157,851 | 38,858.53 | 36,182.84 |
| set | retained | 10,000 | take-present-32 | 32 / keys | 1 | 2,583,079 | 2,497,457 | 80,721.22 | 78,045.53 |
| set | retained | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 816,230 | 730,463 | 25,507.19 | 22,826.97 |
| set | retained | 10,000 | try-extend-new-32 | 32 / keys | 1 | 1,309,392 | 1,223,625 | 40,918.50 | 38,238.28 |
| set | retained | 10,000 | try-fold-full | 10,000 / keys | 1 | 14,409,166 | 14,324,708 | 1,440.92 | 1,432.47 |
| set | retained | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 281,823 | 197,365 | 8,806.97 | 6,167.66 |
| set | retained | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 472,696 | 388,238 | 14,771.75 | 12,132.44 |
| set | retained | 10,000 | union-half-overlap | 10,000 / keys | 1 | 127,802,287 | 127,714,534 | 12,780.23 | 12,771.45 |
| set | retained | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 385,785,062 | 384,069,722 | 19,289.25 | 19,203.49 |
| set | retained | 100,000 | all-false-first | 1 / keys | 1 | 191,618 | 107,160 | 191,618 | 107,160 |
| set | retained | 100,000 | all-true-full | 100,000 / keys | 1 | 65,577,117 | 65,492,659 | 655.77 | 654.93 |
| set | retained | 100,000 | any-first | 1 / keys | 1 | 191,600 | 107,142 | 191,600 | 107,142 |
| set | retained | 100,000 | any-miss | 100,000 / keys | 1 | 65,577,097 | 65,492,639 | 655.77 | 654.93 |
| set | retained | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 2,049,712,863 | 2,041,307,708 | 20,497.13 | 20,413.08 |
| set | retained | 100,000 | clear-prefix-32 | 32 / keys | 1 | 1,198,302 | 1,112,535 | 37,446.94 | 34,766.72 |
| set | retained | 100,000 | clear-zero | 1 / call | 1 | 91,597 | 6,214 | 91,597 | 6,214 |
| set | retained | 100,000 | contains-hit-32 | 32 / keys | 1 | 403,085 | 318,355 | 12,596.41 | 9,948.59 |
| set | retained | 100,000 | contains-miss-32 | 32 / keys | 1 | 482,821 | 398,091 | 15,088.16 | 12,440.34 |
| set | retained | 100,000 | copied-full | 100,000 / keys | 1 | 830,163,128 | 830,075,479 | 8,301.63 | 8,300.75 |
| set | retained | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 2,334,697,643 | 2,326,292,488 | 23,346.98 | 23,262.92 |
| set | retained | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 477,256,231 | 477,168,478 | 4,772.56 | 4,771.68 |
| set | retained | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 1,876,597,281 | 1,868,192,115 | 18,765.97 | 18,681.92 |
| set | retained | 100,000 | extend-existing-32 | 32 / keys | 1 | 990,586 | 904,819 | 30,955.81 | 28,275.59 |
| set | retained | 100,000 | extend-new-32 | 32 / keys | 1 | 1,478,470 | 1,392,703 | 46,202.19 | 43,521.97 |
| set | retained | 100,000 | find-first | 1 / keys | 1 | 191,566 | 107,108 | 191,566 | 107,108 |
| set | retained | 100,000 | find-last | 100,000 / keys | 1 | 65,376,978 | 65,292,520 | 653.77 | 652.93 |
| set | retained | 100,000 | find-miss | 100,000 / keys | 1 | 65,377,066 | 65,292,608 | 653.77 | 652.93 |
| set | retained | 100,000 | first | 1 / call | 1 | 191,948 | 107,490 | 191,948 | 107,490 |
| set | retained | 100,000 | fold-full | 100,000 / keys | 1 | 65,276,281 | 65,191,823 | 652.76 | 651.92 |
| set | retained | 100,000 | for-each-full | 100,000 / keys | 1 | 65,876,372 | 65,791,914 | 658.76 | 657.92 |
| set | retained | 100,000 | from-iter-full | 100,000 / keys | 1 | 1,947,895,847 | 1,947,808,181 | 19,478.96 | 19,478.08 |
| set | retained | 100,000 | get-hit-32 | 32 / keys | 1 | 403,054 | 318,324 | 12,595.44 | 9,947.62 |
| set | retained | 100,000 | get-miss-32 | 32 / keys | 1 | 482,086 | 397,356 | 15,065.19 | 12,417.38 |
| set | retained | 100,000 | insert-existing-32 | 32 / keys | 1 | 994,009 | 908,387 | 31,062.78 | 28,387.09 |
| set | retained | 100,000 | insert-new-32 | 32 / keys | 1 | 1,482,469 | 1,396,847 | 46,327.16 | 43,651.47 |
| set | retained | 100,000 | insert-new-one | 1 / keys | 1 | 509,667 | 423,900 | 509,667 | 423,900 |
| set | retained | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 485,586,255 | 485,498,502 | 4,855.86 | 4,854.99 |
| set | retained | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 1,881,226,192 | 1,872,821,026 | 18,812.26 | 18,728.21 |
| set | retained | 100,000 | is-empty | 1 / call | 1 | 93,462 | 9,123 | 93,462 | 9,123 |
| set | retained | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 530,210 | 445,752 | 16,569.06 | 13,929.75 |
| set | retained | 100,000 | iter-full | 100,000 / keys | 1 | 66,476,958 | 66,392,500 | 664.77 | 663.92 |
| set | retained | 100,000 | iter-prefix-32 | 32 / keys | 1 | 366,227 | 281,769 | 11,444.59 | 8,805.28 |
| set | retained | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 495,224 | 410,766 | 15,475.75 | 12,836.44 |
| set | retained | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 69,653,363 | 69,568,905 | 696.53 | 695.69 |
| set | retained | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 497,862 | 413,404 | 15,558.19 | 12,918.88 |
| set | retained | 100,000 | last | 1 / call | 1 | 399,129 | 314,671 | 399,129 | 314,671 |
| set | retained | 100,000 | len | 1 / call | 1 | 93,471 | 9,132 | 93,471 | 9,132 |
| set | retained | 100,000 | new-empty | 1 / call | 1 | 253,006 | 165,738 | 253,006 | 165,738 |
| set | retained | 100,000 | pop-first-32 | 32 / keys | 1 | 2,783,797 | 2,698,030 | 86,993.66 | 84,313.44 |
| set | retained | 100,000 | pop-last-32 | 32 / keys | 1 | 3,288,359 | 3,202,592 | 102,761.22 | 100,081 |
| set | retained | 100,000 | populate | 100,000 / entry | 196 | 2,974,945,276 | 2,958,143,720 | 29,749.45 | 29,581.44 |
| set | retained | 100,000 | range-empty | 1 / call | 1 | 352,985 | 268,527 | 352,985 | 268,527 |
| set | retained | 100,000 | range-middle-32 | 32 / keys | 1 | 537,205 | 452,747 | 16,787.66 | 14,148.34 |
| set | retained | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 584,604 | 499,874 | 18,268.88 | 15,621.06 |
| set | retained | 100,000 | read-page-middle-32 | 32 / keys | 1 | 536,706 | 451,976 | 16,772.06 | 14,124.25 |
| set | retained | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 583,888 | 499,158 | 18,246.50 | 15,598.69 |
| set | retained | 100,000 | read-page-zero | 1 / call | 1 | 89,926 | 5,587 | 89,926 | 5,587 |
| set | retained | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,223,197 | 1,137,575 | 38,224.91 | 35,549.22 |
| set | retained | 100,000 | remove-present-32 | 32 / keys | 1 | 2,789,804 | 2,704,182 | 87,181.38 | 84,505.69 |
| set | retained | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 5,115,967,927 | 5,107,562,772 | 51,159.68 | 51,075.63 |
| set | retained | 100,000 | take-miss-32 | 32 / keys | 1 | 1,222,769 | 1,137,147 | 38,211.53 | 35,535.84 |
| set | retained | 100,000 | take-present-32 | 32 / keys | 1 | 2,798,392 | 2,712,770 | 87,449.75 | 84,774.06 |
| set | retained | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 989,327 | 903,560 | 30,916.47 | 28,236.25 |
| set | retained | 100,000 | try-extend-new-32 | 32 / keys | 1 | 1,478,183 | 1,392,416 | 46,193.22 | 43,513 |
| set | retained | 100,000 | try-fold-full | 100,000 / keys | 1 | 142,776,734 | 142,692,276 | 1,427.77 | 1,426.92 |
| set | retained | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 365,424 | 280,966 | 11,419.50 | 8,780.19 |
| set | retained | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 496,703 | 412,245 | 15,521.97 | 12,882.66 |
| set | retained | 100,000 | union-half-overlap | 100,000 / keys | 1 | 1,265,330,384 | 1,265,242,631 | 12,653.30 | 12,652.43 |
| set | retained | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 4,165,310,903 | 4,148,500,571 | 20,826.55 | 20,742.50 |
| set | stable | 100 | all-false-first | 1 / keys | 1 | 196,842 | 112,269 | 196,842 | 112,269 |
| set | stable | 100 | all-true-full | 100 / keys | 1 | 251,837 | 167,264 | 2,518.37 | 1,672.64 |
| set | stable | 100 | any-first | 1 / keys | 1 | 196,824 | 112,251 | 196,824 | 112,251 |
| set | stable | 100 | any-miss | 100 / keys | 1 | 251,817 | 167,244 | 2,518.17 | 1,672.44 |
| set | stable | 100 | clear-full-bounded | 100 / keys | 1 | 1,298,399 | 1,212,293 | 12,983.99 | 12,122.93 |
| set | stable | 100 | clear-prefix-32 | 32 / keys | 1 | 764,479 | 678,373 | 23,889.97 | 21,199.16 |
| set | stable | 100 | clear-zero | 1 / call | 1 | 92,526 | 6,921 | 92,526 | 6,921 |
| set | stable | 100 | contains-hit-32 | 32 / keys | 1 | 426,073 | 341,266 | 13,314.78 | 10,664.56 |
| set | stable | 100 | contains-miss-32 | 32 / keys | 1 | 423,909 | 339,102 | 13,247.16 | 10,596.94 |
| set | stable | 100 | copied-full | 100 / keys | 1 | 1,198,020 | 1,110,020 | 11,980.20 | 11,100.20 |
| set | stable | 100 | copy-into-full-bounded | 100 / keys | 1 | 2,287,161 | 2,201,055 | 22,871.61 | 22,010.55 |
| set | stable | 100 | difference-half-overlap | 100 / keys | 1 | 1,064,798 | 976,684 | 10,647.98 | 9,766.84 |
| set | stable | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 2,266,410 | 2,180,304 | 22,664.10 | 21,803.04 |
| set | stable | 100 | extend-existing-32 | 32 / keys | 1 | 797,436 | 711,464 | 24,919.88 | 22,233.25 |
| set | stable | 100 | extend-new-32 | 32 / keys | 1 | 969,632 | 883,660 | 30,301 | 27,614.38 |
| set | stable | 100 | find-first | 1 / keys | 1 | 196,790 | 112,217 | 196,790 | 112,217 |
| set | stable | 100 | find-last | 100 / keys | 1 | 251,498 | 166,925 | 2,514.98 | 1,669.25 |
| set | stable | 100 | find-miss | 100 / keys | 1 | 251,586 | 167,013 | 2,515.86 | 1,670.13 |
| set | stable | 100 | first | 1 / call | 1 | 197,172 | 112,599 | 197,172 | 112,599 |
| set | stable | 100 | fold-full | 100 / keys | 1 | 250,821 | 166,248 | 2,508.21 | 1,662.48 |
| set | stable | 100 | for-each-full | 100 / keys | 1 | 251,512 | 166,939 | 2,515.12 | 1,669.39 |
| set | stable | 100 | from-iter-full | 100 / keys | 1 | 2,263,972 | 2,175,967 | 22,639.72 | 21,759.67 |
| set | stable | 100 | get-hit-32 | 32 / keys | 1 | 425,722 | 340,915 | 13,303.81 | 10,653.59 |
| set | stable | 100 | get-miss-32 | 32 / keys | 1 | 422,854 | 338,047 | 13,214.19 | 10,563.97 |
| set | stable | 100 | insert-existing-32 | 32 / keys | 1 | 802,503 | 716,417 | 25,078.22 | 22,388.03 |
| set | stable | 100 | insert-new-32 | 32 / keys | 1 | 973,586 | 887,500 | 30,424.56 | 27,734.38 |
| set | stable | 100 | insert-new-one | 1 / keys | 1 | 356,491 | 270,385 | 356,491 | 270,385 |
| set | stable | 100 | intersection-half-overlap | 100 / keys | 1 | 1,064,890 | 976,776 | 10,648.90 | 9,767.76 |
| set | stable | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 2,257,354 | 2,171,248 | 22,573.54 | 21,712.48 |
| set | stable | 100 | is-empty | 1 / call | 1 | 94,228 | 9,654 | 94,228 | 9,654 |
| set | stable | 100 | iter-from-75pct-32 | 25 / keys | 1 | 209,245 | 124,672 | 8,369.80 | 4,986.88 |
| set | stable | 100 | iter-full | 100 / keys | 1 | 252,698 | 168,125 | 2,526.98 | 1,681.25 |
| set | stable | 100 | iter-prefix-32 | 32 / keys | 1 | 211,516 | 126,943 | 6,609.88 | 3,966.97 |
| set | stable | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 219,876 | 135,303 | 6,871.12 | 4,228.22 |
| set | stable | 100 | iter-reverse-full | 100 / keys | 1 | 259,503 | 174,930 | 2,595.03 | 1,749.30 |
| set | stable | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 214,110 | 129,537 | 6,690.94 | 4,048.03 |
| set | stable | 100 | last | 1 / call | 1 | 120,954 | 36,381 | 120,954 | 36,381 |
| set | stable | 100 | len | 1 / call | 1 | 94,237 | 9,663 | 94,237 | 9,663 |
| set | stable | 100 | new-empty | 1 / call | 1 | 407,014 | 319,524 | 407,014 | 319,524 |
| set | stable | 100 | pop-first-32 | 32 / keys | 1 | 2,682,722 | 2,596,616 | 83,835.06 | 81,144.25 |
| set | stable | 100 | pop-last-32 | 32 / keys | 1 | 2,677,284 | 2,591,178 | 83,665.12 | 80,974.31 |
| set | stable | 100 | populate | 100 / entry | 1 | 2,100,946 | 2,015,006 | 21,009.46 | 20,150.06 |
| set | stable | 100 | range-empty | 1 / call | 1 | 116,839 | 32,266 | 116,839 | 32,266 |
| set | stable | 100 | range-middle-32 | 32 / keys | 1 | 223,961 | 139,388 | 6,998.78 | 4,355.88 |
| set | stable | 100 | range-reverse-middle-32 | 32 / keys | 1 | 230,936 | 146,363 | 7,216.75 | 4,573.84 |
| set | stable | 100 | read-page-middle-32 | 32 / keys | 1 | 223,485 | 138,912 | 6,983.91 | 4,341 |
| set | stable | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 230,026 | 145,453 | 7,188.31 | 4,545.41 |
| set | stable | 100 | read-page-zero | 1 / call | 1 | 90,812 | 6,238 | 90,812 | 6,238 |
| set | stable | 100 | remove-miss-32 | 32 / keys | 1 | 929,622 | 843,536 | 29,050.69 | 26,360.50 |
| set | stable | 100 | remove-present-32 | 32 / keys | 1 | 2,675,959 | 2,589,873 | 83,623.72 | 80,933.53 |
| set | stable | 100 | retain-even-full-bounded | 100 / keys | 1 | 3,945,784 | 3,859,678 | 39,457.84 | 38,596.78 |
| set | stable | 100 | take-miss-32 | 32 / keys | 1 | 929,098 | 843,012 | 29,034.31 | 26,344.12 |
| set | stable | 100 | take-present-32 | 32 / keys | 1 | 2,684,563 | 2,598,477 | 83,892.59 | 81,202.41 |
| set | stable | 100 | try-extend-existing-32 | 32 / keys | 1 | 797,274 | 711,302 | 24,914.81 | 22,228.19 |
| set | stable | 100 | try-extend-new-32 | 32 / keys | 1 | 969,470 | 883,498 | 30,295.94 | 27,609.31 |
| set | stable | 100 | try-fold-full | 100 / keys | 1 | 328,774 | 244,201 | 3,287.74 | 2,442.01 |
| set | stable | 100 | try-next-prefix-32 | 32 / keys | 1 | 210,713 | 126,140 | 6,584.78 | 3,941.88 |
| set | stable | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 213,173 | 128,600 | 6,661.66 | 4,018.75 |
| set | stable | 100 | union-half-overlap | 100 / keys | 1 | 1,790,362 | 1,702,248 | 17,903.62 | 17,022.48 |
| set | stable | 100 | union-half-overlap-bounded | 200 / keys | 2 | 4,655,715 | 4,483,503 | 23,278.58 | 22,417.51 |
| set | stable | 10,000 | all-false-first | 1 / keys | 1 | 201,620 | 117,060 | 201,620 | 117,060 |
| set | stable | 10,000 | all-true-full | 10,000 / keys | 1 | 7,123,338 | 7,038,778 | 712.33 | 703.88 |
| set | stable | 10,000 | any-first | 1 / keys | 1 | 201,602 | 117,042 | 201,602 | 117,042 |
| set | stable | 10,000 | any-miss | 10,000 / keys | 1 | 7,123,318 | 7,038,758 | 712.33 | 703.88 |
| set | stable | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 137,567,283 | 136,706,223 | 13,756.73 | 13,670.62 |
| set | stable | 10,000 | clear-prefix-32 | 32 / keys | 1 | 1,324,691 | 1,238,585 | 41,396.59 | 38,705.78 |
| set | stable | 10,000 | clear-zero | 1 / call | 1 | 92,871 | 7,152 | 92,871 | 7,152 |
| set | stable | 10,000 | contains-hit-32 | 32 / keys | 1 | 731,123 | 646,161 | 22,847.59 | 20,192.53 |
| set | stable | 10,000 | contains-miss-32 | 32 / keys | 1 | 730,816 | 645,854 | 22,838 | 20,182.94 |
| set | stable | 10,000 | copied-full | 10,000 / keys | 1 | 84,148,941 | 84,060,936 | 8,414.89 | 8,406.09 |
| set | stable | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 273,842,601 | 272,981,541 | 27,384.26 | 27,298.15 |
| set | stable | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 49,077,930 | 48,989,816 | 4,907.79 | 4,898.98 |
| set | stable | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 266,747,890 | 265,886,830 | 26,674.79 | 26,588.68 |
| set | stable | 10,000 | extend-existing-32 | 32 / keys | 1 | 1,227,072 | 1,140,966 | 38,346 | 35,655.19 |
| set | stable | 10,000 | extend-new-32 | 32 / keys | 1 | 1,726,619 | 1,640,513 | 53,956.84 | 51,266.03 |
| set | stable | 10,000 | find-first | 1 / keys | 1 | 201,568 | 117,008 | 201,568 | 117,008 |
| set | stable | 10,000 | find-last | 10,000 / keys | 1 | 7,103,199 | 7,018,639 | 710.32 | 701.86 |
| set | stable | 10,000 | find-miss | 10,000 / keys | 1 | 7,103,287 | 7,018,727 | 710.33 | 701.87 |
| set | stable | 10,000 | first | 1 / call | 1 | 201,950 | 117,390 | 201,950 | 117,390 |
| set | stable | 10,000 | fold-full | 10,000 / keys | 1 | 7,092,502 | 7,007,942 | 709.25 | 700.79 |
| set | stable | 10,000 | for-each-full | 10,000 / keys | 1 | 7,152,593 | 7,068,033 | 715.26 | 706.80 |
| set | stable | 10,000 | from-iter-full | 10,000 / keys | 1 | 258,950,962 | 258,862,957 | 25,895.10 | 25,886.30 |
| set | stable | 10,000 | get-hit-32 | 32 / keys | 1 | 731,092 | 646,130 | 22,846.62 | 20,191.56 |
| set | stable | 10,000 | get-miss-32 | 32 / keys | 1 | 730,081 | 645,119 | 22,815.03 | 20,159.97 |
| set | stable | 10,000 | insert-existing-32 | 32 / keys | 1 | 1,230,726 | 1,144,754 | 38,460.19 | 35,773.56 |
| set | stable | 10,000 | insert-new-32 | 32 / keys | 1 | 1,727,808 | 1,641,836 | 53,994 | 51,307.38 |
| set | stable | 10,000 | insert-new-one | 1 / keys | 1 | 363,033 | 276,927 | 363,033 | 276,927 |
| set | stable | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 49,155,468 | 49,067,354 | 4,915.55 | 4,906.74 |
| set | stable | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 266,567,994 | 265,706,934 | 26,656.80 | 26,570.69 |
| set | stable | 10,000 | is-empty | 1 / call | 1 | 94,569 | 9,894 | 94,569 | 9,894 |
| set | stable | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 147,948 | 63,388 | 4,623.38 | 1,980.88 |
| set | stable | 10,000 | iter-full | 10,000 / keys | 1 | 7,213,179 | 7,128,619 | 721.32 | 712.86 |
| set | stable | 10,000 | iter-prefix-32 | 32 / keys | 1 | 216,593 | 132,033 | 6,768.53 | 4,126.03 |
| set | stable | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 177,294 | 92,734 | 5,540.44 | 2,897.94 |
| set | stable | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 7,545,512 | 7,460,952 | 754.55 | 746.10 |
| set | stable | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 167,822 | 83,262 | 5,244.44 | 2,601.94 |
| set | stable | 10,000 | last | 1 / call | 1 | 151,434 | 66,874 | 151,434 | 66,874 |
| set | stable | 10,000 | len | 1 / call | 1 | 94,578 | 9,903 | 94,578 | 9,903 |
| set | stable | 10,000 | new-empty | 1 / call | 1 | 407,014 | 319,410 | 407,014 | 319,410 |
| set | stable | 10,000 | pop-first-32 | 32 / keys | 1 | 3,022,485 | 2,936,379 | 94,452.66 | 91,761.84 |
| set | stable | 10,000 | pop-last-32 | 32 / keys | 1 | 3,114,075 | 3,027,969 | 97,314.84 | 94,624.03 |
| set | stable | 10,000 | populate | 10,000 / entry | 20 | 253,383,727 | 251,664,917 | 25,338.37 | 25,166.49 |
| set | stable | 10,000 | range-empty | 1 / call | 1 | 126,501 | 41,941 | 126,501 | 41,941 |
| set | stable | 10,000 | range-middle-32 | 32 / keys | 1 | 147,663 | 63,103 | 4,614.47 | 1,971.97 |
| set | stable | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 172,495 | 87,663 | 5,390.47 | 2,739.47 |
| set | stable | 10,000 | read-page-middle-32 | 32 / keys | 1 | 146,958 | 62,126 | 4,592.44 | 1,941.44 |
| set | stable | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 172,066 | 87,234 | 5,377.06 | 2,726.06 |
| set | stable | 10,000 | read-page-zero | 1 / call | 1 | 91,033 | 6,358 | 91,033 | 6,358 |
| set | stable | 10,000 | remove-miss-32 | 32 / keys | 1 | 1,495,927 | 1,409,955 | 46,747.72 | 44,061.09 |
| set | stable | 10,000 | remove-present-32 | 32 / keys | 1 | 3,023,980 | 2,938,008 | 94,499.38 | 91,812.75 |
| set | stable | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 504,628,187 | 503,767,127 | 50,462.82 | 50,376.71 |
| set | stable | 10,000 | take-miss-32 | 32 / keys | 1 | 1,495,499 | 1,409,527 | 46,734.34 | 44,047.72 |
| set | stable | 10,000 | take-present-32 | 32 / keys | 1 | 3,032,584 | 2,946,612 | 94,768.25 | 92,081.62 |
| set | stable | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 1,225,269 | 1,139,163 | 38,289.66 | 35,598.84 |
| set | stable | 10,000 | try-extend-new-32 | 32 / keys | 1 | 1,720,716 | 1,634,610 | 53,772.38 | 51,081.56 |
| set | stable | 10,000 | try-fold-full | 10,000 / keys | 1 | 14,842,955 | 14,758,395 | 1,484.30 | 1,475.84 |
| set | stable | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 215,790 | 131,230 | 6,743.44 | 4,100.94 |
| set | stable | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 166,663 | 82,103 | 5,208.22 | 2,565.72 |
| set | stable | 10,000 | union-half-overlap | 10,000 / keys | 1 | 127,484,378 | 127,396,264 | 12,748.44 | 12,739.63 |
| set | stable | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 531,936,771 | 530,214,651 | 26,596.84 | 26,510.73 |
| set | stable | 100,000 | all-false-first | 1 / keys | 1 | 204,802 | 120,242 | 204,802 | 120,242 |
| set | stable | 100,000 | all-true-full | 100,000 / keys | 1 | 69,142,123 | 69,057,563 | 691.42 | 690.58 |
| set | stable | 100,000 | any-first | 1 / keys | 1 | 204,784 | 120,224 | 204,784 | 120,224 |
| set | stable | 100,000 | any-miss | 100,000 / keys | 1 | 69,142,103 | 69,057,543 | 691.42 | 690.58 |
| set | stable | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 2,179,736,215 | 2,171,297,827 | 21,797.36 | 21,712.98 |
| set | stable | 100,000 | clear-prefix-32 | 32 / keys | 1 | 1,395,662 | 1,309,556 | 43,614.44 | 40,923.62 |
| set | stable | 100,000 | clear-zero | 1 / call | 1 | 92,871 | 7,152 | 92,871 | 7,152 |
| set | stable | 100,000 | contains-hit-32 | 32 / keys | 1 | 815,688 | 730,726 | 25,490.25 | 22,835.19 |
| set | stable | 100,000 | contains-miss-32 | 32 / keys | 1 | 735,424 | 650,462 | 22,982 | 20,326.94 |
| set | stable | 100,000 | copied-full | 100,000 / keys | 1 | 824,900,159 | 824,812,149 | 8,249.00 | 8,248.12 |
| set | stable | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 2,839,378,477 | 2,830,940,089 | 28,393.78 | 28,309.40 |
| set | stable | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 478,937,092 | 478,848,978 | 4,789.37 | 4,788.49 |
| set | stable | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 2,766,333,234 | 2,757,894,846 | 27,663.33 | 27,578.95 |
| set | stable | 100,000 | extend-existing-32 | 32 / keys | 1 | 1,399,625 | 1,313,519 | 43,738.28 | 41,047.47 |
| set | stable | 100,000 | extend-new-32 | 32 / keys | 1 | 1,889,794 | 1,803,688 | 59,056.06 | 56,365.25 |
| set | stable | 100,000 | find-first | 1 / keys | 1 | 204,750 | 120,190 | 204,750 | 120,190 |
| set | stable | 100,000 | find-last | 100,000 / keys | 1 | 68,941,984 | 68,857,424 | 689.42 | 688.57 |
| set | stable | 100,000 | find-miss | 100,000 / keys | 1 | 68,942,072 | 68,857,512 | 689.42 | 688.58 |
| set | stable | 100,000 | first | 1 / call | 1 | 205,132 | 120,572 | 205,132 | 120,572 |
| set | stable | 100,000 | fold-full | 100,000 / keys | 1 | 68,841,287 | 68,756,727 | 688.41 | 687.57 |
| set | stable | 100,000 | for-each-full | 100,000 / keys | 1 | 69,441,378 | 69,356,818 | 694.41 | 693.57 |
| set | stable | 100,000 | from-iter-full | 100,000 / keys | 1 | 2,705,674,248 | 2,705,586,243 | 27,056.74 | 27,055.86 |
| set | stable | 100,000 | get-hit-32 | 32 / keys | 1 | 815,657 | 730,695 | 25,489.28 | 22,834.22 |
| set | stable | 100,000 | get-miss-32 | 32 / keys | 1 | 734,689 | 649,727 | 22,959.03 | 20,303.97 |
| set | stable | 100,000 | insert-existing-32 | 32 / keys | 1 | 1,403,059 | 1,317,087 | 43,845.59 | 41,158.97 |
| set | stable | 100,000 | insert-new-32 | 32 / keys | 1 | 1,893,804 | 1,807,832 | 59,181.38 | 56,494.75 |
| set | stable | 100,000 | insert-new-one | 1 / keys | 1 | 363,137 | 277,031 | 363,137 | 277,031 |
| set | stable | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 487,267,116 | 487,179,002 | 4,872.67 | 4,871.79 |
| set | stable | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 2,770,878,269 | 2,762,439,881 | 27,708.78 | 27,624.40 |
| set | stable | 100,000 | is-empty | 1 / call | 1 | 94,569 | 9,894 | 94,569 | 9,894 |
| set | stable | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 144,960 | 60,400 | 4,530 | 1,887.50 |
| set | stable | 100,000 | iter-full | 100,000 / keys | 1 | 70,041,964 | 69,957,404 | 700.42 | 699.57 |
| set | stable | 100,000 | iter-prefix-32 | 32 / keys | 1 | 220,194 | 135,634 | 6,881.06 | 4,238.56 |
| set | stable | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 186,890 | 102,330 | 5,840.31 | 3,197.81 |
| set | stable | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 73,356,586 | 73,272,026 | 733.57 | 732.72 |
| set | stable | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 189,995 | 105,435 | 5,937.34 | 3,294.84 |
| set | stable | 100,000 | last | 1 / call | 1 | 170,231 | 85,671 | 170,231 | 85,671 |
| set | stable | 100,000 | len | 1 / call | 1 | 94,578 | 9,903 | 94,578 | 9,903 |
| set | stable | 100,000 | new-empty | 1 / call | 1 | 407,014 | 319,410 | 407,014 | 319,410 |
| set | stable | 100,000 | pop-first-32 | 32 / keys | 1 | 3,224,518 | 3,138,412 | 100,766.19 | 98,075.38 |
| set | stable | 100,000 | pop-last-32 | 32 / keys | 1 | 3,756,668 | 3,670,562 | 117,395.88 | 114,705.06 |
| set | stable | 100,000 | populate | 100,000 / entry | 196 | 3,760,530,885 | 3,743,686,117 | 37,605.31 | 37,436.86 |
| set | stable | 100,000 | range-empty | 1 / call | 1 | 126,169 | 41,609 | 126,169 | 41,609 |
| set | stable | 100,000 | range-middle-32 | 32 / keys | 1 | 151,955 | 67,395 | 4,748.59 | 2,106.09 |
| set | stable | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 200,471 | 115,639 | 6,264.72 | 3,613.72 |
| set | stable | 100,000 | read-page-middle-32 | 32 / keys | 1 | 151,222 | 66,390 | 4,725.69 | 2,074.69 |
| set | stable | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 199,755 | 114,923 | 6,242.34 | 3,591.34 |
| set | stable | 100,000 | read-page-zero | 1 / call | 1 | 91,033 | 6,358 | 91,033 | 6,358 |
| set | stable | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,475,223 | 1,389,251 | 46,100.72 | 43,414.09 |
| set | stable | 100,000 | remove-present-32 | 32 / keys | 1 | 3,230,536 | 3,144,564 | 100,954.25 | 98,267.62 |
| set | stable | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 5,673,085,595 | 5,664,647,207 | 56,730.86 | 56,646.47 |
| set | stable | 100,000 | take-miss-32 | 32 / keys | 1 | 1,474,795 | 1,388,823 | 46,087.34 | 43,400.72 |
| set | stable | 100,000 | take-present-32 | 32 / keys | 1 | 3,239,124 | 3,153,152 | 101,222.62 | 98,536 |
| set | stable | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 1,398,366 | 1,312,260 | 43,698.94 | 41,008.12 |
| set | stable | 100,000 | try-extend-new-32 | 32 / keys | 1 | 1,889,507 | 1,803,401 | 59,047.09 | 56,356.28 |
| set | stable | 100,000 | try-fold-full | 100,000 / keys | 1 | 146,341,740 | 146,257,180 | 1,463.42 | 1,462.57 |
| set | stable | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 219,391 | 134,831 | 6,855.97 | 4,213.47 |
| set | stable | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 188,836 | 104,276 | 5,901.12 | 3,258.62 |
| set | stable | 100,000 | union-half-overlap | 100,000 / keys | 1 | 1,260,604,593 | 1,260,516,479 | 12,606.05 | 12,605.16 |
| set | stable | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 5,494,145,118 | 5,477,268,342 | 27,470.73 | 27,386.34 |

## Bloom filter observations

The fixture uses 12 bits per configured item and seed 0. Each row queries 4,096 deterministic keys absent from the inserted set. An independent hash/bit model verifies the membership outputs and reported filter information. Raw 0/1 observations remain in `steps.csv` and `api.json.gz`. This is an observed rate for this fixture, not a false-positive guarantee for other distributions or an exact set size. Repeated deterministic trials are not independent random samples.

| Placement | Configured capacity | Trial | Absent probes | False positives | Observed rate |
|---|---:|---:|---:|---:|---:|
| retained | 100 | 1 | 4,096 | 12 | 0.2930% |
| retained | 100 | 2 | 4,096 | 12 | 0.2930% |
| retained | 100 | 3 | 4,096 | 12 | 0.2930% |
| retained | 10,000 | 1 | 4,096 | 15 | 0.3662% |
| retained | 10,000 | 2 | 4,096 | 15 | 0.3662% |
| retained | 10,000 | 3 | 4,096 | 15 | 0.3662% |
| retained | 100,000 | 1 | 4,096 | 26 | 0.6348% |
| retained | 100,000 | 2 | 4,096 | 26 | 0.6348% |
| retained | 100,000 | 3 | 4,096 | 26 | 0.6348% |
| stable | 100 | 1 | 4,096 | 12 | 0.2930% |
| stable | 100 | 2 | 4,096 | 12 | 0.2930% |
| stable | 100 | 3 | 4,096 | 12 | 0.2930% |
| stable | 10,000 | 1 | 4,096 | 15 | 0.3662% |
| stable | 10,000 | 2 | 4,096 | 15 | 0.3662% |
| stable | 10,000 | 3 | 4,096 | 15 | 0.3662% |
| stable | 100,000 | 1 | 4,096 | 26 | 0.6348% |
| stable | 100,000 | 2 | 4,096 | 26 | 0.6348% |
| stable | 100,000 | 3 | 4,096 | 26 | 0.6348% |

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
| cell | retained | 100 | replace_grow | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | replace_same_size | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | set_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,456 → 19,200 (-256) |
| cell | retained | 100 | set_grow | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | set_same_size | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | set_shrink | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 10,000 | edit_each_byte | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 35,584 → 35,584 (0) |
| cell | retained | 10,000 | get | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 35,584 → 35,584 (0) |
| cell | retained | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,200 → 35,584 (16,384) |
| cell | retained | 10,000 | replace_grow | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 35,584 → 35,584 (0) |
| cell | retained | 10,000 | replace_same_size | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 35,584 → 35,584 (0) |
| cell | retained | 10,000 | set_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 35,584 → 19,200 (-16,384) |
| cell | retained | 10,000 | set_grow | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 35,584 → 35,584 (0) |
| cell | retained | 10,000 | set_same_size | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 35,584 → 35,584 (0) |
| cell | retained | 10,000 | set_shrink | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 35,584 → 35,584 (0) |
| cell | retained | 100,000 | edit_each_byte | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 150,272 → 150,272 (0) |
| cell | retained | 100,000 | get | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 150,272 → 150,272 (0) |
| cell | retained | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,200 → 150,272 (131,072) |
| cell | retained | 100,000 | replace_grow | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 150,272 → 150,272 (0) |
| cell | retained | 100,000 | replace_same_size | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 150,272 → 150,272 (0) |
| cell | retained | 100,000 | set_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 150,272 → 19,200 (-131,072) |
| cell | retained | 100,000 | set_grow | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 150,272 → 150,272 (0) |
| cell | retained | 100,000 | set_same_size | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 150,272 → 150,272 (0) |
| cell | retained | 100,000 | set_shrink | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 150,272 → 150,272 (0) |
| cell | stable | 100 | edit_each_byte | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | get | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 19,456 (256) |
| cell | stable | 100 | replace_grow | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | replace_same_size | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | set_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,200 (-256) |
| cell | stable | 100 | set_grow | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | set_same_size | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | set_shrink | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,456 (0) |
| cell | stable | 10,000 | edit_each_byte | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 35,584 → 35,584 (0) |
| cell | stable | 10,000 | get | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 35,584 → 35,584 (0) |
| cell | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 35,584 (16,384) |
| cell | stable | 10,000 | replace_grow | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 35,584 → 35,584 (0) |
| cell | stable | 10,000 | replace_same_size | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 35,584 → 35,584 (0) |
| cell | stable | 10,000 | set_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 35,584 → 19,200 (-16,384) |
| cell | stable | 10,000 | set_grow | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 35,584 → 35,584 (0) |
| cell | stable | 10,000 | set_same_size | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 35,584 → 35,584 (0) |
| cell | stable | 10,000 | set_shrink | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 35,584 → 35,584 (0) |
| cell | stable | 100,000 | edit_each_byte | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 150,272 → 150,272 (0) |
| cell | stable | 100,000 | get | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 150,272 → 150,272 (0) |
| cell | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 150,272 (131,072) |
| cell | stable | 100,000 | replace_grow | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 150,272 → 150,272 (0) |
| cell | stable | 100,000 | replace_same_size | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 150,272 → 150,272 (0) |
| cell | stable | 100,000 | set_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 150,272 → 19,200 (-131,072) |
| cell | stable | 100,000 | set_grow | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 150,272 → 150,272 (0) |
| cell | stable | 100,000 | set_same_size | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 150,272 → 150,272 (0) |
| cell | stable | 100,000 | set_shrink | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 150,272 → 150,272 (0) |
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

Method names identify the public API exercised by each timed workload. A row can cover collaborating methods; it is not an isolated timing for each method in that row. The mandatory source/catalog check passed with scope **complete default suite**: [coverage.json](coverage.json). The exact authoritative method classifications, case catalog and exclusions are archived in [api-coverage.json](api-coverage.json); the checker is [check-api-coverage.py](check-api-coverage.py). These inputs are hash-bound to the raw run's source manifest.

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
| Collection::bind | capability_projection | Zero-storage capability projection; used when binding newly built output handles, not reported as a standalone storage operation. |

## Provenance and reproduction

- Run `bash bench/run.sh` from the repository root. The command builds, runs, verifies and renders the configured matrix.
- Runner: `27a437066243388fa26014b373076b03cc0c584609fd3d7e0e988316a85c550b`.
- PocketIC: `pocket-ic-server 16.0.0`; SHA-256 `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
- Toolchain: `rustc 1.101.0-nightly (7df81381d 2026-10-14) binary: rustc commit-hash: 7df81381d027710708209f36b98d11b1c88f8d2e commit-date: 2026-10-14 host: x86_64-unknown-linux-gnu release: 1.101.0-nightly LLVM version: 23.1.3`.
- Archived raw-file SHA-256: `34d727b11c86b7711577833028c1db1e5d8c15efa7205bd9ada0e59e0fc00fc9` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [append-log-retained](artifacts/append-log-retained.wasm) | 1,032,267 | `0681811e3d80032dca92db52908d271481b4b84a4e93ae0ea557b6d1b7b36350` |
| [append-log-stable](artifacts/append-log-stable.wasm) | 1,032,685 | `6521b13f8b25e7d124a86d1f15ce32bbfdec3fa020c2a98824860debd9a9e405` |
| [blob-retained](artifacts/blob-retained.wasm) | 984,022 | `0f479d82ae59b69c7540ee9ee2f31e9f9674455fc9959ff473cc54a73534aeab` |
| [blob-stable](artifacts/blob-stable.wasm) | 983,695 | `3c7de4dce13ca1a82aa3da3858e95bbce35db51a8215547ed7a8bec57b803d03` |
| [bloom-filter-retained](artifacts/bloom-filter-retained.wasm) | 1,027,275 | `07b67a12f1a2d9a5a486f821d0ae21a1d3e2dea697950d728dead5255b0b649f` |
| [bloom-filter-stable](artifacts/bloom-filter-stable.wasm) | 1,027,328 | `ecb476f1644c82d159a5f4a215497b894117066d5205f6ae75971e78609e7177` |
| [cell-retained](artifacts/cell-retained.wasm) | 983,299 | `32d0ce09762e79fe7c65e8417b6f22135994e6bfaa0e8e01876def182d7ce536` |
| [cell-stable](artifacts/cell-stable.wasm) | 983,344 | `4531da19a577d8bc70c687c094ef8178357f6740d7bb3fa2d0d15f13fb93530e` |
| [deque-retained](artifacts/deque-retained.wasm) | 1,032,217 | `6c65d2ddeee86b37a81de66e7dd174e91f58fc606efe217e1e7852842aed3d78` |
| [deque-stable](artifacts/deque-stable.wasm) | 1,032,262 | `2d7e6cfb03d1d4e5b50a4358ce0d78c1423ed67b041744ca52e0b8b22e29be4d` |
| [hash-map-retained](artifacts/hash-map-retained.wasm) | 1,107,720 | `19e2b4b6cad47cb20cfcc63f1586d94a7f94a7962cde2b66b0fd9309a79fdf0a` |
| [hash-map-stable](artifacts/hash-map-stable.wasm) | 1,107,773 | `82117a4f4e5069a969d267fda49f1155889d3248d3cccfa92edc7da54fb1451c` |
| [hash-set-retained](artifacts/hash-set-retained.wasm) | 1,085,863 | `ec5c2c5d62a9d4b11c047f529ea302ab2749444636e0d74fbd067ecb436ad747` |
| [hash-set-stable](artifacts/hash-set-stable.wasm) | 1,085,916 | `d68091b4268725766928c08be8b44535d352191cbf1d90bc0060e4fcea3c09a2` |
| [history-ring-retained](artifacts/history-ring-retained.wasm) | 1,029,039 | `79d647756b40fcc581b518d35888efe2930e1422dad24016074adcd16d3f00a1` |
| [history-ring-stable](artifacts/history-ring-stable.wasm) | 1,029,084 | `79ef686d2f3f586e1af1062fa2a288f28ce1265ee12a92a486c8c8e433745ab0` |
| [map-retained](artifacts/map-retained.wasm) | 1,275,185 | `b74b330f407e111223a746f11f1316a8d985f379de40e4b9a94892fd39ac9996` |
| [map-stable](artifacts/map-stable.wasm) | 1,274,155 | `76353795c603c99b676c2fb6cfabb036e24e56c7d7e775cf92c893a2f5a3b219` |
| [node-store-retained](artifacts/node-store-retained.wasm) | 1,097,530 | `ea63be70d25f44a7f870dbaf1fa8fed3e7ffc4fa2868223655fb4c1a8b957f6b` |
| [node-store-stable](artifacts/node-store-stable.wasm) | 1,097,585 | `e92b715ac721fa648ba12d0a4e453937604c273e39c5dea986b49b996b997fb5` |
| [radix-map-retained](artifacts/radix-map-retained.wasm) | 1,091,895 | `5bb06f0273a4657fba3bab6c68a4aa6bf9c9434f08f305e0506baaacd243a674` |
| [radix-map-stable](artifacts/radix-map-stable.wasm) | 1,092,369 | `2706ba2b0636d18f1c57cd4c63019fd32ada2774f049852a03150680c3479d7e` |
| [rtree-retained](artifacts/rtree-retained.wasm) | 1,011,288 | `9c17c1223c8b12073718e76bb996c18963919c721602cb3c34385cf5de973198` |
| [rtree-stable](artifacts/rtree-stable.wasm) | 1,011,312 | `ecfa31f76ee3f87c4503cd3edc5114eacc5b17505961d97b41bb5d28ee83acde` |
| [set-retained](artifacts/set-retained.wasm) | 1,198,660 | `59f2c4c2e77b6c1076e18a68f03f34a36422a573d75f128a6cbd2dc86b321efe` |
| [set-stable](artifacts/set-stable.wasm) | 1,198,732 | `d4c90ce296fd04ef3393df7f230220f70b4de802e6fd4f9c52bd087626a1c1cd` |
