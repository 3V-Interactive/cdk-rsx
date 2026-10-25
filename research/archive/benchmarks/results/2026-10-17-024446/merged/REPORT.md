# cdk-rsx collection API benchmark — 2026-10-17 02:48:33 UTC

Focused configuration (complete for the selected cases): 1,960 cases, 1,960 verified samples, 8,982 measured canister messages; 1 trial(s) per case. Sizes: 100, 100,000. Placements: retained, stable.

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
| append-log | retained | 100 | populate | 100 / entry | 1 | 661,502 | 576,104 | 6,615.02 | 5,761.04 |
| append-log | retained | 100 | prune_before_budget256 | 100 / entry | 1 | 220,644 | 135,126 | 2,206.44 | 1,351.26 |
| append-log | retained | 100 | prune_before_budget32 | 32 / entry | 1 | 188,741 | 103,223 | 5,898.16 | 3,225.72 |
| append-log | retained | 100 | prune_before_noop | 1 / call | 1 | 95,600 | 10,082 | 95,600 | 10,082 |
| append-log | retained | 100 | prune_before_single | 1 / entry | 1 | 178,871 | 93,353 | 178,871 | 93,353 |
| append-log | retained | 100 | read_page_end | 1 / call | 1 | 96,568 | 11,125 | 96,568 | 11,125 |
| append-log | retained | 100 | read_page_middle32 | 32 / entry | 1 | 103,516 | 18,073 | 3,234.88 | 564.78 |
| append-log | retained | 100 | read_page_tail32 | 8 / entry | 1 | 100,079 | 14,636 | 12,509.88 | 1,829.50 |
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
| append-log | retained | 100,000 | populate | 100,000 / entry | 196 | 557,423,834 | 540,687,356 | 5,574.24 | 5,406.87 |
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
| append-log | stable | 100 | populate | 100 / entry | 1 | 796,578 | 710,958 | 7,965.78 | 7,109.58 |
| append-log | stable | 100 | prune_before_budget256 | 100 / entry | 1 | 377,287 | 291,547 | 3,772.87 | 2,915.47 |
| append-log | stable | 100 | prune_before_budget32 | 32 / entry | 1 | 348,567 | 262,827 | 10,892.72 | 8,213.34 |
| append-log | stable | 100 | prune_before_noop | 1 / call | 1 | 176,543 | 90,803 | 176,543 | 90,803 |
| append-log | stable | 100 | prune_before_single | 1 / entry | 1 | 339,633 | 253,893 | 339,633 | 253,893 |
| append-log | stable | 100 | read_page_end | 1 / call | 1 | 177,511 | 91,846 | 177,511 | 91,846 |
| append-log | stable | 100 | read_page_middle32 | 32 / entry | 1 | 186,018 | 100,245 | 5,813.06 | 3,132.66 |
| append-log | stable | 100 | read_page_tail32 | 8 / entry | 1 | 182,524 | 96,745 | 22,815.50 | 12,093.12 |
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
| append-log | stable | 100,000 | populate | 100,000 / entry | 196 | 566,479,841 | 549,699,851 | 5,664.80 | 5,497.00 |
| append-log | stable | 100,000 | prune_before_budget256 | 256 / entry | 1 | 512,169 | 426,429 | 2,000.66 | 1,665.74 |
| append-log | stable | 100,000 | prune_before_budget32 | 32 / entry | 1 | 431,382 | 345,642 | 13,480.69 | 10,801.31 |
| append-log | stable | 100,000 | prune_before_noop | 1 / call | 1 | 176,543 | 90,803 | 176,543 | 90,803 |
| append-log | stable | 100,000 | prune_before_single | 1 / entry | 1 | 339,633 | 253,893 | 339,633 | 253,893 |
| append-log | stable | 100,000 | read_page_end | 1 / call | 1 | 177,511 | 91,846 | 177,511 | 91,846 |
| append-log | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 266,189 | 180,410 | 8,318.41 | 5,637.81 |
| append-log | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 182,410 | 96,745 | 22,801.25 | 12,093.12 |
| blob | retained | 100 | append_byte | 1 / byte | 1 | 182,907 | 97,502 | 182,907 | 97,502 |
| blob | retained | 100 | append_chunk16000 | 16,000 / byte | 1 | 392,276 | 306,606 | 24.52 | 19.16 |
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
| blob | retained | 100 | populate | 100 / byte | 1 | 382,221 | 296,706 | 3,822.21 | 2,967.06 |
| blob | retained | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 104,634 | 18,893 | 6,539.62 | 1,180.81 |
| blob | retained | 100 | read_range_eof | 1 / call | 1 | 97,333 | 11,965 | 97,333 | 11,965 |
| blob | retained | 100 | read_range_first64 | 64 / byte | 1 | 105,074 | 19,333 | 1,641.78 | 302.08 |
| blob | retained | 100 | read_range_full | 100 / byte | 1 | 105,530 | 19,789 | 1,055.30 | 197.89 |
| blob | retained | 100 | read_range_middle128 | 50 / byte | 1 | 105,012 | 19,271 | 2,100.24 | 385.42 |
| blob | retained | 100 | read_range_past_eof | 1 / call | 1 | 98,002 | 12,634 | 98,002 | 12,634 |
| blob | retained | 100 | stats | 1 / call | 1 | 96,861 | 11,493 | 96,861 | 11,493 |
| blob | retained | 100,000 | append_byte | 1 / byte | 1 | 343,422 | 257,753 | 343,422 | 257,753 |
| blob | retained | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 392,295 | 306,626 | 24.52 | 19.16 |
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
| blob | retained | 100,000 | populate | 100,000 / byte | 7 | 3,196,142 | 2,595,720 | 31.96 | 25.96 |
| blob | retained | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 192,236 | 106,240 | 1,501.84 | 830 |
| blob | retained | 100,000 | read_range_eof | 1 / call | 1 | 97,821 | 12,199 | 97,821 | 12,199 |
| blob | retained | 100,000 | read_range_first64 | 64 / byte | 1 | 105,552 | 19,556 | 1,649.25 | 305.56 |
| blob | retained | 100,000 | read_range_full | 100,000 / byte | 1 | 1,783,259 | 1,697,263 | 17.83 | 16.97 |
| blob | retained | 100,000 | read_range_middle128 | 128 / byte | 1 | 186,302 | 100,306 | 1,455.48 | 783.64 |
| blob | retained | 100,000 | read_range_past_eof | 1 / call | 1 | 98,502 | 12,880 | 98,502 | 12,880 |
| blob | retained | 100,000 | stats | 1 / call | 1 | 97,335 | 11,713 | 97,335 | 11,713 |
| blob | stable | 100 | append_byte | 1 / byte | 1 | 343,494 | 257,753 | 343,494 | 257,753 |
| blob | stable | 100 | append_chunk16000 | 16,000 / byte | 1 | 551,560 | 465,668 | 34.47 | 29.10 |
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
| blob | stable | 100 | populate | 100 / byte | 1 | 375,959 | 289,980 | 3,759.59 | 2,899.80 |
| blob | stable | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 185,016 | 99,053 | 11,563.50 | 6,190.81 |
| blob | stable | 100 | read_range_eof | 1 / call | 1 | 178,276 | 92,686 | 178,276 | 92,686 |
| blob | stable | 100 | read_range_first64 | 64 / byte | 1 | 185,456 | 99,493 | 2,897.75 | 1,554.58 |
| blob | stable | 100 | read_range_full | 100 / byte | 1 | 185,912 | 99,949 | 1,859.12 | 999.49 |
| blob | stable | 100 | read_range_middle128 | 50 / byte | 1 | 185,394 | 99,431 | 3,707.88 | 1,988.62 |
| blob | stable | 100 | read_range_past_eof | 1 / call | 1 | 178,945 | 93,355 | 178,945 | 93,355 |
| blob | stable | 100 | stats | 1 / call | 1 | 177,804 | 92,214 | 177,804 | 92,214 |
| blob | stable | 100,000 | append_byte | 1 / byte | 1 | 423,784 | 337,893 | 423,784 | 337,893 |
| blob | stable | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 714,731 | 628,840 | 44.67 | 39.30 |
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
| blob | stable | 100,000 | populate | 100,000 / byte | 7 | 3,973,946 | 3,371,628 | 39.74 | 33.72 |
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
| bloom-filter | retained | 100 | new_empty | 1 / calls | 1 | 258,155 | 170,880 | 258,155 | 170,880 |
| bloom-filter | retained | 100 | populate | 100 / insertion | 1 | 656,790 | 571,047 | 6,567.90 | 5,710.47 |
| bloom-filter | retained | 100 | with_config | 1 / calls | 1 | 258,252 | 170,977 | 258,252 | 170,977 |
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
| bloom-filter | retained | 100,000 | new_empty | 1 / calls | 1 | 250,531 | 163,256 | 250,531 | 163,256 |
| bloom-filter | retained | 100,000 | populate | 100,000 / insertion | 196 | 605,140,174 | 588,333,615 | 6,051.40 | 5,883.34 |
| bloom-filter | retained | 100,000 | with_config | 1 / calls | 1 | 250,628 | 163,353 | 250,628 | 163,353 |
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
| bloom-filter | stable | 100 | new_empty | 1 / calls | 1 | 409,724 | 322,227 | 409,724 | 322,227 |
| bloom-filter | stable | 100 | populate | 100 / insertion | 1 | 791,099 | 705,020 | 7,910.99 | 7,050.20 |
| bloom-filter | stable | 100 | with_config | 1 / calls | 1 | 409,821 | 322,324 | 409,821 | 322,324 |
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
| bloom-filter | stable | 100,000 | new_empty | 1 / calls | 1 | 409,724 | 322,227 | 409,724 | 322,227 |
| bloom-filter | stable | 100,000 | populate | 100,000 / insertion | 196 | 601,224,441 | 584,374,028 | 6,012.24 | 5,843.74 |
| bloom-filter | stable | 100,000 | with_config | 1 / calls | 1 | 409,821 | 322,324 | 409,821 | 322,324 |
| cell | retained | 100 | edit_each_byte | 100 / byte | 1 | 184,674 | 98,861 | 1,846.74 | 988.61 |
| cell | retained | 100 | get | 100 / byte | 1 | 101,525 | 15,712 | 1,015.25 | 157.12 |
| cell | retained | 100 | populate | 1 / set | 1 | 186,924 | 101,403 | 186,924 | 101,403 |
| cell | retained | 100 | replace_grow | 1 / call | 1 | 202,421 | 116,618 | 202,421 | 116,618 |
| cell | retained | 100 | replace_same_size | 1 / call | 1 | 185,001 | 99,198 | 185,001 | 99,198 |
| cell | retained | 100 | set_empty | 1 / call | 1 | 182,202 | 96,752 | 182,202 | 96,752 |
| cell | retained | 100 | set_grow | 1 / call | 1 | 198,741 | 112,938 | 198,741 | 112,938 |
| cell | retained | 100 | set_same_size | 1 / call | 1 | 181,196 | 95,406 | 181,196 | 95,406 |
| cell | retained | 100 | set_shrink | 1 / call | 1 | 181,826 | 96,013 | 181,826 | 96,013 |
| cell | retained | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,307,486 | 2,221,673 | 23.07 | 22.22 |
| cell | retained | 100,000 | get | 100,000 / byte | 1 | 1,420,159 | 1,334,346 | 14.20 | 13.34 |
| cell | retained | 100,000 | populate | 1 / set | 1 | 1,223,200 | 1,137,679 | 1,223,200 | 1,137,679 |
| cell | retained | 100,000 | replace_grow | 1 / call | 1 | 2,604,184 | 2,518,106 | 2,604,184 | 2,518,106 |
| cell | retained | 100,000 | replace_same_size | 1 / call | 1 | 2,603,260 | 2,517,182 | 2,603,260 | 2,517,182 |
| cell | retained | 100,000 | set_empty | 1 / call | 1 | 342,202 | 256,752 | 342,202 | 256,752 |
| cell | retained | 100,000 | set_grow | 1 / call | 1 | 1,281,511 | 1,195,433 | 1,281,511 | 1,195,433 |
| cell | retained | 100,000 | set_same_size | 1 / call | 1 | 1,280,587 | 1,194,509 | 1,280,587 | 1,194,509 |
| cell | retained | 100,000 | set_shrink | 1 / call | 1 | 971,319 | 885,241 | 971,319 | 885,241 |
| cell | stable | 100 | edit_each_byte | 100 / byte | 1 | 346,802 | 260,666 | 3,468.02 | 2,606.66 |
| cell | stable | 100 | get | 100 / byte | 1 | 183,971 | 97,835 | 1,839.71 | 978.35 |
| cell | stable | 100 | populate | 1 / set | 1 | 348,690 | 262,833 | 348,690 | 262,833 |
| cell | stable | 100 | replace_grow | 1 / call | 1 | 365,148 | 279,129 | 365,148 | 279,129 |
| cell | stable | 100 | replace_same_size | 1 / call | 1 | 347,358 | 261,219 | 347,358 | 261,219 |
| cell | stable | 100 | set_empty | 1 / call | 1 | 344,874 | 259,202 | 344,874 | 259,202 |
| cell | stable | 100 | set_grow | 1 / call | 1 | 359,811 | 273,786 | 359,811 | 273,786 |
| cell | stable | 100 | set_same_size | 1 / call | 1 | 341,884 | 255,872 | 341,884 | 255,872 |
| cell | stable | 100 | set_shrink | 1 / call | 1 | 342,514 | 256,479 | 342,514 | 256,479 |
| cell | stable | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,909,468 | 2,823,305 | 29.09 | 28.23 |
| cell | stable | 100,000 | get | 100,000 / byte | 1 | 2,022,234 | 1,936,071 | 20.22 | 19.36 |
| cell | stable | 100,000 | populate | 1 / set | 1 | 1,380,900 | 1,295,043 | 1,380,900 | 1,295,043 |
| cell | stable | 100,000 | replace_grow | 1 / call | 1 | 3,046,122 | 2,959,854 | 3,046,122 | 2,959,854 |
| cell | stable | 100,000 | replace_same_size | 1 / call | 1 | 3,045,198 | 2,958,930 | 3,045,198 | 2,958,930 |
| cell | stable | 100,000 | set_empty | 1 / call | 1 | 502,576 | 416,904 | 502,576 | 416,904 |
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
| deque | retained | 100 | populate | 100 / entry | 1 | 642,025 | 556,809 | 6,420.25 | 5,568.09 |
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
| deque | retained | 100,000 | populate | 100,000 / entry | 196 | 542,855,806 | 526,129,668 | 5,428.56 | 5,261.30 |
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
| deque | stable | 100 | populate | 100 / entry | 1 | 777,057 | 691,619 | 7,770.57 | 6,916.19 |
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
| deque | stable | 100,000 | populate | 100,000 / entry | 196 | 551,911,754 | 535,142,104 | 5,519.12 | 5,351.42 |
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
| hash-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 2,955,855 | 2,870,081 | 29,558.55 | 28,700.81 |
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
| hash-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 752,215 | 666,472 | 23,506.72 | 20,827.25 |
| hash-map | retained | 100 | insert_new_single | 1 / calls | 1 | 198,680 | 112,906 | 198,680 | 112,906 |
| hash-map | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 199,541 | 113,767 | 199,541 | 113,767 |
| hash-map | retained | 100 | is_empty | 1 / calls | 1 | 96,852 | 11,409 | 96,852 | 11,409 |
| hash-map | retained | 100 | iter_full | 100 / entries | 1 | 388,212 | 302,385 | 3,882.12 | 3,023.85 |
| hash-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 221,836 | 135,910 | 6,932.38 | 4,247.19 |
| hash-map | retained | 100 | keys_full | 100 / entries | 1 | 349,032 | 263,205 | 3,490.32 | 2,632.05 |
| hash-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 348,144 | 262,317 | 3,481.44 | 2,623.17 |
| hash-map | retained | 100 | len | 1 / calls | 1 | 96,859 | 11,416 | 96,859 | 11,416 |
| hash-map | retained | 100 | new_empty | 1 / calls | 1 | 248,049 | 160,774 | 248,049 | 160,774 |
| hash-map | retained | 100 | populate | 100 / entry | 1 | 2,115,529 | 2,029,338 | 21,155.29 | 20,293.38 |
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
| hash-map | retained | 100,000 | all_false | 1 / calls | 1 | 442,491 | 356,664 | 442,491 | 356,664 |
| hash-map | retained | 100,000 | all_true | 1 / calls | 1 | 397,784,757 | 397,698,930 | 397,784,757 | 397,698,930 |
| hash-map | retained | 100,000 | any_false | 1 / calls | 1 | 397,884,709 | 397,798,882 | 397,884,709 | 397,798,882 |
| hash-map | retained | 100,000 | any_true | 1 / calls | 1 | 126,485,377 | 126,399,550 | 126,485,377 | 126,399,550 |
| hash-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,082,748,558 | 11,074,342,717 | 110,827.49 | 110,743.43 |
| hash-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 6,822,066 | 6,736,292 | 213,189.56 | 210,509.12 |
| hash-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 430,064 | 344,237 | 430,064 | 344,237 |
| hash-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 349,288 | 263,461 | 349,288 | 263,461 |
| hash-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 361,183,703 | 361,097,876 | 3,611.84 | 3,610.98 |
| hash-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 400,283,701 | 400,197,874 | 4,002.84 | 4,001.98 |
| hash-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 594,550 | 508,776 | 594,550 | 508,776 |
| hash-map | retained | 100,000 | edit_miss_single | 1 / calls | 1 | 347,795 | 262,021 | 347,795 | 262,021 |
| hash-map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 8,499,013 | 8,412,881 | 265,594.16 | 262,902.53 |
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
| hash-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,570,188 | 7,484,202 | 236,568.38 | 233,881.31 |
| hash-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 684,337 | 598,563 | 684,337 | 598,563 |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 836,362 | 750,130 | 836,362 | 750,130 |
| hash-map | retained | 100,000 | is_empty | 1 / calls | 1 | 96,972 | 11,529 | 96,972 | 11,529 |
| hash-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 400,683,177 | 400,597,350 | 4,006.83 | 4,005.97 |
| hash-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,735,667 | 2,649,720 | 85,489.59 | 82,803.75 |
| hash-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 361,183,497 | 361,097,670 | 3,611.83 | 3,610.98 |
| hash-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 360,684,025 | 360,598,198 | 3,606.84 | 3,605.98 |
| hash-map | retained | 100,000 | len | 1 / calls | 1 | 96,979 | 11,536 | 96,979 | 11,536 |
| hash-map | retained | 100,000 | new_empty | 1 / calls | 1 | 567,914 | 480,639 | 567,914 | 480,639 |
| hash-map | retained | 100,000 | populate | 100,000 / entry | 196 | 6,365,407,260 | 6,348,504,541 | 63,654.07 | 63,485.05 |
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
| hash-map | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 8,501,606 | 8,415,506 | 265,675.19 | 262,984.56 |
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
| hash-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 3,386,089 | 3,299,979 | 33,860.89 | 32,999.79 |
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
| hash-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 918,913 | 832,834 | 28,716.03 | 26,026.06 |
| hash-map | stable | 100 | insert_new_single | 1 / calls | 1 | 361,162 | 275,052 | 361,162 | 275,052 |
| hash-map | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 362,074 | 275,964 | 362,074 | 275,964 |
| hash-map | stable | 100 | is_empty | 1 / calls | 1 | 177,795 | 92,130 | 177,795 | 92,130 |
| hash-map | stable | 100 | iter_full | 100 / entries | 1 | 535,152 | 448,989 | 5,351.52 | 4,489.89 |
| hash-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 325,323 | 239,051 | 10,166.34 | 7,470.34 |
| hash-map | stable | 100 | keys_full | 100 / entries | 1 | 485,572 | 399,409 | 4,855.72 | 3,994.09 |
| hash-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 484,655 | 398,492 | 4,846.55 | 3,984.92 |
| hash-map | stable | 100 | len | 1 / calls | 1 | 177,802 | 92,137 | 177,802 | 92,137 |
| hash-map | stable | 100 | new_empty | 1 / calls | 1 | 401,520 | 314,023 | 401,520 | 314,023 |
| hash-map | stable | 100 | populate | 100 / entry | 1 | 2,139,649 | 2,053,128 | 21,396.49 | 20,531.28 |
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
| hash-map | stable | 100,000 | all_false | 1 / calls | 1 | 286,907 | 200,858 | 286,907 | 200,858 |
| hash-map | stable | 100,000 | all_true | 1 / calls | 1 | 491,578,643 | 491,492,594 | 491,578,643 | 491,492,594 |
| hash-map | stable | 100,000 | any_false | 1 / calls | 1 | 491,678,595 | 491,592,546 | 491,678,595 | 491,592,546 |
| hash-map | stable | 100,000 | any_true | 1 / calls | 1 | 150,071,427 | 149,985,378 | 150,071,427 | 149,985,378 |
| hash-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,709,498,970 | 11,701,071,393 | 117,094.99 | 117,010.71 |
| hash-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 7,302,437 | 7,216,441 | 228,201.16 | 225,513.78 |
| hash-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 195,310 | 109,116 | 195,310 | 109,116 |
| hash-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 194,398 | 108,204 | 194,398 | 108,204 |
| hash-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 444,610,454 | 444,524,291 | 4,446.10 | 4,445.24 |
| hash-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 494,110,452 | 494,024,289 | 4,941.10 | 4,940.24 |
| hash-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 439,495 | 353,499 | 439,495 | 353,499 |
| hash-map | stable | 100,000 | edit_miss_single | 1 / calls | 1 | 192,597 | 106,601 | 192,597 | 106,601 |
| hash-map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 6,092,639 | 6,006,161 | 190,394.97 | 187,692.53 |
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
| hash-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,742,457 | 6,656,093 | 210,701.78 | 208,002.91 |
| hash-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 768,058 | 682,062 | 768,058 | 682,062 |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,072,785 | 986,320 | 1,072,785 | 986,320 |
| hash-map | stable | 100,000 | is_empty | 1 / calls | 1 | 177,915 | 92,250 | 177,915 | 92,250 |
| hash-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 494,477,297 | 494,391,134 | 4,944.77 | 4,943.91 |
| hash-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,688,582 | 2,602,413 | 84,018.19 | 81,325.41 |
| hash-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 444,577,617 | 444,491,454 | 4,445.78 | 4,444.91 |
| hash-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 444,110,776 | 444,024,613 | 4,441.11 | 4,440.25 |
| hash-map | stable | 100,000 | len | 1 / calls | 1 | 177,922 | 92,257 | 177,922 | 92,257 |
| hash-map | stable | 100,000 | new_empty | 1 / calls | 1 | 401,520 | 314,023 | 401,520 | 314,023 |
| hash-map | stable | 100,000 | populate | 100,000 / entry | 196 | 6,505,361,220 | 6,488,387,907 | 65,053.61 | 64,883.88 |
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
| hash-map | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 6,086,890 | 6,000,557 | 190,215.31 | 187,517.41 |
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
| hash-set | retained | 100 | clear_all_bounded | 100 / entries | 1 | 2,916,301 | 2,830,527 | 29,163.01 | 28,305.27 |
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
| hash-set | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 732,133 | 646,390 | 22,879.16 | 20,199.69 |
| hash-set | retained | 100 | insert_new_single | 1 / calls | 1 | 198,071 | 112,297 | 198,071 | 112,297 |
| hash-set | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 198,930 | 113,156 | 198,930 | 113,156 |
| hash-set | retained | 100 | is_empty | 1 / calls | 1 | 96,854 | 11,411 | 96,854 | 11,411 |
| hash-set | retained | 100 | iter_full | 100 / entries | 1 | 324,595 | 238,768 | 3,245.95 | 2,387.68 |
| hash-set | retained | 100 | iter_prefix32 | 32 / entries | 1 | 184,061 | 98,255 | 5,751.91 | 3,070.47 |
| hash-set | retained | 100 | len | 1 / calls | 1 | 96,863 | 11,420 | 96,863 | 11,420 |
| hash-set | retained | 100 | new_empty | 1 / calls | 1 | 248,073 | 160,798 | 248,073 | 160,798 |
| hash-set | retained | 100 | populate | 100 / entry | 1 | 2,057,683 | 1,971,469 | 20,576.83 | 19,714.69 |
| hash-set | retained | 100 | remove_hit_single | 1 / calls | 1 | 191,042 | 105,268 | 191,042 | 105,268 |
| hash-set | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,243 | 16,469 | 102,243 | 16,469 |
| hash-set | retained | 100 | storage | 1 / calls | 1 | 95,495 | 10,052 | 95,495 | 10,052 |
| hash-set | retained | 100 | take_hit_single | 1 / calls | 1 | 197,986 | 112,212 | 197,986 | 112,212 |
| hash-set | retained | 100 | take_miss_single | 1 / calls | 1 | 102,111 | 16,337 | 102,111 | 16,337 |
| hash-set | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 554,621 | 468,992 | 17,331.91 | 14,656 |
| hash-set | retained | 100 | try_next_full | 100 / entries | 1 | 323,605 | 237,778 | 3,236.05 | 2,377.78 |
| hash-set | retained | 100,000 | all_false | 1 / calls | 1 | 441,885 | 356,058 | 441,885 | 356,058 |
| hash-set | retained | 100,000 | all_true | 1 / calls | 1 | 335,206,063 | 335,120,236 | 335,206,063 | 335,120,236 |
| hash-set | retained | 100,000 | any_false | 1 / calls | 1 | 335,306,005 | 335,220,178 | 335,306,005 | 335,220,178 |
| hash-set | retained | 100,000 | any_true | 1 / calls | 1 | 110,745,866 | 110,660,039 | 110,745,866 | 110,660,039 |
| hash-set | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,043,153,066 | 11,034,747,225 | 110,431.53 | 110,347.47 |
| hash-set | retained | 100,000 | clear_step32 | 32 / entries | 1 | 6,809,440 | 6,723,666 | 212,795 | 210,114.56 |
| hash-set | retained | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 6,881,400 | 6,795,718 | 215,043.75 | 212,366.19 |
| hash-set | retained | 100,000 | contains_hit_single | 1 / calls | 1 | 430,199 | 344,372 | 430,199 | 344,372 |
| hash-set | retained | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 4,359,467 | 4,273,785 | 136,233.34 | 133,555.78 |
| hash-set | retained | 100,000 | contains_miss_single | 1 / calls | 1 | 349,541 | 263,714 | 349,541 | 263,714 |
| hash-set | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 7,290,771 | 7,204,639 | 227,836.59 | 225,144.97 |
| hash-set | retained | 100,000 | find_hit | 1 / calls | 1 | 110,745,871 | 110,660,044 | 110,745,871 | 110,660,044 |
| hash-set | retained | 100,000 | find_miss | 1 / calls | 1 | 335,306,013 | 335,220,186 | 335,306,013 | 335,220,186 |
| hash-set | retained | 100,000 | fold_full | 100,000 / entries | 1 | 335,205,254 | 335,119,427 | 3,352.05 | 3,351.19 |
| hash-set | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 336,005,337 | 335,919,510 | 3,360.05 | 3,359.20 |
| hash-set | retained | 100,000 | get_hit_single | 1 / calls | 1 | 430,588 | 344,761 | 430,588 | 344,761 |
| hash-set | retained | 100,000 | get_miss_single | 1 / calls | 1 | 349,555 | 263,728 | 349,555 | 263,728 |
| hash-set | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 428,350 | 342,576 | 428,350 | 342,576 |
| hash-set | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,549,176 | 7,463,190 | 235,911.75 | 233,224.69 |
| hash-set | retained | 100,000 | insert_new_single | 1 / calls | 1 | 683,730 | 597,956 | 683,730 | 597,956 |
| hash-set | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 835,746 | 749,514 | 835,746 | 749,514 |
| hash-set | retained | 100,000 | is_empty | 1 / calls | 1 | 96,974 | 11,531 | 96,974 | 11,531 |
| hash-set | retained | 100,000 | iter_full | 100,000 / entries | 1 | 336,704,566 | 336,618,739 | 3,367.05 | 3,366.19 |
| hash-set | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,696,315 | 2,610,488 | 84,259.84 | 81,577.75 |
| hash-set | retained | 100,000 | len | 1 / calls | 1 | 96,983 | 11,540 | 96,983 | 11,540 |
| hash-set | retained | 100,000 | new_empty | 1 / calls | 1 | 567,938 | 480,663 | 567,938 | 480,663 |
| hash-set | retained | 100,000 | populate | 100,000 / entry | 196 | 6,307,986,283 | 6,291,101,696 | 63,079.86 | 62,911.02 |
| hash-set | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 676,878 | 591,104 | 676,878 | 591,104 |
| hash-set | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 347,638 | 261,864 | 347,638 | 261,864 |
| hash-set | retained | 100,000 | storage | 1 / calls | 1 | 95,495 | 10,052 | 95,495 | 10,052 |
| hash-set | retained | 100,000 | take_hit_single | 1 / calls | 1 | 688,993 | 603,219 | 688,993 | 603,219 |
| hash-set | retained | 100,000 | take_miss_single | 1 / calls | 1 | 347,506 | 261,732 | 347,506 | 261,732 |
| hash-set | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 7,291,886 | 7,205,786 | 227,871.44 | 225,180.81 |
| hash-set | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 335,704,576 | 335,618,749 | 3,357.05 | 3,356.19 |
| hash-set | stable | 100 | all_false | 1 / calls | 1 | 195,536 | 109,373 | 195,536 | 109,373 |
| hash-set | stable | 100 | all_true | 1 / calls | 1 | 461,012 | 374,849 | 461,012 | 374,849 |
| hash-set | stable | 100 | any_false | 1 / calls | 1 | 461,054 | 374,891 | 461,054 | 374,891 |
| hash-set | stable | 100 | any_true | 1 / calls | 1 | 207,589 | 121,426 | 207,589 | 121,426 |
| hash-set | stable | 100 | clear_all_bounded | 100 / entries | 1 | 3,346,535 | 3,260,425 | 33,465.35 | 32,604.25 |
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
| hash-set | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 898,831 | 812,752 | 28,088.47 | 25,398.50 |
| hash-set | stable | 100 | insert_new_single | 1 / calls | 1 | 360,553 | 274,443 | 360,553 | 274,443 |
| hash-set | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 361,463 | 275,353 | 361,463 | 275,353 |
| hash-set | stable | 100 | is_empty | 1 / calls | 1 | 177,797 | 92,132 | 177,797 | 92,132 |
| hash-set | stable | 100 | iter_full | 100 / entries | 1 | 461,135 | 374,972 | 4,611.35 | 3,749.72 |
| hash-set | stable | 100 | iter_prefix32 | 32 / entries | 1 | 283,542 | 197,260 | 8,860.69 | 6,164.38 |
| hash-set | stable | 100 | len | 1 / calls | 1 | 177,806 | 92,141 | 177,806 | 92,141 |
| hash-set | stable | 100 | new_empty | 1 / calls | 1 | 401,544 | 314,047 | 401,544 | 314,047 |
| hash-set | stable | 100 | populate | 100 / entry | 1 | 2,096,793 | 2,010,355 | 20,967.93 | 20,103.55 |
| hash-set | stable | 100 | remove_hit_single | 1 / calls | 1 | 354,162 | 268,052 | 354,162 | 268,052 |
| hash-set | stable | 100 | remove_miss_single | 1 / calls | 1 | 185,806 | 99,696 | 185,806 | 99,696 |
| hash-set | stable | 100 | storage | 1 / calls | 1 | 176,438 | 90,773 | 176,438 | 90,773 |
| hash-set | stable | 100 | take_hit_single | 1 / calls | 1 | 362,788 | 276,678 | 362,788 | 276,678 |
| hash-set | stable | 100 | take_miss_single | 1 / calls | 1 | 185,674 | 99,564 | 185,674 | 99,564 |
| hash-set | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 749,429 | 663,464 | 23,419.66 | 20,733.25 |
| hash-set | stable | 100 | try_next_full | 100 / entries | 1 | 460,145 | 373,982 | 4,601.45 | 3,739.82 |
| hash-set | stable | 100,000 | all_false | 1 / calls | 1 | 286,197 | 200,148 | 286,197 | 200,148 |
| hash-set | stable | 100,000 | all_true | 1 / calls | 1 | 418,599,949 | 418,513,900 | 418,599,949 | 418,513,900 |
| hash-set | stable | 100,000 | any_false | 1 / calls | 1 | 418,699,891 | 418,613,842 | 418,699,891 | 418,613,842 |
| hash-set | stable | 100,000 | any_true | 1 / calls | 1 | 131,716,212 | 131,630,163 | 131,716,212 | 131,630,163 |
| hash-set | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,669,903,478 | 11,661,475,901 | 116,699.03 | 116,614.76 |
| hash-set | stable | 100,000 | clear_step32 | 32 / entries | 1 | 7,289,811 | 7,203,815 | 227,806.59 | 225,119.22 |
| hash-set | stable | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 1,140,679 | 1,054,651 | 35,646.22 | 32,957.84 |
| hash-set | stable | 100,000 | contains_hit_single | 1 / calls | 1 | 195,169 | 109,120 | 195,169 | 109,120 |
| hash-set | stable | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 915,176 | 829,148 | 28,599.25 | 25,910.88 |
| hash-set | stable | 100,000 | contains_miss_single | 1 / calls | 1 | 194,375 | 108,326 | 194,375 | 108,326 |
| hash-set | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 3,845,885 | 3,759,407 | 120,183.91 | 117,481.47 |
| hash-set | stable | 100,000 | find_hit | 1 / calls | 1 | 131,716,217 | 131,630,168 | 131,716,217 | 131,630,168 |
| hash-set | stable | 100,000 | find_miss | 1 / calls | 1 | 418,699,899 | 418,613,850 | 418,699,899 | 418,613,850 |
| hash-set | stable | 100,000 | fold_full | 100,000 / entries | 1 | 418,599,374 | 418,513,211 | 4,185.99 | 4,185.13 |
| hash-set | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 419,399,457 | 419,313,294 | 4,193.99 | 4,193.13 |
| hash-set | stable | 100,000 | get_hit_single | 1 / calls | 1 | 195,656 | 109,607 | 195,656 | 109,607 |
| hash-set | stable | 100,000 | get_miss_single | 1 / calls | 1 | 194,389 | 108,340 | 194,389 | 108,340 |
| hash-set | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 193,288 | 107,292 | 193,288 | 107,292 |
| hash-set | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,721,445 | 6,635,081 | 210,045.16 | 207,346.28 |
| hash-set | stable | 100,000 | insert_new_single | 1 / calls | 1 | 767,451 | 681,455 | 767,451 | 681,455 |
| hash-set | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,072,169 | 985,704 | 1,072,169 | 985,704 |
| hash-set | stable | 100,000 | is_empty | 1 / calls | 1 | 177,917 | 92,252 | 177,917 | 92,252 |
| hash-set | stable | 100,000 | iter_full | 100,000 / entries | 1 | 420,098,686 | 420,012,523 | 4,200.99 | 4,200.13 |
| hash-set | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,645,001 | 2,558,983 | 82,656.28 | 79,968.22 |
| hash-set | stable | 100,000 | len | 1 / calls | 1 | 177,926 | 92,261 | 177,926 | 92,261 |
| hash-set | stable | 100,000 | new_empty | 1 / calls | 1 | 401,544 | 314,047 | 401,544 | 314,047 |
| hash-set | stable | 100,000 | populate | 100,000 / entry | 196 | 6,440,586,500 | 6,423,632,016 | 64,405.86 | 64,236.32 |
| hash-set | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 680,913 | 594,917 | 680,913 | 594,917 |
| hash-set | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 192,440 | 106,444 | 192,440 | 106,444 |
| hash-set | stable | 100,000 | storage | 1 / calls | 1 | 176,438 | 90,773 | 176,438 | 90,773 |
| hash-set | stable | 100,000 | take_hit_single | 1 / calls | 1 | 856,174 | 770,178 | 856,174 | 770,178 |
| hash-set | stable | 100,000 | take_miss_single | 1 / calls | 1 | 192,308 | 106,312 | 192,308 | 106,312 |
| hash-set | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 3,842,014 | 3,755,681 | 120,062.94 | 117,365.03 |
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
| history-ring | retained | 100 | populate | 100 / entry | 1 | 590,007 | 504,607 | 5,900.07 | 5,046.07 |
| history-ring | retained | 100 | push_overwrite_batch32 | 32 / entry | 1 | 325,571 | 240,043 | 10,174.09 | 7,501.34 |
| history-ring | retained | 100 | push_overwrite_single | 1 / entry | 1 | 178,957 | 93,429 | 178,957 | 93,429 |
| history-ring | retained | 100 | read_page_end | 1 / call | 1 | 98,174 | 12,731 | 98,174 | 12,731 |
| history-ring | retained | 100 | read_page_middle32 | 32 / entry | 1 | 104,117 | 18,674 | 3,253.66 | 583.56 |
| history-ring | retained | 100 | read_page_tail32 | 8 / entry | 1 | 100,680 | 15,237 | 12,585 | 1,904.62 |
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
| history-ring | retained | 100,000 | populate | 100,000 / entry | 196 | 485,766,967 | 469,030,097 | 4,857.67 | 4,690.30 |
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
| history-ring | stable | 100 | populate | 100 / entry | 1 | 725,083 | 639,461 | 7,250.83 | 6,394.61 |
| history-ring | stable | 100 | push_overwrite_batch32 | 32 / entry | 1 | 475,837 | 390,087 | 14,869.91 | 12,190.22 |
| history-ring | stable | 100 | push_overwrite_single | 1 / entry | 1 | 339,626 | 253,876 | 339,626 | 253,876 |
| history-ring | stable | 100 | read_page_end | 1 / call | 1 | 179,029 | 93,364 | 179,029 | 93,364 |
| history-ring | stable | 100 | read_page_middle32 | 32 / entry | 1 | 186,619 | 100,846 | 5,831.84 | 3,151.44 |
| history-ring | stable | 100 | read_page_tail32 | 8 / entry | 1 | 183,125 | 97,346 | 22,890.62 | 12,168.25 |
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
| history-ring | stable | 100,000 | populate | 100,000 / entry | 196 | 494,822,974 | 478,042,592 | 4,948.23 | 4,780.43 |
| history-ring | stable | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 720,119 | 634,369 | 22,503.72 | 19,824.03 |
| history-ring | stable | 100,000 | push_overwrite_single | 1 / entry | 1 | 499,626 | 413,876 | 499,626 | 413,876 |
| history-ring | stable | 100,000 | read_page_end | 1 / call | 1 | 179,029 | 93,364 | 179,029 | 93,364 |
| history-ring | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 266,790 | 181,011 | 8,337.19 | 5,656.59 |
| history-ring | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 183,011 | 97,346 | 22,876.38 | 12,168.25 |
| map | retained | 100 | all_false_first | 1 / entries | 1 | 116,451 | 30,624 | 116,451 | 30,624 |
| map | retained | 100 | all_true_full | 100 / entries | 1 | 190,969 | 105,142 | 1,909.69 | 1,051.42 |
| map | retained | 100 | any_first | 1 / entries | 1 | 116,480 | 30,653 | 116,480 | 30,653 |
| map | retained | 100 | any_miss_full | 100 / entries | 1 | 191,890 | 106,063 | 1,918.90 | 1,060.63 |
| map | retained | 100 | clear_all_bounded1024 | 100 / entries | 1 | 2,345,113 | 2,259,339 | 23,451.13 | 22,593.39 |
| map | retained | 100 | clear_budget32 | 32 / entries | 1 | 657,983 | 572,209 | 20,561.97 | 17,881.53 |
| map | retained | 100 | collect_seek75_page32 | 25 / entries | 1 | 142,347 | 56,520 | 5,693.88 | 2,260.80 |
| map | retained | 100 | contains_key_hit | 1 / entries | 1 | 102,180 | 16,353 | 102,180 | 16,353 |
| map | retained | 100 | contains_key_miss | 1 / entries | 1 | 105,231 | 19,404 | 105,231 | 19,404 |
| map | retained | 100 | copied | 100 / entries | 1 | 4,919,660 | 4,831,987 | 49,196.60 | 48,319.87 |
| map | retained | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 4,864,913 | 4,779,139 | 48,649.13 | 47,791.39 |
| map | retained | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 126,511 | 40,684 | 5,060.44 | 1,627.36 |
| map | retained | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 136,230 | 50,403 | 5,449.20 | 2,016.12 |
| map | retained | 100 | edit_hit_single | 1 / entries | 1 | 212,211 | 126,437 | 212,211 | 126,437 |
| map | retained | 100 | edit_miss_single | 1 / entries | 1 | 115,181 | 29,407 | 115,181 | 29,407 |
| map | retained | 100 | extend_existing32 | 32 / entries | 1 | 1,364,103 | 1,278,329 | 42,628.22 | 39,947.78 |
| map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,372,388 | 1,286,614 | 42,887.12 | 40,206.69 |
| map | retained | 100 | extend_new32 | 32 / entries | 1 | 1,679,649 | 1,593,875 | 52,489.03 | 49,808.59 |
| map | retained | 100 | filter_map_half | 100 / entries | 1 | 2,581,814 | 2,494,141 | 25,818.14 | 24,941.41 |
| map | retained | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,528,024 | 2,442,250 | 25,280.24 | 24,422.50 |
| map | retained | 100 | find_first | 1 / entries | 1 | 116,470 | 30,643 | 116,470 | 30,643 |
| map | retained | 100 | find_last | 100 / entries | 1 | 191,626 | 105,799 | 1,916.26 | 1,057.99 |
| map | retained | 100 | find_middle | 51 / entries | 1 | 151,539 | 65,712 | 2,971.35 | 1,288.47 |
| map | retained | 100 | find_miss_full | 100 / entries | 1 | 191,773 | 105,946 | 1,917.73 | 1,059.46 |
| map | retained | 100 | first | 1 / calls | 1 | 116,970 | 31,143 | 116,970 | 31,143 |
| map | retained | 100 | fold | 100 / entries | 1 | 199,797 | 113,970 | 1,997.97 | 1,139.70 |
| map | retained | 100 | for_each | 100 / entries | 1 | 191,957 | 106,130 | 1,919.57 | 1,061.30 |
| map | retained | 100 | from_iter | 100 / entries | 1 | 4,753,024 | 4,665,364 | 47,530.24 | 46,653.64 |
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
| map | retained | 100 | new | 1 / calls | 1 | 244,919 | 157,657 | 244,919 | 157,657 |
| map | retained | 100 | pop_first | 1 / entries | 1 | 217,816 | 132,042 | 217,816 | 132,042 |
| map | retained | 100 | pop_last | 1 / entries | 1 | 210,710 | 124,936 | 210,710 | 124,936 |
| map | retained | 100 | populate | 100 / entry | 1 | 4,747,239 | 4,661,793 | 47,472.39 | 46,617.93 |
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
| map | retained | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,190,243 | 4,104,469 | 41,902.43 | 41,044.69 |
| map | retained | 100 | retain_budget32 | 32 / entries | 1 | 971,837 | 886,063 | 30,369.91 | 27,689.47 |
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
| map | retained | 100 | try_extend_new32 | 32 / entries | 1 | 1,679,433 | 1,593,659 | 52,482.28 | 49,801.84 |
| map | retained | 100 | try_fold_full | 100 / entries | 1 | 291,863 | 206,036 | 2,918.63 | 2,060.36 |
| map | retained | 100 | try_fold_prefix32 | 32 / entries | 1 | 168,113 | 82,286 | 5,253.53 | 2,571.44 |
| map | retained | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 126,032 | 40,205 | 5,041.28 | 1,608.20 |
| map | retained | 100 | try_next_seek75_page32 | 25 / entries | 1 | 135,904 | 50,077 | 5,436.16 | 2,003.08 |
| map | retained | 100 | upsert_existing_single | 1 / entries | 1 | 212,215 | 126,441 | 212,215 | 126,441 |
| map | retained | 100 | upsert_new_single | 1 / entries | 1 | 229,946 | 144,172 | 229,946 | 144,172 |
| map | retained | 100 | values_full | 100 / entries | 1 | 192,781 | 106,954 | 1,927.81 | 1,069.54 |
| map | retained | 100 | values_prefix32 | 32 / entries | 1 | 135,875 | 50,048 | 4,246.09 | 1,564 |
| map | retained | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 135,757 | 49,930 | 5,430.28 | 1,997.20 |
| map | retained | 100,000 | all_false_first | 1 / entries | 1 | 194,622 | 108,795 | 194,622 | 108,795 |
| map | retained | 100,000 | all_true_full | 100,000 / entries | 1 | 95,313,392 | 95,227,565 | 953.13 | 952.28 |
| map | retained | 100,000 | any_first | 1 / entries | 1 | 194,651 | 108,824 | 194,651 | 108,824 |
| map | retained | 100,000 | any_miss_full | 100,000 / entries | 1 | 96,213,413 | 96,127,586 | 962.13 | 961.28 |
| map | retained | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 5,554,056,047 | 5,545,650,195 | 55,540.56 | 55,456.50 |
| map | retained | 100,000 | clear_budget32 | 32 / entries | 1 | 3,211,401 | 3,125,627 | 100,356.28 | 97,675.84 |
| map | retained | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 800,043 | 714,216 | 25,001.34 | 22,319.25 |
| map | retained | 100,000 | contains_key_hit | 1 / entries | 1 | 352,857 | 267,030 | 352,857 | 267,030 |
| map | retained | 100,000 | contains_key_miss | 1 / entries | 1 | 345,941 | 260,114 | 345,941 | 260,114 |
| map | retained | 100,000 | copied | 100,000 / entries | 1 | 5,044,831,165 | 5,044,743,498 | 50,448.31 | 50,447.43 |
| map | retained | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 5,613,666,811 | 5,605,260,959 | 56,136.67 | 56,052.61 |
| map | retained | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 539,820 | 453,993 | 16,869.38 | 14,187.28 |
| map | retained | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 793,021 | 707,194 | 24,781.91 | 22,099.81 |
| map | retained | 100,000 | edit_hit_single | 1 / entries | 1 | 708,512 | 622,738 | 708,512 | 622,738 |
| map | retained | 100,000 | edit_miss_single | 1 / entries | 1 | 356,078 | 270,304 | 356,078 | 270,304 |
| map | retained | 100,000 | extend_existing32 | 32 / entries | 1 | 9,063,319 | 8,977,545 | 283,228.72 | 280,548.28 |
| map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,300,648 | 2,214,874 | 71,895.25 | 69,214.81 |
| map | retained | 100,000 | extend_new32 | 32 / entries | 1 | 2,951,057 | 2,865,283 | 92,220.53 | 89,540.09 |
| map | retained | 100,000 | filter_map_half | 100,000 / entries | 1 | 2,562,810,176 | 2,562,722,509 | 25,628.10 | 25,627.23 |
| map | retained | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 3,091,863,216 | 3,083,457,364 | 30,918.63 | 30,834.57 |
| map | retained | 100,000 | find_first | 1 / entries | 1 | 194,641 | 108,814 | 194,641 | 108,814 |
| map | retained | 100,000 | find_last | 100,000 / entries | 1 | 96,113,249 | 96,027,422 | 961.13 | 960.27 |
| map | retained | 100,000 | find_middle | 50,001 / entries | 1 | 52,516,894 | 52,431,067 | 1,050.32 | 1,048.60 |
| map | retained | 100,000 | find_miss_full | 100,000 / entries | 1 | 96,113,396 | 96,027,569 | 961.13 | 960.28 |
| map | retained | 100,000 | first | 1 / calls | 1 | 195,141 | 109,314 | 195,141 | 109,314 |
| map | retained | 100,000 | fold | 100,000 / entries | 1 | 104,313,211 | 104,227,384 | 1,043.13 | 1,042.27 |
| map | retained | 100,000 | for_each | 100,000 / entries | 1 | 97,012,671 | 96,926,844 | 970.13 | 969.27 |
| map | retained | 100,000 | from_iter | 100,000 / entries | 1 | 5,045,800,464 | 5,045,712,760 | 50,458.00 | 50,457.13 |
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
| map | retained | 100,000 | new | 1 / calls | 1 | 244,974 | 157,668 | 244,974 | 157,668 |
| map | retained | 100,000 | pop_first | 1 / entries | 1 | 291,219 | 205,445 | 291,219 | 205,445 |
| map | retained | 100,000 | pop_last | 1 / entries | 1 | 536,947 | 451,173 | 536,947 | 451,173 |
| map | retained | 100,000 | populate | 100,000 / entry | 196 | 6,911,707,257 | 6,894,650,149 | 69,117.07 | 68,946.50 |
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
| map | retained | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 5,898,938,245 | 5,890,532,393 | 58,989.38 | 58,905.32 |
| map | retained | 100,000 | retain_budget32 | 32 / entries | 1 | 2,035,015 | 1,949,241 | 63,594.22 | 60,913.78 |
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
| map | retained | 100,000 | try_extend_new32 | 32 / entries | 1 | 2,957,692 | 2,871,918 | 92,427.88 | 89,747.44 |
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
| map | stable | 100 | clear_all_bounded1024 | 100 / entries | 1 | 2,608,497 | 2,522,384 | 26,084.97 | 25,223.84 |
| map | stable | 100 | clear_budget32 | 32 / entries | 1 | 861,598 | 775,485 | 26,924.94 | 24,233.91 |
| map | stable | 100 | collect_seek75_page32 | 25 / entries | 1 | 232,612 | 146,446 | 9,304.48 | 5,857.84 |
| map | stable | 100 | contains_key_hit | 1 / entries | 1 | 192,075 | 105,909 | 192,075 | 105,909 |
| map | stable | 100 | contains_key_miss | 1 / entries | 1 | 195,126 | 108,960 | 195,126 | 108,960 |
| map | stable | 100 | copied | 100 / entries | 1 | 5,381,185 | 5,293,173 | 53,811.85 | 52,931.73 |
| map | stable | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 5,331,574 | 5,245,461 | 53,315.74 | 52,454.61 |
| map | stable | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 216,956 | 130,790 | 8,678.24 | 5,231.60 |
| map | stable | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 226,499 | 140,333 | 9,059.96 | 5,613.32 |
| map | stable | 100 | edit_hit_single | 1 / entries | 1 | 381,762 | 295,649 | 381,762 | 295,649 |
| map | stable | 100 | edit_miss_single | 1 / entries | 1 | 204,814 | 118,701 | 204,814 | 118,701 |
| map | stable | 100 | extend_existing32 | 32 / entries | 1 | 1,746,520 | 1,660,407 | 54,578.75 | 51,887.72 |
| map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,754,805 | 1,668,692 | 54,837.66 | 52,146.62 |
| map | stable | 100 | extend_new32 | 32 / entries | 1 | 2,058,923 | 1,972,810 | 64,341.34 | 61,650.31 |
| map | stable | 100 | filter_map_half | 100 / entries | 1 | 2,702,338 | 2,614,326 | 27,023.38 | 26,143.26 |
| map | stable | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,651,774 | 2,565,661 | 26,517.74 | 25,656.61 |
| map | stable | 100 | find_first | 1 / entries | 1 | 206,039 | 119,873 | 206,039 | 119,873 |
| map | stable | 100 | find_last | 100 / entries | 1 | 283,979 | 197,813 | 2,839.79 | 1,978.13 |
| map | stable | 100 | find_middle | 51 / entries | 1 | 242,500 | 156,334 | 4,754.90 | 3,065.37 |
| map | stable | 100 | find_miss_full | 100 / entries | 1 | 284,126 | 197,960 | 2,841.26 | 1,979.60 |
| map | stable | 100 | first | 1 / calls | 1 | 206,539 | 120,373 | 206,539 | 120,373 |
| map | stable | 100 | fold | 100 / entries | 1 | 292,150 | 205,984 | 2,921.50 | 2,059.84 |
| map | stable | 100 | for_each | 100 / entries | 1 | 284,310 | 198,144 | 2,843.10 | 1,981.44 |
| map | stable | 100 | from_iter | 100 / entries | 1 | 5,188,010 | 5,100,011 | 51,880.10 | 51,000.11 |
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
| map | stable | 100 | new | 1 / calls | 1 | 402,341 | 314,743 | 402,341 | 314,743 |
| map | stable | 100 | pop_first | 1 / entries | 1 | 387,460 | 301,347 | 387,460 | 301,347 |
| map | stable | 100 | pop_last | 1 / entries | 1 | 380,350 | 294,237 | 380,350 | 294,237 |
| map | stable | 100 | populate | 100 / entry | 1 | 5,251,978 | 5,166,074 | 52,519.78 | 51,660.74 |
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
| map | stable | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,886,784 | 4,800,671 | 48,867.84 | 48,006.71 |
| map | stable | 100 | retain_budget32 | 32 / entries | 1 | 1,257,265 | 1,171,152 | 39,289.53 | 36,598.50 |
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
| map | stable | 100 | try_extend_new32 | 32 / entries | 1 | 2,058,707 | 1,972,594 | 64,334.59 | 61,643.56 |
| map | stable | 100 | try_fold_full | 100 / entries | 1 | 384,216 | 298,050 | 3,842.16 | 2,980.50 |
| map | stable | 100 | try_fold_prefix32 | 32 / entries | 1 | 258,378 | 172,212 | 8,074.31 | 5,381.62 |
| map | stable | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 216,477 | 130,311 | 8,659.08 | 5,212.44 |
| map | stable | 100 | try_next_seek75_page32 | 25 / entries | 1 | 226,169 | 140,003 | 9,046.76 | 5,600.12 |
| map | stable | 100 | upsert_existing_single | 1 / entries | 1 | 381,766 | 295,653 | 381,766 | 295,653 |
| map | stable | 100 | upsert_new_single | 1 / entries | 1 | 406,449 | 320,336 | 406,449 | 320,336 |
| map | stable | 100 | values_full | 100 / entries | 1 | 285,134 | 198,968 | 2,851.34 | 1,989.68 |
| map | stable | 100 | values_prefix32 | 32 / entries | 1 | 226,140 | 139,974 | 7,066.88 | 4,374.19 |
| map | stable | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 226,026 | 139,860 | 9,041.04 | 5,594.40 |
| map | stable | 100,000 | all_false_first | 1 / entries | 1 | 207,683 | 121,517 | 207,683 | 121,517 |
| map | stable | 100,000 | all_true_full | 100,000 / entries | 1 | 98,523,141 | 98,436,975 | 985.23 | 984.37 |
| map | stable | 100,000 | any_first | 1 / entries | 1 | 207,712 | 121,546 | 207,712 | 121,546 |
| map | stable | 100,000 | any_miss_full | 100,000 / entries | 1 | 99,423,162 | 99,336,996 | 994.23 | 993.37 |
| map | stable | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 6,135,746,233 | 6,127,307,159 | 61,357.46 | 61,273.07 |
| map | stable | 100,000 | clear_budget32 | 32 / entries | 1 | 3,631,747 | 3,545,634 | 113,492.09 | 110,801.06 |
| map | stable | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 254,496 | 168,330 | 7,953 | 5,260.31 |
| map | stable | 100,000 | contains_key_hit | 1 / entries | 1 | 206,006 | 119,840 | 206,006 | 119,840 |
| map | stable | 100,000 | contains_key_miss | 1 / entries | 1 | 199,090 | 112,924 | 199,090 | 112,924 |
| map | stable | 100,000 | copied | 100,000 / entries | 1 | 6,066,264,712 | 6,066,176,684 | 60,662.65 | 60,661.77 |
| map | stable | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 6,211,168,343 | 6,202,729,269 | 62,111.68 | 62,027.29 |
| map | stable | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 234,537 | 148,371 | 7,329.28 | 4,636.59 |
| map | stable | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 247,474 | 161,308 | 7,733.56 | 5,040.88 |
| map | stable | 100,000 | edit_hit_single | 1 / entries | 1 | 641,551 | 555,438 | 641,551 | 555,438 |
| map | stable | 100,000 | edit_miss_single | 1 / entries | 1 | 209,199 | 123,086 | 209,199 | 123,086 |
| map | stable | 100,000 | extend_existing32 | 32 / entries | 1 | 8,757,352 | 8,671,239 | 273,667.25 | 270,976.22 |
| map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,714,681 | 2,628,568 | 84,833.78 | 82,142.75 |
| map | stable | 100,000 | extend_new32 | 32 / entries | 1 | 3,444,564 | 3,358,451 | 107,642.62 | 104,951.59 |
| map | stable | 100,000 | filter_map_half | 100,000 / entries | 1 | 3,071,467,665 | 3,071,379,637 | 30,714.68 | 30,713.80 |
| map | stable | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 3,164,693,548 | 3,156,254,474 | 31,646.94 | 31,562.54 |
| map | stable | 100,000 | find_first | 1 / entries | 1 | 207,702 | 121,536 | 207,702 | 121,536 |
| map | stable | 100,000 | find_last | 100,000 / entries | 1 | 99,322,998 | 99,236,832 | 993.23 | 992.37 |
| map | stable | 100,000 | find_middle | 50,001 / entries | 1 | 54,169,691 | 54,083,525 | 1,083.37 | 1,081.65 |
| map | stable | 100,000 | find_miss_full | 100,000 / entries | 1 | 99,323,145 | 99,236,979 | 993.23 | 992.37 |
| map | stable | 100,000 | first | 1 / calls | 1 | 208,202 | 122,036 | 208,202 | 122,036 |
| map | stable | 100,000 | fold | 100,000 / entries | 1 | 107,522,960 | 107,436,794 | 1,075.23 | 1,074.37 |
| map | stable | 100,000 | for_each | 100,000 / entries | 1 | 100,222,420 | 100,136,254 | 1,002.22 | 1,001.36 |
| map | stable | 100,000 | from_iter | 100,000 / entries | 1 | 6,063,415,590 | 6,063,327,536 | 60,634.16 | 60,633.28 |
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
| map | stable | 100,000 | new | 1 / calls | 1 | 402,621 | 314,979 | 402,621 | 314,979 |
| map | stable | 100,000 | pop_first | 1 / entries | 1 | 384,351 | 298,238 | 384,351 | 298,238 |
| map | stable | 100,000 | pop_last | 1 / entries | 1 | 470,079 | 383,966 | 470,079 | 383,966 |
| map | stable | 100,000 | populate | 100,000 / entry | 196 | 7,730,714,826 | 7,713,587,881 | 77,307.15 | 77,135.88 |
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
| map | stable | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 6,674,302,472 | 6,665,863,398 | 66,743.02 | 66,658.63 |
| map | stable | 100,000 | retain_budget32 | 32 / entries | 1 | 2,394,161 | 2,308,048 | 74,817.53 | 72,126.50 |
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
| map | stable | 100,000 | try_extend_new32 | 32 / entries | 1 | 3,450,974 | 3,364,861 | 107,842.94 | 105,151.91 |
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
| node-store | retained | 100 | insert-batch | 32 / call | 1 | 1,793,887 | 1,707,578 | 56,058.97 | 53,361.81 |
| node-store | retained | 100 | insert-single | 1 / call | 1 | 222,387 | 136,312 | 222,387 | 136,312 |
| node-store | retained | 100 | is-empty | 1 / call | 1 | 96,946 | 11,503 | 96,946 | 11,503 |
| node-store | retained | 100 | iter-from-after-last | 1 / call | 1 | 114,082 | 28,400 | 114,082 | 28,400 |
| node-store | retained | 100 | iter-from-middle | 32 / entry | 1 | 146,412 | 60,730 | 4,575.38 | 1,897.81 |
| node-store | retained | 100 | iter-full | 100 / entry | 1 | 190,312 | 104,630 | 1,903.12 | 1,046.30 |
| node-store | retained | 100 | iter-ids-full | 100 / entry | 1 | 241,888 | 156,206 | 2,418.88 | 1,562.06 |
| node-store | retained | 100 | iter-try-next | 100 / entry | 1 | 188,959 | 103,277 | 1,889.59 | 1,032.77 |
| node-store | retained | 100 | iter-try-next-id | 100 / entry | 1 | 240,404 | 154,722 | 2,404.04 | 1,547.22 |
| node-store | retained | 100 | len | 1 / call | 1 | 96,955 | 11,512 | 96,955 | 11,512 |
| node-store | retained | 100 | populate | 100 / entry | 1 | 5,049,785 | 4,963,924 | 50,497.85 | 49,639.24 |
| node-store | retained | 100 | remove-batch | 32 / call | 1 | 2,557,170 | 2,471,357 | 79,911.56 | 77,229.91 |
| node-store | retained | 100 | remove-missing | 1 / call | 1 | 126,494 | 40,637 | 126,494 | 40,637 |
| node-store | retained | 100 | remove-single | 1 / call | 1 | 335,103 | 249,391 | 335,103 | 249,391 |
| node-store | retained | 100 | scan-after-last | 1 / call | 1 | 113,173 | 27,491 | 113,173 | 27,491 |
| node-store | retained | 100 | scan-after-removed | 1 / call | 1 | 246,920 | 160,973 | 246,920 | 160,973 |
| node-store | retained | 100 | scan-middle | 1 / call | 1 | 236,792 | 150,845 | 236,792 | 150,845 |
| node-store | retained | 100 | scan-pages-256 | 100 / entry | 1 | 219,777 | 134,095 | 2,197.77 | 1,340.95 |
| node-store | retained | 100 | scan-pages-32 | 100 / entry | 1 | 261,512 | 175,830 | 2,615.12 | 1,758.30 |
| node-store | retained | 100 | scan-prefix | 1 / call | 1 | 234,682 | 148,735 | 234,682 | 148,735 |
| node-store | retained | 100 | scan-zero | 1 / call | 1 | 92,329 | 6,886 | 92,329 | 6,886 |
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
| node-store | retained | 100,000 | insert-batch | 32 / call | 1 | 2,537,640 | 2,451,559 | 79,301.25 | 76,611.22 |
| node-store | retained | 100,000 | insert-single | 1 / call | 1 | 855,568 | 769,135 | 855,568 | 769,135 |
| node-store | retained | 100,000 | is-empty | 1 / call | 1 | 97,422 | 11,735 | 97,422 | 11,735 |
| node-store | retained | 100,000 | iter-from-after-last | 1 / call | 1 | 281,706 | 195,666 | 281,706 | 195,666 |
| node-store | retained | 100,000 | iter-from-middle | 32 / entry | 1 | 463,370 | 377,330 | 14,480.31 | 11,791.56 |
| node-store | retained | 100,000 | iter-full | 100,000 / entry | 1 | 97,288,795 | 97,202,755 | 972.89 | 972.03 |
| node-store | retained | 100,000 | iter-ids-full | 100,000 / entry | 1 | 149,769,379 | 149,683,339 | 1,497.69 | 1,496.83 |
| node-store | retained | 100,000 | iter-try-next | 100,000 / entry | 1 | 96,289,114 | 96,203,074 | 962.89 | 962.03 |
| node-store | retained | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 148,769,133 | 148,683,093 | 1,487.69 | 1,486.83 |
| node-store | retained | 100,000 | len | 1 / call | 1 | 97,431 | 11,744 | 97,431 | 11,744 |
| node-store | retained | 100,000 | populate | 100,000 / entry | 196 | 5,528,697,439 | 5,511,872,867 | 55,286.97 | 55,118.73 |
| node-store | retained | 100,000 | remove-batch | 32 / call | 1 | 24,974,874 | 24,888,790 | 780,464.81 | 777,774.69 |
| node-store | retained | 100,000 | remove-missing | 1 / call | 1 | 288,943 | 202,844 | 288,943 | 202,844 |
| node-store | retained | 100,000 | remove-single | 1 / call | 1 | 1,752,388 | 1,666,318 | 1,752,388 | 1,666,318 |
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
| node-store | stable | 100 | insert-batch | 32 / call | 1 | 2,166,963 | 2,080,407 | 67,717.59 | 65,012.72 |
| node-store | stable | 100 | insert-single | 1 / call | 1 | 391,408 | 305,103 | 391,408 | 305,103 |
| node-store | stable | 100 | is-empty | 1 / call | 1 | 178,064 | 92,399 | 178,064 | 92,399 |
| node-store | stable | 100 | iter-from-after-last | 1 / call | 1 | 204,316 | 118,160 | 204,316 | 118,160 |
| node-store | stable | 100 | iter-from-middle | 32 / entry | 1 | 237,438 | 151,282 | 7,419.94 | 4,727.56 |
| node-store | stable | 100 | iter-full | 100 / entry | 1 | 284,535 | 198,379 | 2,845.35 | 1,983.79 |
| node-store | stable | 100 | iter-ids-full | 100 / entry | 1 | 336,303 | 250,147 | 3,363.03 | 2,501.47 |
| node-store | stable | 100 | iter-try-next | 100 / entry | 1 | 283,180 | 197,024 | 2,831.80 | 1,970.24 |
| node-store | stable | 100 | iter-try-next-id | 100 / entry | 1 | 334,823 | 248,667 | 3,348.23 | 2,486.67 |
| node-store | stable | 100 | len | 1 / call | 1 | 178,073 | 92,408 | 178,073 | 92,408 |
| node-store | stable | 100 | populate | 100 / entry | 1 | 5,442,078 | 5,355,890 | 54,420.78 | 53,558.90 |
| node-store | stable | 100 | remove-batch | 32 / call | 1 | 3,022,037 | 2,935,851 | 94,438.66 | 91,745.34 |
| node-store | stable | 100 | remove-missing | 1 / call | 1 | 216,443 | 130,247 | 216,443 | 130,247 |
| node-store | stable | 100 | remove-single | 1 / call | 1 | 511,122 | 424,936 | 511,122 | 424,936 |
| node-store | stable | 100 | scan-after-last | 1 / call | 1 | 203,345 | 117,189 | 203,345 | 117,189 |
| node-store | stable | 100 | scan-after-removed | 1 / call | 1 | 357,671 | 271,374 | 357,671 | 271,374 |
| node-store | stable | 100 | scan-middle | 1 / call | 1 | 350,997 | 264,700 | 350,997 | 264,700 |
| node-store | stable | 100 | scan-pages-256 | 100 / entry | 1 | 328,384 | 242,228 | 3,283.84 | 2,422.28 |
| node-store | stable | 100 | scan-pages-32 | 100 / entry | 1 | 392,039 | 305,883 | 3,920.39 | 3,058.83 |
| node-store | stable | 100 | scan-prefix | 1 / call | 1 | 337,885 | 251,588 | 337,885 | 251,588 |
| node-store | stable | 100 | scan-zero | 1 / call | 1 | 173,336 | 87,671 | 173,336 | 87,671 |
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
| node-store | stable | 100,000 | insert-batch | 32 / call | 1 | 3,037,465 | 2,950,814 | 94,920.78 | 92,212.94 |
| node-store | stable | 100,000 | insert-single | 1 / call | 1 | 953,455 | 866,662 | 953,455 | 866,662 |
| node-store | stable | 100,000 | is-empty | 1 / call | 1 | 178,560 | 92,641 | 178,560 | 92,641 |
| node-store | stable | 100,000 | iter-from-after-last | 1 / call | 1 | 215,440 | 129,148 | 215,440 | 129,148 |
| node-store | stable | 100,000 | iter-from-middle | 32 / entry | 1 | 397,858 | 311,566 | 12,433.06 | 9,736.44 |
| node-store | stable | 100,000 | iter-full | 100,000 / entry | 1 | 101,731,041 | 101,644,635 | 1,017.31 | 1,016.45 |
| node-store | stable | 100,000 | iter-ids-full | 100,000 / entry | 1 | 154,761,312 | 154,674,906 | 1,547.61 | 1,546.75 |
| node-store | stable | 100,000 | iter-try-next | 100,000 / entry | 1 | 100,730,555 | 100,644,149 | 1,007.31 | 1,006.44 |
| node-store | stable | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 153,760,926 | 153,674,520 | 1,537.61 | 1,536.75 |
| node-store | stable | 100,000 | len | 1 / call | 1 | 178,569 | 92,650 | 178,569 | 92,650 |
| node-store | stable | 100,000 | populate | 100,000 / entry | 196 | 6,566,174,462 | 6,549,295,272 | 65,661.74 | 65,492.95 |
| node-store | stable | 100,000 | remove-batch | 32 / call | 1 | 23,641,309 | 23,554,997 | 738,790.91 | 736,093.66 |
| node-store | stable | 100,000 | remove-missing | 1 / call | 1 | 223,101 | 136,661 | 223,101 | 136,661 |
| node-store | stable | 100,000 | remove-single | 1 / call | 1 | 1,868,826 | 1,782,390 | 1,868,826 | 1,782,390 |
| node-store | stable | 100,000 | scan-after-last | 1 / call | 1 | 214,370 | 127,964 | 214,370 | 127,964 |
| node-store | stable | 100,000 | scan-after-removed | 1 / call | 1 | 522,036 | 435,868 | 522,036 | 435,868 |
| node-store | stable | 100,000 | scan-middle | 1 / call | 1 | 510,508 | 424,359 | 510,508 | 424,359 |
| node-store | stable | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 158,929,196 | 158,842,790 | 1,589.29 | 1,588.43 |
| node-store | stable | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 227,027,599 | 226,941,193 | 2,270.28 | 2,269.41 |
| node-store | stable | 100,000 | scan-prefix | 1 / call | 1 | 344,369 | 258,220 | 344,369 | 258,220 |
| node-store | stable | 100,000 | scan-zero | 1 / call | 1 | 173,832 | 87,913 | 173,832 | 87,913 |
| radix-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 8,351,043 | 8,265,269 | 83,510.43 | 82,652.69 |
| radix-map | retained | 100 | clear_step32 | 32 / entries | 1 | 2,963,435 | 2,877,661 | 92,607.34 | 89,926.91 |
| radix-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 178,824 | 93,381 | 178,824 | 93,381 |
| radix-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 178,084 | 92,641 | 178,084 | 92,641 |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 188,810 | 102,983 | 62,936.67 | 34,327.67 |
| radix-map | retained | 100 | corpus32_longest_prefix | 1 / calls | 1 | 191,593 | 105,766 | 191,593 | 105,766 |
| radix-map | retained | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 634,547 | 546,692 | 24,405.65 | 21,026.62 |
| radix-map | retained | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 552,403 | 464,840 | 27,620.15 | 23,242 |
| radix-map | retained | 100 | corpus32_range | 15 / auxiliary entries | 1 | 453,331 | 366,202 | 30,222.07 | 24,413.47 |
| radix-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 436,425 | 350,982 | 4,364.25 | 3,509.82 |
| radix-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 1,155,175 | 1,065,426 | 11,551.75 | 10,654.26 |
| radix-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 379,513 | 293,739 | 379,513 | 293,739 |
| radix-map | retained | 100 | first | 1 / calls | 1 | 202,837 | 117,027 | 202,837 | 117,027 |
| radix-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 446,276 | 359,065 | 13,946.12 | 11,220.78 |
| radix-map | retained | 100 | get_hit_single | 1 / calls | 1 | 181,672 | 95,845 | 181,672 | 95,845 |
| radix-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 234,710 | 149,267 | 7,334.69 | 4,664.59 |
| radix-map | retained | 100 | get_miss_single | 1 / calls | 1 | 178,153 | 92,710 | 178,153 | 92,710 |
| radix-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 376,889 | 291,115 | 376,889 | 291,115 |
| radix-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,835,529 | 1,750,139 | 57,360.28 | 54,691.84 |
| radix-map | retained | 100 | insert_new_single | 1 / calls | 1 | 394,337 | 308,947 | 394,337 | 308,947 |
| radix-map | retained | 100 | is_empty | 1 / calls | 1 | 96,923 | 11,480 | 96,923 | 11,480 |
| radix-map | retained | 100 | iter_full | 100 / entries | 1 | 1,161,819 | 1,072,070 | 11,618.19 | 10,720.70 |
| radix-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 447,696 | 360,478 | 13,990.50 | 11,264.94 |
| radix-map | retained | 100 | keys_full | 100 / entries | 1 | 436,709 | 351,266 | 4,367.09 | 3,512.66 |
| radix-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 434,184 | 348,741 | 4,341.84 | 3,487.41 |
| radix-map | retained | 100 | last | 1 / calls | 1 | 199,387 | 113,560 | 199,387 | 113,560 |
| radix-map | retained | 100 | len | 1 / calls | 1 | 96,910 | 11,467 | 96,910 | 11,467 |
| radix-map | retained | 100 | longest_prefix_hit | 1 / calls | 1 | 183,108 | 97,281 | 183,108 | 97,281 |
| radix-map | retained | 100 | longest_prefix_miss | 1 / calls | 1 | 177,662 | 92,219 | 177,662 | 92,219 |
| radix-map | retained | 100 | new_empty | 1 / calls | 1 | 405,694 | 318,419 | 405,694 | 318,419 |
| radix-map | retained | 100 | page_first32 | 32 / entries | 1 | 458,159 | 370,941 | 14,317.47 | 11,591.91 |
| radix-map | retained | 100 | page_seek75_next32 | 24 / entries | 1 | 449,660 | 362,737 | 18,735.83 | 15,114.04 |
| radix-map | retained | 100 | populate | 100 / entry | 1 | 3,969,506 | 3,883,893 | 39,695.06 | 38,838.93 |
| radix-map | retained | 100 | prefix_iter_group | 100 / entries | 1 | 1,278,470 | 1,188,721 | 12,784.70 | 11,887.21 |
| radix-map | retained | 100 | prefix_miss | 1 / calls | 1 | 216,276 | 130,833 | 216,276 | 130,833 |
| radix-map | retained | 100 | prefix_page32 | 32 / entries | 1 | 496,095 | 408,877 | 15,502.97 | 12,777.41 |
| radix-map | retained | 100 | put_existing_single | 1 / calls | 1 | 376,176 | 290,402 | 376,176 | 290,402 |
| radix-map | retained | 100 | put_new_single | 1 / calls | 1 | 393,624 | 308,234 | 393,624 | 308,234 |
| radix-map | retained | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 486,521 | 399,703 | 19,460.84 | 15,988.12 |
| radix-map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 490,520 | 403,722 | 19,620.80 | 16,148.88 |
| radix-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 396,716 | 310,942 | 396,716 | 310,942 |
| radix-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 192,824 | 107,434 | 192,824 | 107,434 |
| radix-map | retained | 100 | storage | 1 / calls | 1 | 95,548 | 10,105 | 95,548 | 10,105 |
| radix-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 379,500 | 293,726 | 379,500 | 293,726 |
| radix-map | retained | 100 | swap_new_single | 1 / calls | 1 | 395,699 | 310,309 | 395,699 | 310,309 |
| radix-map | retained | 100 | take_hit_single | 1 / calls | 1 | 399,330 | 313,556 | 399,330 | 313,556 |
| radix-map | retained | 100 | take_miss_single | 1 / calls | 1 | 176,233 | 90,843 | 176,233 | 90,843 |
| radix-map | retained | 100 | try_next_full | 100 / entries | 1 | 1,159,782 | 1,070,033 | 11,597.82 | 10,700.33 |
| radix-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 433,868 | 348,425 | 4,338.68 | 3,484.25 |
| radix-map | retained | 100 | values_full | 100 / entries | 1 | 1,155,541 | 1,065,792 | 11,555.41 | 10,657.92 |
| radix-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 1,153,701 | 1,063,952 | 11,537.01 | 10,639.52 |
| radix-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 23,043,227,834 | 23,034,821,993 | 230,432.28 | 230,348.22 |
| radix-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 12,043,897 | 11,958,123 | 376,371.78 | 373,691.34 |
| radix-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 340,410 | 254,967 | 340,410 | 254,967 |
| radix-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 259,670 | 174,227 | 259,670 | 174,227 |
| radix-map | retained | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 268,751 | 182,945 | 89,583.67 | 60,981.67 |
| radix-map | retained | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 271,410 | 185,604 | 271,410 | 185,604 |
| radix-map | retained | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 714,060 | 626,305 | 27,463.85 | 24,088.65 |
| radix-map | retained | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 631,878 | 544,424 | 31,593.90 | 27,221.20 |
| radix-map | retained | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 532,318 | 445,628 | 35,487.87 | 29,708.53 |
| radix-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 311,494,426 | 311,408,983 | 3,114.94 | 3,114.09 |
| radix-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 939,639,979 | 939,547,547 | 9,396.40 | 9,395.48 |
| radix-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 1,047,754 | 961,980 | 1,047,754 | 961,980 |
| radix-map | retained | 100,000 | first | 1 / calls | 1 | 389,751 | 303,924 | 389,751 | 303,924 |
| radix-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 5,142,632 | 5,055,510 | 160,707.25 | 157,984.69 |
| radix-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 343,249 | 257,422 | 343,249 | 257,422 |
| radix-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 366,343 | 280,900 | 11,448.22 | 8,778.12 |
| radix-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 259,739 | 174,296 | 259,739 | 174,296 |
| radix-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 1,043,057 | 957,283 | 1,043,057 | 957,283 |
| radix-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 4,175,864 | 4,090,474 | 130,495.75 | 127,827.31 |
| radix-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 1,160,945 | 1,075,555 | 1,160,945 | 1,075,555 |
| radix-map | retained | 100,000 | is_empty | 1 / calls | 1 | 97,043 | 11,600 | 97,043 | 11,600 |
| radix-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 946,239,817 | 946,147,385 | 9,462.40 | 9,461.47 |
| radix-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 3,049,043 | 2,961,808 | 95,282.59 | 92,556.50 |
| radix-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 311,494,504 | 311,409,061 | 3,114.95 | 3,114.09 |
| radix-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 309,394,285 | 309,308,842 | 3,093.94 | 3,093.09 |
| radix-map | retained | 100,000 | last | 1 / calls | 1 | 378,951 | 293,124 | 378,951 | 293,124 |
| radix-map | retained | 100,000 | len | 1 / calls | 1 | 97,030 | 11,587 | 97,030 | 11,587 |
| radix-map | retained | 100,000 | longest_prefix_hit | 1 / calls | 1 | 344,578 | 258,751 | 344,578 | 258,751 |
| radix-map | retained | 100,000 | longest_prefix_miss | 1 / calls | 1 | 259,252 | 173,809 | 259,252 | 173,809 |
| radix-map | retained | 100,000 | new_empty | 1 / calls | 1 | 565,694 | 478,419 | 565,694 | 478,419 |
| radix-map | retained | 100,000 | page_first32 | 32 / entries | 1 | 3,051,296 | 2,964,435 | 95,353 | 92,638.59 |
| radix-map | retained | 100,000 | page_seek75_next32 | 32 / entries | 1 | 3,577,486 | 3,490,535 | 111,796.44 | 109,079.22 |
| radix-map | retained | 100,000 | populate | 100,000 / entry | 196 | 13,419,719,269 | 13,402,955,759 | 134,197.19 | 134,029.56 |
| radix-map | retained | 100,000 | prefix_iter_group | 256 / entries | 1 | 21,628,257 | 21,535,935 | 84,485.38 | 84,124.75 |
| radix-map | retained | 100,000 | prefix_miss | 1 / calls | 1 | 105,155 | 19,712 | 105,155 | 19,712 |
| radix-map | retained | 100,000 | prefix_page32 | 32 / entries | 1 | 3,472,721 | 3,386,032 | 108,522.53 | 105,813.50 |
| radix-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 1,042,344 | 956,570 | 1,042,344 | 956,570 |
| radix-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 1,160,232 | 1,074,842 | 1,160,232 | 1,074,842 |
| radix-map | retained | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 3,499,080 | 3,411,840 | 109,346.25 | 106,620 |
| radix-map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 3,502,458 | 3,415,597 | 109,451.81 | 106,737.41 |
| radix-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 947,648 | 861,874 | 947,648 | 861,874 |
| radix-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 293,533 | 208,143 | 293,533 | 208,143 |
| radix-map | retained | 100,000 | storage | 1 / calls | 1 | 95,548 | 10,105 | 95,548 | 10,105 |
| radix-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 1,047,741 | 961,967 | 1,047,741 | 961,967 |
| radix-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 1,163,893 | 1,078,503 | 1,163,893 | 1,078,503 |
| radix-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 952,335 | 866,561 | 952,335 | 866,561 |
| radix-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 257,819 | 172,429 | 257,819 | 172,429 |
| radix-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 944,639,380 | 944,546,948 | 9,446.39 | 9,445.47 |
| radix-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 309,393,969 | 309,308,526 | 3,093.94 | 3,093.09 |
| radix-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 939,640,139 | 939,547,707 | 9,396.40 | 9,395.48 |
| radix-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 938,639,505 | 938,547,073 | 9,386.40 | 9,385.47 |
| radix-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 9,418,168 | 9,332,055 | 94,181.68 | 93,320.55 |
| radix-map | stable | 100 | clear_step32 | 32 / entries | 1 | 3,455,206 | 3,369,093 | 107,975.19 | 105,284.16 |
| radix-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 185,438 | 99,645 | 185,438 | 99,645 |
| radix-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 184,538 | 98,745 | 184,538 | 98,745 |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 271,980 | 185,931 | 90,660 | 61,977 |
| radix-map | stable | 100 | corpus32_longest_prefix | 1 / calls | 1 | 277,828 | 191,779 | 277,828 | 191,779 |
| radix-map | stable | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 734,766 | 646,674 | 28,260.23 | 24,872.08 |
| radix-map | stable | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 652,187 | 564,217 | 32,609.35 | 28,210.85 |
| radix-map | stable | 100 | corpus32_range | 15 / auxiliary entries | 1 | 547,984 | 460,494 | 36,532.27 | 30,699.60 |
| radix-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 458,879 | 373,086 | 4,588.79 | 3,730.86 |
| radix-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 1,271,848 | 1,182,040 | 12,718.48 | 11,820.40 |
| radix-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 546,978 | 460,865 | 546,978 | 460,865 |
| radix-map | stable | 100 | first | 1 / calls | 1 | 209,160 | 123,248 | 209,160 | 123,248 |
| radix-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 674,052 | 586,750 | 21,064.12 | 18,335.94 |
| radix-map | stable | 100 | get_hit_single | 1 / calls | 1 | 268,232 | 182,066 | 268,232 | 182,066 |
| radix-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 389,623 | 303,830 | 12,175.72 | 9,494.69 |
| radix-map | stable | 100 | get_miss_single | 1 / calls | 1 | 184,607 | 98,814 | 184,607 | 98,814 |
| radix-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 539,858 | 453,745 | 539,858 | 453,745 |
| radix-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 2,009,268 | 1,923,528 | 62,789.62 | 60,110.25 |
| radix-map | stable | 100 | insert_new_single | 1 / calls | 1 | 556,482 | 470,742 | 556,482 | 470,742 |
| radix-map | stable | 100 | is_empty | 1 / calls | 1 | 177,866 | 92,201 | 177,866 | 92,201 |
| radix-map | stable | 100 | iter_full | 100 / entries | 1 | 1,278,492 | 1,188,684 | 12,784.92 | 11,886.84 |
| radix-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 543,497 | 456,216 | 16,984.28 | 14,256.75 |
| radix-map | stable | 100 | keys_full | 100 / entries | 1 | 459,163 | 373,370 | 4,591.63 | 3,733.70 |
| radix-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 456,638 | 370,845 | 4,566.38 | 3,708.45 |
| radix-map | stable | 100 | last | 1 / calls | 1 | 205,947 | 119,781 | 205,947 | 119,781 |
| radix-map | stable | 100 | len | 1 / calls | 1 | 177,853 | 92,188 | 177,853 | 92,188 |
| radix-map | stable | 100 | longest_prefix_hit | 1 / calls | 1 | 269,668 | 183,502 | 269,668 | 183,502 |
| radix-map | stable | 100 | longest_prefix_miss | 1 / calls | 1 | 184,116 | 98,323 | 184,116 | 98,323 |
| radix-map | stable | 100 | new_empty | 1 / calls | 1 | 566,459 | 478,962 | 566,459 | 478,962 |
| radix-map | stable | 100 | page_first32 | 32 / entries | 1 | 554,240 | 466,679 | 17,320 | 14,583.72 |
| radix-map | stable | 100 | page_seek75_next32 | 24 / entries | 1 | 543,433 | 456,179 | 22,643.04 | 19,007.46 |
| radix-map | stable | 100 | populate | 100 / entry | 1 | 4,045,762 | 3,959,691 | 40,457.62 | 39,596.91 |
| radix-map | stable | 100 | prefix_iter_group | 100 / entries | 1 | 1,395,147 | 1,305,339 | 13,951.47 | 13,053.39 |
| radix-map | stable | 100 | prefix_miss | 1 / calls | 1 | 222,724 | 136,931 | 222,724 | 136,931 |
| radix-map | stable | 100 | prefix_page32 | 32 / entries | 1 | 592,417 | 504,856 | 18,513.03 | 15,776.75 |
| radix-map | stable | 100 | put_existing_single | 1 / calls | 1 | 539,145 | 453,032 | 539,145 | 453,032 |
| radix-map | stable | 100 | put_new_single | 1 / calls | 1 | 555,769 | 470,029 | 555,769 | 470,029 |
| radix-map | stable | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 580,192 | 493,292 | 23,207.68 | 19,731.68 |
| radix-map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 584,448 | 497,307 | 23,377.92 | 19,892.28 |
| radix-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 566,526 | 480,413 | 566,526 | 480,413 |
| radix-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 199,278 | 113,538 | 199,278 | 113,538 |
| radix-map | stable | 100 | storage | 1 / calls | 1 | 176,491 | 90,826 | 176,491 | 90,826 |
| radix-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 546,965 | 460,852 | 546,965 | 460,852 |
| radix-map | stable | 100 | swap_new_single | 1 / calls | 1 | 559,827 | 474,087 | 559,827 | 474,087 |
| radix-map | stable | 100 | take_hit_single | 1 / calls | 1 | 573,865 | 487,752 | 573,865 | 487,752 |
| radix-map | stable | 100 | take_miss_single | 1 / calls | 1 | 182,687 | 96,947 | 182,687 | 96,947 |
| radix-map | stable | 100 | try_next_full | 100 / entries | 1 | 1,276,455 | 1,186,647 | 12,764.55 | 11,866.47 |
| radix-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 456,322 | 370,529 | 4,563.22 | 3,705.29 |
| radix-map | stable | 100 | values_full | 100 / entries | 1 | 1,272,214 | 1,182,406 | 12,722.14 | 11,824.06 |
| radix-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 1,270,374 | 1,180,566 | 12,703.74 | 11,805.66 |
| radix-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 24,774,249,910 | 24,765,810,836 | 247,742.50 | 247,658.11 |
| radix-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 13,448,429 | 13,362,316 | 420,263.41 | 417,572.38 |
| radix-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 191,142 | 105,366 | 191,142 | 105,366 |
| radix-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 190,242 | 104,466 | 190,242 | 104,466 |
| radix-map | stable | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 432,793 | 346,651 | 144,264.33 | 115,550.33 |
| radix-map | stable | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 357,691 | 271,652 | 357,691 | 271,652 |
| radix-map | stable | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 894,390 | 806,522 | 34,399.62 | 31,020.08 |
| radix-map | stable | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 812,633 | 724,941 | 40,631.65 | 36,247.05 |
| radix-map | stable | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 710,928 | 623,893 | 47,395.20 | 41,592.87 |
| radix-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 329,222,195 | 329,136,402 | 3,292.22 | 3,291.36 |
| radix-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 972,057,106 | 971,964,218 | 9,720.57 | 9,719.64 |
| radix-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 1,221,656 | 1,135,543 | 1,221,656 | 1,135,543 |
| radix-map | stable | 100,000 | first | 1 / calls | 1 | 320,198 | 234,032 | 320,198 | 234,032 |
| radix-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 3,372,786 | 3,285,531 | 105,399.56 | 102,672.84 |
| radix-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 273,696 | 187,530 | 273,696 | 187,530 |
| radix-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 666,488 | 580,813 | 20,827.75 | 18,150.41 |
| radix-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 190,080 | 104,287 | 190,080 | 104,287 |
| radix-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 1,049,688 | 963,575 | 1,049,688 | 963,575 |
| radix-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 4,451,632 | 4,366,010 | 139,113.50 | 136,437.81 |
| radix-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 1,088,873 | 1,003,133 | 1,088,873 | 1,003,133 |
| radix-map | stable | 100,000 | is_empty | 1 / calls | 1 | 177,986 | 92,321 | 177,986 | 92,321 |
| radix-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 978,656,944 | 978,564,056 | 9,786.57 | 9,785.64 |
| radix-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,828,753 | 2,741,433 | 88,398.53 | 85,669.78 |
| radix-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 329,222,273 | 329,136,480 | 3,292.22 | 3,291.36 |
| radix-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 327,122,054 | 327,036,261 | 3,271.22 | 3,270.36 |
| radix-map | stable | 100,000 | last | 1 / calls | 1 | 309,398 | 223,232 | 309,398 | 223,232 |
| radix-map | stable | 100,000 | len | 1 / calls | 1 | 177,973 | 92,308 | 177,973 | 92,308 |
| radix-map | stable | 100,000 | longest_prefix_hit | 1 / calls | 1 | 274,754 | 188,587 | 274,754 | 188,587 |
| radix-map | stable | 100,000 | longest_prefix_miss | 1 / calls | 1 | 189,598 | 103,809 | 189,598 | 103,809 |
| radix-map | stable | 100,000 | new_empty | 1 / calls | 1 | 728,035 | 640,538 | 728,035 | 640,538 |
| radix-map | stable | 100,000 | page_first32 | 32 / entries | 1 | 2,831,282 | 2,744,060 | 88,477.56 | 85,751.88 |
| radix-map | stable | 100,000 | page_seek75_next32 | 32 / entries | 1 | 3,121,678 | 3,034,377 | 97,552.44 | 94,824.28 |
| radix-map | stable | 100,000 | populate | 100,000 / entry | 196 | 14,204,291,381 | 14,187,484,551 | 142,042.91 | 141,874.85 |
| radix-map | stable | 100,000 | prefix_iter_group | 256 / entries | 1 | 19,635,250 | 19,543,122 | 76,700.20 | 76,340.32 |
| radix-map | stable | 100,000 | prefix_miss | 1 / calls | 1 | 187,787 | 102,008 | 187,787 | 102,008 |
| radix-map | stable | 100,000 | prefix_page32 | 32 / entries | 1 | 3,252,463 | 3,165,413 | 101,639.47 | 98,919.16 |
| radix-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 1,048,975 | 962,862 | 1,048,975 | 962,862 |
| radix-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 1,088,160 | 1,002,420 | 1,088,160 | 1,002,420 |
| radix-map | stable | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 3,202,995 | 3,115,670 | 100,093.59 | 97,364.69 |
| radix-map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 3,206,628 | 3,119,406 | 100,207.12 | 97,481.44 |
| radix-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 1,283,138 | 1,197,025 | 1,283,138 | 1,197,025 |
| radix-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 223,874 | 138,134 | 223,874 | 138,134 |
| radix-map | stable | 100,000 | storage | 1 / calls | 1 | 176,491 | 90,826 | 176,491 | 90,826 |
| radix-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 1,221,643 | 1,135,530 | 1,221,643 | 1,135,530 |
| radix-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 1,098,583 | 1,012,843 | 1,098,583 | 1,012,843 |
| radix-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 1,295,100 | 1,208,987 | 1,295,100 | 1,208,987 |
| radix-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 188,160 | 102,420 | 188,160 | 102,420 |
| radix-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 977,056,507 | 976,963,619 | 9,770.57 | 9,769.64 |
| radix-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 327,121,738 | 327,035,945 | 3,271.22 | 3,270.36 |
| radix-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 972,057,266 | 971,964,378 | 9,720.57 | 9,719.64 |
| radix-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 971,056,632 | 970,963,744 | 9,710.57 | 9,709.64 |
| rtree | retained | 100 | insert-batch | 32 / call | 1 | 1,557,382 | 1,471,517 | 48,668.19 | 45,984.91 |
| rtree | retained | 100 | insert-duplicate | 1 / call | 1 | 312,642 | 226,746 | 312,642 | 226,746 |
| rtree | retained | 100 | insert-single | 1 / call | 1 | 199,342 | 113,446 | 199,342 | 113,446 |
| rtree | retained | 100 | is-empty | 1 / call | 1 | 96,898 | 11,455 | 96,898 | 11,455 |
| rtree | retained | 100 | len | 1 / call | 1 | 96,904 | 11,461 | 96,904 | 11,461 |
| rtree | retained | 100 | populate | 100 / entry | 1 | 3,025,947 | 2,940,311 | 30,259.47 | 29,403.11 |
| rtree | retained | 100 | remove-batch | 32 / call | 1 | 1,100,473 | 1,014,608 | 34,389.78 | 31,706.50 |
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
| rtree | retained | 100,000 | insert-batch | 32 / call | 1 | 3,684,910 | 3,599,159 | 115,153.44 | 112,473.72 |
| rtree | retained | 100,000 | insert-duplicate | 1 / call | 1 | 1,569,269 | 1,483,373 | 1,569,269 | 1,483,373 |
| rtree | retained | 100,000 | insert-single | 1 / call | 1 | 1,191,615 | 1,105,719 | 1,191,615 | 1,105,719 |
| rtree | retained | 100,000 | is-empty | 1 / call | 1 | 97,018 | 11,575 | 97,018 | 11,575 |
| rtree | retained | 100,000 | len | 1 / call | 1 | 97,024 | 11,581 | 97,024 | 11,581 |
| rtree | retained | 100,000 | populate | 100,000 / entry | 196 | 8,966,009,482 | 8,949,198,910 | 89,660.09 | 89,491.99 |
| rtree | retained | 100,000 | remove-batch | 32 / call | 1 | 22,433,499 | 22,347,748 | 701,046.84 | 698,367.12 |
| rtree | retained | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,711,296 | 2,625,400 | 2,711,296 | 2,625,400 |
| rtree | retained | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,711,296 | 2,625,400 | 2,711,296 | 2,625,400 |
| rtree | retained | 100,000 | remove-missing | 1 / call | 1 | 180,033 | 94,137 | 180,033 | 94,137 |
| rtree | retained | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 180,008 | 94,112 | 180,008 | 94,112 |
| rtree | retained | 100,000 | remove-single | 1 / call | 1 | 2,709,992 | 2,624,096 | 2,709,992 | 2,624,096 |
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
| rtree | stable | 100 | insert-batch | 32 / call | 1 | 1,575,453 | 1,489,252 | 49,232.91 | 46,539.12 |
| rtree | stable | 100 | insert-duplicate | 1 / call | 1 | 474,227 | 388,023 | 474,227 | 388,023 |
| rtree | stable | 100 | insert-single | 1 / call | 1 | 363,164 | 276,960 | 363,164 | 276,960 |
| rtree | stable | 100 | is-empty | 1 / call | 1 | 177,841 | 92,176 | 177,841 | 92,176 |
| rtree | stable | 100 | len | 1 / call | 1 | 177,847 | 92,182 | 177,847 | 92,182 |
| rtree | stable | 100 | populate | 100 / entry | 1 | 3,236,745 | 3,150,768 | 32,367.45 | 31,507.68 |
| rtree | stable | 100 | remove-batch | 32 / call | 1 | 1,302,976 | 1,216,775 | 40,718 | 38,024.22 |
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
| rtree | stable | 100,000 | insert-batch | 32 / call | 1 | 3,900,317 | 3,814,220 | 121,884.91 | 119,194.38 |
| rtree | stable | 100,000 | insert-duplicate | 1 / call | 1 | 1,731,296 | 1,645,178 | 1,731,296 | 1,645,178 |
| rtree | stable | 100,000 | insert-single | 1 / call | 1 | 1,276,383 | 1,190,265 | 1,276,383 | 1,190,265 |
| rtree | stable | 100,000 | is-empty | 1 / call | 1 | 177,961 | 92,296 | 177,961 | 92,296 |
| rtree | stable | 100,000 | len | 1 / call | 1 | 177,967 | 92,302 | 177,967 | 92,302 |
| rtree | stable | 100,000 | populate | 100,000 / entry | 196 | 9,239,312,850 | 9,222,420,920 | 92,393.13 | 92,224.21 |
| rtree | stable | 100,000 | remove-batch | 32 / call | 1 | 19,875,997 | 19,789,900 | 621,124.91 | 618,434.38 |
| rtree | stable | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,249,199 | 2,162,936 | 2,249,199 | 2,162,936 |
| rtree | stable | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,249,199 | 2,162,936 | 2,249,199 | 2,162,936 |
| rtree | stable | 100,000 | remove-missing | 1 / call | 1 | 182,905 | 96,787 | 182,905 | 96,787 |
| rtree | stable | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 183,156 | 96,893 | 183,156 | 96,893 |
| rtree | stable | 100,000 | remove-single | 1 / call | 1 | 2,250,330 | 2,164,212 | 2,250,330 | 2,164,212 |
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
| set | retained | 100 | clear-full-bounded | 100 / keys | 1 | 2,425,975 | 2,340,201 | 24,259.75 | 23,402.01 |
| set | retained | 100 | clear-prefix-32 | 32 / keys | 1 | 1,560,208 | 1,474,434 | 48,756.50 | 46,076.06 |
| set | retained | 100 | clear-zero | 1 / call | 1 | 91,883 | 6,493 | 91,883 | 6,493 |
| set | retained | 100 | contains-hit-32 | 32 / keys | 1 | 296,218 | 210,422 | 9,256.81 | 6,575.69 |
| set | retained | 100 | contains-miss-32 | 32 / keys | 1 | 384,454 | 298,658 | 12,014.19 | 9,333.06 |
| set | retained | 100 | copied-full | 100 / keys | 1 | 4,985,071 | 4,897,425 | 49,850.71 | 48,974.25 |
| set | retained | 100 | copy-into-full-bounded | 100 / keys | 1 | 4,816,725 | 4,730,962 | 48,167.25 | 47,309.62 |
| set | retained | 100 | difference-half-overlap | 100 / keys | 1 | 2,629,818 | 2,542,058 | 26,298.18 | 25,420.58 |
| set | retained | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 2,997,753 | 2,911,979 | 29,977.53 | 29,119.79 |
| set | retained | 100 | extend-existing-32 | 32 / keys | 1 | 1,376,802 | 1,291,173 | 43,025.06 | 40,349.16 |
| set | retained | 100 | extend-new-32 | 32 / keys | 1 | 1,830,191 | 1,744,562 | 57,193.47 | 54,517.56 |
| set | retained | 100 | find-first | 1 / keys | 1 | 111,655 | 25,828 | 111,655 | 25,828 |
| set | retained | 100 | find-last | 100 / keys | 1 | 163,742 | 77,915 | 1,637.42 | 779.15 |
| set | retained | 100 | find-miss | 100 / keys | 1 | 163,830 | 78,003 | 1,638.30 | 780.03 |
| set | retained | 100 | first | 1 / call | 1 | 112,056 | 26,229 | 112,056 | 26,229 |
| set | retained | 100 | fold-full | 100 / keys | 1 | 163,065 | 77,238 | 1,630.65 | 772.38 |
| set | retained | 100 | for-each-full | 100 / keys | 1 | 163,756 | 77,929 | 1,637.56 | 779.29 |
| set | retained | 100 | from-iter-full | 100 / keys | 1 | 4,801,207 | 4,713,534 | 48,012.07 | 47,135.34 |
| set | retained | 100 | get-hit-32 | 32 / keys | 1 | 296,027 | 210,231 | 9,250.84 | 6,569.72 |
| set | retained | 100 | get-miss-32 | 32 / keys | 1 | 383,847 | 298,051 | 11,995.22 | 9,314.09 |
| set | retained | 100 | insert-existing-32 | 32 / keys | 1 | 1,358,844 | 1,273,101 | 42,463.88 | 39,784.41 |
| set | retained | 100 | insert-new-32 | 32 / keys | 1 | 1,812,510 | 1,726,767 | 56,640.94 | 53,961.47 |
| set | retained | 100 | insert-new-one | 1 / keys | 1 | 213,169 | 127,395 | 213,169 | 127,395 |
| set | retained | 100 | intersection-half-overlap | 100 / keys | 1 | 2,641,132 | 2,553,372 | 26,411.32 | 25,533.72 |
| set | retained | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 2,945,693 | 2,859,919 | 29,456.93 | 28,599.19 |
| set | retained | 100 | is-empty | 1 / call | 1 | 96,894 | 11,451 | 96,894 | 11,451 |
| set | retained | 100 | iter-from-75pct-32 | 25 / keys | 1 | 122,469 | 36,642 | 4,898.76 | 1,465.68 |
| set | retained | 100 | iter-full | 100 / keys | 1 | 164,942 | 79,115 | 1,649.42 | 791.15 |
| set | retained | 100 | iter-prefix-32 | 32 / keys | 1 | 125,597 | 39,770 | 3,924.91 | 1,242.81 |
| set | retained | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 133,096 | 47,269 | 4,159.25 | 1,477.16 |
| set | retained | 100 | iter-reverse-full | 100 / keys | 1 | 171,747 | 85,920 | 1,717.47 | 859.20 |
| set | retained | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 128,191 | 42,364 | 4,005.97 | 1,323.88 |
| set | retained | 100 | last | 1 / call | 1 | 115,838 | 30,011 | 115,838 | 30,011 |
| set | retained | 100 | len | 1 / call | 1 | 96,903 | 11,460 | 96,903 | 11,460 |
| set | retained | 100 | new-empty | 1 / call | 1 | 256,546 | 169,271 | 256,546 | 169,271 |
| set | retained | 100 | pop-first-32 | 32 / keys | 1 | 2,331,340 | 2,245,566 | 72,854.38 | 70,173.94 |
| set | retained | 100 | pop-last-32 | 32 / keys | 1 | 2,331,883 | 2,246,109 | 72,871.34 | 70,190.91 |
| set | retained | 100 | populate | 100 / entry | 1 | 4,544,906 | 4,459,330 | 45,449.06 | 44,593.30 |
| set | retained | 100 | range-empty | 1 / call | 1 | 111,704 | 25,877 | 111,704 | 25,877 |
| set | retained | 100 | range-middle-32 | 32 / keys | 1 | 137,483 | 51,656 | 4,296.34 | 1,614.25 |
| set | retained | 100 | range-reverse-middle-32 | 32 / keys | 1 | 143,360 | 57,533 | 4,480 | 1,797.91 |
| set | retained | 100 | read-page-middle-32 | 32 / keys | 1 | 137,047 | 51,220 | 4,282.72 | 1,600.62 |
| set | retained | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 143,574 | 57,747 | 4,486.69 | 1,804.59 |
| set | retained | 100 | read-page-zero | 1 / call | 1 | 92,147 | 6,704 | 92,147 | 6,704 |
| set | retained | 100 | remove-miss-32 | 32 / keys | 1 | 708,487 | 622,744 | 22,140.22 | 19,460.75 |
| set | retained | 100 | remove-present-32 | 32 / keys | 1 | 2,323,648 | 2,237,905 | 72,614 | 69,934.53 |
| set | retained | 100 | retain-even-full-bounded | 100 / keys | 1 | 3,498,044 | 3,412,270 | 34,980.44 | 34,122.70 |
| set | retained | 100 | take-miss-32 | 32 / keys | 1 | 707,833 | 622,090 | 22,119.78 | 19,440.31 |
| set | retained | 100 | take-present-32 | 32 / keys | 1 | 2,332,044 | 2,246,301 | 72,876.38 | 70,196.91 |
| set | retained | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,376,638 | 1,291,009 | 43,019.94 | 40,344.03 |
| set | retained | 100 | try-extend-new-32 | 32 / keys | 1 | 1,830,027 | 1,744,398 | 57,188.34 | 54,512.44 |
| set | retained | 100 | try-fold-full | 100 / keys | 1 | 241,018 | 155,191 | 2,410.18 | 1,551.91 |
| set | retained | 100 | try-next-prefix-32 | 32 / keys | 1 | 124,794 | 38,967 | 3,899.81 | 1,217.72 |
| set | retained | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 127,254 | 41,427 | 3,976.69 | 1,294.59 |
| set | retained | 100 | union-half-overlap | 100 / keys | 1 | 7,439,661 | 7,351,901 | 74,396.61 | 73,519.01 |
| set | retained | 100 | union-half-overlap-bounded | 200 / keys | 2 | 9,287,598 | 9,116,050 | 46,437.99 | 45,580.25 |
| set | retained | 100,000 | all-false-first | 1 / keys | 1 | 195,925 | 110,098 | 195,925 | 110,098 |
| set | retained | 100,000 | all-true-full | 100,000 / keys | 1 | 65,577,505 | 65,491,678 | 655.78 | 654.92 |
| set | retained | 100,000 | any-first | 1 / keys | 1 | 195,907 | 110,080 | 195,907 | 110,080 |
| set | retained | 100,000 | any-miss | 100,000 / keys | 1 | 65,577,485 | 65,491,658 | 655.77 | 654.92 |
| set | retained | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 4,663,424,897 | 4,655,019,056 | 46,634.25 | 46,550.19 |
| set | retained | 100,000 | clear-prefix-32 | 32 / keys | 1 | 1,725,308 | 1,639,534 | 53,915.88 | 51,235.44 |
| set | retained | 100,000 | clear-zero | 1 / call | 1 | 92,003 | 6,613 | 92,003 | 6,613 |
| set | retained | 100,000 | contains-hit-32 | 32 / keys | 1 | 539,039 | 453,357 | 16,844.97 | 14,167.41 |
| set | retained | 100,000 | contains-miss-32 | 32 / keys | 1 | 765,059 | 679,377 | 23,908.09 | 21,230.53 |
| set | retained | 100,000 | copied-full | 100,000 / keys | 1 | 5,158,469,908 | 5,158,382,252 | 51,584.70 | 51,583.82 |
| set | retained | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 5,360,036,844 | 5,351,631,003 | 53,600.37 | 53,516.31 |
| set | retained | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 2,607,676,068 | 2,607,588,308 | 26,076.76 | 26,075.88 |
| set | retained | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 3,518,483,232 | 3,510,077,380 | 35,184.83 | 35,100.77 |
| set | retained | 100,000 | extend-existing-32 | 32 / keys | 1 | 2,089,574 | 2,003,800 | 65,299.19 | 62,618.75 |
| set | retained | 100,000 | extend-new-32 | 32 / keys | 1 | 2,441,538 | 2,355,764 | 76,298.06 | 73,617.62 |
| set | retained | 100,000 | find-first | 1 / keys | 1 | 195,873 | 110,046 | 195,873 | 110,046 |
| set | retained | 100,000 | find-last | 100,000 / keys | 1 | 65,377,366 | 65,291,539 | 653.77 | 652.92 |
| set | retained | 100,000 | find-miss | 100,000 / keys | 1 | 65,377,454 | 65,291,627 | 653.77 | 652.92 |
| set | retained | 100,000 | first | 1 / call | 1 | 196,274 | 110,447 | 196,274 | 110,447 |
| set | retained | 100,000 | fold-full | 100,000 / keys | 1 | 65,276,669 | 65,190,842 | 652.77 | 651.91 |
| set | retained | 100,000 | for-each-full | 100,000 / keys | 1 | 65,876,760 | 65,790,933 | 658.77 | 657.91 |
| set | retained | 100,000 | from-iter-full | 100,000 / keys | 1 | 4,997,103,385 | 4,997,015,712 | 49,971.03 | 49,970.16 |
| set | retained | 100,000 | get-hit-32 | 32 / keys | 1 | 539,232 | 453,550 | 16,851 | 14,173.44 |
| set | retained | 100,000 | get-miss-32 | 32 / keys | 1 | 764,836 | 679,154 | 23,901.12 | 21,223.56 |
| set | retained | 100,000 | insert-existing-32 | 32 / keys | 1 | 2,094,743 | 2,009,114 | 65,460.72 | 62,784.81 |
| set | retained | 100,000 | insert-new-32 | 32 / keys | 1 | 2,433,098 | 2,347,469 | 76,034.31 | 73,358.41 |
| set | retained | 100,000 | insert-new-one | 1 / keys | 1 | 545,472 | 459,698 | 545,472 | 459,698 |
| set | retained | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 2,607,275,802 | 2,607,188,042 | 26,072.76 | 26,071.88 |
| set | retained | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 3,557,068,320 | 3,548,662,468 | 35,570.68 | 35,486.62 |
| set | retained | 100,000 | is-empty | 1 / call | 1 | 97,014 | 11,571 | 97,014 | 11,571 |
| set | retained | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 534,515 | 448,688 | 16,703.59 | 14,021.50 |
| set | retained | 100,000 | iter-full | 100,000 / keys | 1 | 66,477,346 | 66,391,519 | 664.77 | 663.92 |
| set | retained | 100,000 | iter-prefix-32 | 32 / keys | 1 | 370,533 | 284,706 | 11,579.16 | 8,897.06 |
| set | retained | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 500,499 | 414,672 | 15,640.59 | 12,958.50 |
| set | retained | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 69,654,610 | 69,568,783 | 696.55 | 695.69 |
| set | retained | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 503,413 | 417,586 | 15,731.66 | 13,049.56 |
| set | retained | 100,000 | last | 1 / call | 1 | 404,424 | 318,597 | 404,424 | 318,597 |
| set | retained | 100,000 | len | 1 / call | 1 | 97,023 | 11,580 | 97,023 | 11,580 |
| set | retained | 100,000 | new-empty | 1 / call | 1 | 256,546 | 169,271 | 256,546 | 169,271 |
| set | retained | 100,000 | pop-first-32 | 32 / keys | 1 | 2,788,610 | 2,702,836 | 87,144.06 | 84,463.62 |
| set | retained | 100,000 | pop-last-32 | 32 / keys | 1 | 3,293,040 | 3,207,266 | 102,907.50 | 100,227.06 |
| set | retained | 100,000 | populate | 100,000 / entry | 196 | 6,057,904,861 | 6,041,106,049 | 60,579.05 | 60,411.06 |
| set | retained | 100,000 | range-empty | 1 / call | 1 | 357,292 | 271,465 | 357,292 | 271,465 |
| set | retained | 100,000 | range-middle-32 | 32 / keys | 1 | 541,510 | 455,683 | 16,922.19 | 14,240.09 |
| set | retained | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 589,575 | 503,748 | 18,424.22 | 15,742.12 |
| set | retained | 100,000 | read-page-middle-32 | 32 / keys | 1 | 541,046 | 455,219 | 16,907.69 | 14,225.59 |
| set | retained | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 589,194 | 503,367 | 18,412.31 | 15,730.22 |
| set | retained | 100,000 | read-page-zero | 1 / call | 1 | 92,147 | 6,704 | 92,147 | 6,704 |
| set | retained | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,222,308 | 1,136,679 | 38,197.12 | 35,521.22 |
| set | retained | 100,000 | remove-present-32 | 32 / keys | 1 | 2,793,605 | 2,707,976 | 87,300.16 | 84,624.25 |
| set | retained | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 5,122,024,339 | 5,113,618,498 | 51,220.24 | 51,136.18 |
| set | retained | 100,000 | take-miss-32 | 32 / keys | 1 | 1,221,686 | 1,136,057 | 38,177.69 | 35,501.78 |
| set | retained | 100,000 | take-present-32 | 32 / keys | 1 | 2,801,957 | 2,716,328 | 87,561.16 | 84,885.25 |
| set | retained | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 2,133,017 | 2,047,243 | 66,656.78 | 63,976.34 |
| set | retained | 100,000 | try-extend-new-32 | 32 / keys | 1 | 2,457,097 | 2,371,323 | 76,784.28 | 74,103.84 |
| set | retained | 100,000 | try-fold-full | 100,000 / keys | 1 | 142,777,122 | 142,691,295 | 1,427.77 | 1,426.91 |
| set | retained | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 369,730 | 283,903 | 11,554.06 | 8,871.97 |
| set | retained | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 502,254 | 416,427 | 15,695.44 | 13,013.34 |
| set | retained | 100,000 | union-half-overlap | 100,000 / keys | 1 | 7,709,571,297 | 7,709,483,537 | 77,095.71 | 77,094.84 |
| set | retained | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 9,814,967,189 | 9,798,155,485 | 49,074.84 | 48,990.78 |
| set | stable | 100 | all-false-first | 1 / keys | 1 | 201,368 | 115,202 | 201,368 | 115,202 |
| set | stable | 100 | all-true-full | 100 / keys | 1 | 256,878 | 170,712 | 2,568.78 | 1,707.12 |
| set | stable | 100 | any-first | 1 / keys | 1 | 201,350 | 115,184 | 201,350 | 115,184 |
| set | stable | 100 | any-miss | 100 / keys | 1 | 256,858 | 170,692 | 2,568.58 | 1,706.92 |
| set | stable | 100 | clear-full-bounded | 100 / keys | 1 | 2,858,598 | 2,772,485 | 28,585.98 | 27,724.85 |
| set | stable | 100 | clear-prefix-32 | 32 / keys | 1 | 1,908,081 | 1,821,968 | 59,627.53 | 56,936.50 |
| set | stable | 100 | clear-zero | 1 / call | 1 | 172,826 | 87,214 | 172,826 | 87,214 |
| set | stable | 100 | contains-hit-32 | 32 / keys | 1 | 605,381 | 519,235 | 18,918.16 | 16,226.09 |
| set | stable | 100 | contains-miss-32 | 32 / keys | 1 | 693,617 | 607,471 | 21,675.53 | 18,983.47 |
| set | stable | 100 | copied-full | 100 / keys | 1 | 5,460,656 | 5,372,649 | 54,606.56 | 53,726.49 |
| set | stable | 100 | copy-into-full-bounded | 100 / keys | 1 | 5,303,260 | 5,217,147 | 53,032.60 | 52,171.47 |
| set | stable | 100 | difference-half-overlap | 100 / keys | 1 | 2,942,719 | 2,854,598 | 29,427.19 | 28,545.98 |
| set | stable | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 4,015,007 | 3,928,894 | 40,150.07 | 39,288.94 |
| set | stable | 100 | extend-existing-32 | 32 / keys | 1 | 1,762,217 | 1,676,238 | 55,069.28 | 52,382.44 |
| set | stable | 100 | extend-new-32 | 32 / keys | 1 | 2,053,663 | 1,967,684 | 64,176.97 | 61,490.12 |
| set | stable | 100 | find-first | 1 / keys | 1 | 201,316 | 115,150 | 201,316 | 115,150 |
| set | stable | 100 | find-last | 100 / keys | 1 | 256,539 | 170,373 | 2,565.39 | 1,703.73 |
| set | stable | 100 | find-miss | 100 / keys | 1 | 256,627 | 170,461 | 2,566.27 | 1,704.61 |
| set | stable | 100 | first | 1 / call | 1 | 201,717 | 115,551 | 201,717 | 115,551 |
| set | stable | 100 | fold-full | 100 / keys | 1 | 255,862 | 169,696 | 2,558.62 | 1,696.96 |
| set | stable | 100 | for-each-full | 100 / keys | 1 | 256,553 | 170,387 | 2,565.53 | 1,703.87 |
| set | stable | 100 | from-iter-full | 100 / keys | 1 | 5,265,643 | 5,177,631 | 52,656.43 | 51,776.31 |
| set | stable | 100 | get-hit-32 | 32 / keys | 1 | 605,190 | 519,044 | 18,912.19 | 16,220.12 |
| set | stable | 100 | get-miss-32 | 32 / keys | 1 | 693,010 | 606,864 | 21,656.56 | 18,964.50 |
| set | stable | 100 | insert-existing-32 | 32 / keys | 1 | 1,744,259 | 1,658,166 | 54,508.09 | 51,817.69 |
| set | stable | 100 | insert-new-32 | 32 / keys | 1 | 2,035,982 | 1,949,889 | 63,624.44 | 60,934.03 |
| set | stable | 100 | insert-new-one | 1 / keys | 1 | 382,709 | 296,596 | 382,709 | 296,596 |
| set | stable | 100 | intersection-half-overlap | 100 / keys | 1 | 2,954,033 | 2,865,912 | 29,540.33 | 28,659.12 |
| set | stable | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 3,962,555 | 3,876,442 | 39,625.55 | 38,764.42 |
| set | stable | 100 | is-empty | 1 / call | 1 | 177,837 | 92,172 | 177,837 | 92,172 |
| set | stable | 100 | iter-from-75pct-32 | 25 / keys | 1 | 212,914 | 126,748 | 8,516.56 | 5,069.92 |
| set | stable | 100 | iter-full | 100 / keys | 1 | 257,739 | 171,573 | 2,577.39 | 1,715.73 |
| set | stable | 100 | iter-prefix-32 | 32 / keys | 1 | 216,042 | 129,876 | 6,751.31 | 4,058.62 |
| set | stable | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 223,541 | 137,375 | 6,985.66 | 4,292.97 |
| set | stable | 100 | iter-reverse-full | 100 / keys | 1 | 264,544 | 178,378 | 2,645.44 | 1,783.78 |
| set | stable | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 218,636 | 132,470 | 6,832.38 | 4,139.69 |
| set | stable | 100 | last | 1 / call | 1 | 205,499 | 119,333 | 205,499 | 119,333 |
| set | stable | 100 | len | 1 / call | 1 | 177,846 | 92,181 | 177,846 | 92,181 |
| set | stable | 100 | new-empty | 1 / call | 1 | 411,160 | 323,663 | 411,160 | 323,663 |
| set | stable | 100 | pop-first-32 | 32 / keys | 1 | 2,811,510 | 2,725,397 | 87,859.69 | 85,168.66 |
| set | stable | 100 | pop-last-32 | 32 / keys | 1 | 2,809,998 | 2,723,885 | 87,812.44 | 85,121.41 |
| set | stable | 100 | populate | 100 / entry | 1 | 5,179,807 | 5,093,881 | 51,798.07 | 50,938.81 |
| set | stable | 100 | range-empty | 1 / call | 1 | 201,365 | 115,199 | 201,365 | 115,199 |
| set | stable | 100 | range-middle-32 | 32 / keys | 1 | 228,712 | 142,546 | 7,147.25 | 4,454.56 |
| set | stable | 100 | range-reverse-middle-32 | 32 / keys | 1 | 234,589 | 148,423 | 7,330.91 | 4,638.22 |
| set | stable | 100 | read-page-middle-32 | 32 / keys | 1 | 228,276 | 142,110 | 7,133.62 | 4,440.94 |
| set | stable | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 234,803 | 148,637 | 7,337.59 | 4,644.91 |
| set | stable | 100 | read-page-zero | 1 / call | 1 | 173,090 | 87,425 | 173,090 | 87,425 |
| set | stable | 100 | remove-miss-32 | 32 / keys | 1 | 1,016,878 | 930,785 | 31,777.44 | 29,087.03 |
| set | stable | 100 | remove-present-32 | 32 / keys | 1 | 2,803,840 | 2,717,747 | 87,620 | 84,929.59 |
| set | stable | 100 | retain-even-full-bounded | 100 / keys | 1 | 4,142,715 | 4,056,602 | 41,427.15 | 40,566.02 |
| set | stable | 100 | take-miss-32 | 32 / keys | 1 | 1,016,224 | 930,131 | 31,757 | 29,066.59 |
| set | stable | 100 | take-present-32 | 32 / keys | 1 | 2,812,236 | 2,726,143 | 87,882.38 | 85,191.97 |
| set | stable | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,762,042 | 1,676,063 | 55,063.81 | 52,376.97 |
| set | stable | 100 | try-extend-new-32 | 32 / keys | 1 | 2,053,488 | 1,967,509 | 64,171.50 | 61,484.66 |
| set | stable | 100 | try-fold-full | 100 / keys | 1 | 333,815 | 247,649 | 3,338.15 | 2,476.49 |
| set | stable | 100 | try-next-prefix-32 | 32 / keys | 1 | 215,239 | 129,073 | 6,726.22 | 4,033.53 |
| set | stable | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 217,699 | 131,533 | 6,803.09 | 4,110.41 |
| set | stable | 100 | union-half-overlap | 100 / keys | 1 | 8,455,689 | 8,367,568 | 84,556.89 | 83,675.68 |
| set | stable | 100 | union-half-overlap-bounded | 200 / keys | 2 | 10,666,532 | 10,494,306 | 53,332.66 | 52,471.53 |
| set | stable | 100,000 | all-false-first | 1 / keys | 1 | 209,074 | 122,908 | 209,074 | 122,908 |
| set | stable | 100,000 | all-true-full | 100,000 / keys | 1 | 69,146,910 | 69,060,744 | 691.47 | 690.61 |
| set | stable | 100,000 | any-first | 1 / keys | 1 | 209,056 | 122,890 | 209,056 | 122,890 |
| set | stable | 100,000 | any-miss | 100,000 / keys | 1 | 69,146,890 | 69,060,724 | 691.47 | 690.61 |
| set | stable | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 5,280,185,068 | 5,271,745,994 | 52,801.85 | 52,717.46 |
| set | stable | 100,000 | clear-prefix-32 | 32 / keys | 1 | 2,022,394 | 1,936,281 | 63,199.81 | 60,508.78 |
| set | stable | 100,000 | clear-zero | 1 / call | 1 | 172,946 | 87,334 | 172,946 | 87,334 |
| set | stable | 100,000 | contains-hit-32 | 32 / keys | 1 | 1,039,807 | 953,775 | 32,493.97 | 29,805.47 |
| set | stable | 100,000 | contains-miss-32 | 32 / keys | 1 | 1,185,827 | 1,099,795 | 37,057.09 | 34,368.59 |
| set | stable | 100,000 | copied-full | 100,000 / keys | 1 | 6,205,419,664 | 6,205,331,647 | 62,054.20 | 62,053.32 |
| set | stable | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 6,150,861,317 | 6,142,422,243 | 61,508.61 | 61,424.22 |
| set | stable | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 3,131,703,818 | 3,131,615,697 | 31,317.04 | 31,316.16 |
| set | stable | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 4,836,529,921 | 4,828,090,847 | 48,365.30 | 48,280.91 |
| set | stable | 100,000 | extend-existing-32 | 32 / keys | 1 | 2,586,583 | 2,500,470 | 80,830.72 | 78,139.69 |
| set | stable | 100,000 | extend-new-32 | 32 / keys | 1 | 2,940,836 | 2,854,723 | 91,901.12 | 89,210.09 |
| set | stable | 100,000 | find-first | 1 / keys | 1 | 209,022 | 122,856 | 209,022 | 122,856 |
| set | stable | 100,000 | find-last | 100,000 / keys | 1 | 68,946,771 | 68,860,605 | 689.47 | 688.61 |
| set | stable | 100,000 | find-miss | 100,000 / keys | 1 | 68,946,859 | 68,860,693 | 689.47 | 688.61 |
| set | stable | 100,000 | first | 1 / call | 1 | 209,423 | 123,257 | 209,423 | 123,257 |
| set | stable | 100,000 | fold-full | 100,000 / keys | 1 | 68,846,074 | 68,759,908 | 688.46 | 687.60 |
| set | stable | 100,000 | for-each-full | 100,000 / keys | 1 | 69,446,165 | 69,359,999 | 694.46 | 693.60 |
| set | stable | 100,000 | from-iter-full | 100,000 / keys | 1 | 6,039,892,965 | 6,039,804,953 | 60,398.93 | 60,398.05 |
| set | stable | 100,000 | get-hit-32 | 32 / keys | 1 | 1,040,000 | 953,968 | 32,500 | 29,811.50 |
| set | stable | 100,000 | get-miss-32 | 32 / keys | 1 | 1,185,604 | 1,099,572 | 37,050.12 | 34,361.62 |
| set | stable | 100,000 | insert-existing-32 | 32 / keys | 1 | 2,591,763 | 2,505,784 | 80,992.59 | 78,305.75 |
| set | stable | 100,000 | insert-new-32 | 32 / keys | 1 | 2,932,407 | 2,846,428 | 91,637.72 | 88,950.88 |
| set | stable | 100,000 | insert-new-one | 1 / keys | 1 | 478,500 | 392,387 | 478,500 | 392,387 |
| set | stable | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 3,131,334,858 | 3,131,246,737 | 31,313.35 | 31,312.47 |
| set | stable | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 4,874,969,463 | 4,866,530,389 | 48,749.69 | 48,665.30 |
| set | stable | 100,000 | is-empty | 1 / call | 1 | 177,957 | 92,292 | 177,957 | 92,292 |
| set | stable | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 229,232 | 143,066 | 7,163.50 | 4,470.81 |
| set | stable | 100,000 | iter-full | 100,000 / keys | 1 | 70,046,751 | 69,960,585 | 700.47 | 699.61 |
| set | stable | 100,000 | iter-prefix-32 | 32 / keys | 1 | 224,466 | 138,300 | 7,014.56 | 4,321.88 |
| set | stable | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 273,699 | 187,533 | 8,553.09 | 5,860.41 |
| set | stable | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 73,495,644 | 73,409,478 | 734.96 | 734.09 |
| set | stable | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 276,613 | 190,447 | 8,644.16 | 5,951.47 |
| set | stable | 100,000 | last | 1 / call | 1 | 256,840 | 170,674 | 256,840 | 170,674 |
| set | stable | 100,000 | len | 1 / call | 1 | 177,966 | 92,301 | 177,966 | 92,301 |
| set | stable | 100,000 | new-empty | 1 / call | 1 | 411,381 | 323,783 | 411,381 | 323,783 |
| set | stable | 100,000 | pop-first-32 | 32 / keys | 1 | 3,336,520 | 3,250,407 | 104,266.25 | 101,575.22 |
| set | stable | 100,000 | pop-last-32 | 32 / keys | 1 | 3,885,632 | 3,799,519 | 121,426 | 118,734.97 |
| set | stable | 100,000 | populate | 100,000 / entry | 196 | 7,127,893,535 | 7,111,051,511 | 71,278.94 | 71,110.52 |
| set | stable | 100,000 | range-empty | 1 / call | 1 | 210,441 | 124,275 | 210,441 | 124,275 |
| set | stable | 100,000 | range-middle-32 | 32 / keys | 1 | 236,227 | 150,061 | 7,382.09 | 4,689.41 |
| set | stable | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 282,833 | 196,667 | 8,838.53 | 6,145.84 |
| set | stable | 100,000 | read-page-middle-32 | 32 / keys | 1 | 235,763 | 149,597 | 7,367.59 | 4,674.91 |
| set | stable | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 282,410 | 196,244 | 8,825.31 | 6,132.62 |
| set | stable | 100,000 | read-page-zero | 1 / call | 1 | 173,090 | 87,425 | 173,090 | 87,425 |
| set | stable | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,642,304 | 1,556,325 | 51,322 | 48,635.16 |
| set | stable | 100,000 | remove-present-32 | 32 / keys | 1 | 3,341,526 | 3,255,547 | 104,422.69 | 101,735.84 |
| set | stable | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 5,904,636,348 | 5,896,197,274 | 59,046.36 | 58,961.97 |
| set | stable | 100,000 | take-miss-32 | 32 / keys | 1 | 1,641,682 | 1,555,703 | 51,302.56 | 48,615.72 |
| set | stable | 100,000 | take-present-32 | 32 / keys | 1 | 3,349,878 | 3,263,899 | 104,683.69 | 101,996.84 |
| set | stable | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 2,630,026 | 2,543,913 | 82,188.31 | 79,497.28 |
| set | stable | 100,000 | try-extend-new-32 | 32 / keys | 1 | 2,956,395 | 2,870,282 | 92,387.34 | 89,696.31 |
| set | stable | 100,000 | try-fold-full | 100,000 / keys | 1 | 146,346,527 | 146,260,361 | 1,463.47 | 1,462.60 |
| set | stable | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 223,663 | 137,497 | 6,989.47 | 4,296.78 |
| set | stable | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 275,454 | 189,288 | 8,607.94 | 5,915.25 |
| set | stable | 100,000 | union-half-overlap | 100,000 / keys | 1 | 9,338,213,363 | 9,338,125,242 | 93,382.13 | 93,381.25 |
| set | stable | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 11,715,236,548 | 11,698,358,400 | 58,576.18 | 58,491.79 |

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
- Archived raw-file SHA-256: `aa19f37e2be9ae11a13cc674c6477a1ecab890c168080ad51a8b1ae986cc0d80` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [append-log-retained](artifacts/append-log-retained.wasm) | 1,022,260 | `44ee4e1ae6446c9834bc4cbe658cb529d7e09f9c155f812bd7c1b6da5de7a048` |
| [append-log-stable](artifacts/append-log-stable.wasm) | 1,022,305 | `d2e3c5b17ea3cf3c99a40772e7c5c0568efa855aabdfc746922777ce95f23f6c` |
| [blob-retained](artifacts/blob-retained.wasm) | 974,742 | `9cfdaa5c3e36cdd50185d18f8f4fddb11880edbfdc2ce318304cbc0f3b5088e4` |
| [blob-stable](artifacts/blob-stable.wasm) | 974,766 | `8db7ac441042d59ba694bd18a0dc3d1a88d82149a96c85a01d4cf11c2f86edbb` |
| [bloom-filter-retained](artifacts/bloom-filter-retained.wasm) | 1,018,685 | `704f5cd5ad0edce6ac3e3609defb2328527dea2e2c34eea7a0427ec30cc8e49c` |
| [bloom-filter-stable](artifacts/bloom-filter-stable.wasm) | 1,018,738 | `858a12495d6ed0ddf3f5a8ba444774cfa8ea71973a9d2008d743b7bc124bdb16` |
| [cell-retained](artifacts/cell-retained.wasm) | 974,244 | `e066a47dd9a73d0fe6a12fbcb118995bfe09e7ac7d1fb9e9231fdfb528e82146` |
| [cell-stable](artifacts/cell-stable.wasm) | 974,289 | `cb01f420627df218603792e05f5cf06089e33ec2b7214b5676b2c3c38d02ebe8` |
| [deque-retained](artifacts/deque-retained.wasm) | 1,022,047 | `0b236958af843a8c2e1811bed06089d8e7d57755a7864ff00c62b8c0f5cef336` |
| [deque-stable](artifacts/deque-stable.wasm) | 1,022,092 | `083072143e2e12d00cdfa0e7c7f042146876e2c5b23ede090ef270910222f45c` |
| [hash-map-retained](artifacts/hash-map-retained.wasm) | 1,074,024 | `f6f4ac5b5312ca622f492398df7e9df4d240a50c7fa3c3e84d50b6f02f69fa66` |
| [hash-map-stable](artifacts/hash-map-stable.wasm) | 1,074,077 | `070af6670c869786455ce42572fe2b52ce31e4a7b2403527666baeb793ddc800` |
| [hash-set-retained](artifacts/hash-set-retained.wasm) | 1,055,381 | `a513a73f6f599b6732a4177fa1a48339bae97364720b31352fff6ac0776279c2` |
| [hash-set-stable](artifacts/hash-set-stable.wasm) | 1,055,434 | `1345cf49037c0c7b3124f552e978b7c9b2470e74c7ffad33ccbbc7fe1060a9f7` |
| [history-ring-retained](artifacts/history-ring-retained.wasm) | 1,018,759 | `82390822d8145317019e0a20d3768088ec4caa46bebc45dcf9d3496bd4d8fbad` |
| [history-ring-stable](artifacts/history-ring-stable.wasm) | 1,018,804 | `7207f0c9ce66f2773fd3a15c577cc0f33c02fcc128fc51005e25038a7b4ce0cf` |
| [map-retained](artifacts/map-retained.wasm) | 1,238,356 | `488012544fa891865555e80342d2c9fba41f777f2130732d4ce89ae8e8c25aab` |
| [map-stable](artifacts/map-stable.wasm) | 1,237,382 | `aac1772d15573f737ee7a9f1028efa464d72d6ea0c09dffbbd445fcac10cd8bc` |
| [node-store-retained](artifacts/node-store-retained.wasm) | 1,077,423 | `0d0701f53bb8c6096263d34a9977156c8e0dd98f244e71fac0e5d511bb449f35` |
| [node-store-stable](artifacts/node-store-stable.wasm) | 1,077,478 | `e78407effd6380b95cb190a7cae6a76ba39b41481068995adf67036e5f46bf94` |
| [radix-map-retained](artifacts/radix-map-retained.wasm) | 1,070,509 | `d08eea0912b8494470b6e5478533538a376a75727eed88f488418b4f70eedd3d` |
| [radix-map-stable](artifacts/radix-map-stable.wasm) | 1,070,562 | `3513594c11958e1fa593f890afbae2ea10f2abe5e9dcba4730ee12969f7a593f` |
| [rtree-retained](artifacts/rtree-retained.wasm) | 1,001,195 | `4c7f3213922e5904397f3ee20b46d7cdd98fdc5b432456324b109dd2e3513284` |
| [rtree-stable](artifacts/rtree-stable.wasm) | 1,001,219 | `46bf748c8d23ef88042b50ddce74de9a0120f0af3c3892a4db67af1d87fb79c6` |
| [set-retained](artifacts/set-retained.wasm) | 1,163,012 | `970e487f61f14a199a43625378ea27028629a3dcac85591ac95b9b01a67ef28d` |
| [set-stable](artifacts/set-stable.wasm) | 1,163,084 | `0911b4ae53611092b405c8f173aed0ecad6f44e7961f9724d1a6bc6f48924baf` |
