# cdk-rsx collection API benchmark — 2026-10-17 02:29:12 UTC

Full default matrix: 2,940 cases, 8,820 verified samples, 31,902 measured canister messages; 3 trial(s) per case. Sizes: 100, 10,000, 100,000. Placements: retained, stable.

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
| append-log | retained | 100 | append_batch32 | 32 / entry | 1 | 324,481 | 238,963 | 10,140.03 | 7,467.59 |
| append-log | retained | 100 | append_single | 1 / entry | 1 | 179,245 | 93,727 | 179,245 | 93,727 |
| append-log | retained | 100 | first_position | 1 / call | 1 | 96,967 | 11,524 | 96,967 | 11,524 |
| append-log | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 173,384 | 87,941 | 5,418.25 | 2,748.16 |
| append-log | retained | 100 | get_hit_single | 1 / entry | 1 | 98,889 | 13,446 | 98,889 | 13,446 |
| append-log | retained | 100 | get_miss_single | 1 / entry | 1 | 97,195 | 11,752 | 97,195 | 11,752 |
| append-log | retained | 100 | is_empty | 1 / call | 1 | 96,849 | 11,406 | 96,849 | 11,406 |
| append-log | retained | 100 | iter_all_false | 51 / entry | 1 | 124,746 | 39,303 | 2,446 | 770.65 |
| append-log | retained | 100 | iter_all_true | 100 / entry | 1 | 149,626 | 64,183 | 1,496.26 | 641.83 |
| append-log | retained | 100 | iter_any_hit | 51 / entry | 1 | 124,739 | 39,296 | 2,445.86 | 770.51 |
| append-log | retained | 100 | iter_any_miss | 100 / entry | 1 | 149,619 | 64,176 | 1,496.19 | 641.76 |
| append-log | retained | 100 | iter_find_middle | 51 / entry | 1 | 124,768 | 39,325 | 2,446.43 | 771.08 |
| append-log | retained | 100 | iter_find_miss | 100 / entry | 1 | 149,648 | 64,205 | 1,496.48 | 642.05 |
| append-log | retained | 100 | iter_from_end | 1 / call | 1 | 97,713 | 12,270 | 97,713 | 12,270 |
| append-log | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 114,341 | 28,898 | 3,573.16 | 903.06 |
| append-log | retained | 100 | iter_full | 100 / entry | 1 | 147,959 | 62,516 | 1,479.59 | 625.16 |
| append-log | retained | 100 | iter_prefix32 | 32 / entry | 1 | 113,804 | 28,361 | 3,556.38 | 886.28 |
| append-log | retained | 100 | iter_read_page32 | 32 / entry | 1 | 103,863 | 18,420 | 3,245.72 | 575.62 |
| append-log | retained | 100 | iter_remaining | 1 / call | 1 | 98,629 | 13,186 | 98,629 | 13,186 |
| append-log | retained | 100 | iter_size_hint | 1 / call | 1 | 98,344 | 12,901 | 98,344 | 12,901 |
| append-log | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 147,613 | 62,170 | 1,476.13 | 621.70 |
| append-log | retained | 100 | iter_try_next32 | 32 / entry | 1 | 113,760 | 28,317 | 3,555 | 884.91 |
| append-log | retained | 100 | len | 1 / call | 1 | 96,858 | 11,415 | 96,858 | 11,415 |
| append-log | retained | 100 | next_position | 1 / call | 1 | 96,967 | 11,524 | 96,967 | 11,524 |
| append-log | retained | 100 | populate | 100 / entry | 1 | 661,448 | 576,050 | 6,614.48 | 5,760.50 |
| append-log | retained | 100 | prune_before_budget256 | 100 / entry | 1 | 220,644 | 135,126 | 2,206.44 | 1,351.26 |
| append-log | retained | 100 | prune_before_budget32 | 32 / entry | 1 | 188,741 | 103,223 | 5,898.16 | 3,225.72 |
| append-log | retained | 100 | prune_before_noop | 1 / call | 1 | 95,600 | 10,082 | 95,600 | 10,082 |
| append-log | retained | 100 | prune_before_single | 1 / entry | 1 | 178,871 | 93,353 | 178,871 | 93,353 |
| append-log | retained | 100 | read_page_end | 1 / call | 1 | 96,568 | 11,125 | 96,568 | 11,125 |
| append-log | retained | 100 | read_page_middle32 | 32 / entry | 1 | 103,516 | 18,073 | 3,234.88 | 564.78 |
| append-log | retained | 100 | read_page_tail32 | 8 / entry | 1 | 100,079 | 14,636 | 12,509.88 | 1,829.50 |
| append-log | retained | 10,000 | append_batch32 | 32 / entry | 1 | 485,768 | 400,250 | 15,180.25 | 12,507.81 |
| append-log | retained | 10,000 | append_single | 1 / entry | 1 | 349,497 | 263,979 | 349,497 | 263,979 |
| append-log | retained | 10,000 | first_position | 1 / call | 1 | 96,967 | 11,524 | 96,967 | 11,524 |
| append-log | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 349,500 | 264,057 | 10,921.88 | 8,251.78 |
| append-log | retained | 10,000 | get_hit_single | 1 / entry | 1 | 179,251 | 93,808 | 179,251 | 93,808 |
| append-log | retained | 10,000 | get_miss_single | 1 / entry | 1 | 97,195 | 11,752 | 97,195 | 11,752 |
| append-log | retained | 10,000 | is_empty | 1 / call | 1 | 96,969 | 11,526 | 96,969 | 11,526 |
| append-log | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 2,739,168 | 2,653,725 | 547.72 | 530.64 |
| append-log | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 5,378,888 | 5,293,445 | 537.89 | 529.34 |
| append-log | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 2,739,161 | 2,653,718 | 547.72 | 530.64 |
| append-log | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 5,378,881 | 5,293,438 | 537.89 | 529.34 |
| append-log | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 2,739,190 | 2,653,747 | 547.73 | 530.64 |
| append-log | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 5,378,910 | 5,293,467 | 537.89 | 529.35 |
| append-log | retained | 10,000 | iter_from_end | 1 / call | 1 | 97,713 | 12,270 | 97,713 | 12,270 |
| append-log | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 194,703 | 109,260 | 6,084.47 | 3,414.38 |
| append-log | retained | 10,000 | iter_full | 10,000 / entry | 1 | 5,288,121 | 5,202,678 | 528.81 | 520.27 |
| append-log | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 113,804 | 28,361 | 3,556.38 | 886.28 |
| append-log | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 184,138 | 98,695 | 5,754.31 | 3,084.22 |
| append-log | retained | 10,000 | iter_remaining | 1 / call | 1 | 178,991 | 93,548 | 178,991 | 93,548 |
| append-log | retained | 10,000 | iter_size_hint | 1 / call | 1 | 178,706 | 93,263 | 178,706 | 93,263 |
| append-log | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 5,178,875 | 5,093,432 | 517.89 | 509.34 |
| append-log | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 194,122 | 108,679 | 6,066.31 | 3,396.22 |
| append-log | retained | 10,000 | len | 1 / call | 1 | 96,978 | 11,535 | 96,978 | 11,535 |
| append-log | retained | 10,000 | next_position | 1 / call | 1 | 96,967 | 11,524 | 96,967 | 11,524 |
| append-log | retained | 10,000 | populate | 10,000 / entry | 20 | 52,733,560 | 51,025,722 | 5,273.36 | 5,102.57 |
| append-log | retained | 10,000 | prune_before_budget256 | 256 / entry | 1 | 277,955 | 192,437 | 1,085.76 | 751.71 |
| append-log | retained | 10,000 | prune_before_budget32 | 32 / entry | 1 | 191,722 | 106,204 | 5,991.31 | 3,318.88 |
| append-log | retained | 10,000 | prune_before_noop | 1 / call | 1 | 95,600 | 10,082 | 95,600 | 10,082 |
| append-log | retained | 10,000 | prune_before_single | 1 / entry | 1 | 178,871 | 93,353 | 178,871 | 93,353 |
| append-log | retained | 10,000 | read_page_end | 1 / call | 1 | 96,568 | 11,125 | 96,568 | 11,125 |
| append-log | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 183,791 | 98,348 | 5,743.47 | 3,073.38 |
| append-log | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 180,079 | 94,636 | 22,509.88 | 11,829.50 |
| append-log | retained | 100,000 | append_batch32 | 32 / entry | 1 | 646,168 | 560,650 | 20,192.75 | 17,520.31 |
| append-log | retained | 100,000 | append_single | 1 / entry | 1 | 339,245 | 253,727 | 339,245 | 253,727 |
| append-log | retained | 100,000 | first_position | 1 / call | 1 | 96,967 | 11,524 | 96,967 | 11,524 |
| append-log | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,400,360 | 1,314,917 | 43,761.25 | 41,091.16 |
| append-log | retained | 100,000 | get_hit_single | 1 / entry | 1 | 259,613 | 174,170 | 259,613 | 174,170 |
| append-log | retained | 100,000 | get_miss_single | 1 / entry | 1 | 97,195 | 11,752 | 97,195 | 11,752 |
| append-log | retained | 100,000 | is_empty | 1 / call | 1 | 96,969 | 11,526 | 96,969 | 11,526 |
| append-log | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,262,294 | 26,176,851 | 525.24 | 523.53 |
| append-log | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,504,722 | 52,419,279 | 525.05 | 524.19 |
| append-log | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,262,287 | 26,176,844 | 525.24 | 523.53 |
| append-log | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,504,715 | 52,419,272 | 525.05 | 524.19 |
| append-log | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,262,316 | 26,176,873 | 525.24 | 523.53 |
| append-log | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,504,744 | 52,419,301 | 525.05 | 524.19 |
| append-log | retained | 100,000 | iter_from_end | 1 / call | 1 | 97,713 | 12,270 | 97,713 | 12,270 |
| append-log | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 275,065 | 189,622 | 8,595.78 | 5,925.69 |
| append-log | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,603,955 | 51,518,512 | 516.04 | 515.19 |
| append-log | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 113,804 | 28,361 | 3,556.38 | 886.28 |
| append-log | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 264,059 | 178,616 | 8,251.84 | 5,581.75 |
| append-log | retained | 100,000 | iter_remaining | 1 / call | 1 | 259,353 | 173,910 | 259,353 | 173,910 |
| append-log | retained | 100,000 | iter_size_hint | 1 / call | 1 | 259,068 | 173,625 | 259,068 | 173,625 |
| append-log | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,504,709 | 50,419,266 | 505.05 | 504.19 |
| append-log | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 274,484 | 189,041 | 8,577.62 | 5,907.53 |
| append-log | retained | 100,000 | len | 1 / call | 1 | 96,978 | 11,535 | 96,978 | 11,535 |
| append-log | retained | 100,000 | next_position | 1 / call | 1 | 96,967 | 11,524 | 96,967 | 11,524 |
| append-log | retained | 100,000 | populate | 100,000 / entry | 196 | 557,417,570 | 540,681,092 | 5,574.18 | 5,406.81 |
| append-log | retained | 100,000 | prune_before_budget256 | 256 / entry | 1 | 361,331 | 275,813 | 1,411.45 | 1,077.39 |
| append-log | retained | 100,000 | prune_before_budget32 | 32 / entry | 1 | 272,144 | 186,626 | 8,504.50 | 5,832.06 |
| append-log | retained | 100,000 | prune_before_noop | 1 / call | 1 | 95,600 | 10,082 | 95,600 | 10,082 |
| append-log | retained | 100,000 | prune_before_single | 1 / entry | 1 | 178,871 | 93,353 | 178,871 | 93,353 |
| append-log | retained | 100,000 | read_page_end | 1 / call | 1 | 96,568 | 11,125 | 96,568 | 11,125 |
| append-log | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 263,712 | 178,269 | 8,241 | 5,570.91 |
| append-log | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 180,079 | 94,636 | 22,509.88 | 11,829.50 |
| append-log | stable | 100 | append_batch32 | 32 / entry | 1 | 478,566 | 392,826 | 14,955.19 | 12,275.81 |
| append-log | stable | 100 | append_single | 1 / entry | 1 | 340,007 | 254,267 | 340,007 | 254,267 |
| append-log | stable | 100 | first_position | 1 / call | 1 | 177,910 | 92,245 | 177,910 | 92,245 |
| append-log | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 253,123 | 167,458 | 7,910.09 | 5,233.06 |
| append-log | stable | 100 | get_hit_single | 1 / entry | 1 | 179,760 | 94,095 | 179,760 | 94,095 |
| append-log | stable | 100 | get_miss_single | 1 / entry | 1 | 178,138 | 92,473 | 178,138 | 92,473 |
| append-log | stable | 100 | is_empty | 1 / call | 1 | 177,792 | 92,127 | 177,792 | 92,127 |
| append-log | stable | 100 | iter_all_false | 51 / entry | 1 | 210,729 | 125,064 | 4,131.94 | 2,452.24 |
| append-log | stable | 100 | iter_all_true | 100 / entry | 1 | 240,617 | 154,952 | 2,406.17 | 1,549.52 |
| append-log | stable | 100 | iter_any_hit | 51 / entry | 1 | 210,722 | 125,057 | 4,131.80 | 2,452.10 |
| append-log | stable | 100 | iter_any_miss | 100 / entry | 1 | 240,610 | 154,945 | 2,406.10 | 1,549.45 |
| append-log | stable | 100 | iter_find_middle | 51 / entry | 1 | 210,751 | 125,086 | 4,132.37 | 2,452.67 |
| append-log | stable | 100 | iter_find_miss | 100 / entry | 1 | 240,639 | 154,974 | 2,406.39 | 1,549.74 |
| append-log | stable | 100 | iter_from_end | 1 / call | 1 | 178,568 | 92,903 | 178,568 | 92,903 |
| append-log | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 198,348 | 112,683 | 6,198.38 | 3,521.34 |
| append-log | stable | 100 | iter_full | 100 / entry | 1 | 238,950 | 153,285 | 2,389.50 | 1,532.85 |
| append-log | stable | 100 | iter_prefix32 | 32 / entry | 1 | 197,899 | 112,234 | 6,184.34 | 3,507.31 |
| append-log | stable | 100 | iter_read_page32 | 32 / entry | 1 | 186,365 | 100,592 | 5,823.91 | 3,143.50 |
| append-log | stable | 100 | iter_remaining | 1 / call | 1 | 179,396 | 93,731 | 179,396 | 93,731 |
| append-log | stable | 100 | iter_size_hint | 1 / call | 1 | 179,231 | 93,557 | 179,231 | 93,557 |
| append-log | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 238,604 | 152,939 | 2,386.04 | 1,529.39 |
| append-log | stable | 100 | iter_try_next32 | 32 / entry | 1 | 197,767 | 112,102 | 6,180.22 | 3,503.19 |
| append-log | stable | 100 | len | 1 / call | 1 | 177,801 | 92,136 | 177,801 | 92,136 |
| append-log | stable | 100 | next_position | 1 / call | 1 | 177,910 | 92,245 | 177,910 | 92,245 |
| append-log | stable | 100 | populate | 100 / entry | 1 | 796,524 | 710,904 | 7,965.24 | 7,109.04 |
| append-log | stable | 100 | prune_before_budget256 | 100 / entry | 1 | 377,287 | 291,547 | 3,772.87 | 2,915.47 |
| append-log | stable | 100 | prune_before_budget32 | 32 / entry | 1 | 348,567 | 262,827 | 10,892.72 | 8,213.34 |
| append-log | stable | 100 | prune_before_noop | 1 / call | 1 | 176,543 | 90,803 | 176,543 | 90,803 |
| append-log | stable | 100 | prune_before_single | 1 / entry | 1 | 339,633 | 253,893 | 339,633 | 253,893 |
| append-log | stable | 100 | read_page_end | 1 / call | 1 | 177,511 | 91,846 | 177,511 | 91,846 |
| append-log | stable | 100 | read_page_middle32 | 32 / entry | 1 | 186,018 | 100,245 | 5,813.06 | 3,132.66 |
| append-log | stable | 100 | read_page_tail32 | 8 / entry | 1 | 182,524 | 96,745 | 22,815.50 | 12,093.12 |
| append-log | stable | 10,000 | append_batch32 | 32 / entry | 1 | 639,721 | 553,981 | 19,991.28 | 17,311.91 |
| append-log | stable | 10,000 | append_single | 1 / entry | 1 | 509,061 | 423,321 | 509,061 | 423,321 |
| append-log | stable | 10,000 | first_position | 1 / call | 1 | 177,910 | 92,245 | 177,910 | 92,245 |
| append-log | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 345,675 | 260,010 | 10,802.34 | 8,125.31 |
| append-log | stable | 10,000 | get_hit_single | 1 / entry | 1 | 180,034 | 94,369 | 180,034 | 94,369 |
| append-log | stable | 10,000 | get_miss_single | 1 / entry | 1 | 178,138 | 92,473 | 178,138 | 92,473 |
| append-log | stable | 10,000 | is_empty | 1 / call | 1 | 177,912 | 92,247 | 177,912 | 92,247 |
| append-log | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,326,399 | 3,240,734 | 665.15 | 648.02 |
| append-log | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,392,287 | 6,306,622 | 639.23 | 630.66 |
| append-log | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,326,392 | 3,240,727 | 665.15 | 648.02 |
| append-log | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,392,280 | 6,306,615 | 639.23 | 630.66 |
| append-log | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,326,421 | 3,240,756 | 665.15 | 648.02 |
| append-log | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,392,309 | 6,306,644 | 639.23 | 630.66 |
| append-log | stable | 10,000 | iter_from_end | 1 / call | 1 | 178,568 | 92,903 | 178,568 | 92,903 |
| append-log | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 278,622 | 192,957 | 8,706.94 | 6,029.91 |
| append-log | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,301,520 | 6,215,855 | 630.15 | 621.59 |
| append-log | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 197,899 | 112,234 | 6,184.34 | 3,507.31 |
| append-log | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 268,170 | 182,391 | 8,380.31 | 5,699.72 |
| append-log | stable | 10,000 | iter_remaining | 1 / call | 1 | 179,670 | 94,005 | 179,670 | 94,005 |
| append-log | stable | 10,000 | iter_size_hint | 1 / call | 1 | 179,505 | 93,831 | 179,505 | 93,831 |
| append-log | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,192,274 | 6,106,609 | 619.23 | 610.66 |
| append-log | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 278,041 | 192,376 | 8,688.78 | 6,011.75 |
| append-log | stable | 10,000 | len | 1 / call | 1 | 177,921 | 92,256 | 177,921 | 92,256 |
| append-log | stable | 10,000 | next_position | 1 / call | 1 | 177,910 | 92,245 | 177,910 | 92,245 |
| append-log | stable | 10,000 | populate | 10,000 / entry | 20 | 52,835,535 | 51,123,257 | 5,283.55 | 5,112.33 |
| append-log | stable | 10,000 | prune_before_budget256 | 256 / entry | 1 | 429,497 | 343,757 | 1,677.72 | 1,342.80 |
| append-log | stable | 10,000 | prune_before_budget32 | 32 / entry | 1 | 351,048 | 265,308 | 10,970.25 | 8,290.88 |
| append-log | stable | 10,000 | prune_before_noop | 1 / call | 1 | 176,543 | 90,803 | 176,543 | 90,803 |
| append-log | stable | 10,000 | prune_before_single | 1 / entry | 1 | 339,633 | 253,893 | 339,633 | 253,893 |
| append-log | stable | 10,000 | read_page_end | 1 / call | 1 | 177,511 | 91,846 | 177,511 | 91,846 |
| append-log | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 267,823 | 182,044 | 8,369.47 | 5,688.88 |
| append-log | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 182,410 | 96,745 | 22,801.25 | 12,093.12 |
| append-log | stable | 100,000 | append_batch32 | 32 / entry | 1 | 640,033 | 554,293 | 20,001.03 | 17,321.66 |
| append-log | stable | 100,000 | append_single | 1 / entry | 1 | 420,007 | 334,267 | 420,007 | 334,267 |
| append-log | stable | 100,000 | first_position | 1 / call | 1 | 177,910 | 92,245 | 177,910 | 92,245 |
| append-log | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 913,895 | 828,230 | 28,559.22 | 25,882.19 |
| append-log | stable | 100,000 | get_hit_single | 1 / entry | 1 | 260,308 | 174,643 | 260,308 | 174,643 |
| append-log | stable | 100,000 | get_miss_single | 1 / entry | 1 | 178,138 | 92,473 | 178,138 | 92,473 |
| append-log | stable | 100,000 | is_empty | 1 / call | 1 | 177,912 | 92,247 | 177,912 | 92,247 |
| append-log | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,405,709 | 31,320,044 | 628.10 | 626.39 |
| append-log | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,630,577 | 62,544,912 | 626.31 | 625.45 |
| append-log | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,405,702 | 31,320,037 | 628.10 | 626.39 |
| append-log | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,630,570 | 62,544,905 | 626.31 | 625.45 |
| append-log | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,405,731 | 31,320,066 | 628.10 | 626.39 |
| append-log | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,630,599 | 62,544,934 | 626.31 | 625.45 |
| append-log | stable | 100,000 | iter_from_end | 1 / call | 1 | 178,568 | 92,903 | 178,568 | 92,903 |
| append-log | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 278,896 | 193,231 | 8,715.50 | 6,038.47 |
| append-log | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,729,810 | 61,644,145 | 617.30 | 616.44 |
| append-log | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 197,899 | 112,234 | 6,184.34 | 3,507.31 |
| append-log | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 266,536 | 180,757 | 8,329.25 | 5,648.66 |
| append-log | stable | 100,000 | iter_remaining | 1 / call | 1 | 259,944 | 174,279 | 259,944 | 174,279 |
| append-log | stable | 100,000 | iter_size_hint | 1 / call | 1 | 259,779 | 174,105 | 259,779 | 174,105 |
| append-log | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,630,564 | 60,544,899 | 606.31 | 605.45 |
| append-log | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 278,315 | 192,650 | 8,697.34 | 6,020.31 |
| append-log | stable | 100,000 | len | 1 / call | 1 | 177,921 | 92,256 | 177,921 | 92,256 |
| append-log | stable | 100,000 | next_position | 1 / call | 1 | 177,910 | 92,245 | 177,910 | 92,245 |
| append-log | stable | 100,000 | populate | 100,000 / entry | 196 | 566,473,577 | 549,693,587 | 5,664.74 | 5,496.94 |
| append-log | stable | 100,000 | prune_before_budget256 | 256 / entry | 1 | 512,169 | 426,429 | 2,000.66 | 1,665.74 |
| append-log | stable | 100,000 | prune_before_budget32 | 32 / entry | 1 | 431,382 | 345,642 | 13,480.69 | 10,801.31 |
| append-log | stable | 100,000 | prune_before_noop | 1 / call | 1 | 176,543 | 90,803 | 176,543 | 90,803 |
| append-log | stable | 100,000 | prune_before_single | 1 / entry | 1 | 339,633 | 253,893 | 339,633 | 253,893 |
| append-log | stable | 100,000 | read_page_end | 1 / call | 1 | 177,511 | 91,846 | 177,511 | 91,846 |
| append-log | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 266,189 | 180,410 | 8,318.41 | 5,637.81 |
| append-log | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 182,410 | 96,745 | 22,801.25 | 12,093.12 |
| blob | retained | 100 | append_byte | 1 / byte | 1 | 182,907 | 97,502 | 182,907 | 97,502 |
| blob | retained | 100 | append_chunk16000 | 16,000 / byte | 1 | 392,249 | 306,579 | 24.52 | 19.16 |
| blob | retained | 100 | append_empty | 1 / call | 1 | 93,913 | 8,871 | 93,913 | 8,871 |
| blob | retained | 100 | builder_stats | 1 / call | 1 | 96,653 | 11,285 | 96,653 | 11,285 |
| blob | retained | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 121,031 | 35,290 | 1,210.31 | 352.90 |
| blob | retained | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 109,127 | 23,386 | 1,091.27 | 233.86 |
| blob | retained | 100 | cursor_prefix64 | 64 / byte | 1 | 105,123 | 19,382 | 1,642.55 | 302.84 |
| blob | retained | 100 | cursor_seek_eof | 1 / call | 1 | 98,204 | 12,836 | 98,204 | 12,836 |
| blob | retained | 100 | cursor_seek_middle128 | 50 / byte | 1 | 105,862 | 20,110 | 2,117.24 | 402.20 |
| blob | retained | 100 | cursor_seek_past_eof | 1 / call | 1 | 97,024 | 11,656 | 97,024 | 11,656 |
| blob | retained | 100 | finish | 1 / call | 1 | 175,337 | 90,295 | 175,337 | 90,295 |
| blob | retained | 100 | finish_idempotent | 1 / call | 1 | 93,877 | 8,835 | 93,877 | 8,835 |
| blob | retained | 100 | is_empty | 1 / call | 1 | 96,928 | 11,560 | 96,928 | 11,560 |
| blob | retained | 100 | len | 1 / call | 1 | 96,936 | 11,568 | 96,936 | 11,568 |
| blob | retained | 100 | populate | 100 / byte | 1 | 382,169 | 296,654 | 3,821.69 | 2,966.54 |
| blob | retained | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 104,634 | 18,893 | 6,539.62 | 1,180.81 |
| blob | retained | 100 | read_range_eof | 1 / call | 1 | 97,333 | 11,965 | 97,333 | 11,965 |
| blob | retained | 100 | read_range_first64 | 64 / byte | 1 | 105,074 | 19,333 | 1,641.78 | 302.08 |
| blob | retained | 100 | read_range_full | 100 / byte | 1 | 105,530 | 19,789 | 1,055.30 | 197.89 |
| blob | retained | 100 | read_range_middle128 | 50 / byte | 1 | 105,012 | 19,271 | 2,100.24 | 385.42 |
| blob | retained | 100 | read_range_past_eof | 1 / call | 1 | 98,002 | 12,634 | 98,002 | 12,634 |
| blob | retained | 100 | stats | 1 / call | 1 | 96,861 | 11,493 | 96,861 | 11,493 |
| blob | retained | 10,000 | append_byte | 1 / byte | 1 | 343,386 | 257,733 | 343,386 | 257,733 |
| blob | retained | 10,000 | append_chunk16000 | 16,000 / byte | 1 | 392,232 | 306,579 | 24.51 | 19.16 |
| blob | retained | 10,000 | append_empty | 1 / call | 1 | 94,409 | 9,113 | 94,409 | 9,113 |
| blob | retained | 10,000 | builder_stats | 1 / call | 1 | 97,149 | 11,527 | 97,149 | 11,527 |
| blob | retained | 10,000 | cursor_full_chunk16000 | 10,000 / byte | 1 | 299,974 | 214,233 | 30.00 | 21.42 |
| blob | retained | 10,000 | cursor_full_chunk4096 | 10,000 / byte | 1 | 297,278 | 211,537 | 29.73 | 21.15 |
| blob | retained | 10,000 | cursor_prefix64 | 64 / byte | 1 | 105,112 | 19,371 | 1,642.38 | 302.67 |
| blob | retained | 10,000 | cursor_seek_eof | 1 / call | 1 | 98,204 | 12,836 | 98,204 | 12,836 |
| blob | retained | 10,000 | cursor_seek_middle128 | 128 / byte | 1 | 106,601 | 20,860 | 832.82 | 162.97 |
| blob | retained | 10,000 | cursor_seek_past_eof | 1 / call | 1 | 97,024 | 11,656 | 97,024 | 11,656 |
| blob | retained | 10,000 | finish | 1 / call | 1 | 175,833 | 90,537 | 175,833 | 90,537 |
| blob | retained | 10,000 | finish_idempotent | 1 / call | 1 | 93,877 | 8,835 | 93,877 | 8,835 |
| blob | retained | 10,000 | is_empty | 1 / call | 1 | 96,928 | 11,560 | 96,928 | 11,560 |
| blob | retained | 10,000 | len | 1 / call | 1 | 96,936 | 11,568 | 96,936 | 11,568 |
| blob | retained | 10,000 | populate | 10,000 / byte | 1 | 392,203 | 306,423 | 39.22 | 30.64 |
| blob | retained | 10,000 | read_range_chunk_boundary128 | 16 / byte | 1 | 184,623 | 98,882 | 11,538.94 | 6,180.12 |
| blob | retained | 10,000 | read_range_eof | 1 / call | 1 | 97,333 | 11,965 | 97,333 | 11,965 |
| blob | retained | 10,000 | read_range_first64 | 64 / byte | 1 | 105,063 | 19,322 | 1,641.61 | 301.91 |
| blob | retained | 10,000 | read_range_full | 10,000 / byte | 1 | 299,141 | 213,282 | 29.91 | 21.33 |
| blob | retained | 10,000 | read_range_middle128 | 128 / byte | 1 | 105,799 | 20,058 | 826.55 | 156.70 |
| blob | retained | 10,000 | read_range_past_eof | 1 / call | 1 | 97,993 | 12,625 | 97,993 | 12,625 |
| blob | retained | 10,000 | stats | 1 / call | 1 | 96,861 | 11,493 | 96,861 | 11,493 |
| blob | retained | 100,000 | append_byte | 1 / byte | 1 | 343,422 | 257,753 | 343,422 | 257,753 |
| blob | retained | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 392,268 | 306,599 | 24.52 | 19.16 |
| blob | retained | 100,000 | append_empty | 1 / call | 1 | 94,409 | 9,113 | 94,409 | 9,113 |
| blob | retained | 100,000 | builder_stats | 1 / call | 1 | 97,149 | 11,527 | 97,149 | 11,527 |
| blob | retained | 100,000 | cursor_full_chunk16000 | 100,000 / byte | 1 | 1,335,256 | 1,249,260 | 13.35 | 12.49 |
| blob | retained | 100,000 | cursor_full_chunk4096 | 100,000 / byte | 1 | 1,466,740 | 1,380,744 | 14.67 | 13.81 |
| blob | retained | 100,000 | cursor_prefix64 | 64 / byte | 1 | 105,601 | 19,605 | 1,650.02 | 306.33 |
| blob | retained | 100,000 | cursor_seek_eof | 1 / call | 1 | 98,696 | 13,074 | 98,696 | 13,074 |
| blob | retained | 100,000 | cursor_seek_middle128 | 128 / byte | 1 | 186,879 | 100,883 | 1,459.99 | 788.15 |
| blob | retained | 100,000 | cursor_seek_past_eof | 1 / call | 1 | 97,511 | 11,889 | 97,511 | 11,889 |
| blob | retained | 100,000 | finish | 1 / call | 1 | 175,833 | 90,537 | 175,833 | 90,537 |
| blob | retained | 100,000 | finish_idempotent | 1 / call | 1 | 94,373 | 9,077 | 94,373 | 9,077 |
| blob | retained | 100,000 | is_empty | 1 / call | 1 | 97,402 | 11,780 | 97,402 | 11,780 |
| blob | retained | 100,000 | len | 1 / call | 1 | 97,410 | 11,788 | 97,410 | 11,788 |
| blob | retained | 100,000 | populate | 100,000 / byte | 7 | 3,195,928 | 2,595,506 | 31.96 | 25.96 |
| blob | retained | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 192,236 | 106,240 | 1,501.84 | 830 |
| blob | retained | 100,000 | read_range_eof | 1 / call | 1 | 97,821 | 12,199 | 97,821 | 12,199 |
| blob | retained | 100,000 | read_range_first64 | 64 / byte | 1 | 105,552 | 19,556 | 1,649.25 | 305.56 |
| blob | retained | 100,000 | read_range_full | 100,000 / byte | 1 | 1,783,259 | 1,697,263 | 17.83 | 16.97 |
| blob | retained | 100,000 | read_range_middle128 | 128 / byte | 1 | 186,302 | 100,306 | 1,455.48 | 783.64 |
| blob | retained | 100,000 | read_range_past_eof | 1 / call | 1 | 98,502 | 12,880 | 98,502 | 12,880 |
| blob | retained | 100,000 | stats | 1 / call | 1 | 97,335 | 11,713 | 97,335 | 11,713 |
| blob | stable | 100 | append_byte | 1 / byte | 1 | 343,494 | 257,753 | 343,494 | 257,753 |
| blob | stable | 100 | append_chunk16000 | 16,000 / byte | 1 | 551,533 | 465,641 | 34.47 | 29.10 |
| blob | stable | 100 | append_empty | 1 / call | 1 | 175,081 | 89,703 | 175,081 | 89,703 |
| blob | stable | 100 | builder_stats | 1 / call | 1 | 177,821 | 92,117 | 177,821 | 92,117 |
| blob | stable | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 201,413 | 115,450 | 2,014.13 | 1,154.50 |
| blob | stable | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 189,509 | 103,546 | 1,895.09 | 1,035.46 |
| blob | stable | 100 | cursor_prefix64 | 64 / byte | 1 | 185,505 | 99,542 | 2,898.52 | 1,555.34 |
| blob | stable | 100 | cursor_seek_eof | 1 / call | 1 | 179,147 | 93,557 | 179,147 | 93,557 |
| blob | stable | 100 | cursor_seek_middle128 | 50 / byte | 1 | 186,244 | 100,270 | 3,724.88 | 2,005.40 |
| blob | stable | 100 | cursor_seek_past_eof | 1 / call | 1 | 177,967 | 92,377 | 177,967 | 92,377 |
| blob | stable | 100 | finish | 1 / call | 1 | 256,505 | 171,127 | 256,505 | 171,127 |
| blob | stable | 100 | finish_idempotent | 1 / call | 1 | 174,820 | 89,556 | 174,820 | 89,556 |
| blob | stable | 100 | is_empty | 1 / call | 1 | 177,871 | 92,281 | 177,871 | 92,281 |
| blob | stable | 100 | len | 1 / call | 1 | 177,879 | 92,289 | 177,879 | 92,289 |
| blob | stable | 100 | populate | 100 / byte | 1 | 375,907 | 289,928 | 3,759.07 | 2,899.28 |
| blob | stable | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 185,016 | 99,053 | 11,563.50 | 6,190.81 |
| blob | stable | 100 | read_range_eof | 1 / call | 1 | 178,276 | 92,686 | 178,276 | 92,686 |
| blob | stable | 100 | read_range_first64 | 64 / byte | 1 | 185,456 | 99,493 | 2,897.75 | 1,554.58 |
| blob | stable | 100 | read_range_full | 100 / byte | 1 | 185,912 | 99,949 | 1,859.12 | 999.49 |
| blob | stable | 100 | read_range_middle128 | 50 / byte | 1 | 185,394 | 99,431 | 3,707.88 | 1,988.62 |
| blob | stable | 100 | read_range_past_eof | 1 / call | 1 | 178,945 | 93,355 | 178,945 | 93,355 |
| blob | stable | 100 | stats | 1 / call | 1 | 177,804 | 92,214 | 177,804 | 92,214 |
| blob | stable | 10,000 | append_byte | 1 / byte | 1 | 343,748 | 257,873 | 343,748 | 257,873 |
| blob | stable | 10,000 | append_chunk16000 | 16,000 / byte | 1 | 551,516 | 465,641 | 34.47 | 29.10 |
| blob | stable | 10,000 | append_empty | 1 / call | 1 | 175,352 | 89,834 | 175,352 | 89,834 |
| blob | stable | 10,000 | builder_stats | 1 / call | 1 | 178,092 | 92,248 | 178,092 | 92,248 |
| blob | stable | 10,000 | cursor_full_chunk16000 | 10,000 / byte | 1 | 300,356 | 214,393 | 30.04 | 21.44 |
| blob | stable | 10,000 | cursor_full_chunk4096 | 10,000 / byte | 1 | 297,186 | 211,223 | 29.72 | 21.12 |
| blob | stable | 10,000 | cursor_prefix64 | 64 / byte | 1 | 185,494 | 99,531 | 2,898.34 | 1,555.17 |
| blob | stable | 10,000 | cursor_seek_eof | 1 / call | 1 | 179,147 | 93,557 | 179,147 | 93,557 |
| blob | stable | 10,000 | cursor_seek_middle128 | 128 / byte | 1 | 186,983 | 101,020 | 1,460.80 | 789.22 |
| blob | stable | 10,000 | cursor_seek_past_eof | 1 / call | 1 | 177,967 | 92,377 | 177,967 | 92,377 |
| blob | stable | 10,000 | finish | 1 / call | 1 | 256,776 | 171,258 | 256,776 | 171,258 |
| blob | stable | 10,000 | finish_idempotent | 1 / call | 1 | 174,820 | 89,556 | 174,820 | 89,556 |
| blob | stable | 10,000 | is_empty | 1 / call | 1 | 177,871 | 92,281 | 177,871 | 92,281 |
| blob | stable | 10,000 | len | 1 / call | 1 | 177,879 | 92,289 | 177,879 | 92,289 |
| blob | stable | 10,000 | populate | 10,000 / byte | 1 | 385,927 | 299,811 | 38.59 | 29.98 |
| blob | stable | 10,000 | read_range_chunk_boundary128 | 16 / byte | 1 | 185,005 | 99,042 | 11,562.81 | 6,190.12 |
| blob | stable | 10,000 | read_range_eof | 1 / call | 1 | 178,276 | 92,686 | 178,276 | 92,686 |
| blob | stable | 10,000 | read_range_first64 | 64 / byte | 1 | 185,445 | 99,482 | 2,897.58 | 1,554.41 |
| blob | stable | 10,000 | read_range_full | 10,000 / byte | 1 | 299,523 | 213,442 | 29.95 | 21.34 |
| blob | stable | 10,000 | read_range_middle128 | 128 / byte | 1 | 186,181 | 100,218 | 1,454.54 | 782.95 |
| blob | stable | 10,000 | read_range_past_eof | 1 / call | 1 | 178,936 | 93,346 | 178,936 | 93,346 |
| blob | stable | 10,000 | stats | 1 / call | 1 | 177,804 | 92,214 | 177,804 | 92,214 |
| blob | stable | 100,000 | append_byte | 1 / byte | 1 | 423,784 | 337,893 | 423,784 | 337,893 |
| blob | stable | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 714,704 | 628,813 | 44.67 | 39.30 |
| blob | stable | 100,000 | append_empty | 1 / call | 1 | 175,352 | 89,834 | 175,352 | 89,834 |
| blob | stable | 100,000 | builder_stats | 1 / call | 1 | 178,092 | 92,248 | 178,092 | 92,248 |
| blob | stable | 100,000 | cursor_full_chunk16000 | 100,000 / byte | 1 | 1,413,244 | 1,327,026 | 14.13 | 13.27 |
| blob | stable | 100,000 | cursor_full_chunk4096 | 100,000 / byte | 1 | 1,539,040 | 1,452,822 | 15.39 | 14.53 |
| blob | stable | 100,000 | cursor_prefix64 | 64 / byte | 1 | 185,983 | 99,765 | 2,905.98 | 1,558.83 |
| blob | stable | 100,000 | cursor_seek_eof | 1 / call | 1 | 179,639 | 93,795 | 179,639 | 93,795 |
| blob | stable | 100,000 | cursor_seek_middle128 | 128 / byte | 1 | 267,261 | 181,043 | 2,087.98 | 1,414.40 |
| blob | stable | 100,000 | cursor_seek_past_eof | 1 / call | 1 | 178,450 | 92,597 | 178,450 | 92,597 |
| blob | stable | 100,000 | finish | 1 / call | 1 | 256,776 | 171,258 | 256,776 | 171,258 |
| blob | stable | 100,000 | finish_idempotent | 1 / call | 1 | 175,312 | 89,785 | 175,312 | 89,785 |
| blob | stable | 100,000 | is_empty | 1 / call | 1 | 178,341 | 92,488 | 178,341 | 92,488 |
| blob | stable | 100,000 | len | 1 / call | 1 | 178,349 | 92,496 | 178,349 | 92,496 |
| blob | stable | 100,000 | populate | 100,000 / byte | 7 | 3,973,732 | 3,371,414 | 39.74 | 33.71 |
| blob | stable | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 192,219 | 106,001 | 1,501.71 | 828.13 |
| blob | stable | 100,000 | read_range_eof | 1 / call | 1 | 178,764 | 92,920 | 178,764 | 92,920 |
| blob | stable | 100,000 | read_range_first64 | 64 / byte | 1 | 185,934 | 99,716 | 2,905.22 | 1,558.06 |
| blob | stable | 100,000 | read_range_full | 100,000 / byte | 1 | 1,861,247 | 1,775,029 | 18.61 | 17.75 |
| blob | stable | 100,000 | read_range_middle128 | 128 / byte | 1 | 266,684 | 180,466 | 2,083.47 | 1,409.89 |
| blob | stable | 100,000 | read_range_past_eof | 1 / call | 1 | 179,441 | 93,588 | 179,441 | 93,588 |
| blob | stable | 100,000 | stats | 1 / call | 1 | 178,274 | 92,421 | 178,274 | 92,421 |
| bloom-filter | retained | 100 | capacity | 1 / calls | 1 | 96,850 | 11,407 | 96,850 | 11,407 |
| bloom-filter | retained | 100 | clear | 1 / calls | 1 | 175,881 | 90,491 | 175,881 | 90,491 |
| bloom-filter | retained | 100 | contains_hit_batch32 | 32 / queries | 1 | 185,507 | 99,711 | 5,797.09 | 3,115.97 |
| bloom-filter | retained | 100 | contains_hit_single | 1 / queries | 1 | 100,905 | 15,078 | 100,905 | 15,078 |
| bloom-filter | retained | 100 | contains_miss_batch32 | 32 / absent queries | 1 | 172,967 | 87,171 | 5,405.22 | 2,724.09 |
| bloom-filter | retained | 100 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 9,546,099 | 9,460,029 | 2,330.59 | 2,309.58 |
| bloom-filter | retained | 100 | contains_miss_single | 1 / absent queries | 1 | 100,521 | 14,694 | 100,521 | 14,694 |
| bloom-filter | retained | 100 | extend_duplicates32 | 32 / insertions | 1 | 175,059 | 89,430 | 5,470.59 | 2,794.69 |
| bloom-filter | retained | 100 | extend_new32 | 32 / insertions | 1 | 316,595 | 230,966 | 9,893.59 | 7,217.69 |
| bloom-filter | retained | 100 | info | 1 / calls | 1 | 96,898 | 11,455 | 96,898 | 11,455 |
| bloom-filter | retained | 100 | insert_after_clear | 1 / insertions | 1 | 180,626 | 94,863 | 180,626 | 94,863 |
| bloom-filter | retained | 100 | insert_duplicate_single | 1 / insertions | 1 | 98,702 | 12,928 | 98,702 | 12,928 |
| bloom-filter | retained | 100 | insert_new_single | 1 / insertions | 1 | 180,625 | 94,851 | 180,625 | 94,851 |
| bloom-filter | retained | 100 | is_empty_cleared | 1 / calls | 1 | 96,965 | 11,522 | 96,965 | 11,522 |
| bloom-filter | retained | 100 | is_empty_populated | 1 / calls | 1 | 96,845 | 11,402 | 96,845 | 11,402 |
| bloom-filter | retained | 100 | new_empty | 1 / calls | 1 | 258,101 | 170,826 | 258,101 | 170,826 |
| bloom-filter | retained | 100 | populate | 100 / insertion | 1 | 656,711 | 570,968 | 6,567.11 | 5,709.68 |
| bloom-filter | retained | 100 | with_config | 1 / calls | 1 | 258,198 | 170,923 | 258,198 | 170,923 |
| bloom-filter | retained | 10,000 | capacity | 1 / calls | 1 | 96,970 | 11,527 | 96,970 | 11,527 |
| bloom-filter | retained | 10,000 | clear | 1 / calls | 1 | 175,881 | 90,491 | 175,881 | 90,491 |
| bloom-filter | retained | 10,000 | contains_hit_batch32 | 32 / queries | 1 | 185,664 | 99,982 | 5,802 | 3,124.44 |
| bloom-filter | retained | 10,000 | contains_hit_single | 1 / queries | 1 | 100,905 | 15,078 | 100,905 | 15,078 |
| bloom-filter | retained | 10,000 | contains_miss_batch32 | 32 / absent queries | 1 | 173,250 | 87,568 | 5,414.06 | 2,736.50 |
| bloom-filter | retained | 10,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 9,630,461 | 9,544,391 | 2,351.19 | 2,330.17 |
| bloom-filter | retained | 10,000 | contains_miss_single | 1 / absent queries | 1 | 100,458 | 14,631 | 100,458 | 14,631 |
| bloom-filter | retained | 10,000 | extend_duplicates32 | 32 / insertions | 1 | 175,263 | 89,489 | 5,476.97 | 2,796.53 |
| bloom-filter | retained | 10,000 | extend_new32 | 32 / insertions | 1 | 316,799 | 231,025 | 9,899.97 | 7,219.53 |
| bloom-filter | retained | 10,000 | info | 1 / calls | 1 | 96,898 | 11,455 | 96,898 | 11,455 |
| bloom-filter | retained | 10,000 | insert_after_clear | 1 / insertions | 1 | 180,635 | 94,872 | 180,635 | 94,872 |
| bloom-filter | retained | 10,000 | insert_duplicate_single | 1 / insertions | 1 | 98,702 | 12,928 | 98,702 | 12,928 |
| bloom-filter | retained | 10,000 | insert_new_single | 1 / insertions | 1 | 180,625 | 94,851 | 180,625 | 94,851 |
| bloom-filter | retained | 10,000 | is_empty_cleared | 1 / calls | 1 | 96,956 | 11,513 | 96,956 | 11,513 |
| bloom-filter | retained | 10,000 | is_empty_populated | 1 / calls | 1 | 96,965 | 11,522 | 96,965 | 11,522 |
| bloom-filter | retained | 10,000 | new_empty | 1 / calls | 1 | 418,101 | 330,826 | 418,101 | 330,826 |
| bloom-filter | retained | 10,000 | populate | 10,000 / insertion | 20 | 51,292,722 | 49,577,796 | 5,129.27 | 4,957.78 |
| bloom-filter | retained | 10,000 | with_config | 1 / calls | 1 | 418,198 | 330,923 | 418,198 | 330,923 |
| bloom-filter | retained | 100,000 | capacity | 1 / calls | 1 | 96,970 | 11,527 | 96,970 | 11,527 |
| bloom-filter | retained | 100,000 | clear | 1 / calls | 1 | 175,881 | 90,491 | 175,881 | 90,491 |
| bloom-filter | retained | 100,000 | contains_hit_batch32 | 32 / queries | 1 | 435,680 | 349,998 | 13,615 | 10,937.44 |
| bloom-filter | retained | 100,000 | contains_hit_single | 1 / queries | 1 | 181,218 | 95,391 | 181,218 | 95,391 |
| bloom-filter | retained | 100,000 | contains_miss_batch32 | 32 / absent queries | 1 | 422,951 | 337,269 | 13,217.22 | 10,539.66 |
| bloom-filter | retained | 100,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 11,082,781 | 10,996,711 | 2,705.76 | 2,684.74 |
| bloom-filter | retained | 100,000 | contains_miss_single | 1 / absent queries | 1 | 180,771 | 94,944 | 180,771 | 94,944 |
| bloom-filter | retained | 100,000 | extend_duplicates32 | 32 / insertions | 1 | 425,215 | 339,441 | 13,287.97 | 10,607.53 |
| bloom-filter | retained | 100,000 | extend_new32 | 32 / insertions | 1 | 806,751 | 720,977 | 25,210.97 | 22,530.53 |
| bloom-filter | retained | 100,000 | info | 1 / calls | 1 | 96,898 | 11,455 | 96,898 | 11,455 |
| bloom-filter | retained | 100,000 | insert_after_clear | 1 / insertions | 1 | 340,946 | 255,183 | 340,946 | 255,183 |
| bloom-filter | retained | 100,000 | insert_duplicate_single | 1 / insertions | 1 | 179,013 | 93,239 | 179,013 | 93,239 |
| bloom-filter | retained | 100,000 | insert_new_single | 1 / insertions | 1 | 340,936 | 255,162 | 340,936 | 255,162 |
| bloom-filter | retained | 100,000 | is_empty_cleared | 1 / calls | 1 | 96,956 | 11,513 | 96,956 | 11,513 |
| bloom-filter | retained | 100,000 | is_empty_populated | 1 / calls | 1 | 96,965 | 11,522 | 96,965 | 11,522 |
| bloom-filter | retained | 100,000 | new_empty | 1 / calls | 1 | 250,477 | 163,202 | 250,477 | 163,202 |
| bloom-filter | retained | 100,000 | populate | 100,000 / insertion | 196 | 605,138,745 | 588,332,186 | 6,051.39 | 5,883.32 |
| bloom-filter | retained | 100,000 | with_config | 1 / calls | 1 | 250,574 | 163,299 | 250,574 | 163,299 |
| bloom-filter | stable | 100 | capacity | 1 / calls | 1 | 177,793 | 92,128 | 177,793 | 92,128 |
| bloom-filter | stable | 100 | clear | 1 / calls | 1 | 256,828 | 171,216 | 256,828 | 171,216 |
| bloom-filter | stable | 100 | contains_hit_batch32 | 32 / queries | 1 | 260,838 | 174,820 | 8,151.19 | 5,463.12 |
| bloom-filter | stable | 100 | contains_hit_single | 1 / queries | 1 | 181,515 | 95,466 | 181,515 | 95,466 |
| bloom-filter | stable | 100 | contains_miss_batch32 | 32 / absent queries | 1 | 248,298 | 162,280 | 7,759.31 | 5,071.25 |
| bloom-filter | stable | 100 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 8,926,464 | 8,840,172 | 2,179.31 | 2,158.25 |
| bloom-filter | stable | 100 | contains_miss_single | 1 / absent queries | 1 | 181,131 | 95,082 | 181,131 | 95,082 |
| bloom-filter | stable | 100 | extend_duplicates32 | 32 / insertions | 1 | 250,394 | 164,543 | 7,824.81 | 5,141.97 |
| bloom-filter | stable | 100 | extend_new32 | 32 / insertions | 1 | 468,954 | 383,103 | 14,654.81 | 11,971.97 |
| bloom-filter | stable | 100 | info | 1 / calls | 1 | 177,841 | 92,176 | 177,841 | 92,176 |
| bloom-filter | stable | 100 | insert_after_clear | 1 / insertions | 1 | 341,147 | 255,162 | 341,147 | 255,162 |
| bloom-filter | stable | 100 | insert_duplicate_single | 1 / insertions | 1 | 179,316 | 93,320 | 179,316 | 93,320 |
| bloom-filter | stable | 100 | insert_new_single | 1 / insertions | 1 | 341,146 | 255,150 | 341,146 | 255,150 |
| bloom-filter | stable | 100 | is_empty_cleared | 1 / calls | 1 | 177,908 | 92,243 | 177,908 | 92,243 |
| bloom-filter | stable | 100 | is_empty_populated | 1 / calls | 1 | 177,788 | 92,123 | 177,788 | 92,123 |
| bloom-filter | stable | 100 | new_empty | 1 / calls | 1 | 409,670 | 322,173 | 409,670 | 322,173 |
| bloom-filter | stable | 100 | populate | 100 / insertion | 1 | 791,020 | 704,941 | 7,910.20 | 7,049.41 |
| bloom-filter | stable | 100 | with_config | 1 / calls | 1 | 409,767 | 322,270 | 409,767 | 322,270 |
| bloom-filter | stable | 10,000 | capacity | 1 / calls | 1 | 177,913 | 92,248 | 177,913 | 92,248 |
| bloom-filter | stable | 10,000 | clear | 1 / calls | 1 | 256,828 | 171,216 | 256,828 | 171,216 |
| bloom-filter | stable | 10,000 | contains_hit_batch32 | 32 / queries | 1 | 260,973 | 175,069 | 8,155.41 | 5,470.91 |
| bloom-filter | stable | 10,000 | contains_hit_single | 1 / queries | 1 | 181,515 | 95,466 | 181,515 | 95,466 |
| bloom-filter | stable | 10,000 | contains_miss_batch32 | 32 / absent queries | 1 | 248,559 | 162,655 | 7,767.47 | 5,082.97 |
| bloom-filter | stable | 10,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 8,930,826 | 8,844,534 | 2,180.38 | 2,159.31 |
| bloom-filter | stable | 10,000 | contains_miss_single | 1 / absent queries | 1 | 181,068 | 95,019 | 181,068 | 95,019 |
| bloom-filter | stable | 10,000 | extend_duplicates32 | 32 / insertions | 1 | 250,576 | 164,580 | 7,830.50 | 5,143.12 |
| bloom-filter | stable | 10,000 | extend_new32 | 32 / insertions | 1 | 469,136 | 383,140 | 14,660.50 | 11,973.12 |
| bloom-filter | stable | 10,000 | info | 1 / calls | 1 | 177,841 | 92,176 | 177,841 | 92,176 |
| bloom-filter | stable | 10,000 | insert_after_clear | 1 / insertions | 1 | 341,156 | 255,171 | 341,156 | 255,171 |
| bloom-filter | stable | 10,000 | insert_duplicate_single | 1 / insertions | 1 | 179,316 | 93,320 | 179,316 | 93,320 |
| bloom-filter | stable | 10,000 | insert_new_single | 1 / insertions | 1 | 341,146 | 255,150 | 341,146 | 255,150 |
| bloom-filter | stable | 10,000 | is_empty_cleared | 1 / calls | 1 | 177,895 | 92,221 | 177,895 | 92,221 |
| bloom-filter | stable | 10,000 | is_empty_populated | 1 / calls | 1 | 177,908 | 92,243 | 177,908 | 92,243 |
| bloom-filter | stable | 10,000 | new_empty | 1 / calls | 1 | 409,670 | 322,173 | 409,670 | 322,173 |
| bloom-filter | stable | 10,000 | populate | 10,000 / insertion | 20 | 48,646,369 | 46,926,775 | 4,864.64 | 4,692.68 |
| bloom-filter | stable | 10,000 | with_config | 1 / calls | 1 | 409,767 | 322,270 | 409,767 | 322,270 |
| bloom-filter | stable | 100,000 | capacity | 1 / calls | 1 | 177,913 | 92,248 | 177,913 | 92,248 |
| bloom-filter | stable | 100,000 | clear | 1 / calls | 1 | 256,828 | 171,216 | 256,828 | 171,216 |
| bloom-filter | stable | 100,000 | contains_hit_batch32 | 32 / queries | 1 | 428,173 | 342,269 | 13,380.41 | 10,695.91 |
| bloom-filter | stable | 100,000 | contains_hit_single | 1 / queries | 1 | 181,740 | 95,691 | 181,740 | 95,691 |
| bloom-filter | stable | 100,000 | contains_miss_batch32 | 32 / absent queries | 1 | 495,444 | 409,540 | 15,482.62 | 12,798.12 |
| bloom-filter | stable | 100,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 10,102,698 | 10,016,406 | 2,466.48 | 2,445.41 |
| bloom-filter | stable | 100,000 | contains_miss_single | 1 / absent queries | 1 | 181,293 | 95,244 | 181,293 | 95,244 |
| bloom-filter | stable | 100,000 | extend_duplicates32 | 32 / insertions | 1 | 417,712 | 331,716 | 13,053.50 | 10,366.12 |
| bloom-filter | stable | 100,000 | extend_new32 | 32 / insertions | 1 | 956,272 | 870,276 | 29,883.50 | 27,196.12 |
| bloom-filter | stable | 100,000 | info | 1 / calls | 1 | 177,841 | 92,176 | 177,841 | 92,176 |
| bloom-filter | stable | 100,000 | insert_after_clear | 1 / insertions | 1 | 421,379 | 335,394 | 421,379 | 335,394 |
| bloom-filter | stable | 100,000 | insert_duplicate_single | 1 / insertions | 1 | 179,539 | 93,543 | 179,539 | 93,543 |
| bloom-filter | stable | 100,000 | insert_new_single | 1 / insertions | 1 | 421,369 | 335,373 | 421,369 | 335,373 |
| bloom-filter | stable | 100,000 | is_empty_cleared | 1 / calls | 1 | 177,895 | 92,221 | 177,895 | 92,221 |
| bloom-filter | stable | 100,000 | is_empty_populated | 1 / calls | 1 | 177,908 | 92,243 | 177,908 | 92,243 |
| bloom-filter | stable | 100,000 | new_empty | 1 / calls | 1 | 409,670 | 322,173 | 409,670 | 322,173 |
| bloom-filter | stable | 100,000 | populate | 100,000 / insertion | 196 | 601,223,012 | 584,372,599 | 6,012.23 | 5,843.73 |
| bloom-filter | stable | 100,000 | with_config | 1 / calls | 1 | 409,767 | 322,270 | 409,767 | 322,270 |
| cell | retained | 100 | edit_each_byte | 100 / byte | 1 | 184,674 | 98,861 | 1,846.74 | 988.61 |
| cell | retained | 100 | get | 100 / byte | 1 | 101,525 | 15,712 | 1,015.25 | 157.12 |
| cell | retained | 100 | populate | 1 / set | 1 | 186,899 | 101,378 | 186,899 | 101,378 |
| cell | retained | 100 | replace_grow | 1 / call | 1 | 203,619 | 117,816 | 203,619 | 117,816 |
| cell | retained | 100 | replace_same_size | 1 / call | 1 | 185,001 | 99,198 | 185,001 | 99,198 |
| cell | retained | 100 | set_empty | 1 / call | 1 | 183,435 | 97,985 | 183,435 | 97,985 |
| cell | retained | 100 | set_grow | 1 / call | 1 | 199,939 | 114,136 | 199,939 | 114,136 |
| cell | retained | 100 | set_same_size | 1 / call | 1 | 181,196 | 95,406 | 181,196 | 95,406 |
| cell | retained | 100 | set_shrink | 1 / call | 1 | 181,826 | 96,013 | 181,826 | 96,013 |
| cell | retained | 10,000 | edit_each_byte | 10,000 / byte | 1 | 474,986 | 389,173 | 47.50 | 38.92 |
| cell | retained | 10,000 | get | 10,000 / byte | 1 | 280,159 | 194,346 | 28.02 | 19.43 |
| cell | retained | 10,000 | populate | 1 / set | 1 | 373,945 | 288,424 | 373,945 | 288,424 |
| cell | retained | 10,000 | replace_grow | 1 / call | 1 | 474,184 | 388,106 | 474,184 | 388,106 |
| cell | retained | 10,000 | replace_same_size | 1 / call | 1 | 473,260 | 387,182 | 473,260 | 387,182 |
| cell | retained | 10,000 | set_empty | 1 / call | 1 | 183,435 | 97,985 | 183,435 | 97,985 |
| cell | retained | 10,000 | set_grow | 1 / call | 1 | 371,511 | 285,433 | 371,511 | 285,433 |
| cell | retained | 10,000 | set_same_size | 1 / call | 1 | 370,587 | 284,509 | 370,587 | 284,509 |
| cell | retained | 10,000 | set_shrink | 1 / call | 1 | 196,319 | 110,241 | 196,319 | 110,241 |
| cell | retained | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,307,486 | 2,221,673 | 23.07 | 22.22 |
| cell | retained | 100,000 | get | 100,000 / byte | 1 | 1,420,159 | 1,334,346 | 14.20 | 13.34 |
| cell | retained | 100,000 | populate | 1 / set | 1 | 1,223,175 | 1,137,654 | 1,223,175 | 1,137,654 |
| cell | retained | 100,000 | replace_grow | 1 / call | 1 | 2,604,184 | 2,518,106 | 2,604,184 | 2,518,106 |
| cell | retained | 100,000 | replace_same_size | 1 / call | 1 | 2,603,260 | 2,517,182 | 2,603,260 | 2,517,182 |
| cell | retained | 100,000 | set_empty | 1 / call | 1 | 343,435 | 257,985 | 343,435 | 257,985 |
| cell | retained | 100,000 | set_grow | 1 / call | 1 | 1,281,511 | 1,195,433 | 1,281,511 | 1,195,433 |
| cell | retained | 100,000 | set_same_size | 1 / call | 1 | 1,280,587 | 1,194,509 | 1,280,587 | 1,194,509 |
| cell | retained | 100,000 | set_shrink | 1 / call | 1 | 971,319 | 885,241 | 971,319 | 885,241 |
| cell | stable | 100 | edit_each_byte | 100 / byte | 1 | 346,802 | 260,666 | 3,468.02 | 2,606.66 |
| cell | stable | 100 | get | 100 / byte | 1 | 183,971 | 97,835 | 1,839.71 | 978.35 |
| cell | stable | 100 | populate | 1 / set | 1 | 348,665 | 262,808 | 348,665 | 262,808 |
| cell | stable | 100 | replace_grow | 1 / call | 1 | 366,346 | 280,327 | 366,346 | 280,327 |
| cell | stable | 100 | replace_same_size | 1 / call | 1 | 347,358 | 261,219 | 347,358 | 261,219 |
| cell | stable | 100 | set_empty | 1 / call | 1 | 346,107 | 260,435 | 346,107 | 260,435 |
| cell | stable | 100 | set_grow | 1 / call | 1 | 361,009 | 274,984 | 361,009 | 274,984 |
| cell | stable | 100 | set_same_size | 1 / call | 1 | 341,884 | 255,872 | 341,884 | 255,872 |
| cell | stable | 100 | set_shrink | 1 / call | 1 | 342,514 | 256,479 | 342,514 | 256,479 |
| cell | stable | 10,000 | edit_each_byte | 10,000 / byte | 1 | 656,968 | 570,805 | 65.70 | 57.08 |
| cell | stable | 10,000 | get | 10,000 / byte | 1 | 382,234 | 296,071 | 38.22 | 29.61 |
| cell | stable | 10,000 | populate | 1 / set | 1 | 533,637 | 447,780 | 533,637 | 447,780 |
| cell | stable | 10,000 | replace_grow | 1 / call | 1 | 816,122 | 729,854 | 816,122 | 729,854 |
| cell | stable | 10,000 | replace_same_size | 1 / call | 1 | 815,198 | 728,930 | 815,198 | 728,930 |
| cell | stable | 10,000 | set_empty | 1 / call | 1 | 343,809 | 258,137 | 343,809 | 258,137 |
| cell | stable | 10,000 | set_grow | 1 / call | 1 | 532,424 | 446,010 | 532,424 | 446,010 |
| cell | stable | 10,000 | set_same_size | 1 / call | 1 | 531,500 | 445,086 | 531,500 | 445,086 |
| cell | stable | 10,000 | set_shrink | 1 / call | 1 | 357,232 | 270,818 | 357,232 | 270,818 |
| cell | stable | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,909,468 | 2,823,305 | 29.09 | 28.23 |
| cell | stable | 100,000 | get | 100,000 / byte | 1 | 2,022,234 | 1,936,071 | 20.22 | 19.36 |
| cell | stable | 100,000 | populate | 1 / set | 1 | 1,380,875 | 1,295,018 | 1,380,875 | 1,295,018 |
| cell | stable | 100,000 | replace_grow | 1 / call | 1 | 3,046,122 | 2,959,854 | 3,046,122 | 2,959,854 |
| cell | stable | 100,000 | replace_same_size | 1 / call | 1 | 3,045,198 | 2,958,930 | 3,045,198 | 2,958,930 |
| cell | stable | 100,000 | set_empty | 1 / call | 1 | 503,809 | 418,137 | 503,809 | 418,137 |
| cell | stable | 100,000 | set_grow | 1 / call | 1 | 1,362,424 | 1,276,010 | 1,362,424 | 1,276,010 |
| cell | stable | 100,000 | set_same_size | 1 / call | 1 | 1,361,500 | 1,275,086 | 1,361,500 | 1,275,086 |
| cell | stable | 100,000 | set_shrink | 1 / call | 1 | 1,052,232 | 965,818 | 1,052,232 | 965,818 |
| deque | retained | 100 | back | 1 / entry | 1 | 98,249 | 12,806 | 98,249 | 12,806 |
| deque | retained | 100 | front | 1 / entry | 1 | 98,223 | 12,780 | 98,223 | 12,780 |
| deque | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 172,434 | 86,991 | 5,388.56 | 2,718.47 |
| deque | retained | 100 | get_hit_single | 1 / entry | 1 | 98,869 | 13,426 | 98,869 | 13,426 |
| deque | retained | 100 | get_miss_single | 1 / entry | 1 | 97,158 | 11,715 | 97,158 | 11,715 |
| deque | retained | 100 | is_empty | 1 / call | 1 | 96,824 | 11,381 | 96,824 | 11,381 |
| deque | retained | 100 | iter_all_false | 51 / entry | 1 | 124,864 | 39,421 | 2,448.31 | 772.96 |
| deque | retained | 100 | iter_all_true | 100 / entry | 1 | 149,793 | 64,350 | 1,497.93 | 643.50 |
| deque | retained | 100 | iter_any_hit | 51 / entry | 1 | 124,857 | 39,414 | 2,448.18 | 772.82 |
| deque | retained | 100 | iter_any_miss | 100 / entry | 1 | 149,786 | 64,343 | 1,497.86 | 643.43 |
| deque | retained | 100 | iter_find_middle | 51 / entry | 1 | 124,886 | 39,443 | 2,448.75 | 773.39 |
| deque | retained | 100 | iter_find_miss | 100 / entry | 1 | 149,815 | 64,372 | 1,498.15 | 643.72 |
| deque | retained | 100 | iter_from_end | 1 / call | 1 | 97,782 | 12,339 | 97,782 | 12,339 |
| deque | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 114,442 | 28,999 | 3,576.31 | 906.22 |
| deque | retained | 100 | iter_full | 100 / entry | 1 | 148,158 | 62,715 | 1,481.58 | 627.15 |
| deque | retained | 100 | iter_prefix32 | 32 / entry | 1 | 113,935 | 28,492 | 3,560.47 | 890.38 |
| deque | retained | 100 | iter_read_page32 | 32 / entry | 1 | 103,914 | 18,471 | 3,247.31 | 577.22 |
| deque | retained | 100 | iter_remaining | 1 / call | 1 | 98,675 | 13,232 | 98,675 | 13,232 |
| deque | retained | 100 | iter_size_hint | 1 / call | 1 | 98,390 | 12,947 | 98,390 | 12,947 |
| deque | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 147,780 | 62,337 | 1,477.80 | 623.37 |
| deque | retained | 100 | iter_try_next32 | 32 / entry | 1 | 113,843 | 28,400 | 3,557.59 | 887.50 |
| deque | retained | 100 | len | 1 / call | 1 | 96,831 | 11,388 | 96,831 | 11,388 |
| deque | retained | 100 | pop_back_batch32 | 32 / entry | 1 | 314,557 | 229,086 | 9,829.91 | 7,158.94 |
| deque | retained | 100 | pop_back_single | 1 / entry | 1 | 178,720 | 93,249 | 178,720 | 93,249 |
| deque | retained | 100 | pop_front_batch32 | 32 / entry | 1 | 323,651 | 238,180 | 10,114.09 | 7,443.12 |
| deque | retained | 100 | pop_front_single | 1 / entry | 1 | 179,141 | 93,670 | 179,141 | 93,670 |
| deque | retained | 100 | populate | 100 / entry | 1 | 641,971 | 556,755 | 6,419.71 | 5,567.55 |
| deque | retained | 100 | push_back_batch32 | 32 / entry | 1 | 317,889 | 232,418 | 9,934.03 | 7,263.06 |
| deque | retained | 100 | push_back_single | 1 / entry | 1 | 178,401 | 92,930 | 178,401 | 92,930 |
| deque | retained | 100 | push_front_batch32 | 32 / entry | 1 | 332,275 | 246,804 | 10,383.59 | 7,712.62 |
| deque | retained | 100 | push_front_single | 1 / entry | 1 | 178,862 | 93,391 | 178,862 | 93,391 |
| deque | retained | 100 | read_page_end | 1 / call | 1 | 98,162 | 12,719 | 98,162 | 12,719 |
| deque | retained | 100 | read_page_middle32 | 32 / entry | 1 | 104,107 | 18,664 | 3,253.34 | 583.25 |
| deque | retained | 100 | read_page_tail32 | 8 / entry | 1 | 100,671 | 15,228 | 12,583.88 | 1,903.50 |
| deque | retained | 100 | truncate_front_budget256 | 100 / entry | 1 | 220,831 | 135,360 | 2,208.31 | 1,353.60 |
| deque | retained | 100 | truncate_front_budget32 | 32 / entry | 1 | 188,698 | 103,227 | 5,896.81 | 3,225.84 |
| deque | retained | 100 | truncate_front_single | 1 / entry | 1 | 178,698 | 93,227 | 178,698 | 93,227 |
| deque | retained | 10,000 | back | 1 / entry | 1 | 178,369 | 92,926 | 178,369 | 92,926 |
| deque | retained | 10,000 | front | 1 / entry | 1 | 98,343 | 12,900 | 98,343 | 12,900 |
| deque | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 348,550 | 263,107 | 10,892.19 | 8,222.09 |
| deque | retained | 10,000 | get_hit_single | 1 / entry | 1 | 179,231 | 93,788 | 179,231 | 93,788 |
| deque | retained | 10,000 | get_miss_single | 1 / entry | 1 | 97,158 | 11,715 | 97,158 | 11,715 |
| deque | retained | 10,000 | is_empty | 1 / call | 1 | 96,944 | 11,501 | 96,944 | 11,501 |
| deque | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 2,744,236 | 2,658,793 | 548.74 | 531.65 |
| deque | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 5,388,955 | 5,303,512 | 538.90 | 530.35 |
| deque | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 2,744,229 | 2,658,786 | 548.74 | 531.65 |
| deque | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 5,388,948 | 5,303,505 | 538.89 | 530.35 |
| deque | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 2,744,258 | 2,658,815 | 548.74 | 531.66 |
| deque | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 5,388,977 | 5,303,534 | 538.90 | 530.35 |
| deque | retained | 10,000 | iter_from_end | 1 / call | 1 | 97,782 | 12,339 | 97,782 | 12,339 |
| deque | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 194,804 | 109,361 | 6,087.62 | 3,417.53 |
| deque | retained | 10,000 | iter_full | 10,000 / entry | 1 | 5,298,220 | 5,212,777 | 529.82 | 521.28 |
| deque | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 113,935 | 28,492 | 3,560.47 | 890.38 |
| deque | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 184,189 | 98,746 | 5,755.91 | 3,085.81 |
| deque | retained | 10,000 | iter_remaining | 1 / call | 1 | 179,037 | 93,594 | 179,037 | 93,594 |
| deque | retained | 10,000 | iter_size_hint | 1 / call | 1 | 178,752 | 93,309 | 178,752 | 93,309 |
| deque | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 5,188,942 | 5,103,499 | 518.89 | 510.35 |
| deque | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 194,205 | 108,762 | 6,068.91 | 3,398.81 |
| deque | retained | 10,000 | len | 1 / call | 1 | 96,951 | 11,508 | 96,951 | 11,508 |
| deque | retained | 10,000 | pop_back_batch32 | 32 / entry | 1 | 476,400 | 390,929 | 14,887.50 | 12,216.53 |
| deque | retained | 10,000 | pop_back_single | 1 / entry | 1 | 258,840 | 173,369 | 258,840 | 173,369 |
| deque | retained | 10,000 | pop_front_batch32 | 32 / entry | 1 | 326,843 | 241,372 | 10,213.84 | 7,542.88 |
| deque | retained | 10,000 | pop_front_single | 1 / entry | 1 | 179,141 | 93,670 | 179,141 | 93,670 |
| deque | retained | 10,000 | populate | 10,000 / entry | 20 | 51,268,577 | 49,561,927 | 5,126.86 | 4,956.19 |
| deque | retained | 10,000 | push_back_batch32 | 32 / entry | 1 | 478,295 | 392,824 | 14,946.72 | 12,275.75 |
| deque | retained | 10,000 | push_back_single | 1 / entry | 1 | 348,653 | 263,182 | 348,653 | 263,182 |
| deque | retained | 10,000 | push_front_batch32 | 32 / entry | 1 | 492,681 | 407,210 | 15,396.28 | 12,725.31 |
| deque | retained | 10,000 | push_front_single | 1 / entry | 1 | 178,862 | 93,391 | 178,862 | 93,391 |
| deque | retained | 10,000 | read_page_end | 1 / call | 1 | 98,162 | 12,719 | 98,162 | 12,719 |
| deque | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 184,382 | 98,939 | 5,761.94 | 3,091.84 |
| deque | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 180,671 | 95,228 | 22,583.88 | 11,903.50 |
| deque | retained | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 278,822 | 193,351 | 1,089.15 | 755.28 |
| deque | retained | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 191,679 | 106,208 | 5,989.97 | 3,319 |
| deque | retained | 10,000 | truncate_front_single | 1 / entry | 1 | 178,698 | 93,227 | 178,698 | 93,227 |
| deque | retained | 100,000 | back | 1 / entry | 1 | 178,369 | 92,926 | 178,369 | 92,926 |
| deque | retained | 100,000 | front | 1 / entry | 1 | 98,343 | 12,900 | 98,343 | 12,900 |
| deque | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,399,410 | 1,313,967 | 43,731.56 | 41,061.47 |
| deque | retained | 100,000 | get_hit_single | 1 / entry | 1 | 259,593 | 174,150 | 259,593 | 174,150 |
| deque | retained | 100,000 | get_miss_single | 1 / entry | 1 | 97,158 | 11,715 | 97,158 | 11,715 |
| deque | retained | 100,000 | is_empty | 1 / call | 1 | 96,944 | 11,501 | 96,944 | 11,501 |
| deque | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,312,362 | 26,226,919 | 526.24 | 524.53 |
| deque | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,604,789 | 52,519,346 | 526.05 | 525.19 |
| deque | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,312,355 | 26,226,912 | 526.24 | 524.53 |
| deque | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,604,782 | 52,519,339 | 526.05 | 525.19 |
| deque | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,312,384 | 26,226,941 | 526.24 | 524.53 |
| deque | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,604,811 | 52,519,368 | 526.05 | 525.19 |
| deque | retained | 100,000 | iter_from_end | 1 / call | 1 | 97,782 | 12,339 | 97,782 | 12,339 |
| deque | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 275,166 | 189,723 | 8,598.94 | 5,928.84 |
| deque | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,704,054 | 51,618,611 | 517.04 | 516.19 |
| deque | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 113,935 | 28,492 | 3,560.47 | 890.38 |
| deque | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 264,111 | 178,668 | 8,253.47 | 5,583.38 |
| deque | retained | 100,000 | iter_remaining | 1 / call | 1 | 259,399 | 173,956 | 259,399 | 173,956 |
| deque | retained | 100,000 | iter_size_hint | 1 / call | 1 | 259,114 | 173,671 | 259,114 | 173,671 |
| deque | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,604,776 | 50,519,333 | 506.05 | 505.19 |
| deque | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 274,567 | 189,124 | 8,580.22 | 5,910.12 |
| deque | retained | 100,000 | len | 1 / call | 1 | 96,951 | 11,508 | 96,951 | 11,508 |
| deque | retained | 100,000 | pop_back_batch32 | 32 / entry | 1 | 636,822 | 551,351 | 19,900.69 | 17,229.72 |
| deque | retained | 100,000 | pop_back_single | 1 / entry | 1 | 258,840 | 173,369 | 258,840 | 173,369 |
| deque | retained | 100,000 | pop_front_batch32 | 32 / entry | 1 | 407,265 | 321,794 | 12,727.03 | 10,056.06 |
| deque | retained | 100,000 | pop_front_single | 1 / entry | 1 | 179,141 | 93,670 | 179,141 | 93,670 |
| deque | retained | 100,000 | populate | 100,000 / entry | 196 | 542,849,542 | 526,123,404 | 5,428.50 | 5,261.23 |
| deque | retained | 100,000 | push_back_batch32 | 32 / entry | 1 | 638,695 | 553,224 | 19,959.22 | 17,288.25 |
| deque | retained | 100,000 | push_back_single | 1 / entry | 1 | 338,401 | 252,930 | 338,401 | 252,930 |
| deque | retained | 100,000 | push_front_batch32 | 32 / entry | 1 | 573,081 | 487,610 | 17,908.78 | 15,237.81 |
| deque | retained | 100,000 | push_front_single | 1 / entry | 1 | 178,862 | 93,391 | 178,862 | 93,391 |
| deque | retained | 100,000 | read_page_end | 1 / call | 1 | 98,162 | 12,719 | 98,162 | 12,719 |
| deque | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 264,304 | 178,861 | 8,259.50 | 5,589.41 |
| deque | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 180,671 | 95,228 | 22,583.88 | 11,903.50 |
| deque | retained | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 362,198 | 276,727 | 1,414.84 | 1,080.96 |
| deque | retained | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 272,101 | 186,630 | 8,503.16 | 5,832.19 |
| deque | retained | 100,000 | truncate_front_single | 1 / entry | 1 | 178,698 | 93,227 | 178,698 | 93,227 |
| deque | stable | 100 | back | 1 / entry | 1 | 179,208 | 93,543 | 179,208 | 93,543 |
| deque | stable | 100 | front | 1 / entry | 1 | 179,182 | 93,517 | 179,182 | 93,517 |
| deque | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 252,173 | 166,508 | 7,880.41 | 5,203.38 |
| deque | stable | 100 | get_hit_single | 1 / entry | 1 | 179,740 | 94,075 | 179,740 | 94,075 |
| deque | stable | 100 | get_miss_single | 1 / entry | 1 | 178,101 | 92,436 | 178,101 | 92,436 |
| deque | stable | 100 | is_empty | 1 / call | 1 | 177,767 | 92,102 | 177,767 | 92,102 |
| deque | stable | 100 | iter_all_false | 51 / entry | 1 | 210,847 | 125,182 | 4,134.25 | 2,454.55 |
| deque | stable | 100 | iter_all_true | 100 / entry | 1 | 240,784 | 155,119 | 2,407.84 | 1,551.19 |
| deque | stable | 100 | iter_any_hit | 51 / entry | 1 | 210,840 | 125,175 | 4,134.12 | 2,454.41 |
| deque | stable | 100 | iter_any_miss | 100 / entry | 1 | 240,777 | 155,112 | 2,407.77 | 1,551.12 |
| deque | stable | 100 | iter_find_middle | 51 / entry | 1 | 210,869 | 125,204 | 4,134.69 | 2,454.98 |
| deque | stable | 100 | iter_find_miss | 100 / entry | 1 | 240,806 | 155,141 | 2,408.06 | 1,551.41 |
| deque | stable | 100 | iter_from_end | 1 / call | 1 | 178,637 | 92,972 | 178,637 | 92,972 |
| deque | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 198,449 | 112,784 | 6,201.53 | 3,524.50 |
| deque | stable | 100 | iter_full | 100 / entry | 1 | 239,149 | 153,484 | 2,391.49 | 1,534.84 |
| deque | stable | 100 | iter_prefix32 | 32 / entry | 1 | 198,030 | 112,365 | 6,188.44 | 3,511.41 |
| deque | stable | 100 | iter_read_page32 | 32 / entry | 1 | 186,416 | 100,643 | 5,825.50 | 3,145.09 |
| deque | stable | 100 | iter_remaining | 1 / call | 1 | 179,442 | 93,777 | 179,442 | 93,777 |
| deque | stable | 100 | iter_size_hint | 1 / call | 1 | 179,277 | 93,603 | 179,277 | 93,603 |
| deque | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 238,771 | 153,106 | 2,387.71 | 1,531.06 |
| deque | stable | 100 | iter_try_next32 | 32 / entry | 1 | 197,850 | 112,185 | 6,182.81 | 3,505.78 |
| deque | stable | 100 | len | 1 / call | 1 | 177,774 | 92,109 | 177,774 | 92,109 |
| deque | stable | 100 | pop_back_batch32 | 32 / entry | 1 | 474,983 | 389,290 | 14,843.22 | 12,165.31 |
| deque | stable | 100 | pop_back_single | 1 / entry | 1 | 259,679 | 173,986 | 259,679 | 173,986 |
| deque | stable | 100 | pop_front_batch32 | 32 / entry | 1 | 481,194 | 395,501 | 15,037.31 | 12,359.41 |
| deque | stable | 100 | pop_front_single | 1 / entry | 1 | 340,007 | 254,314 | 340,007 | 254,314 |
| deque | stable | 100 | populate | 100 / entry | 1 | 777,003 | 691,565 | 7,770.03 | 6,915.65 |
| deque | stable | 100 | push_back_batch32 | 32 / entry | 1 | 471,930 | 386,237 | 14,747.81 | 12,069.91 |
| deque | stable | 100 | push_back_single | 1 / entry | 1 | 339,163 | 253,470 | 339,163 | 253,470 |
| deque | stable | 100 | push_front_batch32 | 32 / entry | 1 | 483,433 | 397,740 | 15,107.28 | 12,429.38 |
| deque | stable | 100 | push_front_single | 1 / entry | 1 | 339,531 | 253,838 | 339,531 | 253,838 |
| deque | stable | 100 | read_page_end | 1 / call | 1 | 179,017 | 93,352 | 179,017 | 93,352 |
| deque | stable | 100 | read_page_middle32 | 32 / entry | 1 | 186,609 | 100,836 | 5,831.53 | 3,151.12 |
| deque | stable | 100 | read_page_tail32 | 8 / entry | 1 | 183,116 | 97,337 | 22,889.50 | 12,167.12 |
| deque | stable | 100 | truncate_front_budget256 | 100 / entry | 1 | 377,474 | 291,781 | 3,774.74 | 2,917.81 |
| deque | stable | 100 | truncate_front_budget32 | 32 / entry | 1 | 348,524 | 262,831 | 10,891.38 | 8,213.47 |
| deque | stable | 100 | truncate_front_single | 1 / entry | 1 | 339,460 | 253,767 | 339,460 | 253,767 |
| deque | stable | 10,000 | back | 1 / entry | 1 | 179,328 | 93,663 | 179,328 | 93,663 |
| deque | stable | 10,000 | front | 1 / entry | 1 | 179,302 | 93,637 | 179,302 | 93,637 |
| deque | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 344,725 | 259,060 | 10,772.66 | 8,095.62 |
| deque | stable | 10,000 | get_hit_single | 1 / entry | 1 | 180,014 | 94,349 | 180,014 | 94,349 |
| deque | stable | 10,000 | get_miss_single | 1 / entry | 1 | 178,101 | 92,436 | 178,101 | 92,436 |
| deque | stable | 10,000 | is_empty | 1 / call | 1 | 177,887 | 92,222 | 177,887 | 92,222 |
| deque | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,331,467 | 3,245,802 | 666.16 | 649.03 |
| deque | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,402,354 | 6,316,689 | 640.24 | 631.67 |
| deque | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,331,460 | 3,245,795 | 666.16 | 649.03 |
| deque | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,402,347 | 6,316,682 | 640.23 | 631.67 |
| deque | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,331,489 | 3,245,824 | 666.16 | 649.03 |
| deque | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,402,376 | 6,316,711 | 640.24 | 631.67 |
| deque | stable | 10,000 | iter_from_end | 1 / call | 1 | 178,637 | 92,972 | 178,637 | 92,972 |
| deque | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 278,723 | 193,058 | 8,710.09 | 6,033.06 |
| deque | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,311,619 | 6,225,954 | 631.16 | 622.60 |
| deque | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 198,030 | 112,365 | 6,188.44 | 3,511.41 |
| deque | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 268,221 | 182,442 | 8,381.91 | 5,701.31 |
| deque | stable | 10,000 | iter_remaining | 1 / call | 1 | 179,716 | 94,051 | 179,716 | 94,051 |
| deque | stable | 10,000 | iter_size_hint | 1 / call | 1 | 179,551 | 93,877 | 179,551 | 93,877 |
| deque | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,202,341 | 6,116,676 | 620.23 | 611.67 |
| deque | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 278,124 | 192,459 | 8,691.38 | 6,014.34 |
| deque | stable | 10,000 | len | 1 / call | 1 | 177,894 | 92,229 | 177,894 | 92,229 |
| deque | stable | 10,000 | pop_back_batch32 | 32 / entry | 1 | 636,650 | 550,957 | 19,895.31 | 17,217.41 |
| deque | stable | 10,000 | pop_back_single | 1 / entry | 1 | 259,799 | 174,106 | 259,799 | 174,106 |
| deque | stable | 10,000 | pop_front_batch32 | 32 / entry | 1 | 483,886 | 398,193 | 15,121.44 | 12,443.53 |
| deque | stable | 10,000 | pop_front_single | 1 / entry | 1 | 340,007 | 254,314 | 340,007 | 254,314 |
| deque | stable | 10,000 | populate | 10,000 / entry | 20 | 51,370,504 | 49,659,414 | 5,137.05 | 4,965.94 |
| deque | stable | 10,000 | push_back_batch32 | 32 / entry | 1 | 632,248 | 546,555 | 19,757.75 | 17,079.84 |
| deque | stable | 10,000 | push_back_single | 1 / entry | 1 | 508,217 | 422,524 | 508,217 | 422,524 |
| deque | stable | 10,000 | push_front_batch32 | 32 / entry | 1 | 643,751 | 558,058 | 20,117.22 | 17,439.31 |
| deque | stable | 10,000 | push_front_single | 1 / entry | 1 | 339,531 | 253,838 | 339,531 | 253,838 |
| deque | stable | 10,000 | read_page_end | 1 / call | 1 | 179,017 | 93,352 | 179,017 | 93,352 |
| deque | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 268,414 | 182,635 | 8,387.94 | 5,707.34 |
| deque | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 183,002 | 97,337 | 22,875.25 | 12,167.12 |
| deque | stable | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 430,364 | 344,671 | 1,681.11 | 1,346.37 |
| deque | stable | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 351,005 | 265,312 | 10,968.91 | 8,291 |
| deque | stable | 10,000 | truncate_front_single | 1 / entry | 1 | 339,460 | 253,767 | 339,460 | 253,767 |
| deque | stable | 100,000 | back | 1 / entry | 1 | 179,328 | 93,663 | 179,328 | 93,663 |
| deque | stable | 100,000 | front | 1 / entry | 1 | 179,302 | 93,637 | 179,302 | 93,637 |
| deque | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 912,945 | 827,280 | 28,529.53 | 25,852.50 |
| deque | stable | 100,000 | get_hit_single | 1 / entry | 1 | 260,288 | 174,623 | 260,288 | 174,623 |
| deque | stable | 100,000 | get_miss_single | 1 / entry | 1 | 178,101 | 92,436 | 178,101 | 92,436 |
| deque | stable | 100,000 | is_empty | 1 / call | 1 | 177,887 | 92,222 | 177,887 | 92,222 |
| deque | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,455,777 | 31,370,112 | 629.10 | 627.39 |
| deque | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,730,644 | 62,644,979 | 627.31 | 626.45 |
| deque | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,455,770 | 31,370,105 | 629.10 | 627.39 |
| deque | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,730,637 | 62,644,972 | 627.31 | 626.45 |
| deque | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,455,799 | 31,370,134 | 629.10 | 627.39 |
| deque | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,730,666 | 62,645,001 | 627.31 | 626.45 |
| deque | stable | 100,000 | iter_from_end | 1 / call | 1 | 178,637 | 92,972 | 178,637 | 92,972 |
| deque | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 278,997 | 193,332 | 8,718.66 | 6,041.62 |
| deque | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,829,909 | 61,744,244 | 618.30 | 617.44 |
| deque | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 198,030 | 112,365 | 6,188.44 | 3,511.41 |
| deque | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 266,588 | 180,809 | 8,330.88 | 5,650.28 |
| deque | stable | 100,000 | iter_remaining | 1 / call | 1 | 259,990 | 174,325 | 259,990 | 174,325 |
| deque | stable | 100,000 | iter_size_hint | 1 / call | 1 | 259,825 | 174,151 | 259,825 | 174,151 |
| deque | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,730,631 | 60,644,966 | 607.31 | 606.45 |
| deque | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 278,398 | 192,733 | 8,699.94 | 6,022.91 |
| deque | stable | 100,000 | len | 1 / call | 1 | 177,894 | 92,229 | 177,894 | 92,229 |
| deque | stable | 100,000 | pop_back_batch32 | 32 / entry | 1 | 716,984 | 631,291 | 22,405.75 | 19,727.84 |
| deque | stable | 100,000 | pop_back_single | 1 / entry | 1 | 259,799 | 174,106 | 259,799 | 174,106 |
| deque | stable | 100,000 | pop_front_batch32 | 32 / entry | 1 | 564,220 | 478,527 | 17,631.88 | 14,953.97 |
| deque | stable | 100,000 | pop_front_single | 1 / entry | 1 | 340,007 | 254,314 | 340,007 | 254,314 |
| deque | stable | 100,000 | populate | 100,000 / entry | 196 | 551,905,490 | 535,135,840 | 5,519.05 | 5,351.36 |
| deque | stable | 100,000 | push_back_batch32 | 32 / entry | 1 | 632,560 | 546,867 | 19,767.50 | 17,089.59 |
| deque | stable | 100,000 | push_back_single | 1 / entry | 1 | 419,163 | 333,470 | 419,163 | 333,470 |
| deque | stable | 100,000 | push_front_batch32 | 32 / entry | 1 | 644,063 | 558,370 | 20,126.97 | 17,449.06 |
| deque | stable | 100,000 | push_front_single | 1 / entry | 1 | 339,531 | 253,838 | 339,531 | 253,838 |
| deque | stable | 100,000 | read_page_end | 1 / call | 1 | 179,017 | 93,352 | 179,017 | 93,352 |
| deque | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 266,781 | 181,002 | 8,336.91 | 5,656.31 |
| deque | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 183,002 | 97,337 | 22,875.25 | 12,167.12 |
| deque | stable | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 513,036 | 427,343 | 2,004.05 | 1,669.31 |
| deque | stable | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 431,339 | 345,646 | 13,479.34 | 10,801.44 |
| deque | stable | 100,000 | truncate_front_single | 1 / entry | 1 | 339,460 | 253,767 | 339,460 | 253,767 |
| hash-map | retained | 100 | all_false | 1 / calls | 1 | 112,077 | 26,250 | 112,077 | 26,250 |
| hash-map | retained | 100 | all_true | 1 / calls | 1 | 386,772 | 300,945 | 386,772 | 300,945 |
| hash-map | retained | 100 | any_false | 1 / calls | 1 | 386,824 | 300,997 | 386,824 | 300,997 |
| hash-map | retained | 100 | any_true | 1 / calls | 1 | 124,199 | 38,372 | 124,199 | 38,372 |
| hash-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 2,959,140 | 2,873,366 | 29,591.40 | 28,733.66 |
| hash-map | retained | 100 | clear_step32 | 32 / entries | 1 | 1,103,106 | 1,017,332 | 34,472.06 | 31,791.62 |
| hash-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 105,133 | 19,306 | 105,133 | 19,306 |
| hash-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 103,906 | 18,079 | 103,906 | 18,079 |
| hash-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 348,322 | 262,495 | 3,483.22 | 2,624.95 |
| hash-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 387,420 | 301,593 | 3,874.20 | 3,015.93 |
| hash-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 189,379 | 103,605 | 189,379 | 103,605 |
| hash-map | retained | 100 | edit_miss_single | 1 / calls | 1 | 102,400 | 16,626 | 102,400 | 16,626 |
| hash-map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 644,280 | 558,651 | 20,133.75 | 17,457.84 |
| hash-map | retained | 100 | find_hit | 1 / calls | 1 | 125,405 | 39,578 | 125,405 | 39,578 |
| hash-map | retained | 100 | find_miss | 1 / calls | 1 | 386,149 | 300,322 | 386,149 | 300,322 |
| hash-map | retained | 100 | fold_full | 100 / entries | 1 | 395,691 | 309,864 | 3,956.91 | 3,098.64 |
| hash-map | retained | 100 | for_each_full | 100 / entries | 1 | 388,445 | 302,618 | 3,884.45 | 3,026.18 |
| hash-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 335,530 | 249,734 | 10,485.31 | 7,804.19 |
| hash-map | retained | 100 | get_hit_single | 1 / calls | 1 | 105,556 | 19,729 | 105,556 | 19,729 |
| hash-map | retained | 100 | get_key_value_hit | 1 / calls | 1 | 106,565 | 20,738 | 106,565 | 20,738 |
| hash-map | retained | 100 | get_key_value_miss | 1 / calls | 1 | 104,474 | 18,647 | 104,474 | 18,647 |
| hash-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 295,215 | 209,419 | 9,225.47 | 6,544.34 |
| hash-map | retained | 100 | get_miss_single | 1 / calls | 1 | 104,145 | 18,318 | 104,145 | 18,318 |
| hash-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 188,128 | 102,354 | 188,128 | 102,354 |
| hash-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 752,188 | 666,445 | 23,505.88 | 20,826.41 |
| hash-map | retained | 100 | insert_new_single | 1 / calls | 1 | 198,680 | 112,906 | 198,680 | 112,906 |
| hash-map | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 199,541 | 113,767 | 199,541 | 113,767 |
| hash-map | retained | 100 | is_empty | 1 / calls | 1 | 96,852 | 11,409 | 96,852 | 11,409 |
| hash-map | retained | 100 | iter_full | 100 / entries | 1 | 388,212 | 302,385 | 3,882.12 | 3,023.85 |
| hash-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 221,836 | 135,910 | 6,932.38 | 4,247.19 |
| hash-map | retained | 100 | keys_full | 100 / entries | 1 | 349,032 | 263,205 | 3,490.32 | 2,632.05 |
| hash-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 348,144 | 262,317 | 3,481.44 | 2,623.17 |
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
| hash-map | retained | 100 | try_next_full | 100 / entries | 1 | 388,015 | 302,188 | 3,880.15 | 3,021.88 |
| hash-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 347,814 | 261,987 | 3,478.14 | 2,619.87 |
| hash-map | retained | 100 | upsert_existing_single | 1 / calls | 1 | 189,015 | 103,241 | 189,015 | 103,241 |
| hash-map | retained | 100 | upsert_new_single | 1 / calls | 1 | 199,176 | 113,402 | 199,176 | 113,402 |
| hash-map | retained | 100 | values_full | 100 / entries | 1 | 387,830 | 302,003 | 3,878.30 | 3,020.03 |
| hash-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 386,805 | 300,978 | 3,868.05 | 3,009.78 |
| hash-map | retained | 10,000 | all_false | 1 / calls | 1 | 527,427 | 441,600 | 527,427 | 441,600 |
| hash-map | retained | 10,000 | all_true | 1 / calls | 1 | 36,282,574 | 36,196,747 | 36,282,574 | 36,196,747 |
| hash-map | retained | 10,000 | any_false | 1 / calls | 1 | 36,292,526 | 36,206,699 | 36,292,526 | 36,206,699 |
| hash-map | retained | 10,000 | any_true | 1 / calls | 1 | 23,584,458 | 23,498,631 | 23,584,458 | 23,498,631 |
| hash-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 487,148,662 | 486,290,933 | 48,714.87 | 48,629.09 |
| hash-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 4,537,591 | 4,451,817 | 141,799.72 | 139,119.28 |
| hash-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 348,126 | 262,299 | 348,126 | 262,299 |
| hash-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 267,630 | 181,803 | 267,630 | 181,803 |
| hash-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 32,621,225 | 32,535,398 | 3,262.12 | 3,253.54 |
| hash-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 36,531,223 | 36,445,396 | 3,653.12 | 3,644.54 |
| hash-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 511,992 | 426,218 | 511,992 | 426,218 |
| hash-map | retained | 10,000 | edit_miss_single | 1 / calls | 1 | 266,130 | 180,356 | 266,130 | 180,356 |
| hash-map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 4,199,547 | 4,113,415 | 131,235.84 | 128,544.22 |
| hash-map | retained | 10,000 | find_hit | 1 / calls | 1 | 23,579,480 | 23,493,653 | 23,579,480 | 23,493,653 |
| hash-map | retained | 10,000 | find_miss | 1 / calls | 1 | 36,281,831 | 36,196,004 | 36,281,831 | 36,196,004 |
| hash-map | retained | 10,000 | fold_full | 10,000 / entries | 1 | 37,241,773 | 37,155,946 | 3,724.18 | 3,715.59 |
| hash-map | retained | 10,000 | for_each_full | 10,000 / entries | 1 | 36,511,827 | 36,426,000 | 3,651.18 | 3,642.60 |
| hash-map | retained | 10,000 | get_hit_batch32 | 32 / keys | 1 | 2,840,582 | 2,754,900 | 88,768.19 | 86,090.62 |
| hash-map | retained | 10,000 | get_hit_single | 1 / calls | 1 | 348,545 | 262,718 | 348,545 | 262,718 |
| hash-map | retained | 10,000 | get_key_value_hit | 1 / calls | 1 | 349,460 | 263,633 | 349,460 | 263,633 |
| hash-map | retained | 10,000 | get_key_value_miss | 1 / calls | 1 | 268,211 | 182,384 | 268,211 | 182,384 |
| hash-map | retained | 10,000 | get_miss_batch32 | 32 / keys | 1 | 2,072,874 | 1,987,192 | 64,777.31 | 62,099.75 |
| hash-map | retained | 10,000 | get_miss_single | 1 / calls | 1 | 267,869 | 182,042 | 267,869 | 182,042 |
| hash-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 510,741 | 424,967 | 510,741 | 424,967 |
| hash-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,626,009 | 4,540,023 | 144,562.78 | 141,875.72 |
| hash-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 602,185 | 516,411 | 602,185 | 516,411 |
| hash-map | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 602,472 | 516,698 | 602,472 | 516,698 |
| hash-map | retained | 10,000 | is_empty | 1 / calls | 1 | 96,972 | 11,529 | 96,972 | 11,529 |
| hash-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 36,570,994 | 36,485,167 | 3,657.10 | 3,648.52 |
| hash-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,687,236 | 1,601,554 | 52,726.12 | 50,048.56 |
| hash-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 32,621,314 | 32,535,487 | 3,262.13 | 3,253.55 |
| hash-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 32,571,547 | 32,485,720 | 3,257.15 | 3,248.57 |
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
| hash-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 36,550,997 | 36,465,170 | 3,655.10 | 3,646.52 |
| hash-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 32,571,217 | 32,485,390 | 3,257.12 | 3,248.54 |
| hash-map | retained | 10,000 | upsert_existing_single | 1 / calls | 1 | 511,628 | 425,854 | 511,628 | 425,854 |
| hash-map | retained | 10,000 | upsert_new_single | 1 / calls | 1 | 602,681 | 516,907 | 602,681 | 516,907 |
| hash-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 36,531,012 | 36,445,185 | 3,653.10 | 3,644.52 |
| hash-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 36,471,208 | 36,385,381 | 3,647.12 | 3,638.54 |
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
| hash-map | stable | 100 | all_false | 1 / calls | 1 | 196,264 | 110,101 | 196,264 | 110,101 |
| hash-map | stable | 100 | all_true | 1 / calls | 1 | 533,712 | 447,549 | 533,712 | 447,549 |
| hash-map | stable | 100 | any_false | 1 / calls | 1 | 533,764 | 447,601 | 533,764 | 447,601 |
| hash-map | stable | 100 | any_true | 1 / calls | 1 | 211,236 | 125,073 | 211,236 | 125,073 |
| hash-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 3,389,374 | 3,303,264 | 33,893.74 | 33,032.64 |
| hash-map | stable | 100 | clear_step32 | 32 / entries | 1 | 1,351,458 | 1,265,348 | 42,233.06 | 39,542.12 |
| hash-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 188,639 | 102,590 | 188,639 | 102,590 |
| hash-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 187,276 | 101,227 | 187,276 | 101,227 |
| hash-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 484,833 | 398,670 | 4,848.33 | 3,986.70 |
| hash-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 534,331 | 448,168 | 5,343.31 | 4,481.68 |
| hash-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 353,089 | 266,979 | 353,089 | 266,979 |
| hash-map | stable | 100 | edit_miss_single | 1 / calls | 1 | 185,963 | 99,853 | 185,963 | 99,853 |
| hash-map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 837,662 | 751,697 | 26,176.94 | 23,490.53 |
| hash-map | stable | 100 | find_hit | 1 / calls | 1 | 212,442 | 126,279 | 212,442 | 126,279 |
| hash-map | stable | 100 | find_miss | 1 / calls | 1 | 533,089 | 446,926 | 533,089 | 446,926 |
| hash-map | stable | 100 | fold_full | 100 / entries | 1 | 542,631 | 456,468 | 5,426.31 | 4,564.68 |
| hash-map | stable | 100 | for_each_full | 100 / entries | 1 | 535,385 | 449,222 | 5,353.85 | 4,492.22 |
| hash-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 472,419 | 386,287 | 14,763.09 | 12,071.47 |
| hash-map | stable | 100 | get_hit_single | 1 / calls | 1 | 189,391 | 103,228 | 189,391 | 103,228 |
| hash-map | stable | 100 | get_key_value_hit | 1 / calls | 1 | 190,188 | 104,139 | 190,188 | 104,139 |
| hash-map | stable | 100 | get_key_value_miss | 1 / calls | 1 | 187,857 | 101,808 | 187,857 | 101,808 |
| hash-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 407,398 | 321,266 | 12,731.19 | 10,039.56 |
| hash-map | stable | 100 | get_miss_single | 1 / calls | 1 | 187,740 | 101,577 | 187,740 | 101,577 |
| hash-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 351,734 | 265,624 | 351,734 | 265,624 |
| hash-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 918,886 | 832,807 | 28,715.19 | 26,025.22 |
| hash-map | stable | 100 | insert_new_single | 1 / calls | 1 | 361,162 | 275,052 | 361,162 | 275,052 |
| hash-map | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 362,074 | 275,964 | 362,074 | 275,964 |
| hash-map | stable | 100 | is_empty | 1 / calls | 1 | 177,795 | 92,130 | 177,795 | 92,130 |
| hash-map | stable | 100 | iter_full | 100 / entries | 1 | 535,152 | 448,989 | 5,351.52 | 4,489.89 |
| hash-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 325,323 | 239,051 | 10,166.34 | 7,470.34 |
| hash-map | stable | 100 | keys_full | 100 / entries | 1 | 485,572 | 399,409 | 4,855.72 | 3,994.09 |
| hash-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 484,655 | 398,492 | 4,846.55 | 3,984.92 |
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
| hash-map | stable | 100 | try_next_full | 100 / entries | 1 | 534,955 | 448,792 | 5,349.55 | 4,487.92 |
| hash-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 484,325 | 398,162 | 4,843.25 | 3,981.62 |
| hash-map | stable | 100 | upsert_existing_single | 1 / calls | 1 | 352,725 | 266,615 | 352,725 | 266,615 |
| hash-map | stable | 100 | upsert_new_single | 1 / calls | 1 | 361,658 | 275,548 | 361,658 | 275,548 |
| hash-map | stable | 100 | values_full | 100 / entries | 1 | 534,770 | 448,607 | 5,347.70 | 4,486.07 |
| hash-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 533,716 | 447,553 | 5,337.16 | 4,475.53 |
| hash-map | stable | 10,000 | all_false | 1 / calls | 1 | 453,203 | 367,154 | 453,203 | 367,154 |
| hash-map | stable | 10,000 | all_true | 1 / calls | 1 | 44,625,109 | 44,539,060 | 44,625,109 | 44,539,060 |
| hash-map | stable | 10,000 | any_false | 1 / calls | 1 | 44,635,061 | 44,549,012 | 44,635,061 | 44,549,012 |
| hash-map | stable | 10,000 | any_true | 1 / calls | 1 | 28,774,689 | 28,688,640 | 28,774,689 | 28,688,640 |
| hash-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 536,341,273 | 535,481,344 | 53,634.13 | 53,548.13 |
| hash-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 5,137,828 | 5,051,832 | 160,557.12 | 157,869.75 |
| hash-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 192,884 | 106,690 | 192,884 | 106,690 |
| hash-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 192,252 | 106,058 | 192,252 | 106,058 |
| hash-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 39,926,366 | 39,840,203 | 3,992.64 | 3,984.02 |
| hash-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 44,876,364 | 44,790,201 | 4,487.64 | 4,479.02 |
| hash-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 436,228 | 350,232 | 436,228 | 350,232 |
| hash-map | stable | 10,000 | edit_miss_single | 1 / calls | 1 | 190,444 | 104,448 | 190,444 | 104,448 |
| hash-map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 4,500,111 | 4,413,633 | 140,628.47 | 137,926.03 |
| hash-map | stable | 10,000 | find_hit | 1 / calls | 1 | 28,769,720 | 28,683,671 | 28,769,720 | 28,683,671 |
| hash-map | stable | 10,000 | find_miss | 1 / calls | 1 | 44,624,600 | 44,538,437 | 44,624,600 | 44,538,437 |
| hash-map | stable | 10,000 | fold_full | 10,000 / entries | 1 | 45,584,542 | 45,498,379 | 4,558.45 | 4,549.84 |
| hash-map | stable | 10,000 | for_each_full | 10,000 / entries | 1 | 44,854,596 | 44,768,433 | 4,485.46 | 4,476.84 |
| hash-map | stable | 10,000 | get_hit_batch32 | 32 / keys | 1 | 2,528,565 | 2,442,537 | 79,017.66 | 76,329.28 |
| hash-map | stable | 10,000 | get_hit_single | 1 / calls | 1 | 273,131 | 187,082 | 273,131 | 187,082 |
| hash-map | stable | 10,000 | get_key_value_hit | 1 / calls | 1 | 274,322 | 188,128 | 274,322 | 188,128 |
| hash-map | stable | 10,000 | get_key_value_miss | 1 / calls | 1 | 192,833 | 106,639 | 192,833 | 106,639 |
| hash-map | stable | 10,000 | get_miss_batch32 | 32 / keys | 1 | 855,407 | 769,379 | 26,731.47 | 24,043.09 |
| hash-map | stable | 10,000 | get_miss_single | 1 / calls | 1 | 192,215 | 106,166 | 192,215 | 106,166 |
| hash-map | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 434,873 | 348,877 | 434,873 | 348,877 |
| hash-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,343,031 | 4,256,667 | 135,719.72 | 133,020.84 |
| hash-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 605,193 | 519,197 | 605,193 | 519,197 |
| hash-map | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 605,705 | 519,709 | 605,705 | 519,709 |
| hash-map | stable | 10,000 | is_empty | 1 / calls | 1 | 177,915 | 92,250 | 177,915 | 92,250 |
| hash-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 44,913,763 | 44,827,600 | 4,491.38 | 4,482.76 |
| hash-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,879,664 | 1,793,360 | 58,739.50 | 56,042.50 |
| hash-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 39,924,083 | 39,837,920 | 3,992.41 | 3,983.79 |
| hash-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 39,876,688 | 39,790,525 | 3,987.67 | 3,979.05 |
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
| hash-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 44,893,766 | 44,807,603 | 4,489.38 | 4,480.76 |
| hash-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 39,876,358 | 39,790,195 | 3,987.64 | 3,979.02 |
| hash-map | stable | 10,000 | upsert_existing_single | 1 / calls | 1 | 435,864 | 349,868 | 435,864 | 349,868 |
| hash-map | stable | 10,000 | upsert_new_single | 1 / calls | 1 | 605,689 | 519,693 | 605,689 | 519,693 |
| hash-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 44,873,781 | 44,787,618 | 4,487.38 | 4,478.76 |
| hash-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 44,816,349 | 44,730,186 | 4,481.63 | 4,473.02 |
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
| hash-set | retained | 100 | all_false | 1 / calls | 1 | 111,453 | 25,626 | 111,453 | 25,626 |
| hash-set | retained | 100 | all_true | 1 / calls | 1 | 324,472 | 238,645 | 324,472 | 238,645 |
| hash-set | retained | 100 | any_false | 1 / calls | 1 | 324,514 | 238,687 | 324,514 | 238,687 |
| hash-set | retained | 100 | any_true | 1 / calls | 1 | 121,072 | 35,245 | 121,072 | 35,245 |
| hash-set | retained | 100 | clear_all_bounded | 100 / entries | 1 | 2,919,586 | 2,833,812 | 29,195.86 | 28,338.12 |
| hash-set | retained | 100 | clear_step32 | 32 / entries | 1 | 1,090,480 | 1,004,706 | 34,077.50 | 31,397.06 |
| hash-set | retained | 100 | contains_hit_batch32 | 32 / keys | 1 | 319,037 | 233,241 | 9,969.91 | 7,288.78 |
| hash-set | retained | 100 | contains_hit_single | 1 / calls | 1 | 105,047 | 19,220 | 105,047 | 19,220 |
| hash-set | retained | 100 | contains_miss_batch32 | 32 / keys | 1 | 295,458 | 209,662 | 9,233.06 | 6,551.94 |
| hash-set | retained | 100 | contains_miss_single | 1 / calls | 1 | 104,159 | 18,332 | 104,159 | 18,332 |
| hash-set | retained | 100 | extend_mixed32 | 32 / entries | 1 | 554,691 | 469,062 | 17,334.09 | 14,658.19 |
| hash-set | retained | 100 | find_hit | 1 / calls | 1 | 121,077 | 35,250 | 121,077 | 35,250 |
| hash-set | retained | 100 | find_miss | 1 / calls | 1 | 324,522 | 238,695 | 324,522 | 238,695 |
| hash-set | retained | 100 | fold_full | 100 / entries | 1 | 323,783 | 237,956 | 3,237.83 | 2,379.56 |
| hash-set | retained | 100 | for_each_full | 100 / entries | 1 | 324,666 | 238,839 | 3,246.66 | 2,388.39 |
| hash-set | retained | 100 | get_hit_single | 1 / calls | 1 | 105,436 | 19,609 | 105,436 | 19,609 |
| hash-set | retained | 100 | get_miss_single | 1 / calls | 1 | 104,173 | 18,346 | 104,173 | 18,346 |
| hash-set | retained | 100 | insert_existing_single | 1 / calls | 1 | 103,179 | 17,405 | 103,179 | 17,405 |
| hash-set | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 732,106 | 646,363 | 22,878.31 | 20,198.84 |
| hash-set | retained | 100 | insert_new_single | 1 / calls | 1 | 198,071 | 112,297 | 198,071 | 112,297 |
| hash-set | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 198,930 | 113,156 | 198,930 | 113,156 |
| hash-set | retained | 100 | is_empty | 1 / calls | 1 | 96,854 | 11,411 | 96,854 | 11,411 |
| hash-set | retained | 100 | iter_full | 100 / entries | 1 | 324,595 | 238,768 | 3,245.95 | 2,387.68 |
| hash-set | retained | 100 | iter_prefix32 | 32 / entries | 1 | 184,061 | 98,255 | 5,751.91 | 3,070.47 |
| hash-set | retained | 100 | len | 1 / calls | 1 | 96,863 | 11,420 | 96,863 | 11,420 |
| hash-set | retained | 100 | new_empty | 1 / calls | 1 | 248,019 | 160,744 | 248,019 | 160,744 |
| hash-set | retained | 100 | populate | 100 / entry | 1 | 2,057,496 | 1,971,282 | 20,574.96 | 19,712.82 |
| hash-set | retained | 100 | remove_hit_single | 1 / calls | 1 | 191,042 | 105,268 | 191,042 | 105,268 |
| hash-set | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,243 | 16,469 | 102,243 | 16,469 |
| hash-set | retained | 100 | storage | 1 / calls | 1 | 95,495 | 10,052 | 95,495 | 10,052 |
| hash-set | retained | 100 | take_hit_single | 1 / calls | 1 | 197,986 | 112,212 | 197,986 | 112,212 |
| hash-set | retained | 100 | take_miss_single | 1 / calls | 1 | 102,111 | 16,337 | 102,111 | 16,337 |
| hash-set | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 554,621 | 468,992 | 17,331.91 | 14,656 |
| hash-set | retained | 100 | try_next_full | 100 / entries | 1 | 323,605 | 237,778 | 3,236.05 | 2,377.78 |
| hash-set | retained | 10,000 | all_false | 1 / calls | 1 | 525,567 | 439,740 | 525,567 | 439,740 |
| hash-set | retained | 10,000 | all_true | 1 / calls | 1 | 30,037,204 | 29,951,377 | 30,037,204 | 29,951,377 |
| hash-set | retained | 10,000 | any_false | 1 / calls | 1 | 30,047,146 | 29,961,319 | 30,047,146 | 29,961,319 |
| hash-set | retained | 10,000 | any_true | 1 / calls | 1 | 19,724,816 | 19,638,989 | 19,724,816 | 19,638,989 |
| hash-set | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 483,189,122 | 482,331,393 | 48,318.91 | 48,233.14 |
| hash-set | retained | 10,000 | clear_step32 | 32 / entries | 1 | 4,524,965 | 4,439,191 | 141,405.16 | 138,724.72 |
| hash-set | retained | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 2,824,089 | 2,738,407 | 88,252.78 | 85,575.22 |
| hash-set | retained | 10,000 | contains_hit_single | 1 / calls | 1 | 348,036 | 262,209 | 348,036 | 262,209 |
| hash-set | retained | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 2,073,117 | 1,987,435 | 64,784.91 | 62,107.34 |
| hash-set | retained | 10,000 | contains_miss_single | 1 / calls | 1 | 267,883 | 182,056 | 267,883 | 182,056 |
| hash-set | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,710,119 | 3,623,987 | 115,941.22 | 113,249.59 |
| hash-set | retained | 10,000 | find_hit | 1 / calls | 1 | 19,724,821 | 19,638,994 | 19,724,821 | 19,638,994 |
| hash-set | retained | 10,000 | find_miss | 1 / calls | 1 | 30,047,154 | 29,961,327 | 30,047,154 | 29,961,327 |
| hash-set | retained | 10,000 | fold_full | 10,000 / entries | 1 | 30,036,395 | 29,950,568 | 3,003.64 | 2,995.06 |
| hash-set | retained | 10,000 | for_each_full | 10,000 / entries | 1 | 30,116,478 | 30,030,651 | 3,011.65 | 3,003.07 |
| hash-set | retained | 10,000 | get_hit_single | 1 / calls | 1 | 348,425 | 262,598 | 348,425 | 262,598 |
| hash-set | retained | 10,000 | get_miss_single | 1 / calls | 1 | 267,897 | 182,070 | 267,897 | 182,070 |
| hash-set | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 346,184 | 260,410 | 346,184 | 260,410 |
| hash-set | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,605,608 | 4,519,622 | 143,925.25 | 141,238.19 |
| hash-set | retained | 10,000 | insert_new_single | 1 / calls | 1 | 601,576 | 515,802 | 601,576 | 515,802 |
| hash-set | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 601,865 | 516,091 | 601,865 | 516,091 |
| hash-set | retained | 10,000 | is_empty | 1 / calls | 1 | 96,974 | 11,531 | 96,974 | 11,531 |
| hash-set | retained | 10,000 | iter_full | 10,000 / entries | 1 | 30,185,707 | 30,099,880 | 3,018.57 | 3,009.99 |
| hash-set | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,647,724 | 1,561,897 | 51,491.38 | 48,809.28 |
| hash-set | retained | 10,000 | len | 1 / calls | 1 | 96,983 | 11,540 | 96,983 | 11,540 |
| hash-set | retained | 10,000 | new_empty | 1 / calls | 1 | 733,521 | 646,246 | 733,521 | 646,246 |
| hash-set | retained | 10,000 | populate | 10,000 / entry | 20 | 290,448,674 | 288,725,758 | 29,044.87 | 28,872.58 |
| hash-set | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 691,677 | 605,903 | 691,677 | 605,903 |
| hash-set | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 265,973 | 180,199 | 265,973 | 180,199 |
| hash-set | retained | 10,000 | storage | 1 / calls | 1 | 95,495 | 10,052 | 95,495 | 10,052 |
| hash-set | retained | 10,000 | take_hit_single | 1 / calls | 1 | 701,626 | 615,852 | 701,626 | 615,852 |
| hash-set | retained | 10,000 | take_miss_single | 1 / calls | 1 | 265,841 | 180,067 | 265,841 | 180,067 |
| hash-set | retained | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,708,739 | 3,622,639 | 115,898.09 | 113,207.47 |
| hash-set | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 30,085,717 | 29,999,890 | 3,008.57 | 2,999.99 |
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
| hash-set | stable | 100 | all_false | 1 / calls | 1 | 195,536 | 109,373 | 195,536 | 109,373 |
| hash-set | stable | 100 | all_true | 1 / calls | 1 | 461,012 | 374,849 | 461,012 | 374,849 |
| hash-set | stable | 100 | any_false | 1 / calls | 1 | 461,054 | 374,891 | 461,054 | 374,891 |
| hash-set | stable | 100 | any_true | 1 / calls | 1 | 207,589 | 121,426 | 207,589 | 121,426 |
| hash-set | stable | 100 | clear_all_bounded | 100 / entries | 1 | 3,349,820 | 3,263,710 | 33,498.20 | 32,637.10 |
| hash-set | stable | 100 | clear_step32 | 32 / entries | 1 | 1,338,832 | 1,252,722 | 41,838.50 | 39,147.56 |
| hash-set | stable | 100 | contains_hit_batch32 | 32 / keys | 1 | 451,606 | 365,474 | 14,112.69 | 11,421.06 |
| hash-set | stable | 100 | contains_hit_single | 1 / calls | 1 | 188,778 | 102,615 | 188,778 | 102,615 |
| hash-set | stable | 100 | contains_miss_batch32 | 32 / keys | 1 | 407,641 | 321,509 | 12,738.78 | 10,047.16 |
| hash-set | stable | 100 | contains_miss_single | 1 / calls | 1 | 187,754 | 101,591 | 187,754 | 101,591 |
| hash-set | stable | 100 | extend_mixed32 | 32 / entries | 1 | 749,539 | 663,574 | 23,423.09 | 20,736.69 |
| hash-set | stable | 100 | find_hit | 1 / calls | 1 | 207,594 | 121,431 | 207,594 | 121,431 |
| hash-set | stable | 100 | find_miss | 1 / calls | 1 | 461,062 | 374,899 | 461,062 | 374,899 |
| hash-set | stable | 100 | fold_full | 100 / entries | 1 | 460,323 | 374,160 | 4,603.23 | 3,741.60 |
| hash-set | stable | 100 | for_each_full | 100 / entries | 1 | 461,206 | 375,043 | 4,612.06 | 3,750.43 |
| hash-set | stable | 100 | get_hit_single | 1 / calls | 1 | 189,265 | 103,102 | 189,265 | 103,102 |
| hash-set | stable | 100 | get_miss_single | 1 / calls | 1 | 187,768 | 101,605 | 187,768 | 101,605 |
| hash-set | stable | 100 | insert_existing_single | 1 / calls | 1 | 186,878 | 100,768 | 186,878 | 100,768 |
| hash-set | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 898,804 | 812,725 | 28,087.62 | 25,397.66 |
| hash-set | stable | 100 | insert_new_single | 1 / calls | 1 | 360,553 | 274,443 | 360,553 | 274,443 |
| hash-set | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 361,463 | 275,353 | 361,463 | 275,353 |
| hash-set | stable | 100 | is_empty | 1 / calls | 1 | 177,797 | 92,132 | 177,797 | 92,132 |
| hash-set | stable | 100 | iter_full | 100 / entries | 1 | 461,135 | 374,972 | 4,611.35 | 3,749.72 |
| hash-set | stable | 100 | iter_prefix32 | 32 / entries | 1 | 283,542 | 197,260 | 8,860.69 | 6,164.38 |
| hash-set | stable | 100 | len | 1 / calls | 1 | 177,806 | 92,141 | 177,806 | 92,141 |
| hash-set | stable | 100 | new_empty | 1 / calls | 1 | 401,490 | 313,993 | 401,490 | 313,993 |
| hash-set | stable | 100 | populate | 100 / entry | 1 | 2,096,606 | 2,010,168 | 20,966.06 | 20,101.68 |
| hash-set | stable | 100 | remove_hit_single | 1 / calls | 1 | 354,162 | 268,052 | 354,162 | 268,052 |
| hash-set | stable | 100 | remove_miss_single | 1 / calls | 1 | 185,806 | 99,696 | 185,806 | 99,696 |
| hash-set | stable | 100 | storage | 1 / calls | 1 | 176,438 | 90,773 | 176,438 | 90,773 |
| hash-set | stable | 100 | take_hit_single | 1 / calls | 1 | 362,788 | 276,678 | 362,788 | 276,678 |
| hash-set | stable | 100 | take_miss_single | 1 / calls | 1 | 185,674 | 99,564 | 185,674 | 99,564 |
| hash-set | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 749,429 | 663,464 | 23,419.66 | 20,733.25 |
| hash-set | stable | 100 | try_next_full | 100 / entries | 1 | 460,145 | 373,982 | 4,601.45 | 3,739.82 |
| hash-set | stable | 10,000 | all_false | 1 / calls | 1 | 451,031 | 364,982 | 451,031 | 364,982 |
| hash-set | stable | 10,000 | all_true | 1 / calls | 1 | 37,339,739 | 37,253,690 | 37,339,739 | 37,253,690 |
| hash-set | stable | 10,000 | any_false | 1 / calls | 1 | 37,349,681 | 37,263,632 | 37,349,681 | 37,263,632 |
| hash-set | stable | 10,000 | any_true | 1 / calls | 1 | 24,272,327 | 24,186,278 | 24,272,327 | 24,186,278 |
| hash-set | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 532,381,733 | 531,521,804 | 53,238.17 | 53,152.18 |
| hash-set | stable | 10,000 | clear_step32 | 32 / entries | 1 | 5,125,202 | 5,039,206 | 160,162.56 | 157,475.19 |
| hash-set | stable | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 987,752 | 901,724 | 30,867.25 | 28,178.88 |
| hash-set | stable | 10,000 | contains_hit_single | 1 / calls | 1 | 192,518 | 106,469 | 192,518 | 106,469 |
| hash-set | stable | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 855,650 | 769,622 | 26,739.06 | 24,050.69 |
| hash-set | stable | 10,000 | contains_miss_single | 1 / calls | 1 | 192,229 | 106,180 | 192,229 | 106,180 |
| hash-set | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,212,171 | 3,125,693 | 100,380.34 | 97,677.91 |
| hash-set | stable | 10,000 | find_hit | 1 / calls | 1 | 24,272,332 | 24,186,283 | 24,272,332 | 24,186,283 |
| hash-set | stable | 10,000 | find_miss | 1 / calls | 1 | 37,349,689 | 37,263,640 | 37,349,689 | 37,263,640 |
| hash-set | stable | 10,000 | fold_full | 10,000 / entries | 1 | 37,339,164 | 37,253,001 | 3,733.92 | 3,725.30 |
| hash-set | stable | 10,000 | for_each_full | 10,000 / entries | 1 | 37,419,247 | 37,333,084 | 3,741.92 | 3,733.31 |
| hash-set | stable | 10,000 | get_hit_single | 1 / calls | 1 | 193,005 | 106,956 | 193,005 | 106,956 |
| hash-set | stable | 10,000 | get_miss_single | 1 / calls | 1 | 192,243 | 106,194 | 192,243 | 106,194 |
| hash-set | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 190,634 | 104,638 | 190,634 | 104,638 |
| hash-set | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,322,630 | 4,236,266 | 135,082.19 | 132,383.31 |
| hash-set | stable | 10,000 | insert_new_single | 1 / calls | 1 | 604,584 | 518,588 | 604,584 | 518,588 |
| hash-set | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 605,098 | 519,102 | 605,098 | 519,102 |
| hash-set | stable | 10,000 | is_empty | 1 / calls | 1 | 177,917 | 92,252 | 177,917 | 92,252 |
| hash-set | stable | 10,000 | iter_full | 10,000 / entries | 1 | 37,488,476 | 37,402,313 | 3,748.85 | 3,740.23 |
| hash-set | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,835,984 | 1,749,966 | 57,374.50 | 54,686.44 |
| hash-set | stable | 10,000 | len | 1 / calls | 1 | 177,926 | 92,261 | 177,926 | 92,261 |
| hash-set | stable | 10,000 | new_empty | 1 / calls | 1 | 401,490 | 313,993 | 401,490 | 313,993 |
| hash-set | stable | 10,000 | populate | 10,000 / entry | 20 | 300,933,053 | 299,203,036 | 30,093.31 | 29,920.30 |
| hash-set | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 696,705 | 610,709 | 696,705 | 610,709 |
| hash-set | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 190,287 | 104,291 | 190,287 | 104,291 |
| hash-set | stable | 10,000 | storage | 1 / calls | 1 | 176,438 | 90,773 | 176,438 | 90,773 |
| hash-set | stable | 10,000 | take_hit_single | 1 / calls | 1 | 709,312 | 623,316 | 709,312 | 623,316 |
| hash-set | stable | 10,000 | take_miss_single | 1 / calls | 1 | 190,155 | 104,159 | 190,155 | 104,159 |
| hash-set | stable | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,203,783 | 3,117,450 | 100,118.22 | 97,420.31 |
| hash-set | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 37,388,486 | 37,302,323 | 3,738.85 | 3,730.23 |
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
| history-ring | retained | 100 | capacity | 1 / call | 1 | 96,876 | 11,433 | 96,876 | 11,433 |
| history-ring | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 172,742 | 87,299 | 5,398.19 | 2,728.09 |
| history-ring | retained | 100 | get_hit_single | 1 / entry | 1 | 98,867 | 13,424 | 98,867 | 13,424 |
| history-ring | retained | 100 | get_miss_single | 1 / entry | 1 | 97,163 | 11,720 | 97,163 | 11,720 |
| history-ring | retained | 100 | is_empty | 1 / call | 1 | 96,824 | 11,381 | 96,824 | 11,381 |
| history-ring | retained | 100 | iter_all_false | 51 / entry | 1 | 124,845 | 39,402 | 2,447.94 | 772.59 |
| history-ring | retained | 100 | iter_all_true | 100 / entry | 1 | 149,725 | 64,282 | 1,497.25 | 642.82 |
| history-ring | retained | 100 | iter_any_hit | 51 / entry | 1 | 124,838 | 39,395 | 2,447.80 | 772.45 |
| history-ring | retained | 100 | iter_any_miss | 100 / entry | 1 | 149,718 | 64,275 | 1,497.18 | 642.75 |
| history-ring | retained | 100 | iter_find_middle | 51 / entry | 1 | 124,860 | 39,417 | 2,448.24 | 772.88 |
| history-ring | retained | 100 | iter_find_miss | 100 / entry | 1 | 149,740 | 64,297 | 1,497.40 | 642.97 |
| history-ring | retained | 100 | iter_from_end | 1 / call | 1 | 97,805 | 12,362 | 97,805 | 12,362 |
| history-ring | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 114,433 | 28,990 | 3,576.03 | 905.94 |
| history-ring | retained | 100 | iter_full | 100 / entry | 1 | 147,922 | 62,479 | 1,479.22 | 624.79 |
| history-ring | retained | 100 | iter_prefix32 | 32 / entry | 1 | 113,767 | 28,324 | 3,555.22 | 885.12 |
| history-ring | retained | 100 | iter_read_page32 | 32 / entry | 1 | 103,943 | 18,500 | 3,248.22 | 578.12 |
| history-ring | retained | 100 | iter_remaining | 1 / call | 1 | 98,706 | 13,263 | 98,706 | 13,263 |
| history-ring | retained | 100 | iter_size_hint | 1 / call | 1 | 98,421 | 12,978 | 98,421 | 12,978 |
| history-ring | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 147,705 | 62,262 | 1,477.05 | 622.62 |
| history-ring | retained | 100 | iter_try_next32 | 32 / entry | 1 | 113,852 | 28,409 | 3,557.88 | 887.78 |
| history-ring | retained | 100 | len | 1 / call | 1 | 96,831 | 11,388 | 96,831 | 11,388 |
| history-ring | retained | 100 | next_sequence | 1 / call | 1 | 96,943 | 11,500 | 96,943 | 11,500 |
| history-ring | retained | 100 | oldest_sequence | 1 / call | 1 | 96,952 | 11,509 | 96,952 | 11,509 |
| history-ring | retained | 100 | populate | 100 / entry | 1 | 589,953 | 504,553 | 5,899.53 | 5,045.53 |
| history-ring | retained | 100 | push_overwrite_batch32 | 32 / entry | 1 | 325,571 | 240,043 | 10,174.09 | 7,501.34 |
| history-ring | retained | 100 | push_overwrite_single | 1 / entry | 1 | 178,957 | 93,429 | 178,957 | 93,429 |
| history-ring | retained | 100 | read_page_end | 1 / call | 1 | 98,174 | 12,731 | 98,174 | 12,731 |
| history-ring | retained | 100 | read_page_middle32 | 32 / entry | 1 | 104,117 | 18,674 | 3,253.66 | 583.56 |
| history-ring | retained | 100 | read_page_tail32 | 8 / entry | 1 | 100,680 | 15,237 | 12,585 | 1,904.62 |
| history-ring | retained | 10,000 | capacity | 1 / call | 1 | 96,996 | 11,553 | 96,996 | 11,553 |
| history-ring | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 348,858 | 263,415 | 10,901.81 | 8,231.72 |
| history-ring | retained | 10,000 | get_hit_single | 1 / entry | 1 | 179,229 | 93,786 | 179,229 | 93,786 |
| history-ring | retained | 10,000 | get_miss_single | 1 / entry | 1 | 97,163 | 11,720 | 97,163 | 11,720 |
| history-ring | retained | 10,000 | is_empty | 1 / call | 1 | 96,944 | 11,501 | 96,944 | 11,501 |
| history-ring | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 2,739,267 | 2,653,824 | 547.74 | 530.66 |
| history-ring | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 5,378,987 | 5,293,544 | 537.90 | 529.35 |
| history-ring | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 2,739,260 | 2,653,817 | 547.74 | 530.66 |
| history-ring | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 5,378,980 | 5,293,537 | 537.90 | 529.35 |
| history-ring | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 2,739,282 | 2,653,839 | 547.75 | 530.66 |
| history-ring | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 5,379,002 | 5,293,559 | 537.90 | 529.36 |
| history-ring | retained | 10,000 | iter_from_end | 1 / call | 1 | 97,805 | 12,362 | 97,805 | 12,362 |
| history-ring | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 194,795 | 109,352 | 6,087.34 | 3,417.25 |
| history-ring | retained | 10,000 | iter_full | 10,000 / entry | 1 | 5,288,084 | 5,202,641 | 528.81 | 520.26 |
| history-ring | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 113,767 | 28,324 | 3,555.22 | 885.12 |
| history-ring | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 184,218 | 98,775 | 5,756.81 | 3,086.72 |
| history-ring | retained | 10,000 | iter_remaining | 1 / call | 1 | 179,068 | 93,625 | 179,068 | 93,625 |
| history-ring | retained | 10,000 | iter_size_hint | 1 / call | 1 | 178,783 | 93,340 | 178,783 | 93,340 |
| history-ring | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 5,178,967 | 5,093,524 | 517.90 | 509.35 |
| history-ring | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 194,214 | 108,771 | 6,069.19 | 3,399.09 |
| history-ring | retained | 10,000 | len | 1 / call | 1 | 96,951 | 11,508 | 96,951 | 11,508 |
| history-ring | retained | 10,000 | next_sequence | 1 / call | 1 | 96,943 | 11,500 | 96,943 | 11,500 |
| history-ring | retained | 10,000 | oldest_sequence | 1 / call | 1 | 96,952 | 11,509 | 96,952 | 11,509 |
| history-ring | retained | 10,000 | populate | 10,000 / entry | 20 | 45,568,015 | 43,860,137 | 4,556.80 | 4,386.01 |
| history-ring | retained | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 489,839 | 404,311 | 15,307.47 | 12,634.72 |
| history-ring | retained | 10,000 | push_overwrite_single | 1 / entry | 1 | 348,760 | 263,232 | 348,760 | 263,232 |
| history-ring | retained | 10,000 | read_page_end | 1 / call | 1 | 98,174 | 12,731 | 98,174 | 12,731 |
| history-ring | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 184,392 | 98,949 | 5,762.25 | 3,092.16 |
| history-ring | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 180,680 | 95,237 | 22,585 | 11,904.62 |
| history-ring | retained | 100,000 | capacity | 1 / call | 1 | 96,996 | 11,553 | 96,996 | 11,553 |
| history-ring | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,399,718 | 1,314,275 | 43,741.19 | 41,071.09 |
| history-ring | retained | 100,000 | get_hit_single | 1 / entry | 1 | 259,591 | 174,148 | 259,591 | 174,148 |
| history-ring | retained | 100,000 | get_miss_single | 1 / entry | 1 | 97,163 | 11,720 | 97,163 | 11,720 |
| history-ring | retained | 100,000 | is_empty | 1 / call | 1 | 96,944 | 11,501 | 96,944 | 11,501 |
| history-ring | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,262,393 | 26,176,950 | 525.24 | 523.53 |
| history-ring | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,504,821 | 52,419,378 | 525.05 | 524.19 |
| history-ring | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,262,386 | 26,176,943 | 525.24 | 523.53 |
| history-ring | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,504,814 | 52,419,371 | 525.05 | 524.19 |
| history-ring | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,262,408 | 26,176,965 | 525.24 | 523.53 |
| history-ring | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,504,836 | 52,419,393 | 525.05 | 524.19 |
| history-ring | retained | 100,000 | iter_from_end | 1 / call | 1 | 97,805 | 12,362 | 97,805 | 12,362 |
| history-ring | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 275,157 | 189,714 | 8,598.66 | 5,928.56 |
| history-ring | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,603,918 | 51,518,475 | 516.04 | 515.18 |
| history-ring | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 113,767 | 28,324 | 3,555.22 | 885.12 |
| history-ring | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 264,139 | 178,696 | 8,254.34 | 5,584.25 |
| history-ring | retained | 100,000 | iter_remaining | 1 / call | 1 | 259,430 | 173,987 | 259,430 | 173,987 |
| history-ring | retained | 100,000 | iter_size_hint | 1 / call | 1 | 259,145 | 173,702 | 259,145 | 173,702 |
| history-ring | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,504,801 | 50,419,358 | 505.05 | 504.19 |
| history-ring | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 274,576 | 189,133 | 8,580.50 | 5,910.41 |
| history-ring | retained | 100,000 | len | 1 / call | 1 | 96,951 | 11,508 | 96,951 | 11,508 |
| history-ring | retained | 100,000 | next_sequence | 1 / call | 1 | 96,943 | 11,500 | 96,943 | 11,500 |
| history-ring | retained | 100,000 | oldest_sequence | 1 / call | 1 | 96,952 | 11,509 | 96,952 | 11,509 |
| history-ring | retained | 100,000 | populate | 100,000 / entry | 196 | 485,760,703 | 469,023,833 | 4,857.61 | 4,690.24 |
| history-ring | retained | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 650,661 | 565,133 | 20,333.16 | 17,660.41 |
| history-ring | retained | 100,000 | push_overwrite_single | 1 / entry | 1 | 338,957 | 253,429 | 338,957 | 253,429 |
| history-ring | retained | 100,000 | read_page_end | 1 / call | 1 | 98,174 | 12,731 | 98,174 | 12,731 |
| history-ring | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 264,313 | 178,870 | 8,259.78 | 5,589.69 |
| history-ring | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 180,680 | 95,237 | 22,585 | 11,904.62 |
| history-ring | stable | 100 | capacity | 1 / call | 1 | 177,819 | 92,154 | 177,819 | 92,154 |
| history-ring | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 252,481 | 166,816 | 7,890.03 | 5,213 |
| history-ring | stable | 100 | get_hit_single | 1 / entry | 1 | 179,738 | 94,073 | 179,738 | 94,073 |
| history-ring | stable | 100 | get_miss_single | 1 / entry | 1 | 178,106 | 92,441 | 178,106 | 92,441 |
| history-ring | stable | 100 | is_empty | 1 / call | 1 | 177,767 | 92,102 | 177,767 | 92,102 |
| history-ring | stable | 100 | iter_all_false | 51 / entry | 1 | 210,828 | 125,163 | 4,133.88 | 2,454.18 |
| history-ring | stable | 100 | iter_all_true | 100 / entry | 1 | 240,716 | 155,051 | 2,407.16 | 1,550.51 |
| history-ring | stable | 100 | iter_any_hit | 51 / entry | 1 | 210,821 | 125,156 | 4,133.75 | 2,454.04 |
| history-ring | stable | 100 | iter_any_miss | 100 / entry | 1 | 240,709 | 155,044 | 2,407.09 | 1,550.44 |
| history-ring | stable | 100 | iter_find_middle | 51 / entry | 1 | 210,843 | 125,178 | 4,134.18 | 2,454.47 |
| history-ring | stable | 100 | iter_find_miss | 100 / entry | 1 | 240,731 | 155,066 | 2,407.31 | 1,550.66 |
| history-ring | stable | 100 | iter_from_end | 1 / call | 1 | 178,660 | 92,995 | 178,660 | 92,995 |
| history-ring | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 198,440 | 112,775 | 6,201.25 | 3,524.22 |
| history-ring | stable | 100 | iter_full | 100 / entry | 1 | 238,913 | 153,248 | 2,389.13 | 1,532.48 |
| history-ring | stable | 100 | iter_prefix32 | 32 / entry | 1 | 197,862 | 112,197 | 6,183.19 | 3,506.16 |
| history-ring | stable | 100 | iter_read_page32 | 32 / entry | 1 | 186,445 | 100,672 | 5,826.41 | 3,146 |
| history-ring | stable | 100 | iter_remaining | 1 / call | 1 | 179,473 | 93,808 | 179,473 | 93,808 |
| history-ring | stable | 100 | iter_size_hint | 1 / call | 1 | 179,308 | 93,634 | 179,308 | 93,634 |
| history-ring | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 238,696 | 153,031 | 2,386.96 | 1,530.31 |
| history-ring | stable | 100 | iter_try_next32 | 32 / entry | 1 | 197,859 | 112,194 | 6,183.09 | 3,506.06 |
| history-ring | stable | 100 | len | 1 / call | 1 | 177,774 | 92,109 | 177,774 | 92,109 |
| history-ring | stable | 100 | next_sequence | 1 / call | 1 | 177,886 | 92,221 | 177,886 | 92,221 |
| history-ring | stable | 100 | oldest_sequence | 1 / call | 1 | 177,895 | 92,230 | 177,895 | 92,230 |
| history-ring | stable | 100 | populate | 100 / entry | 1 | 725,029 | 639,407 | 7,250.29 | 6,394.07 |
| history-ring | stable | 100 | push_overwrite_batch32 | 32 / entry | 1 | 475,837 | 390,087 | 14,869.91 | 12,190.22 |
| history-ring | stable | 100 | push_overwrite_single | 1 / entry | 1 | 339,626 | 253,876 | 339,626 | 253,876 |
| history-ring | stable | 100 | read_page_end | 1 / call | 1 | 179,029 | 93,364 | 179,029 | 93,364 |
| history-ring | stable | 100 | read_page_middle32 | 32 / entry | 1 | 186,619 | 100,846 | 5,831.84 | 3,151.44 |
| history-ring | stable | 100 | read_page_tail32 | 8 / entry | 1 | 183,125 | 97,346 | 22,890.62 | 12,168.25 |
| history-ring | stable | 10,000 | capacity | 1 / call | 1 | 177,939 | 92,274 | 177,939 | 92,274 |
| history-ring | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 345,033 | 259,368 | 10,782.28 | 8,105.25 |
| history-ring | stable | 10,000 | get_hit_single | 1 / entry | 1 | 180,012 | 94,347 | 180,012 | 94,347 |
| history-ring | stable | 10,000 | get_miss_single | 1 / entry | 1 | 178,106 | 92,441 | 178,106 | 92,441 |
| history-ring | stable | 10,000 | is_empty | 1 / call | 1 | 177,887 | 92,222 | 177,887 | 92,222 |
| history-ring | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,326,498 | 3,240,833 | 665.17 | 648.04 |
| history-ring | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,392,386 | 6,306,721 | 639.24 | 630.67 |
| history-ring | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,326,491 | 3,240,826 | 665.17 | 648.04 |
| history-ring | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,392,379 | 6,306,714 | 639.24 | 630.67 |
| history-ring | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,326,513 | 3,240,848 | 665.17 | 648.04 |
| history-ring | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,392,401 | 6,306,736 | 639.24 | 630.67 |
| history-ring | stable | 10,000 | iter_from_end | 1 / call | 1 | 178,660 | 92,995 | 178,660 | 92,995 |
| history-ring | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 278,714 | 193,049 | 8,709.81 | 6,032.78 |
| history-ring | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,301,483 | 6,215,818 | 630.15 | 621.58 |
| history-ring | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 197,862 | 112,197 | 6,183.19 | 3,506.16 |
| history-ring | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 268,250 | 182,471 | 8,382.81 | 5,702.22 |
| history-ring | stable | 10,000 | iter_remaining | 1 / call | 1 | 179,747 | 94,082 | 179,747 | 94,082 |
| history-ring | stable | 10,000 | iter_size_hint | 1 / call | 1 | 179,582 | 93,908 | 179,582 | 93,908 |
| history-ring | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,192,366 | 6,106,701 | 619.24 | 610.67 |
| history-ring | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 278,133 | 192,468 | 8,691.66 | 6,014.62 |
| history-ring | stable | 10,000 | len | 1 / call | 1 | 177,894 | 92,229 | 177,894 | 92,229 |
| history-ring | stable | 10,000 | next_sequence | 1 / call | 1 | 177,886 | 92,221 | 177,886 | 92,221 |
| history-ring | stable | 10,000 | oldest_sequence | 1 / call | 1 | 177,895 | 92,230 | 177,895 | 92,230 |
| history-ring | stable | 10,000 | populate | 10,000 / entry | 20 | 45,669,990 | 43,957,672 | 4,567.00 | 4,395.77 |
| history-ring | stable | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 639,473 | 553,723 | 19,983.53 | 17,303.84 |
| history-ring | stable | 10,000 | push_overwrite_single | 1 / entry | 1 | 508,324 | 422,574 | 508,324 | 422,574 |
| history-ring | stable | 10,000 | read_page_end | 1 / call | 1 | 179,029 | 93,364 | 179,029 | 93,364 |
| history-ring | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 268,424 | 182,645 | 8,388.25 | 5,707.66 |
| history-ring | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 183,011 | 97,346 | 22,876.38 | 12,168.25 |
| history-ring | stable | 100,000 | capacity | 1 / call | 1 | 177,939 | 92,274 | 177,939 | 92,274 |
| history-ring | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 913,253 | 827,588 | 28,539.16 | 25,862.12 |
| history-ring | stable | 100,000 | get_hit_single | 1 / entry | 1 | 260,286 | 174,621 | 260,286 | 174,621 |
| history-ring | stable | 100,000 | get_miss_single | 1 / entry | 1 | 178,106 | 92,441 | 178,106 | 92,441 |
| history-ring | stable | 100,000 | is_empty | 1 / call | 1 | 177,887 | 92,222 | 177,887 | 92,222 |
| history-ring | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,405,808 | 31,320,143 | 628.10 | 626.39 |
| history-ring | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,630,676 | 62,545,011 | 626.31 | 625.45 |
| history-ring | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,405,801 | 31,320,136 | 628.10 | 626.39 |
| history-ring | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,630,669 | 62,545,004 | 626.31 | 625.45 |
| history-ring | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,405,823 | 31,320,158 | 628.10 | 626.39 |
| history-ring | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,630,691 | 62,545,026 | 626.31 | 625.45 |
| history-ring | stable | 100,000 | iter_from_end | 1 / call | 1 | 178,660 | 92,995 | 178,660 | 92,995 |
| history-ring | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 278,988 | 193,323 | 8,718.38 | 6,041.34 |
| history-ring | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,729,773 | 61,644,108 | 617.30 | 616.44 |
| history-ring | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 197,862 | 112,197 | 6,183.19 | 3,506.16 |
| history-ring | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 266,616 | 180,837 | 8,331.75 | 5,651.16 |
| history-ring | stable | 100,000 | iter_remaining | 1 / call | 1 | 260,021 | 174,356 | 260,021 | 174,356 |
| history-ring | stable | 100,000 | iter_size_hint | 1 / call | 1 | 259,856 | 174,182 | 259,856 | 174,182 |
| history-ring | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,630,656 | 60,544,991 | 606.31 | 605.45 |
| history-ring | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 278,407 | 192,742 | 8,700.22 | 6,023.19 |
| history-ring | stable | 100,000 | len | 1 / call | 1 | 177,894 | 92,229 | 177,894 | 92,229 |
| history-ring | stable | 100,000 | next_sequence | 1 / call | 1 | 177,886 | 92,221 | 177,886 | 92,221 |
| history-ring | stable | 100,000 | oldest_sequence | 1 / call | 1 | 177,895 | 92,230 | 177,895 | 92,230 |
| history-ring | stable | 100,000 | populate | 100,000 / entry | 196 | 494,816,710 | 478,036,328 | 4,948.17 | 4,780.36 |
| history-ring | stable | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 720,119 | 634,369 | 22,503.72 | 19,824.03 |
| history-ring | stable | 100,000 | push_overwrite_single | 1 / entry | 1 | 499,626 | 413,876 | 499,626 | 413,876 |
| history-ring | stable | 100,000 | read_page_end | 1 / call | 1 | 179,029 | 93,364 | 179,029 | 93,364 |
| history-ring | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 266,790 | 181,011 | 8,337.19 | 5,656.59 |
| history-ring | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 183,011 | 97,346 | 22,876.38 | 12,168.25 |
| map | retained | 100 | all_false_first | 1 / entries | 1 | 116,451 | 30,624 | 116,451 | 30,624 |
| map | retained | 100 | all_true_full | 100 / entries | 1 | 190,969 | 105,142 | 1,909.69 | 1,051.42 |
| map | retained | 100 | any_first | 1 / entries | 1 | 116,480 | 30,653 | 116,480 | 30,653 |
| map | retained | 100 | any_miss_full | 100 / entries | 1 | 191,890 | 106,063 | 1,918.90 | 1,060.63 |
| map | retained | 100 | clear_all_bounded1024 | 100 / entries | 1 | 2,357,822 | 2,272,048 | 23,578.22 | 22,720.48 |
| map | retained | 100 | clear_budget32 | 32 / entries | 1 | 662,887 | 577,113 | 20,715.22 | 18,034.78 |
| map | retained | 100 | collect_seek75_page32 | 25 / entries | 1 | 142,347 | 56,520 | 5,693.88 | 2,260.80 |
| map | retained | 100 | contains_key_hit | 1 / entries | 1 | 102,180 | 16,353 | 102,180 | 16,353 |
| map | retained | 100 | contains_key_miss | 1 / entries | 1 | 105,231 | 19,404 | 105,231 | 19,404 |
| map | retained | 100 | copied | 100 / entries | 1 | 4,921,135 | 4,833,462 | 49,211.35 | 48,334.62 |
| map | retained | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 4,866,442 | 4,780,668 | 48,664.42 | 47,806.68 |
| map | retained | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 126,511 | 40,684 | 5,060.44 | 1,627.36 |
| map | retained | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 136,230 | 50,403 | 5,449.20 | 2,016.12 |
| map | retained | 100 | edit_hit_single | 1 / entries | 1 | 212,211 | 126,437 | 212,211 | 126,437 |
| map | retained | 100 | edit_miss_single | 1 / entries | 1 | 115,181 | 29,407 | 115,181 | 29,407 |
| map | retained | 100 | extend_existing32 | 32 / entries | 1 | 1,364,103 | 1,278,329 | 42,628.22 | 39,947.78 |
| map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,372,388 | 1,286,614 | 42,887.12 | 40,206.69 |
| map | retained | 100 | extend_new32 | 32 / entries | 1 | 1,679,541 | 1,593,767 | 52,485.66 | 49,805.22 |
| map | retained | 100 | filter_map_half | 100 / entries | 1 | 2,583,451 | 2,495,778 | 25,834.51 | 24,957.78 |
| map | retained | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,529,715 | 2,443,941 | 25,297.15 | 24,439.41 |
| map | retained | 100 | find_first | 1 / entries | 1 | 116,470 | 30,643 | 116,470 | 30,643 |
| map | retained | 100 | find_last | 100 / entries | 1 | 191,626 | 105,799 | 1,916.26 | 1,057.99 |
| map | retained | 100 | find_middle | 51 / entries | 1 | 151,539 | 65,712 | 2,971.35 | 1,288.47 |
| map | retained | 100 | find_miss_full | 100 / entries | 1 | 191,773 | 105,946 | 1,917.73 | 1,059.46 |
| map | retained | 100 | first | 1 / calls | 1 | 116,970 | 31,143 | 116,970 | 31,143 |
| map | retained | 100 | fold | 100 / entries | 1 | 199,797 | 113,970 | 1,997.97 | 1,139.70 |
| map | retained | 100 | for_each | 100 / entries | 1 | 191,957 | 106,130 | 1,919.57 | 1,061.30 |
| map | retained | 100 | from_iter | 100 / entries | 1 | 4,754,553 | 4,666,893 | 47,545.53 | 46,668.93 |
| map | retained | 100 | get_hit_batch32 | 32 / entries | 1 | 335,295 | 249,468 | 10,477.97 | 7,795.88 |
| map | retained | 100 | get_hit_single | 1 / entries | 1 | 102,638 | 16,811 | 102,638 | 16,811 |
| map | retained | 100 | get_key_value_hit | 1 / entries | 1 | 102,498 | 16,671 | 102,498 | 16,671 |
| map | retained | 100 | get_key_value_miss | 1 / entries | 1 | 105,173 | 19,346 | 105,173 | 19,346 |
| map | retained | 100 | get_miss_single | 1 / entries | 1 | 105,296 | 19,469 | 105,296 | 19,469 |
| map | retained | 100 | insert_existing_single | 1 / entries | 1 | 207,834 | 122,060 | 207,834 | 122,060 |
| map | retained | 100 | insert_new_single | 1 / entries | 1 | 211,374 | 125,600 | 211,374 | 125,600 |
| map | retained | 100 | is_empty | 1 / calls | 1 | 97,029 | 11,586 | 97,029 | 11,586 |
| map | retained | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 136,397 | 50,570 | 5,455.88 | 2,022.80 |
| map | retained | 100 | iter_full | 100 / entries | 1 | 193,715 | 107,888 | 1,937.15 | 1,078.88 |
| map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 136,469 | 50,642 | 4,264.66 | 1,582.56 |
| map | retained | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 142,258 | 56,431 | 4,445.56 | 1,763.47 |
| map | retained | 100 | iter_rev_full | 100 / entries | 1 | 203,408 | 117,581 | 2,034.08 | 1,175.81 |
| map | retained | 100 | iter_rev_prefix32 | 32 / entries | 1 | 146,440 | 60,613 | 4,576.25 | 1,894.16 |
| map | retained | 100 | keys_full | 100 / entries | 1 | 160,962 | 75,135 | 1,609.62 | 751.35 |
| map | retained | 100 | keys_prefix32 | 32 / entries | 1 | 124,572 | 38,745 | 3,892.88 | 1,210.78 |
| map | retained | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 132,951 | 47,124 | 5,318.04 | 1,884.96 |
| map | retained | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 127,596 | 41,769 | 5,103.84 | 1,670.76 |
| map | retained | 100 | keys_rev_full | 100 / entries | 1 | 168,836 | 83,009 | 1,688.36 | 830.09 |
| map | retained | 100 | keys_rev_prefix32 | 32 / entries | 1 | 132,806 | 46,979 | 4,150.19 | 1,468.09 |
| map | retained | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 127,540 | 41,713 | 5,101.60 | 1,668.52 |
| map | retained | 100 | last | 1 / calls | 1 | 119,310 | 33,483 | 119,310 | 33,483 |
| map | retained | 100 | len | 1 / calls | 1 | 97,027 | 11,584 | 97,027 | 11,584 |
| map | retained | 100 | new | 1 / calls | 1 | 244,865 | 157,603 | 244,865 | 157,603 |
| map | retained | 100 | pop_first | 1 / entries | 1 | 217,816 | 132,042 | 217,816 | 132,042 |
| map | retained | 100 | pop_last | 1 / entries | 1 | 210,710 | 124,936 | 210,710 | 124,936 |
| map | retained | 100 | populate | 100 / entry | 1 | 4,748,896 | 4,663,450 | 47,488.96 | 46,634.50 |
| map | retained | 100 | put_existing_single | 1 / entries | 1 | 207,144 | 121,370 | 207,144 | 121,370 |
| map | retained | 100 | put_new_single | 1 / entries | 1 | 210,684 | 124,910 | 210,684 | 124,910 |
| map | retained | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 147,311 | 61,484 | 5,892.44 | 2,459.36 |
| map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 141,226 | 55,399 | 5,649.04 | 2,215.96 |
| map | retained | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 133,203 | 47,376 | 5,328.12 | 1,895.04 |
| map | retained | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 127,366 | 41,539 | 5,094.64 | 1,661.56 |
| map | retained | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 146,109 | 60,282 | 5,844.36 | 2,411.28 |
| map | retained | 100 | read_page_seek75_page32 | 25 / entries | 1 | 140,267 | 54,440 | 5,610.68 | 2,177.60 |
| map | retained | 100 | remove_hit_single | 1 / entries | 1 | 291,027 | 205,253 | 291,027 | 205,253 |
| map | retained | 100 | remove_miss_single | 1 / entries | 1 | 115,178 | 29,404 | 115,178 | 29,404 |
| map | retained | 100 | replace_hit_single | 1 / entries | 1 | 212,164 | 126,390 | 212,164 | 126,390 |
| map | retained | 100 | replace_miss_single | 1 / entries | 1 | 115,126 | 29,352 | 115,126 | 29,352 |
| map | retained | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,195,143 | 4,109,369 | 41,951.43 | 41,093.69 |
| map | retained | 100 | retain_budget32 | 32 / entries | 1 | 974,287 | 888,513 | 30,446.47 | 27,766.03 |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 129,907 | 44,080 | 4,059.59 | 1,377.50 |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 142,034 | 56,207 | 4,438.56 | 1,756.47 |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 129,421 | 43,594 | 4,044.41 | 1,362.31 |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 129,411 | 43,584 | 4,044.09 | 1,362 |
| map | retained | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 141,136 | 55,309 | 4,410.50 | 1,728.41 |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 141,003 | 55,176 | 4,406.34 | 1,724.25 |
| map | retained | 100 | storage | 1 / calls | 1 | 95,542 | 10,099 | 95,542 | 10,099 |
| map | retained | 100 | swap_existing_single | 1 / entries | 1 | 208,264 | 122,490 | 208,264 | 122,490 |
| map | retained | 100 | swap_new_single | 1 / entries | 1 | 211,405 | 125,631 | 211,405 | 125,631 |
| map | retained | 100 | take_entry_hit_single | 1 / entries | 1 | 291,632 | 205,858 | 291,632 | 205,858 |
| map | retained | 100 | take_entry_miss_single | 1 / entries | 1 | 115,148 | 29,374 | 115,148 | 29,374 |
| map | retained | 100 | take_hit_single | 1 / entries | 1 | 291,416 | 205,642 | 291,416 | 205,642 |
| map | retained | 100 | take_miss_single | 1 / entries | 1 | 115,161 | 29,387 | 115,161 | 29,387 |
| map | retained | 100 | try_extend_new32 | 32 / entries | 1 | 1,679,325 | 1,593,551 | 52,478.91 | 49,798.47 |
| map | retained | 100 | try_fold_full | 100 / entries | 1 | 291,863 | 206,036 | 2,918.63 | 2,060.36 |
| map | retained | 100 | try_fold_prefix32 | 32 / entries | 1 | 168,113 | 82,286 | 5,253.53 | 2,571.44 |
| map | retained | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 126,032 | 40,205 | 5,041.28 | 1,608.20 |
| map | retained | 100 | try_next_seek75_page32 | 25 / entries | 1 | 135,904 | 50,077 | 5,436.16 | 2,003.08 |
| map | retained | 100 | upsert_existing_single | 1 / entries | 1 | 212,215 | 126,441 | 212,215 | 126,441 |
| map | retained | 100 | upsert_new_single | 1 / entries | 1 | 229,946 | 144,172 | 229,946 | 144,172 |
| map | retained | 100 | values_full | 100 / entries | 1 | 192,781 | 106,954 | 1,927.81 | 1,069.54 |
| map | retained | 100 | values_prefix32 | 32 / entries | 1 | 135,875 | 50,048 | 4,246.09 | 1,564 |
| map | retained | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 135,757 | 49,930 | 5,430.28 | 1,997.20 |
| map | retained | 10,000 | all_false_first | 1 / entries | 1 | 195,792 | 109,965 | 195,792 | 109,965 |
| map | retained | 10,000 | all_true_full | 10,000 / entries | 1 | 9,721,084 | 9,635,257 | 972.11 | 963.53 |
| map | retained | 10,000 | any_first | 1 / entries | 1 | 195,821 | 109,994 | 195,821 | 109,994 |
| map | retained | 10,000 | any_miss_full | 10,000 / entries | 1 | 9,811,105 | 9,725,278 | 981.11 | 972.53 |
| map | retained | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 414,260,678 | 413,402,938 | 41,426.07 | 41,340.29 |
| map | retained | 10,000 | clear_budget32 | 32 / entries | 1 | 2,947,495 | 2,861,721 | 92,109.22 | 89,428.78 |
| map | retained | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 634,587 | 548,760 | 19,830.84 | 17,148.75 |
| map | retained | 10,000 | contains_key_hit | 1 / entries | 1 | 346,814 | 260,987 | 346,814 | 260,987 |
| map | retained | 10,000 | contains_key_miss | 1 / entries | 1 | 344,361 | 258,534 | 344,361 | 258,534 |
| map | retained | 10,000 | copied | 10,000 / entries | 1 | 499,752,136 | 499,664,469 | 49,975.21 | 49,966.45 |
| map | retained | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 518,161,326 | 517,303,586 | 51,816.13 | 51,730.36 |
| map | retained | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 455,246 | 369,419 | 14,226.44 | 11,544.34 |
| map | retained | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 628,323 | 542,496 | 19,635.09 | 16,953 |
| map | retained | 10,000 | edit_hit_single | 1 / entries | 1 | 693,432 | 607,658 | 693,432 | 607,658 |
| map | retained | 10,000 | edit_miss_single | 1 / entries | 1 | 359,075 | 273,301 | 359,075 | 273,301 |
| map | retained | 10,000 | extend_existing32 | 32 / entries | 1 | 3,434,819 | 3,349,045 | 107,338.09 | 104,657.66 |
| map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 2,151,341 | 2,065,567 | 67,229.41 | 64,548.97 |
| map | retained | 10,000 | extend_new32 | 32 / entries | 1 | 2,314,166 | 2,228,392 | 72,317.69 | 69,637.25 |
| map | retained | 10,000 | filter_map_half | 10,000 / entries | 1 | 252,593,470 | 252,505,803 | 25,259.35 | 25,250.58 |
| map | retained | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 266,237,831 | 265,380,091 | 26,623.78 | 26,538.01 |
| map | retained | 10,000 | find_first | 1 / entries | 1 | 195,811 | 109,984 | 195,811 | 109,984 |
| map | retained | 10,000 | find_last | 10,000 / entries | 1 | 9,800,941 | 9,715,114 | 980.09 | 971.51 |
| map | retained | 10,000 | find_middle | 5,001 / entries | 1 | 5,439,451 | 5,353,624 | 1,087.67 | 1,070.51 |
| map | retained | 10,000 | find_miss_full | 10,000 / entries | 1 | 9,801,088 | 9,715,261 | 980.11 | 971.53 |
| map | retained | 10,000 | first | 1 / calls | 1 | 196,311 | 110,484 | 196,311 | 110,484 |
| map | retained | 10,000 | fold | 10,000 / entries | 1 | 10,620,903 | 10,535,076 | 1,062.09 | 1,053.51 |
| map | retained | 10,000 | for_each | 10,000 / entries | 1 | 9,890,363 | 9,804,536 | 989.04 | 980.45 |
| map | retained | 10,000 | from_iter | 10,000 / entries | 1 | 499,992,902 | 499,905,198 | 49,999.29 | 49,990.52 |
| map | retained | 10,000 | get_hit_batch32 | 32 / entries | 1 | 1,343,366 | 1,257,684 | 41,980.19 | 39,302.62 |
| map | retained | 10,000 | get_hit_single | 1 / entries | 1 | 427,263 | 341,436 | 427,263 | 341,436 |
| map | retained | 10,000 | get_key_value_hit | 1 / entries | 1 | 427,129 | 341,302 | 427,129 | 341,302 |
| map | retained | 10,000 | get_key_value_miss | 1 / entries | 1 | 344,300 | 258,473 | 344,300 | 258,473 |
| map | retained | 10,000 | get_miss_single | 1 / entries | 1 | 344,417 | 258,590 | 344,417 | 258,590 |
| map | retained | 10,000 | insert_existing_single | 1 / entries | 1 | 691,284 | 605,510 | 691,284 | 605,510 |
| map | retained | 10,000 | insert_new_single | 1 / entries | 1 | 698,123 | 612,349 | 698,123 | 612,349 |
| map | retained | 10,000 | is_empty | 1 / calls | 1 | 97,038 | 11,595 | 97,038 | 11,595 |
| map | retained | 10,000 | iter_from_seek75_page32 | 32 / entries | 1 | 628,546 | 542,719 | 19,642.06 | 16,959.97 |
| map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 10,010,921 | 9,925,094 | 1,001.09 | 992.51 |
| map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 305,580 | 219,753 | 9,549.38 | 6,867.28 |
| map | retained | 10,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 573,752 | 487,925 | 17,929.75 | 15,247.66 |
| map | retained | 10,000 | iter_rev_full | 10,000 / entries | 1 | 10,395,212 | 10,309,385 | 1,039.52 | 1,030.94 |
| map | retained | 10,000 | iter_rev_prefix32 | 32 / entries | 1 | 570,530 | 484,703 | 17,829.06 | 15,146.97 |
| map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 6,923,211 | 6,837,384 | 692.32 | 683.74 |
| map | retained | 10,000 | keys_prefix32 | 32 / entries | 1 | 292,391 | 206,564 | 9,137.22 | 6,455.12 |
| map | retained | 10,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 486,835 | 401,008 | 15,213.59 | 12,531.50 |
| map | retained | 10,000 | keys_range_seek75_page32 | 32 / entries | 1 | 456,466 | 370,639 | 14,264.56 | 11,582.47 |
| map | retained | 10,000 | keys_rev_full | 10,000 / entries | 1 | 7,203,193 | 7,117,366 | 720.32 | 711.74 |
| map | retained | 10,000 | keys_rev_prefix32 | 32 / entries | 1 | 397,861 | 312,034 | 12,433.16 | 9,751.06 |
| map | retained | 10,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 456,592 | 370,765 | 14,268.50 | 11,586.41 |
| map | retained | 10,000 | last | 1 / calls | 1 | 364,378 | 278,551 | 364,378 | 278,551 |
| map | retained | 10,000 | len | 1 / calls | 1 | 97,036 | 11,593 | 97,036 | 11,593 |
| map | retained | 10,000 | new | 1 / calls | 1 | 244,920 | 157,614 | 244,920 | 157,614 |
| map | retained | 10,000 | pop_first | 1 / entries | 1 | 295,131 | 209,357 | 295,131 | 209,357 |
| map | retained | 10,000 | pop_last | 1 / entries | 1 | 533,323 | 447,549 | 533,323 | 447,549 |
| map | retained | 10,000 | populate | 10,000 / entry | 20 | 527,605,459 | 525,865,722 | 52,760.55 | 52,586.57 |
| map | retained | 10,000 | put_existing_single | 1 / entries | 1 | 690,594 | 604,820 | 690,594 | 604,820 |
| map | retained | 10,000 | put_new_single | 1 / entries | 1 | 697,433 | 611,659 | 697,433 | 611,659 |
| map | retained | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 665,015 | 579,188 | 20,781.72 | 18,099.62 |
| map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 633,922 | 548,095 | 19,810.06 | 17,127.97 |
| map | retained | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 487,191 | 401,364 | 15,224.72 | 12,542.62 |
| map | retained | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 456,367 | 370,540 | 14,261.47 | 11,579.38 |
| map | retained | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 663,811 | 577,984 | 20,744.09 | 18,062 |
| map | retained | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 632,954 | 547,127 | 19,779.81 | 17,097.72 |
| map | retained | 10,000 | remove_hit_single | 1 / entries | 1 | 529,913 | 444,139 | 529,913 | 444,139 |
| map | retained | 10,000 | remove_miss_single | 1 / entries | 1 | 359,372 | 273,598 | 359,372 | 273,598 |
| map | retained | 10,000 | replace_hit_single | 1 / entries | 1 | 693,385 | 607,611 | 693,385 | 607,611 |
| map | retained | 10,000 | replace_miss_single | 1 / entries | 1 | 359,020 | 273,246 | 359,020 | 273,246 |
| map | retained | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 499,389,622 | 498,531,882 | 49,938.96 | 49,853.19 |
| map | retained | 10,000 | retain_budget32 | 32 / entries | 1 | 1,936,784 | 1,851,010 | 60,524.50 | 57,844.06 |
| map | retained | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 399,613 | 313,786 | 12,487.91 | 9,805.81 |
| map | retained | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 573,266 | 487,439 | 17,914.56 | 15,232.47 |
| map | retained | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 399,127 | 313,300 | 12,472.72 | 9,790.62 |
| map | retained | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 399,117 | 313,290 | 12,472.41 | 9,790.31 |
| map | retained | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 572,630 | 486,803 | 17,894.69 | 15,212.59 |
| map | retained | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 572,235 | 486,408 | 17,882.34 | 15,200.25 |
| map | retained | 10,000 | storage | 1 / calls | 1 | 95,542 | 10,099 | 95,542 | 10,099 |
| map | retained | 10,000 | swap_existing_single | 1 / entries | 1 | 691,715 | 605,941 | 691,715 | 605,941 |
| map | retained | 10,000 | swap_new_single | 1 / entries | 1 | 698,155 | 612,381 | 698,155 | 612,381 |
| map | retained | 10,000 | take_entry_hit_single | 1 / entries | 1 | 610,520 | 524,746 | 610,520 | 524,746 |
| map | retained | 10,000 | take_entry_miss_single | 1 / entries | 1 | 359,352 | 273,578 | 359,352 | 273,578 |
| map | retained | 10,000 | take_hit_single | 1 / entries | 1 | 610,303 | 524,529 | 610,303 | 524,529 |
| map | retained | 10,000 | take_miss_single | 1 / entries | 1 | 359,356 | 273,582 | 359,356 | 273,582 |
| map | retained | 10,000 | try_extend_new32 | 32 / entries | 1 | 2,320,782 | 2,235,008 | 72,524.44 | 69,844 |
| map | retained | 10,000 | try_fold_full | 10,000 / entries | 1 | 19,791,269 | 19,705,442 | 1,979.13 | 1,970.54 |
| map | retained | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 337,224 | 251,397 | 10,538.25 | 7,856.16 |
| map | retained | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 454,738 | 368,911 | 14,210.56 | 11,528.47 |
| map | retained | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 627,770 | 541,943 | 19,617.81 | 16,935.72 |
| map | retained | 10,000 | upsert_existing_single | 1 / entries | 1 | 693,436 | 607,662 | 693,436 | 607,662 |
| map | retained | 10,000 | upsert_new_single | 1 / entries | 1 | 720,589 | 634,815 | 720,589 | 634,815 |
| map | retained | 10,000 | values_full | 10,000 / entries | 1 | 9,960,487 | 9,874,660 | 996.05 | 987.47 |
| map | retained | 10,000 | values_prefix32 | 32 / entries | 1 | 304,986 | 219,159 | 9,530.81 | 6,848.72 |
| map | retained | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 627,833 | 542,006 | 19,619.78 | 16,937.69 |
| map | retained | 100,000 | all_false_first | 1 / entries | 1 | 194,622 | 108,795 | 194,622 | 108,795 |
| map | retained | 100,000 | all_true_full | 100,000 / entries | 1 | 95,313,392 | 95,227,565 | 953.13 | 952.28 |
| map | retained | 100,000 | any_first | 1 / entries | 1 | 194,651 | 108,824 | 194,651 | 108,824 |
| map | retained | 100,000 | any_miss_full | 100,000 / entries | 1 | 96,213,413 | 96,127,586 | 962.13 | 961.28 |
| map | retained | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 5,565,090,936 | 5,556,685,084 | 55,650.91 | 55,566.85 |
| map | retained | 100,000 | clear_budget32 | 32 / entries | 1 | 3,216,301 | 3,130,527 | 100,509.41 | 97,828.97 |
| map | retained | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 800,043 | 714,216 | 25,001.34 | 22,319.25 |
| map | retained | 100,000 | contains_key_hit | 1 / entries | 1 | 352,857 | 267,030 | 352,857 | 267,030 |
| map | retained | 100,000 | contains_key_miss | 1 / entries | 1 | 345,941 | 260,114 | 345,941 | 260,114 |
| map | retained | 100,000 | copied | 100,000 / entries | 1 | 5,044,492,926 | 5,044,405,259 | 50,444.93 | 50,444.05 |
| map | retained | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 5,613,328,626 | 5,604,922,774 | 56,133.29 | 56,049.23 |
| map | retained | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 539,820 | 453,993 | 16,869.38 | 14,187.28 |
| map | retained | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 793,021 | 707,194 | 24,781.91 | 22,099.81 |
| map | retained | 100,000 | edit_hit_single | 1 / entries | 1 | 708,512 | 622,738 | 708,512 | 622,738 |
| map | retained | 100,000 | edit_miss_single | 1 / entries | 1 | 356,078 | 270,304 | 356,078 | 270,304 |
| map | retained | 100,000 | extend_existing32 | 32 / entries | 1 | 9,063,319 | 8,977,545 | 283,228.72 | 280,548.28 |
| map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,300,648 | 2,214,874 | 71,895.25 | 69,214.81 |
| map | retained | 100,000 | extend_new32 | 32 / entries | 1 | 2,951,003 | 2,865,229 | 92,218.84 | 89,538.41 |
| map | retained | 100,000 | filter_map_half | 100,000 / entries | 1 | 2,562,641,983 | 2,562,554,316 | 25,626.42 | 25,625.54 |
| map | retained | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 3,091,695,077 | 3,083,289,225 | 30,916.95 | 30,832.89 |
| map | retained | 100,000 | find_first | 1 / entries | 1 | 194,641 | 108,814 | 194,641 | 108,814 |
| map | retained | 100,000 | find_last | 100,000 / entries | 1 | 96,113,249 | 96,027,422 | 961.13 | 960.27 |
| map | retained | 100,000 | find_middle | 50,001 / entries | 1 | 52,516,894 | 52,431,067 | 1,050.32 | 1,048.60 |
| map | retained | 100,000 | find_miss_full | 100,000 / entries | 1 | 96,113,396 | 96,027,569 | 961.13 | 960.28 |
| map | retained | 100,000 | first | 1 / calls | 1 | 195,141 | 109,314 | 195,141 | 109,314 |
| map | retained | 100,000 | fold | 100,000 / entries | 1 | 104,313,211 | 104,227,384 | 1,043.13 | 1,042.27 |
| map | retained | 100,000 | for_each | 100,000 / entries | 1 | 97,012,671 | 96,926,844 | 970.13 | 969.27 |
| map | retained | 100,000 | from_iter | 100,000 / entries | 1 | 5,045,462,225 | 5,045,374,521 | 50,454.62 | 50,453.75 |
| map | retained | 100,000 | get_hit_batch32 | 32 / entries | 1 | 4,540,586 | 4,454,904 | 141,893.31 | 139,215.75 |
| map | retained | 100,000 | get_hit_single | 1 / entries | 1 | 433,306 | 347,479 | 433,306 | 347,479 |
| map | retained | 100,000 | get_key_value_hit | 1 / entries | 1 | 433,172 | 347,345 | 433,172 | 347,345 |
| map | retained | 100,000 | get_key_value_miss | 1 / entries | 1 | 345,880 | 260,053 | 345,880 | 260,053 |
| map | retained | 100,000 | get_miss_single | 1 / entries | 1 | 345,997 | 260,170 | 345,997 | 260,170 |
| map | retained | 100,000 | insert_existing_single | 1 / entries | 1 | 707,132 | 621,358 | 707,132 | 621,358 |
| map | retained | 100,000 | insert_new_single | 1 / entries | 1 | 692,686 | 606,912 | 692,686 | 606,912 |
| map | retained | 100,000 | is_empty | 1 / calls | 1 | 97,038 | 11,595 | 97,038 | 11,595 |
| map | retained | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 793,244 | 707,417 | 24,788.88 | 22,106.78 |
| map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 98,213,229 | 98,127,402 | 982.13 | 981.27 |
| map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 375,409 | 289,582 | 11,731.53 | 9,049.44 |
| map | retained | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 666,216 | 580,389 | 20,819.25 | 18,137.16 |
| map | retained | 100,000 | iter_rev_full | 100,000 / entries | 1 | 101,895,370 | 101,809,543 | 1,018.95 | 1,018.10 |
| map | retained | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 589,464 | 503,637 | 18,420.75 | 15,738.66 |
| map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 67,419,151 | 67,333,324 | 674.19 | 673.33 |
| map | retained | 100,000 | keys_prefix32 | 32 / entries | 1 | 283,871 | 198,044 | 8,870.97 | 6,188.88 |
| map | retained | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 580,265 | 494,438 | 18,133.28 | 15,451.19 |
| map | retained | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 540,970 | 455,143 | 16,905.31 | 14,223.22 |
| map | retained | 100,000 | keys_rev_full | 100,000 / entries | 1 | 70,014,250 | 69,928,423 | 700.14 | 699.28 |
| map | retained | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 496,051 | 410,224 | 15,501.59 | 12,819.50 |
| map | retained | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 541,166 | 455,339 | 16,911.44 | 14,229.34 |
| map | retained | 100,000 | last | 1 / calls | 1 | 367,919 | 282,092 | 367,919 | 282,092 |
| map | retained | 100,000 | len | 1 / calls | 1 | 97,036 | 11,593 | 97,036 | 11,593 |
| map | retained | 100,000 | new | 1 / calls | 1 | 244,920 | 157,614 | 244,920 | 157,614 |
| map | retained | 100,000 | pop_first | 1 / entries | 1 | 291,219 | 205,445 | 291,219 | 205,445 |
| map | retained | 100,000 | pop_last | 1 / entries | 1 | 536,947 | 451,173 | 536,947 | 451,173 |
| map | retained | 100,000 | populate | 100,000 / entry | 196 | 6,911,465,968 | 6,894,408,860 | 69,114.66 | 68,944.09 |
| map | retained | 100,000 | put_existing_single | 1 / entries | 1 | 706,442 | 620,668 | 706,442 | 620,668 |
| map | retained | 100,000 | put_new_single | 1 / entries | 1 | 691,996 | 606,222 | 691,996 | 606,222 |
| map | retained | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 838,445 | 752,618 | 26,201.41 | 23,519.31 |
| map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 798,496 | 712,669 | 24,953 | 22,270.91 |
| map | retained | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 581,571 | 495,744 | 18,174.09 | 15,492 |
| map | retained | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 540,871 | 455,044 | 16,902.22 | 14,220.12 |
| map | retained | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 838,172 | 752,345 | 26,192.88 | 23,510.78 |
| map | retained | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 797,438 | 711,611 | 24,919.94 | 22,237.84 |
| map | retained | 100,000 | remove_hit_single | 1 / entries | 1 | 545,377 | 459,603 | 545,377 | 459,603 |
| map | retained | 100,000 | remove_miss_single | 1 / entries | 1 | 356,375 | 270,601 | 356,375 | 270,601 |
| map | retained | 100,000 | replace_hit_single | 1 / entries | 1 | 708,465 | 622,691 | 708,465 | 622,691 |
| map | retained | 100,000 | replace_miss_single | 1 / entries | 1 | 356,023 | 270,249 | 356,023 | 270,249 |
| map | retained | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 5,903,419,299 | 5,895,013,447 | 59,034.19 | 58,950.13 |
| map | retained | 100,000 | retain_budget32 | 32 / entries | 1 | 2,037,465 | 1,951,691 | 63,670.78 | 60,990.34 |
| map | retained | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 493,751 | 407,924 | 15,429.72 | 12,747.62 |
| map | retained | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 666,706 | 580,879 | 20,834.56 | 18,152.47 |
| map | retained | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 493,265 | 407,438 | 15,414.53 | 12,732.44 |
| map | retained | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 493,255 | 407,428 | 15,414.22 | 12,732.12 |
| map | retained | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 665,094 | 579,267 | 20,784.19 | 18,102.09 |
| map | retained | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 665,675 | 579,848 | 20,802.34 | 18,120.25 |
| map | retained | 100,000 | storage | 1 / calls | 1 | 95,542 | 10,099 | 95,542 | 10,099 |
| map | retained | 100,000 | swap_existing_single | 1 / entries | 1 | 707,563 | 621,789 | 707,563 | 621,789 |
| map | retained | 100,000 | swap_new_single | 1 / entries | 1 | 692,718 | 606,944 | 692,718 | 606,944 |
| map | retained | 100,000 | take_entry_hit_single | 1 / entries | 1 | 626,043 | 540,269 | 626,043 | 540,269 |
| map | retained | 100,000 | take_entry_miss_single | 1 / entries | 1 | 356,842 | 271,068 | 356,842 | 271,068 |
| map | retained | 100,000 | take_hit_single | 1 / entries | 1 | 625,767 | 539,993 | 625,767 | 539,993 |
| map | retained | 100,000 | take_miss_single | 1 / entries | 1 | 356,359 | 270,585 | 356,359 | 270,585 |
| map | retained | 100,000 | try_extend_new32 | 32 / entries | 1 | 2,957,638 | 2,871,864 | 92,426.19 | 89,745.75 |
| map | retained | 100,000 | try_fold_full | 100,000 / entries | 1 | 196,013,577 | 195,927,750 | 1,960.14 | 1,959.28 |
| map | retained | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 407,053 | 321,226 | 12,720.41 | 10,038.31 |
| map | retained | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 539,312 | 453,485 | 16,853.50 | 14,171.41 |
| map | retained | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 792,698 | 706,871 | 24,771.81 | 22,089.72 |
| map | retained | 100,000 | upsert_existing_single | 1 / entries | 1 | 708,516 | 622,742 | 708,516 | 622,742 |
| map | retained | 100,000 | upsert_new_single | 1 / entries | 1 | 712,155 | 626,381 | 712,155 | 626,381 |
| map | retained | 100,000 | values_full | 100,000 / entries | 1 | 97,712,795 | 97,626,968 | 977.13 | 976.27 |
| map | retained | 100,000 | values_prefix32 | 32 / entries | 1 | 374,815 | 288,988 | 11,712.97 | 9,030.88 |
| map | retained | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 792,531 | 706,704 | 24,766.59 | 22,084.50 |
| map | stable | 100 | all_false_first | 1 / entries | 1 | 206,020 | 119,854 | 206,020 | 119,854 |
| map | stable | 100 | all_true_full | 100 / entries | 1 | 283,322 | 197,156 | 2,833.22 | 1,971.56 |
| map | stable | 100 | any_first | 1 / entries | 1 | 206,049 | 119,883 | 206,049 | 119,883 |
| map | stable | 100 | any_miss_full | 100 / entries | 1 | 284,243 | 198,077 | 2,842.43 | 1,980.77 |
| map | stable | 100 | clear_all_bounded1024 | 100 / entries | 1 | 2,621,206 | 2,535,093 | 26,212.06 | 25,350.93 |
| map | stable | 100 | clear_budget32 | 32 / entries | 1 | 866,502 | 780,389 | 27,078.19 | 24,387.16 |
| map | stable | 100 | collect_seek75_page32 | 25 / entries | 1 | 232,612 | 146,446 | 9,304.48 | 5,857.84 |
| map | stable | 100 | contains_key_hit | 1 / entries | 1 | 192,075 | 105,909 | 192,075 | 105,909 |
| map | stable | 100 | contains_key_miss | 1 / entries | 1 | 195,126 | 108,960 | 195,126 | 108,960 |
| map | stable | 100 | copied | 100 / entries | 1 | 5,382,660 | 5,294,648 | 53,826.60 | 52,946.48 |
| map | stable | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 5,333,103 | 5,246,990 | 53,331.03 | 52,469.90 |
| map | stable | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 216,956 | 130,790 | 8,678.24 | 5,231.60 |
| map | stable | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 226,499 | 140,333 | 9,059.96 | 5,613.32 |
| map | stable | 100 | edit_hit_single | 1 / entries | 1 | 381,762 | 295,649 | 381,762 | 295,649 |
| map | stable | 100 | edit_miss_single | 1 / entries | 1 | 204,814 | 118,701 | 204,814 | 118,701 |
| map | stable | 100 | extend_existing32 | 32 / entries | 1 | 1,746,520 | 1,660,407 | 54,578.75 | 51,887.72 |
| map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,754,805 | 1,668,692 | 54,837.66 | 52,146.62 |
| map | stable | 100 | extend_new32 | 32 / entries | 1 | 2,058,815 | 1,972,702 | 64,337.97 | 61,646.94 |
| map | stable | 100 | filter_map_half | 100 / entries | 1 | 2,703,975 | 2,615,963 | 27,039.75 | 26,159.63 |
| map | stable | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,653,465 | 2,567,352 | 26,534.65 | 25,673.52 |
| map | stable | 100 | find_first | 1 / entries | 1 | 206,039 | 119,873 | 206,039 | 119,873 |
| map | stable | 100 | find_last | 100 / entries | 1 | 283,979 | 197,813 | 2,839.79 | 1,978.13 |
| map | stable | 100 | find_middle | 51 / entries | 1 | 242,500 | 156,334 | 4,754.90 | 3,065.37 |
| map | stable | 100 | find_miss_full | 100 / entries | 1 | 284,126 | 197,960 | 2,841.26 | 1,979.60 |
| map | stable | 100 | first | 1 / calls | 1 | 206,539 | 120,373 | 206,539 | 120,373 |
| map | stable | 100 | fold | 100 / entries | 1 | 292,150 | 205,984 | 2,921.50 | 2,059.84 |
| map | stable | 100 | for_each | 100 / entries | 1 | 284,310 | 198,144 | 2,843.10 | 1,981.44 |
| map | stable | 100 | from_iter | 100 / entries | 1 | 5,189,539 | 5,101,540 | 51,895.39 | 51,015.40 |
| map | stable | 100 | get_hit_batch32 | 32 / entries | 1 | 668,844 | 582,678 | 20,901.38 | 18,208.69 |
| map | stable | 100 | get_hit_single | 1 / entries | 1 | 192,403 | 106,237 | 192,403 | 106,237 |
| map | stable | 100 | get_key_value_hit | 1 / entries | 1 | 192,497 | 106,331 | 192,497 | 106,331 |
| map | stable | 100 | get_key_value_miss | 1 / entries | 1 | 195,068 | 108,902 | 195,068 | 108,902 |
| map | stable | 100 | get_miss_single | 1 / entries | 1 | 194,957 | 108,791 | 194,957 | 108,791 |
| map | stable | 100 | insert_existing_single | 1 / entries | 1 | 377,281 | 291,168 | 377,281 | 291,168 |
| map | stable | 100 | insert_new_single | 1 / entries | 1 | 380,821 | 294,708 | 380,821 | 294,708 |
| map | stable | 100 | is_empty | 1 / calls | 1 | 177,968 | 92,294 | 177,968 | 92,294 |
| map | stable | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 226,666 | 140,500 | 9,066.64 | 5,620 |
| map | stable | 100 | iter_full | 100 / entries | 1 | 286,068 | 199,902 | 2,860.68 | 1,999.02 |
| map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 226,734 | 140,568 | 7,085.44 | 4,392.75 |
| map | stable | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 232,527 | 146,361 | 7,266.47 | 4,573.78 |
| map | stable | 100 | iter_rev_full | 100 / entries | 1 | 295,761 | 209,595 | 2,957.61 | 2,095.95 |
| map | stable | 100 | iter_rev_prefix32 | 32 / entries | 1 | 236,705 | 150,539 | 7,397.03 | 4,704.34 |
| map | stable | 100 | keys_full | 100 / entries | 1 | 253,755 | 167,589 | 2,537.55 | 1,675.89 |
| map | stable | 100 | keys_prefix32 | 32 / entries | 1 | 215,013 | 128,847 | 6,719.16 | 4,026.47 |
| map | stable | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 223,630 | 137,464 | 8,945.20 | 5,498.56 |
| map | stable | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 218,275 | 132,109 | 8,731 | 5,284.36 |
| map | stable | 100 | keys_rev_full | 100 / entries | 1 | 261,629 | 175,463 | 2,616.29 | 1,754.63 |
| map | stable | 100 | keys_rev_prefix32 | 32 / entries | 1 | 223,247 | 137,081 | 6,976.47 | 4,283.78 |
| map | stable | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 217,985 | 131,819 | 8,719.40 | 5,272.76 |
| map | stable | 100 | last | 1 / calls | 1 | 209,071 | 122,905 | 209,071 | 122,905 |
| map | stable | 100 | len | 1 / calls | 1 | 177,966 | 92,292 | 177,966 | 92,292 |
| map | stable | 100 | new | 1 / calls | 1 | 402,287 | 314,689 | 402,287 | 314,689 |
| map | stable | 100 | pop_first | 1 / entries | 1 | 387,460 | 301,347 | 387,460 | 301,347 |
| map | stable | 100 | pop_last | 1 / entries | 1 | 380,350 | 294,237 | 380,350 | 294,237 |
| map | stable | 100 | populate | 100 / entry | 1 | 5,253,635 | 5,167,731 | 52,536.35 | 51,677.31 |
| map | stable | 100 | put_existing_single | 1 / entries | 1 | 376,591 | 290,478 | 376,591 | 290,478 |
| map | stable | 100 | put_new_single | 1 / entries | 1 | 380,131 | 294,018 | 380,131 | 294,018 |
| map | stable | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 241,412 | 155,246 | 9,656.48 | 6,209.84 |
| map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 235,093 | 148,927 | 9,403.72 | 5,957.08 |
| map | stable | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 223,882 | 137,716 | 8,955.28 | 5,508.64 |
| map | stable | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 218,045 | 131,879 | 8,721.80 | 5,275.16 |
| map | stable | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 240,210 | 154,044 | 9,608.40 | 6,161.76 |
| map | stable | 100 | read_page_seek75_page32 | 25 / entries | 1 | 234,368 | 148,202 | 9,374.72 | 5,928.08 |
| map | stable | 100 | remove_hit_single | 1 / entries | 1 | 467,683 | 381,570 | 467,683 | 381,570 |
| map | stable | 100 | remove_miss_single | 1 / entries | 1 | 204,811 | 118,698 | 204,811 | 118,698 |
| map | stable | 100 | replace_hit_single | 1 / entries | 1 | 381,715 | 295,602 | 381,715 | 295,602 |
| map | stable | 100 | replace_miss_single | 1 / entries | 1 | 204,759 | 118,646 | 204,759 | 118,646 |
| map | stable | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,891,684 | 4,805,571 | 48,916.84 | 48,055.71 |
| map | stable | 100 | retain_budget32 | 32 / entries | 1 | 1,259,715 | 1,173,602 | 39,366.09 | 36,675.06 |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 220,352 | 134,186 | 6,886 | 4,193.31 |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 232,303 | 146,137 | 7,259.47 | 4,566.78 |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 219,866 | 133,700 | 6,870.81 | 4,178.12 |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 219,856 | 133,690 | 6,870.50 | 4,177.81 |
| map | stable | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 231,405 | 145,239 | 7,231.41 | 4,538.72 |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 231,272 | 145,106 | 7,227.25 | 4,534.56 |
| map | stable | 100 | storage | 1 / calls | 1 | 176,481 | 90,807 | 176,481 | 90,807 |
| map | stable | 100 | swap_existing_single | 1 / entries | 1 | 377,815 | 291,702 | 377,815 | 291,702 |
| map | stable | 100 | swap_new_single | 1 / entries | 1 | 380,852 | 294,739 | 380,852 | 294,739 |
| map | stable | 100 | take_entry_hit_single | 1 / entries | 1 | 469,306 | 383,193 | 469,306 | 383,193 |
| map | stable | 100 | take_entry_miss_single | 1 / entries | 1 | 205,015 | 118,902 | 205,015 | 118,902 |
| map | stable | 100 | take_hit_single | 1 / entries | 1 | 468,856 | 382,743 | 468,856 | 382,743 |
| map | stable | 100 | take_miss_single | 1 / entries | 1 | 204,794 | 118,681 | 204,794 | 118,681 |
| map | stable | 100 | try_extend_new32 | 32 / entries | 1 | 2,058,599 | 1,972,486 | 64,331.22 | 61,640.19 |
| map | stable | 100 | try_fold_full | 100 / entries | 1 | 384,216 | 298,050 | 3,842.16 | 2,980.50 |
| map | stable | 100 | try_fold_prefix32 | 32 / entries | 1 | 258,378 | 172,212 | 8,074.31 | 5,381.62 |
| map | stable | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 216,477 | 130,311 | 8,659.08 | 5,212.44 |
| map | stable | 100 | try_next_seek75_page32 | 25 / entries | 1 | 226,169 | 140,003 | 9,046.76 | 5,600.12 |
| map | stable | 100 | upsert_existing_single | 1 / entries | 1 | 381,766 | 295,653 | 381,766 | 295,653 |
| map | stable | 100 | upsert_new_single | 1 / entries | 1 | 406,449 | 320,336 | 406,449 | 320,336 |
| map | stable | 100 | values_full | 100 / entries | 1 | 285,134 | 198,968 | 2,851.34 | 1,989.68 |
| map | stable | 100 | values_prefix32 | 32 / entries | 1 | 226,140 | 139,974 | 7,066.88 | 4,374.19 |
| map | stable | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 226,026 | 139,860 | 9,041.04 | 5,594.40 |
| map | stable | 10,000 | all_false_first | 1 / entries | 1 | 208,853 | 122,687 | 208,853 | 122,687 |
| map | stable | 10,000 | all_true_full | 10,000 / entries | 1 | 10,131,521 | 10,045,355 | 1,013.15 | 1,004.54 |
| map | stable | 10,000 | any_first | 1 / entries | 1 | 208,882 | 122,716 | 208,882 | 122,716 |
| map | stable | 10,000 | any_miss_full | 10,000 / entries | 1 | 10,221,542 | 10,135,376 | 1,022.15 | 1,013.54 |
| map | stable | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 466,528,605 | 465,667,475 | 46,652.86 | 46,566.75 |
| map | stable | 10,000 | clear_budget32 | 32 / entries | 1 | 3,416,883 | 3,330,770 | 106,777.59 | 104,086.56 |
| map | stable | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 249,040 | 162,874 | 7,782.50 | 5,089.81 |
| map | stable | 10,000 | contains_key_hit | 1 / entries | 1 | 199,963 | 113,797 | 199,963 | 113,797 |
| map | stable | 10,000 | contains_key_miss | 1 / entries | 1 | 197,510 | 111,344 | 197,510 | 111,344 |
| map | stable | 10,000 | copied | 10,000 / entries | 1 | 595,358,404 | 595,270,376 | 59,535.84 | 59,527.04 |
| map | stable | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 613,848,339 | 612,987,209 | 61,384.83 | 61,298.72 |
| map | stable | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 229,963 | 143,797 | 7,186.34 | 4,493.66 |
| map | stable | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 242,776 | 156,610 | 7,586.75 | 4,894.06 |
| map | stable | 10,000 | edit_hit_single | 1 / entries | 1 | 626,471 | 540,358 | 626,471 | 540,358 |
| map | stable | 10,000 | edit_miss_single | 1 / entries | 1 | 212,196 | 126,083 | 212,196 | 126,083 |
| map | stable | 10,000 | extend_existing32 | 32 / entries | 1 | 3,928,852 | 3,842,739 | 122,776.62 | 120,085.59 |
| map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 2,565,374 | 2,479,261 | 80,167.94 | 77,476.91 |
| map | stable | 10,000 | extend_new32 | 32 / entries | 1 | 2,805,422 | 2,719,309 | 87,669.44 | 84,978.41 |
| map | stable | 10,000 | filter_map_half | 10,000 / entries | 1 | 296,900,898 | 296,812,870 | 29,690.09 | 29,681.29 |
| map | stable | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 309,489,368 | 308,628,238 | 30,948.94 | 30,862.82 |
| map | stable | 10,000 | find_first | 1 / entries | 1 | 208,872 | 122,706 | 208,872 | 122,706 |
| map | stable | 10,000 | find_last | 10,000 / entries | 1 | 10,211,378 | 10,125,212 | 1,021.14 | 1,012.52 |
| map | stable | 10,000 | find_middle | 5,001 / entries | 1 | 5,689,808 | 5,603,642 | 1,137.73 | 1,120.50 |
| map | stable | 10,000 | find_miss_full | 10,000 / entries | 1 | 10,211,525 | 10,125,359 | 1,021.15 | 1,012.54 |
| map | stable | 10,000 | first | 1 / calls | 1 | 209,372 | 123,206 | 209,372 | 123,206 |
| map | stable | 10,000 | fold | 10,000 / entries | 1 | 11,031,340 | 10,945,174 | 1,103.13 | 1,094.52 |
| map | stable | 10,000 | for_each | 10,000 / entries | 1 | 10,300,800 | 10,214,634 | 1,030.08 | 1,021.46 |
| map | stable | 10,000 | from_iter | 10,000 / entries | 1 | 595,222,136 | 595,134,082 | 59,522.21 | 59,513.41 |
| map | stable | 10,000 | get_hit_batch32 | 32 / entries | 1 | 1,628,553 | 1,542,510 | 50,892.28 | 48,203.44 |
| map | stable | 10,000 | get_hit_single | 1 / entries | 1 | 200,516 | 114,350 | 200,516 | 114,350 |
| map | stable | 10,000 | get_key_value_hit | 1 / entries | 1 | 200,382 | 114,216 | 200,382 | 114,216 |
| map | stable | 10,000 | get_key_value_miss | 1 / entries | 1 | 197,449 | 111,283 | 197,449 | 111,283 |
| map | stable | 10,000 | get_miss_single | 1 / entries | 1 | 197,566 | 111,400 | 197,566 | 111,400 |
| map | stable | 10,000 | insert_existing_single | 1 / entries | 1 | 623,994 | 537,881 | 623,994 | 537,881 |
| map | stable | 10,000 | insert_new_single | 1 / entries | 1 | 630,833 | 544,720 | 630,833 | 544,720 |
| map | stable | 10,000 | is_empty | 1 / calls | 1 | 177,981 | 92,316 | 177,981 | 92,316 |
| map | stable | 10,000 | iter_from_seek75_page32 | 32 / entries | 1 | 242,999 | 156,833 | 7,593.72 | 4,901.03 |
| map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 10,421,358 | 10,335,192 | 1,042.14 | 1,033.52 |
| map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 239,337 | 153,171 | 7,479.28 | 4,786.59 |
| map | stable | 10,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 267,509 | 181,343 | 8,359.66 | 5,666.97 |
| map | stable | 10,000 | iter_rev_full | 10,000 / entries | 1 | 10,837,319 | 10,751,153 | 1,083.73 | 1,075.12 |
| map | stable | 10,000 | iter_rev_prefix32 | 32 / entries | 1 | 264,287 | 178,121 | 8,258.97 | 5,566.28 |
| map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 7,373,864 | 7,287,698 | 737.39 | 728.77 |
| map | stable | 10,000 | keys_prefix32 | 32 / entries | 1 | 226,324 | 140,158 | 7,072.62 | 4,379.94 |
| map | stable | 10,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 261,552 | 175,278 | 8,173.50 | 5,477.44 |
| map | stable | 10,000 | keys_range_seek75_page32 | 32 / entries | 1 | 231,183 | 145,017 | 7,224.47 | 4,531.78 |
| map | stable | 10,000 | keys_rev_full | 10,000 / entries | 1 | 7,685,516 | 7,599,350 | 768.55 | 759.93 |
| map | stable | 10,000 | keys_rev_prefix32 | 32 / entries | 1 | 251,794 | 165,628 | 7,868.56 | 5,175.88 |
| map | stable | 10,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 231,309 | 145,143 | 7,228.41 | 4,535.72 |
| map | stable | 10,000 | last | 1 / calls | 1 | 217,631 | 131,465 | 217,631 | 131,465 |
| map | stable | 10,000 | len | 1 / calls | 1 | 177,979 | 92,314 | 177,979 | 92,314 |
| map | stable | 10,000 | new | 1 / calls | 1 | 402,567 | 314,925 | 402,567 | 314,925 |
| map | stable | 10,000 | pop_first | 1 / entries | 1 | 388,263 | 302,150 | 388,263 | 302,150 |
| map | stable | 10,000 | pop_last | 1 / entries | 1 | 466,455 | 380,342 | 466,455 | 380,342 |
| map | stable | 10,000 | populate | 10,000 / entry | 20 | 602,182,882 | 600,436,140 | 60,218.29 | 60,043.61 |
| map | stable | 10,000 | put_existing_single | 1 / entries | 1 | 623,304 | 537,191 | 623,304 | 537,191 |
| map | stable | 10,000 | put_new_single | 1 / entries | 1 | 630,143 | 544,030 | 630,143 | 544,030 |
| map | stable | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 444,704 | 358,430 | 13,897 | 11,200.94 |
| map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 413,611 | 327,445 | 12,925.34 | 10,232.66 |
| map | stable | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 261,908 | 175,634 | 8,184.62 | 5,488.56 |
| map | stable | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 231,084 | 144,918 | 7,221.38 | 4,528.69 |
| map | stable | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 443,500 | 357,226 | 13,859.38 | 11,163.31 |
| map | stable | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 412,643 | 326,477 | 12,895.09 | 10,202.41 |
| map | stable | 10,000 | remove_hit_single | 1 / entries | 1 | 462,941 | 376,828 | 462,941 | 376,828 |
| map | stable | 10,000 | remove_miss_single | 1 / entries | 1 | 212,493 | 126,380 | 212,493 | 126,380 |
| map | stable | 10,000 | replace_hit_single | 1 / entries | 1 | 626,424 | 540,311 | 626,424 | 540,311 |
| map | stable | 10,000 | replace_miss_single | 1 / entries | 1 | 212,141 | 126,028 | 212,141 | 126,028 |
| map | stable | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 576,793,028 | 575,931,898 | 57,679.30 | 57,593.19 |
| map | stable | 10,000 | retain_budget32 | 32 / entries | 1 | 2,355,750 | 2,269,637 | 73,617.19 | 70,926.16 |
| map | stable | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 253,546 | 167,380 | 7,923.31 | 5,230.62 |
| map | stable | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 267,023 | 180,857 | 8,344.47 | 5,651.78 |
| map | stable | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 253,060 | 166,894 | 7,908.12 | 5,215.44 |
| map | stable | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 253,050 | 166,884 | 7,907.81 | 5,215.12 |
| map | stable | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 266,387 | 180,221 | 8,324.59 | 5,631.91 |
| map | stable | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 265,992 | 179,826 | 8,312.25 | 5,619.56 |
| map | stable | 10,000 | storage | 1 / calls | 1 | 176,485 | 90,820 | 176,485 | 90,820 |
| map | stable | 10,000 | swap_existing_single | 1 / entries | 1 | 624,529 | 538,416 | 624,529 | 538,416 |
| map | stable | 10,000 | swap_new_single | 1 / entries | 1 | 630,865 | 544,752 | 630,865 | 544,752 |
| map | stable | 10,000 | take_entry_hit_single | 1 / entries | 1 | 463,652 | 377,539 | 463,652 | 377,539 |
| map | stable | 10,000 | take_entry_miss_single | 1 / entries | 1 | 212,473 | 126,360 | 212,473 | 126,360 |
| map | stable | 10,000 | take_hit_single | 1 / entries | 1 | 463,435 | 377,322 | 463,435 | 377,322 |
| map | stable | 10,000 | take_miss_single | 1 / entries | 1 | 212,477 | 126,364 | 212,477 | 126,364 |
| map | stable | 10,000 | try_extend_new32 | 32 / entries | 1 | 2,811,813 | 2,725,700 | 87,869.16 | 85,178.12 |
| map | stable | 10,000 | try_fold_full | 10,000 / entries | 1 | 20,201,706 | 20,115,540 | 2,020.17 | 2,011.55 |
| map | stable | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 270,981 | 184,815 | 8,468.16 | 5,775.47 |
| map | stable | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 229,455 | 143,289 | 7,170.47 | 4,477.78 |
| map | stable | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 242,223 | 156,057 | 7,569.47 | 4,876.78 |
| map | stable | 10,000 | upsert_existing_single | 1 / entries | 1 | 626,475 | 540,362 | 626,475 | 540,362 |
| map | stable | 10,000 | upsert_new_single | 1 / entries | 1 | 824,068 | 737,955 | 824,068 | 737,955 |
| map | stable | 10,000 | values_full | 10,000 / entries | 1 | 10,370,924 | 10,284,758 | 1,037.09 | 1,028.48 |
| map | stable | 10,000 | values_prefix32 | 32 / entries | 1 | 238,743 | 152,577 | 7,460.72 | 4,768.03 |
| map | stable | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 242,286 | 156,120 | 7,571.44 | 4,878.75 |
| map | stable | 100,000 | all_false_first | 1 / entries | 1 | 207,683 | 121,517 | 207,683 | 121,517 |
| map | stable | 100,000 | all_true_full | 100,000 / entries | 1 | 98,523,141 | 98,436,975 | 985.23 | 984.37 |
| map | stable | 100,000 | any_first | 1 / entries | 1 | 207,712 | 121,546 | 207,712 | 121,546 |
| map | stable | 100,000 | any_miss_full | 100,000 / entries | 1 | 99,423,162 | 99,336,996 | 994.23 | 993.37 |
| map | stable | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 6,146,781,122 | 6,138,342,048 | 61,467.81 | 61,383.42 |
| map | stable | 100,000 | clear_budget32 | 32 / entries | 1 | 3,636,647 | 3,550,534 | 113,645.22 | 110,954.19 |
| map | stable | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 254,496 | 168,330 | 7,953 | 5,260.31 |
| map | stable | 100,000 | contains_key_hit | 1 / entries | 1 | 206,006 | 119,840 | 206,006 | 119,840 |
| map | stable | 100,000 | contains_key_miss | 1 / entries | 1 | 199,090 | 112,924 | 199,090 | 112,924 |
| map | stable | 100,000 | copied | 100,000 / entries | 1 | 6,065,926,473 | 6,065,838,445 | 60,659.26 | 60,658.38 |
| map | stable | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 6,210,830,158 | 6,202,391,084 | 62,108.30 | 62,023.91 |
| map | stable | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 234,537 | 148,371 | 7,329.28 | 4,636.59 |
| map | stable | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 247,474 | 161,308 | 7,733.56 | 5,040.88 |
| map | stable | 100,000 | edit_hit_single | 1 / entries | 1 | 641,551 | 555,438 | 641,551 | 555,438 |
| map | stable | 100,000 | edit_miss_single | 1 / entries | 1 | 209,199 | 123,086 | 209,199 | 123,086 |
| map | stable | 100,000 | extend_existing32 | 32 / entries | 1 | 8,757,352 | 8,671,239 | 273,667.25 | 270,976.22 |
| map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,714,681 | 2,628,568 | 84,833.78 | 82,142.75 |
| map | stable | 100,000 | extend_new32 | 32 / entries | 1 | 3,444,510 | 3,358,397 | 107,640.94 | 104,949.91 |
| map | stable | 100,000 | filter_map_half | 100,000 / entries | 1 | 3,071,299,472 | 3,071,211,444 | 30,712.99 | 30,712.11 |
| map | stable | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 3,164,525,409 | 3,156,086,335 | 31,645.25 | 31,560.86 |
| map | stable | 100,000 | find_first | 1 / entries | 1 | 207,702 | 121,536 | 207,702 | 121,536 |
| map | stable | 100,000 | find_last | 100,000 / entries | 1 | 99,322,998 | 99,236,832 | 993.23 | 992.37 |
| map | stable | 100,000 | find_middle | 50,001 / entries | 1 | 54,169,691 | 54,083,525 | 1,083.37 | 1,081.65 |
| map | stable | 100,000 | find_miss_full | 100,000 / entries | 1 | 99,323,145 | 99,236,979 | 993.23 | 992.37 |
| map | stable | 100,000 | first | 1 / calls | 1 | 208,202 | 122,036 | 208,202 | 122,036 |
| map | stable | 100,000 | fold | 100,000 / entries | 1 | 107,522,960 | 107,436,794 | 1,075.23 | 1,074.37 |
| map | stable | 100,000 | for_each | 100,000 / entries | 1 | 100,222,420 | 100,136,254 | 1,002.22 | 1,001.36 |
| map | stable | 100,000 | from_iter | 100,000 / entries | 1 | 6,063,077,351 | 6,062,989,297 | 60,630.77 | 60,629.89 |
| map | stable | 100,000 | get_hit_batch32 | 32 / entries | 1 | 1,625,773 | 1,539,730 | 50,805.41 | 48,116.56 |
| map | stable | 100,000 | get_hit_single | 1 / entries | 1 | 206,559 | 120,393 | 206,559 | 120,393 |
| map | stable | 100,000 | get_key_value_hit | 1 / entries | 1 | 206,425 | 120,259 | 206,425 | 120,259 |
| map | stable | 100,000 | get_key_value_miss | 1 / entries | 1 | 199,029 | 112,863 | 199,029 | 112,863 |
| map | stable | 100,000 | get_miss_single | 1 / entries | 1 | 199,146 | 112,980 | 199,146 | 112,980 |
| map | stable | 100,000 | insert_existing_single | 1 / entries | 1 | 639,842 | 553,729 | 639,842 | 553,729 |
| map | stable | 100,000 | insert_new_single | 1 / entries | 1 | 625,396 | 539,283 | 625,396 | 539,283 |
| map | stable | 100,000 | is_empty | 1 / calls | 1 | 177,981 | 92,316 | 177,981 | 92,316 |
| map | stable | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 247,697 | 161,531 | 7,740.53 | 5,047.84 |
| map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 101,422,978 | 101,336,812 | 1,014.23 | 1,013.37 |
| map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 229,166 | 143,000 | 7,161.44 | 4,468.75 |
| map | stable | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 281,569 | 195,403 | 8,799.03 | 6,106.34 |
| map | stable | 100,000 | iter_rev_full | 100,000 / entries | 1 | 105,417,077 | 105,330,911 | 1,054.17 | 1,053.31 |
| map | stable | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 284,813 | 198,647 | 8,900.41 | 6,207.72 |
| map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 71,023,052 | 70,936,886 | 710.23 | 709.37 |
| map | stable | 100,000 | keys_prefix32 | 32 / entries | 1 | 217,804 | 131,638 | 6,806.38 | 4,113.69 |
| map | stable | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 273,445 | 187,279 | 8,545.16 | 5,852.47 |
| map | stable | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 235,687 | 149,521 | 7,365.22 | 4,672.53 |
| map | stable | 100,000 | keys_rev_full | 100,000 / entries | 1 | 73,930,109 | 73,843,943 | 739.30 | 738.44 |
| map | stable | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 271,576 | 185,410 | 8,486.75 | 5,794.06 |
| map | stable | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 235,883 | 149,717 | 7,371.34 | 4,678.66 |
| map | stable | 100,000 | last | 1 / calls | 1 | 220,884 | 134,724 | 220,884 | 134,724 |
| map | stable | 100,000 | len | 1 / calls | 1 | 177,979 | 92,314 | 177,979 | 92,314 |
| map | stable | 100,000 | new | 1 / calls | 1 | 402,567 | 314,925 | 402,567 | 314,925 |
| map | stable | 100,000 | pop_first | 1 / entries | 1 | 384,351 | 298,238 | 384,351 | 298,238 |
| map | stable | 100,000 | pop_last | 1 / entries | 1 | 470,079 | 383,966 | 470,079 | 383,966 |
| map | stable | 100,000 | populate | 100,000 / entry | 196 | 7,730,473,537 | 7,713,346,592 | 77,304.74 | 77,133.47 |
| map | stable | 100,000 | put_existing_single | 1 / entries | 1 | 639,152 | 553,039 | 639,152 | 553,039 |
| map | stable | 100,000 | put_new_single | 1 / entries | 1 | 624,706 | 538,593 | 624,706 | 538,593 |
| map | stable | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 536,597 | 450,431 | 16,768.66 | 14,075.97 |
| map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 498,185 | 412,019 | 15,568.28 | 12,875.59 |
| map | stable | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 274,471 | 188,305 | 8,577.22 | 5,884.53 |
| map | stable | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 235,588 | 149,422 | 7,362.12 | 4,669.44 |
| map | stable | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 535,185 | 449,019 | 16,724.53 | 14,031.84 |
| map | stable | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 497,127 | 410,961 | 15,535.22 | 12,842.53 |
| map | stable | 100,000 | remove_hit_single | 1 / entries | 1 | 478,405 | 392,292 | 478,405 | 392,292 |
| map | stable | 100,000 | remove_miss_single | 1 / entries | 1 | 209,496 | 123,383 | 209,496 | 123,383 |
| map | stable | 100,000 | replace_hit_single | 1 / entries | 1 | 641,504 | 555,391 | 641,504 | 555,391 |
| map | stable | 100,000 | replace_miss_single | 1 / entries | 1 | 209,144 | 123,031 | 209,144 | 123,031 |
| map | stable | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 6,678,783,526 | 6,670,344,452 | 66,787.84 | 66,703.44 |
| map | stable | 100,000 | retain_budget32 | 32 / entries | 1 | 2,396,611 | 2,310,498 | 74,894.09 | 72,203.06 |
| map | stable | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 269,284 | 183,118 | 8,415.12 | 5,722.44 |
| map | stable | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 282,063 | 195,897 | 8,814.47 | 6,121.78 |
| map | stable | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 268,798 | 182,632 | 8,399.94 | 5,707.25 |
| map | stable | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 268,788 | 182,622 | 8,399.62 | 5,706.94 |
| map | stable | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 280,447 | 194,281 | 8,763.97 | 6,071.28 |
| map | stable | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 281,032 | 194,866 | 8,782.25 | 6,089.56 |
| map | stable | 100,000 | storage | 1 / calls | 1 | 176,485 | 90,820 | 176,485 | 90,820 |
| map | stable | 100,000 | swap_existing_single | 1 / entries | 1 | 640,377 | 554,264 | 640,377 | 554,264 |
| map | stable | 100,000 | swap_new_single | 1 / entries | 1 | 625,428 | 539,315 | 625,428 | 539,315 |
| map | stable | 100,000 | take_entry_hit_single | 1 / entries | 1 | 479,175 | 393,062 | 479,175 | 393,062 |
| map | stable | 100,000 | take_entry_miss_single | 1 / entries | 1 | 209,963 | 123,850 | 209,963 | 123,850 |
| map | stable | 100,000 | take_hit_single | 1 / entries | 1 | 478,899 | 392,786 | 478,899 | 392,786 |
| map | stable | 100,000 | take_miss_single | 1 / entries | 1 | 209,480 | 123,367 | 209,480 | 123,367 |
| map | stable | 100,000 | try_extend_new32 | 32 / entries | 1 | 3,450,920 | 3,364,807 | 107,841.25 | 105,150.22 |
| map | stable | 100,000 | try_fold_full | 100,000 / entries | 1 | 199,223,326 | 199,137,160 | 1,992.23 | 1,991.37 |
| map | stable | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 260,810 | 174,644 | 8,150.31 | 5,457.62 |
| map | stable | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 234,029 | 147,863 | 7,313.41 | 4,620.72 |
| map | stable | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 247,151 | 160,985 | 7,723.47 | 5,030.78 |
| map | stable | 100,000 | upsert_existing_single | 1 / entries | 1 | 641,555 | 555,442 | 641,555 | 555,442 |
| map | stable | 100,000 | upsert_new_single | 1 / entries | 1 | 815,634 | 729,521 | 815,634 | 729,521 |
| map | stable | 100,000 | values_full | 100,000 / entries | 1 | 100,922,544 | 100,836,378 | 1,009.23 | 1,008.36 |
| map | stable | 100,000 | values_prefix32 | 32 / entries | 1 | 228,572 | 142,406 | 7,142.88 | 4,450.19 |
| map | stable | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 246,984 | 160,818 | 7,718.25 | 5,025.56 |
| node-store | retained | 100 | contains-batch | 32 / call | 1 | 317,587 | 231,804 | 9,924.59 | 7,243.88 |
| node-store | retained | 100 | contains-missing | 1 / call | 1 | 108,246 | 22,419 | 108,246 | 22,419 |
| node-store | retained | 100 | contains-single | 1 / call | 1 | 102,475 | 16,793 | 102,475 | 16,793 |
| node-store | retained | 100 | edit-batch | 32 / call | 1 | 1,439,715 | 1,353,902 | 44,991.09 | 42,309.44 |
| node-store | retained | 100 | edit-single | 1 / call | 1 | 212,153 | 126,441 | 212,153 | 126,441 |
| node-store | retained | 100 | get-batch | 32 / call | 1 | 332,872 | 247,089 | 10,402.25 | 7,721.53 |
| node-store | retained | 100 | get-missing | 1 / call | 1 | 108,351 | 22,524 | 108,351 | 22,524 |
| node-store | retained | 100 | get-single | 1 / call | 1 | 102,982 | 17,300 | 102,982 | 17,300 |
| node-store | retained | 100 | ids-full | 100 / entry | 1 | 241,827 | 156,145 | 2,418.27 | 1,561.45 |
| node-store | retained | 100 | ids-try-next | 100 / entry | 1 | 240,430 | 154,748 | 2,404.30 | 1,547.48 |
| node-store | retained | 100 | insert-batch | 32 / call | 1 | 1,793,779 | 1,707,470 | 56,055.59 | 53,358.44 |
| node-store | retained | 100 | insert-single | 1 / call | 1 | 222,387 | 136,312 | 222,387 | 136,312 |
| node-store | retained | 100 | is-empty | 1 / call | 1 | 96,946 | 11,503 | 96,946 | 11,503 |
| node-store | retained | 100 | iter-from-after-last | 1 / call | 1 | 114,082 | 28,400 | 114,082 | 28,400 |
| node-store | retained | 100 | iter-from-middle | 32 / entry | 1 | 146,412 | 60,730 | 4,575.38 | 1,897.81 |
| node-store | retained | 100 | iter-full | 100 / entry | 1 | 190,312 | 104,630 | 1,903.12 | 1,046.30 |
| node-store | retained | 100 | iter-ids-full | 100 / entry | 1 | 241,888 | 156,206 | 2,418.88 | 1,562.06 |
| node-store | retained | 100 | iter-try-next | 100 / entry | 1 | 188,959 | 103,277 | 1,889.59 | 1,032.77 |
| node-store | retained | 100 | iter-try-next-id | 100 / entry | 1 | 240,404 | 154,722 | 2,404.04 | 1,547.22 |
| node-store | retained | 100 | len | 1 / call | 1 | 96,955 | 11,512 | 96,955 | 11,512 |
| node-store | retained | 100 | populate | 100 / entry | 1 | 5,051,944 | 4,966,083 | 50,519.44 | 49,660.83 |
| node-store | retained | 100 | remove-batch | 32 / call | 1 | 2,564,524 | 2,478,711 | 80,141.38 | 77,459.72 |
| node-store | retained | 100 | remove-missing | 1 / call | 1 | 126,494 | 40,637 | 126,494 | 40,637 |
| node-store | retained | 100 | remove-single | 1 / call | 1 | 337,553 | 251,841 | 337,553 | 251,841 |
| node-store | retained | 100 | scan-after-last | 1 / call | 1 | 113,173 | 27,491 | 113,173 | 27,491 |
| node-store | retained | 100 | scan-after-removed | 1 / call | 1 | 246,920 | 160,973 | 246,920 | 160,973 |
| node-store | retained | 100 | scan-middle | 1 / call | 1 | 236,792 | 150,845 | 236,792 | 150,845 |
| node-store | retained | 100 | scan-pages-256 | 100 / entry | 1 | 219,777 | 134,095 | 2,197.77 | 1,340.95 |
| node-store | retained | 100 | scan-pages-32 | 100 / entry | 1 | 261,512 | 175,830 | 2,615.12 | 1,758.30 |
| node-store | retained | 100 | scan-prefix | 1 / call | 1 | 234,682 | 148,735 | 234,682 | 148,735 |
| node-store | retained | 100 | scan-zero | 1 / call | 1 | 92,329 | 6,886 | 92,329 | 6,886 |
| node-store | retained | 10,000 | contains-batch | 32 / call | 1 | 1,704,873 | 1,618,819 | 53,277.28 | 50,588.09 |
| node-store | retained | 10,000 | contains-missing | 1 / call | 1 | 351,996 | 265,946 | 351,996 | 265,946 |
| node-store | retained | 10,000 | contains-single | 1 / call | 1 | 266,429 | 180,392 | 266,429 | 180,392 |
| node-store | retained | 10,000 | edit-batch | 32 / call | 1 | 4,241,076 | 4,154,996 | 132,533.62 | 129,843.62 |
| node-store | retained | 10,000 | edit-single | 1 / call | 1 | 618,485 | 532,405 | 618,485 | 532,405 |
| node-store | retained | 10,000 | get-batch | 32 / call | 1 | 1,720,158 | 1,634,104 | 53,754.94 | 51,065.75 |
| node-store | retained | 10,000 | get-missing | 1 / call | 1 | 352,092 | 266,042 | 352,092 | 266,042 |
| node-store | retained | 10,000 | get-single | 1 / call | 1 | 346,918 | 260,881 | 346,918 | 260,881 |
| node-store | retained | 10,000 | ids-full | 10,000 / entry | 1 | 15,200,414 | 15,114,377 | 1,520.04 | 1,511.44 |
| node-store | retained | 10,000 | ids-try-next | 10,000 / entry | 1 | 15,100,132 | 15,014,095 | 1,510.01 | 1,501.41 |
| node-store | retained | 10,000 | insert-batch | 32 / call | 1 | 2,524,455 | 2,438,374 | 78,889.22 | 76,199.19 |
| node-store | retained | 10,000 | insert-single | 1 / call | 1 | 865,076 | 778,623 | 865,076 | 778,623 |
| node-store | retained | 10,000 | is-empty | 1 / call | 1 | 97,438 | 11,754 | 97,438 | 11,754 |
| node-store | retained | 10,000 | iter-from-after-last | 1 / call | 1 | 361,689 | 275,652 | 361,689 | 275,652 |
| node-store | retained | 10,000 | iter-from-middle | 32 / entry | 1 | 383,416 | 297,379 | 11,981.75 | 9,293.09 |
| node-store | retained | 10,000 | iter-full | 10,000 / entry | 1 | 9,953,016 | 9,866,979 | 995.30 | 986.70 |
| node-store | retained | 10,000 | iter-ids-full | 10,000 / entry | 1 | 15,200,475 | 15,114,438 | 1,520.05 | 1,511.44 |
| node-store | retained | 10,000 | iter-try-next | 10,000 / entry | 1 | 9,852,772 | 9,766,735 | 985.28 | 976.67 |
| node-store | retained | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 15,100,106 | 15,014,069 | 1,510.01 | 1,501.41 |
| node-store | retained | 10,000 | len | 1 / call | 1 | 97,447 | 11,763 | 97,447 | 11,763 |
| node-store | retained | 10,000 | populate | 10,000 / entry | 20 | 540,019,572 | 538,301,707 | 54,001.96 | 53,830.17 |
| node-store | retained | 10,000 | remove-batch | 32 / call | 1 | 8,626,162 | 8,540,082 | 269,567.56 | 266,877.56 |
| node-store | retained | 10,000 | remove-missing | 1 / call | 1 | 368,774 | 282,694 | 368,774 | 282,694 |
| node-store | retained | 10,000 | remove-single | 1 / call | 1 | 1,108,260 | 1,022,180 | 1,108,260 | 1,022,180 |
| node-store | retained | 10,000 | scan-after-last | 1 / call | 1 | 360,737 | 274,700 | 360,737 | 274,700 |
| node-store | retained | 10,000 | scan-after-removed | 1 / call | 1 | 582,280 | 496,333 | 582,280 | 496,333 |
| node-store | retained | 10,000 | scan-middle | 1 / call | 1 | 495,090 | 409,167 | 495,090 | 409,167 |
| node-store | retained | 10,000 | scan-pages-256 | 10,000 / entry | 1 | 13,610,029 | 13,523,992 | 1,361.00 | 1,352.40 |
| node-store | retained | 10,000 | scan-pages-32 | 10,000 / entry | 1 | 17,695,715 | 17,609,678 | 1,769.57 | 1,760.97 |
| node-store | retained | 10,000 | scan-prefix | 1 / call | 1 | 311,360 | 225,424 | 311,360 | 225,424 |
| node-store | retained | 10,000 | scan-zero | 1 / call | 1 | 92,821 | 7,137 | 92,821 | 7,137 |
| node-store | retained | 100,000 | contains-batch | 32 / call | 1 | 4,510,610 | 4,424,559 | 140,956.56 | 138,267.47 |
| node-store | retained | 100,000 | contains-missing | 1 / call | 1 | 269,380 | 183,311 | 269,380 | 183,311 |
| node-store | retained | 100,000 | contains-single | 1 / call | 1 | 343,709 | 257,669 | 343,709 | 257,669 |
| node-store | retained | 100,000 | edit-batch | 32 / call | 1 | 12,326,109 | 12,240,025 | 385,190.91 | 382,500.78 |
| node-store | retained | 100,000 | edit-single | 1 / call | 1 | 695,805 | 609,735 | 695,805 | 609,735 |
| node-store | retained | 100,000 | get-batch | 32 / call | 1 | 6,525,895 | 6,439,844 | 203,934.22 | 201,245.12 |
| node-store | retained | 100,000 | get-missing | 1 / call | 1 | 269,485 | 183,416 | 269,485 | 183,416 |
| node-store | retained | 100,000 | get-single | 1 / call | 1 | 424,207 | 338,167 | 424,207 | 338,167 |
| node-store | retained | 100,000 | ids-full | 100,000 / entry | 1 | 149,769,318 | 149,683,278 | 1,497.69 | 1,496.83 |
| node-store | retained | 100,000 | ids-try-next | 100,000 / entry | 1 | 148,769,159 | 148,683,119 | 1,487.69 | 1,486.83 |
| node-store | retained | 100,000 | insert-batch | 32 / call | 1 | 2,537,532 | 2,451,451 | 79,297.88 | 76,607.84 |
| node-store | retained | 100,000 | insert-single | 1 / call | 1 | 855,514 | 769,081 | 855,514 | 769,081 |
| node-store | retained | 100,000 | is-empty | 1 / call | 1 | 97,422 | 11,735 | 97,422 | 11,735 |
| node-store | retained | 100,000 | iter-from-after-last | 1 / call | 1 | 281,706 | 195,666 | 281,706 | 195,666 |
| node-store | retained | 100,000 | iter-from-middle | 32 / entry | 1 | 463,370 | 377,330 | 14,480.31 | 11,791.56 |
| node-store | retained | 100,000 | iter-full | 100,000 / entry | 1 | 97,288,795 | 97,202,755 | 972.89 | 972.03 |
| node-store | retained | 100,000 | iter-ids-full | 100,000 / entry | 1 | 149,769,379 | 149,683,339 | 1,497.69 | 1,496.83 |
| node-store | retained | 100,000 | iter-try-next | 100,000 / entry | 1 | 96,289,114 | 96,203,074 | 962.89 | 962.03 |
| node-store | retained | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 148,769,133 | 148,683,093 | 1,487.69 | 1,486.83 |
| node-store | retained | 100,000 | len | 1 / call | 1 | 97,431 | 11,744 | 97,431 | 11,744 |
| node-store | retained | 100,000 | populate | 100,000 / entry | 196 | 5,528,359,884 | 5,511,535,312 | 55,283.60 | 55,115.35 |
| node-store | retained | 100,000 | remove-batch | 32 / call | 1 | 25,088,799 | 25,002,715 | 784,024.97 | 781,334.84 |
| node-store | retained | 100,000 | remove-missing | 1 / call | 1 | 288,943 | 202,844 | 288,943 | 202,844 |
| node-store | retained | 100,000 | remove-single | 1 / call | 1 | 1,756,063 | 1,669,993 | 1,756,063 | 1,669,993 |
| node-store | retained | 100,000 | scan-after-last | 1 / call | 1 | 280,865 | 194,825 | 280,865 | 194,825 |
| node-store | retained | 100,000 | scan-after-removed | 1 / call | 1 | 499,609 | 413,662 | 499,609 | 413,662 |
| node-store | retained | 100,000 | scan-middle | 1 / call | 1 | 575,679 | 489,781 | 575,679 | 489,781 |
| node-store | retained | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 134,610,446 | 134,524,406 | 1,346.10 | 1,345.24 |
| node-store | retained | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 175,334,915 | 175,248,875 | 1,753.35 | 1,752.49 |
| node-store | retained | 100,000 | scan-prefix | 1 / call | 1 | 326,136 | 240,238 | 326,136 | 240,238 |
| node-store | retained | 100,000 | scan-zero | 1 / call | 1 | 92,805 | 7,118 | 92,805 | 7,118 |
| node-store | stable | 100 | contains-batch | 32 / call | 1 | 626,587 | 540,431 | 19,580.84 | 16,888.47 |
| node-store | stable | 100 | contains-missing | 1 / call | 1 | 198,223 | 112,057 | 198,223 | 112,057 |
| node-store | stable | 100 | contains-single | 1 / call | 1 | 192,723 | 106,567 | 192,723 | 106,567 |
| node-store | stable | 100 | edit-batch | 32 / call | 1 | 2,057,983 | 1,971,797 | 64,311.97 | 61,618.66 |
| node-store | stable | 100 | edit-single | 1 / call | 1 | 389,509 | 303,323 | 389,509 | 303,323 |
| node-store | stable | 100 | get-batch | 32 / call | 1 | 666,280 | 580,124 | 20,821.25 | 18,128.88 |
| node-store | stable | 100 | get-missing | 1 / call | 1 | 198,328 | 112,162 | 198,328 | 112,162 |
| node-store | stable | 100 | get-single | 1 / call | 1 | 193,325 | 107,169 | 193,325 | 107,169 |
| node-store | stable | 100 | ids-full | 100 / entry | 1 | 336,242 | 250,086 | 3,362.42 | 2,500.86 |
| node-store | stable | 100 | ids-try-next | 100 / entry | 1 | 334,849 | 248,693 | 3,348.49 | 2,486.93 |
| node-store | stable | 100 | insert-batch | 32 / call | 1 | 2,166,855 | 2,080,299 | 67,714.22 | 65,009.34 |
| node-store | stable | 100 | insert-single | 1 / call | 1 | 391,408 | 305,103 | 391,408 | 305,103 |
| node-store | stable | 100 | is-empty | 1 / call | 1 | 178,064 | 92,399 | 178,064 | 92,399 |
| node-store | stable | 100 | iter-from-after-last | 1 / call | 1 | 204,316 | 118,160 | 204,316 | 118,160 |
| node-store | stable | 100 | iter-from-middle | 32 / entry | 1 | 237,438 | 151,282 | 7,419.94 | 4,727.56 |
| node-store | stable | 100 | iter-full | 100 / entry | 1 | 284,535 | 198,379 | 2,845.35 | 1,983.79 |
| node-store | stable | 100 | iter-ids-full | 100 / entry | 1 | 336,303 | 250,147 | 3,363.03 | 2,501.47 |
| node-store | stable | 100 | iter-try-next | 100 / entry | 1 | 283,180 | 197,024 | 2,831.80 | 1,970.24 |
| node-store | stable | 100 | iter-try-next-id | 100 / entry | 1 | 334,823 | 248,667 | 3,348.23 | 2,486.67 |
| node-store | stable | 100 | len | 1 / call | 1 | 178,073 | 92,408 | 178,073 | 92,408 |
| node-store | stable | 100 | populate | 100 / entry | 1 | 5,444,237 | 5,358,049 | 54,442.37 | 53,580.49 |
| node-store | stable | 100 | remove-batch | 32 / call | 1 | 3,029,391 | 2,943,205 | 94,668.47 | 91,975.16 |
| node-store | stable | 100 | remove-missing | 1 / call | 1 | 216,443 | 130,247 | 216,443 | 130,247 |
| node-store | stable | 100 | remove-single | 1 / call | 1 | 513,572 | 427,386 | 513,572 | 427,386 |
| node-store | stable | 100 | scan-after-last | 1 / call | 1 | 203,345 | 117,189 | 203,345 | 117,189 |
| node-store | stable | 100 | scan-after-removed | 1 / call | 1 | 357,671 | 271,374 | 357,671 | 271,374 |
| node-store | stable | 100 | scan-middle | 1 / call | 1 | 350,997 | 264,700 | 350,997 | 264,700 |
| node-store | stable | 100 | scan-pages-256 | 100 / entry | 1 | 328,384 | 242,228 | 3,283.84 | 2,422.28 |
| node-store | stable | 100 | scan-pages-32 | 100 / entry | 1 | 392,039 | 305,883 | 3,920.39 | 3,058.83 |
| node-store | stable | 100 | scan-prefix | 1 / call | 1 | 337,885 | 251,588 | 337,885 | 251,588 |
| node-store | stable | 100 | scan-zero | 1 / call | 1 | 173,336 | 87,671 | 173,336 | 87,671 |
| node-store | stable | 10,000 | contains-batch | 32 / call | 1 | 1,406,427 | 1,320,034 | 43,950.84 | 41,251.06 |
| node-store | stable | 10,000 | contains-missing | 1 / call | 1 | 205,420 | 118,993 | 205,420 | 118,993 |
| node-store | stable | 10,000 | contains-single | 1 / call | 1 | 200,147 | 113,728 | 200,147 | 113,728 |
| node-store | stable | 10,000 | edit-batch | 32 / call | 1 | 5,090,684 | 5,004,251 | 159,083.88 | 156,382.84 |
| node-store | stable | 10,000 | edit-single | 1 / call | 1 | 723,401 | 636,946 | 723,401 | 636,946 |
| node-store | stable | 10,000 | get-batch | 32 / call | 1 | 1,446,120 | 1,359,727 | 45,191.25 | 42,491.47 |
| node-store | stable | 10,000 | get-missing | 1 / call | 1 | 205,525 | 119,098 | 205,525 | 119,098 |
| node-store | stable | 10,000 | get-single | 1 / call | 1 | 200,749 | 114,330 | 200,749 | 114,330 |
| node-store | stable | 10,000 | ids-full | 10,000 / entry | 1 | 15,781,379 | 15,695,078 | 1,578.14 | 1,569.51 |
| node-store | stable | 10,000 | ids-try-next | 10,000 / entry | 1 | 15,680,990 | 15,594,689 | 1,568.10 | 1,559.47 |
| node-store | stable | 10,000 | insert-batch | 32 / call | 1 | 2,951,322 | 2,864,885 | 92,228.81 | 89,527.66 |
| node-store | stable | 10,000 | insert-single | 1 / call | 1 | 955,245 | 868,557 | 955,245 | 868,557 |
| node-store | stable | 10,000 | is-empty | 1 / call | 1 | 178,767 | 92,744 | 178,767 | 92,744 |
| node-store | stable | 10,000 | iter-from-after-last | 1 / call | 1 | 215,416 | 128,997 | 215,416 | 128,997 |
| node-store | stable | 10,000 | iter-from-middle | 32 / entry | 1 | 398,673 | 312,254 | 12,458.53 | 9,757.94 |
| node-store | stable | 10,000 | iter-full | 10,000 / entry | 1 | 10,479,326 | 10,393,025 | 1,047.93 | 1,039.30 |
| node-store | stable | 10,000 | iter-ids-full | 10,000 / entry | 1 | 15,781,440 | 15,695,139 | 1,578.14 | 1,569.51 |
| node-store | stable | 10,000 | iter-try-next | 10,000 / entry | 1 | 10,378,975 | 10,292,674 | 1,037.90 | 1,029.27 |
| node-store | stable | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 15,680,964 | 15,594,663 | 1,568.10 | 1,559.47 |
| node-store | stable | 10,000 | len | 1 / call | 1 | 178,776 | 92,753 | 178,776 | 92,753 |
| node-store | stable | 10,000 | populate | 10,000 / entry | 20 | 639,350,727 | 637,628,585 | 63,935.07 | 63,762.86 |
| node-store | stable | 10,000 | remove-batch | 32 / call | 1 | 9,586,150 | 9,499,742 | 299,567.19 | 296,866.94 |
| node-store | stable | 10,000 | remove-missing | 1 / call | 1 | 222,655 | 136,198 | 222,655 | 136,198 |
| node-store | stable | 10,000 | remove-single | 1 / call | 1 | 1,223,916 | 1,137,461 | 1,223,916 | 1,137,461 |
| node-store | stable | 10,000 | scan-after-last | 1 / call | 1 | 214,466 | 128,047 | 214,466 | 128,047 |
| node-store | stable | 10,000 | scan-after-removed | 1 / call | 1 | 506,530 | 420,362 | 506,530 | 420,362 |
| node-store | stable | 10,000 | scan-middle | 1 / call | 1 | 515,869 | 429,573 | 515,869 | 429,573 |
| node-store | stable | 10,000 | scan-pages-256 | 10,000 / entry | 1 | 16,121,684 | 16,035,383 | 1,612.17 | 1,603.54 |
| node-store | stable | 10,000 | scan-pages-32 | 10,000 / entry | 1 | 23,098,889 | 23,012,588 | 2,309.89 | 2,301.26 |
| node-store | stable | 10,000 | scan-prefix | 1 / call | 1 | 340,560 | 254,392 | 340,560 | 254,392 |
| node-store | stable | 10,000 | scan-zero | 1 / call | 1 | 174,045 | 88,007 | 174,045 | 88,007 |
| node-store | stable | 100,000 | contains-batch | 32 / call | 1 | 851,120 | 764,857 | 26,597.50 | 23,901.78 |
| node-store | stable | 100,000 | contains-missing | 1 / call | 1 | 203,133 | 116,706 | 203,133 | 116,706 |
| node-store | stable | 100,000 | contains-single | 1 / call | 1 | 197,201 | 110,795 | 197,201 | 110,795 |
| node-store | stable | 100,000 | edit-batch | 32 / call | 1 | 13,100,301 | 13,013,855 | 409,384.41 | 406,682.97 |
| node-store | stable | 100,000 | edit-single | 1 / call | 1 | 800,867 | 714,545 | 800,867 | 714,545 |
| node-store | stable | 100,000 | get-batch | 32 / call | 1 | 890,813 | 804,550 | 27,837.91 | 25,142.19 |
| node-store | stable | 100,000 | get-missing | 1 / call | 1 | 203,238 | 116,811 | 203,238 | 116,811 |
| node-store | stable | 100,000 | get-single | 1 / call | 1 | 198,148 | 111,742 | 198,148 | 111,742 |
| node-store | stable | 100,000 | ids-full | 100,000 / entry | 1 | 154,761,251 | 154,674,845 | 1,547.61 | 1,546.75 |
| node-store | stable | 100,000 | ids-try-next | 100,000 / entry | 1 | 153,760,952 | 153,674,546 | 1,537.61 | 1,536.75 |
| node-store | stable | 100,000 | insert-batch | 32 / call | 1 | 3,037,357 | 2,950,706 | 94,917.41 | 92,209.56 |
| node-store | stable | 100,000 | insert-single | 1 / call | 1 | 953,401 | 866,608 | 953,401 | 866,608 |
| node-store | stable | 100,000 | is-empty | 1 / call | 1 | 178,560 | 92,641 | 178,560 | 92,641 |
| node-store | stable | 100,000 | iter-from-after-last | 1 / call | 1 | 215,440 | 129,148 | 215,440 | 129,148 |
| node-store | stable | 100,000 | iter-from-middle | 32 / entry | 1 | 397,858 | 311,566 | 12,433.06 | 9,736.44 |
| node-store | stable | 100,000 | iter-full | 100,000 / entry | 1 | 101,731,041 | 101,644,635 | 1,017.31 | 1,016.45 |
| node-store | stable | 100,000 | iter-ids-full | 100,000 / entry | 1 | 154,761,312 | 154,674,906 | 1,547.61 | 1,546.75 |
| node-store | stable | 100,000 | iter-try-next | 100,000 / entry | 1 | 100,730,555 | 100,644,149 | 1,007.31 | 1,006.44 |
| node-store | stable | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 153,760,926 | 153,674,520 | 1,537.61 | 1,536.75 |
| node-store | stable | 100,000 | len | 1 / call | 1 | 178,569 | 92,650 | 178,569 | 92,650 |
| node-store | stable | 100,000 | populate | 100,000 / entry | 196 | 6,565,836,907 | 6,548,957,717 | 65,658.37 | 65,489.58 |
| node-store | stable | 100,000 | remove-batch | 32 / call | 1 | 23,755,234 | 23,668,922 | 742,351.06 | 739,653.81 |
| node-store | stable | 100,000 | remove-missing | 1 / call | 1 | 223,101 | 136,661 | 223,101 | 136,661 |
| node-store | stable | 100,000 | remove-single | 1 / call | 1 | 1,872,501 | 1,786,065 | 1,872,501 | 1,786,065 |
| node-store | stable | 100,000 | scan-after-last | 1 / call | 1 | 214,370 | 127,964 | 214,370 | 127,964 |
| node-store | stable | 100,000 | scan-after-removed | 1 / call | 1 | 522,036 | 435,868 | 522,036 | 435,868 |
| node-store | stable | 100,000 | scan-middle | 1 / call | 1 | 510,508 | 424,359 | 510,508 | 424,359 |
| node-store | stable | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 158,929,196 | 158,842,790 | 1,589.29 | 1,588.43 |
| node-store | stable | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 227,027,599 | 226,941,193 | 2,270.28 | 2,269.41 |
| node-store | stable | 100,000 | scan-prefix | 1 / call | 1 | 344,369 | 258,220 | 344,369 | 258,220 |
| node-store | stable | 100,000 | scan-zero | 1 / call | 1 | 173,832 | 87,913 | 173,832 | 87,913 |
| radix-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 8,474,778 | 8,389,004 | 84,747.78 | 83,890.04 |
| radix-map | retained | 100 | clear_step32 | 32 / entries | 1 | 3,002,637 | 2,916,863 | 93,832.41 | 91,151.97 |
| radix-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 178,824 | 93,381 | 178,824 | 93,381 |
| radix-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 178,084 | 92,641 | 178,084 | 92,641 |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 188,810 | 102,983 | 62,936.67 | 34,327.67 |
| radix-map | retained | 100 | corpus32_longest_prefix | 1 / calls | 1 | 191,593 | 105,766 | 191,593 | 105,766 |
| radix-map | retained | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 634,547 | 546,692 | 24,405.65 | 21,026.62 |
| radix-map | retained | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 552,403 | 464,840 | 27,620.15 | 23,242 |
| radix-map | retained | 100 | corpus32_range | 15 / auxiliary entries | 1 | 453,331 | 366,202 | 30,222.07 | 24,413.47 |
| radix-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 436,425 | 350,982 | 4,364.25 | 3,509.82 |
| radix-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 1,155,175 | 1,065,426 | 11,551.75 | 10,654.26 |
| radix-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 380,711 | 294,937 | 380,711 | 294,937 |
| radix-map | retained | 100 | first | 1 / calls | 1 | 202,837 | 117,027 | 202,837 | 117,027 |
| radix-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 446,276 | 359,065 | 13,946.12 | 11,220.78 |
| radix-map | retained | 100 | get_hit_single | 1 / calls | 1 | 181,672 | 95,845 | 181,672 | 95,845 |
| radix-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 234,710 | 149,267 | 7,334.69 | 4,664.59 |
| radix-map | retained | 100 | get_miss_single | 1 / calls | 1 | 178,153 | 92,710 | 178,153 | 92,710 |
| radix-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 378,087 | 292,313 | 378,087 | 292,313 |
| radix-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,834,638 | 1,749,248 | 57,332.44 | 54,664 |
| radix-map | retained | 100 | insert_new_single | 1 / calls | 1 | 394,310 | 308,920 | 394,310 | 308,920 |
| radix-map | retained | 100 | is_empty | 1 / calls | 1 | 96,923 | 11,480 | 96,923 | 11,480 |
| radix-map | retained | 100 | iter_full | 100 / entries | 1 | 1,161,819 | 1,072,070 | 11,618.19 | 10,720.70 |
| radix-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 447,696 | 360,478 | 13,990.50 | 11,264.94 |
| radix-map | retained | 100 | keys_full | 100 / entries | 1 | 436,709 | 351,266 | 4,367.09 | 3,512.66 |
| radix-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 434,184 | 348,741 | 4,341.84 | 3,487.41 |
| radix-map | retained | 100 | last | 1 / calls | 1 | 199,387 | 113,560 | 199,387 | 113,560 |
| radix-map | retained | 100 | len | 1 / calls | 1 | 96,910 | 11,467 | 96,910 | 11,467 |
| radix-map | retained | 100 | longest_prefix_hit | 1 / calls | 1 | 183,108 | 97,281 | 183,108 | 97,281 |
| radix-map | retained | 100 | longest_prefix_miss | 1 / calls | 1 | 177,662 | 92,219 | 177,662 | 92,219 |
| radix-map | retained | 100 | new_empty | 1 / calls | 1 | 405,640 | 318,365 | 405,640 | 318,365 |
| radix-map | retained | 100 | page_first32 | 32 / entries | 1 | 458,159 | 370,941 | 14,317.47 | 11,591.91 |
| radix-map | retained | 100 | page_seek75_next32 | 24 / entries | 1 | 449,660 | 362,737 | 18,735.83 | 15,114.04 |
| radix-map | retained | 100 | populate | 100 / entry | 1 | 3,966,511 | 3,880,898 | 39,665.11 | 38,808.98 |
| radix-map | retained | 100 | prefix_iter_group | 100 / entries | 1 | 1,278,470 | 1,188,721 | 12,784.70 | 11,887.21 |
| radix-map | retained | 100 | prefix_miss | 1 / calls | 1 | 216,276 | 130,833 | 216,276 | 130,833 |
| radix-map | retained | 100 | prefix_page32 | 32 / entries | 1 | 496,095 | 408,877 | 15,502.97 | 12,777.41 |
| radix-map | retained | 100 | put_existing_single | 1 / calls | 1 | 377,374 | 291,600 | 377,374 | 291,600 |
| radix-map | retained | 100 | put_new_single | 1 / calls | 1 | 393,597 | 308,207 | 393,597 | 308,207 |
| radix-map | retained | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 486,521 | 399,703 | 19,460.84 | 15,988.12 |
| radix-map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 490,520 | 403,722 | 19,620.80 | 16,148.88 |
| radix-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 397,941 | 312,167 | 397,941 | 312,167 |
| radix-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 192,824 | 107,434 | 192,824 | 107,434 |
| radix-map | retained | 100 | storage | 1 / calls | 1 | 95,548 | 10,105 | 95,548 | 10,105 |
| radix-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 380,698 | 294,924 | 380,698 | 294,924 |
| radix-map | retained | 100 | swap_new_single | 1 / calls | 1 | 395,672 | 310,282 | 395,672 | 310,282 |
| radix-map | retained | 100 | take_hit_single | 1 / calls | 1 | 400,555 | 314,781 | 400,555 | 314,781 |
| radix-map | retained | 100 | take_miss_single | 1 / calls | 1 | 176,233 | 90,843 | 176,233 | 90,843 |
| radix-map | retained | 100 | try_next_full | 100 / entries | 1 | 1,159,782 | 1,070,033 | 11,597.82 | 10,700.33 |
| radix-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 433,868 | 348,425 | 4,338.68 | 3,484.25 |
| radix-map | retained | 100 | values_full | 100 / entries | 1 | 1,155,541 | 1,065,792 | 11,555.41 | 10,657.92 |
| radix-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 1,153,701 | 1,063,952 | 11,537.01 | 10,639.52 |
| radix-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 1,160,668,474 | 1,159,810,745 | 116,066.85 | 115,981.07 |
| radix-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 8,165,500 | 8,079,726 | 255,171.88 | 252,491.44 |
| radix-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 339,787 | 254,344 | 339,787 | 254,344 |
| radix-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 179,179 | 93,736 | 179,179 | 93,736 |
| radix-map | retained | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 188,733 | 102,927 | 62,911 | 34,309 |
| radix-map | retained | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 191,392 | 105,586 | 191,392 | 105,586 |
| radix-map | retained | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 633,754 | 545,999 | 24,375.15 | 20,999.96 |
| radix-map | retained | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 551,635 | 464,181 | 27,581.75 | 23,209.05 |
| radix-map | retained | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 452,129 | 365,439 | 30,141.93 | 24,362.60 |
| radix-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 31,335,728 | 31,250,285 | 3,133.57 | 3,125.03 |
| radix-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 95,421,389 | 95,328,493 | 9,542.14 | 9,532.85 |
| radix-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 871,476 | 785,702 | 871,476 | 785,702 |
| radix-map | retained | 10,000 | first | 1 / calls | 1 | 372,612 | 286,698 | 372,612 | 286,698 |
| radix-map | retained | 10,000 | get_hit_batch32 | 32 / keys | 1 | 2,944,227 | 2,856,857 | 92,007.09 | 89,276.78 |
| radix-map | retained | 10,000 | get_hit_single | 1 / calls | 1 | 342,635 | 256,808 | 342,635 | 256,808 |
| radix-map | retained | 10,000 | get_miss_batch32 | 32 / keys | 1 | 270,631 | 185,188 | 8,457.22 | 5,787.12 |
| radix-map | retained | 10,000 | get_miss_single | 1 / calls | 1 | 179,248 | 93,805 | 179,248 | 93,805 |
| radix-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 867,433 | 781,659 | 867,433 | 781,659 |
| radix-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 2,319,918 | 2,234,150 | 72,497.44 | 69,817.19 |
| radix-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 966,161 | 880,300 | 966,161 | 880,300 |
| radix-map | retained | 10,000 | is_empty | 1 / calls | 1 | 97,043 | 11,600 | 97,043 | 11,600 |
| radix-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 93,835,033 | 93,742,137 | 9,383.50 | 9,374.21 |
| radix-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 2,217,423 | 2,130,194 | 69,294.47 | 66,568.56 |
| radix-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 29,089,612 | 29,004,169 | 2,908.96 | 2,900.42 |
| radix-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 31,125,587 | 31,040,144 | 3,112.56 | 3,104.01 |
| radix-map | retained | 10,000 | last | 1 / calls | 1 | 271,991 | 186,164 | 271,991 | 186,164 |
| radix-map | retained | 10,000 | len | 1 / calls | 1 | 97,030 | 11,587 | 97,030 | 11,587 |
| radix-map | retained | 10,000 | longest_prefix_hit | 1 / calls | 1 | 343,962 | 258,135 | 343,962 | 258,135 |
| radix-map | retained | 10,000 | longest_prefix_miss | 1 / calls | 1 | 178,759 | 93,316 | 178,759 | 93,316 |
| radix-map | retained | 10,000 | new_empty | 1 / calls | 1 | 565,550 | 478,275 | 565,550 | 478,275 |
| radix-map | retained | 10,000 | page_first32 | 32 / entries | 1 | 2,228,588 | 2,141,270 | 69,643.38 | 66,914.69 |
| radix-map | retained | 10,000 | page_seek75_next32 | 32 / entries | 1 | 2,796,453 | 2,709,115 | 87,389.16 | 84,659.84 |
| radix-map | retained | 10,000 | populate | 10,000 / entry | 20 | 655,838,181 | 654,128,248 | 65,583.82 | 65,412.82 |
| radix-map | retained | 10,000 | prefix_iter_group | 256 / entries | 1 | 7,406,174 | 7,313,884 | 28,930.37 | 28,569.86 |
| radix-map | retained | 10,000 | prefix_miss | 1 / calls | 1 | 195,038 | 109,595 | 195,038 | 109,595 |
| radix-map | retained | 10,000 | prefix_page32 | 32 / entries | 1 | 2,539,147 | 2,452,119 | 79,348.34 | 76,628.72 |
| radix-map | retained | 10,000 | put_existing_single | 1 / calls | 1 | 866,720 | 780,946 | 866,720 | 780,946 |
| radix-map | retained | 10,000 | put_new_single | 1 / calls | 1 | 965,448 | 879,587 | 965,448 | 879,587 |
| radix-map | retained | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 2,756,812 | 2,669,584 | 86,150.38 | 83,424.50 |
| radix-map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 2,766,268 | 2,678,950 | 86,445.88 | 83,717.19 |
| radix-map | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 748,182 | 662,408 | 748,182 | 662,408 |
| radix-map | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 186,447 | 101,057 | 186,447 | 101,057 |
| radix-map | retained | 10,000 | storage | 1 / calls | 1 | 95,548 | 10,105 | 95,548 | 10,105 |
| radix-map | retained | 10,000 | swap_existing_single | 1 / calls | 1 | 871,463 | 785,689 | 871,463 | 785,689 |
| radix-map | retained | 10,000 | swap_new_single | 1 / calls | 1 | 968,618 | 882,757 | 968,618 | 882,757 |
| radix-map | retained | 10,000 | take_hit_single | 1 / calls | 1 | 752,215 | 666,441 | 752,215 | 666,441 |
| radix-map | retained | 10,000 | take_miss_single | 1 / calls | 1 | 177,328 | 91,938 | 177,328 | 91,938 |
| radix-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 93,674,596 | 93,581,700 | 9,367.46 | 9,358.17 |
| radix-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 31,125,271 | 31,039,828 | 3,112.53 | 3,103.98 |
| radix-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 93,175,355 | 93,082,459 | 9,317.54 | 9,308.25 |
| radix-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 95,320,915 | 95,228,019 | 9,532.09 | 9,522.80 |
| radix-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 23,168,183,983 | 23,159,778,142 | 231,681.84 | 231,597.78 |
| radix-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 12,083,097 | 11,997,323 | 377,596.78 | 374,916.34 |
| radix-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 340,410 | 254,967 | 340,410 | 254,967 |
| radix-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 259,670 | 174,227 | 259,670 | 174,227 |
| radix-map | retained | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 268,751 | 182,945 | 89,583.67 | 60,981.67 |
| radix-map | retained | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 271,410 | 185,604 | 271,410 | 185,604 |
| radix-map | retained | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 714,060 | 626,305 | 27,463.85 | 24,088.65 |
| radix-map | retained | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 631,878 | 544,424 | 31,593.90 | 27,221.20 |
| radix-map | retained | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 532,318 | 445,628 | 35,487.87 | 29,708.53 |
| radix-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 311,494,426 | 311,408,983 | 3,114.94 | 3,114.09 |
| radix-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 939,639,979 | 939,547,547 | 9,396.40 | 9,395.48 |
| radix-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 1,048,952 | 963,178 | 1,048,952 | 963,178 |
| radix-map | retained | 100,000 | first | 1 / calls | 1 | 389,751 | 303,924 | 389,751 | 303,924 |
| radix-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 5,142,632 | 5,055,510 | 160,707.25 | 157,984.69 |
| radix-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 343,249 | 257,422 | 343,249 | 257,422 |
| radix-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 366,343 | 280,900 | 11,448.22 | 8,778.12 |
| radix-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 259,739 | 174,296 | 259,739 | 174,296 |
| radix-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 1,044,255 | 958,481 | 1,044,255 | 958,481 |
| radix-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 4,174,973 | 4,089,583 | 130,467.91 | 127,799.47 |
| radix-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 1,160,918 | 1,075,528 | 1,160,918 | 1,075,528 |
| radix-map | retained | 100,000 | is_empty | 1 / calls | 1 | 97,043 | 11,600 | 97,043 | 11,600 |
| radix-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 946,239,817 | 946,147,385 | 9,462.40 | 9,461.47 |
| radix-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 3,049,043 | 2,961,808 | 95,282.59 | 92,556.50 |
| radix-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 311,494,504 | 311,409,061 | 3,114.95 | 3,114.09 |
| radix-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 309,394,285 | 309,308,842 | 3,093.94 | 3,093.09 |
| radix-map | retained | 100,000 | last | 1 / calls | 1 | 378,951 | 293,124 | 378,951 | 293,124 |
| radix-map | retained | 100,000 | len | 1 / calls | 1 | 97,030 | 11,587 | 97,030 | 11,587 |
| radix-map | retained | 100,000 | longest_prefix_hit | 1 / calls | 1 | 344,578 | 258,751 | 344,578 | 258,751 |
| radix-map | retained | 100,000 | longest_prefix_miss | 1 / calls | 1 | 259,252 | 173,809 | 259,252 | 173,809 |
| radix-map | retained | 100,000 | new_empty | 1 / calls | 1 | 565,640 | 478,365 | 565,640 | 478,365 |
| radix-map | retained | 100,000 | page_first32 | 32 / entries | 1 | 3,051,296 | 2,964,435 | 95,353 | 92,638.59 |
| radix-map | retained | 100,000 | page_seek75_next32 | 32 / entries | 1 | 3,577,486 | 3,490,535 | 111,796.44 | 109,079.22 |
| radix-map | retained | 100,000 | populate | 100,000 / entry | 196 | 13,417,064,300 | 13,400,300,790 | 134,170.64 | 134,003.01 |
| radix-map | retained | 100,000 | prefix_iter_group | 256 / entries | 1 | 21,628,257 | 21,535,935 | 84,485.38 | 84,124.75 |
| radix-map | retained | 100,000 | prefix_miss | 1 / calls | 1 | 105,155 | 19,712 | 105,155 | 19,712 |
| radix-map | retained | 100,000 | prefix_page32 | 32 / entries | 1 | 3,472,721 | 3,386,032 | 108,522.53 | 105,813.50 |
| radix-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 1,043,542 | 957,768 | 1,043,542 | 957,768 |
| radix-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 1,160,205 | 1,074,815 | 1,160,205 | 1,074,815 |
| radix-map | retained | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 3,499,080 | 3,411,840 | 109,346.25 | 106,620 |
| radix-map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 3,502,458 | 3,415,597 | 109,451.81 | 106,737.41 |
| radix-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 948,873 | 863,099 | 948,873 | 863,099 |
| radix-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 293,533 | 208,143 | 293,533 | 208,143 |
| radix-map | retained | 100,000 | storage | 1 / calls | 1 | 95,548 | 10,105 | 95,548 | 10,105 |
| radix-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 1,048,939 | 963,165 | 1,048,939 | 963,165 |
| radix-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 1,163,866 | 1,078,476 | 1,163,866 | 1,078,476 |
| radix-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 953,560 | 867,786 | 953,560 | 867,786 |
| radix-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 257,819 | 172,429 | 257,819 | 172,429 |
| radix-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 944,639,380 | 944,546,948 | 9,446.39 | 9,445.47 |
| radix-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 309,393,969 | 309,308,526 | 3,093.94 | 3,093.09 |
| radix-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 939,640,139 | 939,547,707 | 9,396.40 | 9,395.48 |
| radix-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 938,639,505 | 938,547,073 | 9,386.40 | 9,385.47 |
| radix-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 9,541,903 | 9,455,790 | 95,419.03 | 94,557.90 |
| radix-map | stable | 100 | clear_step32 | 32 / entries | 1 | 3,494,408 | 3,408,295 | 109,200.25 | 106,509.22 |
| radix-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 185,438 | 99,645 | 185,438 | 99,645 |
| radix-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 184,538 | 98,745 | 184,538 | 98,745 |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 271,980 | 185,931 | 90,660 | 61,977 |
| radix-map | stable | 100 | corpus32_longest_prefix | 1 / calls | 1 | 277,828 | 191,779 | 277,828 | 191,779 |
| radix-map | stable | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 734,766 | 646,674 | 28,260.23 | 24,872.08 |
| radix-map | stable | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 652,187 | 564,217 | 32,609.35 | 28,210.85 |
| radix-map | stable | 100 | corpus32_range | 15 / auxiliary entries | 1 | 547,984 | 460,494 | 36,532.27 | 30,699.60 |
| radix-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 458,879 | 373,086 | 4,588.79 | 3,730.86 |
| radix-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 1,271,848 | 1,182,040 | 12,718.48 | 11,820.40 |
| radix-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 548,176 | 462,063 | 548,176 | 462,063 |
| radix-map | stable | 100 | first | 1 / calls | 1 | 209,160 | 123,248 | 209,160 | 123,248 |
| radix-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 674,052 | 586,750 | 21,064.12 | 18,335.94 |
| radix-map | stable | 100 | get_hit_single | 1 / calls | 1 | 268,232 | 182,066 | 268,232 | 182,066 |
| radix-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 389,623 | 303,830 | 12,175.72 | 9,494.69 |
| radix-map | stable | 100 | get_miss_single | 1 / calls | 1 | 184,607 | 98,814 | 184,607 | 98,814 |
| radix-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 541,056 | 454,943 | 541,056 | 454,943 |
| radix-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 2,008,377 | 1,922,637 | 62,761.78 | 60,082.41 |
| radix-map | stable | 100 | insert_new_single | 1 / calls | 1 | 556,455 | 470,715 | 556,455 | 470,715 |
| radix-map | stable | 100 | is_empty | 1 / calls | 1 | 177,866 | 92,201 | 177,866 | 92,201 |
| radix-map | stable | 100 | iter_full | 100 / entries | 1 | 1,278,492 | 1,188,684 | 12,784.92 | 11,886.84 |
| radix-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 543,497 | 456,216 | 16,984.28 | 14,256.75 |
| radix-map | stable | 100 | keys_full | 100 / entries | 1 | 459,163 | 373,370 | 4,591.63 | 3,733.70 |
| radix-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 456,638 | 370,845 | 4,566.38 | 3,708.45 |
| radix-map | stable | 100 | last | 1 / calls | 1 | 205,947 | 119,781 | 205,947 | 119,781 |
| radix-map | stable | 100 | len | 1 / calls | 1 | 177,853 | 92,188 | 177,853 | 92,188 |
| radix-map | stable | 100 | longest_prefix_hit | 1 / calls | 1 | 269,668 | 183,502 | 269,668 | 183,502 |
| radix-map | stable | 100 | longest_prefix_miss | 1 / calls | 1 | 184,116 | 98,323 | 184,116 | 98,323 |
| radix-map | stable | 100 | new_empty | 1 / calls | 1 | 566,405 | 478,908 | 566,405 | 478,908 |
| radix-map | stable | 100 | page_first32 | 32 / entries | 1 | 554,240 | 466,679 | 17,320 | 14,583.72 |
| radix-map | stable | 100 | page_seek75_next32 | 24 / entries | 1 | 543,433 | 456,179 | 22,643.04 | 19,007.46 |
| radix-map | stable | 100 | populate | 100 / entry | 1 | 4,042,767 | 3,956,696 | 40,427.67 | 39,566.96 |
| radix-map | stable | 100 | prefix_iter_group | 100 / entries | 1 | 1,395,147 | 1,305,339 | 13,951.47 | 13,053.39 |
| radix-map | stable | 100 | prefix_miss | 1 / calls | 1 | 222,724 | 136,931 | 222,724 | 136,931 |
| radix-map | stable | 100 | prefix_page32 | 32 / entries | 1 | 592,417 | 504,856 | 18,513.03 | 15,776.75 |
| radix-map | stable | 100 | put_existing_single | 1 / calls | 1 | 540,343 | 454,230 | 540,343 | 454,230 |
| radix-map | stable | 100 | put_new_single | 1 / calls | 1 | 555,742 | 470,002 | 555,742 | 470,002 |
| radix-map | stable | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 580,192 | 493,292 | 23,207.68 | 19,731.68 |
| radix-map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 584,448 | 497,307 | 23,377.92 | 19,892.28 |
| radix-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 567,751 | 481,638 | 567,751 | 481,638 |
| radix-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 199,278 | 113,538 | 199,278 | 113,538 |
| radix-map | stable | 100 | storage | 1 / calls | 1 | 176,491 | 90,826 | 176,491 | 90,826 |
| radix-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 548,163 | 462,050 | 548,163 | 462,050 |
| radix-map | stable | 100 | swap_new_single | 1 / calls | 1 | 559,800 | 474,060 | 559,800 | 474,060 |
| radix-map | stable | 100 | take_hit_single | 1 / calls | 1 | 575,090 | 488,977 | 575,090 | 488,977 |
| radix-map | stable | 100 | take_miss_single | 1 / calls | 1 | 182,687 | 96,947 | 182,687 | 96,947 |
| radix-map | stable | 100 | try_next_full | 100 / entries | 1 | 1,276,455 | 1,186,647 | 12,764.55 | 11,866.47 |
| radix-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 456,322 | 370,529 | 4,563.22 | 3,705.29 |
| radix-map | stable | 100 | values_full | 100 / entries | 1 | 1,272,214 | 1,182,406 | 12,722.14 | 11,824.06 |
| radix-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 1,270,374 | 1,180,566 | 12,703.74 | 11,805.66 |
| radix-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 1,290,101,903 | 1,289,240,773 | 129,010.19 | 128,924.08 |
| radix-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 9,401,068 | 9,314,955 | 293,783.38 | 291,092.34 |
| radix-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 188,190 | 102,414 | 188,190 | 102,414 |
| radix-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 183,258 | 97,448 | 183,258 | 97,448 |
| radix-map | stable | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 272,775 | 186,633 | 90,925 | 62,211 |
| radix-map | stable | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 277,673 | 191,634 | 277,673 | 191,634 |
| radix-map | stable | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 734,084 | 646,216 | 28,234 | 24,854.46 |
| radix-map | stable | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 652,390 | 564,698 | 32,619.50 | 28,234.90 |
| radix-map | stable | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 550,739 | 463,704 | 36,715.93 | 30,913.60 |
| radix-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 33,192,660 | 33,106,867 | 3,319.27 | 3,310.69 |
| radix-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 98,682,441 | 98,589,905 | 9,868.24 | 9,858.99 |
| radix-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 962,687 | 876,574 | 962,687 | 876,574 |
| radix-map | stable | 10,000 | first | 1 / calls | 1 | 301,825 | 215,665 | 301,825 | 215,665 |
| radix-map | stable | 10,000 | get_hit_batch32 | 32 / keys | 1 | 2,476,689 | 2,389,195 | 77,396.53 | 74,662.34 |
| radix-map | stable | 10,000 | get_hit_single | 1 / calls | 1 | 272,036 | 185,870 | 272,036 | 185,870 |
| radix-map | stable | 10,000 | get_miss_batch32 | 32 / keys | 1 | 324,599 | 238,934 | 10,143.72 | 7,466.69 |
| radix-map | stable | 10,000 | get_miss_single | 1 / calls | 1 | 183,327 | 97,517 | 183,327 | 97,517 |
| radix-map | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 873,239 | 787,126 | 873,239 | 787,126 |
| radix-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 2,621,205 | 2,535,141 | 81,912.66 | 79,223.16 |
| radix-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 964,444 | 878,216 | 964,444 | 878,216 |
| radix-map | stable | 10,000 | is_empty | 1 / calls | 1 | 177,986 | 92,321 | 177,986 | 92,321 |
| radix-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 97,096,085 | 97,003,549 | 9,709.61 | 9,700.35 |
| radix-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 2,155,769 | 2,068,445 | 67,367.78 | 64,638.91 |
| radix-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 30,946,544 | 30,860,751 | 3,094.65 | 3,086.08 |
| radix-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 32,982,519 | 32,896,726 | 3,298.25 | 3,289.67 |
| radix-map | stable | 10,000 | last | 1 / calls | 1 | 276,125 | 189,952 | 276,125 | 189,952 |
| radix-map | stable | 10,000 | len | 1 / calls | 1 | 177,973 | 92,308 | 177,973 | 92,308 |
| radix-map | stable | 10,000 | longest_prefix_hit | 1 / calls | 1 | 272,039 | 185,872 | 272,039 | 185,872 |
| radix-map | stable | 10,000 | longest_prefix_miss | 1 / calls | 1 | 182,838 | 97,028 | 182,838 | 97,028 |
| radix-map | stable | 10,000 | new_empty | 1 / calls | 1 | 727,837 | 640,340 | 727,837 | 640,340 |
| radix-map | stable | 10,000 | page_first32 | 32 / entries | 1 | 2,164,809 | 2,077,369 | 67,650.28 | 64,917.78 |
| radix-map | stable | 10,000 | page_seek75_next32 | 32 / entries | 1 | 2,413,581 | 2,326,122 | 75,424.41 | 72,691.31 |
| radix-map | stable | 10,000 | populate | 10,000 / entry | 20 | 687,948,863 | 686,234,067 | 68,794.89 | 68,623.41 |
| radix-map | stable | 10,000 | prefix_iter_group | 256 / entries | 1 | 7,353,302 | 7,260,829 | 28,723.84 | 28,362.61 |
| radix-map | stable | 10,000 | prefix_miss | 1 / calls | 1 | 198,776 | 112,966 | 198,776 | 112,966 |
| radix-map | stable | 10,000 | prefix_page32 | 32 / entries | 1 | 2,235,596 | 2,148,328 | 69,862.38 | 67,135.25 |
| radix-map | stable | 10,000 | put_existing_single | 1 / calls | 1 | 872,526 | 786,413 | 872,526 | 786,413 |
| radix-map | stable | 10,000 | put_new_single | 1 / calls | 1 | 963,731 | 877,503 | 963,731 | 877,503 |
| radix-map | stable | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 2,459,697 | 2,372,386 | 76,865.53 | 74,137.06 |
| radix-map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 2,461,556 | 2,374,116 | 76,923.62 | 74,191.12 |
| radix-map | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 921,123 | 835,010 | 921,123 | 835,010 |
| radix-map | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 190,495 | 104,738 | 190,495 | 104,738 |
| radix-map | stable | 10,000 | storage | 1 / calls | 1 | 176,491 | 90,826 | 176,491 | 90,826 |
| radix-map | stable | 10,000 | swap_existing_single | 1 / calls | 1 | 962,674 | 876,561 | 962,674 | 876,561 |
| radix-map | stable | 10,000 | swap_new_single | 1 / calls | 1 | 968,286 | 882,058 | 968,286 | 882,058 |
| radix-map | stable | 10,000 | take_hit_single | 1 / calls | 1 | 930,790 | 844,677 | 930,790 | 844,677 |
| radix-map | stable | 10,000 | take_miss_single | 1 / calls | 1 | 181,407 | 95,650 | 181,407 | 95,650 |
| radix-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 96,935,648 | 96,843,112 | 9,693.56 | 9,684.31 |
| radix-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 32,982,203 | 32,896,410 | 3,298.22 | 3,289.64 |
| radix-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 96,436,407 | 96,343,871 | 9,643.64 | 9,634.39 |
| radix-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 98,581,967 | 98,489,431 | 9,858.20 | 9,848.94 |
| radix-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 24,899,206,059 | 24,890,766,985 | 248,992.06 | 248,907.67 |
| radix-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 13,487,629 | 13,401,516 | 421,488.41 | 418,797.38 |
| radix-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 191,142 | 105,366 | 191,142 | 105,366 |
| radix-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 190,242 | 104,466 | 190,242 | 104,466 |
| radix-map | stable | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 432,793 | 346,651 | 144,264.33 | 115,550.33 |
| radix-map | stable | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 357,691 | 271,652 | 357,691 | 271,652 |
| radix-map | stable | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 894,390 | 806,522 | 34,399.62 | 31,020.08 |
| radix-map | stable | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 812,633 | 724,941 | 40,631.65 | 36,247.05 |
| radix-map | stable | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 710,928 | 623,893 | 47,395.20 | 41,592.87 |
| radix-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 329,222,195 | 329,136,402 | 3,292.22 | 3,291.36 |
| radix-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 972,057,106 | 971,964,218 | 9,720.57 | 9,719.64 |
| radix-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 1,222,854 | 1,136,741 | 1,222,854 | 1,136,741 |
| radix-map | stable | 100,000 | first | 1 / calls | 1 | 320,198 | 234,032 | 320,198 | 234,032 |
| radix-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 3,372,786 | 3,285,531 | 105,399.56 | 102,672.84 |
| radix-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 273,696 | 187,530 | 273,696 | 187,530 |
| radix-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 666,488 | 580,813 | 20,827.75 | 18,150.41 |
| radix-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 190,080 | 104,287 | 190,080 | 104,287 |
| radix-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 1,050,886 | 964,773 | 1,050,886 | 964,773 |
| radix-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 4,450,741 | 4,365,119 | 139,085.66 | 136,409.97 |
| radix-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 1,088,846 | 1,003,106 | 1,088,846 | 1,003,106 |
| radix-map | stable | 100,000 | is_empty | 1 / calls | 1 | 177,986 | 92,321 | 177,986 | 92,321 |
| radix-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 978,656,944 | 978,564,056 | 9,786.57 | 9,785.64 |
| radix-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,828,753 | 2,741,433 | 88,398.53 | 85,669.78 |
| radix-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 329,222,273 | 329,136,480 | 3,292.22 | 3,291.36 |
| radix-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 327,122,054 | 327,036,261 | 3,271.22 | 3,270.36 |
| radix-map | stable | 100,000 | last | 1 / calls | 1 | 309,398 | 223,232 | 309,398 | 223,232 |
| radix-map | stable | 100,000 | len | 1 / calls | 1 | 177,973 | 92,308 | 177,973 | 92,308 |
| radix-map | stable | 100,000 | longest_prefix_hit | 1 / calls | 1 | 274,754 | 188,587 | 274,754 | 188,587 |
| radix-map | stable | 100,000 | longest_prefix_miss | 1 / calls | 1 | 189,598 | 103,809 | 189,598 | 103,809 |
| radix-map | stable | 100,000 | new_empty | 1 / calls | 1 | 727,981 | 640,484 | 727,981 | 640,484 |
| radix-map | stable | 100,000 | page_first32 | 32 / entries | 1 | 2,831,282 | 2,744,060 | 88,477.56 | 85,751.88 |
| radix-map | stable | 100,000 | page_seek75_next32 | 32 / entries | 1 | 3,121,678 | 3,034,377 | 97,552.44 | 94,824.28 |
| radix-map | stable | 100,000 | populate | 100,000 / entry | 196 | 14,201,636,412 | 14,184,829,582 | 142,016.36 | 141,848.30 |
| radix-map | stable | 100,000 | prefix_iter_group | 256 / entries | 1 | 19,635,250 | 19,543,122 | 76,700.20 | 76,340.32 |
| radix-map | stable | 100,000 | prefix_miss | 1 / calls | 1 | 187,787 | 102,008 | 187,787 | 102,008 |
| radix-map | stable | 100,000 | prefix_page32 | 32 / entries | 1 | 3,252,463 | 3,165,413 | 101,639.47 | 98,919.16 |
| radix-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 1,050,173 | 964,060 | 1,050,173 | 964,060 |
| radix-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 1,088,133 | 1,002,393 | 1,088,133 | 1,002,393 |
| radix-map | stable | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 3,202,995 | 3,115,670 | 100,093.59 | 97,364.69 |
| radix-map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 3,206,628 | 3,119,406 | 100,207.12 | 97,481.44 |
| radix-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 1,284,363 | 1,198,250 | 1,284,363 | 1,198,250 |
| radix-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 223,874 | 138,134 | 223,874 | 138,134 |
| radix-map | stable | 100,000 | storage | 1 / calls | 1 | 176,491 | 90,826 | 176,491 | 90,826 |
| radix-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 1,222,841 | 1,136,728 | 1,222,841 | 1,136,728 |
| radix-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 1,098,556 | 1,012,816 | 1,098,556 | 1,012,816 |
| radix-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 1,296,325 | 1,210,212 | 1,296,325 | 1,210,212 |
| radix-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 188,160 | 102,420 | 188,160 | 102,420 |
| radix-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 977,056,507 | 976,963,619 | 9,770.57 | 9,769.64 |
| radix-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 327,121,738 | 327,035,945 | 3,271.22 | 3,270.36 |
| radix-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 972,057,266 | 971,964,378 | 9,720.57 | 9,719.64 |
| radix-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 971,056,632 | 970,963,744 | 9,710.57 | 9,709.64 |
| rtree | retained | 100 | insert-batch | 32 / call | 1 | 1,557,166 | 1,471,301 | 48,661.44 | 45,978.16 |
| rtree | retained | 100 | insert-duplicate | 1 / call | 1 | 312,588 | 226,692 | 312,588 | 226,692 |
| rtree | retained | 100 | insert-single | 1 / call | 1 | 199,342 | 113,446 | 199,342 | 113,446 |
| rtree | retained | 100 | is-empty | 1 / call | 1 | 96,898 | 11,455 | 96,898 | 11,455 |
| rtree | retained | 100 | len | 1 / call | 1 | 96,904 | 11,461 | 96,904 | 11,461 |
| rtree | retained | 100 | populate | 100 / entry | 1 | 3,025,463 | 2,939,827 | 30,254.63 | 29,398.27 |
| rtree | retained | 100 | remove-batch | 32 / call | 1 | 1,104,123 | 1,018,258 | 34,503.84 | 31,820.56 |
| rtree | retained | 100 | remove-budget-4096 | 1 / call | 1 | 197,226 | 111,330 | 197,226 | 111,330 |
| rtree | retained | 100 | remove-budget-65536 | 1 / call | 1 | 197,226 | 111,330 | 197,226 | 111,330 |
| rtree | retained | 100 | remove-missing | 1 / call | 1 | 99,855 | 13,959 | 99,855 | 13,959 |
| rtree | retained | 100 | remove-missing-budget-1 | 1 / call | 1 | 99,609 | 13,713 | 99,609 | 13,713 |
| rtree | retained | 100 | remove-single | 1 / call | 1 | 197,461 | 111,565 | 197,461 | 111,565 |
| rtree | retained | 100 | search-boundary | 1 / call | 1 | 108,946 | 23,119 | 108,946 | 23,119 |
| rtree | retained | 100 | search-page-node-budget | 1 / call | 1 | 103,410 | 17,583 | 103,410 | 17,583 |
| rtree | retained | 100 | search-pages-budget-1 | 100 / entry | 1 | 274,827 | 189,000 | 2,748.27 | 1,890 |
| rtree | retained | 100 | search-pages-budget-128 | 100 / entry | 1 | 217,972 | 132,145 | 2,179.72 | 1,321.45 |
| rtree | retained | 100 | search-pages-budget-8 | 100 / entry | 1 | 212,897 | 127,070 | 2,128.97 | 1,270.70 |
| rtree | retained | 100 | search-pages-result-1 | 100 / entry | 1 | 637,418 | 551,591 | 6,374.18 | 5,515.91 |
| rtree | retained | 100 | search-pages-result-256 | 100 / entry | 1 | 197,193 | 111,366 | 1,971.93 | 1,113.66 |
| rtree | retained | 100 | search-point-hit | 1 / call | 1 | 113,202 | 27,375 | 113,202 | 27,375 |
| rtree | retained | 100 | search-point-miss | 1 / call | 1 | 101,885 | 16,058 | 101,885 | 16,058 |
| rtree | retained | 100 | search-window | 1 / call | 1 | 142,582 | 56,900 | 142,582 | 56,900 |
| rtree | retained | 10,000 | insert-batch | 32 / call | 1 | 3,231,810 | 3,146,059 | 100,994.06 | 98,314.34 |
| rtree | retained | 10,000 | insert-duplicate | 1 / call | 1 | 1,024,415 | 938,519 | 1,024,415 | 938,519 |
| rtree | retained | 10,000 | insert-single | 1 / call | 1 | 1,021,507 | 935,611 | 1,021,507 | 935,611 |
| rtree | retained | 10,000 | is-empty | 1 / call | 1 | 97,018 | 11,575 | 97,018 | 11,575 |
| rtree | retained | 10,000 | len | 1 / call | 1 | 97,024 | 11,581 | 97,024 | 11,581 |
| rtree | retained | 10,000 | populate | 10,000 / entry | 20 | 551,259,525 | 549,544,287 | 55,125.95 | 54,954.43 |
| rtree | retained | 10,000 | remove-batch | 32 / call | 1 | 5,133,742 | 5,047,991 | 160,429.44 | 157,749.72 |
| rtree | retained | 10,000 | remove-budget-4096 | 1 / call | 1 | 933,601 | 847,705 | 933,601 | 847,705 |
| rtree | retained | 10,000 | remove-budget-65536 | 1 / call | 1 | 933,601 | 847,705 | 933,601 | 847,705 |
| rtree | retained | 10,000 | remove-missing | 1 / call | 1 | 179,864 | 93,968 | 179,864 | 93,968 |
| rtree | retained | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 179,618 | 93,722 | 179,618 | 93,722 |
| rtree | retained | 10,000 | remove-single | 1 / call | 1 | 933,481 | 847,585 | 933,481 | 847,585 |
| rtree | retained | 10,000 | search-boundary | 1 / call | 1 | 796,338 | 710,511 | 796,338 | 710,511 |
| rtree | retained | 10,000 | search-page-node-budget | 1 / call | 1 | 183,406 | 97,579 | 183,406 | 97,579 |
| rtree | retained | 10,000 | search-pages-budget-1 | 10,000 / entry | 1 | 21,755,629 | 21,669,802 | 2,175.56 | 2,166.98 |
| rtree | retained | 10,000 | search-pages-budget-128 | 10,000 / entry | 1 | 13,935,315 | 13,849,488 | 1,393.53 | 1,384.95 |
| rtree | retained | 10,000 | search-pages-budget-8 | 10,000 / entry | 1 | 14,283,370 | 14,197,543 | 1,428.34 | 1,419.75 |
| rtree | retained | 10,000 | search-pages-result-1 | 10,000 / entry | 1 | 55,942,481 | 55,856,654 | 5,594.25 | 5,585.67 |
| rtree | retained | 10,000 | search-pages-result-256 | 10,000 / entry | 1 | 12,175,638 | 12,089,811 | 1,217.56 | 1,208.98 |
| rtree | retained | 10,000 | search-point-hit | 1 / call | 1 | 879,167 | 793,340 | 879,167 | 793,340 |
| rtree | retained | 10,000 | search-point-miss | 1 / call | 1 | 181,881 | 96,054 | 181,881 | 96,054 |
| rtree | retained | 10,000 | search-window | 1 / call | 1 | 897,277 | 811,331 | 897,277 | 811,331 |
| rtree | retained | 100,000 | insert-batch | 32 / call | 1 | 3,684,694 | 3,598,943 | 115,146.69 | 112,466.97 |
| rtree | retained | 100,000 | insert-duplicate | 1 / call | 1 | 1,569,242 | 1,483,346 | 1,569,242 | 1,483,346 |
| rtree | retained | 100,000 | insert-single | 1 / call | 1 | 1,191,615 | 1,105,719 | 1,191,615 | 1,105,719 |
| rtree | retained | 100,000 | is-empty | 1 / call | 1 | 97,018 | 11,575 | 97,018 | 11,575 |
| rtree | retained | 100,000 | len | 1 / call | 1 | 97,024 | 11,581 | 97,024 | 11,581 |
| rtree | retained | 100,000 | populate | 100,000 / entry | 196 | 8,965,438,461 | 8,948,627,889 | 89,654.38 | 89,486.28 |
| rtree | retained | 100,000 | remove-batch | 32 / call | 1 | 22,439,543 | 22,353,792 | 701,235.72 | 698,556 |
| rtree | retained | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,712,494 | 2,626,598 | 2,712,494 | 2,626,598 |
| rtree | retained | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,712,494 | 2,626,598 | 2,712,494 | 2,626,598 |
| rtree | retained | 100,000 | remove-missing | 1 / call | 1 | 180,033 | 94,137 | 180,033 | 94,137 |
| rtree | retained | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 180,008 | 94,112 | 180,008 | 94,112 |
| rtree | retained | 100,000 | remove-single | 1 / call | 1 | 2,711,190 | 2,625,294 | 2,711,190 | 2,625,294 |
| rtree | retained | 100,000 | search-boundary | 1 / call | 1 | 790,127 | 704,300 | 790,127 | 704,300 |
| rtree | retained | 100,000 | search-page-node-budget | 1 / call | 1 | 183,516 | 97,689 | 183,516 | 97,689 |
| rtree | retained | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 214,794,920 | 214,709,093 | 2,147.95 | 2,147.09 |
| rtree | retained | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 137,222,531 | 137,136,704 | 1,372.23 | 1,371.37 |
| rtree | retained | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 140,710,117 | 140,624,290 | 1,407.10 | 1,406.24 |
| rtree | retained | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 557,558,139 | 557,472,312 | 5,575.58 | 5,574.72 |
| rtree | retained | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 119,687,641 | 119,601,814 | 1,196.88 | 1,196.02 |
| rtree | retained | 100,000 | search-point-hit | 1 / call | 1 | 2,150,468 | 2,064,641 | 2,150,468 | 2,064,641 |
| rtree | retained | 100,000 | search-point-miss | 1 / call | 1 | 182,022 | 96,195 | 182,022 | 96,195 |
| rtree | retained | 100,000 | search-window | 1 / call | 1 | 982,357 | 896,675 | 982,357 | 896,675 |
| rtree | stable | 100 | insert-batch | 32 / call | 1 | 1,575,237 | 1,489,036 | 49,226.16 | 46,532.38 |
| rtree | stable | 100 | insert-duplicate | 1 / call | 1 | 474,173 | 387,969 | 474,173 | 387,969 |
| rtree | stable | 100 | insert-single | 1 / call | 1 | 363,164 | 276,960 | 363,164 | 276,960 |
| rtree | stable | 100 | is-empty | 1 / call | 1 | 177,841 | 92,176 | 177,841 | 92,176 |
| rtree | stable | 100 | len | 1 / call | 1 | 177,847 | 92,182 | 177,847 | 92,182 |
| rtree | stable | 100 | populate | 100 / entry | 1 | 3,236,261 | 3,150,284 | 32,362.61 | 31,502.84 |
| rtree | stable | 100 | remove-batch | 32 / call | 1 | 1,306,626 | 1,220,425 | 40,832.06 | 38,138.28 |
| rtree | stable | 100 | remove-budget-4096 | 1 / call | 1 | 361,420 | 275,167 | 361,420 | 275,167 |
| rtree | stable | 100 | remove-budget-65536 | 1 / call | 1 | 361,420 | 275,167 | 361,420 | 275,167 |
| rtree | stable | 100 | remove-missing | 1 / call | 1 | 182,927 | 96,723 | 182,927 | 96,723 |
| rtree | stable | 100 | remove-missing-budget-1 | 1 / call | 1 | 182,731 | 96,478 | 182,731 | 96,478 |
| rtree | stable | 100 | remove-single | 1 / call | 1 | 361,697 | 275,493 | 361,697 | 275,493 |
| rtree | stable | 100 | search-boundary | 1 / call | 1 | 193,273 | 107,089 | 193,273 | 107,089 |
| rtree | stable | 100 | search-page-node-budget | 1 / call | 1 | 186,770 | 100,586 | 186,770 | 100,586 |
| rtree | stable | 100 | search-pages-budget-1 | 100 / entry | 1 | 372,273 | 286,089 | 3,722.73 | 2,860.89 |
| rtree | stable | 100 | search-pages-budget-128 | 100 / entry | 1 | 312,580 | 226,396 | 3,125.80 | 2,263.96 |
| rtree | stable | 100 | search-pages-budget-8 | 100 / entry | 1 | 308,213 | 222,029 | 3,082.13 | 2,220.29 |
| rtree | stable | 100 | search-pages-result-1 | 100 / entry | 1 | 775,738 | 689,554 | 7,757.38 | 6,895.54 |
| rtree | stable | 100 | search-pages-result-256 | 100 / entry | 1 | 293,936 | 207,752 | 2,939.36 | 2,077.52 |
| rtree | stable | 100 | search-point-hit | 1 / call | 1 | 197,976 | 111,792 | 197,976 | 111,792 |
| rtree | stable | 100 | search-point-miss | 1 / call | 1 | 185,255 | 99,071 | 185,255 | 99,071 |
| rtree | stable | 100 | search-window | 1 / call | 1 | 230,657 | 144,618 | 230,657 | 144,618 |
| rtree | stable | 10,000 | insert-batch | 32 / call | 1 | 3,455,444 | 3,369,347 | 107,982.62 | 105,292.09 |
| rtree | stable | 10,000 | insert-duplicate | 1 / call | 1 | 1,109,650 | 1,023,532 | 1,109,650 | 1,023,532 |
| rtree | stable | 10,000 | insert-single | 1 / call | 1 | 1,106,350 | 1,020,232 | 1,106,350 | 1,020,232 |
| rtree | stable | 10,000 | is-empty | 1 / call | 1 | 177,961 | 92,296 | 177,961 | 92,296 |
| rtree | stable | 10,000 | len | 1 / call | 1 | 177,967 | 92,302 | 177,967 | 92,302 |
| rtree | stable | 10,000 | populate | 10,000 / entry | 20 | 570,149,781 | 568,427,035 | 57,014.98 | 56,842.70 |
| rtree | stable | 10,000 | remove-batch | 32 / call | 1 | 5,285,907 | 5,199,810 | 165,184.59 | 162,494.06 |
| rtree | stable | 10,000 | remove-budget-4096 | 1 / call | 1 | 939,476 | 853,213 | 939,476 | 853,213 |
| rtree | stable | 10,000 | remove-budget-65536 | 1 / call | 1 | 939,476 | 853,213 | 939,476 | 853,213 |
| rtree | stable | 10,000 | remove-missing | 1 / call | 1 | 182,730 | 96,612 | 182,730 | 96,612 |
| rtree | stable | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 182,760 | 96,497 | 182,760 | 96,497 |
| rtree | stable | 10,000 | remove-single | 1 / call | 1 | 939,446 | 853,328 | 939,446 | 853,328 |
| rtree | stable | 10,000 | search-boundary | 1 / call | 1 | 490,153 | 403,959 | 490,153 | 403,959 |
| rtree | stable | 10,000 | search-page-node-budget | 1 / call | 1 | 186,805 | 100,611 | 186,805 | 100,611 |
| rtree | stable | 10,000 | search-pages-budget-1 | 10,000 / entry | 1 | 23,648,300 | 23,562,106 | 2,364.83 | 2,356.21 |
| rtree | stable | 10,000 | search-pages-budget-128 | 10,000 / entry | 1 | 16,217,519 | 16,131,325 | 1,621.75 | 1,613.13 |
| rtree | stable | 10,000 | search-pages-budget-8 | 10,000 / entry | 1 | 16,290,469 | 16,204,275 | 1,629.05 | 1,620.43 |
| rtree | stable | 10,000 | search-pages-result-1 | 10,000 / entry | 1 | 61,956,408 | 61,870,214 | 6,195.64 | 6,187.02 |
| rtree | stable | 10,000 | search-pages-result-256 | 10,000 / entry | 1 | 14,164,154 | 14,077,960 | 1,416.42 | 1,407.80 |
| rtree | stable | 10,000 | search-point-hit | 1 / call | 1 | 653,814 | 567,620 | 653,814 | 567,620 |
| rtree | stable | 10,000 | search-point-miss | 1 / call | 1 | 185,271 | 99,077 | 185,271 | 99,077 |
| rtree | stable | 10,000 | search-window | 1 / call | 1 | 516,134 | 430,106 | 516,134 | 430,106 |
| rtree | stable | 100,000 | insert-batch | 32 / call | 1 | 3,900,101 | 3,814,004 | 121,878.16 | 119,187.62 |
| rtree | stable | 100,000 | insert-duplicate | 1 / call | 1 | 1,731,269 | 1,645,151 | 1,731,269 | 1,645,151 |
| rtree | stable | 100,000 | insert-single | 1 / call | 1 | 1,276,383 | 1,190,265 | 1,276,383 | 1,190,265 |
| rtree | stable | 100,000 | is-empty | 1 / call | 1 | 177,961 | 92,296 | 177,961 | 92,296 |
| rtree | stable | 100,000 | len | 1 / call | 1 | 177,967 | 92,302 | 177,967 | 92,302 |
| rtree | stable | 100,000 | populate | 100,000 / entry | 196 | 9,238,741,829 | 9,221,849,899 | 92,387.42 | 92,218.50 |
| rtree | stable | 100,000 | remove-batch | 32 / call | 1 | 19,882,041 | 19,795,944 | 621,313.78 | 618,623.25 |
| rtree | stable | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,250,397 | 2,164,134 | 2,250,397 | 2,164,134 |
| rtree | stable | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,250,397 | 2,164,134 | 2,250,397 | 2,164,134 |
| rtree | stable | 100,000 | remove-missing | 1 / call | 1 | 182,905 | 96,787 | 182,905 | 96,787 |
| rtree | stable | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 183,156 | 96,893 | 183,156 | 96,893 |
| rtree | stable | 100,000 | remove-single | 1 / call | 1 | 2,251,528 | 2,165,410 | 2,251,528 | 2,165,410 |
| rtree | stable | 100,000 | search-boundary | 1 / call | 1 | 562,917 | 476,723 | 562,917 | 476,723 |
| rtree | stable | 100,000 | search-page-node-budget | 1 / call | 1 | 186,921 | 100,727 | 186,921 | 100,727 |
| rtree | stable | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 233,739,441 | 233,653,247 | 2,337.39 | 2,336.53 |
| rtree | stable | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 159,850,163 | 159,763,969 | 1,598.50 | 1,597.64 |
| rtree | stable | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 160,508,840 | 160,422,646 | 1,605.09 | 1,604.23 |
| rtree | stable | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 617,730,456 | 617,644,262 | 6,177.30 | 6,176.44 |
| rtree | stable | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 139,454,241 | 139,368,047 | 1,394.54 | 1,393.68 |
| rtree | stable | 100,000 | search-point-hit | 1 / call | 1 | 1,619,169 | 1,532,975 | 1,619,169 | 1,532,975 |
| rtree | stable | 100,000 | search-point-miss | 1 / call | 1 | 185,418 | 99,224 | 185,418 | 99,224 |
| rtree | stable | 100,000 | search-window | 1 / call | 1 | 679,041 | 593,013 | 679,041 | 593,013 |
| set | retained | 100 | all-false-first | 1 / keys | 1 | 111,707 | 25,880 | 111,707 | 25,880 |
| set | retained | 100 | all-true-full | 100 / keys | 1 | 164,081 | 78,254 | 1,640.81 | 782.54 |
| set | retained | 100 | any-first | 1 / keys | 1 | 111,689 | 25,862 | 111,689 | 25,862 |
| set | retained | 100 | any-miss | 100 / keys | 1 | 164,061 | 78,234 | 1,640.61 | 782.34 |
| set | retained | 100 | clear-full-bounded | 100 / keys | 1 | 2,432,551 | 2,346,777 | 24,325.51 | 23,467.77 |
| set | retained | 100 | clear-prefix-32 | 32 / keys | 1 | 1,561,433 | 1,475,659 | 48,794.78 | 46,114.34 |
| set | retained | 100 | clear-zero | 1 / call | 1 | 91,883 | 6,493 | 91,883 | 6,493 |
| set | retained | 100 | contains-hit-32 | 32 / keys | 1 | 296,218 | 210,422 | 9,256.81 | 6,575.69 |
| set | retained | 100 | contains-miss-32 | 32 / keys | 1 | 384,454 | 298,658 | 12,014.19 | 9,333.06 |
| set | retained | 100 | copied-full | 100 / keys | 1 | 4,985,500 | 4,897,854 | 49,855 | 48,978.54 |
| set | retained | 100 | copy-into-full-bounded | 100 / keys | 1 | 4,817,245 | 4,731,482 | 48,172.45 | 47,314.82 |
| set | retained | 100 | difference-half-overlap | 100 / keys | 1 | 2,630,328 | 2,542,568 | 26,303.28 | 25,425.68 |
| set | retained | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 2,998,317 | 2,912,543 | 29,983.17 | 29,125.43 |
| set | retained | 100 | extend-existing-32 | 32 / keys | 1 | 1,376,802 | 1,291,173 | 43,025.06 | 40,349.16 |
| set | retained | 100 | extend-new-32 | 32 / keys | 1 | 1,830,137 | 1,744,508 | 57,191.78 | 54,515.88 |
| set | retained | 100 | find-first | 1 / keys | 1 | 111,655 | 25,828 | 111,655 | 25,828 |
| set | retained | 100 | find-last | 100 / keys | 1 | 163,742 | 77,915 | 1,637.42 | 779.15 |
| set | retained | 100 | find-miss | 100 / keys | 1 | 163,830 | 78,003 | 1,638.30 | 780.03 |
| set | retained | 100 | first | 1 / call | 1 | 112,056 | 26,229 | 112,056 | 26,229 |
| set | retained | 100 | fold-full | 100 / keys | 1 | 163,065 | 77,238 | 1,630.65 | 772.38 |
| set | retained | 100 | for-each-full | 100 / keys | 1 | 163,756 | 77,929 | 1,637.56 | 779.29 |
| set | retained | 100 | from-iter-full | 100 / keys | 1 | 4,801,673 | 4,714,000 | 48,016.73 | 47,140 |
| set | retained | 100 | get-hit-32 | 32 / keys | 1 | 296,027 | 210,231 | 9,250.84 | 6,569.72 |
| set | retained | 100 | get-miss-32 | 32 / keys | 1 | 383,847 | 298,051 | 11,995.22 | 9,314.09 |
| set | retained | 100 | insert-existing-32 | 32 / keys | 1 | 1,358,844 | 1,273,101 | 42,463.88 | 39,784.41 |
| set | retained | 100 | insert-new-32 | 32 / keys | 1 | 1,812,456 | 1,726,713 | 56,639.25 | 53,959.78 |
| set | retained | 100 | insert-new-one | 1 / keys | 1 | 213,169 | 127,395 | 213,169 | 127,395 |
| set | retained | 100 | intersection-half-overlap | 100 / keys | 1 | 2,641,642 | 2,553,882 | 26,416.42 | 25,538.82 |
| set | retained | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 2,946,257 | 2,860,483 | 29,462.57 | 28,604.83 |
| set | retained | 100 | is-empty | 1 / call | 1 | 96,894 | 11,451 | 96,894 | 11,451 |
| set | retained | 100 | iter-from-75pct-32 | 25 / keys | 1 | 122,469 | 36,642 | 4,898.76 | 1,465.68 |
| set | retained | 100 | iter-full | 100 / keys | 1 | 164,942 | 79,115 | 1,649.42 | 791.15 |
| set | retained | 100 | iter-prefix-32 | 32 / keys | 1 | 125,597 | 39,770 | 3,924.91 | 1,242.81 |
| set | retained | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 133,096 | 47,269 | 4,159.25 | 1,477.16 |
| set | retained | 100 | iter-reverse-full | 100 / keys | 1 | 171,747 | 85,920 | 1,717.47 | 859.20 |
| set | retained | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 128,191 | 42,364 | 4,005.97 | 1,323.88 |
| set | retained | 100 | last | 1 / call | 1 | 115,838 | 30,011 | 115,838 | 30,011 |
| set | retained | 100 | len | 1 / call | 1 | 96,903 | 11,460 | 96,903 | 11,460 |
| set | retained | 100 | new-empty | 1 / call | 1 | 256,492 | 169,217 | 256,492 | 169,217 |
| set | retained | 100 | pop-first-32 | 32 / keys | 1 | 2,332,565 | 2,246,791 | 72,892.66 | 70,212.22 |
| set | retained | 100 | pop-last-32 | 32 / keys | 1 | 2,334,335 | 2,248,561 | 72,947.97 | 70,267.53 |
| set | retained | 100 | populate | 100 / entry | 1 | 4,545,527 | 4,459,951 | 45,455.27 | 44,599.51 |
| set | retained | 100 | range-empty | 1 / call | 1 | 111,704 | 25,877 | 111,704 | 25,877 |
| set | retained | 100 | range-middle-32 | 32 / keys | 1 | 137,483 | 51,656 | 4,296.34 | 1,614.25 |
| set | retained | 100 | range-reverse-middle-32 | 32 / keys | 1 | 143,360 | 57,533 | 4,480 | 1,797.91 |
| set | retained | 100 | read-page-middle-32 | 32 / keys | 1 | 137,047 | 51,220 | 4,282.72 | 1,600.62 |
| set | retained | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 143,574 | 57,747 | 4,486.69 | 1,804.59 |
| set | retained | 100 | read-page-zero | 1 / call | 1 | 92,147 | 6,704 | 92,147 | 6,704 |
| set | retained | 100 | remove-miss-32 | 32 / keys | 1 | 708,487 | 622,744 | 22,140.22 | 19,460.75 |
| set | retained | 100 | remove-present-32 | 32 / keys | 1 | 2,324,873 | 2,239,130 | 72,652.28 | 69,972.81 |
| set | retained | 100 | retain-even-full-bounded | 100 / keys | 1 | 3,500,494 | 3,414,720 | 35,004.94 | 34,147.20 |
| set | retained | 100 | take-miss-32 | 32 / keys | 1 | 707,833 | 622,090 | 22,119.78 | 19,440.31 |
| set | retained | 100 | take-present-32 | 32 / keys | 1 | 2,333,269 | 2,247,526 | 72,914.66 | 70,235.19 |
| set | retained | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,376,638 | 1,291,009 | 43,019.94 | 40,344.03 |
| set | retained | 100 | try-extend-new-32 | 32 / keys | 1 | 1,829,973 | 1,744,344 | 57,186.66 | 54,510.75 |
| set | retained | 100 | try-fold-full | 100 / keys | 1 | 241,018 | 155,191 | 2,410.18 | 1,551.91 |
| set | retained | 100 | try-next-prefix-32 | 32 / keys | 1 | 124,794 | 38,967 | 3,899.81 | 1,217.72 |
| set | retained | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 127,254 | 41,427 | 3,976.69 | 1,294.59 |
| set | retained | 100 | union-half-overlap | 100 / keys | 1 | 7,440,009 | 7,352,249 | 74,400.09 | 73,522.49 |
| set | retained | 100 | union-half-overlap-bounded | 200 / keys | 2 | 9,288,037 | 9,116,489 | 46,440.18 | 45,582.44 |
| set | retained | 10,000 | all-false-first | 1 / keys | 1 | 192,728 | 106,901 | 192,728 | 106,901 |
| set | retained | 10,000 | all-true-full | 10,000 / keys | 1 | 6,693,921 | 6,608,094 | 669.39 | 660.81 |
| set | retained | 10,000 | any-first | 1 / keys | 1 | 192,710 | 106,883 | 192,710 | 106,883 |
| set | retained | 10,000 | any-miss | 10,000 / keys | 1 | 6,693,901 | 6,608,074 | 669.39 | 660.81 |
| set | retained | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 400,385,421 | 399,527,692 | 40,038.54 | 39,952.77 |
| set | retained | 10,000 | clear-prefix-32 | 32 / keys | 1 | 1,620,423 | 1,534,649 | 50,638.22 | 47,957.78 |
| set | retained | 10,000 | clear-zero | 1 / call | 1 | 92,003 | 6,613 | 92,003 | 6,613 |
| set | retained | 10,000 | contains-hit-32 | 32 / keys | 1 | 494,097 | 408,415 | 15,440.53 | 12,762.97 |
| set | retained | 10,000 | contains-miss-32 | 32 / keys | 1 | 771,491 | 685,809 | 24,109.09 | 21,431.53 |
| set | retained | 10,000 | copied-full | 10,000 / keys | 1 | 503,813,317 | 503,725,644 | 50,381.33 | 50,372.56 |
| set | retained | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 509,258,788 | 508,401,059 | 50,925.88 | 50,840.11 |
| set | retained | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 257,191,126 | 257,103,366 | 25,719.11 | 25,710.34 |
| set | retained | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 324,566,345 | 323,708,605 | 32,456.63 | 32,370.86 |
| set | retained | 10,000 | extend-existing-32 | 32 / keys | 1 | 1,692,679 | 1,606,905 | 52,896.22 | 50,215.78 |
| set | retained | 10,000 | extend-new-32 | 32 / keys | 1 | 2,278,309 | 2,192,535 | 71,197.16 | 68,516.72 |
| set | retained | 10,000 | find-first | 1 / keys | 1 | 192,676 | 106,849 | 192,676 | 106,849 |
| set | retained | 10,000 | find-last | 10,000 / keys | 1 | 6,673,782 | 6,587,955 | 667.38 | 658.80 |
| set | retained | 10,000 | find-miss | 10,000 / keys | 1 | 6,673,870 | 6,588,043 | 667.39 | 658.80 |
| set | retained | 10,000 | first | 1 / call | 1 | 193,077 | 107,250 | 193,077 | 107,250 |
| set | retained | 10,000 | fold-full | 10,000 / keys | 1 | 6,663,085 | 6,577,258 | 666.31 | 657.73 |
| set | retained | 10,000 | for-each-full | 10,000 / keys | 1 | 6,723,176 | 6,637,349 | 672.32 | 663.73 |
| set | retained | 10,000 | from-iter-full | 10,000 / keys | 1 | 495,238,927 | 495,151,254 | 49,523.89 | 49,515.13 |
| set | retained | 10,000 | get-hit-32 | 32 / keys | 1 | 494,290 | 408,608 | 15,446.56 | 12,769 |
| set | retained | 10,000 | get-miss-32 | 32 / keys | 1 | 771,268 | 685,586 | 24,102.12 | 21,424.56 |
| set | retained | 10,000 | insert-existing-32 | 32 / keys | 1 | 1,696,258 | 1,610,629 | 53,008.06 | 50,332.16 |
| set | retained | 10,000 | insert-new-32 | 32 / keys | 1 | 2,267,048 | 2,181,419 | 70,845.25 | 68,169.34 |
| set | retained | 10,000 | insert-new-one | 1 / keys | 1 | 546,510 | 460,736 | 546,510 | 460,736 |
| set | retained | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 257,106,573 | 257,018,813 | 25,710.66 | 25,701.88 |
| set | retained | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 327,154,437 | 326,296,697 | 32,715.44 | 32,629.67 |
| set | retained | 10,000 | is-empty | 1 / call | 1 | 97,014 | 11,571 | 97,014 | 11,571 |
| set | retained | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 458,003 | 372,176 | 14,312.59 | 11,630.50 |
| set | retained | 10,000 | iter-full | 10,000 / keys | 1 | 6,783,762 | 6,697,935 | 678.38 | 669.79 |
| set | retained | 10,000 | iter-prefix-32 | 32 / keys | 1 | 286,917 | 201,090 | 8,966.16 | 6,284.06 |
| set | retained | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 488,970 | 403,143 | 15,280.31 | 12,598.22 |
| set | retained | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 7,103,780 | 7,017,953 | 710.38 | 701.80 |
| set | retained | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 480,048 | 394,221 | 15,001.50 | 12,319.41 |
| set | retained | 10,000 | last | 1 / call | 1 | 384,463 | 298,636 | 384,463 | 298,636 |
| set | retained | 10,000 | len | 1 / call | 1 | 97,023 | 11,580 | 97,023 | 11,580 |
| set | retained | 10,000 | new-empty | 1 / call | 1 | 256,492 | 169,217 | 256,492 | 169,217 |
| set | retained | 10,000 | pop-first-32 | 32 / keys | 1 | 2,584,582 | 2,498,808 | 80,768.19 | 78,087.75 |
| set | retained | 10,000 | pop-last-32 | 32 / keys | 1 | 2,670,027 | 2,584,253 | 83,438.34 | 80,757.91 |
| set | retained | 10,000 | populate | 10,000 / entry | 20 | 494,513,817 | 492,799,779 | 49,451.38 | 49,279.98 |
| set | retained | 10,000 | range-empty | 1 / call | 1 | 357,624 | 271,797 | 357,624 | 271,797 |
| set | retained | 10,000 | range-middle-32 | 32 / keys | 1 | 457,718 | 371,891 | 14,303.69 | 11,621.59 |
| set | retained | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 484,424 | 398,597 | 15,138.25 | 12,456.16 |
| set | retained | 10,000 | read-page-middle-32 | 32 / keys | 1 | 457,328 | 371,501 | 14,291.50 | 11,609.41 |
| set | retained | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 483,984 | 398,157 | 15,124.50 | 12,442.41 |
| set | retained | 10,000 | read-page-zero | 1 / call | 1 | 92,147 | 6,704 | 92,147 | 6,704 |
| set | retained | 10,000 | remove-miss-32 | 32 / keys | 1 | 1,243,012 | 1,157,383 | 38,844.12 | 36,168.22 |
| set | retained | 10,000 | remove-present-32 | 32 / keys | 1 | 2,585,066 | 2,499,437 | 80,783.31 | 78,107.41 |
| set | retained | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 450,358,266 | 449,500,537 | 45,035.83 | 44,950.05 |
| set | retained | 10,000 | take-miss-32 | 32 / keys | 1 | 1,242,390 | 1,156,761 | 38,824.69 | 36,148.78 |
| set | retained | 10,000 | take-present-32 | 32 / keys | 1 | 2,593,422 | 2,507,793 | 81,044.44 | 78,368.53 |
| set | retained | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 1,732,730 | 1,646,956 | 54,147.81 | 51,467.38 |
| set | retained | 10,000 | try-extend-new-32 | 32 / keys | 1 | 2,288,252 | 2,202,478 | 71,507.88 | 68,827.44 |
| set | retained | 10,000 | try-fold-full | 10,000 / keys | 1 | 14,413,538 | 14,327,711 | 1,441.35 | 1,432.77 |
| set | retained | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 286,114 | 200,287 | 8,941.06 | 6,258.97 |
| set | retained | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 478,889 | 393,062 | 14,965.28 | 12,283.19 |
| set | retained | 10,000 | union-half-overlap | 10,000 / keys | 1 | 762,861,260 | 762,773,500 | 76,286.13 | 76,277.35 |
| set | retained | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 952,587,184 | 950,871,704 | 47,629.36 | 47,543.59 |
| set | retained | 100,000 | all-false-first | 1 / keys | 1 | 195,925 | 110,098 | 195,925 | 110,098 |
| set | retained | 100,000 | all-true-full | 100,000 / keys | 1 | 65,577,505 | 65,491,678 | 655.78 | 654.92 |
| set | retained | 100,000 | any-first | 1 / keys | 1 | 195,907 | 110,080 | 195,907 | 110,080 |
| set | retained | 100,000 | any-miss | 100,000 / keys | 1 | 65,577,485 | 65,491,658 | 655.77 | 654.92 |
| set | retained | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 4,668,911,759 | 4,660,505,918 | 46,689.12 | 46,605.06 |
| set | retained | 100,000 | clear-prefix-32 | 32 / keys | 1 | 1,726,533 | 1,640,759 | 53,954.16 | 51,273.72 |
| set | retained | 100,000 | clear-zero | 1 / call | 1 | 92,003 | 6,613 | 92,003 | 6,613 |
| set | retained | 100,000 | contains-hit-32 | 32 / keys | 1 | 539,039 | 453,357 | 16,844.97 | 14,167.41 |
| set | retained | 100,000 | contains-miss-32 | 32 / keys | 1 | 765,059 | 679,377 | 23,908.09 | 21,230.53 |
| set | retained | 100,000 | copied-full | 100,000 / keys | 1 | 5,158,299,184 | 5,158,211,528 | 51,582.99 | 51,582.12 |
| set | retained | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 5,359,866,211 | 5,351,460,370 | 53,598.66 | 53,514.60 |
| set | retained | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 2,607,591,015 | 2,607,503,255 | 26,075.91 | 26,075.03 |
| set | retained | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 3,518,398,233 | 3,509,992,381 | 35,183.98 | 35,099.92 |
| set | retained | 100,000 | extend-existing-32 | 32 / keys | 1 | 2,089,574 | 2,003,800 | 65,299.19 | 62,618.75 |
| set | retained | 100,000 | extend-new-32 | 32 / keys | 1 | 2,441,484 | 2,355,710 | 76,296.38 | 73,615.94 |
| set | retained | 100,000 | find-first | 1 / keys | 1 | 195,873 | 110,046 | 195,873 | 110,046 |
| set | retained | 100,000 | find-last | 100,000 / keys | 1 | 65,377,366 | 65,291,539 | 653.77 | 652.92 |
| set | retained | 100,000 | find-miss | 100,000 / keys | 1 | 65,377,454 | 65,291,627 | 653.77 | 652.92 |
| set | retained | 100,000 | first | 1 / call | 1 | 196,274 | 110,447 | 196,274 | 110,447 |
| set | retained | 100,000 | fold-full | 100,000 / keys | 1 | 65,276,669 | 65,190,842 | 652.77 | 651.91 |
| set | retained | 100,000 | for-each-full | 100,000 / keys | 1 | 65,876,760 | 65,790,933 | 658.77 | 657.91 |
| set | retained | 100,000 | from-iter-full | 100,000 / keys | 1 | 4,996,932,698 | 4,996,845,025 | 49,969.33 | 49,968.45 |
| set | retained | 100,000 | get-hit-32 | 32 / keys | 1 | 539,232 | 453,550 | 16,851 | 14,173.44 |
| set | retained | 100,000 | get-miss-32 | 32 / keys | 1 | 764,836 | 679,154 | 23,901.12 | 21,223.56 |
| set | retained | 100,000 | insert-existing-32 | 32 / keys | 1 | 2,094,743 | 2,009,114 | 65,460.72 | 62,784.81 |
| set | retained | 100,000 | insert-new-32 | 32 / keys | 1 | 2,433,044 | 2,347,415 | 76,032.62 | 73,356.72 |
| set | retained | 100,000 | insert-new-one | 1 / keys | 1 | 545,472 | 459,698 | 545,472 | 459,698 |
| set | retained | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 2,607,190,749 | 2,607,102,989 | 26,071.91 | 26,071.03 |
| set | retained | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 3,556,983,321 | 3,548,577,469 | 35,569.83 | 35,485.77 |
| set | retained | 100,000 | is-empty | 1 / call | 1 | 97,014 | 11,571 | 97,014 | 11,571 |
| set | retained | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 534,515 | 448,688 | 16,703.59 | 14,021.50 |
| set | retained | 100,000 | iter-full | 100,000 / keys | 1 | 66,477,346 | 66,391,519 | 664.77 | 663.92 |
| set | retained | 100,000 | iter-prefix-32 | 32 / keys | 1 | 370,533 | 284,706 | 11,579.16 | 8,897.06 |
| set | retained | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 500,499 | 414,672 | 15,640.59 | 12,958.50 |
| set | retained | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 69,654,610 | 69,568,783 | 696.55 | 695.69 |
| set | retained | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 503,413 | 417,586 | 15,731.66 | 13,049.56 |
| set | retained | 100,000 | last | 1 / call | 1 | 404,424 | 318,597 | 404,424 | 318,597 |
| set | retained | 100,000 | len | 1 / call | 1 | 97,023 | 11,580 | 97,023 | 11,580 |
| set | retained | 100,000 | new-empty | 1 / call | 1 | 256,492 | 169,217 | 256,492 | 169,217 |
| set | retained | 100,000 | pop-first-32 | 32 / keys | 1 | 2,789,835 | 2,704,061 | 87,182.34 | 84,501.91 |
| set | retained | 100,000 | pop-last-32 | 32 / keys | 1 | 3,294,265 | 3,208,491 | 102,945.78 | 100,265.34 |
| set | retained | 100,000 | populate | 100,000 / entry | 196 | 6,057,784,684 | 6,040,985,872 | 60,577.85 | 60,409.86 |
| set | retained | 100,000 | range-empty | 1 / call | 1 | 357,292 | 271,465 | 357,292 | 271,465 |
| set | retained | 100,000 | range-middle-32 | 32 / keys | 1 | 541,510 | 455,683 | 16,922.19 | 14,240.09 |
| set | retained | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 589,575 | 503,748 | 18,424.22 | 15,742.12 |
| set | retained | 100,000 | read-page-middle-32 | 32 / keys | 1 | 541,046 | 455,219 | 16,907.69 | 14,225.59 |
| set | retained | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 589,194 | 503,367 | 18,412.31 | 15,730.22 |
| set | retained | 100,000 | read-page-zero | 1 / call | 1 | 92,147 | 6,704 | 92,147 | 6,704 |
| set | retained | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,222,308 | 1,136,679 | 38,197.12 | 35,521.22 |
| set | retained | 100,000 | remove-present-32 | 32 / keys | 1 | 2,794,830 | 2,709,201 | 87,338.44 | 84,662.53 |
| set | retained | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 5,124,184,016 | 5,115,778,175 | 51,241.84 | 51,157.78 |
| set | retained | 100,000 | take-miss-32 | 32 / keys | 1 | 1,221,686 | 1,136,057 | 38,177.69 | 35,501.78 |
| set | retained | 100,000 | take-present-32 | 32 / keys | 1 | 2,803,182 | 2,717,553 | 87,599.44 | 84,923.53 |
| set | retained | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 2,133,017 | 2,047,243 | 66,656.78 | 63,976.34 |
| set | retained | 100,000 | try-extend-new-32 | 32 / keys | 1 | 2,457,043 | 2,371,269 | 76,782.59 | 74,102.16 |
| set | retained | 100,000 | try-fold-full | 100,000 / keys | 1 | 142,777,122 | 142,691,295 | 1,427.77 | 1,426.91 |
| set | retained | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 369,730 | 283,903 | 11,554.06 | 8,871.97 |
| set | retained | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 502,254 | 416,427 | 15,695.44 | 13,013.34 |
| set | retained | 100,000 | union-half-overlap | 100,000 / keys | 1 | 7,709,314,848 | 7,709,227,088 | 77,093.15 | 77,092.27 |
| set | retained | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 9,814,710,831 | 9,797,899,127 | 49,073.55 | 48,989.50 |
| set | stable | 100 | all-false-first | 1 / keys | 1 | 201,368 | 115,202 | 201,368 | 115,202 |
| set | stable | 100 | all-true-full | 100 / keys | 1 | 256,878 | 170,712 | 2,568.78 | 1,707.12 |
| set | stable | 100 | any-first | 1 / keys | 1 | 201,350 | 115,184 | 201,350 | 115,184 |
| set | stable | 100 | any-miss | 100 / keys | 1 | 256,858 | 170,692 | 2,568.58 | 1,706.92 |
| set | stable | 100 | clear-full-bounded | 100 / keys | 1 | 2,865,174 | 2,779,061 | 28,651.74 | 27,790.61 |
| set | stable | 100 | clear-prefix-32 | 32 / keys | 1 | 1,909,306 | 1,823,193 | 59,665.81 | 56,974.78 |
| set | stable | 100 | clear-zero | 1 / call | 1 | 172,826 | 87,214 | 172,826 | 87,214 |
| set | stable | 100 | contains-hit-32 | 32 / keys | 1 | 605,381 | 519,235 | 18,918.16 | 16,226.09 |
| set | stable | 100 | contains-miss-32 | 32 / keys | 1 | 693,617 | 607,471 | 21,675.53 | 18,983.47 |
| set | stable | 100 | copied-full | 100 / keys | 1 | 5,461,085 | 5,373,078 | 54,610.85 | 53,730.78 |
| set | stable | 100 | copy-into-full-bounded | 100 / keys | 1 | 5,303,780 | 5,217,667 | 53,037.80 | 52,176.67 |
| set | stable | 100 | difference-half-overlap | 100 / keys | 1 | 2,943,229 | 2,855,108 | 29,432.29 | 28,551.08 |
| set | stable | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 4,015,571 | 3,929,458 | 40,155.71 | 39,294.58 |
| set | stable | 100 | extend-existing-32 | 32 / keys | 1 | 1,762,217 | 1,676,238 | 55,069.28 | 52,382.44 |
| set | stable | 100 | extend-new-32 | 32 / keys | 1 | 2,053,609 | 1,967,630 | 64,175.28 | 61,488.44 |
| set | stable | 100 | find-first | 1 / keys | 1 | 201,316 | 115,150 | 201,316 | 115,150 |
| set | stable | 100 | find-last | 100 / keys | 1 | 256,539 | 170,373 | 2,565.39 | 1,703.73 |
| set | stable | 100 | find-miss | 100 / keys | 1 | 256,627 | 170,461 | 2,566.27 | 1,704.61 |
| set | stable | 100 | first | 1 / call | 1 | 201,717 | 115,551 | 201,717 | 115,551 |
| set | stable | 100 | fold-full | 100 / keys | 1 | 255,862 | 169,696 | 2,558.62 | 1,696.96 |
| set | stable | 100 | for-each-full | 100 / keys | 1 | 256,553 | 170,387 | 2,565.53 | 1,703.87 |
| set | stable | 100 | from-iter-full | 100 / keys | 1 | 5,266,109 | 5,178,097 | 52,661.09 | 51,780.97 |
| set | stable | 100 | get-hit-32 | 32 / keys | 1 | 605,190 | 519,044 | 18,912.19 | 16,220.12 |
| set | stable | 100 | get-miss-32 | 32 / keys | 1 | 693,010 | 606,864 | 21,656.56 | 18,964.50 |
| set | stable | 100 | insert-existing-32 | 32 / keys | 1 | 1,744,259 | 1,658,166 | 54,508.09 | 51,817.69 |
| set | stable | 100 | insert-new-32 | 32 / keys | 1 | 2,035,928 | 1,949,835 | 63,622.75 | 60,932.34 |
| set | stable | 100 | insert-new-one | 1 / keys | 1 | 382,709 | 296,596 | 382,709 | 296,596 |
| set | stable | 100 | intersection-half-overlap | 100 / keys | 1 | 2,954,543 | 2,866,422 | 29,545.43 | 28,664.22 |
| set | stable | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 3,963,119 | 3,877,006 | 39,631.19 | 38,770.06 |
| set | stable | 100 | is-empty | 1 / call | 1 | 177,837 | 92,172 | 177,837 | 92,172 |
| set | stable | 100 | iter-from-75pct-32 | 25 / keys | 1 | 212,914 | 126,748 | 8,516.56 | 5,069.92 |
| set | stable | 100 | iter-full | 100 / keys | 1 | 257,739 | 171,573 | 2,577.39 | 1,715.73 |
| set | stable | 100 | iter-prefix-32 | 32 / keys | 1 | 216,042 | 129,876 | 6,751.31 | 4,058.62 |
| set | stable | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 223,541 | 137,375 | 6,985.66 | 4,292.97 |
| set | stable | 100 | iter-reverse-full | 100 / keys | 1 | 264,544 | 178,378 | 2,645.44 | 1,783.78 |
| set | stable | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 218,636 | 132,470 | 6,832.38 | 4,139.69 |
| set | stable | 100 | last | 1 / call | 1 | 205,499 | 119,333 | 205,499 | 119,333 |
| set | stable | 100 | len | 1 / call | 1 | 177,846 | 92,181 | 177,846 | 92,181 |
| set | stable | 100 | new-empty | 1 / call | 1 | 411,106 | 323,609 | 411,106 | 323,609 |
| set | stable | 100 | pop-first-32 | 32 / keys | 1 | 2,812,735 | 2,726,622 | 87,897.97 | 85,206.94 |
| set | stable | 100 | pop-last-32 | 32 / keys | 1 | 2,812,450 | 2,726,337 | 87,889.06 | 85,198.03 |
| set | stable | 100 | populate | 100 / entry | 1 | 5,180,428 | 5,094,502 | 51,804.28 | 50,945.02 |
| set | stable | 100 | range-empty | 1 / call | 1 | 201,365 | 115,199 | 201,365 | 115,199 |
| set | stable | 100 | range-middle-32 | 32 / keys | 1 | 228,712 | 142,546 | 7,147.25 | 4,454.56 |
| set | stable | 100 | range-reverse-middle-32 | 32 / keys | 1 | 234,589 | 148,423 | 7,330.91 | 4,638.22 |
| set | stable | 100 | read-page-middle-32 | 32 / keys | 1 | 228,276 | 142,110 | 7,133.62 | 4,440.94 |
| set | stable | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 234,803 | 148,637 | 7,337.59 | 4,644.91 |
| set | stable | 100 | read-page-zero | 1 / call | 1 | 173,090 | 87,425 | 173,090 | 87,425 |
| set | stable | 100 | remove-miss-32 | 32 / keys | 1 | 1,016,878 | 930,785 | 31,777.44 | 29,087.03 |
| set | stable | 100 | remove-present-32 | 32 / keys | 1 | 2,805,065 | 2,718,972 | 87,658.28 | 84,967.88 |
| set | stable | 100 | retain-even-full-bounded | 100 / keys | 1 | 4,145,165 | 4,059,052 | 41,451.65 | 40,590.52 |
| set | stable | 100 | take-miss-32 | 32 / keys | 1 | 1,016,224 | 930,131 | 31,757 | 29,066.59 |
| set | stable | 100 | take-present-32 | 32 / keys | 1 | 2,813,461 | 2,727,368 | 87,920.66 | 85,230.25 |
| set | stable | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,762,042 | 1,676,063 | 55,063.81 | 52,376.97 |
| set | stable | 100 | try-extend-new-32 | 32 / keys | 1 | 2,053,434 | 1,967,455 | 64,169.81 | 61,482.97 |
| set | stable | 100 | try-fold-full | 100 / keys | 1 | 333,815 | 247,649 | 3,338.15 | 2,476.49 |
| set | stable | 100 | try-next-prefix-32 | 32 / keys | 1 | 215,239 | 129,073 | 6,726.22 | 4,033.53 |
| set | stable | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 217,699 | 131,533 | 6,803.09 | 4,110.41 |
| set | stable | 100 | union-half-overlap | 100 / keys | 1 | 8,456,037 | 8,367,916 | 84,560.37 | 83,679.16 |
| set | stable | 100 | union-half-overlap-bounded | 200 / keys | 2 | 10,666,971 | 10,494,745 | 53,334.86 | 52,473.72 |
| set | stable | 10,000 | all-false-first | 1 / keys | 1 | 205,877 | 119,711 | 205,877 | 119,711 |
| set | stable | 10,000 | all-true-full | 10,000 / keys | 1 | 7,128,110 | 7,041,944 | 712.81 | 704.19 |
| set | stable | 10,000 | any-first | 1 / keys | 1 | 205,859 | 119,693 | 205,859 | 119,693 |
| set | stable | 10,000 | any-miss | 10,000 / keys | 1 | 7,128,090 | 7,041,924 | 712.81 | 704.19 |
| set | stable | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 460,540,829 | 459,679,699 | 46,054.08 | 45,967.97 |
| set | stable | 10,000 | clear-prefix-32 | 32 / keys | 1 | 1,952,158 | 1,866,045 | 61,004.94 | 58,313.91 |
| set | stable | 10,000 | clear-zero | 1 / call | 1 | 172,946 | 87,334 | 172,946 | 87,334 |
| set | stable | 10,000 | contains-hit-32 | 32 / keys | 1 | 914,865 | 828,833 | 28,589.53 | 25,901.03 |
| set | stable | 10,000 | contains-miss-32 | 32 / keys | 1 | 1,192,259 | 1,106,227 | 37,258.09 | 34,569.59 |
| set | stable | 10,000 | copied-full | 10,000 / keys | 1 | 601,892,153 | 601,804,141 | 60,189.22 | 60,180.41 |
| set | stable | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 606,222,499 | 605,361,369 | 60,622.25 | 60,536.14 |
| set | stable | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 303,019,941 | 302,931,820 | 30,301.99 | 30,293.18 |
| set | stable | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 474,366,265 | 473,505,135 | 47,436.63 | 47,350.51 |
| set | stable | 10,000 | extend-existing-32 | 32 / keys | 1 | 2,189,688 | 2,103,575 | 68,427.75 | 65,736.72 |
| set | stable | 10,000 | extend-new-32 | 32 / keys | 1 | 2,777,607 | 2,691,494 | 86,800.22 | 84,109.19 |
| set | stable | 10,000 | find-first | 1 / keys | 1 | 205,825 | 119,659 | 205,825 | 119,659 |
| set | stable | 10,000 | find-last | 10,000 / keys | 1 | 7,107,971 | 7,021,805 | 710.80 | 702.18 |
| set | stable | 10,000 | find-miss | 10,000 / keys | 1 | 7,108,059 | 7,021,893 | 710.81 | 702.19 |
| set | stable | 10,000 | first | 1 / call | 1 | 206,226 | 120,060 | 206,226 | 120,060 |
| set | stable | 10,000 | fold-full | 10,000 / keys | 1 | 7,097,274 | 7,011,108 | 709.73 | 701.11 |
| set | stable | 10,000 | for-each-full | 10,000 / keys | 1 | 7,157,365 | 7,071,199 | 715.74 | 707.12 |
| set | stable | 10,000 | from-iter-full | 10,000 / keys | 1 | 592,870,563 | 592,782,551 | 59,287.06 | 59,278.26 |
| set | stable | 10,000 | get-hit-32 | 32 / keys | 1 | 915,058 | 829,026 | 28,595.56 | 25,907.06 |
| set | stable | 10,000 | get-miss-32 | 32 / keys | 1 | 1,192,036 | 1,106,004 | 37,251.12 | 34,562.62 |
| set | stable | 10,000 | insert-existing-32 | 32 / keys | 1 | 2,193,278 | 2,107,299 | 68,539.94 | 65,853.09 |
| set | stable | 10,000 | insert-new-32 | 32 / keys | 1 | 2,766,357 | 2,680,378 | 86,448.66 | 83,761.81 |
| set | stable | 10,000 | insert-new-one | 1 / keys | 1 | 479,538 | 393,425 | 479,538 | 393,425 |
| set | stable | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 302,933,164 | 302,845,043 | 30,293.32 | 30,284.50 |
| set | stable | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 476,960,103 | 476,098,973 | 47,696.01 | 47,609.90 |
| set | stable | 10,000 | is-empty | 1 / call | 1 | 177,957 | 92,292 | 177,957 | 92,292 |
| set | stable | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 232,720 | 146,554 | 7,272.50 | 4,579.81 |
| set | stable | 10,000 | iter-full | 10,000 / keys | 1 | 7,217,951 | 7,131,785 | 721.80 | 713.18 |
| set | stable | 10,000 | iter-prefix-32 | 32 / keys | 1 | 220,850 | 134,684 | 6,901.56 | 4,208.88 |
| set | stable | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 263,687 | 177,521 | 8,240.22 | 5,547.53 |
| set | stable | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 7,563,305 | 7,477,139 | 756.33 | 747.71 |
| set | stable | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 253,981 | 167,815 | 7,936.91 | 5,244.22 |
| set | stable | 10,000 | last | 1 / call | 1 | 237,612 | 151,446 | 237,612 | 151,446 |
| set | stable | 10,000 | len | 1 / call | 1 | 177,966 | 92,301 | 177,966 | 92,301 |
| set | stable | 10,000 | new-empty | 1 / call | 1 | 411,327 | 323,729 | 411,327 | 323,729 |
| set | stable | 10,000 | pop-first-32 | 32 / keys | 1 | 3,146,239 | 3,060,126 | 98,319.97 | 95,628.94 |
| set | stable | 10,000 | pop-last-32 | 32 / keys | 1 | 3,232,912 | 3,146,799 | 101,028.50 | 98,337.47 |
| set | stable | 10,000 | populate | 10,000 / entry | 20 | 592,019,195 | 590,300,665 | 59,201.92 | 59,030.07 |
| set | stable | 10,000 | range-empty | 1 / call | 1 | 210,773 | 124,607 | 210,773 | 124,607 |
| set | stable | 10,000 | range-middle-32 | 32 / keys | 1 | 232,435 | 146,269 | 7,263.59 | 4,570.91 |
| set | stable | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 259,141 | 172,975 | 8,098.16 | 5,405.47 |
| set | stable | 10,000 | read-page-middle-32 | 32 / keys | 1 | 232,045 | 145,879 | 7,251.41 | 4,558.72 |
| set | stable | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 258,701 | 172,535 | 8,084.41 | 5,391.72 |
| set | stable | 10,000 | read-page-zero | 1 / call | 1 | 173,090 | 87,425 | 173,090 | 87,425 |
| set | stable | 10,000 | remove-miss-32 | 32 / keys | 1 | 1,663,008 | 1,577,029 | 51,969 | 49,282.16 |
| set | stable | 10,000 | remove-present-32 | 32 / keys | 1 | 3,146,734 | 3,060,755 | 98,335.44 | 95,648.59 |
| set | stable | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 527,529,957 | 526,668,827 | 52,753.00 | 52,666.88 |
| set | stable | 10,000 | take-miss-32 | 32 / keys | 1 | 1,662,386 | 1,576,407 | 51,949.56 | 49,262.72 |
| set | stable | 10,000 | take-present-32 | 32 / keys | 1 | 3,155,090 | 3,069,111 | 98,596.56 | 95,909.72 |
| set | stable | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 2,229,739 | 2,143,626 | 69,679.34 | 66,988.31 |
| set | stable | 10,000 | try-extend-new-32 | 32 / keys | 1 | 2,787,550 | 2,701,437 | 87,110.94 | 84,419.91 |
| set | stable | 10,000 | try-fold-full | 10,000 / keys | 1 | 14,847,727 | 14,761,561 | 1,484.77 | 1,476.16 |
| set | stable | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 220,047 | 133,881 | 6,876.47 | 4,183.78 |
| set | stable | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 252,822 | 166,656 | 7,900.69 | 5,208 |
| set | stable | 10,000 | union-half-overlap | 10,000 / keys | 1 | 913,980,688 | 913,892,567 | 91,398.07 | 91,389.26 |
| set | stable | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 1,155,786,021 | 1,154,063,761 | 57,789.30 | 57,703.19 |
| set | stable | 100,000 | all-false-first | 1 / keys | 1 | 209,074 | 122,908 | 209,074 | 122,908 |
| set | stable | 100,000 | all-true-full | 100,000 / keys | 1 | 69,146,910 | 69,060,744 | 691.47 | 690.61 |
| set | stable | 100,000 | any-first | 1 / keys | 1 | 209,056 | 122,890 | 209,056 | 122,890 |
| set | stable | 100,000 | any-miss | 100,000 / keys | 1 | 69,146,890 | 69,060,724 | 691.47 | 690.61 |
| set | stable | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 5,285,671,930 | 5,277,232,856 | 52,856.72 | 52,772.33 |
| set | stable | 100,000 | clear-prefix-32 | 32 / keys | 1 | 2,023,619 | 1,937,506 | 63,238.09 | 60,547.06 |
| set | stable | 100,000 | clear-zero | 1 / call | 1 | 172,946 | 87,334 | 172,946 | 87,334 |
| set | stable | 100,000 | contains-hit-32 | 32 / keys | 1 | 1,039,807 | 953,775 | 32,493.97 | 29,805.47 |
| set | stable | 100,000 | contains-miss-32 | 32 / keys | 1 | 1,185,827 | 1,099,795 | 37,057.09 | 34,368.59 |
| set | stable | 100,000 | copied-full | 100,000 / keys | 1 | 6,205,248,940 | 6,205,160,923 | 62,052.49 | 62,051.61 |
| set | stable | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 6,150,690,684 | 6,142,251,610 | 61,506.91 | 61,422.52 |
| set | stable | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 3,131,618,765 | 3,131,530,644 | 31,316.19 | 31,315.31 |
| set | stable | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 4,836,444,922 | 4,828,005,848 | 48,364.45 | 48,280.06 |
| set | stable | 100,000 | extend-existing-32 | 32 / keys | 1 | 2,586,583 | 2,500,470 | 80,830.72 | 78,139.69 |
| set | stable | 100,000 | extend-new-32 | 32 / keys | 1 | 2,940,782 | 2,854,669 | 91,899.44 | 89,208.41 |
| set | stable | 100,000 | find-first | 1 / keys | 1 | 209,022 | 122,856 | 209,022 | 122,856 |
| set | stable | 100,000 | find-last | 100,000 / keys | 1 | 68,946,771 | 68,860,605 | 689.47 | 688.61 |
| set | stable | 100,000 | find-miss | 100,000 / keys | 1 | 68,946,859 | 68,860,693 | 689.47 | 688.61 |
| set | stable | 100,000 | first | 1 / call | 1 | 209,423 | 123,257 | 209,423 | 123,257 |
| set | stable | 100,000 | fold-full | 100,000 / keys | 1 | 68,846,074 | 68,759,908 | 688.46 | 687.60 |
| set | stable | 100,000 | for-each-full | 100,000 / keys | 1 | 69,446,165 | 69,359,999 | 694.46 | 693.60 |
| set | stable | 100,000 | from-iter-full | 100,000 / keys | 1 | 6,039,722,278 | 6,039,634,266 | 60,397.22 | 60,396.34 |
| set | stable | 100,000 | get-hit-32 | 32 / keys | 1 | 1,040,000 | 953,968 | 32,500 | 29,811.50 |
| set | stable | 100,000 | get-miss-32 | 32 / keys | 1 | 1,185,604 | 1,099,572 | 37,050.12 | 34,361.62 |
| set | stable | 100,000 | insert-existing-32 | 32 / keys | 1 | 2,591,763 | 2,505,784 | 80,992.59 | 78,305.75 |
| set | stable | 100,000 | insert-new-32 | 32 / keys | 1 | 2,932,353 | 2,846,374 | 91,636.03 | 88,949.19 |
| set | stable | 100,000 | insert-new-one | 1 / keys | 1 | 478,500 | 392,387 | 478,500 | 392,387 |
| set | stable | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 3,131,249,805 | 3,131,161,684 | 31,312.50 | 31,311.62 |
| set | stable | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 4,874,884,464 | 4,866,445,390 | 48,748.84 | 48,664.45 |
| set | stable | 100,000 | is-empty | 1 / call | 1 | 177,957 | 92,292 | 177,957 | 92,292 |
| set | stable | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 229,232 | 143,066 | 7,163.50 | 4,470.81 |
| set | stable | 100,000 | iter-full | 100,000 / keys | 1 | 70,046,751 | 69,960,585 | 700.47 | 699.61 |
| set | stable | 100,000 | iter-prefix-32 | 32 / keys | 1 | 224,466 | 138,300 | 7,014.56 | 4,321.88 |
| set | stable | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 273,699 | 187,533 | 8,553.09 | 5,860.41 |
| set | stable | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 73,495,644 | 73,409,478 | 734.96 | 734.09 |
| set | stable | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 276,613 | 190,447 | 8,644.16 | 5,951.47 |
| set | stable | 100,000 | last | 1 / call | 1 | 256,840 | 170,674 | 256,840 | 170,674 |
| set | stable | 100,000 | len | 1 / call | 1 | 177,966 | 92,301 | 177,966 | 92,301 |
| set | stable | 100,000 | new-empty | 1 / call | 1 | 411,327 | 323,729 | 411,327 | 323,729 |
| set | stable | 100,000 | pop-first-32 | 32 / keys | 1 | 3,337,745 | 3,251,632 | 104,304.53 | 101,613.50 |
| set | stable | 100,000 | pop-last-32 | 32 / keys | 1 | 3,886,857 | 3,800,744 | 121,464.28 | 118,773.25 |
| set | stable | 100,000 | populate | 100,000 / entry | 196 | 7,127,773,358 | 7,110,931,334 | 71,277.73 | 71,109.31 |
| set | stable | 100,000 | range-empty | 1 / call | 1 | 210,441 | 124,275 | 210,441 | 124,275 |
| set | stable | 100,000 | range-middle-32 | 32 / keys | 1 | 236,227 | 150,061 | 7,382.09 | 4,689.41 |
| set | stable | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 282,833 | 196,667 | 8,838.53 | 6,145.84 |
| set | stable | 100,000 | read-page-middle-32 | 32 / keys | 1 | 235,763 | 149,597 | 7,367.59 | 4,674.91 |
| set | stable | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 282,410 | 196,244 | 8,825.31 | 6,132.62 |
| set | stable | 100,000 | read-page-zero | 1 / call | 1 | 173,090 | 87,425 | 173,090 | 87,425 |
| set | stable | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,642,304 | 1,556,325 | 51,322 | 48,635.16 |
| set | stable | 100,000 | remove-present-32 | 32 / keys | 1 | 3,342,751 | 3,256,772 | 104,460.97 | 101,774.12 |
| set | stable | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 5,906,796,025 | 5,898,356,951 | 59,067.96 | 58,983.57 |
| set | stable | 100,000 | take-miss-32 | 32 / keys | 1 | 1,641,682 | 1,555,703 | 51,302.56 | 48,615.72 |
| set | stable | 100,000 | take-present-32 | 32 / keys | 1 | 3,351,103 | 3,265,124 | 104,721.97 | 102,035.12 |
| set | stable | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 2,630,026 | 2,543,913 | 82,188.31 | 79,497.28 |
| set | stable | 100,000 | try-extend-new-32 | 32 / keys | 1 | 2,956,341 | 2,870,228 | 92,385.66 | 89,694.62 |
| set | stable | 100,000 | try-fold-full | 100,000 / keys | 1 | 146,346,527 | 146,260,361 | 1,463.47 | 1,462.60 |
| set | stable | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 223,663 | 137,497 | 6,989.47 | 4,296.78 |
| set | stable | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 275,454 | 189,288 | 8,607.94 | 5,915.25 |
| set | stable | 100,000 | union-half-overlap | 100,000 / keys | 1 | 9,337,956,914 | 9,337,868,793 | 93,379.57 | 93,378.69 |
| set | stable | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 11,714,980,190 | 11,698,102,042 | 58,574.90 | 58,490.51 |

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
| radix-map | retained | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 41,472 (-29,696) |
| radix-map | retained | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 62,976 (-8,192) |
| radix-map | retained | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 94,976 → 94,976 (0) |
| radix-map | retained | 100 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 94,976 → 94,976 (0) |
| radix-map | retained | 100 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 94,976 → 94,976 (0) |
| radix-map | retained | 100 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 94,976 → 94,976 (0) |
| radix-map | retained | 100 | corpus32_range | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 94,976 → 94,976 (0) |
| radix-map | retained | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 83,456 (12,288) |
| radix-map | retained | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,424 (256) |
| radix-map | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,680 (512) |
| radix-map | retained | 100 | page_first32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,712 → 71,168 (51,456) |
| radix-map | retained | 100 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | prefix_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,424 (256) |
| radix-map | retained | 100 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 70,912 (-256) |
| radix-map | retained | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,424 (256) |
| radix-map | retained | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 70,912 (-256) |
| radix-map | retained | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 71,168 → 71,168 (0) |
| radix-map | retained | 10,000 | clear_all_bounded | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 41,472 (-3,379,200) |
| radix-map | retained | 10,000 | clear_step32 | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,412,480 (-8,192) |
| radix-map | retained | 10,000 | contains_key_hit | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | contains_key_miss | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | corpus32_binary_and_empty_keys | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,444,480 → 3,444,480 (0) |
| radix-map | retained | 10,000 | corpus32_longest_prefix | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,444,480 → 3,444,480 (0) |
| radix-map | retained | 10,000 | corpus32_prefix_branching | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,444,480 → 3,444,480 (0) |
| radix-map | retained | 10,000 | corpus32_prefix_continuation | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,444,480 → 3,444,480 (0) |
| radix-map | retained | 10,000 | corpus32_range | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,444,480 → 3,444,480 (0) |
| radix-map | retained | 10,000 | cursor_keys_full | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | cursor_values_full | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | edit_hit_single | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | first | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | get_hit_batch32 | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | get_hit_single | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | get_miss_batch32 | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | get_miss_single | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | insert_existing_single | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | insert_new_batch32 | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,428,864 (8,192) |
| radix-map | retained | 10,000 | insert_new_single | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,928 (256) |
| radix-map | retained | 10,000 | is_empty | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | iter_full | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | iter_prefix32 | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | keys_full | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | keys_try_next_full | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | last | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | len | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | longest_prefix_hit | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | longest_prefix_miss | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | new_empty | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,421,184 (512) |
| radix-map | retained | 10,000 | page_first32 | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | page_seek75_next32 | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | populate | 18,153,472 → 21,299,200 (3,145,728) | 65,536 → 65,536 (0) | 19,712 → 3,420,672 (3,400,960) |
| radix-map | retained | 10,000 | prefix_iter_group | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | prefix_miss | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | prefix_page32 | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | put_existing_single | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | put_new_single | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,928 (256) |
| radix-map | retained | 10,000 | range_iter_seek75_page32 | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | range_seek75_page32 | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | remove_hit_single | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,416 (-256) |
| radix-map | retained | 10,000 | remove_miss_single | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | storage | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | swap_existing_single | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | swap_new_single | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,928 (256) |
| radix-map | retained | 10,000 | take_hit_single | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,416 (-256) |
| radix-map | retained | 10,000 | take_miss_single | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | try_next_full | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | try_next_key_full | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | values_full | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 10,000 | values_try_next_full | 21,299,200 → 21,299,200 (0) | 65,536 → 65,536 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | retained | 100,000 | clear_all_bounded | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 41,472 (-33,812,480) |
| radix-map | retained | 100,000 | clear_step32 | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,845,760 (-8,192) |
| radix-map | retained | 100,000 | contains_key_hit | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | contains_key_miss | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | corpus32_binary_and_empty_keys | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,877,760 → 33,877,760 (0) |
| radix-map | retained | 100,000 | corpus32_longest_prefix | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,877,760 → 33,877,760 (0) |
| radix-map | retained | 100,000 | corpus32_prefix_branching | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,877,760 → 33,877,760 (0) |
| radix-map | retained | 100,000 | corpus32_prefix_continuation | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,877,760 → 33,877,760 (0) |
| radix-map | retained | 100,000 | corpus32_range | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,877,760 → 33,877,760 (0) |
| radix-map | retained | 100,000 | cursor_keys_full | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | cursor_values_full | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | edit_hit_single | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | first | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | get_hit_batch32 | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | get_hit_single | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | get_miss_batch32 | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | get_miss_single | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | insert_existing_single | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | insert_new_batch32 | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,866,240 (12,288) |
| radix-map | retained | 100,000 | insert_new_single | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,854,208 (256) |
| radix-map | retained | 100,000 | is_empty | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | iter_full | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | iter_prefix32 | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | keys_full | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | keys_try_next_full | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | last | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | len | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | longest_prefix_hit | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | longest_prefix_miss | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | new_empty | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,854,464 (512) |
| radix-map | retained | 100,000 | page_first32 | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | page_seek75_next32 | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | populate | 18,153,472 → 51,970,048 (33,816,576) | 65,536 → 65,536 (0) | 19,712 → 33,853,952 (33,834,240) |
| radix-map | retained | 100,000 | prefix_iter_group | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | prefix_miss | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | prefix_page32 | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | put_existing_single | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | put_new_single | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,854,208 (256) |
| radix-map | retained | 100,000 | range_iter_seek75_page32 | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | range_seek75_page32 | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | remove_hit_single | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,696 (-256) |
| radix-map | retained | 100,000 | remove_miss_single | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | storage | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | swap_existing_single | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | swap_new_single | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,854,208 (256) |
| radix-map | retained | 100,000 | take_hit_single | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,696 (-256) |
| radix-map | retained | 100,000 | take_miss_single | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | try_next_full | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | try_next_key_full | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | values_full | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | retained | 100,000 | values_try_next_full | 51,970,048 → 51,970,048 (0) | 65,536 → 65,536 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 41,472 (-29,696) |
| radix-map | stable | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 62,976 (-8,192) |
| radix-map | stable | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 94,976 → 94,976 (0) |
| radix-map | stable | 100 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 94,976 → 94,976 (0) |
| radix-map | stable | 100 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 94,976 → 94,976 (0) |
| radix-map | stable | 100 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 94,976 → 94,976 (0) |
| radix-map | stable | 100 | corpus32_range | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 94,976 → 94,976 (0) |
| radix-map | stable | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 83,456 (12,288) |
| radix-map | stable | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,424 (256) |
| radix-map | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,680 (512) |
| radix-map | stable | 100 | page_first32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 71,168 (51,456) |
| radix-map | stable | 100 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | prefix_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,424 (256) |
| radix-map | stable | 100 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 70,912 (-256) |
| radix-map | stable | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,424 (256) |
| radix-map | stable | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 70,912 (-256) |
| radix-map | stable | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 71,168 → 71,168 (0) |
| radix-map | stable | 10,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 41,472 (-3,379,200) |
| radix-map | stable | 10,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,412,480 (-8,192) |
| radix-map | stable | 10,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,444,480 → 3,444,480 (0) |
| radix-map | stable | 10,000 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,444,480 → 3,444,480 (0) |
| radix-map | stable | 10,000 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,444,480 → 3,444,480 (0) |
| radix-map | stable | 10,000 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,444,480 → 3,444,480 (0) |
| radix-map | stable | 10,000 | corpus32_range | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,444,480 → 3,444,480 (0) |
| radix-map | stable | 10,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | first | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,428,864 (8,192) |
| radix-map | stable | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,928 (256) |
| radix-map | stable | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | keys_full | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | last | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | new_empty | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,421,184 (512) |
| radix-map | stable | 10,000 | page_first32 | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 4,521,984 (3,145,728) | 19,712 → 3,420,672 (3,400,960) |
| radix-map | stable | 10,000 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | prefix_miss | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,928 (256) |
| radix-map | stable | 10,000 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,416 (-256) |
| radix-map | stable | 10,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | storage | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,928 (256) |
| radix-map | stable | 10,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,416 (-256) |
| radix-map | stable | 10,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | values_full | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 10,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 4,521,984 → 4,521,984 (0) | 3,420,672 → 3,420,672 (0) |
| radix-map | stable | 100,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 41,472 (-33,812,480) |
| radix-map | stable | 100,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,845,760 (-8,192) |
| radix-map | stable | 100,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,877,760 → 33,877,760 (0) |
| radix-map | stable | 100,000 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,877,760 → 33,877,760 (0) |
| radix-map | stable | 100,000 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,877,760 → 33,877,760 (0) |
| radix-map | stable | 100,000 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,877,760 → 33,877,760 (0) |
| radix-map | stable | 100,000 | corpus32_range | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,877,760 → 33,877,760 (0) |
| radix-map | stable | 100,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | first | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,866,240 (12,288) |
| radix-map | stable | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,854,208 (256) |
| radix-map | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | keys_full | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | last | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | new_empty | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,854,464 (512) |
| radix-map | stable | 100,000 | page_first32 | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 35,192,832 (33,816,576) | 19,712 → 33,853,952 (33,834,240) |
| radix-map | stable | 100,000 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | prefix_miss | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,854,208 (256) |
| radix-map | stable | 100,000 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,696 (-256) |
| radix-map | stable | 100,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | storage | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,854,208 (256) |
| radix-map | stable | 100,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,696 (-256) |
| radix-map | stable | 100,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | values_full | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
| radix-map | stable | 100,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 35,192,832 → 35,192,832 (0) | 33,853,952 → 33,853,952 (0) |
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
| Collection::bind | capability_projection | Zero-storage capability projection; used when binding newly built output handles, not reported as a standalone storage operation. |

## Provenance and reproduction

- Run `bash bench/run.sh` from the repository root. The command builds, runs, verifies and renders the configured matrix.
- Runner: `5394cc360c816df4725dedb0ac0f92481d06ca94769998b3c5eb0be4ab86cf8f`.
- PocketIC: `pocket-ic-server 16.0.0`; SHA-256 `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
- Toolchain: `rustc 1.101.0-nightly (7df81381d 2026-10-14) binary: rustc commit-hash: 7df81381d027710708209f36b98d11b1c88f8d2e commit-date: 2026-10-14 host: x86_64-unknown-linux-gnu release: 1.101.0-nightly LLVM version: 23.1.3`.
- Archived raw-file SHA-256: `5af6edcd490df6e8cfcde890573e8324f98213689f72e5ebfddf1997279fd9d1` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [append-log-retained](artifacts/append-log-retained.wasm) | 1,021,782 | `2a786675cc4cb5cd92e070cc2a6c33872ef0b81e01a19e1ddaaafd49e77678a9` |
| [append-log-stable](artifacts/append-log-stable.wasm) | 1,021,827 | `d3f01cb1d7087c55ea98135082d27c87a23b70c7e65503a91ac7503ba690d2ca` |
| [blob-retained](artifacts/blob-retained.wasm) | 974,270 | `d8771bbd620b18bffaa14d77cea104e0f86257564b2a6865cce64d0a3f1de4fc` |
| [blob-stable](artifacts/blob-stable.wasm) | 974,294 | `f045f282c8a62e1a4fc88871a17ad1a09068f7d1295a3863ec0e3be6e3e2d262` |
| [bloom-filter-retained](artifacts/bloom-filter-retained.wasm) | 1,018,209 | `49e61e053c5a198a705259114d52560974e07fa9aa45e774063b1a947577a690` |
| [bloom-filter-stable](artifacts/bloom-filter-stable.wasm) | 1,018,262 | `5b00df55b2fe66c021792496341e928e978b8aea9685ba3874ccf030f58833db` |
| [cell-retained](artifacts/cell-retained.wasm) | 973,776 | `436249a1442a6fea5a39a32236a6706f014a728fe9ffa5eb003d6f1afb2b96da` |
| [cell-stable](artifacts/cell-stable.wasm) | 973,821 | `26a7f1861ad52cda578ed34a2ada430b4d22a3699161650e770636f0d5116a1a` |
| [deque-retained](artifacts/deque-retained.wasm) | 1,021,578 | `d952b5483f59d4f6ed18be131444ac612760c873a5e78e6517237dea03fb0aa8` |
| [deque-stable](artifacts/deque-stable.wasm) | 1,021,623 | `9b33a2d6ccb6cc751aa5e74b1a5553fb230ef144335acd77bab701f4fb674964` |
| [hash-map-retained](artifacts/hash-map-retained.wasm) | 1,073,552 | `f80cf45c3324f5d75c9defd56f54c3a59632456e5837fb235ae8a492e27c93d7` |
| [hash-map-stable](artifacts/hash-map-stable.wasm) | 1,073,605 | `141d0645caef4fe2c7dabee9ef0d22f16769ee07f2bf3d2b4139ccc7b8e84b7d` |
| [hash-set-retained](artifacts/hash-set-retained.wasm) | 1,054,909 | `be479e08f660c513dabf9335986040ee25e07d33941670a28e77dd376d963d98` |
| [hash-set-stable](artifacts/hash-set-stable.wasm) | 1,054,962 | `4a4cf577b1ffa288faae7d8622845b4dd54c1c10fb9cda379bbb56c41ad6e38e` |
| [history-ring-retained](artifacts/history-ring-retained.wasm) | 1,018,151 | `d533c592d7022af964781a044351214f3868354ff8afd6260b9be2effe219271` |
| [history-ring-stable](artifacts/history-ring-stable.wasm) | 1,018,196 | `ebb580da30bacde642056c5df8c0e70208221fa3f8ac2acf4f7bf9c3227f79ab` |
| [map-retained](artifacts/map-retained.wasm) | 1,237,880 | `2bdb15ae16eb101776aedb4f3c9b7d5d90cf02801c01bfc850b58ee134a1b371` |
| [map-stable](artifacts/map-stable.wasm) | 1,236,908 | `e4dcdcbf18921efb14537df1ed4248f37f3881fe79fb769e0e9b5c26b821957f` |
| [node-store-retained](artifacts/node-store-retained.wasm) | 1,076,949 | `fe4f65b4c47e967e11df4c01cf33d1953a51bea791f562d045af4ba89a5d33f6` |
| [node-store-stable](artifacts/node-store-stable.wasm) | 1,077,004 | `ed9028bfd0929d7e957923408b07da3f67b5c22ac0e1330ce3bc0a54f42b1477` |
| [radix-map-retained](artifacts/radix-map-retained.wasm) | 1,070,036 | `dbb5cf7872d752c595e01b0eaabeeb1c3e9f08a6316d4fcfe51f7214780d24b3` |
| [radix-map-stable](artifacts/radix-map-stable.wasm) | 1,070,089 | `a047b3d96d85c77d1c8da35bdf28bf84e22873b90e0db24595d27b2764e37907` |
| [rtree-retained](artifacts/rtree-retained.wasm) | 1,000,726 | `35d46d3a7a61159e5267c1cea977869d3d7a5ed55ee26cc17186c38a632eb43a` |
| [rtree-stable](artifacts/rtree-stable.wasm) | 1,000,750 | `baecb41709ba97843c29389a208634183f6b2b7754d62e1b78cd8e5729473302` |
| [set-retained](artifacts/set-retained.wasm) | 1,162,545 | `418b47b5ebbf28bb8c0af28925f6c0dc94d8ee7203ac9e529fd89d6e377263a2` |
| [set-stable](artifacts/set-stable.wasm) | 1,162,617 | `267dba5410751a10309003ae411b5b0188e52c674d53c541e828c49acbe37bca` |
