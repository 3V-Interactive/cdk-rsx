# cdk-rsx collection API benchmark — 2026-10-17 06:04:02 UTC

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
| append-log | retained | 100 | append_batch32 | 32 / entry | 1 | 323,664 | 238,152 | 10,114.50 | 7,442.25 |
| append-log | retained | 100 | append_single | 1 / entry | 1 | 178,818 | 93,306 | 178,818 | 93,306 |
| append-log | retained | 100 | first_position | 1 / call | 1 | 95,170 | 10,280 | 95,170 | 10,280 |
| append-log | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 171,619 | 86,729 | 5,363.09 | 2,710.28 |
| append-log | retained | 100 | get_hit_single | 1 / entry | 1 | 97,093 | 12,203 | 97,093 | 12,203 |
| append-log | retained | 100 | get_miss_single | 1 / entry | 1 | 95,398 | 10,508 | 95,398 | 10,508 |
| append-log | retained | 100 | is_empty | 1 / call | 1 | 95,052 | 10,162 | 95,052 | 10,162 |
| append-log | retained | 100 | iter_all_false | 51 / entry | 1 | 123,000 | 38,110 | 2,411.76 | 747.25 |
| append-log | retained | 100 | iter_all_true | 100 / entry | 1 | 147,929 | 63,039 | 1,479.29 | 630.39 |
| append-log | retained | 100 | iter_any_hit | 51 / entry | 1 | 122,993 | 38,103 | 2,411.63 | 747.12 |
| append-log | retained | 100 | iter_any_miss | 100 / entry | 1 | 147,922 | 63,032 | 1,479.22 | 630.32 |
| append-log | retained | 100 | iter_find_middle | 51 / entry | 1 | 123,022 | 38,132 | 2,412.20 | 747.69 |
| append-log | retained | 100 | iter_find_miss | 100 / entry | 1 | 147,951 | 63,061 | 1,479.51 | 630.61 |
| append-log | retained | 100 | iter_from_end | 1 / call | 1 | 95,916 | 11,026 | 95,916 | 11,026 |
| append-log | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 112,576 | 27,686 | 3,518 | 865.19 |
| append-log | retained | 100 | iter_full | 100 / entry | 1 | 146,262 | 61,372 | 1,462.62 | 613.72 |
| append-log | retained | 100 | iter_prefix32 | 32 / entry | 1 | 112,039 | 27,149 | 3,501.22 | 848.41 |
| append-log | retained | 100 | iter_read_page32 | 32 / entry | 1 | 102,068 | 17,178 | 3,189.62 | 536.81 |
| append-log | retained | 100 | iter_remaining | 1 / call | 1 | 96,832 | 11,942 | 96,832 | 11,942 |
| append-log | retained | 100 | iter_size_hint | 1 / call | 1 | 96,547 | 11,657 | 96,547 | 11,657 |
| append-log | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 145,916 | 61,026 | 1,459.16 | 610.26 |
| append-log | retained | 100 | iter_try_next32 | 32 / entry | 1 | 111,995 | 27,105 | 3,499.84 | 847.03 |
| append-log | retained | 100 | len | 1 / call | 1 | 95,061 | 10,171 | 95,061 | 10,171 |
| append-log | retained | 100 | next_position | 1 / call | 1 | 95,170 | 10,280 | 95,170 | 10,280 |
| append-log | retained | 100 | populate | 100 / entry | 1 | 659,241 | 573,849 | 6,592.41 | 5,738.49 |
| append-log | retained | 100 | prune_before_budget256 | 100 / entry | 1 | 216,082 | 130,570 | 2,160.82 | 1,305.70 |
| append-log | retained | 100 | prune_before_budget32 | 32 / entry | 1 | 188,304 | 102,792 | 5,884.50 | 3,212.25 |
| append-log | retained | 100 | prune_before_noop | 1 / call | 1 | 95,173 | 9,661 | 95,173 | 9,661 |
| append-log | retained | 100 | prune_before_single | 1 / entry | 1 | 178,444 | 92,932 | 178,444 | 92,932 |
| append-log | retained | 100 | read_page_end | 1 / call | 1 | 94,771 | 9,881 | 94,771 | 9,881 |
| append-log | retained | 100 | read_page_middle32 | 32 / entry | 1 | 101,721 | 16,831 | 3,178.78 | 525.97 |
| append-log | retained | 100 | read_page_tail32 | 8 / entry | 1 | 98,283 | 13,393 | 12,285.38 | 1,674.12 |
| append-log | retained | 10,000 | append_batch32 | 32 / entry | 1 | 484,951 | 399,439 | 15,154.72 | 12,482.47 |
| append-log | retained | 10,000 | append_single | 1 / entry | 1 | 348,680 | 263,168 | 348,680 | 263,168 |
| append-log | retained | 10,000 | first_position | 1 / call | 1 | 95,170 | 10,280 | 95,170 | 10,280 |
| append-log | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 347,735 | 262,845 | 10,866.72 | 8,213.91 |
| append-log | retained | 10,000 | get_hit_single | 1 / entry | 1 | 177,455 | 92,565 | 177,455 | 92,565 |
| append-log | retained | 10,000 | get_miss_single | 1 / entry | 1 | 95,398 | 10,508 | 95,398 | 10,508 |
| append-log | retained | 10,000 | is_empty | 1 / call | 1 | 95,172 | 10,282 | 95,172 | 10,282 |
| append-log | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 2,742,372 | 2,657,482 | 548.36 | 531.39 |
| append-log | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 5,387,091 | 5,302,201 | 538.71 | 530.22 |
| append-log | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 2,742,365 | 2,657,475 | 548.36 | 531.39 |
| append-log | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 5,387,084 | 5,302,194 | 538.71 | 530.22 |
| append-log | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 2,742,394 | 2,657,504 | 548.37 | 531.39 |
| append-log | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 5,387,113 | 5,302,223 | 538.71 | 530.22 |
| append-log | retained | 10,000 | iter_from_end | 1 / call | 1 | 95,916 | 11,026 | 95,916 | 11,026 |
| append-log | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 192,938 | 108,048 | 6,029.31 | 3,376.50 |
| append-log | retained | 10,000 | iter_full | 10,000 / entry | 1 | 5,296,324 | 5,211,434 | 529.63 | 521.14 |
| append-log | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 112,039 | 27,149 | 3,501.22 | 848.41 |
| append-log | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 182,343 | 97,453 | 5,698.22 | 3,045.41 |
| append-log | retained | 10,000 | iter_remaining | 1 / call | 1 | 177,194 | 92,304 | 177,194 | 92,304 |
| append-log | retained | 10,000 | iter_size_hint | 1 / call | 1 | 176,909 | 92,019 | 176,909 | 92,019 |
| append-log | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 5,187,078 | 5,102,188 | 518.71 | 510.22 |
| append-log | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 192,357 | 107,467 | 6,011.16 | 3,358.34 |
| append-log | retained | 10,000 | len | 1 / call | 1 | 95,181 | 10,291 | 95,181 | 10,291 |
| append-log | retained | 10,000 | next_position | 1 / call | 1 | 95,170 | 10,280 | 95,170 | 10,280 |
| append-log | retained | 10,000 | populate | 10,000 / entry | 20 | 52,633,024 | 50,925,306 | 5,263.30 | 5,092.53 |
| append-log | retained | 10,000 | prune_before_budget256 | 256 / entry | 1 | 270,371 | 184,859 | 1,056.14 | 722.11 |
| append-log | retained | 10,000 | prune_before_budget32 | 32 / entry | 1 | 191,264 | 105,752 | 5,977 | 3,304.75 |
| append-log | retained | 10,000 | prune_before_noop | 1 / call | 1 | 95,173 | 9,661 | 95,173 | 9,661 |
| append-log | retained | 10,000 | prune_before_single | 1 / entry | 1 | 178,444 | 92,932 | 178,444 | 92,932 |
| append-log | retained | 10,000 | read_page_end | 1 / call | 1 | 94,771 | 9,881 | 94,771 | 9,881 |
| append-log | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 181,996 | 97,106 | 5,687.38 | 3,034.56 |
| append-log | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 178,283 | 93,393 | 22,285.38 | 11,674.12 |
| append-log | retained | 100,000 | append_batch32 | 32 / entry | 1 | 645,351 | 559,839 | 20,167.22 | 17,494.97 |
| append-log | retained | 100,000 | append_single | 1 / entry | 1 | 338,818 | 253,306 | 338,818 | 253,306 |
| append-log | retained | 100,000 | first_position | 1 / call | 1 | 95,170 | 10,280 | 95,170 | 10,280 |
| append-log | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,398,595 | 1,313,705 | 43,706.09 | 41,053.28 |
| append-log | retained | 100,000 | get_hit_single | 1 / entry | 1 | 257,817 | 172,927 | 257,817 | 172,927 |
| append-log | retained | 100,000 | get_miss_single | 1 / entry | 1 | 95,398 | 10,508 | 95,398 | 10,508 |
| append-log | retained | 100,000 | is_empty | 1 / call | 1 | 95,172 | 10,282 | 95,172 | 10,282 |
| append-log | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,310,498 | 26,225,608 | 526.20 | 524.50 |
| append-log | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,602,925 | 52,518,035 | 526.03 | 525.18 |
| append-log | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,310,491 | 26,225,601 | 526.20 | 524.50 |
| append-log | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,602,918 | 52,518,028 | 526.03 | 525.18 |
| append-log | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,310,520 | 26,225,630 | 526.20 | 524.50 |
| append-log | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,602,947 | 52,518,057 | 526.03 | 525.18 |
| append-log | retained | 100,000 | iter_from_end | 1 / call | 1 | 95,916 | 11,026 | 95,916 | 11,026 |
| append-log | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 273,300 | 188,410 | 8,540.62 | 5,887.81 |
| append-log | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,702,158 | 51,617,268 | 517.02 | 516.17 |
| append-log | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 112,039 | 27,149 | 3,501.22 | 848.41 |
| append-log | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 262,263 | 177,373 | 8,195.72 | 5,542.91 |
| append-log | retained | 100,000 | iter_remaining | 1 / call | 1 | 257,556 | 172,666 | 257,556 | 172,666 |
| append-log | retained | 100,000 | iter_size_hint | 1 / call | 1 | 257,271 | 172,381 | 257,271 | 172,381 |
| append-log | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,602,912 | 50,518,022 | 506.03 | 505.18 |
| append-log | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 272,719 | 187,829 | 8,522.47 | 5,869.66 |
| append-log | retained | 100,000 | len | 1 / call | 1 | 95,181 | 10,291 | 95,181 | 10,291 |
| append-log | retained | 100,000 | next_position | 1 / call | 1 | 95,170 | 10,280 | 95,170 | 10,280 |
| append-log | retained | 100,000 | populate | 100,000 / entry | 196 | 556,422,868 | 539,687,566 | 5,564.23 | 5,396.88 |
| append-log | retained | 100,000 | prune_before_budget256 | 256 / entry | 1 | 353,747 | 268,235 | 1,381.82 | 1,047.79 |
| append-log | retained | 100,000 | prune_before_budget32 | 32 / entry | 1 | 271,686 | 186,174 | 8,490.19 | 5,817.94 |
| append-log | retained | 100,000 | prune_before_noop | 1 / call | 1 | 95,173 | 9,661 | 95,173 | 9,661 |
| append-log | retained | 100,000 | prune_before_single | 1 / entry | 1 | 178,444 | 92,932 | 178,444 | 92,932 |
| append-log | retained | 100,000 | read_page_end | 1 / call | 1 | 94,771 | 9,881 | 94,771 | 9,881 |
| append-log | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 261,916 | 177,026 | 8,184.88 | 5,532.06 |
| append-log | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 178,283 | 93,393 | 22,285.38 | 11,674.12 |
| append-log | stable | 100 | append_batch32 | 32 / entry | 1 | 478,792 | 392,944 | 14,962.25 | 12,279.50 |
| append-log | stable | 100 | append_single | 1 / entry | 1 | 339,581 | 253,847 | 339,581 | 253,847 |
| append-log | stable | 100 | first_position | 1 / call | 1 | 95,927 | 10,815 | 95,927 | 10,815 |
| append-log | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 252,182 | 166,956 | 7,880.69 | 5,217.38 |
| append-log | stable | 100 | get_hit_single | 1 / entry | 1 | 177,777 | 92,665 | 177,777 | 92,665 |
| append-log | stable | 100 | get_miss_single | 1 / entry | 1 | 96,155 | 11,043 | 96,155 | 11,043 |
| append-log | stable | 100 | is_empty | 1 / call | 1 | 95,920 | 10,808 | 95,920 | 10,808 |
| append-log | stable | 100 | iter_all_false | 51 / entry | 1 | 208,746 | 123,634 | 4,093.06 | 2,424.20 |
| append-log | stable | 100 | iter_all_true | 100 / entry | 1 | 238,634 | 153,522 | 2,386.34 | 1,535.22 |
| append-log | stable | 100 | iter_any_hit | 51 / entry | 1 | 208,739 | 123,627 | 4,092.92 | 2,424.06 |
| append-log | stable | 100 | iter_any_miss | 100 / entry | 1 | 238,627 | 153,515 | 2,386.27 | 1,535.15 |
| append-log | stable | 100 | iter_find_middle | 51 / entry | 1 | 208,764 | 123,643 | 4,093.41 | 2,424.37 |
| append-log | stable | 100 | iter_find_miss | 100 / entry | 1 | 238,652 | 153,531 | 2,386.52 | 1,535.31 |
| append-log | stable | 100 | iter_from_end | 1 / call | 1 | 176,810 | 91,584 | 176,810 | 91,584 |
| append-log | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 196,590 | 111,364 | 6,143.44 | 3,480.12 |
| append-log | stable | 100 | iter_full | 100 / entry | 1 | 237,192 | 151,966 | 2,371.92 | 1,519.66 |
| append-log | stable | 100 | iter_prefix32 | 32 / entry | 1 | 196,141 | 110,915 | 6,129.41 | 3,466.09 |
| append-log | stable | 100 | iter_read_page32 | 32 / entry | 1 | 184,619 | 99,399 | 5,769.34 | 3,106.22 |
| append-log | stable | 100 | iter_remaining | 1 / call | 1 | 177,413 | 92,301 | 177,413 | 92,301 |
| append-log | stable | 100 | iter_size_hint | 1 / call | 1 | 177,353 | 92,127 | 177,353 | 92,127 |
| append-log | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 236,621 | 151,509 | 2,366.21 | 1,515.09 |
| append-log | stable | 100 | iter_try_next32 | 32 / entry | 1 | 196,009 | 110,783 | 6,125.28 | 3,461.97 |
| append-log | stable | 100 | len | 1 / call | 1 | 95,929 | 10,817 | 95,929 | 10,817 |
| append-log | stable | 100 | next_position | 1 / call | 1 | 95,927 | 10,815 | 95,927 | 10,815 |
| append-log | stable | 100 | populate | 100 / entry | 1 | 794,402 | 708,674 | 7,944.02 | 7,086.74 |
| append-log | stable | 100 | prune_before_budget256 | 100 / entry | 1 | 373,361 | 287,627 | 3,733.61 | 2,876.27 |
| append-log | stable | 100 | prune_before_budget32 | 32 / entry | 1 | 348,125 | 262,391 | 10,878.91 | 8,199.72 |
| append-log | stable | 100 | prune_before_noop | 1 / call | 1 | 96,117 | 10,383 | 96,117 | 10,383 |
| append-log | stable | 100 | prune_before_single | 1 / entry | 1 | 339,207 | 253,473 | 339,207 | 253,473 |
| append-log | stable | 100 | read_page_end | 1 / call | 1 | 95,753 | 10,527 | 95,753 | 10,527 |
| append-log | stable | 100 | read_page_middle32 | 32 / entry | 1 | 184,272 | 99,052 | 5,758.50 | 3,095.38 |
| append-log | stable | 100 | read_page_tail32 | 8 / entry | 1 | 179,107 | 93,894 | 22,388.38 | 11,736.75 |
| append-log | stable | 10,000 | append_batch32 | 32 / entry | 1 | 639,852 | 554,004 | 19,995.38 | 17,312.62 |
| append-log | stable | 10,000 | append_single | 1 / entry | 1 | 508,470 | 422,622 | 508,470 | 422,622 |
| append-log | stable | 10,000 | first_position | 1 / call | 1 | 96,152 | 10,926 | 96,152 | 10,926 |
| append-log | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 344,639 | 259,413 | 10,769.97 | 8,106.66 |
| append-log | stable | 10,000 | get_hit_single | 1 / entry | 1 | 178,276 | 93,050 | 178,276 | 93,050 |
| append-log | stable | 10,000 | get_miss_single | 1 / entry | 1 | 96,380 | 11,154 | 96,380 | 11,154 |
| append-log | stable | 10,000 | is_empty | 1 / call | 1 | 96,154 | 10,928 | 96,154 | 10,928 |
| append-log | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,324,641 | 3,239,415 | 664.80 | 647.75 |
| append-log | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,390,529 | 6,305,303 | 639.05 | 630.53 |
| append-log | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,324,634 | 3,239,408 | 664.79 | 647.75 |
| append-log | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,390,522 | 6,305,296 | 639.05 | 630.53 |
| append-log | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,324,438 | 3,239,326 | 664.75 | 647.74 |
| append-log | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,390,326 | 6,305,214 | 639.03 | 630.52 |
| append-log | stable | 10,000 | iter_from_end | 1 / call | 1 | 176,810 | 91,584 | 176,810 | 91,584 |
| append-log | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 276,864 | 191,638 | 8,652 | 5,988.69 |
| append-log | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,299,762 | 6,214,536 | 629.98 | 621.45 |
| append-log | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 196,141 | 110,915 | 6,129.41 | 3,466.09 |
| append-log | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 264,299 | 179,073 | 8,259.34 | 5,596.03 |
| append-log | stable | 10,000 | iter_remaining | 1 / call | 1 | 177,912 | 92,686 | 177,912 | 92,686 |
| append-log | stable | 10,000 | iter_size_hint | 1 / call | 1 | 177,627 | 92,401 | 177,627 | 92,401 |
| append-log | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,190,516 | 6,105,290 | 619.05 | 610.53 |
| append-log | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 276,283 | 191,057 | 8,633.84 | 5,970.53 |
| append-log | stable | 10,000 | len | 1 / call | 1 | 96,163 | 10,937 | 96,163 | 10,937 |
| append-log | stable | 10,000 | next_position | 1 / call | 1 | 96,152 | 10,926 | 96,152 | 10,926 |
| append-log | stable | 10,000 | populate | 10,000 / entry | 20 | 52,739,986 | 51,025,208 | 5,274.00 | 5,102.52 |
| append-log | stable | 10,000 | prune_before_budget256 | 256 / entry | 1 | 423,253 | 337,405 | 1,653.33 | 1,317.99 |
| append-log | stable | 10,000 | prune_before_budget32 | 32 / entry | 1 | 350,810 | 264,962 | 10,962.81 | 8,280.06 |
| append-log | stable | 10,000 | prune_before_noop | 1 / call | 1 | 96,342 | 10,494 | 96,342 | 10,494 |
| append-log | stable | 10,000 | prune_before_single | 1 / entry | 1 | 339,432 | 253,584 | 339,432 | 253,584 |
| append-log | stable | 10,000 | read_page_end | 1 / call | 1 | 95,753 | 10,527 | 95,753 | 10,527 |
| append-log | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 263,952 | 178,726 | 8,248.50 | 5,585.19 |
| append-log | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 179,222 | 94,110 | 22,402.75 | 11,763.75 |
| append-log | stable | 100,000 | append_batch32 | 32 / entry | 1 | 640,164 | 554,316 | 20,005.12 | 17,322.38 |
| append-log | stable | 100,000 | append_single | 1 / entry | 1 | 419,806 | 333,958 | 419,806 | 333,958 |
| append-log | stable | 100,000 | first_position | 1 / call | 1 | 96,152 | 10,926 | 96,152 | 10,926 |
| append-log | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 912,859 | 827,633 | 28,526.84 | 25,863.53 |
| append-log | stable | 100,000 | get_hit_single | 1 / entry | 1 | 258,550 | 173,324 | 258,550 | 173,324 |
| append-log | stable | 100,000 | get_miss_single | 1 / entry | 1 | 96,380 | 11,154 | 96,380 | 11,154 |
| append-log | stable | 100,000 | is_empty | 1 / call | 1 | 96,154 | 10,928 | 96,154 | 10,928 |
| append-log | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,403,951 | 31,318,725 | 628.07 | 626.36 |
| append-log | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,628,819 | 62,543,593 | 626.29 | 625.44 |
| append-log | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,403,944 | 31,318,718 | 628.07 | 626.36 |
| append-log | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,628,812 | 62,543,586 | 626.29 | 625.44 |
| append-log | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,403,748 | 31,318,636 | 628.06 | 626.36 |
| append-log | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,628,616 | 62,543,504 | 626.29 | 625.44 |
| append-log | stable | 100,000 | iter_from_end | 1 / call | 1 | 176,810 | 91,584 | 176,810 | 91,584 |
| append-log | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 277,138 | 191,912 | 8,660.56 | 5,997.25 |
| append-log | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,728,052 | 61,642,826 | 617.28 | 616.43 |
| append-log | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 196,141 | 110,915 | 6,129.41 | 3,466.09 |
| append-log | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 264,100 | 178,874 | 8,253.12 | 5,589.81 |
| append-log | stable | 100,000 | iter_remaining | 1 / call | 1 | 258,186 | 172,960 | 258,186 | 172,960 |
| append-log | stable | 100,000 | iter_size_hint | 1 / call | 1 | 257,901 | 172,675 | 257,901 | 172,675 |
| append-log | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,628,806 | 60,543,580 | 606.29 | 605.44 |
| append-log | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 276,557 | 191,331 | 8,642.41 | 5,979.09 |
| append-log | stable | 100,000 | len | 1 / call | 1 | 96,163 | 10,937 | 96,163 | 10,937 |
| append-log | stable | 100,000 | next_position | 1 / call | 1 | 96,152 | 10,926 | 96,152 | 10,926 |
| append-log | stable | 100,000 | populate | 100,000 / entry | 196 | 565,536,695 | 548,731,677 | 5,655.37 | 5,487.32 |
| append-log | stable | 100,000 | prune_before_budget256 | 256 / entry | 1 | 505,925 | 420,077 | 1,976.27 | 1,640.93 |
| append-log | stable | 100,000 | prune_before_budget32 | 32 / entry | 1 | 431,144 | 345,296 | 13,473.25 | 10,790.50 |
| append-log | stable | 100,000 | prune_before_noop | 1 / call | 1 | 96,342 | 10,494 | 96,342 | 10,494 |
| append-log | stable | 100,000 | prune_before_single | 1 / entry | 1 | 339,432 | 253,584 | 339,432 | 253,584 |
| append-log | stable | 100,000 | read_page_end | 1 / call | 1 | 95,753 | 10,527 | 95,753 | 10,527 |
| append-log | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 263,753 | 178,527 | 8,242.28 | 5,578.97 |
| append-log | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,222 | 94,110 | 22,402.75 | 11,763.75 |
| blob | retained | 100 | append_byte | 1 / byte | 1 | 182,529 | 97,130 | 182,529 | 97,130 |
| blob | retained | 100 | append_chunk16000 | 16,000 / byte | 1 | 391,853 | 306,189 | 24.49 | 19.14 |
| blob | retained | 100 | append_empty | 1 / call | 1 | 93,485 | 8,449 | 93,485 | 8,449 |
| blob | retained | 100 | builder_stats | 1 / call | 1 | 94,855 | 10,040 | 94,855 | 10,040 |
| blob | retained | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 119,248 | 34,060 | 1,192.48 | 340.60 |
| blob | retained | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 107,344 | 22,156 | 1,073.44 | 221.56 |
| blob | retained | 100 | cursor_prefix64 | 64 / byte | 1 | 103,340 | 18,152 | 1,614.69 | 283.62 |
| blob | retained | 100 | cursor_seek_eof | 1 / call | 1 | 96,406 | 11,591 | 96,406 | 11,591 |
| blob | retained | 100 | cursor_seek_middle128 | 50 / byte | 1 | 104,079 | 18,880 | 2,081.58 | 377.60 |
| blob | retained | 100 | cursor_seek_past_eof | 1 / call | 1 | 95,226 | 10,411 | 95,226 | 10,411 |
| blob | retained | 100 | finish | 1 / call | 1 | 174,909 | 89,873 | 174,909 | 89,873 |
| blob | retained | 100 | finish_idempotent | 1 / call | 1 | 93,449 | 8,413 | 93,449 | 8,413 |
| blob | retained | 100 | is_empty | 1 / call | 1 | 95,130 | 10,315 | 95,130 | 10,315 |
| blob | retained | 100 | len | 1 / call | 1 | 95,138 | 10,323 | 95,138 | 10,323 |
| blob | retained | 100 | populate | 100 / byte | 1 | 381,588 | 296,079 | 3,815.88 | 2,960.79 |
| blob | retained | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 102,851 | 17,663 | 6,428.19 | 1,103.94 |
| blob | retained | 100 | read_range_eof | 1 / call | 1 | 95,535 | 10,720 | 95,535 | 10,720 |
| blob | retained | 100 | read_range_first64 | 64 / byte | 1 | 103,291 | 18,103 | 1,613.92 | 282.86 |
| blob | retained | 100 | read_range_full | 100 / byte | 1 | 103,747 | 18,559 | 1,037.47 | 185.59 |
| blob | retained | 100 | read_range_middle128 | 50 / byte | 1 | 103,229 | 18,041 | 2,064.58 | 360.82 |
| blob | retained | 100 | read_range_past_eof | 1 / call | 1 | 96,204 | 11,389 | 96,204 | 11,389 |
| blob | retained | 100 | stats | 1 / call | 1 | 95,063 | 10,248 | 95,063 | 10,248 |
| blob | retained | 10,000 | append_byte | 1 / byte | 1 | 343,008 | 257,361 | 343,008 | 257,361 |
| blob | retained | 10,000 | append_chunk16000 | 16,000 / byte | 1 | 391,836 | 306,189 | 24.49 | 19.14 |
| blob | retained | 10,000 | append_empty | 1 / call | 1 | 93,981 | 8,691 | 93,981 | 8,691 |
| blob | retained | 10,000 | builder_stats | 1 / call | 1 | 95,351 | 10,282 | 95,351 | 10,282 |
| blob | retained | 10,000 | cursor_full_chunk16000 | 10,000 / byte | 1 | 298,191 | 213,003 | 29.82 | 21.30 |
| blob | retained | 10,000 | cursor_full_chunk4096 | 10,000 / byte | 1 | 295,515 | 210,327 | 29.55 | 21.03 |
| blob | retained | 10,000 | cursor_prefix64 | 64 / byte | 1 | 103,329 | 18,141 | 1,614.52 | 283.45 |
| blob | retained | 10,000 | cursor_seek_eof | 1 / call | 1 | 96,406 | 11,591 | 96,406 | 11,591 |
| blob | retained | 10,000 | cursor_seek_middle128 | 128 / byte | 1 | 104,818 | 19,630 | 818.89 | 153.36 |
| blob | retained | 10,000 | cursor_seek_past_eof | 1 / call | 1 | 95,226 | 10,411 | 95,226 | 10,411 |
| blob | retained | 10,000 | finish | 1 / call | 1 | 175,405 | 90,115 | 175,405 | 90,115 |
| blob | retained | 10,000 | finish_idempotent | 1 / call | 1 | 93,449 | 8,413 | 93,449 | 8,413 |
| blob | retained | 10,000 | is_empty | 1 / call | 1 | 95,130 | 10,315 | 95,130 | 10,315 |
| blob | retained | 10,000 | len | 1 / call | 1 | 95,138 | 10,323 | 95,138 | 10,323 |
| blob | retained | 10,000 | populate | 10,000 / byte | 1 | 391,622 | 305,848 | 39.16 | 30.58 |
| blob | retained | 10,000 | read_range_chunk_boundary128 | 16 / byte | 1 | 182,840 | 97,652 | 11,427.50 | 6,103.25 |
| blob | retained | 10,000 | read_range_eof | 1 / call | 1 | 95,535 | 10,720 | 95,535 | 10,720 |
| blob | retained | 10,000 | read_range_first64 | 64 / byte | 1 | 103,280 | 18,092 | 1,613.75 | 282.69 |
| blob | retained | 10,000 | read_range_full | 10,000 / byte | 1 | 297,358 | 212,052 | 29.74 | 21.21 |
| blob | retained | 10,000 | read_range_middle128 | 128 / byte | 1 | 104,016 | 18,828 | 812.62 | 147.09 |
| blob | retained | 10,000 | read_range_past_eof | 1 / call | 1 | 96,195 | 11,380 | 96,195 | 11,380 |
| blob | retained | 10,000 | stats | 1 / call | 1 | 95,063 | 10,248 | 95,063 | 10,248 |
| blob | retained | 100,000 | append_byte | 1 / byte | 1 | 343,044 | 257,381 | 343,044 | 257,381 |
| blob | retained | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 391,872 | 306,209 | 24.49 | 19.14 |
| blob | retained | 100,000 | append_empty | 1 / call | 1 | 93,981 | 8,691 | 93,981 | 8,691 |
| blob | retained | 100,000 | builder_stats | 1 / call | 1 | 95,351 | 10,282 | 95,351 | 10,282 |
| blob | retained | 100,000 | cursor_full_chunk16000 | 100,000 / byte | 1 | 1,334,601 | 1,249,158 | 13.35 | 12.49 |
| blob | retained | 100,000 | cursor_full_chunk4096 | 100,000 / byte | 1 | 1,466,325 | 1,380,882 | 14.66 | 13.81 |
| blob | retained | 100,000 | cursor_prefix64 | 64 / byte | 1 | 103,818 | 18,375 | 1,622.16 | 287.11 |
| blob | retained | 100,000 | cursor_seek_eof | 1 / call | 1 | 96,898 | 11,829 | 96,898 | 11,829 |
| blob | retained | 100,000 | cursor_seek_middle128 | 128 / byte | 1 | 185,096 | 99,653 | 1,446.06 | 778.54 |
| blob | retained | 100,000 | cursor_seek_past_eof | 1 / call | 1 | 95,713 | 10,644 | 95,713 | 10,644 |
| blob | retained | 100,000 | finish | 1 / call | 1 | 175,405 | 90,115 | 175,405 | 90,115 |
| blob | retained | 100,000 | finish_idempotent | 1 / call | 1 | 93,945 | 8,655 | 93,945 | 8,655 |
| blob | retained | 100,000 | is_empty | 1 / call | 1 | 95,604 | 10,535 | 95,604 | 10,535 |
| blob | retained | 100,000 | len | 1 / call | 1 | 95,612 | 10,543 | 95,612 | 10,543 |
| blob | retained | 100,000 | populate | 100,000 / byte | 7 | 3,191,465 | 2,591,085 | 31.91 | 25.91 |
| blob | retained | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 190,641 | 105,198 | 1,489.38 | 821.86 |
| blob | retained | 100,000 | read_range_eof | 1 / call | 1 | 96,023 | 10,954 | 96,023 | 10,954 |
| blob | retained | 100,000 | read_range_first64 | 64 / byte | 1 | 103,769 | 18,326 | 1,621.39 | 286.34 |
| blob | retained | 100,000 | read_range_full | 100,000 / byte | 1 | 1,782,604 | 1,697,161 | 17.83 | 16.97 |
| blob | retained | 100,000 | read_range_middle128 | 128 / byte | 1 | 184,519 | 99,076 | 1,441.55 | 774.03 |
| blob | retained | 100,000 | read_range_past_eof | 1 / call | 1 | 96,704 | 11,635 | 96,704 | 11,635 |
| blob | retained | 100,000 | stats | 1 / call | 1 | 95,537 | 10,468 | 95,537 | 10,468 |
| blob | stable | 100 | append_byte | 1 / byte | 1 | 343,002 | 257,381 | 343,002 | 257,381 |
| blob | stable | 100 | append_chunk16000 | 16,000 / byte | 1 | 551,473 | 465,473 | 34.47 | 29.09 |
| blob | stable | 100 | append_empty | 1 / call | 1 | 94,456 | 9,198 | 94,456 | 9,198 |
| blob | stable | 100 | builder_stats | 1 / call | 1 | 95,639 | 10,602 | 95,639 | 10,602 |
| blob | stable | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 199,843 | 114,319 | 1,998.43 | 1,143.19 |
| blob | stable | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 187,939 | 102,415 | 1,879.39 | 1,024.15 |
| blob | stable | 100 | cursor_prefix64 | 64 / byte | 1 | 183,935 | 98,411 | 2,873.98 | 1,537.67 |
| blob | stable | 100 | cursor_seek_eof | 1 / call | 1 | 97,479 | 12,328 | 97,479 | 12,328 |
| blob | stable | 100 | cursor_seek_middle128 | 50 / byte | 1 | 184,674 | 99,139 | 3,693.48 | 1,982.78 |
| blob | stable | 100 | cursor_seek_past_eof | 1 / call | 1 | 96,299 | 11,148 | 96,299 | 11,148 |
| blob | stable | 100 | finish | 1 / call | 1 | 175,880 | 90,622 | 175,880 | 90,622 |
| blob | stable | 100 | finish_idempotent | 1 / call | 1 | 94,645 | 9,273 | 94,645 | 9,273 |
| blob | stable | 100 | is_empty | 1 / call | 1 | 96,203 | 11,052 | 96,203 | 11,052 |
| blob | stable | 100 | len | 1 / call | 1 | 96,211 | 11,060 | 96,211 | 11,060 |
| blob | stable | 100 | populate | 100 / byte | 1 | 375,340 | 289,495 | 3,753.40 | 2,894.95 |
| blob | stable | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 183,215 | 97,697 | 11,450.94 | 6,106.06 |
| blob | stable | 100 | read_range_eof | 1 / call | 1 | 96,608 | 11,457 | 96,608 | 11,457 |
| blob | stable | 100 | read_range_first64 | 64 / byte | 1 | 183,886 | 98,362 | 2,873.22 | 1,536.91 |
| blob | stable | 100 | read_range_full | 100 / byte | 1 | 184,336 | 98,704 | 1,843.36 | 987.04 |
| blob | stable | 100 | read_range_middle128 | 50 / byte | 1 | 183,593 | 98,075 | 3,671.86 | 1,961.50 |
| blob | stable | 100 | read_range_past_eof | 1 / call | 1 | 97,277 | 12,126 | 97,277 | 12,126 |
| blob | stable | 100 | stats | 1 / call | 1 | 96,136 | 10,985 | 96,136 | 10,985 |
| blob | stable | 10,000 | append_byte | 1 / byte | 1 | 343,706 | 257,723 | 343,706 | 257,723 |
| blob | stable | 10,000 | append_chunk16000 | 16,000 / byte | 1 | 551,456 | 465,473 | 34.47 | 29.09 |
| blob | stable | 10,000 | append_empty | 1 / call | 1 | 95,177 | 9,551 | 95,177 | 9,551 |
| blob | stable | 10,000 | builder_stats | 1 / call | 1 | 96,360 | 10,955 | 96,360 | 10,955 |
| blob | stable | 10,000 | cursor_full_chunk16000 | 10,000 / byte | 1 | 298,786 | 213,262 | 29.88 | 21.33 |
| blob | stable | 10,000 | cursor_full_chunk4096 | 10,000 / byte | 1 | 295,636 | 210,112 | 29.56 | 21.01 |
| blob | stable | 10,000 | cursor_prefix64 | 64 / byte | 1 | 183,924 | 98,400 | 2,873.81 | 1,537.50 |
| blob | stable | 10,000 | cursor_seek_eof | 1 / call | 1 | 97,479 | 12,328 | 97,479 | 12,328 |
| blob | stable | 10,000 | cursor_seek_middle128 | 128 / byte | 1 | 185,413 | 99,889 | 1,448.54 | 780.38 |
| blob | stable | 10,000 | cursor_seek_past_eof | 1 / call | 1 | 96,299 | 11,148 | 96,299 | 11,148 |
| blob | stable | 10,000 | finish | 1 / call | 1 | 176,601 | 90,975 | 176,601 | 90,975 |
| blob | stable | 10,000 | finish_idempotent | 1 / call | 1 | 94,645 | 9,273 | 94,645 | 9,273 |
| blob | stable | 10,000 | is_empty | 1 / call | 1 | 96,203 | 11,052 | 96,203 | 11,052 |
| blob | stable | 10,000 | len | 1 / call | 1 | 96,211 | 11,060 | 96,211 | 11,060 |
| blob | stable | 10,000 | populate | 10,000 / byte | 1 | 385,374 | 299,264 | 38.54 | 29.93 |
| blob | stable | 10,000 | read_range_chunk_boundary128 | 16 / byte | 1 | 183,204 | 97,686 | 11,450.25 | 6,105.38 |
| blob | stable | 10,000 | read_range_eof | 1 / call | 1 | 96,608 | 11,457 | 96,608 | 11,457 |
| blob | stable | 10,000 | read_range_first64 | 64 / byte | 1 | 183,875 | 98,351 | 2,873.05 | 1,536.73 |
| blob | stable | 10,000 | read_range_full | 10,000 / byte | 1 | 297,953 | 212,311 | 29.80 | 21.23 |
| blob | stable | 10,000 | read_range_middle128 | 128 / byte | 1 | 184,380 | 98,862 | 1,440.47 | 772.36 |
| blob | stable | 10,000 | read_range_past_eof | 1 / call | 1 | 97,268 | 12,117 | 97,268 | 12,117 |
| blob | stable | 10,000 | stats | 1 / call | 1 | 96,136 | 10,985 | 96,136 | 10,985 |
| blob | stable | 100,000 | append_byte | 1 / byte | 1 | 423,742 | 337,743 | 423,742 | 337,743 |
| blob | stable | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 714,644 | 628,645 | 44.67 | 39.29 |
| blob | stable | 100,000 | append_empty | 1 / call | 1 | 95,177 | 9,551 | 95,177 | 9,551 |
| blob | stable | 100,000 | builder_stats | 1 / call | 1 | 96,360 | 10,955 | 96,360 | 10,955 |
| blob | stable | 100,000 | cursor_full_chunk16000 | 100,000 / byte | 1 | 1,412,798 | 1,327,032 | 14.13 | 13.27 |
| blob | stable | 100,000 | cursor_full_chunk4096 | 100,000 / byte | 1 | 1,538,834 | 1,453,068 | 15.39 | 14.53 |
| blob | stable | 100,000 | cursor_prefix64 | 64 / byte | 1 | 184,409 | 98,643 | 2,881.39 | 1,541.30 |
| blob | stable | 100,000 | cursor_seek_eof | 1 / call | 1 | 97,742 | 12,442 | 97,742 | 12,442 |
| blob | stable | 100,000 | cursor_seek_middle128 | 128 / byte | 1 | 265,466 | 179,792 | 2,073.95 | 1,404.62 |
| blob | stable | 100,000 | cursor_seek_past_eof | 1 / call | 1 | 96,557 | 11,257 | 96,557 | 11,257 |
| blob | stable | 100,000 | finish | 1 / call | 1 | 176,601 | 90,975 | 176,601 | 90,975 |
| blob | stable | 100,000 | finish_idempotent | 1 / call | 1 | 95,141 | 9,515 | 95,141 | 9,515 |
| blob | stable | 100,000 | is_empty | 1 / call | 1 | 96,572 | 11,281 | 96,572 | 11,281 |
| blob | stable | 100,000 | len | 1 / call | 1 | 96,580 | 11,289 | 96,580 | 11,289 |
| blob | stable | 100,000 | populate | 100,000 / byte | 7 | 3,971,185 | 3,368,362 | 39.71 | 33.68 |
| blob | stable | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 190,865 | 105,086 | 1,491.13 | 820.98 |
| blob | stable | 100,000 | read_range_eof | 1 / call | 1 | 97,086 | 11,700 | 97,086 | 11,700 |
| blob | stable | 100,000 | read_range_first64 | 64 / byte | 1 | 184,354 | 98,594 | 2,880.53 | 1,540.53 |
| blob | stable | 100,000 | read_range_full | 100,000 / byte | 1 | 1,860,801 | 1,775,035 | 18.61 | 17.75 |
| blob | stable | 100,000 | read_range_middle128 | 128 / byte | 1 | 265,142 | 179,363 | 2,071.42 | 1,401.27 |
| blob | stable | 100,000 | read_range_past_eof | 1 / call | 1 | 97,548 | 12,248 | 97,548 | 12,248 |
| blob | stable | 100,000 | stats | 1 / call | 1 | 96,505 | 11,214 | 96,505 | 11,214 |
| bloom-filter | retained | 100 | capacity | 1 / calls | 1 | 95,052 | 10,162 | 95,052 | 10,162 |
| bloom-filter | retained | 100 | clear | 1 / calls | 1 | 175,511 | 90,133 | 175,511 | 90,133 |
| bloom-filter | retained | 100 | contains_hit_batch32 | 32 / queries | 1 | 183,600 | 98,357 | 5,737.50 | 3,073.66 |
| bloom-filter | retained | 100 | contains_hit_single | 1 / queries | 1 | 98,936 | 13,662 | 98,936 | 13,662 |
| bloom-filter | retained | 100 | contains_miss_batch32 | 32 / absent queries | 1 | 171,060 | 85,817 | 5,345.62 | 2,681.78 |
| bloom-filter | retained | 100 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 9,552,320 | 9,466,803 | 2,332.11 | 2,311.23 |
| bloom-filter | retained | 100 | contains_miss_single | 1 / absent queries | 1 | 98,552 | 13,278 | 98,552 | 13,278 |
| bloom-filter | retained | 100 | extend_duplicates32 | 32 / insertions | 1 | 175,288 | 89,671 | 5,477.75 | 2,802.22 |
| bloom-filter | retained | 100 | extend_new32 | 32 / insertions | 1 | 316,824 | 231,207 | 9,900.75 | 7,225.22 |
| bloom-filter | retained | 100 | info | 1 / calls | 1 | 95,100 | 10,210 | 95,100 | 10,210 |
| bloom-filter | retained | 100 | insert_after_clear | 1 / insertions | 1 | 180,080 | 94,329 | 180,080 | 94,329 |
| bloom-filter | retained | 100 | insert_duplicate_single | 1 / insertions | 1 | 98,156 | 12,394 | 98,156 | 12,394 |
| bloom-filter | retained | 100 | insert_new_single | 1 / insertions | 1 | 180,079 | 94,317 | 180,079 | 94,317 |
| bloom-filter | retained | 100 | is_empty_cleared | 1 / calls | 1 | 95,167 | 10,277 | 95,167 | 10,277 |
| bloom-filter | retained | 100 | is_empty_populated | 1 / calls | 1 | 95,047 | 10,157 | 95,047 | 10,157 |
| bloom-filter | retained | 100 | new_empty | 1 / calls | 1 | 256,780 | 169,517 | 256,780 | 169,517 |
| bloom-filter | retained | 100 | populate | 100 / insertion | 1 | 657,954 | 572,223 | 6,579.54 | 5,722.23 |
| bloom-filter | retained | 100 | with_config | 1 / calls | 1 | 256,877 | 169,614 | 256,877 | 169,614 |
| bloom-filter | retained | 10,000 | capacity | 1 / calls | 1 | 95,172 | 10,282 | 95,172 | 10,282 |
| bloom-filter | retained | 10,000 | clear | 1 / calls | 1 | 175,511 | 90,133 | 175,511 | 90,133 |
| bloom-filter | retained | 10,000 | contains_hit_batch32 | 32 / queries | 1 | 183,757 | 98,628 | 5,742.41 | 3,082.12 |
| bloom-filter | retained | 10,000 | contains_hit_single | 1 / queries | 1 | 98,936 | 13,662 | 98,936 | 13,662 |
| bloom-filter | retained | 10,000 | contains_miss_batch32 | 32 / absent queries | 1 | 171,343 | 86,214 | 5,354.47 | 2,694.19 |
| bloom-filter | retained | 10,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 9,636,682 | 9,551,165 | 2,352.71 | 2,331.83 |
| bloom-filter | retained | 10,000 | contains_miss_single | 1 / absent queries | 1 | 98,489 | 13,215 | 98,489 | 13,215 |
| bloom-filter | retained | 10,000 | extend_duplicates32 | 32 / insertions | 1 | 175,492 | 89,730 | 5,484.12 | 2,804.06 |
| bloom-filter | retained | 10,000 | extend_new32 | 32 / insertions | 1 | 317,028 | 231,266 | 9,907.12 | 7,227.06 |
| bloom-filter | retained | 10,000 | info | 1 / calls | 1 | 95,100 | 10,210 | 95,100 | 10,210 |
| bloom-filter | retained | 10,000 | insert_after_clear | 1 / insertions | 1 | 180,089 | 94,338 | 180,089 | 94,338 |
| bloom-filter | retained | 10,000 | insert_duplicate_single | 1 / insertions | 1 | 98,156 | 12,394 | 98,156 | 12,394 |
| bloom-filter | retained | 10,000 | insert_new_single | 1 / insertions | 1 | 180,079 | 94,317 | 180,079 | 94,317 |
| bloom-filter | retained | 10,000 | is_empty_cleared | 1 / calls | 1 | 95,158 | 10,268 | 95,158 | 10,268 |
| bloom-filter | retained | 10,000 | is_empty_populated | 1 / calls | 1 | 95,167 | 10,277 | 95,167 | 10,277 |
| bloom-filter | retained | 10,000 | new_empty | 1 / calls | 1 | 416,780 | 329,517 | 416,780 | 329,517 |
| bloom-filter | retained | 10,000 | populate | 10,000 / insertion | 20 | 51,521,583 | 49,806,897 | 5,152.16 | 4,980.69 |
| bloom-filter | retained | 10,000 | with_config | 1 / calls | 1 | 416,877 | 329,614 | 416,877 | 329,614 |
| bloom-filter | retained | 100,000 | capacity | 1 / calls | 1 | 95,172 | 10,282 | 95,172 | 10,282 |
| bloom-filter | retained | 100,000 | clear | 1 / calls | 1 | 175,511 | 90,133 | 175,511 | 90,133 |
| bloom-filter | retained | 100,000 | contains_hit_batch32 | 32 / queries | 1 | 433,773 | 348,644 | 13,555.41 | 10,895.12 |
| bloom-filter | retained | 100,000 | contains_hit_single | 1 / queries | 1 | 179,249 | 93,975 | 179,249 | 93,975 |
| bloom-filter | retained | 100,000 | contains_miss_batch32 | 32 / absent queries | 1 | 421,044 | 335,915 | 13,157.62 | 10,497.34 |
| bloom-filter | retained | 100,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 11,089,002 | 11,003,485 | 2,707.28 | 2,686.40 |
| bloom-filter | retained | 100,000 | contains_miss_single | 1 / absent queries | 1 | 178,802 | 93,528 | 178,802 | 93,528 |
| bloom-filter | retained | 100,000 | extend_duplicates32 | 32 / insertions | 1 | 425,444 | 339,682 | 13,295.12 | 10,615.06 |
| bloom-filter | retained | 100,000 | extend_new32 | 32 / insertions | 1 | 806,980 | 721,218 | 25,218.12 | 22,538.06 |
| bloom-filter | retained | 100,000 | info | 1 / calls | 1 | 95,100 | 10,210 | 95,100 | 10,210 |
| bloom-filter | retained | 100,000 | insert_after_clear | 1 / insertions | 1 | 340,400 | 254,649 | 340,400 | 254,649 |
| bloom-filter | retained | 100,000 | insert_duplicate_single | 1 / insertions | 1 | 178,467 | 92,705 | 178,467 | 92,705 |
| bloom-filter | retained | 100,000 | insert_new_single | 1 / insertions | 1 | 340,390 | 254,628 | 340,390 | 254,628 |
| bloom-filter | retained | 100,000 | is_empty_cleared | 1 / calls | 1 | 95,158 | 10,268 | 95,158 | 10,268 |
| bloom-filter | retained | 100,000 | is_empty_populated | 1 / calls | 1 | 95,167 | 10,277 | 95,167 | 10,277 |
| bloom-filter | retained | 100,000 | new_empty | 1 / calls | 1 | 249,156 | 161,893 | 249,156 | 161,893 |
| bloom-filter | retained | 100,000 | populate | 100,000 / insertion | 196 | 607,429,026 | 590,624,819 | 6,074.29 | 5,906.25 |
| bloom-filter | retained | 100,000 | with_config | 1 / calls | 1 | 249,253 | 161,990 | 249,253 | 161,990 |
| bloom-filter | stable | 100 | capacity | 1 / calls | 1 | 96,141 | 10,915 | 96,141 | 10,915 |
| bloom-filter | stable | 100 | clear | 1 / calls | 1 | 176,787 | 91,073 | 176,787 | 91,073 |
| bloom-filter | stable | 100 | contains_hit_batch32 | 32 / queries | 1 | 260,047 | 174,468 | 8,126.47 | 5,452.12 |
| bloom-filter | stable | 100 | contains_hit_single | 1 / queries | 1 | 179,775 | 94,165 | 179,775 | 94,165 |
| bloom-filter | stable | 100 | contains_miss_batch32 | 32 / absent queries | 1 | 247,507 | 161,928 | 7,734.59 | 5,060.25 |
| bloom-filter | stable | 100 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 8,933,402 | 8,847,549 | 2,181.01 | 2,160.05 |
| bloom-filter | stable | 100 | contains_miss_single | 1 / absent queries | 1 | 179,391 | 93,781 | 179,391 | 93,781 |
| bloom-filter | stable | 100 | extend_duplicates32 | 32 / insertions | 1 | 251,052 | 165,099 | 7,845.38 | 5,159.34 |
| bloom-filter | stable | 100 | extend_new32 | 32 / insertions | 1 | 469,612 | 383,659 | 14,675.38 | 11,989.34 |
| bloom-filter | stable | 100 | info | 1 / calls | 1 | 96,189 | 10,963 | 96,189 | 10,963 |
| bloom-filter | stable | 100 | insert_after_clear | 1 / insertions | 1 | 341,013 | 254,926 | 341,013 | 254,926 |
| bloom-filter | stable | 100 | insert_duplicate_single | 1 / insertions | 1 | 179,182 | 93,084 | 179,182 | 93,084 |
| bloom-filter | stable | 100 | insert_new_single | 1 / insertions | 1 | 341,012 | 254,914 | 341,012 | 254,914 |
| bloom-filter | stable | 100 | is_empty_cleared | 1 / calls | 1 | 96,256 | 11,030 | 96,256 | 11,030 |
| bloom-filter | stable | 100 | is_empty_populated | 1 / calls | 1 | 96,136 | 10,910 | 96,136 | 10,910 |
| bloom-filter | stable | 100 | new_empty | 1 / calls | 1 | 407,383 | 319,784 | 407,383 | 319,784 |
| bloom-filter | stable | 100 | populate | 100 / insertion | 1 | 792,133 | 706,066 | 7,921.33 | 7,060.66 |
| bloom-filter | stable | 100 | with_config | 1 / calls | 1 | 407,480 | 319,881 | 407,480 | 319,881 |
| bloom-filter | stable | 10,000 | capacity | 1 / calls | 1 | 96,261 | 11,035 | 96,261 | 11,035 |
| bloom-filter | stable | 10,000 | clear | 1 / calls | 1 | 176,787 | 91,073 | 176,787 | 91,073 |
| bloom-filter | stable | 10,000 | contains_hit_batch32 | 32 / queries | 1 | 259,783 | 174,318 | 8,118.22 | 5,447.44 |
| bloom-filter | stable | 10,000 | contains_hit_single | 1 / queries | 1 | 179,775 | 94,165 | 179,775 | 94,165 |
| bloom-filter | stable | 10,000 | contains_miss_batch32 | 32 / absent queries | 1 | 247,369 | 161,904 | 7,730.28 | 5,059.50 |
| bloom-filter | stable | 10,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 8,936,942 | 8,851,089 | 2,181.87 | 2,160.91 |
| bloom-filter | stable | 10,000 | contains_miss_single | 1 / absent queries | 1 | 179,328 | 93,718 | 179,328 | 93,718 |
| bloom-filter | stable | 10,000 | extend_duplicates32 | 32 / insertions | 1 | 251,103 | 165,119 | 7,846.97 | 5,159.97 |
| bloom-filter | stable | 10,000 | extend_new32 | 32 / insertions | 1 | 469,663 | 383,679 | 14,676.97 | 11,989.97 |
| bloom-filter | stable | 10,000 | info | 1 / calls | 1 | 96,189 | 10,963 | 96,189 | 10,963 |
| bloom-filter | stable | 10,000 | insert_after_clear | 1 / insertions | 1 | 340,793 | 254,811 | 340,793 | 254,811 |
| bloom-filter | stable | 10,000 | insert_duplicate_single | 1 / insertions | 1 | 179,182 | 93,084 | 179,182 | 93,084 |
| bloom-filter | stable | 10,000 | insert_new_single | 1 / insertions | 1 | 341,012 | 254,914 | 341,012 | 254,914 |
| bloom-filter | stable | 10,000 | is_empty_cleared | 1 / calls | 1 | 96,018 | 10,897 | 96,018 | 10,897 |
| bloom-filter | stable | 10,000 | is_empty_populated | 1 / calls | 1 | 96,256 | 11,030 | 96,256 | 11,030 |
| bloom-filter | stable | 10,000 | new_empty | 1 / calls | 1 | 407,387 | 319,788 | 407,387 | 319,788 |
| bloom-filter | stable | 10,000 | populate | 10,000 / insertion | 20 | 48,880,161 | 47,158,404 | 4,888.02 | 4,715.84 |
| bloom-filter | stable | 10,000 | with_config | 1 / calls | 1 | 407,484 | 319,885 | 407,484 | 319,885 |
| bloom-filter | stable | 100,000 | capacity | 1 / calls | 1 | 96,261 | 11,035 | 96,261 | 11,035 |
| bloom-filter | stable | 100,000 | clear | 1 / calls | 1 | 176,787 | 91,073 | 176,787 | 91,073 |
| bloom-filter | stable | 100,000 | contains_hit_batch32 | 32 / queries | 1 | 426,983 | 341,518 | 13,343.22 | 10,672.44 |
| bloom-filter | stable | 100,000 | contains_hit_single | 1 / queries | 1 | 180,000 | 94,390 | 180,000 | 94,390 |
| bloom-filter | stable | 100,000 | contains_miss_batch32 | 32 / absent queries | 1 | 494,254 | 408,789 | 15,445.44 | 12,774.66 |
| bloom-filter | stable | 100,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 10,108,814 | 10,022,961 | 2,467.97 | 2,447.01 |
| bloom-filter | stable | 100,000 | contains_miss_single | 1 / absent queries | 1 | 179,553 | 93,943 | 179,553 | 93,943 |
| bloom-filter | stable | 100,000 | extend_duplicates32 | 32 / insertions | 1 | 418,239 | 332,255 | 13,069.97 | 10,382.97 |
| bloom-filter | stable | 100,000 | extend_new32 | 32 / insertions | 1 | 956,799 | 870,815 | 29,899.97 | 27,212.97 |
| bloom-filter | stable | 100,000 | info | 1 / calls | 1 | 96,189 | 10,963 | 96,189 | 10,963 |
| bloom-filter | stable | 100,000 | insert_after_clear | 1 / insertions | 1 | 421,016 | 335,034 | 421,016 | 335,034 |
| bloom-filter | stable | 100,000 | insert_duplicate_single | 1 / insertions | 1 | 179,405 | 93,307 | 179,405 | 93,307 |
| bloom-filter | stable | 100,000 | insert_new_single | 1 / insertions | 1 | 421,235 | 335,137 | 421,235 | 335,137 |
| bloom-filter | stable | 100,000 | is_empty_cleared | 1 / calls | 1 | 96,018 | 10,897 | 96,018 | 10,897 |
| bloom-filter | stable | 100,000 | is_empty_populated | 1 / calls | 1 | 96,256 | 11,030 | 96,256 | 11,030 |
| bloom-filter | stable | 100,000 | new_empty | 1 / calls | 1 | 407,387 | 319,788 | 407,387 | 319,788 |
| bloom-filter | stable | 100,000 | populate | 100,000 / insertion | 196 | 603,558,937 | 586,685,014 | 6,035.59 | 5,866.85 |
| bloom-filter | stable | 100,000 | with_config | 1 / calls | 1 | 407,484 | 319,885 | 407,484 | 319,885 |
| cell | retained | 100 | edit_each_byte | 100 / byte | 1 | 184,130 | 98,329 | 1,841.30 | 983.29 |
| cell | retained | 100 | get | 100 / byte | 1 | 99,596 | 14,336 | 995.96 | 143.36 |
| cell | retained | 100 | populate | 1 / set | 1 | 186,409 | 100,900 | 186,409 | 100,900 |
| cell | retained | 100 | replace_grow | 1 / call | 1 | 201,472 | 115,681 | 201,472 | 115,681 |
| cell | retained | 100 | replace_same_size | 1 / call | 1 | 184,457 | 98,666 | 184,457 | 98,666 |
| cell | retained | 100 | set_empty | 1 / call | 1 | 181,525 | 96,087 | 181,525 | 96,087 |
| cell | retained | 100 | set_grow | 1 / call | 1 | 197,767 | 111,976 | 197,767 | 111,976 |
| cell | retained | 100 | set_same_size | 1 / call | 1 | 180,627 | 94,849 | 180,627 | 94,849 |
| cell | retained | 100 | set_shrink | 1 / call | 1 | 181,257 | 95,456 | 181,257 | 95,456 |
| cell | retained | 10,000 | edit_each_byte | 10,000 / byte | 1 | 474,442 | 388,641 | 47.44 | 38.86 |
| cell | retained | 10,000 | get | 10,000 / byte | 1 | 278,230 | 192,970 | 27.82 | 19.30 |
| cell | retained | 10,000 | populate | 1 / set | 1 | 373,455 | 287,946 | 373,455 | 287,946 |
| cell | retained | 10,000 | replace_grow | 1 / call | 1 | 473,640 | 387,574 | 473,640 | 387,574 |
| cell | retained | 10,000 | replace_same_size | 1 / call | 1 | 472,716 | 386,650 | 472,716 | 386,650 |
| cell | retained | 10,000 | set_empty | 1 / call | 1 | 181,525 | 96,087 | 181,525 | 96,087 |
| cell | retained | 10,000 | set_grow | 1 / call | 1 | 370,942 | 284,876 | 370,942 | 284,876 |
| cell | retained | 10,000 | set_same_size | 1 / call | 1 | 370,018 | 283,952 | 370,018 | 283,952 |
| cell | retained | 10,000 | set_shrink | 1 / call | 1 | 195,750 | 109,684 | 195,750 | 109,684 |
| cell | retained | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,306,942 | 2,221,141 | 23.07 | 22.21 |
| cell | retained | 100,000 | get | 100,000 / byte | 1 | 1,418,230 | 1,332,970 | 14.18 | 13.33 |
| cell | retained | 100,000 | populate | 1 / set | 1 | 1,222,685 | 1,137,176 | 1,222,685 | 1,137,176 |
| cell | retained | 100,000 | replace_grow | 1 / call | 1 | 2,603,640 | 2,517,574 | 2,603,640 | 2,517,574 |
| cell | retained | 100,000 | replace_same_size | 1 / call | 1 | 2,602,716 | 2,516,650 | 2,602,716 | 2,516,650 |
| cell | retained | 100,000 | set_empty | 1 / call | 1 | 341,525 | 256,087 | 341,525 | 256,087 |
| cell | retained | 100,000 | set_grow | 1 / call | 1 | 1,280,942 | 1,194,876 | 1,280,942 | 1,194,876 |
| cell | retained | 100,000 | set_same_size | 1 / call | 1 | 1,280,018 | 1,193,952 | 1,280,018 | 1,193,952 |
| cell | retained | 100,000 | set_shrink | 1 / call | 1 | 970,750 | 884,684 | 970,750 | 884,684 |
| cell | stable | 100 | edit_each_byte | 100 / byte | 1 | 346,134 | 259,997 | 3,461.34 | 2,599.97 |
| cell | stable | 100 | get | 100 / byte | 1 | 181,475 | 95,879 | 1,814.75 | 958.79 |
| cell | stable | 100 | populate | 1 / set | 1 | 348,165 | 262,320 | 348,165 | 262,320 |
| cell | stable | 100 | replace_grow | 1 / call | 1 | 364,503 | 278,376 | 364,503 | 278,376 |
| cell | stable | 100 | replace_same_size | 1 / call | 1 | 347,115 | 260,988 | 347,115 | 260,988 |
| cell | stable | 100 | set_empty | 1 / call | 1 | 344,414 | 258,640 | 344,414 | 258,640 |
| cell | stable | 100 | set_grow | 1 / call | 1 | 359,133 | 273,006 | 359,133 | 273,006 |
| cell | stable | 100 | set_same_size | 1 / call | 1 | 341,388 | 255,274 | 341,388 | 255,274 |
| cell | stable | 100 | set_shrink | 1 / call | 1 | 342,239 | 256,115 | 342,239 | 256,115 |
| cell | stable | 10,000 | edit_each_byte | 10,000 / byte | 1 | 656,733 | 570,582 | 65.67 | 57.06 |
| cell | stable | 10,000 | get | 10,000 / byte | 1 | 380,424 | 294,814 | 38.04 | 29.48 |
| cell | stable | 10,000 | populate | 1 / set | 1 | 533,137 | 447,292 | 533,137 | 447,292 |
| cell | stable | 10,000 | replace_grow | 1 / call | 1 | 815,419 | 729,163 | 815,419 | 729,163 |
| cell | stable | 10,000 | replace_same_size | 1 / call | 1 | 814,495 | 728,239 | 814,495 | 728,239 |
| cell | stable | 10,000 | set_empty | 1 / call | 1 | 342,114 | 256,340 | 342,114 | 256,340 |
| cell | stable | 10,000 | set_grow | 1 / call | 1 | 531,703 | 445,415 | 531,703 | 445,415 |
| cell | stable | 10,000 | set_same_size | 1 / call | 1 | 530,779 | 444,491 | 530,779 | 444,491 |
| cell | stable | 10,000 | set_shrink | 1 / call | 1 | 356,511 | 270,223 | 356,511 | 270,223 |
| cell | stable | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,829,233 | 2,743,082 | 28.29 | 27.43 |
| cell | stable | 100,000 | get | 100,000 / byte | 1 | 1,940,424 | 1,854,814 | 19.40 | 18.55 |
| cell | stable | 100,000 | populate | 1 / set | 1 | 1,380,375 | 1,294,530 | 1,380,375 | 1,294,530 |
| cell | stable | 100,000 | replace_grow | 1 / call | 1 | 2,965,419 | 2,879,163 | 2,965,419 | 2,879,163 |
| cell | stable | 100,000 | replace_same_size | 1 / call | 1 | 2,964,495 | 2,878,239 | 2,964,495 | 2,878,239 |
| cell | stable | 100,000 | set_empty | 1 / call | 1 | 502,114 | 416,340 | 502,114 | 416,340 |
| cell | stable | 100,000 | set_grow | 1 / call | 1 | 1,281,703 | 1,195,415 | 1,281,703 | 1,195,415 |
| cell | stable | 100,000 | set_same_size | 1 / call | 1 | 1,280,779 | 1,194,491 | 1,280,779 | 1,194,491 |
| cell | stable | 100,000 | set_shrink | 1 / call | 1 | 971,511 | 885,223 | 971,511 | 885,223 |
| deque | retained | 100 | back | 1 / entry | 1 | 96,453 | 11,563 | 96,453 | 11,563 |
| deque | retained | 100 | front | 1 / entry | 1 | 96,427 | 11,537 | 96,427 | 11,537 |
| deque | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 170,669 | 85,779 | 5,333.41 | 2,680.59 |
| deque | retained | 100 | get_hit_single | 1 / entry | 1 | 97,073 | 12,183 | 97,073 | 12,183 |
| deque | retained | 100 | get_miss_single | 1 / entry | 1 | 95,361 | 10,471 | 95,361 | 10,471 |
| deque | retained | 100 | is_empty | 1 / call | 1 | 95,027 | 10,137 | 95,027 | 10,137 |
| deque | retained | 100 | iter_all_false | 51 / entry | 1 | 123,118 | 38,228 | 2,414.08 | 749.57 |
| deque | retained | 100 | iter_all_true | 100 / entry | 1 | 148,096 | 63,206 | 1,480.96 | 632.06 |
| deque | retained | 100 | iter_any_hit | 51 / entry | 1 | 123,111 | 38,221 | 2,413.94 | 749.43 |
| deque | retained | 100 | iter_any_miss | 100 / entry | 1 | 148,089 | 63,199 | 1,480.89 | 631.99 |
| deque | retained | 100 | iter_find_middle | 51 / entry | 1 | 123,140 | 38,250 | 2,414.51 | 750 |
| deque | retained | 100 | iter_find_miss | 100 / entry | 1 | 148,118 | 63,228 | 1,481.18 | 632.28 |
| deque | retained | 100 | iter_from_end | 1 / call | 1 | 95,985 | 11,095 | 95,985 | 11,095 |
| deque | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 112,677 | 27,787 | 3,521.16 | 868.34 |
| deque | retained | 100 | iter_full | 100 / entry | 1 | 146,461 | 61,571 | 1,464.61 | 615.71 |
| deque | retained | 100 | iter_prefix32 | 32 / entry | 1 | 112,170 | 27,280 | 3,505.31 | 852.50 |
| deque | retained | 100 | iter_read_page32 | 32 / entry | 1 | 102,119 | 17,229 | 3,191.22 | 538.41 |
| deque | retained | 100 | iter_remaining | 1 / call | 1 | 96,878 | 11,988 | 96,878 | 11,988 |
| deque | retained | 100 | iter_size_hint | 1 / call | 1 | 96,593 | 11,703 | 96,593 | 11,703 |
| deque | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 146,083 | 61,193 | 1,460.83 | 611.93 |
| deque | retained | 100 | iter_try_next32 | 32 / entry | 1 | 112,078 | 27,188 | 3,502.44 | 849.62 |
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
| deque | retained | 100 | read_page_end | 1 / call | 1 | 96,365 | 11,475 | 96,365 | 11,475 |
| deque | retained | 100 | read_page_middle32 | 32 / entry | 1 | 102,312 | 17,422 | 3,197.25 | 544.44 |
| deque | retained | 100 | read_page_tail32 | 8 / entry | 1 | 98,875 | 13,985 | 12,359.38 | 1,748.12 |
| deque | retained | 100 | truncate_front_budget256 | 100 / entry | 1 | 216,263 | 130,804 | 2,162.63 | 1,308.04 |
| deque | retained | 100 | truncate_front_budget32 | 32 / entry | 1 | 188,255 | 102,796 | 5,882.97 | 3,212.38 |
| deque | retained | 100 | truncate_front_single | 1 / entry | 1 | 178,265 | 92,806 | 178,265 | 92,806 |
| deque | retained | 10,000 | back | 1 / entry | 1 | 176,573 | 91,683 | 176,573 | 91,683 |
| deque | retained | 10,000 | front | 1 / entry | 1 | 96,547 | 11,657 | 96,547 | 11,657 |
| deque | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 346,785 | 261,895 | 10,837.03 | 8,184.22 |
| deque | retained | 10,000 | get_hit_single | 1 / entry | 1 | 177,435 | 92,545 | 177,435 | 92,545 |
| deque | retained | 10,000 | get_miss_single | 1 / entry | 1 | 95,361 | 10,471 | 95,361 | 10,471 |
| deque | retained | 10,000 | is_empty | 1 / call | 1 | 95,147 | 10,257 | 95,147 | 10,257 |
| deque | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 2,747,440 | 2,662,550 | 549.38 | 532.40 |
| deque | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 5,397,158 | 5,312,268 | 539.72 | 531.23 |
| deque | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 2,747,433 | 2,662,543 | 549.38 | 532.40 |
| deque | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 5,397,151 | 5,312,261 | 539.72 | 531.23 |
| deque | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 2,747,462 | 2,662,572 | 549.38 | 532.41 |
| deque | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 5,397,180 | 5,312,290 | 539.72 | 531.23 |
| deque | retained | 10,000 | iter_from_end | 1 / call | 1 | 95,985 | 11,095 | 95,985 | 11,095 |
| deque | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 193,039 | 108,149 | 6,032.47 | 3,379.66 |
| deque | retained | 10,000 | iter_full | 10,000 / entry | 1 | 5,306,423 | 5,221,533 | 530.64 | 522.15 |
| deque | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 112,170 | 27,280 | 3,505.31 | 852.50 |
| deque | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 182,394 | 97,504 | 5,699.81 | 3,047 |
| deque | retained | 10,000 | iter_remaining | 1 / call | 1 | 177,240 | 92,350 | 177,240 | 92,350 |
| deque | retained | 10,000 | iter_size_hint | 1 / call | 1 | 176,955 | 92,065 | 176,955 | 92,065 |
| deque | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 5,197,145 | 5,112,255 | 519.71 | 511.23 |
| deque | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 192,440 | 107,550 | 6,013.75 | 3,360.94 |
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
| deque | retained | 10,000 | read_page_end | 1 / call | 1 | 96,365 | 11,475 | 96,365 | 11,475 |
| deque | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 182,587 | 97,697 | 5,705.84 | 3,053.03 |
| deque | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 178,875 | 93,985 | 22,359.38 | 11,748.12 |
| deque | retained | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 271,232 | 185,773 | 1,059.50 | 725.68 |
| deque | retained | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 191,215 | 105,756 | 5,975.47 | 3,304.88 |
| deque | retained | 10,000 | truncate_front_single | 1 / entry | 1 | 178,265 | 92,806 | 178,265 | 92,806 |
| deque | retained | 100,000 | back | 1 / entry | 1 | 176,573 | 91,683 | 176,573 | 91,683 |
| deque | retained | 100,000 | front | 1 / entry | 1 | 96,547 | 11,657 | 96,547 | 11,657 |
| deque | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,397,645 | 1,312,755 | 43,676.41 | 41,023.59 |
| deque | retained | 100,000 | get_hit_single | 1 / entry | 1 | 257,797 | 172,907 | 257,797 | 172,907 |
| deque | retained | 100,000 | get_miss_single | 1 / entry | 1 | 95,361 | 10,471 | 95,361 | 10,471 |
| deque | retained | 100,000 | is_empty | 1 / call | 1 | 95,147 | 10,257 | 95,147 | 10,257 |
| deque | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,360,566 | 26,275,676 | 527.20 | 525.50 |
| deque | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,702,992 | 52,618,102 | 527.03 | 526.18 |
| deque | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,360,559 | 26,275,669 | 527.20 | 525.50 |
| deque | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,702,985 | 52,618,095 | 527.03 | 526.18 |
| deque | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,360,588 | 26,275,698 | 527.20 | 525.50 |
| deque | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,703,014 | 52,618,124 | 527.03 | 526.18 |
| deque | retained | 100,000 | iter_from_end | 1 / call | 1 | 95,985 | 11,095 | 95,985 | 11,095 |
| deque | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 273,401 | 188,511 | 8,543.78 | 5,890.97 |
| deque | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,802,257 | 51,717,367 | 518.02 | 517.17 |
| deque | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 112,170 | 27,280 | 3,505.31 | 852.50 |
| deque | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 262,315 | 177,425 | 8,197.34 | 5,544.53 |
| deque | retained | 100,000 | iter_remaining | 1 / call | 1 | 257,602 | 172,712 | 257,602 | 172,712 |
| deque | retained | 100,000 | iter_size_hint | 1 / call | 1 | 257,317 | 172,427 | 257,317 | 172,427 |
| deque | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,702,979 | 50,618,089 | 507.03 | 506.18 |
| deque | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 272,802 | 187,912 | 8,525.06 | 5,872.25 |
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
| deque | retained | 100,000 | read_page_end | 1 / call | 1 | 96,365 | 11,475 | 96,365 | 11,475 |
| deque | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 262,508 | 177,618 | 8,203.38 | 5,550.56 |
| deque | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 178,875 | 93,985 | 22,359.38 | 11,748.12 |
| deque | retained | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 354,608 | 269,149 | 1,385.19 | 1,051.36 |
| deque | retained | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 271,637 | 186,178 | 8,488.66 | 5,818.06 |
| deque | retained | 100,000 | truncate_front_single | 1 / entry | 1 | 178,265 | 92,806 | 178,265 | 92,806 |
| deque | stable | 100 | back | 1 / entry | 1 | 177,336 | 92,224 | 177,336 | 92,224 |
| deque | stable | 100 | front | 1 / entry | 1 | 177,310 | 92,198 | 177,310 | 92,198 |
| deque | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 251,232 | 166,006 | 7,851 | 5,187.69 |
| deque | stable | 100 | get_hit_single | 1 / entry | 1 | 177,757 | 92,645 | 177,757 | 92,645 |
| deque | stable | 100 | get_miss_single | 1 / entry | 1 | 96,118 | 11,006 | 96,118 | 11,006 |
| deque | stable | 100 | is_empty | 1 / call | 1 | 95,895 | 10,783 | 95,895 | 10,783 |
| deque | stable | 100 | iter_all_false | 51 / entry | 1 | 208,864 | 123,752 | 4,095.37 | 2,426.51 |
| deque | stable | 100 | iter_all_true | 100 / entry | 1 | 238,801 | 153,689 | 2,388.01 | 1,536.89 |
| deque | stable | 100 | iter_any_hit | 51 / entry | 1 | 208,857 | 123,745 | 4,095.24 | 2,426.37 |
| deque | stable | 100 | iter_any_miss | 100 / entry | 1 | 238,794 | 153,682 | 2,387.94 | 1,536.82 |
| deque | stable | 100 | iter_find_middle | 51 / entry | 1 | 208,882 | 123,761 | 4,095.73 | 2,426.69 |
| deque | stable | 100 | iter_find_miss | 100 / entry | 1 | 238,819 | 153,698 | 2,388.19 | 1,536.98 |
| deque | stable | 100 | iter_from_end | 1 / call | 1 | 176,879 | 91,653 | 176,879 | 91,653 |
| deque | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 196,691 | 111,465 | 6,146.59 | 3,483.28 |
| deque | stable | 100 | iter_full | 100 / entry | 1 | 237,391 | 152,165 | 2,373.91 | 1,521.65 |
| deque | stable | 100 | iter_prefix32 | 32 / entry | 1 | 196,272 | 111,046 | 6,133.50 | 3,470.19 |
| deque | stable | 100 | iter_read_page32 | 32 / entry | 1 | 184,670 | 99,450 | 5,770.94 | 3,107.81 |
| deque | stable | 100 | iter_remaining | 1 / call | 1 | 177,459 | 92,347 | 177,459 | 92,347 |
| deque | stable | 100 | iter_size_hint | 1 / call | 1 | 177,399 | 92,173 | 177,399 | 92,173 |
| deque | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 236,788 | 151,676 | 2,367.88 | 1,516.76 |
| deque | stable | 100 | iter_try_next32 | 32 / entry | 1 | 196,092 | 110,866 | 6,127.88 | 3,464.56 |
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
| deque | stable | 100 | read_page_end | 1 / call | 1 | 177,259 | 92,033 | 177,259 | 92,033 |
| deque | stable | 100 | read_page_middle32 | 32 / entry | 1 | 184,863 | 99,643 | 5,776.97 | 3,113.84 |
| deque | stable | 100 | read_page_tail32 | 8 / entry | 1 | 179,699 | 94,486 | 22,462.38 | 11,810.75 |
| deque | stable | 100 | truncate_front_budget256 | 100 / entry | 1 | 373,542 | 287,861 | 3,735.42 | 2,878.61 |
| deque | stable | 100 | truncate_front_budget32 | 32 / entry | 1 | 348,076 | 262,395 | 10,877.38 | 8,199.84 |
| deque | stable | 100 | truncate_front_single | 1 / entry | 1 | 339,028 | 253,347 | 339,028 | 253,347 |
| deque | stable | 10,000 | back | 1 / entry | 1 | 177,570 | 92,344 | 177,570 | 92,344 |
| deque | stable | 10,000 | front | 1 / entry | 1 | 177,544 | 92,318 | 177,544 | 92,318 |
| deque | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 343,689 | 258,463 | 10,740.28 | 8,076.97 |
| deque | stable | 10,000 | get_hit_single | 1 / entry | 1 | 178,256 | 93,030 | 178,256 | 93,030 |
| deque | stable | 10,000 | get_miss_single | 1 / entry | 1 | 96,343 | 11,117 | 96,343 | 11,117 |
| deque | stable | 10,000 | is_empty | 1 / call | 1 | 96,129 | 10,903 | 96,129 | 10,903 |
| deque | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,329,709 | 3,244,483 | 665.81 | 648.77 |
| deque | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,400,596 | 6,315,370 | 640.06 | 631.54 |
| deque | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,329,702 | 3,244,476 | 665.81 | 648.77 |
| deque | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,400,589 | 6,315,363 | 640.06 | 631.54 |
| deque | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,329,506 | 3,244,394 | 665.77 | 648.75 |
| deque | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,400,393 | 6,315,281 | 640.04 | 631.53 |
| deque | stable | 10,000 | iter_from_end | 1 / call | 1 | 176,879 | 91,653 | 176,879 | 91,653 |
| deque | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 276,965 | 191,739 | 8,655.16 | 5,991.84 |
| deque | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,309,861 | 6,224,635 | 630.99 | 622.46 |
| deque | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 196,272 | 111,046 | 6,133.50 | 3,470.19 |
| deque | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 264,350 | 179,124 | 8,260.94 | 5,597.62 |
| deque | stable | 10,000 | iter_remaining | 1 / call | 1 | 177,958 | 92,732 | 177,958 | 92,732 |
| deque | stable | 10,000 | iter_size_hint | 1 / call | 1 | 177,673 | 92,447 | 177,673 | 92,447 |
| deque | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,200,583 | 6,115,357 | 620.06 | 611.54 |
| deque | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 276,366 | 191,140 | 8,636.44 | 5,973.12 |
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
| deque | stable | 10,000 | read_page_end | 1 / call | 1 | 177,259 | 92,033 | 177,259 | 92,033 |
| deque | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 264,543 | 179,317 | 8,266.97 | 5,603.66 |
| deque | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 179,814 | 94,702 | 22,476.75 | 11,837.75 |
| deque | stable | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 424,114 | 338,319 | 1,656.70 | 1,321.56 |
| deque | stable | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 350,761 | 264,966 | 10,961.28 | 8,280.19 |
| deque | stable | 10,000 | truncate_front_single | 1 / entry | 1 | 339,253 | 253,458 | 339,253 | 253,458 |
| deque | stable | 100,000 | back | 1 / entry | 1 | 177,570 | 92,344 | 177,570 | 92,344 |
| deque | stable | 100,000 | front | 1 / entry | 1 | 177,544 | 92,318 | 177,544 | 92,318 |
| deque | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 911,909 | 826,683 | 28,497.16 | 25,833.84 |
| deque | stable | 100,000 | get_hit_single | 1 / entry | 1 | 258,530 | 173,304 | 258,530 | 173,304 |
| deque | stable | 100,000 | get_miss_single | 1 / entry | 1 | 96,343 | 11,117 | 96,343 | 11,117 |
| deque | stable | 100,000 | is_empty | 1 / call | 1 | 96,129 | 10,903 | 96,129 | 10,903 |
| deque | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,454,019 | 31,368,793 | 629.07 | 627.36 |
| deque | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,728,886 | 62,643,660 | 627.29 | 626.44 |
| deque | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,454,012 | 31,368,786 | 629.07 | 627.36 |
| deque | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,728,879 | 62,643,653 | 627.29 | 626.44 |
| deque | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,453,816 | 31,368,704 | 629.06 | 627.36 |
| deque | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,728,683 | 62,643,571 | 627.29 | 626.44 |
| deque | stable | 100,000 | iter_from_end | 1 / call | 1 | 176,879 | 91,653 | 176,879 | 91,653 |
| deque | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 277,239 | 192,013 | 8,663.72 | 6,000.41 |
| deque | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,828,151 | 61,742,925 | 618.28 | 617.43 |
| deque | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 196,272 | 111,046 | 6,133.50 | 3,470.19 |
| deque | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 264,152 | 178,926 | 8,254.75 | 5,591.44 |
| deque | stable | 100,000 | iter_remaining | 1 / call | 1 | 258,232 | 173,006 | 258,232 | 173,006 |
| deque | stable | 100,000 | iter_size_hint | 1 / call | 1 | 257,947 | 172,721 | 257,947 | 172,721 |
| deque | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,728,873 | 60,643,647 | 607.29 | 606.44 |
| deque | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 276,640 | 191,414 | 8,645 | 5,981.69 |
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
| deque | stable | 100,000 | read_page_end | 1 / call | 1 | 177,259 | 92,033 | 177,259 | 92,033 |
| deque | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 264,345 | 179,119 | 8,260.78 | 5,597.47 |
| deque | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,814 | 94,702 | 22,476.75 | 11,837.75 |
| deque | stable | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 506,786 | 420,991 | 1,979.63 | 1,644.50 |
| deque | stable | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 431,095 | 345,300 | 13,471.72 | 10,790.62 |
| deque | stable | 100,000 | truncate_front_single | 1 / entry | 1 | 339,253 | 253,458 | 339,253 | 253,458 |
| hash-map | retained | 100 | all_false | 1 / calls | 1 | 109,998 | 24,724 | 109,998 | 24,724 |
| hash-map | retained | 100 | all_true | 1 / calls | 1 | 382,977 | 297,703 | 382,977 | 297,703 |
| hash-map | retained | 100 | any_false | 1 / calls | 1 | 383,029 | 297,755 | 383,029 | 297,755 |
| hash-map | retained | 100 | any_true | 1 / calls | 1 | 122,019 | 36,745 | 122,019 | 36,745 |
| hash-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 564,302 | 478,214 | 5,643.02 | 4,782.14 |
| hash-map | retained | 100 | clear_step32 | 32 / entries | 1 | 305,735 | 219,647 | 9,554.22 | 6,863.97 |
| hash-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 99,597 | 14,323 | 99,597 | 14,323 |
| hash-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 98,748 | 13,474 | 98,748 | 13,474 |
| hash-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 344,433 | 259,159 | 3,444.33 | 2,591.59 |
| hash-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 383,631 | 298,357 | 3,836.31 | 2,983.57 |
| hash-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 188,786 | 103,024 | 188,786 | 103,024 |
| hash-map | retained | 100 | edit_miss_single | 1 / calls | 1 | 101,805 | 16,043 | 101,805 | 16,043 |
| hash-map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 640,192 | 554,575 | 20,006 | 17,330.47 |
| hash-map | retained | 100 | find_hit | 1 / calls | 1 | 123,225 | 37,951 | 123,225 | 37,951 |
| hash-map | retained | 100 | find_miss | 1 / calls | 1 | 382,354 | 297,080 | 382,354 | 297,080 |
| hash-map | retained | 100 | fold_full | 100 / entries | 1 | 391,896 | 306,622 | 3,918.96 | 3,066.22 |
| hash-map | retained | 100 | for_each_full | 100 / entries | 1 | 384,650 | 299,376 | 3,846.50 | 2,993.76 |
| hash-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 203,321 | 118,078 | 6,353.78 | 3,689.94 |
| hash-map | retained | 100 | get_hit_single | 1 / calls | 1 | 99,728 | 14,454 | 99,728 | 14,454 |
| hash-map | retained | 100 | get_key_value_hit | 1 / calls | 1 | 100,761 | 15,487 | 100,761 | 15,487 |
| hash-map | retained | 100 | get_key_value_miss | 1 / calls | 1 | 99,360 | 14,086 | 99,360 | 14,086 |
| hash-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 178,777 | 93,534 | 5,586.78 | 2,922.94 |
| hash-map | retained | 100 | get_miss_single | 1 / calls | 1 | 98,793 | 13,519 | 98,793 | 13,519 |
| hash-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 187,534 | 101,772 | 187,534 | 101,772 |
| hash-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 743,754 | 658,023 | 23,242.31 | 20,563.22 |
| hash-map | retained | 100 | insert_new_single | 1 / calls | 1 | 197,564 | 111,802 | 197,564 | 111,802 |
| hash-map | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 198,425 | 112,663 | 198,425 | 112,663 |
| hash-map | retained | 100 | is_empty | 1 / calls | 1 | 95,095 | 10,205 | 95,095 | 10,205 |
| hash-map | retained | 100 | iter_full | 100 / entries | 1 | 384,423 | 299,149 | 3,844.23 | 2,991.49 |
| hash-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 219,197 | 133,824 | 6,849.91 | 4,182 |
| hash-map | retained | 100 | keys_full | 100 / entries | 1 | 345,143 | 259,869 | 3,451.43 | 2,598.69 |
| hash-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 344,255 | 258,981 | 3,442.55 | 2,589.81 |
| hash-map | retained | 100 | len | 1 / calls | 1 | 95,102 | 10,212 | 95,102 | 10,212 |
| hash-map | retained | 100 | new_empty | 1 / calls | 1 | 246,533 | 159,270 | 246,533 | 159,270 |
| hash-map | retained | 100 | populate | 100 / entry | 1 | 2,086,364 | 2,000,185 | 20,863.64 | 20,001.85 |
| hash-map | retained | 100 | put_existing_single | 1 / calls | 1 | 186,820 | 101,058 | 186,820 | 101,058 |
| hash-map | retained | 100 | put_new_single | 1 / calls | 1 | 196,850 | 111,088 | 196,850 | 111,088 |
| hash-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 190,768 | 105,006 | 190,768 | 105,006 |
| hash-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 101,668 | 15,906 | 101,668 | 15,906 |
| hash-map | retained | 100 | replace_hit_single | 1 / calls | 1 | 188,796 | 103,034 | 188,796 | 103,034 |
| hash-map | retained | 100 | replace_miss_single | 1 / calls | 1 | 101,839 | 16,077 | 101,839 | 16,077 |
| hash-map | retained | 100 | storage | 1 / calls | 1 | 94,271 | 9,381 | 94,271 | 9,381 |
| hash-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 187,902 | 102,140 | 187,902 | 102,140 |
| hash-map | retained | 100 | swap_new_single | 1 / calls | 1 | 197,555 | 111,793 | 197,555 | 111,793 |
| hash-map | retained | 100 | take_hit_single | 1 / calls | 1 | 191,106 | 105,344 | 191,106 | 105,344 |
| hash-map | retained | 100 | take_miss_single | 1 / calls | 1 | 101,624 | 15,862 | 101,624 | 15,862 |
| hash-map | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 639,968 | 554,351 | 19,999 | 17,323.47 |
| hash-map | retained | 100 | try_next_full | 100 / entries | 1 | 384,226 | 298,952 | 3,842.26 | 2,989.52 |
| hash-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 343,925 | 258,651 | 3,439.25 | 2,586.51 |
| hash-map | retained | 100 | upsert_existing_single | 1 / calls | 1 | 188,422 | 102,660 | 188,422 | 102,660 |
| hash-map | retained | 100 | upsert_new_single | 1 / calls | 1 | 198,060 | 112,298 | 198,060 | 112,298 |
| hash-map | retained | 100 | values_full | 100 / entries | 1 | 384,041 | 298,767 | 3,840.41 | 2,987.67 |
| hash-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 383,016 | 297,742 | 3,830.16 | 2,977.42 |
| hash-map | retained | 10,000 | all_false | 1 / calls | 1 | 525,071 | 439,797 | 525,071 | 439,797 |
| hash-map | retained | 10,000 | all_true | 1 / calls | 1 | 35,902,582 | 35,817,308 | 35,902,582 | 35,817,308 |
| hash-map | retained | 10,000 | any_false | 1 / calls | 1 | 35,912,534 | 35,827,260 | 35,912,534 | 35,827,260 |
| hash-map | retained | 10,000 | any_true | 1 / calls | 1 | 23,348,333 | 23,263,059 | 23,348,333 | 23,263,059 |
| hash-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 112,915,810 | 112,054,930 | 11,291.58 | 11,205.49 |
| hash-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 3,256,929 | 3,170,841 | 101,779.03 | 99,088.78 |
| hash-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 340,387 | 255,113 | 340,387 | 255,113 |
| hash-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 259,748 | 174,474 | 259,748 | 174,474 |
| hash-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 32,231,239 | 32,145,965 | 3,223.12 | 3,214.60 |
| hash-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 36,151,237 | 36,065,963 | 3,615.12 | 3,606.60 |
| hash-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 511,401 | 425,639 | 511,401 | 425,639 |
| hash-map | retained | 10,000 | edit_miss_single | 1 / calls | 1 | 265,537 | 179,775 | 265,537 | 179,775 |
| hash-map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 4,195,135 | 4,109,015 | 131,097.97 | 128,406.72 |
| hash-map | retained | 10,000 | find_hit | 1 / calls | 1 | 23,343,355 | 23,258,081 | 23,343,355 | 23,258,081 |
| hash-map | retained | 10,000 | find_miss | 1 / calls | 1 | 35,901,839 | 35,816,565 | 35,901,839 | 35,816,565 |
| hash-map | retained | 10,000 | fold_full | 10,000 / entries | 1 | 36,861,781 | 36,776,507 | 3,686.18 | 3,677.65 |
| hash-map | retained | 10,000 | for_each_full | 10,000 / entries | 1 | 36,131,835 | 36,046,561 | 3,613.18 | 3,604.66 |
| hash-map | retained | 10,000 | get_hit_batch32 | 32 / keys | 1 | 2,632,706 | 2,547,577 | 82,272.06 | 79,611.78 |
| hash-map | retained | 10,000 | get_hit_single | 1 / calls | 1 | 340,518 | 255,244 | 340,518 | 255,244 |
| hash-map | retained | 10,000 | get_key_value_hit | 1 / calls | 1 | 341,453 | 256,179 | 341,453 | 256,179 |
| hash-map | retained | 10,000 | get_key_value_miss | 1 / calls | 1 | 260,373 | 175,099 | 260,373 | 175,099 |
| hash-map | retained | 10,000 | get_miss_batch32 | 32 / keys | 1 | 1,884,451 | 1,799,322 | 58,889.09 | 56,228.81 |
| hash-map | retained | 10,000 | get_miss_single | 1 / calls | 1 | 259,793 | 174,519 | 259,793 | 174,519 |
| hash-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 510,149 | 424,387 | 510,149 | 424,387 |
| hash-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,616,749 | 4,530,775 | 144,273.41 | 141,586.72 |
| hash-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 601,071 | 515,309 | 601,071 | 515,309 |
| hash-map | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 601,358 | 515,596 | 601,358 | 515,596 |
| hash-map | retained | 10,000 | is_empty | 1 / calls | 1 | 95,215 | 10,325 | 95,215 | 10,325 |
| hash-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 36,191,008 | 36,105,734 | 3,619.10 | 3,610.57 |
| hash-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,683,763 | 1,598,634 | 52,617.59 | 49,957.31 |
| hash-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 32,231,328 | 32,146,054 | 3,223.13 | 3,214.61 |
| hash-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 32,181,561 | 32,096,287 | 3,218.16 | 3,209.63 |
| hash-map | retained | 10,000 | len | 1 / calls | 1 | 95,222 | 10,332 | 95,222 | 10,332 |
| hash-map | retained | 10,000 | new_empty | 1 / calls | 1 | 732,035 | 644,772 | 732,035 | 644,772 |
| hash-map | retained | 10,000 | populate | 10,000 / entry | 20 | 292,809,291 | 291,084,978 | 29,280.93 | 29,108.50 |
| hash-map | retained | 10,000 | put_existing_single | 1 / calls | 1 | 509,435 | 423,673 | 509,435 | 423,673 |
| hash-map | retained | 10,000 | put_new_single | 1 / calls | 1 | 600,357 | 514,595 | 600,357 | 514,595 |
| hash-map | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 692,443 | 606,355 | 692,443 | 606,355 |
| hash-map | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 265,400 | 179,638 | 265,400 | 179,638 |
| hash-map | retained | 10,000 | replace_hit_single | 1 / calls | 1 | 511,411 | 425,649 | 511,411 | 425,649 |
| hash-map | retained | 10,000 | replace_miss_single | 1 / calls | 1 | 265,571 | 179,809 | 265,571 | 179,809 |
| hash-map | retained | 10,000 | storage | 1 / calls | 1 | 94,271 | 9,381 | 94,271 | 9,381 |
| hash-map | retained | 10,000 | swap_existing_single | 1 / calls | 1 | 510,517 | 424,755 | 510,517 | 424,755 |
| hash-map | retained | 10,000 | swap_new_single | 1 / calls | 1 | 601,062 | 515,300 | 601,062 | 515,300 |
| hash-map | retained | 10,000 | take_hit_single | 1 / calls | 1 | 692,781 | 606,693 | 692,781 | 606,693 |
| hash-map | retained | 10,000 | take_miss_single | 1 / calls | 1 | 265,356 | 179,594 | 265,356 | 179,594 |
| hash-map | retained | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 4,193,665 | 4,107,577 | 131,052.03 | 128,361.78 |
| hash-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 36,171,011 | 36,085,737 | 3,617.10 | 3,608.57 |
| hash-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 32,181,231 | 32,095,957 | 3,218.12 | 3,209.60 |
| hash-map | retained | 10,000 | upsert_existing_single | 1 / calls | 1 | 511,037 | 425,275 | 511,037 | 425,275 |
| hash-map | retained | 10,000 | upsert_new_single | 1 / calls | 1 | 601,567 | 515,805 | 601,567 | 515,805 |
| hash-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 36,151,026 | 36,065,752 | 3,615.10 | 3,606.58 |
| hash-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 36,091,222 | 36,005,948 | 3,609.12 | 3,600.59 |
| hash-map | retained | 100,000 | all_false | 1 / calls | 1 | 440,133 | 354,859 | 440,133 | 354,859 |
| hash-map | retained | 100,000 | all_true | 1 / calls | 1 | 392,877,624 | 392,792,350 | 392,877,624 | 392,792,350 |
| hash-map | retained | 100,000 | any_false | 1 / calls | 1 | 392,977,576 | 392,892,302 | 392,977,576 | 392,892,302 |
| hash-map | retained | 100,000 | any_true | 1 / calls | 1 | 125,246,423 | 125,161,149 | 125,246,423 | 125,161,149 |
| hash-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 6,611,587,802 | 6,603,151,178 | 66,115.88 | 66,031.51 |
| hash-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 5,348,555 | 5,262,467 | 167,142.34 | 164,452.09 |
| hash-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 420,887 | 335,613 | 420,887 | 335,613 |
| hash-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 340,164 | 254,890 | 340,164 | 254,890 |
| hash-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 356,176,576 | 356,091,302 | 3,561.77 | 3,560.91 |
| hash-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 395,376,574 | 395,291,300 | 3,953.77 | 3,952.91 |
| hash-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 593,960 | 508,198 | 593,960 | 508,198 |
| hash-map | retained | 100,000 | edit_miss_single | 1 / calls | 1 | 347,203 | 261,441 | 347,203 | 261,441 |
| hash-map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 8,494,104 | 8,407,984 | 265,440.75 | 262,749.50 |
| hash-map | retained | 100,000 | find_hit | 1 / calls | 1 | 125,222,474 | 125,137,200 | 125,222,474 | 125,137,200 |
| hash-map | retained | 100,000 | find_miss | 1 / calls | 1 | 392,876,881 | 392,791,607 | 392,876,881 | 392,791,607 |
| hash-map | retained | 100,000 | fold_full | 100,000 / entries | 1 | 402,476,823 | 402,391,549 | 4,024.77 | 4,023.92 |
| hash-map | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 395,176,877 | 395,091,603 | 3,951.77 | 3,950.92 |
| hash-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 6,648,328 | 6,563,199 | 207,760.25 | 205,099.97 |
| hash-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 421,018 | 335,744 | 421,018 | 335,744 |
| hash-map | retained | 100,000 | get_key_value_hit | 1 / calls | 1 | 421,953 | 336,679 | 421,953 | 336,679 |
| hash-map | retained | 100,000 | get_key_value_miss | 1 / calls | 1 | 340,789 | 255,515 | 340,789 | 255,515 |
| hash-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 4,137,313 | 4,052,184 | 129,291.03 | 126,630.75 |
| hash-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 340,209 | 254,935 | 340,209 | 254,935 |
| hash-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 592,708 | 506,946 | 592,708 | 506,946 |
| hash-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,559,651 | 7,473,677 | 236,239.09 | 233,552.41 |
| hash-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 683,224 | 597,462 | 683,224 | 597,462 |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 832,334 | 746,114 | 832,334 | 746,114 |
| hash-map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,215 | 10,325 | 95,215 | 10,325 |
| hash-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 395,776,050 | 395,690,776 | 3,957.76 | 3,956.91 |
| hash-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,731,927 | 2,646,533 | 85,372.72 | 82,704.16 |
| hash-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 356,176,370 | 356,091,096 | 3,561.76 | 3,560.91 |
| hash-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 355,676,898 | 355,591,624 | 3,556.77 | 3,555.92 |
| hash-map | retained | 100,000 | len | 1 / calls | 1 | 95,222 | 10,332 | 95,222 | 10,332 |
| hash-map | retained | 100,000 | new_empty | 1 / calls | 1 | 566,398 | 479,135 | 566,398 | 479,135 |
| hash-map | retained | 100,000 | populate | 100,000 / entry | 196 | 6,327,246,085 | 6,310,345,718 | 63,272.46 | 63,103.46 |
| hash-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 591,994 | 506,232 | 591,994 | 506,232 |
| hash-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 682,510 | 596,748 | 682,510 | 596,748 |
| hash-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 676,608 | 590,846 | 676,608 | 590,846 |
| hash-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 347,066 | 261,304 | 347,066 | 261,304 |
| hash-map | retained | 100,000 | replace_hit_single | 1 / calls | 1 | 593,970 | 508,208 | 593,970 | 508,208 |
| hash-map | retained | 100,000 | replace_miss_single | 1 / calls | 1 | 347,237 | 261,475 | 347,237 | 261,475 |
| hash-map | retained | 100,000 | storage | 1 / calls | 1 | 94,271 | 9,381 | 94,271 | 9,381 |
| hash-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 593,076 | 507,314 | 593,076 | 507,314 |
| hash-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 683,215 | 597,453 | 683,215 | 597,453 |
| hash-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 676,946 | 591,184 | 676,946 | 591,184 |
| hash-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 347,022 | 261,260 | 347,022 | 261,260 |
| hash-map | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 8,496,697 | 8,410,609 | 265,521.78 | 262,831.53 |
| hash-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 395,576,053 | 395,490,779 | 3,955.76 | 3,954.91 |
| hash-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 355,676,568 | 355,591,294 | 3,556.77 | 3,555.91 |
| hash-map | retained | 100,000 | upsert_existing_single | 1 / calls | 1 | 593,596 | 507,834 | 593,596 | 507,834 |
| hash-map | retained | 100,000 | upsert_new_single | 1 / calls | 1 | 683,722 | 597,960 | 683,722 | 597,960 |
| hash-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 395,376,068 | 395,290,794 | 3,953.76 | 3,952.91 |
| hash-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 394,776,559 | 394,691,285 | 3,947.77 | 3,946.91 |
| hash-map | stable | 100 | all_false | 1 / calls | 1 | 194,140 | 108,530 | 194,140 | 108,530 |
| hash-map | stable | 100 | all_true | 1 / calls | 1 | 507,726 | 422,116 | 507,726 | 422,116 |
| hash-map | stable | 100 | any_false | 1 / calls | 1 | 507,778 | 422,168 | 507,778 | 422,168 |
| hash-map | stable | 100 | any_true | 1 / calls | 1 | 207,974 | 122,364 | 207,974 | 122,364 |
| hash-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 708,086 | 621,662 | 7,080.86 | 6,216.62 |
| hash-map | stable | 100 | clear_step32 | 32 / entries | 1 | 462,805 | 376,381 | 14,462.66 | 11,761.91 |
| hash-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 183,286 | 97,790 | 183,286 | 97,790 |
| hash-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 182,302 | 96,806 | 182,302 | 96,806 |
| hash-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 458,853 | 373,243 | 4,588.53 | 3,732.43 |
| hash-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 508,351 | 422,741 | 5,083.51 | 4,227.41 |
| hash-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 352,867 | 266,769 | 352,867 | 266,769 |
| hash-map | stable | 100 | edit_miss_single | 1 / calls | 1 | 185,741 | 99,643 | 185,741 | 99,643 |
| hash-map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 825,131 | 739,178 | 25,785.34 | 23,099.31 |
| hash-map | stable | 100 | find_hit | 1 / calls | 1 | 209,180 | 123,570 | 209,180 | 123,570 |
| hash-map | stable | 100 | find_miss | 1 / calls | 1 | 507,103 | 421,493 | 507,103 | 421,493 |
| hash-map | stable | 100 | fold_full | 100 / entries | 1 | 516,645 | 431,035 | 5,166.45 | 4,310.35 |
| hash-map | stable | 100 | for_each_full | 100 / entries | 1 | 509,399 | 423,789 | 5,093.99 | 4,237.89 |
| hash-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 320,048 | 234,469 | 10,001.50 | 7,327.16 |
| hash-map | stable | 100 | get_hit_single | 1 / calls | 1 | 183,654 | 98,044 | 183,654 | 98,044 |
| hash-map | stable | 100 | get_key_value_hit | 1 / calls | 1 | 184,471 | 98,975 | 184,471 | 98,975 |
| hash-map | stable | 100 | get_key_value_miss | 1 / calls | 1 | 182,927 | 97,431 | 182,927 | 97,431 |
| hash-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 290,928 | 205,349 | 9,091.50 | 6,417.16 |
| hash-map | stable | 100 | get_miss_single | 1 / calls | 1 | 182,576 | 96,966 | 182,576 | 96,966 |
| hash-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 351,512 | 265,414 | 351,512 | 265,414 |
| hash-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 909,929 | 823,862 | 28,435.28 | 25,745.69 |
| hash-map | stable | 100 | insert_new_single | 1 / calls | 1 | 360,419 | 274,321 | 360,419 | 274,321 |
| hash-map | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 361,331 | 275,233 | 361,331 | 275,233 |
| hash-map | stable | 100 | is_empty | 1 / calls | 1 | 96,116 | 10,890 | 96,116 | 10,890 |
| hash-map | stable | 100 | iter_full | 100 / entries | 1 | 509,172 | 423,562 | 5,091.72 | 4,235.62 |
| hash-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 315,595 | 229,876 | 9,862.34 | 7,183.62 |
| hash-map | stable | 100 | keys_full | 100 / entries | 1 | 459,592 | 373,982 | 4,595.92 | 3,739.82 |
| hash-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 458,675 | 373,065 | 4,586.75 | 3,730.65 |
| hash-map | stable | 100 | len | 1 / calls | 1 | 96,123 | 10,897 | 96,123 | 10,897 |
| hash-map | stable | 100 | new_empty | 1 / calls | 1 | 398,976 | 311,377 | 398,976 | 311,377 |
| hash-map | stable | 100 | populate | 100 / entry | 1 | 2,110,052 | 2,023,543 | 21,100.52 | 20,235.43 |
| hash-map | stable | 100 | put_existing_single | 1 / calls | 1 | 350,798 | 264,700 | 350,798 | 264,700 |
| hash-map | stable | 100 | put_new_single | 1 / calls | 1 | 359,705 | 273,607 | 359,705 | 273,607 |
| hash-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 354,255 | 268,157 | 354,255 | 268,157 |
| hash-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 185,604 | 99,506 | 185,604 | 99,506 |
| hash-map | stable | 100 | replace_hit_single | 1 / calls | 1 | 352,877 | 266,779 | 352,877 | 266,779 |
| hash-map | stable | 100 | replace_miss_single | 1 / calls | 1 | 185,775 | 99,677 | 185,775 | 99,677 |
| hash-map | stable | 100 | storage | 1 / calls | 1 | 95,292 | 10,066 | 95,292 | 10,066 |
| hash-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 351,983 | 265,885 | 351,983 | 265,885 |
| hash-map | stable | 100 | swap_new_single | 1 / calls | 1 | 360,410 | 274,312 | 360,410 | 274,312 |
| hash-map | stable | 100 | take_hit_single | 1 / calls | 1 | 354,696 | 268,598 | 354,696 | 268,598 |
| hash-map | stable | 100 | take_miss_single | 1 / calls | 1 | 185,560 | 99,462 | 185,560 | 99,462 |
| hash-map | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 824,856 | 738,903 | 25,776.75 | 23,090.72 |
| hash-map | stable | 100 | try_next_full | 100 / entries | 1 | 508,975 | 423,365 | 5,089.75 | 4,233.65 |
| hash-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 458,345 | 372,735 | 4,583.45 | 3,727.35 |
| hash-map | stable | 100 | upsert_existing_single | 1 / calls | 1 | 352,503 | 266,405 | 352,503 | 266,405 |
| hash-map | stable | 100 | upsert_new_single | 1 / calls | 1 | 360,915 | 274,817 | 360,915 | 274,817 |
| hash-map | stable | 100 | values_full | 100 / entries | 1 | 508,790 | 423,180 | 5,087.90 | 4,231.80 |
| hash-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 507,736 | 422,126 | 5,077.36 | 4,221.26 |
| hash-map | stable | 10,000 | all_false | 1 / calls | 1 | 450,097 | 364,601 | 450,097 | 364,601 |
| hash-map | stable | 10,000 | all_true | 1 / calls | 1 | 41,206,269 | 41,120,773 | 41,206,269 | 41,120,773 |
| hash-map | stable | 10,000 | any_false | 1 / calls | 1 | 41,216,221 | 41,130,725 | 41,216,221 | 41,130,725 |
| hash-map | stable | 10,000 | any_true | 1 / calls | 1 | 26,658,741 | 26,573,245 | 26,658,741 | 26,573,245 |
| hash-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 111,759,792 | 110,896,587 | 11,175.98 | 11,089.66 |
| hash-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 3,721,885 | 3,635,564 | 116,308.91 | 113,611.38 |
| hash-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 185,330 | 99,689 | 185,330 | 99,689 |
| hash-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 184,556 | 98,915 | 184,556 | 98,915 |
| hash-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 36,507,532 | 36,421,922 | 3,650.75 | 3,642.19 |
| hash-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 41,457,530 | 41,371,920 | 4,145.75 | 4,137.19 |
| hash-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 436,006 | 350,022 | 436,006 | 350,022 |
| hash-map | stable | 10,000 | edit_miss_single | 1 / calls | 1 | 190,222 | 104,238 | 190,222 | 104,238 |
| hash-map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 4,487,934 | 4,401,468 | 140,247.94 | 137,545.88 |
| hash-map | stable | 10,000 | find_hit | 1 / calls | 1 | 26,653,772 | 26,568,276 | 26,653,772 | 26,568,276 |
| hash-map | stable | 10,000 | find_miss | 1 / calls | 1 | 41,205,760 | 41,120,150 | 41,205,760 | 41,120,150 |
| hash-map | stable | 10,000 | fold_full | 10,000 / entries | 1 | 42,165,702 | 42,080,092 | 4,216.57 | 4,208.01 |
| hash-map | stable | 10,000 | for_each_full | 10,000 / entries | 1 | 41,435,756 | 41,350,146 | 4,143.58 | 4,135.01 |
| hash-map | stable | 10,000 | get_hit_batch32 | 32 / keys | 1 | 781,279 | 695,804 | 24,414.97 | 21,743.88 |
| hash-map | stable | 10,000 | get_hit_single | 1 / calls | 1 | 185,193 | 99,697 | 185,193 | 99,697 |
| hash-map | stable | 10,000 | get_key_value_hit | 1 / calls | 1 | 186,404 | 100,763 | 186,404 | 100,763 |
| hash-map | stable | 10,000 | get_key_value_miss | 1 / calls | 1 | 185,181 | 99,540 | 185,181 | 99,540 |
| hash-map | stable | 10,000 | get_miss_batch32 | 32 / keys | 1 | 666,987 | 581,512 | 20,843.34 | 18,172.25 |
| hash-map | stable | 10,000 | get_miss_single | 1 / calls | 1 | 184,325 | 98,829 | 184,325 | 98,829 |
| hash-map | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 434,651 | 348,667 | 434,651 | 348,667 |
| hash-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,333,928 | 4,247,576 | 135,435.25 | 132,736.75 |
| hash-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 604,450 | 518,466 | 604,450 | 518,466 |
| hash-map | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 604,962 | 518,978 | 604,962 | 518,978 |
| hash-map | stable | 10,000 | is_empty | 1 / calls | 1 | 96,236 | 11,010 | 96,236 | 11,010 |
| hash-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 41,494,929 | 41,409,319 | 4,149.49 | 4,140.93 |
| hash-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,866,208 | 1,780,457 | 58,319 | 55,639.28 |
| hash-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 36,505,249 | 36,419,639 | 3,650.52 | 3,641.96 |
| hash-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 36,457,854 | 36,372,244 | 3,645.79 | 3,637.22 |
| hash-map | stable | 10,000 | len | 1 / calls | 1 | 96,243 | 11,017 | 96,243 | 11,017 |
| hash-map | stable | 10,000 | new_empty | 1 / calls | 1 | 398,980 | 311,381 | 398,980 | 311,381 |
| hash-map | stable | 10,000 | populate | 10,000 / entry | 20 | 303,512,215 | 301,780,602 | 30,351.22 | 30,178.06 |
| hash-map | stable | 10,000 | put_existing_single | 1 / calls | 1 | 434,162 | 348,064 | 434,162 | 348,064 |
| hash-map | stable | 10,000 | put_new_single | 1 / calls | 1 | 603,961 | 517,863 | 603,961 | 517,863 |
| hash-map | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 697,341 | 611,020 | 697,341 | 611,020 |
| hash-map | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 190,085 | 104,101 | 190,085 | 104,101 |
| hash-map | stable | 10,000 | replace_hit_single | 1 / calls | 1 | 436,016 | 350,032 | 436,016 | 350,032 |
| hash-map | stable | 10,000 | replace_miss_single | 1 / calls | 1 | 190,256 | 104,272 | 190,256 | 104,272 |
| hash-map | stable | 10,000 | storage | 1 / calls | 1 | 95,292 | 10,066 | 95,292 | 10,066 |
| hash-map | stable | 10,000 | swap_existing_single | 1 / calls | 1 | 435,122 | 349,138 | 435,122 | 349,138 |
| hash-map | stable | 10,000 | swap_new_single | 1 / calls | 1 | 604,441 | 518,457 | 604,441 | 518,457 |
| hash-map | stable | 10,000 | take_hit_single | 1 / calls | 1 | 697,782 | 611,461 | 697,782 | 611,461 |
| hash-map | stable | 10,000 | take_miss_single | 1 / calls | 1 | 190,041 | 104,057 | 190,041 | 104,057 |
| hash-map | stable | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 4,476,550 | 4,390,229 | 139,892.19 | 137,194.66 |
| hash-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 41,474,932 | 41,389,322 | 4,147.49 | 4,138.93 |
| hash-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 36,457,524 | 36,371,914 | 3,645.75 | 3,637.19 |
| hash-map | stable | 10,000 | upsert_existing_single | 1 / calls | 1 | 435,642 | 349,658 | 435,642 | 349,658 |
| hash-map | stable | 10,000 | upsert_new_single | 1 / calls | 1 | 604,946 | 518,962 | 604,946 | 518,962 |
| hash-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 41,454,947 | 41,369,337 | 4,145.49 | 4,136.93 |
| hash-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 41,397,515 | 41,311,905 | 4,139.75 | 4,131.19 |
| hash-map | stable | 100,000 | all_false | 1 / calls | 1 | 284,497 | 199,001 | 284,497 | 199,001 |
| hash-map | stable | 100,000 | all_true | 1 / calls | 1 | 451,865,105 | 451,779,609 | 451,865,105 | 451,779,609 |
| hash-map | stable | 100,000 | any_false | 1 / calls | 1 | 451,965,057 | 451,879,561 | 451,965,057 | 451,879,561 |
| hash-map | stable | 100,000 | any_true | 1 / calls | 1 | 140,067,073 | 139,981,577 | 140,067,073 | 139,981,577 |
| hash-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 6,589,490,110 | 6,581,030,536 | 65,894.90 | 65,810.31 |
| hash-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 5,654,367 | 5,568,046 | 176,698.97 | 174,001.44 |
| hash-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 186,317 | 100,676 | 186,317 | 100,676 |
| hash-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 185,459 | 99,818 | 185,459 | 99,818 |
| hash-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 404,896,922 | 404,811,312 | 4,048.97 | 4,048.11 |
| hash-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 454,396,920 | 454,311,310 | 4,543.97 | 4,543.11 |
| hash-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 439,273 | 353,289 | 439,273 | 353,289 |
| hash-map | stable | 100,000 | edit_miss_single | 1 / calls | 1 | 192,375 | 106,391 | 192,375 | 106,391 |
| hash-map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 6,079,935 | 5,993,469 | 189,997.97 | 187,295.91 |
| hash-map | stable | 100,000 | find_hit | 1 / calls | 1 | 140,043,133 | 139,957,637 | 140,043,133 | 139,957,637 |
| hash-map | stable | 100,000 | find_miss | 1 / calls | 1 | 451,864,596 | 451,778,986 | 451,864,596 | 451,778,986 |
| hash-map | stable | 100,000 | fold_full | 100,000 / entries | 1 | 461,464,538 | 461,378,928 | 4,614.65 | 4,613.79 |
| hash-map | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 454,164,592 | 454,078,982 | 4,541.65 | 4,540.79 |
| hash-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 892,485 | 807,010 | 27,890.16 | 25,219.06 |
| hash-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 186,180 | 100,684 | 186,180 | 100,684 |
| hash-map | stable | 100,000 | get_key_value_hit | 1 / calls | 1 | 187,391 | 101,750 | 187,391 | 101,750 |
| hash-map | stable | 100,000 | get_key_value_miss | 1 / calls | 1 | 186,084 | 100,443 | 186,084 | 100,443 |
| hash-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 692,998 | 607,523 | 21,656.19 | 18,985.09 |
| hash-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 185,228 | 99,732 | 185,228 | 99,732 |
| hash-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 437,918 | 351,934 | 437,918 | 351,934 |
| hash-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,732,050 | 6,645,698 | 210,376.56 | 207,678.06 |
| hash-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 767,315 | 681,331 | 767,315 | 681,331 |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,069,128 | 982,675 | 1,069,128 | 982,675 |
| hash-map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,236 | 11,010 | 96,236 | 11,010 |
| hash-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 454,763,765 | 454,678,155 | 4,547.64 | 4,546.78 |
| hash-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,674,496 | 2,588,880 | 83,578 | 80,902.50 |
| hash-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 404,864,085 | 404,778,475 | 4,048.64 | 4,047.78 |
| hash-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 404,397,244 | 404,311,634 | 4,043.97 | 4,043.12 |
| hash-map | stable | 100,000 | len | 1 / calls | 1 | 96,243 | 11,017 | 96,243 | 11,017 |
| hash-map | stable | 100,000 | new_empty | 1 / calls | 1 | 398,980 | 311,381 | 398,980 | 311,381 |
| hash-map | stable | 100,000 | populate | 100,000 / entry | 196 | 6,466,418,728 | 6,449,447,767 | 64,664.19 | 64,494.48 |
| hash-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 437,429 | 351,331 | 437,429 | 351,331 |
| hash-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 766,826 | 680,728 | 766,826 | 680,728 |
| hash-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 681,007 | 595,023 | 681,007 | 595,023 |
| hash-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 192,238 | 106,254 | 192,238 | 106,254 |
| hash-map | stable | 100,000 | replace_hit_single | 1 / calls | 1 | 439,283 | 353,299 | 439,283 | 353,299 |
| hash-map | stable | 100,000 | replace_miss_single | 1 / calls | 1 | 192,409 | 106,425 | 192,409 | 106,425 |
| hash-map | stable | 100,000 | storage | 1 / calls | 1 | 95,292 | 10,066 | 95,292 | 10,066 |
| hash-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 438,389 | 352,405 | 438,389 | 352,405 |
| hash-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 767,306 | 681,322 | 767,306 | 681,322 |
| hash-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 681,448 | 595,464 | 681,448 | 595,464 |
| hash-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 192,194 | 106,210 | 192,194 | 106,210 |
| hash-map | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 6,074,186 | 5,987,865 | 189,818.31 | 187,120.78 |
| hash-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 454,563,768 | 454,478,158 | 4,545.64 | 4,544.78 |
| hash-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 404,396,914 | 404,311,304 | 4,043.97 | 4,043.11 |
| hash-map | stable | 100,000 | upsert_existing_single | 1 / calls | 1 | 438,909 | 352,925 | 438,909 | 352,925 |
| hash-map | stable | 100,000 | upsert_new_single | 1 / calls | 1 | 767,813 | 681,829 | 767,813 | 681,829 |
| hash-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 454,363,783 | 454,278,173 | 4,543.64 | 4,542.78 |
| hash-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 453,796,905 | 453,711,295 | 4,537.97 | 4,537.11 |
| hash-set | retained | 100 | all_false | 1 / calls | 1 | 109,411 | 24,137 | 109,411 | 24,137 |
| hash-set | retained | 100 | all_true | 1 / calls | 1 | 321,537 | 236,263 | 321,537 | 236,263 |
| hash-set | retained | 100 | any_false | 1 / calls | 1 | 321,579 | 236,305 | 321,579 | 236,305 |
| hash-set | retained | 100 | any_true | 1 / calls | 1 | 118,965 | 33,691 | 118,965 | 33,691 |
| hash-set | retained | 100 | clear_all_bounded | 100 / entries | 1 | 551,952 | 465,864 | 5,519.52 | 4,658.64 |
| hash-set | retained | 100 | clear_step32 | 32 / entries | 1 | 301,817 | 215,729 | 9,431.78 | 6,741.53 |
| hash-set | retained | 100 | contains_hit_batch32 | 32 / keys | 1 | 195,509 | 110,266 | 6,109.66 | 3,445.81 |
| hash-set | retained | 100 | contains_hit_single | 1 / calls | 1 | 99,499 | 14,225 | 99,499 | 14,225 |
| hash-set | retained | 100 | contains_miss_batch32 | 32 / keys | 1 | 177,493 | 92,250 | 5,546.66 | 2,882.81 |
| hash-set | retained | 100 | contains_miss_single | 1 / calls | 1 | 98,768 | 13,494 | 98,768 | 13,494 |
| hash-set | retained | 100 | extend_mixed32 | 32 / entries | 1 | 551,435 | 465,818 | 17,232.34 | 14,556.81 |
| hash-set | retained | 100 | find_hit | 1 / calls | 1 | 118,970 | 33,696 | 118,970 | 33,696 |
| hash-set | retained | 100 | find_miss | 1 / calls | 1 | 321,587 | 236,313 | 321,587 | 236,313 |
| hash-set | retained | 100 | fold_full | 100 / entries | 1 | 320,848 | 235,574 | 3,208.48 | 2,355.74 |
| hash-set | retained | 100 | for_each_full | 100 / entries | 1 | 321,731 | 236,457 | 3,217.31 | 2,364.57 |
| hash-set | retained | 100 | get_hit_single | 1 / calls | 1 | 99,579 | 14,305 | 99,579 | 14,305 |
| hash-set | retained | 100 | get_miss_single | 1 / calls | 1 | 98,777 | 13,503 | 98,777 | 13,503 |
| hash-set | retained | 100 | insert_existing_single | 1 / calls | 1 | 102,611 | 16,849 | 102,611 | 16,849 |
| hash-set | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 724,504 | 638,773 | 22,640.75 | 19,961.66 |
| hash-set | retained | 100 | insert_new_single | 1 / calls | 1 | 196,981 | 111,219 | 196,981 | 111,219 |
| hash-set | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 197,840 | 112,078 | 197,840 | 112,078 |
| hash-set | retained | 100 | is_empty | 1 / calls | 1 | 95,097 | 10,207 | 95,097 | 10,207 |
| hash-set | retained | 100 | iter_full | 100 / entries | 1 | 321,656 | 236,382 | 3,216.56 | 2,363.82 |
| hash-set | retained | 100 | iter_prefix32 | 32 / entries | 1 | 181,716 | 96,463 | 5,678.62 | 3,014.47 |
| hash-set | retained | 100 | len | 1 / calls | 1 | 95,106 | 10,216 | 95,106 | 10,216 |
| hash-set | retained | 100 | new_empty | 1 / calls | 1 | 246,557 | 159,294 | 246,557 | 159,294 |
| hash-set | retained | 100 | populate | 100 / entry | 1 | 2,031,092 | 1,944,890 | 20,310.92 | 19,448.90 |
| hash-set | retained | 100 | remove_hit_single | 1 / calls | 1 | 190,636 | 104,874 | 190,636 | 104,874 |
| hash-set | retained | 100 | remove_miss_single | 1 / calls | 1 | 101,685 | 15,923 | 101,685 | 15,923 |
| hash-set | retained | 100 | storage | 1 / calls | 1 | 94,291 | 9,401 | 94,291 | 9,401 |
| hash-set | retained | 100 | take_hit_single | 1 / calls | 1 | 193,660 | 107,898 | 193,660 | 107,898 |
| hash-set | retained | 100 | take_miss_single | 1 / calls | 1 | 98,051 | 12,289 | 98,051 | 12,289 |
| hash-set | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 551,365 | 465,748 | 17,230.16 | 14,554.62 |
| hash-set | retained | 100 | try_next_full | 100 / entries | 1 | 320,666 | 235,392 | 3,206.66 | 2,353.92 |
| hash-set | retained | 10,000 | all_false | 1 / calls | 1 | 523,310 | 438,036 | 523,310 | 438,036 |
| hash-set | retained | 10,000 | all_true | 1 / calls | 1 | 29,762,580 | 29,677,306 | 29,762,580 | 29,677,306 |
| hash-set | retained | 10,000 | any_false | 1 / calls | 1 | 29,772,522 | 29,687,248 | 29,772,522 | 29,687,248 |
| hash-set | retained | 10,000 | any_true | 1 / calls | 1 | 19,553,873 | 19,468,599 | 19,553,873 | 19,468,599 |
| hash-set | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 111,676,310 | 110,815,430 | 11,167.63 | 11,081.54 |
| hash-set | retained | 10,000 | clear_step32 | 32 / entries | 1 | 3,253,011 | 3,166,923 | 101,656.59 | 98,966.34 |
| hash-set | retained | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 2,624,894 | 2,539,765 | 82,027.94 | 79,367.66 |
| hash-set | retained | 10,000 | contains_hit_single | 1 / calls | 1 | 340,289 | 255,015 | 340,289 | 255,015 |
| hash-set | retained | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 1,883,167 | 1,798,038 | 58,848.97 | 56,188.69 |
| hash-set | retained | 10,000 | contains_miss_single | 1 / calls | 1 | 259,768 | 174,494 | 259,768 | 174,494 |
| hash-set | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,706,539 | 3,620,419 | 115,829.34 | 113,138.09 |
| hash-set | retained | 10,000 | find_hit | 1 / calls | 1 | 19,553,878 | 19,468,604 | 19,553,878 | 19,468,604 |
| hash-set | retained | 10,000 | find_miss | 1 / calls | 1 | 29,772,530 | 29,687,256 | 29,772,530 | 29,687,256 |
| hash-set | retained | 10,000 | fold_full | 10,000 / entries | 1 | 29,761,771 | 29,676,497 | 2,976.18 | 2,967.65 |
| hash-set | retained | 10,000 | for_each_full | 10,000 / entries | 1 | 29,841,854 | 29,756,580 | 2,984.19 | 2,975.66 |
| hash-set | retained | 10,000 | get_hit_single | 1 / calls | 1 | 340,369 | 255,095 | 340,369 | 255,095 |
| hash-set | retained | 10,000 | get_miss_single | 1 / calls | 1 | 259,777 | 174,503 | 259,777 | 174,503 |
| hash-set | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 345,618 | 259,856 | 345,618 | 259,856 |
| hash-set | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,597,180 | 4,511,206 | 143,661.88 | 140,975.19 |
| hash-set | retained | 10,000 | insert_new_single | 1 / calls | 1 | 600,488 | 514,726 | 600,488 | 514,726 |
| hash-set | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 600,777 | 515,015 | 600,777 | 515,015 |
| hash-set | retained | 10,000 | is_empty | 1 / calls | 1 | 95,217 | 10,327 | 95,217 | 10,327 |
| hash-set | retained | 10,000 | iter_full | 10,000 / entries | 1 | 29,911,079 | 29,825,805 | 2,991.11 | 2,982.58 |
| hash-set | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,644,649 | 1,559,375 | 51,395.28 | 48,730.47 |
| hash-set | retained | 10,000 | len | 1 / calls | 1 | 95,226 | 10,336 | 95,226 | 10,336 |
| hash-set | retained | 10,000 | new_empty | 1 / calls | 1 | 732,059 | 644,796 | 732,059 | 644,796 |
| hash-set | retained | 10,000 | populate | 10,000 / entry | 20 | 287,279,264 | 285,556,588 | 28,727.93 | 28,555.66 |
| hash-set | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 692,337 | 606,249 | 692,337 | 606,249 |
| hash-set | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 265,417 | 179,655 | 265,417 | 179,655 |
| hash-set | retained | 10,000 | storage | 1 / calls | 1 | 94,291 | 9,401 | 94,291 | 9,401 |
| hash-set | retained | 10,000 | take_hit_single | 1 / calls | 1 | 696,157 | 610,069 | 696,157 | 610,069 |
| hash-set | retained | 10,000 | take_miss_single | 1 / calls | 1 | 259,057 | 173,295 | 259,057 | 173,295 |
| hash-set | retained | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,705,159 | 3,619,071 | 115,786.22 | 113,095.97 |
| hash-set | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 29,811,089 | 29,725,815 | 2,981.11 | 2,972.58 |
| hash-set | retained | 100,000 | all_false | 1 / calls | 1 | 439,624 | 354,350 | 439,624 | 354,350 |
| hash-set | retained | 100,000 | all_true | 1 / calls | 1 | 331,479,178 | 331,393,904 | 331,479,178 | 331,393,904 |
| hash-set | retained | 100,000 | any_false | 1 / calls | 1 | 331,579,120 | 331,493,846 | 331,579,120 | 331,493,846 |
| hash-set | retained | 100,000 | any_true | 1 / calls | 1 | 109,804,171 | 109,718,897 | 109,804,171 | 109,718,897 |
| hash-set | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 6,599,192,702 | 6,590,756,078 | 65,991.93 | 65,907.56 |
| hash-set | retained | 100,000 | clear_step32 | 32 / entries | 1 | 5,344,637 | 5,258,549 | 167,019.91 | 164,329.66 |
| hash-set | retained | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 6,640,516 | 6,555,387 | 207,516.12 | 204,855.84 |
| hash-set | retained | 100,000 | contains_hit_single | 1 / calls | 1 | 420,789 | 335,515 | 420,789 | 335,515 |
| hash-set | retained | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 4,136,029 | 4,050,900 | 129,250.91 | 126,590.62 |
| hash-set | retained | 100,000 | contains_miss_single | 1 / calls | 1 | 340,184 | 254,910 | 340,184 | 254,910 |
| hash-set | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 7,286,694 | 7,200,574 | 227,709.19 | 225,017.94 |
| hash-set | retained | 100,000 | find_hit | 1 / calls | 1 | 109,804,176 | 109,718,902 | 109,804,176 | 109,718,902 |
| hash-set | retained | 100,000 | find_miss | 1 / calls | 1 | 331,579,128 | 331,493,854 | 331,579,128 | 331,493,854 |
| hash-set | retained | 100,000 | fold_full | 100,000 / entries | 1 | 331,478,369 | 331,393,095 | 3,314.78 | 3,313.93 |
| hash-set | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 332,278,452 | 332,193,178 | 3,322.78 | 3,321.93 |
| hash-set | retained | 100,000 | get_hit_single | 1 / calls | 1 | 420,869 | 335,595 | 420,869 | 335,595 |
| hash-set | retained | 100,000 | get_miss_single | 1 / calls | 1 | 340,193 | 254,919 | 340,193 | 254,919 |
| hash-set | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 427,785 | 342,023 | 427,785 | 342,023 |
| hash-set | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,539,471 | 7,453,497 | 235,608.47 | 232,921.78 |
| hash-set | retained | 100,000 | insert_new_single | 1 / calls | 1 | 682,643 | 596,881 | 682,643 | 596,881 |
| hash-set | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 831,744 | 745,524 | 831,744 | 745,524 |
| hash-set | retained | 100,000 | is_empty | 1 / calls | 1 | 95,217 | 10,327 | 95,217 | 10,327 |
| hash-set | retained | 100,000 | iter_full | 100,000 / entries | 1 | 332,977,677 | 332,892,403 | 3,329.78 | 3,328.92 |
| hash-set | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,693,021 | 2,607,747 | 84,156.91 | 81,492.09 |
| hash-set | retained | 100,000 | len | 1 / calls | 1 | 95,226 | 10,336 | 95,226 | 10,336 |
| hash-set | retained | 100,000 | new_empty | 1 / calls | 1 | 566,422 | 479,159 | 566,422 | 479,159 |
| hash-set | retained | 100,000 | populate | 100,000 / entry | 196 | 6,272,425,082 | 6,255,542,847 | 62,724.25 | 62,555.43 |
| hash-set | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 676,476 | 590,714 | 676,476 | 590,714 |
| hash-set | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 347,083 | 261,321 | 347,083 | 261,321 |
| hash-set | retained | 100,000 | storage | 1 / calls | 1 | 94,291 | 9,401 | 94,291 | 9,401 |
| hash-set | retained | 100,000 | take_hit_single | 1 / calls | 1 | 680,799 | 595,037 | 680,799 | 595,037 |
| hash-set | retained | 100,000 | take_miss_single | 1 / calls | 1 | 339,476 | 253,714 | 339,476 | 253,714 |
| hash-set | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 7,287,809 | 7,201,721 | 227,744.03 | 225,053.78 |
| hash-set | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 331,977,687 | 331,892,413 | 3,319.78 | 3,318.92 |
| hash-set | stable | 100 | all_false | 1 / calls | 1 | 193,450 | 107,840 | 193,450 | 107,840 |
| hash-set | stable | 100 | all_true | 1 / calls | 1 | 435,986 | 350,376 | 435,986 | 350,376 |
| hash-set | stable | 100 | any_false | 1 / calls | 1 | 436,028 | 350,418 | 436,028 | 350,418 |
| hash-set | stable | 100 | any_true | 1 / calls | 1 | 204,405 | 118,795 | 204,405 | 118,795 |
| hash-set | stable | 100 | clear_all_bounded | 100 / entries | 1 | 695,747 | 609,323 | 6,957.47 | 6,093.23 |
| hash-set | stable | 100 | clear_step32 | 32 / entries | 1 | 458,898 | 372,474 | 14,340.56 | 11,639.81 |
| hash-set | stable | 100 | contains_hit_batch32 | 32 / keys | 1 | 311,980 | 226,401 | 9,749.38 | 7,075.03 |
| hash-set | stable | 100 | contains_hit_single | 1 / calls | 1 | 183,417 | 97,807 | 183,417 | 97,807 |
| hash-set | stable | 100 | contains_miss_batch32 | 32 / keys | 1 | 289,644 | 204,065 | 9,051.38 | 6,377.03 |
| hash-set | stable | 100 | contains_miss_single | 1 / calls | 1 | 182,551 | 96,941 | 182,551 | 96,941 |
| hash-set | stable | 100 | extend_mixed32 | 32 / entries | 1 | 737,851 | 651,898 | 23,057.84 | 20,371.81 |
| hash-set | stable | 100 | find_hit | 1 / calls | 1 | 204,410 | 118,800 | 204,410 | 118,800 |
| hash-set | stable | 100 | find_miss | 1 / calls | 1 | 436,036 | 350,426 | 436,036 | 350,426 |
| hash-set | stable | 100 | fold_full | 100 / entries | 1 | 435,297 | 349,687 | 4,352.97 | 3,496.87 |
| hash-set | stable | 100 | for_each_full | 100 / entries | 1 | 436,180 | 350,570 | 4,361.80 | 3,505.70 |
| hash-set | stable | 100 | get_hit_single | 1 / calls | 1 | 183,497 | 97,887 | 183,497 | 97,887 |
| hash-set | stable | 100 | get_miss_single | 1 / calls | 1 | 182,560 | 96,950 | 182,560 | 96,950 |
| hash-set | stable | 100 | insert_existing_single | 1 / calls | 1 | 186,693 | 100,595 | 186,693 | 100,595 |
| hash-set | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 890,690 | 804,623 | 27,834.06 | 25,144.47 |
| hash-set | stable | 100 | insert_new_single | 1 / calls | 1 | 359,847 | 273,749 | 359,847 | 273,749 |
| hash-set | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 360,757 | 274,659 | 360,757 | 274,659 |
| hash-set | stable | 100 | is_empty | 1 / calls | 1 | 96,118 | 10,892 | 96,118 | 10,892 |
| hash-set | stable | 100 | iter_full | 100 / entries | 1 | 436,105 | 350,495 | 4,361.05 | 3,504.95 |
| hash-set | stable | 100 | iter_prefix32 | 32 / entries | 1 | 274,140 | 188,411 | 8,566.88 | 5,887.84 |
| hash-set | stable | 100 | len | 1 / calls | 1 | 96,127 | 10,901 | 96,127 | 10,901 |
| hash-set | stable | 100 | new_empty | 1 / calls | 1 | 399,000 | 311,401 | 399,000 | 311,401 |
| hash-set | stable | 100 | populate | 100 / entry | 1 | 2,068,563 | 1,982,137 | 20,685.63 | 19,821.37 |
| hash-set | stable | 100 | remove_hit_single | 1 / calls | 1 | 354,134 | 268,036 | 354,134 | 268,036 |
| hash-set | stable | 100 | remove_miss_single | 1 / calls | 1 | 185,632 | 99,534 | 185,632 | 99,534 |
| hash-set | stable | 100 | storage | 1 / calls | 1 | 95,312 | 10,086 | 95,312 | 10,086 |
| hash-set | stable | 100 | take_hit_single | 1 / calls | 1 | 358,202 | 272,104 | 358,202 | 272,104 |
| hash-set | stable | 100 | take_miss_single | 1 / calls | 1 | 181,998 | 95,900 | 181,998 | 95,900 |
| hash-set | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 737,752 | 651,799 | 23,054.75 | 20,368.72 |
| hash-set | stable | 100 | try_next_full | 100 / entries | 1 | 435,115 | 349,505 | 4,351.15 | 3,495.05 |
| hash-set | stable | 10,000 | all_false | 1 / calls | 1 | 448,027 | 362,531 | 448,027 | 362,531 |
| hash-set | stable | 10,000 | all_true | 1 / calls | 1 | 34,036,267 | 33,950,771 | 34,036,267 | 33,950,771 |
| hash-set | stable | 10,000 | any_false | 1 / calls | 1 | 34,046,209 | 33,960,713 | 34,046,209 | 33,960,713 |
| hash-set | stable | 10,000 | any_true | 1 / calls | 1 | 22,227,741 | 22,142,245 | 22,227,741 | 22,142,245 |
| hash-set | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 110,520,402 | 109,657,197 | 11,052.04 | 10,965.72 |
| hash-set | stable | 10,000 | clear_step32 | 32 / entries | 1 | 3,717,978 | 3,631,657 | 116,186.81 | 113,489.28 |
| hash-set | stable | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 773,211 | 687,736 | 24,162.84 | 21,491.75 |
| hash-set | stable | 10,000 | contains_hit_single | 1 / calls | 1 | 184,956 | 99,460 | 184,956 | 99,460 |
| hash-set | stable | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 665,703 | 580,228 | 20,803.22 | 18,132.12 |
| hash-set | stable | 10,000 | contains_miss_single | 1 / calls | 1 | 184,300 | 98,804 | 184,300 | 98,804 |
| hash-set | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,200,837 | 3,114,371 | 100,026.16 | 97,324.09 |
| hash-set | stable | 10,000 | find_hit | 1 / calls | 1 | 22,227,746 | 22,142,250 | 22,227,746 | 22,142,250 |
| hash-set | stable | 10,000 | find_miss | 1 / calls | 1 | 34,046,217 | 33,960,721 | 34,046,217 | 33,960,721 |
| hash-set | stable | 10,000 | fold_full | 10,000 / entries | 1 | 34,035,692 | 33,950,082 | 3,403.57 | 3,395.01 |
| hash-set | stable | 10,000 | for_each_full | 10,000 / entries | 1 | 34,115,775 | 34,030,165 | 3,411.58 | 3,403.02 |
| hash-set | stable | 10,000 | get_hit_single | 1 / calls | 1 | 185,036 | 99,540 | 185,036 | 99,540 |
| hash-set | stable | 10,000 | get_miss_single | 1 / calls | 1 | 184,309 | 98,813 | 184,309 | 98,813 |
| hash-set | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 190,449 | 104,465 | 190,449 | 104,465 |
| hash-set | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,314,370 | 4,228,018 | 134,824.06 | 132,125.56 |
| hash-set | stable | 10,000 | insert_new_single | 1 / calls | 1 | 603,878 | 517,894 | 603,878 | 517,894 |
| hash-set | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 604,392 | 518,408 | 604,392 | 518,408 |
| hash-set | stable | 10,000 | is_empty | 1 / calls | 1 | 96,238 | 11,012 | 96,238 | 11,012 |
| hash-set | stable | 10,000 | iter_full | 10,000 / entries | 1 | 34,185,000 | 34,099,390 | 3,418.50 | 3,409.94 |
| hash-set | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,822,958 | 1,737,493 | 56,967.44 | 54,296.66 |
| hash-set | stable | 10,000 | len | 1 / calls | 1 | 96,247 | 11,021 | 96,247 | 11,021 |
| hash-set | stable | 10,000 | new_empty | 1 / calls | 1 | 399,004 | 311,405 | 399,004 | 311,405 |
| hash-set | stable | 10,000 | populate | 10,000 / entry | 20 | 297,692,347 | 295,962,570 | 29,769.23 | 29,596.26 |
| hash-set | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 697,246 | 610,925 | 697,246 | 610,925 |
| hash-set | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 190,113 | 104,129 | 190,113 | 104,129 |
| hash-set | stable | 10,000 | storage | 1 / calls | 1 | 95,312 | 10,086 | 95,312 | 10,086 |
| hash-set | stable | 10,000 | take_hit_single | 1 / calls | 1 | 703,084 | 616,763 | 703,084 | 616,763 |
| hash-set | stable | 10,000 | take_miss_single | 1 / calls | 1 | 183,753 | 97,769 | 183,753 | 97,769 |
| hash-set | stable | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,192,449 | 3,106,128 | 99,764.03 | 97,066.50 |
| hash-set | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 34,085,010 | 33,999,400 | 3,408.50 | 3,399.94 |
| hash-set | stable | 100,000 | all_false | 1 / calls | 1 | 283,885 | 198,389 | 283,885 | 198,389 |
| hash-set | stable | 100,000 | all_true | 1 / calls | 1 | 380,166,659 | 380,081,163 | 380,166,659 | 380,081,163 |
| hash-set | stable | 100,000 | any_false | 1 / calls | 1 | 380,266,601 | 380,181,105 | 380,266,601 | 380,181,105 |
| hash-set | stable | 100,000 | any_true | 1 / calls | 1 | 122,034,268 | 121,948,772 | 122,034,268 | 121,948,772 |
| hash-set | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 6,577,096,088 | 6,568,636,514 | 65,770.96 | 65,686.37 |
| hash-set | stable | 100,000 | clear_step32 | 32 / entries | 1 | 5,650,460 | 5,564,139 | 176,576.88 | 173,879.34 |
| hash-set | stable | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 884,417 | 798,942 | 27,638.03 | 24,966.94 |
| hash-set | stable | 100,000 | contains_hit_single | 1 / calls | 1 | 185,943 | 100,447 | 185,943 | 100,447 |
| hash-set | stable | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 691,714 | 606,239 | 21,616.06 | 18,944.97 |
| hash-set | stable | 100,000 | contains_miss_single | 1 / calls | 1 | 185,203 | 99,707 | 185,203 | 99,707 |
| hash-set | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 3,834,024 | 3,747,558 | 119,813.25 | 117,111.19 |
| hash-set | stable | 100,000 | find_hit | 1 / calls | 1 | 122,034,273 | 121,948,777 | 122,034,273 | 121,948,777 |
| hash-set | stable | 100,000 | find_miss | 1 / calls | 1 | 380,266,609 | 380,181,113 | 380,266,609 | 380,181,113 |
| hash-set | stable | 100,000 | fold_full | 100,000 / entries | 1 | 380,166,084 | 380,080,474 | 3,801.66 | 3,800.80 |
| hash-set | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 380,966,167 | 380,880,557 | 3,809.66 | 3,808.81 |
| hash-set | stable | 100,000 | get_hit_single | 1 / calls | 1 | 186,023 | 100,527 | 186,023 | 100,527 |
| hash-set | stable | 100,000 | get_miss_single | 1 / calls | 1 | 185,212 | 99,716 | 185,212 | 99,716 |
| hash-set | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 193,103 | 107,119 | 193,103 | 107,119 |
| hash-set | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,711,881 | 6,625,529 | 209,746.28 | 207,047.78 |
| hash-set | stable | 100,000 | insert_new_single | 1 / calls | 1 | 766,745 | 680,761 | 766,745 | 680,761 |
| hash-set | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,068,549 | 982,096 | 1,068,549 | 982,096 |
| hash-set | stable | 100,000 | is_empty | 1 / calls | 1 | 96,238 | 11,012 | 96,238 | 11,012 |
| hash-set | stable | 100,000 | iter_full | 100,000 / entries | 1 | 381,665,392 | 381,579,782 | 3,816.65 | 3,815.80 |
| hash-set | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,631,393 | 2,545,928 | 82,231.03 | 79,560.25 |
| hash-set | stable | 100,000 | len | 1 / calls | 1 | 96,247 | 11,021 | 96,247 | 11,021 |
| hash-set | stable | 100,000 | new_empty | 1 / calls | 1 | 399,004 | 311,405 | 399,004 | 311,405 |
| hash-set | stable | 100,000 | populate | 100,000 / entry | 196 | 6,404,244,676 | 6,387,292,544 | 64,042.45 | 63,872.93 |
| hash-set | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 680,886 | 594,902 | 680,886 | 594,902 |
| hash-set | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 192,266 | 106,282 | 192,266 | 106,282 |
| hash-set | stable | 100,000 | storage | 1 / calls | 1 | 95,312 | 10,086 | 95,312 | 10,086 |
| hash-set | stable | 100,000 | take_hit_single | 1 / calls | 1 | 847,714 | 761,730 | 847,714 | 761,730 |
| hash-set | stable | 100,000 | take_miss_single | 1 / calls | 1 | 184,659 | 98,675 | 184,659 | 98,675 |
| hash-set | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 3,830,153 | 3,743,832 | 119,692.28 | 116,994.75 |
| hash-set | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 380,665,402 | 380,579,792 | 3,806.65 | 3,805.80 |
| history-ring | retained | 100 | capacity | 1 / call | 1 | 95,079 | 10,189 | 95,079 | 10,189 |
| history-ring | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 170,977 | 86,087 | 5,343.03 | 2,690.22 |
| history-ring | retained | 100 | get_hit_single | 1 / entry | 1 | 97,071 | 12,181 | 97,071 | 12,181 |
| history-ring | retained | 100 | get_miss_single | 1 / entry | 1 | 95,366 | 10,476 | 95,366 | 10,476 |
| history-ring | retained | 100 | is_empty | 1 / call | 1 | 95,027 | 10,137 | 95,027 | 10,137 |
| history-ring | retained | 100 | iter_all_false | 51 / entry | 1 | 123,099 | 38,209 | 2,413.71 | 749.20 |
| history-ring | retained | 100 | iter_all_true | 100 / entry | 1 | 148,028 | 63,138 | 1,480.28 | 631.38 |
| history-ring | retained | 100 | iter_any_hit | 51 / entry | 1 | 123,092 | 38,202 | 2,413.57 | 749.06 |
| history-ring | retained | 100 | iter_any_miss | 100 / entry | 1 | 148,021 | 63,131 | 1,480.21 | 631.31 |
| history-ring | retained | 100 | iter_find_middle | 51 / entry | 1 | 123,114 | 38,224 | 2,414 | 749.49 |
| history-ring | retained | 100 | iter_find_miss | 100 / entry | 1 | 148,043 | 63,153 | 1,480.43 | 631.53 |
| history-ring | retained | 100 | iter_from_end | 1 / call | 1 | 96,008 | 11,118 | 96,008 | 11,118 |
| history-ring | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 112,668 | 27,778 | 3,520.88 | 868.06 |
| history-ring | retained | 100 | iter_full | 100 / entry | 1 | 146,225 | 61,335 | 1,462.25 | 613.35 |
| history-ring | retained | 100 | iter_prefix32 | 32 / entry | 1 | 112,002 | 27,112 | 3,500.06 | 847.25 |
| history-ring | retained | 100 | iter_read_page32 | 32 / entry | 1 | 102,148 | 17,258 | 3,192.12 | 539.31 |
| history-ring | retained | 100 | iter_remaining | 1 / call | 1 | 96,909 | 12,019 | 96,909 | 12,019 |
| history-ring | retained | 100 | iter_size_hint | 1 / call | 1 | 96,624 | 11,734 | 96,624 | 11,734 |
| history-ring | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 146,008 | 61,118 | 1,460.08 | 611.18 |
| history-ring | retained | 100 | iter_try_next32 | 32 / entry | 1 | 112,087 | 27,197 | 3,502.72 | 849.91 |
| history-ring | retained | 100 | len | 1 / call | 1 | 95,034 | 10,144 | 95,034 | 10,144 |
| history-ring | retained | 100 | next_sequence | 1 / call | 1 | 95,146 | 10,256 | 95,146 | 10,256 |
| history-ring | retained | 100 | oldest_sequence | 1 / call | 1 | 95,155 | 10,265 | 95,155 | 10,265 |
| history-ring | retained | 100 | populate | 100 / entry | 1 | 587,746 | 502,352 | 5,877.46 | 5,023.52 |
| history-ring | retained | 100 | push_overwrite_batch32 | 32 / entry | 1 | 323,736 | 238,214 | 10,116.75 | 7,444.19 |
| history-ring | retained | 100 | push_overwrite_single | 1 / entry | 1 | 178,530 | 93,008 | 178,530 | 93,008 |
| history-ring | retained | 100 | read_page_end | 1 / call | 1 | 96,377 | 11,487 | 96,377 | 11,487 |
| history-ring | retained | 100 | read_page_middle32 | 32 / entry | 1 | 102,322 | 17,432 | 3,197.56 | 544.75 |
| history-ring | retained | 100 | read_page_tail32 | 8 / entry | 1 | 98,884 | 13,994 | 12,360.50 | 1,749.25 |
| history-ring | retained | 10,000 | capacity | 1 / call | 1 | 95,199 | 10,309 | 95,199 | 10,309 |
| history-ring | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 347,093 | 262,203 | 10,846.66 | 8,193.84 |
| history-ring | retained | 10,000 | get_hit_single | 1 / entry | 1 | 177,433 | 92,543 | 177,433 | 92,543 |
| history-ring | retained | 10,000 | get_miss_single | 1 / entry | 1 | 95,366 | 10,476 | 95,366 | 10,476 |
| history-ring | retained | 10,000 | is_empty | 1 / call | 1 | 95,147 | 10,257 | 95,147 | 10,257 |
| history-ring | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 2,742,471 | 2,657,581 | 548.38 | 531.41 |
| history-ring | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 5,387,190 | 5,302,300 | 538.72 | 530.23 |
| history-ring | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 2,742,464 | 2,657,574 | 548.38 | 531.41 |
| history-ring | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 5,387,183 | 5,302,293 | 538.72 | 530.23 |
| history-ring | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 2,742,486 | 2,657,596 | 548.39 | 531.41 |
| history-ring | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 5,387,205 | 5,302,315 | 538.72 | 530.23 |
| history-ring | retained | 10,000 | iter_from_end | 1 / call | 1 | 96,008 | 11,118 | 96,008 | 11,118 |
| history-ring | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 193,030 | 108,140 | 6,032.19 | 3,379.38 |
| history-ring | retained | 10,000 | iter_full | 10,000 / entry | 1 | 5,296,287 | 5,211,397 | 529.63 | 521.14 |
| history-ring | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 112,002 | 27,112 | 3,500.06 | 847.25 |
| history-ring | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 182,423 | 97,533 | 5,700.72 | 3,047.91 |
| history-ring | retained | 10,000 | iter_remaining | 1 / call | 1 | 177,271 | 92,381 | 177,271 | 92,381 |
| history-ring | retained | 10,000 | iter_size_hint | 1 / call | 1 | 176,986 | 92,096 | 176,986 | 92,096 |
| history-ring | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 5,187,170 | 5,102,280 | 518.72 | 510.23 |
| history-ring | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 192,449 | 107,559 | 6,014.03 | 3,361.22 |
| history-ring | retained | 10,000 | len | 1 / call | 1 | 95,154 | 10,264 | 95,154 | 10,264 |
| history-ring | retained | 10,000 | next_sequence | 1 / call | 1 | 95,146 | 10,256 | 95,146 | 10,256 |
| history-ring | retained | 10,000 | oldest_sequence | 1 / call | 1 | 95,155 | 10,265 | 95,155 | 10,265 |
| history-ring | retained | 10,000 | populate | 10,000 / entry | 20 | 45,467,479 | 43,759,721 | 4,546.75 | 4,375.97 |
| history-ring | retained | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 487,983 | 402,461 | 15,249.47 | 12,576.91 |
| history-ring | retained | 10,000 | push_overwrite_single | 1 / entry | 1 | 347,943 | 262,421 | 347,943 | 262,421 |
| history-ring | retained | 10,000 | read_page_end | 1 / call | 1 | 96,377 | 11,487 | 96,377 | 11,487 |
| history-ring | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 182,597 | 97,707 | 5,706.16 | 3,053.34 |
| history-ring | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 178,884 | 93,994 | 22,360.50 | 11,749.25 |
| history-ring | retained | 100,000 | capacity | 1 / call | 1 | 95,199 | 10,309 | 95,199 | 10,309 |
| history-ring | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,397,953 | 1,313,063 | 43,686.03 | 41,033.22 |
| history-ring | retained | 100,000 | get_hit_single | 1 / entry | 1 | 257,795 | 172,905 | 257,795 | 172,905 |
| history-ring | retained | 100,000 | get_miss_single | 1 / entry | 1 | 95,366 | 10,476 | 95,366 | 10,476 |
| history-ring | retained | 100,000 | is_empty | 1 / call | 1 | 95,147 | 10,257 | 95,147 | 10,257 |
| history-ring | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,310,597 | 26,225,707 | 526.20 | 524.50 |
| history-ring | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,603,024 | 52,518,134 | 526.03 | 525.18 |
| history-ring | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,310,590 | 26,225,700 | 526.20 | 524.50 |
| history-ring | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,603,017 | 52,518,127 | 526.03 | 525.18 |
| history-ring | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,310,612 | 26,225,722 | 526.20 | 524.50 |
| history-ring | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,603,039 | 52,518,149 | 526.03 | 525.18 |
| history-ring | retained | 100,000 | iter_from_end | 1 / call | 1 | 96,008 | 11,118 | 96,008 | 11,118 |
| history-ring | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 273,392 | 188,502 | 8,543.50 | 5,890.69 |
| history-ring | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,702,121 | 51,617,231 | 517.02 | 516.17 |
| history-ring | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 112,002 | 27,112 | 3,500.06 | 847.25 |
| history-ring | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 262,343 | 177,453 | 8,198.22 | 5,545.41 |
| history-ring | retained | 100,000 | iter_remaining | 1 / call | 1 | 257,633 | 172,743 | 257,633 | 172,743 |
| history-ring | retained | 100,000 | iter_size_hint | 1 / call | 1 | 257,348 | 172,458 | 257,348 | 172,458 |
| history-ring | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,603,004 | 50,518,114 | 506.03 | 505.18 |
| history-ring | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 272,811 | 187,921 | 8,525.34 | 5,872.53 |
| history-ring | retained | 100,000 | len | 1 / call | 1 | 95,154 | 10,264 | 95,154 | 10,264 |
| history-ring | retained | 100,000 | next_sequence | 1 / call | 1 | 95,146 | 10,256 | 95,146 | 10,256 |
| history-ring | retained | 100,000 | oldest_sequence | 1 / call | 1 | 95,155 | 10,265 | 95,155 | 10,265 |
| history-ring | retained | 100,000 | populate | 100,000 / entry | 196 | 484,766,001 | 468,030,307 | 4,847.66 | 4,680.30 |
| history-ring | retained | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 647,230 | 561,708 | 20,225.94 | 17,553.38 |
| history-ring | retained | 100,000 | push_overwrite_single | 1 / entry | 1 | 338,530 | 253,008 | 338,530 | 253,008 |
| history-ring | retained | 100,000 | read_page_end | 1 / call | 1 | 96,377 | 11,487 | 96,377 | 11,487 |
| history-ring | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 262,517 | 177,627 | 8,203.66 | 5,550.84 |
| history-ring | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 178,884 | 93,994 | 22,360.50 | 11,749.25 |
| history-ring | stable | 100 | capacity | 1 / call | 1 | 95,947 | 10,835 | 95,947 | 10,835 |
| history-ring | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 251,540 | 166,314 | 7,860.62 | 5,197.31 |
| history-ring | stable | 100 | get_hit_single | 1 / entry | 1 | 177,755 | 92,643 | 177,755 | 92,643 |
| history-ring | stable | 100 | get_miss_single | 1 / entry | 1 | 96,123 | 11,011 | 96,123 | 11,011 |
| history-ring | stable | 100 | is_empty | 1 / call | 1 | 95,895 | 10,783 | 95,895 | 10,783 |
| history-ring | stable | 100 | iter_all_false | 51 / entry | 1 | 208,845 | 123,733 | 4,095 | 2,426.14 |
| history-ring | stable | 100 | iter_all_true | 100 / entry | 1 | 238,733 | 153,621 | 2,387.33 | 1,536.21 |
| history-ring | stable | 100 | iter_any_hit | 51 / entry | 1 | 208,838 | 123,726 | 4,094.86 | 2,426 |
| history-ring | stable | 100 | iter_any_miss | 100 / entry | 1 | 238,726 | 153,614 | 2,387.26 | 1,536.14 |
| history-ring | stable | 100 | iter_find_middle | 51 / entry | 1 | 208,856 | 123,735 | 4,095.22 | 2,426.18 |
| history-ring | stable | 100 | iter_find_miss | 100 / entry | 1 | 238,744 | 153,623 | 2,387.44 | 1,536.23 |
| history-ring | stable | 100 | iter_from_end | 1 / call | 1 | 176,902 | 91,676 | 176,902 | 91,676 |
| history-ring | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 196,682 | 111,456 | 6,146.31 | 3,483 |
| history-ring | stable | 100 | iter_full | 100 / entry | 1 | 237,155 | 151,929 | 2,371.55 | 1,519.29 |
| history-ring | stable | 100 | iter_prefix32 | 32 / entry | 1 | 196,104 | 110,878 | 6,128.25 | 3,464.94 |
| history-ring | stable | 100 | iter_read_page32 | 32 / entry | 1 | 184,699 | 99,479 | 5,771.84 | 3,108.72 |
| history-ring | stable | 100 | iter_remaining | 1 / call | 1 | 177,490 | 92,378 | 177,490 | 92,378 |
| history-ring | stable | 100 | iter_size_hint | 1 / call | 1 | 177,430 | 92,204 | 177,430 | 92,204 |
| history-ring | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 236,713 | 151,601 | 2,367.13 | 1,516.01 |
| history-ring | stable | 100 | iter_try_next32 | 32 / entry | 1 | 196,101 | 110,875 | 6,128.16 | 3,464.84 |
| history-ring | stable | 100 | len | 1 / call | 1 | 95,902 | 10,790 | 95,902 | 10,790 |
| history-ring | stable | 100 | next_sequence | 1 / call | 1 | 95,903 | 10,791 | 95,903 | 10,791 |
| history-ring | stable | 100 | oldest_sequence | 1 / call | 1 | 95,912 | 10,800 | 95,912 | 10,800 |
| history-ring | stable | 100 | populate | 100 / entry | 1 | 722,907 | 637,177 | 7,229.07 | 6,371.77 |
| history-ring | stable | 100 | push_overwrite_batch32 | 32 / entry | 1 | 475,205 | 389,347 | 14,850.16 | 12,167.09 |
| history-ring | stable | 100 | push_overwrite_single | 1 / entry | 1 | 339,200 | 253,456 | 339,200 | 253,456 |
| history-ring | stable | 100 | read_page_end | 1 / call | 1 | 177,271 | 92,045 | 177,271 | 92,045 |
| history-ring | stable | 100 | read_page_middle32 | 32 / entry | 1 | 184,873 | 99,653 | 5,777.28 | 3,114.16 |
| history-ring | stable | 100 | read_page_tail32 | 8 / entry | 1 | 179,708 | 94,495 | 22,463.50 | 11,811.88 |
| history-ring | stable | 10,000 | capacity | 1 / call | 1 | 96,181 | 10,955 | 96,181 | 10,955 |
| history-ring | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 343,997 | 258,771 | 10,749.91 | 8,086.59 |
| history-ring | stable | 10,000 | get_hit_single | 1 / entry | 1 | 178,254 | 93,028 | 178,254 | 93,028 |
| history-ring | stable | 10,000 | get_miss_single | 1 / entry | 1 | 96,348 | 11,122 | 96,348 | 11,122 |
| history-ring | stable | 10,000 | is_empty | 1 / call | 1 | 96,129 | 10,903 | 96,129 | 10,903 |
| history-ring | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,324,740 | 3,239,514 | 664.82 | 647.77 |
| history-ring | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,390,628 | 6,305,402 | 639.06 | 630.54 |
| history-ring | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,324,733 | 3,239,507 | 664.81 | 647.77 |
| history-ring | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,390,621 | 6,305,395 | 639.06 | 630.54 |
| history-ring | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,324,530 | 3,239,418 | 664.77 | 647.75 |
| history-ring | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,390,418 | 6,305,306 | 639.04 | 630.53 |
| history-ring | stable | 10,000 | iter_from_end | 1 / call | 1 | 176,902 | 91,676 | 176,902 | 91,676 |
| history-ring | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 276,956 | 191,730 | 8,654.88 | 5,991.56 |
| history-ring | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,299,725 | 6,214,499 | 629.97 | 621.45 |
| history-ring | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 196,104 | 110,878 | 6,128.25 | 3,464.94 |
| history-ring | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 264,379 | 179,153 | 8,261.84 | 5,598.53 |
| history-ring | stable | 10,000 | iter_remaining | 1 / call | 1 | 177,989 | 92,763 | 177,989 | 92,763 |
| history-ring | stable | 10,000 | iter_size_hint | 1 / call | 1 | 177,704 | 92,478 | 177,704 | 92,478 |
| history-ring | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,190,608 | 6,105,382 | 619.06 | 610.54 |
| history-ring | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 276,375 | 191,149 | 8,636.72 | 5,973.41 |
| history-ring | stable | 10,000 | len | 1 / call | 1 | 96,136 | 10,910 | 96,136 | 10,910 |
| history-ring | stable | 10,000 | next_sequence | 1 / call | 1 | 96,128 | 10,902 | 96,128 | 10,902 |
| history-ring | stable | 10,000 | oldest_sequence | 1 / call | 1 | 96,137 | 10,911 | 96,137 | 10,911 |
| history-ring | stable | 10,000 | populate | 10,000 / entry | 20 | 45,574,441 | 43,859,623 | 4,557.44 | 4,385.96 |
| history-ring | stable | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 638,725 | 552,867 | 19,960.16 | 17,277.09 |
| history-ring | stable | 10,000 | push_overwrite_single | 1 / entry | 1 | 507,733 | 421,875 | 507,733 | 421,875 |
| history-ring | stable | 10,000 | read_page_end | 1 / call | 1 | 177,271 | 92,045 | 177,271 | 92,045 |
| history-ring | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 264,553 | 179,327 | 8,267.28 | 5,603.97 |
| history-ring | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 179,823 | 94,711 | 22,477.88 | 11,838.88 |
| history-ring | stable | 100,000 | capacity | 1 / call | 1 | 96,181 | 10,955 | 96,181 | 10,955 |
| history-ring | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 912,217 | 826,991 | 28,506.78 | 25,843.47 |
| history-ring | stable | 100,000 | get_hit_single | 1 / entry | 1 | 258,528 | 173,302 | 258,528 | 173,302 |
| history-ring | stable | 100,000 | get_miss_single | 1 / entry | 1 | 96,348 | 11,122 | 96,348 | 11,122 |
| history-ring | stable | 100,000 | is_empty | 1 / call | 1 | 96,129 | 10,903 | 96,129 | 10,903 |
| history-ring | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,404,050 | 31,318,824 | 628.07 | 626.36 |
| history-ring | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,628,918 | 62,543,692 | 626.29 | 625.44 |
| history-ring | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,404,043 | 31,318,817 | 628.07 | 626.36 |
| history-ring | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,628,911 | 62,543,685 | 626.29 | 625.44 |
| history-ring | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,403,840 | 31,318,728 | 628.06 | 626.36 |
| history-ring | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,628,708 | 62,543,596 | 626.29 | 625.44 |
| history-ring | stable | 100,000 | iter_from_end | 1 / call | 1 | 176,902 | 91,676 | 176,902 | 91,676 |
| history-ring | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 277,230 | 192,004 | 8,663.44 | 6,000.12 |
| history-ring | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,728,015 | 61,642,789 | 617.28 | 616.43 |
| history-ring | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 196,104 | 110,878 | 6,128.25 | 3,464.94 |
| history-ring | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 264,180 | 178,954 | 8,255.62 | 5,592.31 |
| history-ring | stable | 100,000 | iter_remaining | 1 / call | 1 | 258,263 | 173,037 | 258,263 | 173,037 |
| history-ring | stable | 100,000 | iter_size_hint | 1 / call | 1 | 257,978 | 172,752 | 257,978 | 172,752 |
| history-ring | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,628,898 | 60,543,672 | 606.29 | 605.44 |
| history-ring | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 276,649 | 191,423 | 8,645.28 | 5,981.97 |
| history-ring | stable | 100,000 | len | 1 / call | 1 | 96,136 | 10,910 | 96,136 | 10,910 |
| history-ring | stable | 100,000 | next_sequence | 1 / call | 1 | 96,128 | 10,902 | 96,128 | 10,902 |
| history-ring | stable | 100,000 | oldest_sequence | 1 / call | 1 | 96,137 | 10,911 | 96,137 | 10,911 |
| history-ring | stable | 100,000 | populate | 100,000 / entry | 196 | 493,879,828 | 477,074,418 | 4,938.80 | 4,770.74 |
| history-ring | stable | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 717,875 | 632,017 | 22,433.59 | 19,750.53 |
| history-ring | stable | 100,000 | push_overwrite_single | 1 / entry | 1 | 499,425 | 413,567 | 499,425 | 413,567 |
| history-ring | stable | 100,000 | read_page_end | 1 / call | 1 | 177,271 | 92,045 | 177,271 | 92,045 |
| history-ring | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 264,354 | 179,128 | 8,261.06 | 5,597.75 |
| history-ring | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,823 | 94,711 | 22,477.88 | 11,838.88 |
| map | retained | 100 | all_false_first | 1 / entries | 1 | 114,519 | 29,245 | 114,519 | 29,245 |
| map | retained | 100 | all_true_full | 100 / entries | 1 | 189,041 | 103,767 | 1,890.41 | 1,037.67 |
| map | retained | 100 | any_first | 1 / entries | 1 | 114,548 | 29,274 | 114,548 | 29,274 |
| map | retained | 100 | any_miss_full | 100 / entries | 1 | 189,962 | 104,688 | 1,899.62 | 1,046.88 |
| map | retained | 100 | clear_all_bounded1024 | 100 / entries | 1 | 1,342,585 | 1,256,823 | 13,425.85 | 12,568.23 |
| map | retained | 100 | clear_budget32 | 32 / entries | 1 | 640,027 | 554,265 | 20,000.84 | 17,320.78 |
| map | retained | 100 | collect_seek75_page32 | 25 / entries | 1 | 140,416 | 55,142 | 5,616.64 | 2,205.68 |
| map | retained | 100 | contains_key_hit | 1 / entries | 1 | 99,932 | 14,658 | 99,932 | 14,658 |
| map | retained | 100 | contains_key_miss | 1 / entries | 1 | 99,828 | 14,554 | 99,828 | 14,554 |
| map | retained | 100 | copied | 100 / entries | 1 | 2,515,558 | 2,427,897 | 25,155.58 | 24,278.97 |
| map | retained | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 2,458,083 | 2,372,321 | 24,580.83 | 23,723.21 |
| map | retained | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 124,580 | 39,306 | 4,983.20 | 1,572.24 |
| map | retained | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 134,299 | 49,025 | 5,371.96 | 1,961 |
| map | retained | 100 | edit_hit_single | 1 / entries | 1 | 211,634 | 125,872 | 211,634 | 125,872 |
| map | retained | 100 | edit_miss_single | 1 / entries | 1 | 114,603 | 28,841 | 114,603 | 28,841 |
| map | retained | 100 | extend_existing32 | 32 / entries | 1 | 552,746 | 466,984 | 17,273.31 | 14,593.25 |
| map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 587,138 | 501,376 | 18,348.06 | 15,668 |
| map | retained | 100 | extend_new32 | 32 / entries | 1 | 817,528 | 731,766 | 25,547.75 | 22,867.69 |
| map | retained | 100 | filter_map_half | 100 / entries | 1 | 1,497,513 | 1,409,852 | 14,975.13 | 14,098.52 |
| map | retained | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 1,440,775 | 1,355,013 | 14,407.75 | 13,550.13 |
| map | retained | 100 | find_first | 1 / entries | 1 | 114,538 | 29,264 | 114,538 | 29,264 |
| map | retained | 100 | find_last | 100 / entries | 1 | 189,698 | 104,424 | 1,896.98 | 1,044.24 |
| map | retained | 100 | find_middle | 51 / entries | 1 | 149,609 | 64,335 | 2,933.51 | 1,261.47 |
| map | retained | 100 | find_miss_full | 100 / entries | 1 | 189,845 | 104,571 | 1,898.45 | 1,045.71 |
| map | retained | 100 | first | 1 / calls | 1 | 115,038 | 29,764 | 115,038 | 29,764 |
| map | retained | 100 | fold | 100 / entries | 1 | 197,869 | 112,595 | 1,978.69 | 1,125.95 |
| map | retained | 100 | for_each | 100 / entries | 1 | 190,029 | 104,755 | 1,900.29 | 1,047.55 |
| map | retained | 100 | from_iter | 100 / entries | 1 | 2,323,513 | 2,235,865 | 23,235.13 | 22,358.65 |
| map | retained | 100 | get_hit_batch32 | 32 / entries | 1 | 225,007 | 139,733 | 7,031.47 | 4,366.66 |
| map | retained | 100 | get_hit_single | 1 / entries | 1 | 100,391 | 15,117 | 100,391 | 15,117 |
| map | retained | 100 | get_key_value_hit | 1 / entries | 1 | 100,246 | 14,972 | 100,246 | 14,972 |
| map | retained | 100 | get_key_value_miss | 1 / entries | 1 | 99,756 | 14,482 | 99,756 | 14,482 |
| map | retained | 100 | get_miss_single | 1 / entries | 1 | 99,893 | 14,619 | 99,893 | 14,619 |
| map | retained | 100 | insert_existing_single | 1 / entries | 1 | 187,553 | 101,791 | 187,553 | 101,791 |
| map | retained | 100 | insert_new_single | 1 / entries | 1 | 189,359 | 103,597 | 189,359 | 103,597 |
| map | retained | 100 | is_empty | 1 / calls | 1 | 95,272 | 10,382 | 95,272 | 10,382 |
| map | retained | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 134,466 | 49,192 | 5,378.64 | 1,967.68 |
| map | retained | 100 | iter_full | 100 / entries | 1 | 191,787 | 106,513 | 1,917.87 | 1,065.13 |
| map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 134,538 | 49,264 | 4,204.31 | 1,539.50 |
| map | retained | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 140,327 | 55,053 | 4,385.22 | 1,720.41 |
| map | retained | 100 | iter_rev_full | 100 / entries | 1 | 201,480 | 116,206 | 2,014.80 | 1,162.06 |
| map | retained | 100 | iter_rev_prefix32 | 32 / entries | 1 | 144,509 | 59,235 | 4,515.91 | 1,851.09 |
| map | retained | 100 | keys_full | 100 / entries | 1 | 159,034 | 73,760 | 1,590.34 | 737.60 |
| map | retained | 100 | keys_prefix32 | 32 / entries | 1 | 122,641 | 37,367 | 3,832.53 | 1,167.72 |
| map | retained | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 131,020 | 45,746 | 5,240.80 | 1,829.84 |
| map | retained | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 125,665 | 40,391 | 5,026.60 | 1,615.64 |
| map | retained | 100 | keys_rev_full | 100 / entries | 1 | 166,908 | 81,634 | 1,669.08 | 816.34 |
| map | retained | 100 | keys_rev_prefix32 | 32 / entries | 1 | 130,875 | 45,601 | 4,089.84 | 1,425.03 |
| map | retained | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 125,609 | 40,335 | 5,024.36 | 1,613.40 |
| map | retained | 100 | last | 1 / calls | 1 | 117,379 | 32,105 | 117,379 | 32,105 |
| map | retained | 100 | len | 1 / calls | 1 | 95,270 | 10,380 | 95,270 | 10,380 |
| map | retained | 100 | new | 1 / calls | 1 | 243,250 | 156,000 | 243,250 | 156,000 |
| map | retained | 100 | pop_first | 1 / entries | 1 | 217,200 | 131,438 | 217,200 | 131,438 |
| map | retained | 100 | pop_last | 1 / entries | 1 | 210,094 | 124,332 | 210,094 | 124,332 |
| map | retained | 100 | populate | 100 / entry | 1 | 2,337,169 | 2,251,735 | 23,371.69 | 22,517.35 |
| map | retained | 100 | put_existing_single | 1 / entries | 1 | 186,863 | 101,101 | 186,863 | 101,101 |
| map | retained | 100 | put_new_single | 1 / entries | 1 | 188,669 | 102,907 | 188,669 | 102,907 |
| map | retained | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 145,405 | 60,131 | 5,816.20 | 2,405.24 |
| map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 139,320 | 54,046 | 5,572.80 | 2,161.84 |
| map | retained | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 131,272 | 45,998 | 5,250.88 | 1,839.92 |
| map | retained | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 125,435 | 40,161 | 5,017.40 | 1,606.44 |
| map | retained | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 144,203 | 58,929 | 5,768.12 | 2,357.16 |
| map | retained | 100 | read_page_seek75_page32 | 25 / entries | 1 | 138,361 | 53,087 | 5,534.44 | 2,123.48 |
| map | retained | 100 | remove_hit_single | 1 / entries | 1 | 290,455 | 204,693 | 290,455 | 204,693 |
| map | retained | 100 | remove_miss_single | 1 / entries | 1 | 114,590 | 28,828 | 114,590 | 28,828 |
| map | retained | 100 | replace_hit_single | 1 / entries | 1 | 211,587 | 125,825 | 211,587 | 125,825 |
| map | retained | 100 | replace_miss_single | 1 / entries | 1 | 114,548 | 28,786 | 114,548 | 28,786 |
| map | retained | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,174,255 | 4,088,493 | 41,742.55 | 40,884.93 |
| map | retained | 100 | retain_budget32 | 32 / entries | 1 | 963,078 | 877,316 | 30,096.19 | 27,416.12 |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 127,976 | 42,702 | 3,999.25 | 1,334.44 |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 140,103 | 54,829 | 4,378.22 | 1,713.41 |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 127,490 | 42,216 | 3,984.06 | 1,319.25 |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 127,480 | 42,206 | 3,983.75 | 1,318.94 |
| map | retained | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 139,205 | 53,931 | 4,350.16 | 1,685.34 |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 139,072 | 53,798 | 4,346 | 1,681.19 |
| map | retained | 100 | storage | 1 / calls | 1 | 94,338 | 9,448 | 94,338 | 9,448 |
| map | retained | 100 | swap_existing_single | 1 / entries | 1 | 187,970 | 102,208 | 187,970 | 102,208 |
| map | retained | 100 | swap_new_single | 1 / entries | 1 | 189,396 | 103,634 | 189,396 | 103,634 |
| map | retained | 100 | take_entry_hit_single | 1 / entries | 1 | 291,071 | 205,309 | 291,071 | 205,309 |
| map | retained | 100 | take_entry_miss_single | 1 / entries | 1 | 114,564 | 28,802 | 114,564 | 28,802 |
| map | retained | 100 | take_hit_single | 1 / entries | 1 | 290,845 | 205,083 | 290,845 | 205,083 |
| map | retained | 100 | take_miss_single | 1 / entries | 1 | 114,573 | 28,811 | 114,573 | 28,811 |
| map | retained | 100 | try_extend_new32 | 32 / entries | 1 | 816,800 | 731,038 | 25,525 | 22,844.94 |
| map | retained | 100 | try_fold_full | 100 / entries | 1 | 289,935 | 204,661 | 2,899.35 | 2,046.61 |
| map | retained | 100 | try_fold_prefix32 | 32 / entries | 1 | 166,182 | 80,908 | 5,193.19 | 2,528.38 |
| map | retained | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 124,101 | 38,827 | 4,964.04 | 1,553.08 |
| map | retained | 100 | try_next_seek75_page32 | 25 / entries | 1 | 133,973 | 48,699 | 5,358.92 | 1,947.96 |
| map | retained | 100 | upsert_existing_single | 1 / entries | 1 | 211,638 | 125,876 | 211,638 | 125,876 |
| map | retained | 100 | upsert_new_single | 1 / entries | 1 | 207,981 | 122,219 | 207,981 | 122,219 |
| map | retained | 100 | values_full | 100 / entries | 1 | 190,853 | 105,579 | 1,908.53 | 1,055.79 |
| map | retained | 100 | values_prefix32 | 32 / entries | 1 | 133,944 | 48,670 | 4,185.75 | 1,520.94 |
| map | retained | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 133,826 | 48,552 | 5,353.04 | 1,942.08 |
| map | retained | 10,000 | all_false_first | 1 / entries | 1 | 193,861 | 108,587 | 193,861 | 108,587 |
| map | retained | 10,000 | all_true_full | 10,000 / entries | 1 | 9,719,609 | 9,634,335 | 971.96 | 963.43 |
| map | retained | 10,000 | any_first | 1 / entries | 1 | 193,890 | 108,616 | 193,890 | 108,616 |
| map | retained | 10,000 | any_miss_full | 10,000 / entries | 1 | 9,809,630 | 9,724,356 | 980.96 | 972.44 |
| map | retained | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 155,694,265 | 154,836,645 | 15,569.43 | 15,483.66 |
| map | retained | 10,000 | clear_budget32 | 32 / entries | 1 | 1,174,258 | 1,088,496 | 36,695.56 | 34,015.50 |
| map | retained | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 632,658 | 547,384 | 19,770.56 | 17,105.75 |
| map | retained | 10,000 | contains_key_hit | 1 / entries | 1 | 341,035 | 255,761 | 341,035 | 255,761 |
| map | retained | 10,000 | contains_key_miss | 1 / entries | 1 | 341,025 | 255,751 | 341,025 | 255,751 |
| map | retained | 10,000 | copied | 10,000 / entries | 1 | 237,847,407 | 237,759,752 | 23,784.74 | 23,775.98 |
| map | retained | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 257,605,229 | 256,747,609 | 25,760.52 | 25,674.76 |
| map | retained | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 453,317 | 368,043 | 14,166.16 | 11,501.34 |
| map | retained | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 626,394 | 541,120 | 19,574.81 | 16,910 |
| map | retained | 10,000 | edit_hit_single | 1 / entries | 1 | 692,870 | 607,108 | 692,870 | 607,108 |
| map | retained | 10,000 | edit_miss_single | 1 / entries | 1 | 358,512 | 272,750 | 358,512 | 272,750 |
| map | retained | 10,000 | extend_existing32 | 32 / entries | 1 | 2,555,835 | 2,470,073 | 79,869.84 | 77,189.78 |
| map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 1,312,303 | 1,226,541 | 41,009.47 | 38,329.41 |
| map | retained | 10,000 | extend_new32 | 32 / entries | 1 | 1,458,133 | 1,372,371 | 45,566.66 | 42,886.59 |
| map | retained | 10,000 | filter_map_half | 10,000 / entries | 1 | 121,321,725 | 121,234,070 | 12,132.17 | 12,123.41 |
| map | retained | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 135,803,980 | 134,946,360 | 13,580.40 | 13,494.64 |
| map | retained | 10,000 | find_first | 1 / entries | 1 | 193,880 | 108,606 | 193,880 | 108,606 |
| map | retained | 10,000 | find_last | 10,000 / entries | 1 | 9,799,466 | 9,714,192 | 979.95 | 971.42 |
| map | retained | 10,000 | find_middle | 5,001 / entries | 1 | 5,437,746 | 5,352,472 | 1,087.33 | 1,070.28 |
| map | retained | 10,000 | find_miss_full | 10,000 / entries | 1 | 9,799,613 | 9,714,339 | 979.96 | 971.43 |
| map | retained | 10,000 | first | 1 / calls | 1 | 194,380 | 109,106 | 194,380 | 109,106 |
| map | retained | 10,000 | fold | 10,000 / entries | 1 | 10,619,428 | 10,534,154 | 1,061.94 | 1,053.42 |
| map | retained | 10,000 | for_each | 10,000 / entries | 1 | 9,888,888 | 9,803,614 | 988.89 | 980.36 |
| map | retained | 10,000 | from_iter | 10,000 / entries | 1 | 235,554,849 | 235,467,157 | 23,555.48 | 23,546.72 |
| map | retained | 10,000 | get_hit_batch32 | 32 / entries | 1 | 1,222,726 | 1,137,597 | 38,210.19 | 35,549.91 |
| map | retained | 10,000 | get_hit_single | 1 / entries | 1 | 421,485 | 336,211 | 421,485 | 336,211 |
| map | retained | 10,000 | get_key_value_hit | 1 / entries | 1 | 421,344 | 336,070 | 421,344 | 336,070 |
| map | retained | 10,000 | get_key_value_miss | 1 / entries | 1 | 340,948 | 255,674 | 340,948 | 255,674 |
| map | retained | 10,000 | get_miss_single | 1 / entries | 1 | 341,081 | 255,807 | 341,081 | 255,807 |
| map | retained | 10,000 | insert_existing_single | 1 / entries | 1 | 670,283 | 584,521 | 670,283 | 584,521 |
| map | retained | 10,000 | insert_new_single | 1 / entries | 1 | 672,787 | 587,025 | 672,787 | 587,025 |
| map | retained | 10,000 | is_empty | 1 / calls | 1 | 95,281 | 10,391 | 95,281 | 10,391 |
| map | retained | 10,000 | iter_from_seek75_page32 | 32 / entries | 1 | 626,617 | 541,343 | 19,581.78 | 16,916.97 |
| map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 10,009,446 | 9,924,172 | 1,000.94 | 992.42 |
| map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 303,650 | 218,376 | 9,489.06 | 6,824.25 |
| map | retained | 10,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 571,822 | 486,548 | 17,869.44 | 15,204.62 |
| map | retained | 10,000 | iter_rev_full | 10,000 / entries | 1 | 10,393,742 | 10,308,468 | 1,039.37 | 1,030.85 |
| map | retained | 10,000 | iter_rev_prefix32 | 32 / entries | 1 | 568,600 | 483,326 | 17,768.75 | 15,103.94 |
| map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 6,921,736 | 6,836,462 | 692.17 | 683.65 |
| map | retained | 10,000 | keys_prefix32 | 32 / entries | 1 | 290,461 | 205,187 | 9,076.91 | 6,412.09 |
| map | retained | 10,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 484,906 | 399,632 | 15,153.31 | 12,488.50 |
| map | retained | 10,000 | keys_range_seek75_page32 | 32 / entries | 1 | 454,537 | 369,263 | 14,204.28 | 11,539.47 |
| map | retained | 10,000 | keys_rev_full | 10,000 / entries | 1 | 7,201,723 | 7,116,449 | 720.17 | 711.64 |
| map | retained | 10,000 | keys_rev_prefix32 | 32 / entries | 1 | 395,931 | 310,657 | 12,372.84 | 9,708.03 |
| map | retained | 10,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 454,663 | 369,389 | 14,208.22 | 11,543.41 |
| map | retained | 10,000 | last | 1 / calls | 1 | 362,448 | 277,174 | 362,448 | 277,174 |
| map | retained | 10,000 | len | 1 / calls | 1 | 95,279 | 10,389 | 95,279 | 10,389 |
| map | retained | 10,000 | new | 1 / calls | 1 | 243,305 | 156,011 | 243,305 | 156,011 |
| map | retained | 10,000 | pop_first | 1 / entries | 1 | 294,508 | 208,746 | 294,508 | 208,746 |
| map | retained | 10,000 | pop_last | 1 / entries | 1 | 532,700 | 446,938 | 532,700 | 446,938 |
| map | retained | 10,000 | populate | 10,000 / entry | 20 | 244,548,977 | 242,809,480 | 24,454.90 | 24,280.95 |
| map | retained | 10,000 | put_existing_single | 1 / entries | 1 | 669,593 | 583,831 | 669,593 | 583,831 |
| map | retained | 10,000 | put_new_single | 1 / entries | 1 | 672,097 | 586,335 | 672,097 | 586,335 |
| map | retained | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 663,118 | 577,844 | 20,722.44 | 18,057.62 |
| map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 632,025 | 546,751 | 19,750.78 | 17,085.97 |
| map | retained | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 485,262 | 399,988 | 15,164.44 | 12,499.62 |
| map | retained | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 454,438 | 369,164 | 14,201.19 | 11,536.38 |
| map | retained | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 661,914 | 576,640 | 20,684.81 | 18,020 |
| map | retained | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 631,057 | 545,783 | 19,720.53 | 17,055.72 |
| map | retained | 10,000 | remove_hit_single | 1 / entries | 1 | 529,322 | 443,560 | 529,322 | 443,560 |
| map | retained | 10,000 | remove_miss_single | 1 / entries | 1 | 358,791 | 273,029 | 358,791 | 273,029 |
| map | retained | 10,000 | replace_hit_single | 1 / entries | 1 | 692,823 | 607,061 | 692,823 | 607,061 |
| map | retained | 10,000 | replace_miss_single | 1 / entries | 1 | 358,457 | 272,695 | 358,457 | 272,695 |
| map | retained | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 497,384,934 | 496,527,314 | 49,738.49 | 49,652.73 |
| map | retained | 10,000 | retain_budget32 | 32 / entries | 1 | 1,936,542 | 1,850,780 | 60,516.94 | 57,836.88 |
| map | retained | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 397,683 | 312,409 | 12,427.59 | 9,762.78 |
| map | retained | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 571,336 | 486,062 | 17,854.25 | 15,189.44 |
| map | retained | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 397,197 | 311,923 | 12,412.41 | 9,747.59 |
| map | retained | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 397,187 | 311,913 | 12,412.09 | 9,747.28 |
| map | retained | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 570,700 | 485,426 | 17,834.38 | 15,169.56 |
| map | retained | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 570,305 | 485,031 | 17,822.03 | 15,157.22 |
| map | retained | 10,000 | storage | 1 / calls | 1 | 94,338 | 9,448 | 94,338 | 9,448 |
| map | retained | 10,000 | swap_existing_single | 1 / entries | 1 | 670,701 | 584,939 | 670,701 | 584,939 |
| map | retained | 10,000 | swap_new_single | 1 / entries | 1 | 672,825 | 587,063 | 672,825 | 587,063 |
| map | retained | 10,000 | take_entry_hit_single | 1 / entries | 1 | 609,936 | 524,174 | 609,936 | 524,174 |
| map | retained | 10,000 | take_entry_miss_single | 1 / entries | 1 | 358,777 | 273,015 | 358,777 | 273,015 |
| map | retained | 10,000 | take_hit_single | 1 / entries | 1 | 609,713 | 523,951 | 609,713 | 523,951 |
| map | retained | 10,000 | take_miss_single | 1 / entries | 1 | 358,775 | 273,013 | 358,775 | 273,013 |
| map | retained | 10,000 | try_extend_new32 | 32 / entries | 1 | 1,464,831 | 1,379,069 | 45,775.97 | 43,095.91 |
| map | retained | 10,000 | try_fold_full | 10,000 / entries | 1 | 19,789,794 | 19,704,520 | 1,978.98 | 1,970.45 |
| map | retained | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 335,294 | 250,020 | 10,477.94 | 7,813.12 |
| map | retained | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 452,809 | 367,535 | 14,150.28 | 11,485.47 |
| map | retained | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 625,841 | 540,567 | 19,557.53 | 16,892.72 |
| map | retained | 10,000 | upsert_existing_single | 1 / entries | 1 | 692,874 | 607,112 | 692,874 | 607,112 |
| map | retained | 10,000 | upsert_new_single | 1 / entries | 1 | 695,318 | 609,556 | 695,318 | 609,556 |
| map | retained | 10,000 | values_full | 10,000 / entries | 1 | 9,959,012 | 9,873,738 | 995.90 | 987.37 |
| map | retained | 10,000 | values_prefix32 | 32 / entries | 1 | 303,056 | 217,782 | 9,470.50 | 6,805.69 |
| map | retained | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 625,904 | 540,630 | 19,559.50 | 16,894.69 |
| map | retained | 100,000 | all_false_first | 1 / entries | 1 | 192,691 | 107,417 | 192,691 | 107,417 |
| map | retained | 100,000 | all_true_full | 100,000 / entries | 1 | 95,315,939 | 95,230,665 | 953.16 | 952.31 |
| map | retained | 100,000 | any_first | 1 / entries | 1 | 192,720 | 107,446 | 192,720 | 107,446 |
| map | retained | 100,000 | any_miss_full | 100,000 / entries | 1 | 96,215,960 | 96,130,686 | 962.16 | 961.31 |
| map | retained | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 2,785,463,719 | 2,777,059,043 | 27,854.64 | 27,770.59 |
| map | retained | 100,000 | clear_budget32 | 32 / entries | 1 | 1,943,571 | 1,857,809 | 60,736.59 | 58,056.53 |
| map | retained | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 798,114 | 712,840 | 24,941.06 | 22,276.25 |
| map | retained | 100,000 | contains_key_hit | 1 / entries | 1 | 341,295 | 256,021 | 341,295 | 256,021 |
| map | retained | 100,000 | contains_key_miss | 1 / entries | 1 | 341,171 | 255,897 | 341,171 | 255,897 |
| map | retained | 100,000 | copied | 100,000 / entries | 1 | 2,444,450,446 | 2,444,362,791 | 24,444.50 | 24,443.63 |
| map | retained | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 3,013,467,214 | 3,005,062,538 | 30,134.67 | 30,050.63 |
| map | retained | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 537,891 | 452,617 | 16,809.09 | 14,144.28 |
| map | retained | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 791,092 | 705,818 | 24,721.62 | 22,056.81 |
| map | retained | 100,000 | edit_hit_single | 1 / entries | 1 | 707,950 | 622,188 | 707,950 | 622,188 |
| map | retained | 100,000 | edit_miss_single | 1 / entries | 1 | 355,515 | 269,753 | 355,515 | 269,753 |
| map | retained | 100,000 | extend_existing32 | 32 / entries | 1 | 8,162,126 | 8,076,364 | 255,066.44 | 252,386.38 |
| map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 1,474,919 | 1,389,157 | 46,091.22 | 43,411.16 |
| map | retained | 100,000 | extend_new32 | 32 / entries | 1 | 2,083,509 | 1,997,747 | 65,109.66 | 62,429.59 |
| map | retained | 100,000 | filter_map_half | 100,000 / entries | 1 | 1,262,058,518 | 1,261,970,863 | 12,620.59 | 12,619.71 |
| map | retained | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 1,791,193,206 | 1,782,788,530 | 17,911.93 | 17,827.89 |
| map | retained | 100,000 | find_first | 1 / entries | 1 | 192,710 | 107,436 | 192,710 | 107,436 |
| map | retained | 100,000 | find_last | 100,000 / entries | 1 | 96,115,796 | 96,030,522 | 961.16 | 960.31 |
| map | retained | 100,000 | find_middle | 50,001 / entries | 1 | 52,517,204 | 52,431,930 | 1,050.32 | 1,048.62 |
| map | retained | 100,000 | find_miss_full | 100,000 / entries | 1 | 96,115,943 | 96,030,669 | 961.16 | 960.31 |
| map | retained | 100,000 | first | 1 / calls | 1 | 193,210 | 107,936 | 193,210 | 107,936 |
| map | retained | 100,000 | fold | 100,000 / entries | 1 | 104,315,758 | 104,230,484 | 1,043.16 | 1,042.30 |
| map | retained | 100,000 | for_each | 100,000 / entries | 1 | 97,015,218 | 96,929,944 | 970.15 | 969.30 |
| map | retained | 100,000 | from_iter | 100,000 / entries | 1 | 2,407,347,752 | 2,407,260,060 | 24,073.48 | 24,072.60 |
| map | retained | 100,000 | get_hit_batch32 | 32 / entries | 1 | 4,428,324 | 4,343,195 | 138,385.12 | 135,724.84 |
| map | retained | 100,000 | get_hit_single | 1 / entries | 1 | 421,745 | 336,471 | 421,745 | 336,471 |
| map | retained | 100,000 | get_key_value_hit | 1 / entries | 1 | 421,604 | 336,330 | 421,604 | 336,330 |
| map | retained | 100,000 | get_key_value_miss | 1 / entries | 1 | 341,094 | 255,820 | 341,094 | 255,820 |
| map | retained | 100,000 | get_miss_single | 1 / entries | 1 | 341,227 | 255,953 | 341,227 | 255,953 |
| map | retained | 100,000 | insert_existing_single | 1 / entries | 1 | 671,041 | 585,279 | 671,041 | 585,279 |
| map | retained | 100,000 | insert_new_single | 1 / entries | 1 | 672,422 | 586,660 | 672,422 | 586,660 |
| map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,281 | 10,391 | 95,281 | 10,391 |
| map | retained | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 791,315 | 706,041 | 24,728.59 | 22,063.78 |
| map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 98,215,776 | 98,130,502 | 982.16 | 981.31 |
| map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 373,479 | 288,205 | 11,671.22 | 9,006.41 |
| map | retained | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 664,286 | 579,012 | 20,758.94 | 18,094.12 |
| map | retained | 100,000 | iter_rev_full | 100,000 / entries | 1 | 101,897,966 | 101,812,692 | 1,018.98 | 1,018.13 |
| map | retained | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 587,534 | 502,260 | 18,360.44 | 15,695.62 |
| map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 67,421,698 | 67,336,424 | 674.22 | 673.36 |
| map | retained | 100,000 | keys_prefix32 | 32 / entries | 1 | 281,941 | 196,667 | 8,810.66 | 6,145.84 |
| map | retained | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 578,336 | 493,062 | 18,073 | 15,408.19 |
| map | retained | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 539,041 | 453,767 | 16,845.03 | 14,180.22 |
| map | retained | 100,000 | keys_rev_full | 100,000 / entries | 1 | 70,016,846 | 69,931,572 | 700.17 | 699.32 |
| map | retained | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 494,121 | 408,847 | 15,441.28 | 12,776.47 |
| map | retained | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 539,237 | 453,963 | 16,851.16 | 14,186.34 |
| map | retained | 100,000 | last | 1 / calls | 1 | 365,989 | 280,715 | 365,989 | 280,715 |
| map | retained | 100,000 | len | 1 / calls | 1 | 95,279 | 10,389 | 95,279 | 10,389 |
| map | retained | 100,000 | new | 1 / calls | 1 | 243,305 | 156,011 | 243,305 | 156,011 |
| map | retained | 100,000 | pop_first | 1 / entries | 1 | 290,596 | 204,834 | 290,596 | 204,834 |
| map | retained | 100,000 | pop_last | 1 / entries | 1 | 536,324 | 450,562 | 536,324 | 450,562 |
| map | retained | 100,000 | populate | 100,000 / entry | 196 | 4,073,022,994 | 4,055,968,238 | 40,730.23 | 40,559.68 |
| map | retained | 100,000 | put_existing_single | 1 / entries | 1 | 670,351 | 584,589 | 670,351 | 584,589 |
| map | retained | 100,000 | put_new_single | 1 / entries | 1 | 671,732 | 585,970 | 671,732 | 585,970 |
| map | retained | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 836,548 | 751,274 | 26,142.12 | 23,477.31 |
| map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 796,599 | 711,325 | 24,893.72 | 22,228.91 |
| map | retained | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 579,642 | 494,368 | 18,113.81 | 15,449 |
| map | retained | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 538,942 | 453,668 | 16,841.94 | 14,177.12 |
| map | retained | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 836,275 | 751,001 | 26,133.59 | 23,468.78 |
| map | retained | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 795,541 | 710,267 | 24,860.66 | 22,195.84 |
| map | retained | 100,000 | remove_hit_single | 1 / entries | 1 | 544,786 | 459,024 | 544,786 | 459,024 |
| map | retained | 100,000 | remove_miss_single | 1 / entries | 1 | 355,794 | 270,032 | 355,794 | 270,032 |
| map | retained | 100,000 | replace_hit_single | 1 / entries | 1 | 707,903 | 622,141 | 707,903 | 622,141 |
| map | retained | 100,000 | replace_miss_single | 1 / entries | 1 | 355,460 | 269,698 | 355,460 | 269,698 |
| map | retained | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 5,884,443,046 | 5,876,038,370 | 58,844.43 | 58,760.38 |
| map | retained | 100,000 | retain_budget32 | 32 / entries | 1 | 2,026,234 | 1,940,472 | 63,319.81 | 60,639.75 |
| map | retained | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 491,821 | 406,547 | 15,369.41 | 12,704.59 |
| map | retained | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 664,776 | 579,502 | 20,774.25 | 18,109.44 |
| map | retained | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 491,335 | 406,061 | 15,354.22 | 12,689.41 |
| map | retained | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 491,325 | 406,051 | 15,353.91 | 12,689.09 |
| map | retained | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 663,164 | 577,890 | 20,723.88 | 18,059.06 |
| map | retained | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 663,745 | 578,471 | 20,742.03 | 18,077.22 |
| map | retained | 100,000 | storage | 1 / calls | 1 | 94,338 | 9,448 | 94,338 | 9,448 |
| map | retained | 100,000 | swap_existing_single | 1 / entries | 1 | 671,459 | 585,697 | 671,459 | 585,697 |
| map | retained | 100,000 | swap_new_single | 1 / entries | 1 | 672,460 | 586,698 | 672,460 | 586,698 |
| map | retained | 100,000 | take_entry_hit_single | 1 / entries | 1 | 625,459 | 539,697 | 625,459 | 539,697 |
| map | retained | 100,000 | take_entry_miss_single | 1 / entries | 1 | 356,267 | 270,505 | 356,267 | 270,505 |
| map | retained | 100,000 | take_hit_single | 1 / entries | 1 | 625,177 | 539,415 | 625,177 | 539,415 |
| map | retained | 100,000 | take_miss_single | 1 / entries | 1 | 355,778 | 270,016 | 355,778 | 270,016 |
| map | retained | 100,000 | try_extend_new32 | 32 / entries | 1 | 2,090,230 | 2,004,468 | 65,319.69 | 62,639.62 |
| map | retained | 100,000 | try_fold_full | 100,000 / entries | 1 | 196,016,124 | 195,930,850 | 1,960.16 | 1,959.31 |
| map | retained | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 405,123 | 319,849 | 12,660.09 | 9,995.28 |
| map | retained | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 537,383 | 452,109 | 16,793.22 | 14,128.41 |
| map | retained | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 790,769 | 705,495 | 24,711.53 | 22,046.72 |
| map | retained | 100,000 | upsert_existing_single | 1 / entries | 1 | 707,954 | 622,192 | 707,954 | 622,192 |
| map | retained | 100,000 | upsert_new_single | 1 / entries | 1 | 691,956 | 606,194 | 691,956 | 606,194 |
| map | retained | 100,000 | values_full | 100,000 / entries | 1 | 97,715,342 | 97,630,068 | 977.15 | 976.30 |
| map | retained | 100,000 | values_prefix32 | 32 / entries | 1 | 372,885 | 287,611 | 11,652.66 | 8,987.84 |
| map | retained | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 790,602 | 705,328 | 24,706.31 | 22,041.50 |
| map | stable | 100 | all_false_first | 1 / entries | 1 | 204,279 | 118,666 | 204,279 | 118,666 |
| map | stable | 100 | all_true_full | 100 / entries | 1 | 281,581 | 195,968 | 2,815.81 | 1,959.68 |
| map | stable | 100 | any_first | 1 / entries | 1 | 204,308 | 118,695 | 204,308 | 118,695 |
| map | stable | 100 | any_miss_full | 100 / entries | 1 | 282,502 | 196,889 | 2,825.02 | 1,968.89 |
| map | stable | 100 | clear_all_bounded1024 | 100 / entries | 1 | 1,450,506 | 1,364,405 | 14,505.06 | 13,644.05 |
| map | stable | 100 | clear_budget32 | 32 / entries | 1 | 829,806 | 743,705 | 25,931.44 | 23,240.78 |
| map | stable | 100 | collect_seek75_page32 | 25 / entries | 1 | 230,871 | 145,258 | 9,234.84 | 5,810.32 |
| map | stable | 100 | contains_key_hit | 1 / entries | 1 | 109,780 | 24,167 | 109,780 | 24,167 |
| map | stable | 100 | contains_key_miss | 1 / entries | 1 | 109,676 | 24,063 | 109,676 | 24,063 |
| map | stable | 100 | copied | 100 / entries | 1 | 2,788,556 | 2,700,556 | 27,885.56 | 27,005.56 |
| map | stable | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 2,735,164 | 2,649,063 | 27,351.64 | 26,490.63 |
| map | stable | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 215,211 | 129,598 | 8,608.44 | 5,183.92 |
| map | stable | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 224,754 | 139,141 | 8,990.16 | 5,565.64 |
| map | stable | 100 | edit_hit_single | 1 / entries | 1 | 381,563 | 295,462 | 381,563 | 295,462 |
| map | stable | 100 | edit_miss_single | 1 / entries | 1 | 124,615 | 38,514 | 124,615 | 38,514 |
| map | stable | 100 | extend_existing32 | 32 / entries | 1 | 847,161 | 761,060 | 26,473.78 | 23,783.12 |
| map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 881,553 | 795,452 | 27,548.53 | 24,857.88 |
| map | stable | 100 | extend_new32 | 32 / entries | 1 | 1,109,622 | 1,023,521 | 34,675.69 | 31,985.03 |
| map | stable | 100 | filter_map_half | 100 / entries | 1 | 1,571,653 | 1,483,653 | 15,716.53 | 14,836.53 |
| map | stable | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 1,517,092 | 1,430,991 | 15,170.92 | 14,309.91 |
| map | stable | 100 | find_first | 1 / entries | 1 | 204,298 | 118,685 | 204,298 | 118,685 |
| map | stable | 100 | find_last | 100 / entries | 1 | 282,238 | 196,625 | 2,822.38 | 1,966.25 |
| map | stable | 100 | find_middle | 51 / entries | 1 | 240,759 | 155,146 | 4,720.76 | 3,042.08 |
| map | stable | 100 | find_miss_full | 100 / entries | 1 | 282,385 | 196,772 | 2,823.85 | 1,967.72 |
| map | stable | 100 | first | 1 / calls | 1 | 204,798 | 119,185 | 204,798 | 119,185 |
| map | stable | 100 | fold | 100 / entries | 1 | 290,409 | 204,796 | 2,904.09 | 2,047.96 |
| map | stable | 100 | for_each | 100 / entries | 1 | 282,569 | 196,956 | 2,825.69 | 1,969.56 |
| map | stable | 100 | from_iter | 100 / entries | 1 | 2,591,263 | 2,503,263 | 25,912.63 | 25,032.63 |
| map | stable | 100 | get_hit_batch32 | 32 / entries | 1 | 449,343 | 363,730 | 14,041.97 | 11,366.56 |
| map | stable | 100 | get_hit_single | 1 / entries | 1 | 190,342 | 104,729 | 190,342 | 104,729 |
| map | stable | 100 | get_key_value_hit | 1 / entries | 1 | 190,197 | 104,584 | 190,197 | 104,584 |
| map | stable | 100 | get_key_value_miss | 1 / entries | 1 | 109,604 | 23,991 | 109,604 | 23,991 |
| map | stable | 100 | get_miss_single | 1 / entries | 1 | 109,741 | 24,128 | 109,741 | 24,128 |
| map | stable | 100 | insert_existing_single | 1 / entries | 1 | 357,379 | 271,278 | 357,379 | 271,278 |
| map | stable | 100 | insert_new_single | 1 / entries | 1 | 359,185 | 273,084 | 359,185 | 273,084 |
| map | stable | 100 | is_empty | 1 / calls | 1 | 96,179 | 11,067 | 96,179 | 11,067 |
| map | stable | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 224,921 | 139,308 | 8,996.84 | 5,572.32 |
| map | stable | 100 | iter_full | 100 / entries | 1 | 284,327 | 198,714 | 2,843.27 | 1,987.14 |
| map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 224,993 | 139,380 | 7,031.03 | 4,355.62 |
| map | stable | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 230,782 | 145,169 | 7,211.94 | 4,536.53 |
| map | stable | 100 | iter_rev_full | 100 / entries | 1 | 294,020 | 208,407 | 2,940.20 | 2,084.07 |
| map | stable | 100 | iter_rev_prefix32 | 32 / entries | 1 | 234,964 | 149,351 | 7,342.62 | 4,667.22 |
| map | stable | 100 | keys_full | 100 / entries | 1 | 252,014 | 166,401 | 2,520.14 | 1,664.01 |
| map | stable | 100 | keys_prefix32 | 32 / entries | 1 | 213,272 | 127,659 | 6,664.75 | 3,989.34 |
| map | stable | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 221,651 | 136,038 | 8,866.04 | 5,441.52 |
| map | stable | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 216,296 | 130,683 | 8,651.84 | 5,227.32 |
| map | stable | 100 | keys_rev_full | 100 / entries | 1 | 259,888 | 174,275 | 2,598.88 | 1,742.75 |
| map | stable | 100 | keys_rev_prefix32 | 32 / entries | 1 | 221,506 | 135,893 | 6,922.06 | 4,246.66 |
| map | stable | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 216,240 | 130,627 | 8,649.60 | 5,225.08 |
| map | stable | 100 | last | 1 / calls | 1 | 127,330 | 41,717 | 127,330 | 41,717 |
| map | stable | 100 | len | 1 / calls | 1 | 96,177 | 11,065 | 96,177 | 11,065 |
| map | stable | 100 | new | 1 / calls | 1 | 399,763 | 312,164 | 399,763 | 312,164 |
| map | stable | 100 | pop_first | 1 / entries | 1 | 387,222 | 301,121 | 387,222 | 301,121 |
| map | stable | 100 | pop_last | 1 / entries | 1 | 380,116 | 294,015 | 380,116 | 294,015 |
| map | stable | 100 | populate | 100 / entry | 1 | 2,598,087 | 2,512,195 | 25,980.87 | 25,121.95 |
| map | stable | 100 | put_existing_single | 1 / entries | 1 | 356,689 | 270,588 | 356,689 | 270,588 |
| map | stable | 100 | put_new_single | 1 / entries | 1 | 358,495 | 272,394 | 358,495 | 272,394 |
| map | stable | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 238,611 | 152,998 | 9,544.44 | 6,119.92 |
| map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 232,526 | 146,913 | 9,301.04 | 5,876.52 |
| map | stable | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 221,903 | 136,290 | 8,876.12 | 5,451.60 |
| map | stable | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 216,066 | 130,453 | 8,642.64 | 5,218.12 |
| map | stable | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 237,409 | 151,796 | 9,496.36 | 6,071.84 |
| map | stable | 100 | read_page_seek75_page32 | 25 / entries | 1 | 231,567 | 145,954 | 9,262.68 | 5,838.16 |
| map | stable | 100 | remove_hit_single | 1 / entries | 1 | 464,638 | 378,537 | 464,638 | 378,537 |
| map | stable | 100 | remove_miss_single | 1 / entries | 1 | 124,602 | 38,501 | 124,602 | 38,501 |
| map | stable | 100 | replace_hit_single | 1 / entries | 1 | 381,516 | 295,415 | 381,516 | 295,415 |
| map | stable | 100 | replace_miss_single | 1 / entries | 1 | 124,560 | 38,459 | 124,560 | 38,459 |
| map | stable | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,663,052 | 4,576,951 | 46,630.52 | 45,769.51 |
| map | stable | 100 | retain_budget32 | 32 / entries | 1 | 1,201,865 | 1,115,764 | 37,558.28 | 34,867.62 |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 218,607 | 132,994 | 6,831.47 | 4,156.06 |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 230,558 | 144,945 | 7,204.94 | 4,529.53 |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 218,121 | 132,508 | 6,816.28 | 4,140.88 |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 218,111 | 132,498 | 6,815.97 | 4,140.56 |
| map | stable | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 229,660 | 144,047 | 7,176.88 | 4,501.47 |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 229,527 | 143,914 | 7,172.72 | 4,497.31 |
| map | stable | 100 | storage | 1 / calls | 1 | 95,359 | 10,133 | 95,359 | 10,133 |
| map | stable | 100 | swap_existing_single | 1 / entries | 1 | 357,899 | 271,798 | 357,899 | 271,798 |
| map | stable | 100 | swap_new_single | 1 / entries | 1 | 359,222 | 273,121 | 359,222 | 273,121 |
| map | stable | 100 | take_entry_hit_single | 1 / entries | 1 | 465,357 | 379,256 | 465,357 | 379,256 |
| map | stable | 100 | take_entry_miss_single | 1 / entries | 1 | 124,576 | 38,475 | 124,576 | 38,475 |
| map | stable | 100 | take_hit_single | 1 / entries | 1 | 465,131 | 379,030 | 465,131 | 379,030 |
| map | stable | 100 | take_miss_single | 1 / entries | 1 | 124,585 | 38,484 | 124,585 | 38,484 |
| map | stable | 100 | try_extend_new32 | 32 / entries | 1 | 1,108,894 | 1,022,793 | 34,652.94 | 31,962.28 |
| map | stable | 100 | try_fold_full | 100 / entries | 1 | 382,475 | 296,862 | 3,824.75 | 2,968.62 |
| map | stable | 100 | try_fold_prefix32 | 32 / entries | 1 | 256,637 | 171,024 | 8,019.91 | 5,344.50 |
| map | stable | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 214,732 | 129,119 | 8,589.28 | 5,164.76 |
| map | stable | 100 | try_next_seek75_page32 | 25 / entries | 1 | 224,428 | 138,815 | 8,977.12 | 5,552.60 |
| map | stable | 100 | upsert_existing_single | 1 / entries | 1 | 381,567 | 295,466 | 381,567 | 295,466 |
| map | stable | 100 | upsert_new_single | 1 / entries | 1 | 382,012 | 295,911 | 382,012 | 295,911 |
| map | stable | 100 | values_full | 100 / entries | 1 | 283,393 | 197,780 | 2,833.93 | 1,977.80 |
| map | stable | 100 | values_prefix32 | 32 / entries | 1 | 224,399 | 138,786 | 7,012.47 | 4,337.06 |
| map | stable | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 224,281 | 138,668 | 8,971.24 | 5,546.72 |
| map | stable | 10,000 | all_false_first | 1 / entries | 1 | 207,104 | 121,491 | 207,104 | 121,491 |
| map | stable | 10,000 | all_true_full | 10,000 / entries | 1 | 10,129,772 | 10,044,159 | 1,012.98 | 1,004.42 |
| map | stable | 10,000 | any_first | 1 / entries | 1 | 207,133 | 121,520 | 207,133 | 121,520 |
| map | stable | 10,000 | any_miss_full | 10,000 / entries | 1 | 10,219,793 | 10,134,180 | 1,021.98 | 1,013.42 |
| map | stable | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 166,162,016 | 165,301,006 | 16,616.20 | 16,530.10 |
| map | stable | 10,000 | clear_budget32 | 32 / entries | 1 | 1,369,628 | 1,283,527 | 42,800.88 | 40,110.22 |
| map | stable | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 167,291 | 81,678 | 5,227.84 | 2,552.44 |
| map | stable | 10,000 | contains_key_hit | 1 / entries | 1 | 114,370 | 28,757 | 114,370 | 28,757 |
| map | stable | 10,000 | contains_key_miss | 1 / entries | 1 | 114,360 | 28,747 | 114,360 | 28,747 |
| map | stable | 10,000 | copied | 10,000 / entries | 1 | 304,984,008 | 304,895,992 | 30,498.40 | 30,489.60 |
| map | stable | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 324,789,116 | 323,928,106 | 32,478.91 | 32,392.81 |
| map | stable | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 148,214 | 62,601 | 4,631.69 | 1,956.28 |
| map | stable | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 161,027 | 75,414 | 5,032.09 | 2,356.69 |
| map | stable | 10,000 | edit_hit_single | 1 / entries | 1 | 546,282 | 460,181 | 546,282 | 460,181 |
| map | stable | 10,000 | edit_miss_single | 1 / entries | 1 | 132,007 | 45,906 | 132,007 | 45,906 |
| map | stable | 10,000 | extend_existing32 | 32 / entries | 1 | 2,961,834 | 2,875,733 | 92,557.31 | 89,866.66 |
| map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 1,558,302 | 1,472,201 | 48,696.94 | 46,006.28 |
| map | stable | 10,000 | extend_new32 | 32 / entries | 1 | 1,861,353 | 1,775,252 | 58,167.28 | 55,476.62 |
| map | stable | 10,000 | filter_map_half | 10,000 / entries | 1 | 151,445,373 | 151,357,357 | 15,144.54 | 15,135.74 |
| map | stable | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 164,855,184 | 163,994,174 | 16,485.52 | 16,399.42 |
| map | stable | 10,000 | find_first | 1 / entries | 1 | 207,123 | 121,510 | 207,123 | 121,510 |
| map | stable | 10,000 | find_last | 10,000 / entries | 1 | 10,209,629 | 10,124,016 | 1,020.96 | 1,012.40 |
| map | stable | 10,000 | find_middle | 5,001 / entries | 1 | 5,688,059 | 5,602,446 | 1,137.38 | 1,120.27 |
| map | stable | 10,000 | find_miss_full | 10,000 / entries | 1 | 10,209,776 | 10,124,163 | 1,020.98 | 1,012.42 |
| map | stable | 10,000 | first | 1 / calls | 1 | 207,623 | 122,010 | 207,623 | 122,010 |
| map | stable | 10,000 | fold | 10,000 / entries | 1 | 11,029,591 | 10,943,978 | 1,102.96 | 1,094.40 |
| map | stable | 10,000 | for_each | 10,000 / entries | 1 | 10,299,051 | 10,213,438 | 1,029.91 | 1,021.34 |
| map | stable | 10,000 | from_iter | 10,000 / entries | 1 | 302,386,880 | 302,298,838 | 30,238.69 | 30,229.88 |
| map | stable | 10,000 | get_hit_batch32 | 32 / entries | 1 | 1,398,668 | 1,313,178 | 43,708.38 | 41,036.81 |
| map | stable | 10,000 | get_hit_single | 1 / entries | 1 | 114,919 | 29,306 | 114,919 | 29,306 |
| map | stable | 10,000 | get_key_value_hit | 1 / entries | 1 | 114,782 | 29,169 | 114,782 | 29,169 |
| map | stable | 10,000 | get_key_value_miss | 1 / entries | 1 | 114,283 | 28,670 | 114,283 | 28,670 |
| map | stable | 10,000 | get_miss_single | 1 / entries | 1 | 114,412 | 28,799 | 114,412 | 28,799 |
| map | stable | 10,000 | insert_existing_single | 1 / entries | 1 | 523,577 | 437,476 | 523,577 | 437,476 |
| map | stable | 10,000 | insert_new_single | 1 / entries | 1 | 526,081 | 439,980 | 526,081 | 439,980 |
| map | stable | 10,000 | is_empty | 1 / calls | 1 | 96,298 | 11,085 | 96,298 | 11,085 |
| map | stable | 10,000 | iter_from_seek75_page32 | 32 / entries | 1 | 161,250 | 75,637 | 5,039.06 | 2,363.66 |
| map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 10,419,609 | 10,333,996 | 1,041.96 | 1,033.40 |
| map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 237,588 | 151,975 | 7,424.62 | 4,749.22 |
| map | stable | 10,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 185,760 | 100,147 | 5,805 | 3,129.59 |
| map | stable | 10,000 | iter_rev_full | 10,000 / entries | 1 | 10,821,340 | 10,735,727 | 1,082.13 | 1,073.57 |
| map | stable | 10,000 | iter_rev_prefix32 | 32 / entries | 1 | 182,538 | 96,925 | 5,704.31 | 3,028.91 |
| map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 7,372,115 | 7,286,502 | 737.21 | 728.65 |
| map | stable | 10,000 | keys_prefix32 | 32 / entries | 1 | 224,575 | 138,962 | 7,017.97 | 4,342.56 |
| map | stable | 10,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 179,807 | 94,086 | 5,618.97 | 2,940.19 |
| map | stable | 10,000 | keys_range_seek75_page32 | 32 / entries | 1 | 149,438 | 63,825 | 4,669.94 | 1,994.53 |
| map | stable | 10,000 | keys_rev_full | 10,000 / entries | 1 | 7,669,537 | 7,583,924 | 766.95 | 758.39 |
| map | stable | 10,000 | keys_rev_prefix32 | 32 / entries | 1 | 170,045 | 84,432 | 5,313.91 | 2,638.50 |
| map | stable | 10,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 149,560 | 63,947 | 4,673.75 | 1,998.34 |
| map | stable | 10,000 | last | 1 / calls | 1 | 135,882 | 50,269 | 135,882 | 50,269 |
| map | stable | 10,000 | len | 1 / calls | 1 | 96,296 | 11,083 | 96,296 | 11,083 |
| map | stable | 10,000 | new | 1 / calls | 1 | 399,810 | 312,193 | 399,810 | 312,193 |
| map | stable | 10,000 | pop_first | 1 / entries | 1 | 388,013 | 301,912 | 388,013 | 301,912 |
| map | stable | 10,000 | pop_last | 1 / entries | 1 | 386,205 | 300,104 | 386,205 | 300,104 |
| map | stable | 10,000 | populate | 10,000 / entry | 20 | 304,046,147 | 302,299,645 | 30,404.61 | 30,229.96 |
| map | stable | 10,000 | put_existing_single | 1 / entries | 1 | 522,887 | 436,786 | 522,887 | 436,786 |
| map | stable | 10,000 | put_new_single | 1 / entries | 1 | 525,391 | 439,290 | 525,391 | 439,290 |
| map | stable | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 361,315 | 275,594 | 11,291.09 | 8,612.31 |
| map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 330,214 | 244,601 | 10,319.19 | 7,643.78 |
| map | stable | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 180,163 | 94,442 | 5,630.09 | 2,951.31 |
| map | stable | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 149,339 | 63,726 | 4,666.84 | 1,991.44 |
| map | stable | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 360,111 | 274,390 | 11,253.47 | 8,574.69 |
| map | stable | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 329,254 | 243,641 | 10,289.19 | 7,613.78 |
| map | stable | 10,000 | remove_hit_single | 1 / entries | 1 | 382,724 | 296,623 | 382,724 | 296,623 |
| map | stable | 10,000 | remove_miss_single | 1 / entries | 1 | 132,286 | 46,185 | 132,286 | 46,185 |
| map | stable | 10,000 | replace_hit_single | 1 / entries | 1 | 546,235 | 460,134 | 546,235 | 460,134 |
| map | stable | 10,000 | replace_miss_single | 1 / entries | 1 | 131,952 | 45,851 | 131,952 | 45,851 |
| map | stable | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 552,243,512 | 551,382,502 | 55,224.35 | 55,138.25 |
| map | stable | 10,000 | retain_budget32 | 32 / entries | 1 | 2,278,912 | 2,192,811 | 71,216 | 68,525.34 |
| map | stable | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 171,801 | 86,188 | 5,368.78 | 2,693.38 |
| map | stable | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 185,278 | 99,665 | 5,789.94 | 3,114.53 |
| map | stable | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 171,315 | 85,702 | 5,353.59 | 2,678.19 |
| map | stable | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 171,305 | 85,692 | 5,353.28 | 2,677.88 |
| map | stable | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 184,638 | 99,025 | 5,769.94 | 3,094.53 |
| map | stable | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 184,247 | 98,634 | 5,757.72 | 3,082.31 |
| map | stable | 10,000 | storage | 1 / calls | 1 | 95,355 | 10,142 | 95,355 | 10,142 |
| map | stable | 10,000 | swap_existing_single | 1 / entries | 1 | 524,098 | 437,997 | 524,098 | 437,997 |
| map | stable | 10,000 | swap_new_single | 1 / entries | 1 | 526,119 | 440,018 | 526,119 | 440,018 |
| map | stable | 10,000 | take_entry_hit_single | 1 / entries | 1 | 383,445 | 297,344 | 383,445 | 297,344 |
| map | stable | 10,000 | take_entry_miss_single | 1 / entries | 1 | 132,276 | 46,175 | 132,276 | 46,175 |
| map | stable | 10,000 | take_hit_single | 1 / entries | 1 | 383,218 | 297,117 | 383,218 | 297,117 |
| map | stable | 10,000 | take_miss_single | 1 / entries | 1 | 132,270 | 46,169 | 132,270 | 46,169 |
| map | stable | 10,000 | try_extend_new32 | 32 / entries | 1 | 1,867,811 | 1,781,710 | 58,369.09 | 55,678.44 |
| map | stable | 10,000 | try_fold_full | 10,000 / entries | 1 | 20,199,957 | 20,114,344 | 2,020.00 | 2,011.43 |
| map | stable | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 269,232 | 183,619 | 8,413.50 | 5,738.09 |
| map | stable | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 147,706 | 62,093 | 4,615.81 | 1,940.41 |
| map | stable | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 160,474 | 74,861 | 5,014.81 | 2,339.41 |
| map | stable | 10,000 | upsert_existing_single | 1 / entries | 1 | 546,286 | 460,185 | 546,286 | 460,185 |
| map | stable | 10,000 | upsert_new_single | 1 / entries | 1 | 716,319 | 630,218 | 716,319 | 630,218 |
| map | stable | 10,000 | values_full | 10,000 / entries | 1 | 10,369,175 | 10,283,562 | 1,036.92 | 1,028.36 |
| map | stable | 10,000 | values_prefix32 | 32 / entries | 1 | 236,994 | 151,381 | 7,406.06 | 4,730.66 |
| map | stable | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 160,537 | 74,924 | 5,016.78 | 2,341.38 |
| map | stable | 100,000 | all_false_first | 1 / entries | 1 | 205,934 | 120,321 | 205,934 | 120,321 |
| map | stable | 100,000 | all_true_full | 100,000 / entries | 1 | 98,521,392 | 98,435,779 | 985.21 | 984.36 |
| map | stable | 100,000 | any_first | 1 / entries | 1 | 205,963 | 120,350 | 205,963 | 120,350 |
| map | stable | 100,000 | any_miss_full | 100,000 / entries | 1 | 99,421,413 | 99,335,800 | 994.21 | 993.36 |
| map | stable | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 2,902,160,876 | 2,893,722,978 | 29,021.61 | 28,937.23 |
| map | stable | 100,000 | clear_budget32 | 32 / entries | 1 | 2,153,310 | 2,067,209 | 67,290.94 | 64,600.28 |
| map | stable | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 172,747 | 87,134 | 5,398.34 | 2,722.94 |
| map | stable | 100,000 | contains_key_hit | 1 / entries | 1 | 114,630 | 29,017 | 114,630 | 29,017 |
| map | stable | 100,000 | contains_key_miss | 1 / entries | 1 | 114,506 | 28,893 | 114,506 | 28,893 |
| map | stable | 100,000 | copied | 100,000 / entries | 1 | 3,180,140,836 | 3,180,052,820 | 31,801.41 | 31,800.53 |
| map | stable | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 3,324,953,673 | 3,316,515,775 | 33,249.54 | 33,165.16 |
| map | stable | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 152,788 | 67,175 | 4,774.62 | 2,099.22 |
| map | stable | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 165,725 | 80,112 | 5,178.91 | 2,503.50 |
| map | stable | 100,000 | edit_hit_single | 1 / entries | 1 | 561,362 | 475,261 | 561,362 | 475,261 |
| map | stable | 100,000 | edit_miss_single | 1 / entries | 1 | 129,010 | 42,909 | 129,010 | 42,909 |
| map | stable | 100,000 | extend_existing32 | 32 / entries | 1 | 7,768,125 | 7,682,024 | 242,753.91 | 240,063.25 |
| map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 1,720,918 | 1,634,817 | 53,778.69 | 51,088.03 |
| map | stable | 100,000 | extend_new32 | 32 / entries | 1 | 2,488,981 | 2,402,880 | 77,780.66 | 75,090 |
| map | stable | 100,000 | filter_map_half | 100,000 / entries | 1 | 1,627,883,301 | 1,627,795,285 | 16,278.83 | 16,277.95 |
| map | stable | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 1,721,056,704 | 1,712,618,806 | 17,210.57 | 17,126.19 |
| map | stable | 100,000 | find_first | 1 / entries | 1 | 205,953 | 120,340 | 205,953 | 120,340 |
| map | stable | 100,000 | find_last | 100,000 / entries | 1 | 99,321,249 | 99,235,636 | 993.21 | 992.36 |
| map | stable | 100,000 | find_middle | 50,001 / entries | 1 | 54,167,942 | 54,082,329 | 1,083.34 | 1,081.62 |
| map | stable | 100,000 | find_miss_full | 100,000 / entries | 1 | 99,321,396 | 99,235,783 | 993.21 | 992.36 |
| map | stable | 100,000 | first | 1 / calls | 1 | 206,453 | 120,840 | 206,453 | 120,840 |
| map | stable | 100,000 | fold | 100,000 / entries | 1 | 107,521,211 | 107,435,598 | 1,075.21 | 1,074.36 |
| map | stable | 100,000 | for_each | 100,000 / entries | 1 | 100,220,671 | 100,135,058 | 1,002.21 | 1,001.35 |
| map | stable | 100,000 | from_iter | 100,000 / entries | 1 | 3,139,939,399 | 3,139,851,357 | 31,399.39 | 31,398.51 |
| map | stable | 100,000 | get_hit_batch32 | 32 / entries | 1 | 1,404,266 | 1,318,776 | 43,883.31 | 41,211.75 |
| map | stable | 100,000 | get_hit_single | 1 / entries | 1 | 115,179 | 29,566 | 115,179 | 29,566 |
| map | stable | 100,000 | get_key_value_hit | 1 / entries | 1 | 115,042 | 29,429 | 115,042 | 29,429 |
| map | stable | 100,000 | get_key_value_miss | 1 / entries | 1 | 114,429 | 28,816 | 114,429 | 28,816 |
| map | stable | 100,000 | get_miss_single | 1 / entries | 1 | 114,558 | 28,945 | 114,558 | 28,945 |
| map | stable | 100,000 | insert_existing_single | 1 / entries | 1 | 524,335 | 438,234 | 524,335 | 438,234 |
| map | stable | 100,000 | insert_new_single | 1 / entries | 1 | 525,716 | 439,615 | 525,716 | 439,615 |
| map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,298 | 11,085 | 96,298 | 11,085 |
| map | stable | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 165,948 | 80,335 | 5,185.88 | 2,510.47 |
| map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 101,421,229 | 101,335,616 | 1,014.21 | 1,013.36 |
| map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 227,417 | 141,804 | 7,106.78 | 4,431.38 |
| map | stable | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 199,820 | 114,207 | 6,244.38 | 3,568.97 |
| map | stable | 100,000 | iter_rev_full | 100,000 / entries | 1 | 105,275,874 | 105,190,261 | 1,052.76 | 1,051.90 |
| map | stable | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 203,064 | 117,451 | 6,345.75 | 3,670.34 |
| map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 71,021,303 | 70,935,690 | 710.21 | 709.36 |
| map | stable | 100,000 | keys_prefix32 | 32 / entries | 1 | 216,055 | 130,442 | 6,751.72 | 4,076.31 |
| map | stable | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 191,700 | 106,087 | 5,990.62 | 3,315.22 |
| map | stable | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 153,942 | 68,329 | 4,810.69 | 2,135.28 |
| map | stable | 100,000 | keys_rev_full | 100,000 / entries | 1 | 73,788,906 | 73,703,293 | 737.89 | 737.03 |
| map | stable | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 189,827 | 104,214 | 5,932.09 | 3,256.69 |
| map | stable | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 154,134 | 68,521 | 4,816.69 | 2,141.28 |
| map | stable | 100,000 | last | 1 / calls | 1 | 139,135 | 53,528 | 139,135 | 53,528 |
| map | stable | 100,000 | len | 1 / calls | 1 | 96,296 | 11,083 | 96,296 | 11,083 |
| map | stable | 100,000 | new | 1 / calls | 1 | 399,810 | 312,193 | 399,810 | 312,193 |
| map | stable | 100,000 | pop_first | 1 / entries | 1 | 384,101 | 298,000 | 384,101 | 298,000 |
| map | stable | 100,000 | pop_last | 1 / entries | 1 | 389,829 | 303,728 | 389,829 | 303,728 |
| map | stable | 100,000 | populate | 100,000 / entry | 196 | 4,756,345,554 | 4,739,220,961 | 47,563.46 | 47,392.21 |
| map | stable | 100,000 | put_existing_single | 1 / entries | 1 | 523,645 | 437,544 | 523,645 | 437,544 |
| map | stable | 100,000 | put_new_single | 1 / entries | 1 | 525,026 | 438,925 | 525,026 | 438,925 |
| map | stable | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 453,208 | 367,595 | 14,162.75 | 11,487.34 |
| map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 414,788 | 329,175 | 12,962.12 | 10,286.72 |
| map | stable | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 192,726 | 107,113 | 6,022.69 | 3,347.28 |
| map | stable | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 153,843 | 68,230 | 4,807.59 | 2,132.19 |
| map | stable | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 451,796 | 366,183 | 14,118.62 | 11,443.22 |
| map | stable | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 413,738 | 328,125 | 12,929.31 | 10,253.91 |
| map | stable | 100,000 | remove_hit_single | 1 / entries | 1 | 398,188 | 312,087 | 398,188 | 312,087 |
| map | stable | 100,000 | remove_miss_single | 1 / entries | 1 | 129,289 | 43,188 | 129,289 | 43,188 |
| map | stable | 100,000 | replace_hit_single | 1 / entries | 1 | 561,315 | 475,214 | 561,315 | 475,214 |
| map | stable | 100,000 | replace_miss_single | 1 / entries | 1 | 128,955 | 42,854 | 128,955 | 42,854 |
| map | stable | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 6,434,878,546 | 6,426,440,648 | 64,348.79 | 64,264.41 |
| map | stable | 100,000 | retain_budget32 | 32 / entries | 1 | 2,333,019 | 2,246,918 | 72,906.84 | 70,216.19 |
| map | stable | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 187,539 | 101,926 | 5,860.59 | 3,185.19 |
| map | stable | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 200,318 | 114,705 | 6,259.94 | 3,584.53 |
| map | stable | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 187,053 | 101,440 | 5,845.41 | 3,170 |
| map | stable | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 187,043 | 101,430 | 5,845.09 | 3,169.69 |
| map | stable | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 198,698 | 113,085 | 6,209.31 | 3,533.91 |
| map | stable | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 199,287 | 113,674 | 6,227.72 | 3,552.31 |
| map | stable | 100,000 | storage | 1 / calls | 1 | 95,355 | 10,142 | 95,355 | 10,142 |
| map | stable | 100,000 | swap_existing_single | 1 / entries | 1 | 524,856 | 438,755 | 524,856 | 438,755 |
| map | stable | 100,000 | swap_new_single | 1 / entries | 1 | 525,754 | 439,653 | 525,754 | 439,653 |
| map | stable | 100,000 | take_entry_hit_single | 1 / entries | 1 | 398,968 | 312,867 | 398,968 | 312,867 |
| map | stable | 100,000 | take_entry_miss_single | 1 / entries | 1 | 129,766 | 43,665 | 129,766 | 43,665 |
| map | stable | 100,000 | take_hit_single | 1 / entries | 1 | 398,682 | 312,581 | 398,682 | 312,581 |
| map | stable | 100,000 | take_miss_single | 1 / entries | 1 | 129,273 | 43,172 | 129,273 | 43,172 |
| map | stable | 100,000 | try_extend_new32 | 32 / entries | 1 | 2,495,462 | 2,409,361 | 77,983.19 | 75,292.53 |
| map | stable | 100,000 | try_fold_full | 100,000 / entries | 1 | 199,221,577 | 199,135,964 | 1,992.22 | 1,991.36 |
| map | stable | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 259,061 | 173,448 | 8,095.66 | 5,420.25 |
| map | stable | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 152,280 | 66,667 | 4,758.75 | 2,083.34 |
| map | stable | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 165,402 | 79,789 | 5,168.81 | 2,493.41 |
| map | stable | 100,000 | upsert_existing_single | 1 / entries | 1 | 561,366 | 475,265 | 561,366 | 475,265 |
| map | stable | 100,000 | upsert_new_single | 1 / entries | 1 | 712,957 | 626,856 | 712,957 | 626,856 |
| map | stable | 100,000 | values_full | 100,000 / entries | 1 | 100,920,795 | 100,835,182 | 1,009.21 | 1,008.35 |
| map | stable | 100,000 | values_prefix32 | 32 / entries | 1 | 226,823 | 141,210 | 7,088.22 | 4,412.81 |
| map | stable | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 165,235 | 79,622 | 5,163.59 | 2,488.19 |
| node-store | retained | 100 | contains-batch | 32 / call | 1 | 216,024 | 130,794 | 6,750.75 | 4,087.31 |
| node-store | retained | 100 | contains-missing | 1 / call | 1 | 100,067 | 14,793 | 100,067 | 14,793 |
| node-store | retained | 100 | contains-single | 1 / call | 1 | 99,828 | 14,699 | 99,828 | 14,699 |
| node-store | retained | 100 | edit-batch | 32 / call | 1 | 664,196 | 578,395 | 20,756.12 | 18,074.84 |
| node-store | retained | 100 | edit-single | 1 / call | 1 | 190,814 | 105,114 | 190,814 | 105,114 |
| node-store | retained | 100 | get-batch | 32 / call | 1 | 231,341 | 146,111 | 7,229.41 | 4,565.97 |
| node-store | retained | 100 | get-missing | 1 / call | 1 | 100,172 | 14,898 | 100,172 | 14,898 |
| node-store | retained | 100 | get-single | 1 / call | 1 | 100,336 | 15,207 | 100,336 | 15,207 |
| node-store | retained | 100 | ids-full | 100 / entry | 1 | 239,900 | 154,771 | 2,399 | 1,547.71 |
| node-store | retained | 100 | ids-try-next | 100 / entry | 1 | 238,503 | 153,374 | 2,385.03 | 1,533.74 |
| node-store | retained | 100 | insert-batch | 32 / call | 1 | 933,303 | 847,006 | 29,165.72 | 26,468.94 |
| node-store | retained | 100 | insert-single | 1 / call | 1 | 197,265 | 111,202 | 197,265 | 111,202 |
| node-store | retained | 100 | is-empty | 1 / call | 1 | 95,189 | 10,299 | 95,189 | 10,299 |
| node-store | retained | 100 | iter-from-after-last | 1 / call | 1 | 112,150 | 27,021 | 112,150 | 27,021 |
| node-store | retained | 100 | iter-from-middle | 32 / entry | 1 | 144,482 | 59,353 | 4,515.06 | 1,854.78 |
| node-store | retained | 100 | iter-full | 100 / entry | 1 | 188,385 | 103,256 | 1,883.85 | 1,032.56 |
| node-store | retained | 100 | iter-ids-full | 100 / entry | 1 | 239,961 | 154,832 | 2,399.61 | 1,548.32 |
| node-store | retained | 100 | iter-try-next | 100 / entry | 1 | 187,032 | 101,903 | 1,870.32 | 1,019.03 |
| node-store | retained | 100 | iter-try-next-id | 100 / entry | 1 | 238,477 | 153,348 | 2,384.77 | 1,533.48 |
| node-store | retained | 100 | len | 1 / call | 1 | 95,198 | 10,308 | 95,198 | 10,308 |
| node-store | retained | 100 | populate | 100 / entry | 1 | 2,627,322 | 2,541,473 | 26,273.22 | 25,414.73 |
| node-store | retained | 100 | remove-batch | 32 / call | 1 | 2,519,816 | 2,434,015 | 78,744.25 | 76,062.97 |
| node-store | retained | 100 | remove-missing | 1 / call | 1 | 125,556 | 39,711 | 125,556 | 39,711 |
| node-store | retained | 100 | remove-single | 1 / call | 1 | 325,465 | 239,765 | 325,465 | 239,765 |
| node-store | retained | 100 | scan-after-last | 1 / call | 1 | 111,241 | 26,112 | 111,241 | 26,112 |
| node-store | retained | 100 | scan-after-removed | 1 / call | 1 | 245,022 | 159,628 | 245,022 | 159,628 |
| node-store | retained | 100 | scan-middle | 1 / call | 1 | 234,894 | 149,500 | 234,894 | 149,500 |
| node-store | retained | 100 | scan-pages-256 | 100 / entry | 1 | 217,950 | 132,821 | 2,179.50 | 1,328.21 |
| node-store | retained | 100 | scan-pages-32 | 100 / entry | 1 | 259,697 | 174,568 | 2,596.97 | 1,745.68 |
| node-store | retained | 100 | scan-prefix | 1 / call | 1 | 232,783 | 147,389 | 232,783 | 147,389 |
| node-store | retained | 100 | scan-zero | 1 / call | 1 | 91,125 | 6,235 | 91,125 | 6,235 |
| node-store | retained | 10,000 | contains-batch | 32 / call | 1 | 1,613,510 | 1,528,009 | 50,422.19 | 47,750.28 |
| node-store | retained | 10,000 | contains-missing | 1 / call | 1 | 341,720 | 256,223 | 341,720 | 256,223 |
| node-store | retained | 10,000 | contains-single | 1 / call | 1 | 261,581 | 176,097 | 261,581 | 176,097 |
| node-store | retained | 10,000 | edit-batch | 32 / call | 1 | 3,499,057 | 3,412,989 | 109,345.53 | 106,655.91 |
| node-store | retained | 10,000 | edit-single | 1 / call | 1 | 594,650 | 508,582 | 594,650 | 508,582 |
| node-store | retained | 10,000 | get-batch | 32 / call | 1 | 1,628,827 | 1,543,326 | 50,900.84 | 48,228.94 |
| node-store | retained | 10,000 | get-missing | 1 / call | 1 | 341,816 | 256,319 | 341,816 | 256,319 |
| node-store | retained | 10,000 | get-single | 1 / call | 1 | 342,071 | 256,587 | 342,071 | 256,587 |
| node-store | retained | 10,000 | ids-full | 10,000 / entry | 1 | 15,199,106 | 15,113,622 | 1,519.91 | 1,511.36 |
| node-store | retained | 10,000 | ids-try-next | 10,000 / entry | 1 | 15,098,824 | 15,013,340 | 1,509.88 | 1,501.33 |
| node-store | retained | 10,000 | insert-batch | 32 / call | 1 | 1,590,700 | 1,504,631 | 49,709.38 | 47,019.72 |
| node-store | retained | 10,000 | insert-single | 1 / call | 1 | 864,871 | 778,430 | 864,871 | 778,430 |
| node-store | retained | 10,000 | is-empty | 1 / call | 1 | 95,681 | 10,550 | 95,681 | 10,550 |
| node-store | retained | 10,000 | iter-from-after-last | 1 / call | 1 | 359,758 | 274,274 | 359,758 | 274,274 |
| node-store | retained | 10,000 | iter-from-middle | 32 / entry | 1 | 381,487 | 296,003 | 11,921.47 | 9,250.09 |
| node-store | retained | 10,000 | iter-full | 10,000 / entry | 1 | 9,951,708 | 9,866,224 | 995.17 | 986.62 |
| node-store | retained | 10,000 | iter-ids-full | 10,000 / entry | 1 | 15,199,167 | 15,113,683 | 1,519.92 | 1,511.37 |
| node-store | retained | 10,000 | iter-try-next | 10,000 / entry | 1 | 9,851,464 | 9,765,980 | 985.15 | 976.60 |
| node-store | retained | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 15,098,798 | 15,013,314 | 1,509.88 | 1,501.33 |
| node-store | retained | 10,000 | len | 1 / call | 1 | 95,690 | 10,559 | 95,690 | 10,559 |
| node-store | retained | 10,000 | populate | 10,000 / entry | 20 | 269,884,748 | 268,167,123 | 26,988.47 | 26,816.71 |
| node-store | retained | 10,000 | remove-batch | 32 / call | 1 | 8,246,039 | 8,159,971 | 257,688.72 | 254,999.09 |
| node-store | retained | 10,000 | remove-missing | 1 / call | 1 | 367,653 | 281,585 | 367,653 | 281,585 |
| node-store | retained | 10,000 | remove-single | 1 / call | 1 | 1,090,407 | 1,004,339 | 1,090,407 | 1,004,339 |
| node-store | retained | 10,000 | scan-after-last | 1 / call | 1 | 358,806 | 273,322 | 358,806 | 273,322 |
| node-store | retained | 10,000 | scan-after-removed | 1 / call | 1 | 580,383 | 494,989 | 580,383 | 494,989 |
| node-store | retained | 10,000 | scan-middle | 1 / call | 1 | 493,193 | 407,823 | 493,193 | 407,823 |
| node-store | retained | 10,000 | scan-pages-256 | 10,000 / entry | 1 | 13,618,916 | 13,533,432 | 1,361.89 | 1,353.34 |
| node-store | retained | 10,000 | scan-pages-32 | 10,000 / entry | 1 | 17,705,967 | 17,620,483 | 1,770.60 | 1,762.05 |
| node-store | retained | 10,000 | scan-prefix | 1 / call | 1 | 309,462 | 224,079 | 309,462 | 224,079 |
| node-store | retained | 10,000 | scan-zero | 1 / call | 1 | 91,617 | 6,486 | 91,617 | 6,486 |
| node-store | retained | 100,000 | contains-batch | 32 / call | 1 | 4,419,803 | 4,334,305 | 138,118.84 | 135,447.03 |
| node-store | retained | 100,000 | contains-missing | 1 / call | 1 | 261,874 | 176,358 | 261,874 | 176,358 |
| node-store | retained | 100,000 | contains-single | 1 / call | 1 | 341,845 | 256,358 | 341,845 | 256,358 |
| node-store | retained | 100,000 | edit-batch | 32 / call | 1 | 11,583,977 | 11,497,905 | 361,999.28 | 359,309.53 |
| node-store | retained | 100,000 | edit-single | 1 / call | 1 | 675,296 | 589,238 | 675,296 | 589,238 |
| node-store | retained | 100,000 | get-batch | 32 / call | 1 | 6,435,120 | 6,349,622 | 201,097.50 | 198,425.69 |
| node-store | retained | 100,000 | get-missing | 1 / call | 1 | 261,979 | 176,463 | 261,979 | 176,463 |
| node-store | retained | 100,000 | get-single | 1 / call | 1 | 422,344 | 336,857 | 422,344 | 336,857 |
| node-store | retained | 100,000 | ids-full | 100,000 / entry | 1 | 149,773,635 | 149,688,148 | 1,497.74 | 1,496.88 |
| node-store | retained | 100,000 | ids-try-next | 100,000 / entry | 1 | 148,773,476 | 148,687,989 | 1,487.73 | 1,486.88 |
| node-store | retained | 100,000 | insert-batch | 32 / call | 1 | 1,591,684 | 1,505,615 | 49,740.12 | 47,050.47 |
| node-store | retained | 100,000 | insert-single | 1 / call | 1 | 855,309 | 768,888 | 855,309 | 768,888 |
| node-store | retained | 100,000 | is-empty | 1 / call | 1 | 95,665 | 10,531 | 95,665 | 10,531 |
| node-store | retained | 100,000 | iter-from-after-last | 1 / call | 1 | 279,775 | 194,288 | 279,775 | 194,288 |
| node-store | retained | 100,000 | iter-from-middle | 32 / entry | 1 | 461,441 | 375,954 | 14,420.03 | 11,748.56 |
| node-store | retained | 100,000 | iter-full | 100,000 / entry | 1 | 97,293,112 | 97,207,625 | 972.93 | 972.08 |
| node-store | retained | 100,000 | iter-ids-full | 100,000 / entry | 1 | 149,773,696 | 149,688,209 | 1,497.74 | 1,496.88 |
| node-store | retained | 100,000 | iter-try-next | 100,000 / entry | 1 | 96,293,431 | 96,207,944 | 962.93 | 962.08 |
| node-store | retained | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 148,773,450 | 148,687,963 | 1,487.73 | 1,486.88 |
| node-store | retained | 100,000 | len | 1 / call | 1 | 95,674 | 10,540 | 95,674 | 10,540 |
| node-store | retained | 100,000 | populate | 100,000 / entry | 196 | 2,810,028,512 | 2,793,206,292 | 28,100.29 | 27,932.06 |
| node-store | retained | 100,000 | remove-batch | 32 / call | 1 | 24,552,825 | 24,466,753 | 767,275.78 | 764,586.03 |
| node-store | retained | 100,000 | remove-missing | 1 / call | 1 | 287,822 | 201,735 | 287,822 | 201,735 |
| node-store | retained | 100,000 | remove-single | 1 / call | 1 | 1,738,210 | 1,652,152 | 1,738,210 | 1,652,152 |
| node-store | retained | 100,000 | scan-after-last | 1 / call | 1 | 278,934 | 193,447 | 278,934 | 193,447 |
| node-store | retained | 100,000 | scan-after-removed | 1 / call | 1 | 497,712 | 412,318 | 497,712 | 412,318 |
| node-store | retained | 100,000 | scan-middle | 1 / call | 1 | 573,782 | 488,437 | 573,782 | 488,437 |
| node-store | retained | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 134,716,713 | 134,631,226 | 1,347.17 | 1,346.31 |
| node-store | retained | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 175,454,852 | 175,369,365 | 1,754.55 | 1,753.69 |
| node-store | retained | 100,000 | scan-prefix | 1 / call | 1 | 324,238 | 238,893 | 324,238 | 238,893 |
| node-store | retained | 100,000 | scan-zero | 1 / call | 1 | 91,601 | 6,467 | 91,601 | 6,467 |
| node-store | stable | 100 | contains-batch | 32 / call | 1 | 437,065 | 351,462 | 13,658.28 | 10,983.19 |
| node-store | stable | 100 | contains-missing | 1 / call | 1 | 109,665 | 24,052 | 109,665 | 24,052 |
| node-store | stable | 100 | contains-single | 1 / call | 1 | 109,953 | 24,350 | 109,953 | 24,350 |
| node-store | stable | 100 | edit-batch | 32 / call | 1 | 1,100,628 | 1,014,454 | 34,394.62 | 31,701.69 |
| node-store | stable | 100 | edit-single | 1 / call | 1 | 365,207 | 279,033 | 365,207 | 279,033 |
| node-store | stable | 100 | get-batch | 32 / call | 1 | 455,678 | 370,075 | 14,239.94 | 11,564.84 |
| node-store | stable | 100 | get-missing | 1 / call | 1 | 109,779 | 24,166 | 109,779 | 24,166 |
| node-store | stable | 100 | get-single | 1 / call | 1 | 110,312 | 24,709 | 110,312 | 24,709 |
| node-store | stable | 100 | ids-full | 100 / entry | 1 | 334,074 | 248,471 | 3,340.74 | 2,484.71 |
| node-store | stable | 100 | ids-try-next | 100 / entry | 1 | 332,672 | 247,069 | 3,326.72 | 2,470.69 |
| node-store | stable | 100 | insert-batch | 32 / call | 1 | 1,213,301 | 1,126,871 | 37,915.66 | 35,214.72 |
| node-store | stable | 100 | insert-single | 1 / call | 1 | 366,885 | 280,592 | 366,885 | 280,592 |
| node-store | stable | 100 | is-empty | 1 / call | 1 | 96,085 | 10,964 | 96,085 | 10,964 |
| node-store | stable | 100 | iter-from-after-last | 1 / call | 1 | 122,257 | 36,654 | 122,257 | 36,654 |
| node-store | stable | 100 | iter-from-middle | 32 / entry | 1 | 234,672 | 149,069 | 7,333.50 | 4,658.41 |
| node-store | stable | 100 | iter-full | 100 / entry | 1 | 282,359 | 196,756 | 2,823.59 | 1,967.56 |
| node-store | stable | 100 | iter-ids-full | 100 / entry | 1 | 334,135 | 248,532 | 3,341.35 | 2,485.32 |
| node-store | stable | 100 | iter-try-next | 100 / entry | 1 | 280,995 | 195,392 | 2,809.95 | 1,953.92 |
| node-store | stable | 100 | iter-try-next-id | 100 / entry | 1 | 332,646 | 247,043 | 3,326.46 | 2,470.43 |
| node-store | stable | 100 | len | 1 / call | 1 | 96,094 | 10,973 | 96,094 | 10,973 |
| node-store | stable | 100 | populate | 100 / entry | 1 | 2,852,557 | 2,766,381 | 28,525.57 | 27,663.81 |
| node-store | stable | 100 | remove-batch | 32 / call | 1 | 2,854,253 | 2,768,079 | 89,195.41 | 86,502.47 |
| node-store | stable | 100 | remove-missing | 1 / call | 1 | 135,327 | 49,143 | 135,327 | 49,143 |
| node-store | stable | 100 | remove-single | 1 / call | 1 | 499,935 | 413,761 | 499,935 | 413,761 |
| node-store | stable | 100 | scan-after-last | 1 / call | 1 | 121,071 | 35,468 | 121,071 | 35,468 |
| node-store | stable | 100 | scan-after-removed | 1 / call | 1 | 353,793 | 268,049 | 353,793 | 268,049 |
| node-store | stable | 100 | scan-middle | 1 / call | 1 | 332,696 | 246,952 | 332,696 | 246,952 |
| node-store | stable | 100 | scan-pages-256 | 100 / entry | 1 | 321,859 | 236,256 | 3,218.59 | 2,362.56 |
| node-store | stable | 100 | scan-pages-32 | 100 / entry | 1 | 376,595 | 290,992 | 3,765.95 | 2,909.92 |
| node-store | stable | 100 | scan-prefix | 1 / call | 1 | 323,000 | 237,256 | 323,000 | 237,256 |
| node-store | stable | 100 | scan-zero | 1 / call | 1 | 91,901 | 6,780 | 91,901 | 6,780 |
| node-store | stable | 10,000 | contains-batch | 32 / call | 1 | 1,226,166 | 1,140,546 | 38,317.69 | 35,642.06 |
| node-store | stable | 10,000 | contains-missing | 1 / call | 1 | 114,857 | 29,251 | 114,857 | 29,251 |
| node-store | stable | 10,000 | contains-single | 1 / call | 1 | 114,892 | 29,163 | 114,892 | 29,163 |
| node-store | stable | 10,000 | edit-batch | 32 / call | 1 | 4,148,756 | 4,062,576 | 129,648.62 | 126,955.50 |
| node-store | stable | 10,000 | edit-single | 1 / call | 1 | 615,772 | 529,472 | 615,772 | 529,472 |
| node-store | stable | 10,000 | get-batch | 32 / call | 1 | 1,244,779 | 1,159,159 | 38,899.34 | 36,223.72 |
| node-store | stable | 10,000 | get-missing | 1 / call | 1 | 114,962 | 29,356 | 114,962 | 29,356 |
| node-store | stable | 10,000 | get-single | 1 / call | 1 | 115,494 | 29,765 | 115,494 | 29,765 |
| node-store | stable | 10,000 | ids-full | 10,000 / entry | 1 | 15,780,026 | 15,694,297 | 1,578.00 | 1,569.43 |
| node-store | stable | 10,000 | ids-try-next | 10,000 / entry | 1 | 15,679,633 | 15,593,904 | 1,567.96 | 1,559.39 |
| node-store | stable | 10,000 | insert-batch | 32 / call | 1 | 1,990,783 | 1,904,354 | 62,211.97 | 59,511.06 |
| node-store | stable | 10,000 | insert-single | 1 / call | 1 | 950,911 | 864,264 | 950,911 | 864,264 |
| node-store | stable | 10,000 | is-empty | 1 / call | 1 | 96,666 | 11,187 | 96,666 | 11,187 |
| node-store | stable | 10,000 | iter-from-after-last | 1 / call | 1 | 133,083 | 47,354 | 133,083 | 47,354 |
| node-store | stable | 10,000 | iter-from-middle | 32 / entry | 1 | 316,559 | 230,830 | 9,892.47 | 7,213.44 |
| node-store | stable | 10,000 | iter-full | 10,000 / entry | 1 | 10,478,163 | 10,392,434 | 1,047.82 | 1,039.24 |
| node-store | stable | 10,000 | iter-ids-full | 10,000 / entry | 1 | 15,780,087 | 15,694,358 | 1,578.01 | 1,569.44 |
| node-store | stable | 10,000 | iter-try-next | 10,000 / entry | 1 | 10,377,808 | 10,292,079 | 1,037.78 | 1,029.21 |
| node-store | stable | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 15,679,607 | 15,593,878 | 1,567.96 | 1,559.39 |
| node-store | stable | 10,000 | len | 1 / call | 1 | 96,675 | 11,196 | 96,675 | 11,196 |
| node-store | stable | 10,000 | populate | 10,000 / entry | 20 | 340,208,491 | 338,486,717 | 34,020.85 | 33,848.67 |
| node-store | stable | 10,000 | remove-batch | 32 / call | 1 | 9,093,542 | 9,007,351 | 284,173.19 | 281,479.72 |
| node-store | stable | 10,000 | remove-missing | 1 / call | 1 | 141,896 | 55,494 | 141,896 | 55,494 |
| node-store | stable | 10,000 | remove-single | 1 / call | 1 | 1,198,652 | 1,112,352 | 1,198,652 | 1,112,352 |
| node-store | stable | 10,000 | scan-after-last | 1 / call | 1 | 132,139 | 46,410 | 132,139 | 46,410 |
| node-store | stable | 10,000 | scan-after-removed | 1 / call | 1 | 432,900 | 347,415 | 432,900 | 347,415 |
| node-store | stable | 10,000 | scan-middle | 1 / call | 1 | 431,200 | 345,585 | 431,200 | 345,585 |
| node-store | stable | 10,000 | scan-pages-256 | 10,000 / entry | 1 | 15,531,693 | 15,445,964 | 1,553.17 | 1,544.60 |
| node-store | stable | 10,000 | scan-pages-32 | 10,000 / entry | 1 | 21,737,174 | 21,651,445 | 2,173.72 | 2,165.14 |
| node-store | stable | 10,000 | scan-prefix | 1 / call | 1 | 341,950 | 256,335 | 341,950 | 256,335 |
| node-store | stable | 10,000 | scan-zero | 1 / call | 1 | 92,602 | 7,123 | 92,602 | 7,123 |
| node-store | stable | 100,000 | contains-batch | 32 / call | 1 | 672,452 | 586,726 | 21,014.12 | 18,335.19 |
| node-store | stable | 100,000 | contains-missing | 1 / call | 1 | 115,191 | 29,354 | 115,191 | 29,354 |
| node-store | stable | 100,000 | contains-single | 1 / call | 1 | 115,243 | 29,399 | 115,243 | 29,399 |
| node-store | stable | 100,000 | edit-batch | 32 / call | 1 | 12,159,710 | 12,073,400 | 379,990.94 | 377,293.75 |
| node-store | stable | 100,000 | edit-single | 1 / call | 1 | 696,490 | 610,062 | 696,490 | 610,062 |
| node-store | stable | 100,000 | get-batch | 32 / call | 1 | 691,065 | 605,339 | 21,595.78 | 18,916.84 |
| node-store | stable | 100,000 | get-missing | 1 / call | 1 | 115,296 | 29,459 | 115,296 | 29,459 |
| node-store | stable | 100,000 | get-single | 1 / call | 1 | 115,956 | 30,112 | 115,956 | 30,112 |
| node-store | stable | 100,000 | ids-full | 100,000 / entry | 1 | 154,759,554 | 154,673,697 | 1,547.60 | 1,546.74 |
| node-store | stable | 100,000 | ids-try-next | 100,000 / entry | 1 | 153,759,174 | 153,673,317 | 1,537.59 | 1,536.73 |
| node-store | stable | 100,000 | insert-batch | 32 / call | 1 | 1,982,982 | 1,896,681 | 61,968.19 | 59,271.28 |
| node-store | stable | 100,000 | insert-single | 1 / call | 1 | 946,033 | 859,252 | 946,033 | 859,252 |
| node-store | stable | 100,000 | is-empty | 1 / call | 1 | 96,784 | 11,317 | 96,784 | 11,317 |
| node-store | stable | 100,000 | iter-from-after-last | 1 / call | 1 | 133,160 | 47,316 | 133,160 | 47,316 |
| node-store | stable | 100,000 | iter-from-middle | 32 / entry | 1 | 316,375 | 230,531 | 9,886.72 | 7,204.09 |
| node-store | stable | 100,000 | iter-full | 100,000 / entry | 1 | 101,729,566 | 101,643,709 | 1,017.30 | 1,016.44 |
| node-store | stable | 100,000 | iter-ids-full | 100,000 / entry | 1 | 154,759,615 | 154,673,758 | 1,547.60 | 1,546.74 |
| node-store | stable | 100,000 | iter-try-next | 100,000 / entry | 1 | 100,729,228 | 100,643,371 | 1,007.29 | 1,006.43 |
| node-store | stable | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 153,759,148 | 153,673,291 | 1,537.59 | 1,536.73 |
| node-store | stable | 100,000 | len | 1 / call | 1 | 96,793 | 11,326 | 96,793 | 11,326 |
| node-store | stable | 100,000 | populate | 100,000 / entry | 196 | 3,568,430,568 | 3,551,553,106 | 35,684.31 | 35,515.53 |
| node-store | stable | 100,000 | remove-batch | 32 / call | 1 | 23,332,154 | 23,245,844 | 729,129.81 | 726,432.62 |
| node-store | stable | 100,000 | remove-missing | 1 / call | 1 | 141,792 | 55,391 | 141,792 | 55,391 |
| node-store | stable | 100,000 | remove-single | 1 / call | 1 | 1,851,256 | 1,764,828 | 1,851,256 | 1,764,828 |
| node-store | stable | 100,000 | scan-after-last | 1 / call | 1 | 132,325 | 46,481 | 132,325 | 46,481 |
| node-store | stable | 100,000 | scan-after-removed | 1 / call | 1 | 439,031 | 353,422 | 439,031 | 353,422 |
| node-store | stable | 100,000 | scan-middle | 1 / call | 1 | 428,697 | 342,954 | 428,697 | 342,954 |
| node-store | stable | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 151,882,053 | 151,796,196 | 1,518.82 | 1,517.96 |
| node-store | stable | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 214,076,810 | 213,990,953 | 2,140.77 | 2,139.91 |
| node-store | stable | 100,000 | scan-prefix | 1 / call | 1 | 342,505 | 256,637 | 342,505 | 256,637 |
| node-store | stable | 100,000 | scan-zero | 1 / call | 1 | 92,622 | 7,155 | 92,622 | 7,155 |
| radix-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 7,177,768 | 7,092,006 | 71,777.68 | 70,920.06 |
| radix-map | retained | 100 | clear_step32 | 32 / entries | 1 | 2,682,084 | 2,596,706 | 83,815.12 | 81,147.06 |
| radix-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 177,041 | 92,151 | 177,041 | 92,151 |
| radix-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 176,313 | 91,423 | 176,313 | 91,423 |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 181,021 | 96,131 | 60,340.33 | 32,043.67 |
| radix-map | retained | 100 | corpus32_longest_prefix | 1 / calls | 1 | 187,128 | 101,854 | 187,128 | 101,854 |
| radix-map | retained | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 412,280 | 326,926 | 15,856.92 | 12,574.08 |
| radix-map | retained | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 388,803 | 303,350 | 19,440.15 | 15,167.50 |
| radix-map | retained | 100 | corpus32_range | 15 / auxiliary entries | 1 | 336,511 | 251,022 | 22,434.07 | 16,734.80 |
| radix-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 433,454 | 348,564 | 4,334.54 | 3,485.64 |
| radix-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 359,073 | 274,183 | 3,590.73 | 2,741.83 |
| radix-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 359,068 | 273,690 | 359,068 | 273,690 |
| radix-map | retained | 100 | first | 1 / calls | 1 | 198,572 | 113,682 | 198,572 | 113,682 |
| radix-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 254,425 | 169,535 | 7,950.78 | 5,297.97 |
| radix-map | retained | 100 | get_hit_single | 1 / calls | 1 | 177,067 | 92,177 | 177,067 | 92,177 |
| radix-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 230,265 | 145,375 | 7,195.78 | 4,542.97 |
| radix-map | retained | 100 | get_miss_single | 1 / calls | 1 | 176,312 | 91,422 | 176,312 | 91,422 |
| radix-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 356,962 | 271,584 | 356,962 | 271,584 |
| radix-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,509,409 | 1,424,031 | 47,169.03 | 44,500.97 |
| radix-map | retained | 100 | insert_new_single | 1 / calls | 1 | 383,034 | 297,656 | 383,034 | 297,656 |
| radix-map | retained | 100 | is_empty | 1 / calls | 1 | 95,166 | 10,276 | 95,166 | 10,276 |
| radix-map | retained | 100 | iter_full | 100 / entries | 1 | 438,101 | 353,211 | 4,381.01 | 3,532.11 |
| radix-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 272,861 | 187,971 | 8,526.91 | 5,874.09 |
| radix-map | retained | 100 | keys_full | 100 / entries | 1 | 433,738 | 348,848 | 4,337.38 | 3,488.48 |
| radix-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 431,213 | 346,323 | 4,312.13 | 3,463.23 |
| radix-map | retained | 100 | last | 1 / calls | 1 | 194,851 | 109,961 | 194,851 | 109,961 |
| radix-map | retained | 100 | len | 1 / calls | 1 | 95,153 | 10,263 | 95,153 | 10,263 |
| radix-map | retained | 100 | longest_prefix_hit | 1 / calls | 1 | 178,574 | 93,684 | 178,574 | 93,684 |
| radix-map | retained | 100 | longest_prefix_miss | 1 / calls | 1 | 175,890 | 91,000 | 175,890 | 91,000 |
| radix-map | retained | 100 | new_empty | 1 / calls | 1 | 244,173 | 156,910 | 244,173 | 156,910 |
| radix-map | retained | 100 | page_first32 | 32 / entries | 1 | 280,579 | 195,689 | 8,768.09 | 6,115.28 |
| radix-map | retained | 100 | page_seek75_next32 | 24 / entries | 1 | 321,301 | 236,411 | 13,387.54 | 9,850.46 |
| radix-map | retained | 100 | populate | 100 / entry | 1 | 2,917,420 | 2,831,819 | 29,174.20 | 28,318.19 |
| radix-map | retained | 100 | prefix_iter_group | 100 / entries | 1 | 554,721 | 469,831 | 5,547.21 | 4,698.31 |
| radix-map | retained | 100 | prefix_miss | 1 / calls | 1 | 214,455 | 129,565 | 214,455 | 129,565 |
| radix-map | retained | 100 | prefix_page32 | 32 / entries | 1 | 320,248 | 235,358 | 10,007.75 | 7,354.94 |
| radix-map | retained | 100 | put_existing_single | 1 / calls | 1 | 356,249 | 270,871 | 356,249 | 270,871 |
| radix-map | retained | 100 | put_new_single | 1 / calls | 1 | 382,321 | 296,943 | 382,321 | 296,943 |
| radix-map | retained | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 357,194 | 272,304 | 14,287.76 | 10,892.16 |
| radix-map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 360,352 | 275,462 | 14,414.08 | 11,018.48 |
| radix-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 387,755 | 302,377 | 387,755 | 302,377 |
| radix-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 192,386 | 107,008 | 192,386 | 107,008 |
| radix-map | retained | 100 | storage | 1 / calls | 1 | 94,344 | 9,454 | 94,344 | 9,454 |
| radix-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 359,055 | 273,677 | 359,055 | 273,677 |
| radix-map | retained | 100 | swap_new_single | 1 / calls | 1 | 384,382 | 299,004 | 384,382 | 299,004 |
| radix-map | retained | 100 | take_hit_single | 1 / calls | 1 | 389,851 | 304,473 | 389,851 | 304,473 |
| radix-map | retained | 100 | take_miss_single | 1 / calls | 1 | 175,794 | 90,416 | 175,794 | 90,416 |
| radix-map | retained | 100 | try_next_full | 100 / entries | 1 | 434,584 | 349,694 | 4,345.84 | 3,496.94 |
| radix-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 430,897 | 346,007 | 4,308.97 | 3,460.07 |
| radix-map | retained | 100 | values_full | 100 / entries | 1 | 359,439 | 274,549 | 3,594.39 | 2,745.49 |
| radix-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 357,997 | 273,107 | 3,579.97 | 2,731.07 |
| radix-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 875,208,148 | 874,350,528 | 87,520.81 | 87,435.05 |
| radix-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 5,410,134 | 5,324,756 | 169,066.69 | 166,398.62 |
| radix-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 257,990 | 173,100 | 257,990 | 173,100 |
| radix-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 97,394 | 12,504 | 97,394 | 12,504 |
| radix-map | retained | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 181,021 | 96,131 | 60,340.33 | 32,043.67 |
| radix-map | retained | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 186,945 | 101,692 | 186,945 | 101,692 |
| radix-map | retained | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 413,155 | 327,647 | 15,890.58 | 12,601.81 |
| radix-map | retained | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 388,615 | 303,107 | 19,430.75 | 15,155.35 |
| radix-map | retained | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 336,076 | 250,947 | 22,405.07 | 16,729.80 |
| radix-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 28,013,397 | 27,928,507 | 2,801.34 | 2,792.85 |
| radix-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 18,336,956 | 18,252,066 | 1,833.70 | 1,825.21 |
| radix-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 449,431 | 364,053 | 449,431 | 364,053 |
| radix-map | retained | 10,000 | first | 1 / calls | 1 | 288,103 | 203,213 | 288,103 | 203,213 |
| radix-map | retained | 10,000 | get_hit_batch32 | 32 / keys | 1 | 1,165,839 | 1,080,949 | 36,432.47 | 33,779.66 |
| radix-map | retained | 10,000 | get_hit_single | 1 / calls | 1 | 258,016 | 173,126 | 258,016 | 173,126 |
| radix-map | retained | 10,000 | get_miss_batch32 | 32 / keys | 1 | 185,738 | 100,848 | 5,804.31 | 3,151.50 |
| radix-map | retained | 10,000 | get_miss_single | 1 / calls | 1 | 97,393 | 12,503 | 97,393 | 12,503 |
| radix-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 446,376 | 360,998 | 446,376 | 360,998 |
| radix-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 1,273,882 | 1,188,126 | 39,808.81 | 37,128.94 |
| radix-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 546,232 | 460,383 | 546,232 | 460,383 |
| radix-map | retained | 10,000 | is_empty | 1 / calls | 1 | 95,286 | 10,396 | 95,286 | 10,396 |
| radix-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 26,236,944 | 26,152,054 | 2,623.69 | 2,615.21 |
| radix-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,162,272 | 1,077,382 | 36,321 | 33,668.19 |
| radix-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 25,767,281 | 25,682,391 | 2,576.73 | 2,568.24 |
| radix-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 27,803,256 | 27,718,366 | 2,780.33 | 2,771.84 |
| radix-map | retained | 10,000 | last | 1 / calls | 1 | 187,450 | 102,560 | 187,450 | 102,560 |
| radix-map | retained | 10,000 | len | 1 / calls | 1 | 95,273 | 10,383 | 95,273 | 10,383 |
| radix-map | retained | 10,000 | longest_prefix_hit | 1 / calls | 1 | 259,414 | 174,524 | 259,414 | 174,524 |
| radix-map | retained | 10,000 | longest_prefix_miss | 1 / calls | 1 | 96,973 | 12,083 | 96,973 | 12,083 |
| radix-map | retained | 10,000 | new_empty | 1 / calls | 1 | 244,173 | 156,910 | 244,173 | 156,910 |
| radix-map | retained | 10,000 | page_first32 | 32 / entries | 1 | 1,170,971 | 1,085,951 | 36,592.84 | 33,935.97 |
| radix-map | retained | 10,000 | page_seek75_next32 | 32 / entries | 1 | 1,170,731 | 1,085,711 | 36,585.34 | 33,928.47 |
| radix-map | retained | 10,000 | populate | 10,000 / entry | 20 | 416,308,504 | 414,598,811 | 41,630.85 | 41,459.88 |
| radix-map | retained | 10,000 | prefix_iter_group | 256 / entries | 1 | 2,093,549 | 2,008,659 | 8,177.93 | 7,846.32 |
| radix-map | retained | 10,000 | prefix_miss | 1 / calls | 1 | 113,217 | 28,327 | 113,217 | 28,327 |
| radix-map | retained | 10,000 | prefix_page32 | 32 / entries | 1 | 1,223,618 | 1,138,598 | 38,238.06 | 35,581.19 |
| radix-map | retained | 10,000 | put_existing_single | 1 / calls | 1 | 445,663 | 360,285 | 445,663 | 360,285 |
| radix-map | retained | 10,000 | put_new_single | 1 / calls | 1 | 545,519 | 459,670 | 545,519 | 459,670 |
| radix-map | retained | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 1,216,179 | 1,131,289 | 38,005.59 | 35,352.78 |
| radix-map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 1,216,890 | 1,131,870 | 38,027.81 | 35,370.94 |
| radix-map | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 566,944 | 481,566 | 566,944 | 481,566 |
| radix-map | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 106,031 | 20,653 | 106,031 | 20,653 |
| radix-map | retained | 10,000 | storage | 1 / calls | 1 | 94,344 | 9,454 | 94,344 | 9,454 |
| radix-map | retained | 10,000 | swap_existing_single | 1 / calls | 1 | 449,418 | 364,040 | 449,418 | 364,040 |
| radix-map | retained | 10,000 | swap_new_single | 1 / calls | 1 | 548,661 | 462,812 | 548,661 | 462,812 |
| radix-map | retained | 10,000 | take_hit_single | 1 / calls | 1 | 569,989 | 484,611 | 569,989 | 484,611 |
| radix-map | retained | 10,000 | take_miss_single | 1 / calls | 1 | 96,875 | 11,497 | 96,875 | 11,497 |
| radix-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 25,926,527 | 25,841,637 | 2,592.65 | 2,584.16 |
| radix-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 27,802,940 | 27,718,050 | 2,780.29 | 2,771.80 |
| radix-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 18,337,322 | 18,252,432 | 1,833.73 | 1,825.24 |
| radix-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 18,276,480 | 18,191,590 | 1,827.65 | 1,819.16 |
| radix-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 13,283,412,819 | 13,275,008,143 | 132,834.13 | 132,750.08 |
| radix-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 8,974,558 | 8,889,180 | 280,454.94 | 277,786.88 |
| radix-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 338,599 | 253,709 | 338,599 | 253,709 |
| radix-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 257,871 | 172,981 | 257,871 | 172,981 |
| radix-map | retained | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 181,021 | 96,131 | 60,340.33 | 32,043.67 |
| radix-map | retained | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 186,945 | 101,692 | 186,945 | 101,692 |
| radix-map | retained | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 413,155 | 327,647 | 15,890.58 | 12,601.81 |
| radix-map | retained | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 388,615 | 303,107 | 19,430.75 | 15,155.35 |
| radix-map | retained | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 336,076 | 250,947 | 22,405.07 | 16,729.80 |
| radix-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 279,007,153 | 278,922,263 | 2,790.07 | 2,789.22 |
| radix-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 182,207,465 | 182,122,575 | 1,822.07 | 1,821.23 |
| radix-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 546,644 | 461,266 | 546,644 | 461,266 |
| radix-map | retained | 100,000 | first | 1 / calls | 1 | 385,169 | 300,279 | 385,169 | 300,279 |
| radix-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 4,065,162 | 3,980,272 | 127,036.31 | 124,383.50 |
| radix-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 338,625 | 253,735 | 338,625 | 253,735 |
| radix-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 361,002 | 276,112 | 11,281.31 | 8,628.50 |
| radix-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 257,870 | 172,980 | 257,870 | 172,980 |
| radix-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 542,980 | 457,602 | 542,980 | 457,602 |
| radix-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 2,817,252 | 2,731,874 | 88,039.12 | 85,371.06 |
| radix-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 642,811 | 557,433 | 642,811 | 557,433 |
| radix-map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,286 | 10,396 | 95,286 | 10,396 |
| radix-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 283,706,894 | 283,622,004 | 2,837.07 | 2,836.22 |
| radix-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,466,436 | 2,381,546 | 77,076.12 | 74,423.31 |
| radix-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 279,007,231 | 278,922,341 | 2,790.07 | 2,789.22 |
| radix-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 276,907,012 | 276,822,122 | 2,769.07 | 2,768.22 |
| radix-map | retained | 100,000 | last | 1 / calls | 1 | 374,396 | 289,506 | 374,396 | 289,506 |
| radix-map | retained | 100,000 | len | 1 / calls | 1 | 95,273 | 10,383 | 95,273 | 10,383 |
| radix-map | retained | 100,000 | longest_prefix_hit | 1 / calls | 1 | 340,025 | 255,135 | 340,025 | 255,135 |
| radix-map | retained | 100,000 | longest_prefix_miss | 1 / calls | 1 | 257,452 | 172,562 | 257,452 | 172,562 |
| radix-map | retained | 100,000 | new_empty | 1 / calls | 1 | 244,173 | 156,910 | 244,173 | 156,910 |
| radix-map | retained | 100,000 | page_first32 | 32 / entries | 1 | 2,467,974 | 2,382,954 | 77,124.19 | 74,467.31 |
| radix-map | retained | 100,000 | page_seek75_next32 | 32 / entries | 1 | 2,913,810 | 2,828,790 | 91,056.56 | 88,399.69 |
| radix-map | retained | 100,000 | populate | 100,000 / entry | 196 | 7,096,466,167 | 7,079,705,009 | 70,964.66 | 70,797.05 |
| radix-map | retained | 100,000 | prefix_iter_group | 256 / entries | 1 | 10,002,961 | 9,918,071 | 39,074.07 | 38,742.46 |
| radix-map | retained | 100,000 | prefix_miss | 1 / calls | 1 | 103,334 | 18,444 | 103,334 | 18,444 |
| radix-map | retained | 100,000 | prefix_page32 | 32 / entries | 1 | 2,653,175 | 2,568,155 | 82,911.72 | 80,254.84 |
| radix-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 542,267 | 456,889 | 542,267 | 456,889 |
| radix-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 642,098 | 556,720 | 642,098 | 556,720 |
| radix-map | retained | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 2,915,815 | 2,830,925 | 91,119.22 | 88,466.41 |
| radix-map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 2,916,780 | 2,831,760 | 91,149.38 | 88,492.50 |
| radix-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 664,457 | 579,079 | 664,457 | 579,079 |
| radix-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 293,355 | 207,977 | 293,355 | 207,977 |
| radix-map | retained | 100,000 | storage | 1 / calls | 1 | 94,344 | 9,454 | 94,344 | 9,454 |
| radix-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 546,631 | 461,253 | 546,631 | 461,253 |
| radix-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 645,717 | 560,339 | 645,717 | 560,339 |
| radix-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 668,111 | 582,733 | 668,111 | 582,733 |
| radix-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 257,352 | 171,974 | 257,352 | 171,974 |
| radix-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 280,606,477 | 280,521,587 | 2,806.06 | 2,805.22 |
| radix-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 276,906,696 | 276,821,806 | 2,769.07 | 2,768.22 |
| radix-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 182,207,625 | 182,122,735 | 1,822.08 | 1,821.23 |
| radix-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 181,606,989 | 181,522,099 | 1,816.07 | 1,815.22 |
| radix-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 7,825,027 | 7,738,915 | 78,250.27 | 77,389.15 |
| radix-map | stable | 100 | clear_step32 | 32 / entries | 1 | 2,894,759 | 2,809,031 | 90,461.22 | 87,782.22 |
| radix-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 103,739 | 18,499 | 103,739 | 18,499 |
| radix-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 102,852 | 17,612 | 102,852 | 17,612 |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 182,772 | 97,660 | 60,924 | 32,553.33 |
| radix-map | stable | 100 | corpus32_longest_prefix | 1 / calls | 1 | 191,892 | 106,396 | 191,892 | 106,396 |
| radix-map | stable | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 507,998 | 422,101 | 19,538.38 | 16,234.65 |
| radix-map | stable | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 481,725 | 396,155 | 24,086.25 | 19,807.75 |
| radix-map | stable | 100 | corpus32_range | 15 / auxiliary entries | 1 | 427,966 | 342,209 | 28,531.07 | 22,813.93 |
| radix-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 455,897 | 370,657 | 4,558.97 | 3,706.57 |
| radix-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 381,516 | 296,276 | 3,815.16 | 2,962.76 |
| radix-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 368,232 | 282,504 | 368,232 | 282,504 |
| radix-map | stable | 100 | first | 1 / calls | 1 | 125,274 | 40,034 | 125,274 | 40,034 |
| radix-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 334,501 | 249,261 | 10,453.16 | 7,789.41 |
| radix-map | stable | 100 | get_hit_single | 1 / calls | 1 | 103,769 | 18,529 | 103,769 | 18,529 |
| radix-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 305,253 | 220,013 | 9,539.16 | 6,875.41 |
| radix-map | stable | 100 | get_miss_single | 1 / calls | 1 | 102,855 | 17,615 | 102,855 | 17,615 |
| radix-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 363,760 | 278,032 | 363,760 | 278,032 |
| radix-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 1,562,067 | 1,476,339 | 48,814.59 | 46,135.59 |
| radix-map | stable | 100 | insert_new_single | 1 / calls | 1 | 388,033 | 302,305 | 388,033 | 302,305 |
| radix-map | stable | 100 | is_empty | 1 / calls | 1 | 96,187 | 10,961 | 96,187 | 10,961 |
| radix-map | stable | 100 | iter_full | 100 / entries | 1 | 460,544 | 375,304 | 4,605.44 | 3,753.04 |
| radix-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 284,492 | 199,252 | 8,890.38 | 6,226.62 |
| radix-map | stable | 100 | keys_full | 100 / entries | 1 | 456,181 | 370,941 | 4,561.81 | 3,709.41 |
| radix-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 453,656 | 368,416 | 4,536.56 | 3,684.16 |
| radix-map | stable | 100 | last | 1 / calls | 1 | 121,553 | 36,313 | 121,553 | 36,313 |
| radix-map | stable | 100 | len | 1 / calls | 1 | 96,174 | 10,948 | 96,174 | 10,948 |
| radix-map | stable | 100 | longest_prefix_hit | 1 / calls | 1 | 105,276 | 20,036 | 105,276 | 20,036 |
| radix-map | stable | 100 | longest_prefix_miss | 1 / calls | 1 | 102,433 | 17,193 | 102,433 | 17,193 |
| radix-map | stable | 100 | new_empty | 1 / calls | 1 | 405,486 | 317,887 | 405,486 | 317,887 |
| radix-map | stable | 100 | page_first32 | 32 / entries | 1 | 292,221 | 206,970 | 9,131.91 | 6,467.81 |
| radix-map | stable | 100 | page_seek75_next32 | 24 / entries | 1 | 331,364 | 246,113 | 13,806.83 | 10,254.71 |
| radix-map | stable | 100 | populate | 100 / entry | 1 | 2,966,851 | 2,880,792 | 29,668.51 | 28,807.92 |
| radix-map | stable | 100 | prefix_iter_group | 100 / entries | 1 | 599,020 | 513,780 | 5,990.20 | 5,137.80 |
| radix-map | stable | 100 | prefix_miss | 1 / calls | 1 | 140,527 | 55,287 | 140,527 | 55,287 |
| radix-map | stable | 100 | prefix_page32 | 32 / entries | 1 | 331,450 | 246,199 | 10,357.81 | 7,693.72 |
| radix-map | stable | 100 | put_existing_single | 1 / calls | 1 | 363,047 | 277,319 | 363,047 | 277,319 |
| radix-map | stable | 100 | put_new_single | 1 / calls | 1 | 387,320 | 301,592 | 387,320 | 301,592 |
| radix-map | stable | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 367,584 | 282,344 | 14,703.36 | 11,293.76 |
| radix-map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 370,556 | 285,305 | 14,822.24 | 11,412.20 |
| radix-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 396,268 | 310,540 | 396,268 | 310,540 |
| radix-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 119,118 | 33,390 | 119,118 | 33,390 |
| radix-map | stable | 100 | storage | 1 / calls | 1 | 95,365 | 10,139 | 95,365 | 10,139 |
| radix-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 368,219 | 282,491 | 368,219 | 282,491 |
| radix-map | stable | 100 | swap_new_single | 1 / calls | 1 | 391,588 | 305,860 | 391,588 | 305,860 |
| radix-map | stable | 100 | take_hit_single | 1 / calls | 1 | 400,730 | 315,002 | 400,730 | 315,002 |
| radix-map | stable | 100 | take_miss_single | 1 / calls | 1 | 102,526 | 16,798 | 102,526 | 16,798 |
| radix-map | stable | 100 | try_next_full | 100 / entries | 1 | 457,027 | 371,787 | 4,570.27 | 3,717.87 |
| radix-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 453,340 | 368,100 | 4,533.40 | 3,681 |
| radix-map | stable | 100 | values_full | 100 / entries | 1 | 381,882 | 296,642 | 3,818.82 | 2,966.42 |
| radix-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 380,440 | 295,200 | 3,804.40 | 2,952 |
| radix-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 955,870,244 | 955,009,124 | 95,587.02 | 95,500.91 |
| radix-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 5,980,945 | 5,895,217 | 186,904.53 | 184,225.53 |
| radix-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 106,483 | 21,260 | 106,483 | 21,260 |
| radix-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 101,561 | 16,304 | 101,561 | 16,304 |
| radix-map | stable | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 182,978 | 97,780 | 60,992.67 | 32,593.33 |
| radix-map | stable | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 271,705 | 186,230 | 271,705 | 186,230 |
| radix-map | stable | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 513,130 | 427,428 | 19,735.77 | 16,439.54 |
| radix-map | stable | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 483,875 | 398,394 | 24,193.75 | 19,919.70 |
| radix-map | stable | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 429,461 | 343,861 | 28,630.73 | 22,924.07 |
| radix-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 29,776,875 | 29,691,635 | 2,977.69 | 2,969.16 |
| radix-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 20,100,434 | 20,015,194 | 2,010.04 | 2,001.52 |
| radix-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 542,173 | 456,445 | 542,173 | 456,445 |
| radix-map | stable | 10,000 | first | 1 / calls | 1 | 137,571 | 52,331 | 137,571 | 52,331 |
| radix-map | stable | 10,000 | get_hit_batch32 | 32 / keys | 1 | 628,382 | 543,260 | 19,636.94 | 16,976.88 |
| radix-map | stable | 10,000 | get_hit_single | 1 / calls | 1 | 107,561 | 22,321 | 107,561 | 22,321 |
| radix-map | stable | 10,000 | get_miss_batch32 | 32 / keys | 1 | 301,938 | 216,826 | 9,435.56 | 6,775.81 |
| radix-map | stable | 10,000 | get_miss_single | 1 / calls | 1 | 101,560 | 16,303 | 101,560 | 16,303 |
| radix-map | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 375,986 | 290,258 | 375,986 | 290,258 |
| radix-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 1,438,834 | 1,352,782 | 44,963.56 | 42,274.44 |
| radix-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 706,478 | 620,262 | 706,478 | 620,262 |
| radix-map | stable | 10,000 | is_empty | 1 / calls | 1 | 96,307 | 11,081 | 96,307 | 11,081 |
| radix-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 28,000,422 | 27,915,182 | 2,800.04 | 2,791.52 |
| radix-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 536,669 | 451,429 | 16,770.91 | 14,107.16 |
| radix-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 27,530,759 | 27,445,519 | 2,753.08 | 2,744.55 |
| radix-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 29,566,734 | 29,481,494 | 2,956.67 | 2,948.15 |
| radix-map | stable | 10,000 | last | 1 / calls | 1 | 111,745 | 26,488 | 111,745 | 26,488 |
| radix-map | stable | 10,000 | len | 1 / calls | 1 | 96,294 | 11,068 | 96,294 | 11,068 |
| radix-map | stable | 10,000 | longest_prefix_hit | 1 / calls | 1 | 107,907 | 22,671 | 107,907 | 22,671 |
| radix-map | stable | 10,000 | longest_prefix_miss | 1 / calls | 1 | 101,136 | 15,879 | 101,136 | 15,879 |
| radix-map | stable | 10,000 | new_empty | 1 / calls | 1 | 405,490 | 317,891 | 405,490 | 317,891 |
| radix-map | stable | 10,000 | page_first32 | 32 / entries | 1 | 544,856 | 459,605 | 17,026.75 | 14,362.66 |
| radix-map | stable | 10,000 | page_seek75_next32 | 32 / entries | 1 | 625,826 | 540,575 | 19,557.06 | 16,892.97 |
| radix-map | stable | 10,000 | populate | 10,000 / entry | 20 | 439,196,116 | 437,481,560 | 43,919.61 | 43,748.16 |
| radix-map | stable | 10,000 | prefix_iter_group | 256 / entries | 1 | 2,143,380 | 2,058,140 | 8,372.58 | 8,039.61 |
| radix-map | stable | 10,000 | prefix_miss | 1 / calls | 1 | 117,050 | 31,793 | 117,050 | 31,793 |
| radix-map | stable | 10,000 | prefix_page32 | 32 / entries | 1 | 518,619 | 433,368 | 16,206.84 | 13,542.75 |
| radix-map | stable | 10,000 | put_existing_single | 1 / calls | 1 | 375,273 | 289,545 | 375,273 | 289,545 |
| radix-map | stable | 10,000 | put_new_single | 1 / calls | 1 | 705,765 | 619,549 | 705,765 | 619,549 |
| radix-map | stable | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 670,380 | 585,140 | 20,949.38 | 18,285.62 |
| radix-map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 672,551 | 587,300 | 21,017.22 | 18,353.12 |
| radix-map | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 737,945 | 652,217 | 737,945 | 652,217 |
| radix-map | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 110,356 | 24,611 | 110,356 | 24,611 |
| radix-map | stable | 10,000 | storage | 1 / calls | 1 | 95,365 | 10,139 | 95,365 | 10,139 |
| radix-map | stable | 10,000 | swap_existing_single | 1 / calls | 1 | 542,160 | 456,432 | 542,160 | 456,432 |
| radix-map | stable | 10,000 | swap_new_single | 1 / calls | 1 | 709,945 | 623,729 | 709,945 | 623,729 |
| radix-map | stable | 10,000 | take_hit_single | 1 / calls | 1 | 744,122 | 658,394 | 744,122 | 658,394 |
| radix-map | stable | 10,000 | take_miss_single | 1 / calls | 1 | 101,231 | 15,486 | 101,231 | 15,486 |
| radix-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 27,690,005 | 27,604,765 | 2,769.00 | 2,760.48 |
| radix-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 29,566,418 | 29,481,178 | 2,956.64 | 2,948.12 |
| radix-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 20,100,800 | 20,015,560 | 2,010.08 | 2,001.56 |
| radix-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 20,039,958 | 19,954,718 | 2,004.00 | 1,995.47 |
| radix-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 14,397,521,641 | 14,389,082,665 | 143,975.22 | 143,890.83 |
| radix-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 9,569,085 | 9,483,357 | 299,033.91 | 296,354.91 |
| radix-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 107,942 | 22,719 | 107,942 | 22,719 |
| radix-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 107,055 | 21,832 | 107,055 | 21,832 |
| radix-map | stable | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 182,978 | 97,780 | 60,992.67 | 32,593.33 |
| radix-map | stable | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 271,705 | 186,230 | 271,705 | 186,230 |
| radix-map | stable | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 593,112 | 507,410 | 22,812 | 19,515.77 |
| radix-map | stable | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 563,857 | 478,376 | 28,192.85 | 23,918.80 |
| radix-map | stable | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 509,452 | 423,852 | 33,963.47 | 28,256.80 |
| radix-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 295,779,039 | 295,693,799 | 2,957.79 | 2,956.94 |
| radix-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 198,979,351 | 198,894,111 | 1,989.79 | 1,988.94 |
| radix-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 560,620 | 474,892 | 560,620 | 474,892 |
| radix-map | stable | 100,000 | first | 1 / calls | 1 | 154,277 | 69,037 | 154,277 | 69,037 |
| radix-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 542,260 | 457,138 | 16,945.62 | 14,285.56 |
| radix-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 107,733 | 22,493 | 107,733 | 22,493 |
| radix-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 593,012 | 507,890 | 18,531.62 | 15,871.56 |
| radix-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 106,819 | 21,579 | 106,819 | 21,579 |
| radix-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 392,184 | 306,456 | 392,184 | 306,456 |
| radix-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 2,853,183 | 2,767,573 | 89,161.97 | 86,486.66 |
| radix-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 650,216 | 564,488 | 650,216 | 564,488 |
| radix-map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,307 | 11,081 | 96,307 | 11,081 |
| radix-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 300,478,780 | 300,393,540 | 3,004.79 | 3,003.94 |
| radix-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 320,473 | 235,233 | 10,014.78 | 7,351.03 |
| radix-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 295,779,117 | 295,693,877 | 2,957.79 | 2,956.94 |
| radix-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 293,678,898 | 293,593,658 | 2,936.79 | 2,935.94 |
| radix-map | stable | 100,000 | last | 1 / calls | 1 | 143,504 | 58,264 | 143,504 | 58,264 |
| radix-map | stable | 100,000 | len | 1 / calls | 1 | 96,294 | 11,068 | 96,294 | 11,068 |
| radix-map | stable | 100,000 | longest_prefix_hit | 1 / calls | 1 | 109,368 | 24,132 | 109,368 | 24,132 |
| radix-map | stable | 100,000 | longest_prefix_miss | 1 / calls | 1 | 106,636 | 21,400 | 106,636 | 21,400 |
| radix-map | stable | 100,000 | new_empty | 1 / calls | 1 | 405,490 | 317,891 | 405,490 | 317,891 |
| radix-map | stable | 100,000 | page_first32 | 32 / entries | 1 | 322,011 | 236,641 | 10,062.84 | 7,395.03 |
| radix-map | stable | 100,000 | page_seek75_next32 | 32 / entries | 1 | 530,012 | 444,642 | 16,562.88 | 13,895.06 |
| radix-map | stable | 100,000 | populate | 100,000 / entry | 196 | 7,498,072,736 | 7,481,268,258 | 74,980.73 | 74,812.68 |
| radix-map | stable | 100,000 | prefix_iter_group | 256 / entries | 1 | 2,532,376 | 2,447,136 | 9,892.09 | 9,559.12 |
| radix-map | stable | 100,000 | prefix_miss | 1 / calls | 1 | 104,554 | 19,328 | 104,554 | 19,328 |
| radix-map | stable | 100,000 | prefix_page32 | 32 / entries | 1 | 426,978 | 341,608 | 13,343.06 | 10,675.25 |
| radix-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 391,471 | 305,743 | 391,471 | 305,743 |
| radix-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 649,503 | 563,775 | 649,503 | 563,775 |
| radix-map | stable | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 604,838 | 519,598 | 18,901.19 | 16,237.44 |
| radix-map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 613,024 | 527,654 | 19,157 | 16,489.19 |
| radix-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 754,812 | 669,084 | 754,812 | 669,084 |
| radix-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 142,253 | 56,525 | 142,253 | 56,525 |
| radix-map | stable | 100,000 | storage | 1 / calls | 1 | 95,365 | 10,139 | 95,365 | 10,139 |
| radix-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 560,607 | 474,879 | 560,607 | 474,879 |
| radix-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 737,735 | 652,007 | 737,735 | 652,007 |
| radix-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 763,478 | 677,750 | 763,478 | 677,750 |
| radix-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 106,490 | 20,762 | 106,490 | 20,762 |
| radix-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 297,378,363 | 297,293,123 | 2,973.78 | 2,972.93 |
| radix-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 293,678,582 | 293,593,342 | 2,936.79 | 2,935.93 |
| radix-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 198,979,511 | 198,894,271 | 1,989.80 | 1,988.94 |
| radix-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 198,378,875 | 198,293,635 | 1,983.79 | 1,982.94 |
| rtree | retained | 100 | insert-batch | 32 / call | 1 | 1,555,466 | 1,469,607 | 48,608.31 | 45,925.22 |
| rtree | retained | 100 | insert-duplicate | 1 / call | 1 | 311,526 | 225,636 | 311,526 | 225,636 |
| rtree | retained | 100 | insert-single | 1 / call | 1 | 198,782 | 112,892 | 198,782 | 112,892 |
| rtree | retained | 100 | is-empty | 1 / call | 1 | 95,141 | 10,251 | 95,141 | 10,251 |
| rtree | retained | 100 | len | 1 / call | 1 | 95,147 | 10,257 | 95,147 | 10,257 |
| rtree | retained | 100 | populate | 100 / entry | 1 | 3,023,744 | 2,938,114 | 30,237.44 | 29,381.14 |
| rtree | retained | 100 | remove-batch | 32 / call | 1 | 1,100,744 | 1,014,885 | 34,398.25 | 31,715.16 |
| rtree | retained | 100 | remove-budget-4096 | 1 / call | 1 | 196,692 | 110,802 | 196,692 | 110,802 |
| rtree | retained | 100 | remove-budget-65536 | 1 / call | 1 | 196,692 | 110,802 | 196,692 | 110,802 |
| rtree | retained | 100 | remove-missing | 1 / call | 1 | 99,293 | 13,403 | 99,293 | 13,403 |
| rtree | retained | 100 | remove-missing-budget-1 | 1 / call | 1 | 99,047 | 13,157 | 99,047 | 13,157 |
| rtree | retained | 100 | remove-single | 1 / call | 1 | 196,927 | 111,037 | 196,927 | 111,037 |
| rtree | retained | 100 | search-boundary | 1 / call | 1 | 107,039 | 21,765 | 107,039 | 21,765 |
| rtree | retained | 100 | search-page-node-budget | 1 / call | 1 | 101,501 | 16,227 | 101,501 | 16,227 |
| rtree | retained | 100 | search-pages-budget-1 | 100 / entry | 1 | 273,445 | 188,171 | 2,734.45 | 1,881.71 |
| rtree | retained | 100 | search-pages-budget-128 | 100 / entry | 1 | 216,145 | 130,871 | 2,161.45 | 1,308.71 |
| rtree | retained | 100 | search-pages-budget-8 | 100 / entry | 1 | 211,067 | 125,793 | 2,110.67 | 1,257.93 |
| rtree | retained | 100 | search-pages-result-1 | 100 / entry | 1 | 637,209 | 551,935 | 6,372.09 | 5,519.35 |
| rtree | retained | 100 | search-pages-result-256 | 100 / entry | 1 | 195,315 | 110,041 | 1,953.15 | 1,100.41 |
| rtree | retained | 100 | search-point-hit | 1 / call | 1 | 111,296 | 26,022 | 111,296 | 26,022 |
| rtree | retained | 100 | search-point-miss | 1 / call | 1 | 99,976 | 14,702 | 99,976 | 14,702 |
| rtree | retained | 100 | search-window | 1 / call | 1 | 140,683 | 55,554 | 140,683 | 55,554 |
| rtree | retained | 10,000 | insert-batch | 32 / call | 1 | 3,230,206 | 3,144,461 | 100,943.94 | 98,264.41 |
| rtree | retained | 10,000 | insert-duplicate | 1 / call | 1 | 1,023,858 | 937,968 | 1,023,858 | 937,968 |
| rtree | retained | 10,000 | insert-single | 1 / call | 1 | 1,020,950 | 935,060 | 1,020,950 | 935,060 |
| rtree | retained | 10,000 | is-empty | 1 / call | 1 | 95,261 | 10,371 | 95,261 | 10,371 |
| rtree | retained | 10,000 | len | 1 / call | 1 | 95,267 | 10,377 | 95,267 | 10,377 |
| rtree | retained | 10,000 | populate | 10,000 / entry | 20 | 551,015,674 | 549,300,556 | 55,101.57 | 54,930.06 |
| rtree | retained | 10,000 | remove-batch | 32 / call | 1 | 5,128,005 | 5,042,260 | 160,250.16 | 157,570.62 |
| rtree | retained | 10,000 | remove-budget-4096 | 1 / call | 1 | 933,071 | 847,181 | 933,071 | 847,181 |
| rtree | retained | 10,000 | remove-budget-65536 | 1 / call | 1 | 933,071 | 847,181 | 933,071 | 847,181 |
| rtree | retained | 10,000 | remove-missing | 1 / call | 1 | 179,302 | 93,412 | 179,302 | 93,412 |
| rtree | retained | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 179,056 | 93,166 | 179,056 | 93,166 |
| rtree | retained | 10,000 | remove-single | 1 / call | 1 | 932,951 | 847,061 | 932,951 | 847,061 |
| rtree | retained | 10,000 | search-boundary | 1 / call | 1 | 794,450 | 709,176 | 794,450 | 709,176 |
| rtree | retained | 10,000 | search-page-node-budget | 1 / call | 1 | 181,497 | 96,223 | 181,497 | 96,223 |
| rtree | retained | 10,000 | search-pages-budget-1 | 10,000 / entry | 1 | 21,819,459 | 21,734,185 | 2,181.95 | 2,173.42 |
| rtree | retained | 10,000 | search-pages-budget-128 | 10,000 / entry | 1 | 13,942,526 | 13,857,252 | 1,394.25 | 1,385.73 |
| rtree | retained | 10,000 | search-pages-budget-8 | 10,000 / entry | 1 | 14,293,056 | 14,207,782 | 1,429.31 | 1,420.78 |
| rtree | retained | 10,000 | search-pages-result-1 | 10,000 / entry | 1 | 56,112,674 | 56,027,400 | 5,611.27 | 5,602.74 |
| rtree | retained | 10,000 | search-pages-result-256 | 10,000 / entry | 1 | 12,178,251 | 12,092,977 | 1,217.83 | 1,209.30 |
| rtree | retained | 10,000 | search-point-hit | 1 / call | 1 | 877,281 | 792,007 | 877,281 | 792,007 |
| rtree | retained | 10,000 | search-point-miss | 1 / call | 1 | 179,972 | 94,698 | 179,972 | 94,698 |
| rtree | retained | 10,000 | search-window | 1 / call | 1 | 895,394 | 810,001 | 895,394 | 810,001 |
| rtree | retained | 100,000 | insert-batch | 32 / call | 1 | 3,683,122 | 3,597,377 | 115,097.56 | 112,418.03 |
| rtree | retained | 100,000 | insert-duplicate | 1 / call | 1 | 1,568,435 | 1,482,545 | 1,568,435 | 1,482,545 |
| rtree | retained | 100,000 | insert-single | 1 / call | 1 | 1,191,059 | 1,105,169 | 1,191,059 | 1,105,169 |
| rtree | retained | 100,000 | is-empty | 1 / call | 1 | 95,261 | 10,371 | 95,261 | 10,371 |
| rtree | retained | 100,000 | len | 1 / call | 1 | 95,267 | 10,377 | 95,267 | 10,377 |
| rtree | retained | 100,000 | populate | 100,000 / entry | 196 | 8,963,153,784 | 8,946,344,388 | 89,631.54 | 89,463.44 |
| rtree | retained | 100,000 | remove-batch | 32 / call | 1 | 22,433,342 | 22,347,597 | 701,041.94 | 698,362.41 |
| rtree | retained | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,710,316 | 2,624,426 | 2,710,316 | 2,624,426 |
| rtree | retained | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,710,316 | 2,624,426 | 2,710,316 | 2,624,426 |
| rtree | retained | 100,000 | remove-missing | 1 / call | 1 | 179,471 | 93,581 | 179,471 | 93,581 |
| rtree | retained | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 179,446 | 93,556 | 179,446 | 93,556 |
| rtree | retained | 100,000 | remove-single | 1 / call | 1 | 2,709,012 | 2,623,122 | 2,709,012 | 2,623,122 |
| rtree | retained | 100,000 | search-boundary | 1 / call | 1 | 788,237 | 702,963 | 788,237 | 702,963 |
| rtree | retained | 100,000 | search-page-node-budget | 1 / call | 1 | 181,607 | 96,333 | 181,607 | 96,333 |
| rtree | retained | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 215,449,143 | 215,363,869 | 2,154.49 | 2,153.64 |
| rtree | retained | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 137,311,773 | 137,226,499 | 1,373.12 | 1,372.26 |
| rtree | retained | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 140,823,988 | 140,738,714 | 1,408.24 | 1,407.39 |
| rtree | retained | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 559,277,361 | 559,192,087 | 5,592.77 | 5,591.92 |
| rtree | retained | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 119,730,893 | 119,645,619 | 1,197.31 | 1,196.46 |
| rtree | retained | 100,000 | search-point-hit | 1 / call | 1 | 2,148,610 | 2,063,336 | 2,148,610 | 2,063,336 |
| rtree | retained | 100,000 | search-point-miss | 1 / call | 1 | 180,113 | 94,839 | 180,113 | 94,839 |
| rtree | retained | 100,000 | search-window | 1 / call | 1 | 980,475 | 895,346 | 980,475 | 895,346 |
| rtree | stable | 100 | insert-batch | 32 / call | 1 | 1,572,943 | 1,486,748 | 49,154.47 | 46,460.88 |
| rtree | stable | 100 | insert-duplicate | 1 / call | 1 | 473,419 | 387,206 | 473,419 | 387,206 |
| rtree | stable | 100 | insert-single | 1 / call | 1 | 362,912 | 276,699 | 362,912 | 276,699 |
| rtree | stable | 100 | is-empty | 1 / call | 1 | 95,968 | 10,856 | 95,968 | 10,856 |
| rtree | stable | 100 | len | 1 / call | 1 | 95,974 | 10,862 | 95,974 | 10,862 |
| rtree | stable | 100 | populate | 100 / entry | 1 | 3,234,181 | 3,148,210 | 32,341.81 | 31,482.10 |
| rtree | stable | 100 | remove-batch | 32 / call | 1 | 1,302,467 | 1,216,272 | 40,702.09 | 38,008.50 |
| rtree | stable | 100 | remove-budget-4096 | 1 / call | 1 | 360,941 | 274,694 | 360,941 | 274,694 |
| rtree | stable | 100 | remove-budget-65536 | 1 / call | 1 | 360,941 | 274,694 | 360,941 | 274,694 |
| rtree | stable | 100 | remove-missing | 1 / call | 1 | 102,675 | 16,462 | 102,675 | 16,462 |
| rtree | stable | 100 | remove-missing-budget-1 | 1 / call | 1 | 102,230 | 15,983 | 102,230 | 15,983 |
| rtree | stable | 100 | remove-single | 1 / call | 1 | 361,467 | 275,254 | 361,467 | 275,254 |
| rtree | stable | 100 | search-boundary | 1 / call | 1 | 191,241 | 105,610 | 191,241 | 105,610 |
| rtree | stable | 100 | search-page-node-budget | 1 / call | 1 | 104,744 | 19,113 | 104,744 | 19,113 |
| rtree | stable | 100 | search-pages-budget-1 | 100 / entry | 1 | 370,743 | 285,112 | 3,707.43 | 2,851.12 |
| rtree | stable | 100 | search-pages-budget-128 | 100 / entry | 1 | 310,602 | 224,971 | 3,106.02 | 2,249.71 |
| rtree | stable | 100 | search-pages-budget-8 | 100 / entry | 1 | 306,235 | 220,604 | 3,062.35 | 2,206.04 |
| rtree | stable | 100 | search-pages-result-1 | 100 / entry | 1 | 775,296 | 689,665 | 7,752.96 | 6,896.65 |
| rtree | stable | 100 | search-pages-result-256 | 100 / entry | 1 | 291,910 | 206,279 | 2,919.10 | 2,062.79 |
| rtree | stable | 100 | search-point-hit | 1 / call | 1 | 195,931 | 110,300 | 195,931 | 110,300 |
| rtree | stable | 100 | search-point-miss | 1 / call | 1 | 103,219 | 17,588 | 103,219 | 17,588 |
| rtree | stable | 100 | search-window | 1 / call | 1 | 228,612 | 143,126 | 228,612 | 143,126 |
| rtree | stable | 10,000 | insert-batch | 32 / call | 1 | 3,453,851 | 3,367,760 | 107,932.84 | 105,242.50 |
| rtree | stable | 10,000 | insert-duplicate | 1 / call | 1 | 1,029,383 | 943,271 | 1,029,383 | 943,271 |
| rtree | stable | 10,000 | insert-single | 1 / call | 1 | 1,026,083 | 939,971 | 1,026,083 | 939,971 |
| rtree | stable | 10,000 | is-empty | 1 / call | 1 | 96,202 | 10,976 | 96,202 | 10,976 |
| rtree | stable | 10,000 | len | 1 / call | 1 | 96,208 | 10,982 | 96,208 | 10,982 |
| rtree | stable | 10,000 | populate | 10,000 / entry | 20 | 569,820,799 | 568,098,173 | 56,982.08 | 56,809.82 |
| rtree | stable | 10,000 | remove-batch | 32 / call | 1 | 5,279,816 | 5,193,725 | 164,994.25 | 162,303.91 |
| rtree | stable | 10,000 | remove-budget-4096 | 1 / call | 1 | 858,997 | 772,740 | 858,997 | 772,740 |
| rtree | stable | 10,000 | remove-budget-65536 | 1 / call | 1 | 858,997 | 772,740 | 858,997 | 772,740 |
| rtree | stable | 10,000 | remove-missing | 1 / call | 1 | 102,463 | 16,351 | 102,463 | 16,351 |
| rtree | stable | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 102,259 | 16,002 | 102,259 | 16,002 |
| rtree | stable | 10,000 | remove-single | 1 / call | 1 | 859,201 | 773,089 | 859,201 | 773,089 |
| rtree | stable | 10,000 | search-boundary | 1 / call | 1 | 488,104 | 402,463 | 488,104 | 402,463 |
| rtree | stable | 10,000 | search-page-node-budget | 1 / call | 1 | 104,756 | 19,115 | 104,756 | 19,115 |
| rtree | stable | 10,000 | search-pages-budget-1 | 10,000 / entry | 1 | 23,708,123 | 23,622,482 | 2,370.81 | 2,362.25 |
| rtree | stable | 10,000 | search-pages-budget-128 | 10,000 / entry | 1 | 16,220,462 | 16,134,821 | 1,622.05 | 1,613.48 |
| rtree | stable | 10,000 | search-pages-budget-8 | 10,000 / entry | 1 | 16,296,148 | 16,210,507 | 1,629.61 | 1,621.05 |
| rtree | stable | 10,000 | search-pages-result-1 | 10,000 / entry | 1 | 62,114,343 | 62,028,702 | 6,211.43 | 6,202.87 |
| rtree | stable | 10,000 | search-pages-result-256 | 10,000 / entry | 1 | 14,162,729 | 14,077,088 | 1,416.27 | 1,407.71 |
| rtree | stable | 10,000 | search-point-hit | 1 / call | 1 | 651,765 | 566,124 | 651,765 | 566,124 |
| rtree | stable | 10,000 | search-point-miss | 1 / call | 1 | 103,231 | 17,590 | 103,231 | 17,590 |
| rtree | stable | 10,000 | search-window | 1 / call | 1 | 514,085 | 428,610 | 514,085 | 428,610 |
| rtree | stable | 100,000 | insert-batch | 32 / call | 1 | 3,898,508 | 3,812,417 | 121,828.38 | 119,138.03 |
| rtree | stable | 100,000 | insert-duplicate | 1 / call | 1 | 1,730,751 | 1,644,639 | 1,730,751 | 1,644,639 |
| rtree | stable | 100,000 | insert-single | 1 / call | 1 | 1,196,116 | 1,110,004 | 1,196,116 | 1,110,004 |
| rtree | stable | 100,000 | is-empty | 1 / call | 1 | 96,202 | 10,976 | 96,202 | 10,976 |
| rtree | stable | 100,000 | len | 1 / call | 1 | 96,208 | 10,982 | 96,208 | 10,982 |
| rtree | stable | 100,000 | populate | 100,000 / entry | 196 | 9,235,447,941 | 9,218,557,187 | 92,354.48 | 92,185.57 |
| rtree | stable | 100,000 | remove-batch | 32 / call | 1 | 19,875,199 | 19,789,108 | 621,099.97 | 618,409.62 |
| rtree | stable | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,248,225 | 2,161,968 | 2,248,225 | 2,161,968 |
| rtree | stable | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,248,225 | 2,161,968 | 2,248,225 | 2,161,968 |
| rtree | stable | 100,000 | remove-missing | 1 / call | 1 | 102,638 | 16,526 | 102,638 | 16,526 |
| rtree | stable | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 102,655 | 16,398 | 102,655 | 16,398 |
| rtree | stable | 100,000 | remove-single | 1 / call | 1 | 2,249,590 | 2,163,478 | 2,249,590 | 2,163,478 |
| rtree | stable | 100,000 | search-boundary | 1 / call | 1 | 480,887 | 395,246 | 480,887 | 395,246 |
| rtree | stable | 100,000 | search-page-node-budget | 1 / call | 1 | 104,872 | 19,231 | 104,872 | 19,231 |
| rtree | stable | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 234,354,928 | 234,269,287 | 2,343.55 | 2,342.69 |
| rtree | stable | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 159,898,098 | 159,812,457 | 1,598.98 | 1,598.12 |
| rtree | stable | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 160,583,975 | 160,498,334 | 1,605.84 | 1,604.98 |
| rtree | stable | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 619,328,391 | 619,242,750 | 6,193.28 | 6,192.43 |
| rtree | stable | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 139,458,432 | 139,372,791 | 1,394.58 | 1,393.73 |
| rtree | stable | 100,000 | search-point-hit | 1 / call | 1 | 1,537,120 | 1,451,479 | 1,537,120 | 1,451,479 |
| rtree | stable | 100,000 | search-point-miss | 1 / call | 1 | 103,378 | 17,737 | 103,378 | 17,737 |
| rtree | stable | 100,000 | search-window | 1 / call | 1 | 597,011 | 511,536 | 597,011 | 511,536 |
| set | retained | 100 | all-false-first | 1 / keys | 1 | 109,775 | 24,501 | 109,775 | 24,501 |
| set | retained | 100 | all-true-full | 100 / keys | 1 | 162,153 | 76,879 | 1,621.53 | 768.79 |
| set | retained | 100 | any-first | 1 / keys | 1 | 109,757 | 24,483 | 109,757 | 24,483 |
| set | retained | 100 | any-miss | 100 / keys | 1 | 162,133 | 76,859 | 1,621.33 | 768.59 |
| set | retained | 100 | clear-full-bounded | 100 / keys | 1 | 1,086,962 | 1,001,200 | 10,869.62 | 10,012 |
| set | retained | 100 | clear-prefix-32 | 32 / keys | 1 | 569,252 | 483,490 | 17,789.12 | 15,109.06 |
| set | retained | 100 | clear-zero | 1 / call | 1 | 91,472 | 6,094 | 91,472 | 6,094 |
| set | retained | 100 | contains-hit-32 | 32 / keys | 1 | 206,762 | 121,519 | 6,461.31 | 3,797.47 |
| set | retained | 100 | contains-miss-32 | 32 / keys | 1 | 204,598 | 119,355 | 6,393.69 | 3,729.84 |
| set | retained | 100 | copied-full | 100 / keys | 1 | 2,099,901 | 2,012,267 | 20,999.01 | 20,122.67 |
| set | retained | 100 | copy-into-full-bounded | 100 / keys | 1 | 1,995,893 | 1,910,142 | 19,958.93 | 19,101.42 |
| set | retained | 100 | difference-half-overlap | 100 / keys | 1 | 1,317,912 | 1,230,164 | 13,179.12 | 12,301.64 |
| set | retained | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 1,589,393 | 1,503,631 | 15,893.93 | 15,036.31 |
| set | retained | 100 | extend-existing-32 | 32 / keys | 1 | 499,937 | 414,320 | 15,623.03 | 12,947.50 |
| set | retained | 100 | extend-new-32 | 32 / keys | 1 | 837,022 | 751,405 | 26,156.94 | 23,481.41 |
| set | retained | 100 | find-first | 1 / keys | 1 | 109,723 | 24,449 | 109,723 | 24,449 |
| set | retained | 100 | find-last | 100 / keys | 1 | 161,814 | 76,540 | 1,618.14 | 765.40 |
| set | retained | 100 | find-miss | 100 / keys | 1 | 161,902 | 76,628 | 1,619.02 | 766.28 |
| set | retained | 100 | first | 1 / call | 1 | 110,124 | 24,850 | 110,124 | 24,850 |
| set | retained | 100 | fold-full | 100 / keys | 1 | 161,137 | 75,863 | 1,611.37 | 758.63 |
| set | retained | 100 | for-each-full | 100 / keys | 1 | 161,828 | 76,554 | 1,618.28 | 765.54 |
| set | retained | 100 | from-iter-full | 100 / keys | 1 | 1,989,021 | 1,901,360 | 19,890.21 | 19,013.60 |
| set | retained | 100 | get-hit-32 | 32 / keys | 1 | 206,411 | 121,168 | 6,450.34 | 3,786.50 |
| set | retained | 100 | get-miss-32 | 32 / keys | 1 | 203,543 | 118,300 | 6,360.72 | 3,696.88 |
| set | retained | 100 | insert-existing-32 | 32 / keys | 1 | 505,004 | 419,273 | 15,781.38 | 13,102.28 |
| set | retained | 100 | insert-new-32 | 32 / keys | 1 | 840,976 | 755,245 | 26,280.50 | 23,601.41 |
| set | retained | 100 | insert-new-one | 1 / keys | 1 | 186,737 | 100,975 | 186,737 | 100,975 |
| set | retained | 100 | intersection-half-overlap | 100 / keys | 1 | 1,323,825 | 1,236,077 | 13,238.25 | 12,360.77 |
| set | retained | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 1,580,337 | 1,494,575 | 15,803.37 | 14,945.75 |
| set | retained | 100 | is-empty | 1 / call | 1 | 95,137 | 10,247 | 95,137 | 10,247 |
| set | retained | 100 | iter-from-75pct-32 | 25 / keys | 1 | 120,538 | 35,264 | 4,821.52 | 1,410.56 |
| set | retained | 100 | iter-full | 100 / keys | 1 | 163,014 | 77,740 | 1,630.14 | 777.40 |
| set | retained | 100 | iter-prefix-32 | 32 / keys | 1 | 123,666 | 38,392 | 3,864.56 | 1,199.75 |
| set | retained | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 131,165 | 45,891 | 4,098.91 | 1,434.09 |
| set | retained | 100 | iter-reverse-full | 100 / keys | 1 | 169,819 | 84,545 | 1,698.19 | 845.45 |
| set | retained | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 126,260 | 40,986 | 3,945.62 | 1,280.81 |
| set | retained | 100 | last | 1 / call | 1 | 113,906 | 28,632 | 113,906 | 28,632 |
| set | retained | 100 | len | 1 / call | 1 | 95,146 | 10,256 | 95,146 | 10,256 |
| set | retained | 100 | new-empty | 1 / call | 1 | 254,564 | 167,301 | 254,564 | 167,301 |
| set | retained | 100 | pop-first-32 | 32 / keys | 1 | 2,326,949 | 2,241,187 | 72,717.16 | 70,037.09 |
| set | retained | 100 | pop-last-32 | 32 / keys | 1 | 2,323,269 | 2,237,507 | 72,602.16 | 69,922.09 |
| set | retained | 100 | populate | 100 / entry | 1 | 1,654,114 | 1,568,529 | 16,541.14 | 15,685.29 |
| set | retained | 100 | range-empty | 1 / call | 1 | 109,772 | 24,498 | 109,772 | 24,498 |
| set | retained | 100 | range-middle-32 | 32 / keys | 1 | 135,553 | 50,279 | 4,236.03 | 1,571.22 |
| set | retained | 100 | range-reverse-middle-32 | 32 / keys | 1 | 141,430 | 56,156 | 4,419.69 | 1,754.88 |
| set | retained | 100 | read-page-middle-32 | 32 / keys | 1 | 135,117 | 49,843 | 4,222.41 | 1,557.59 |
| set | retained | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 141,644 | 56,370 | 4,426.38 | 1,761.56 |
| set | retained | 100 | read-page-zero | 1 / call | 1 | 90,943 | 6,053 | 90,943 | 6,053 |
| set | retained | 100 | remove-miss-32 | 32 / keys | 1 | 709,147 | 623,416 | 22,160.84 | 19,481.75 |
| set | retained | 100 | remove-present-32 | 32 / keys | 1 | 2,319,913 | 2,234,182 | 72,497.28 | 69,818.19 |
| set | retained | 100 | retain-even-full-bounded | 100 / keys | 1 | 3,490,764 | 3,405,002 | 34,907.64 | 34,050.02 |
| set | retained | 100 | take-miss-32 | 32 / keys | 1 | 708,623 | 622,892 | 22,144.47 | 19,465.38 |
| set | retained | 100 | take-present-32 | 32 / keys | 1 | 2,328,517 | 2,242,786 | 72,766.16 | 70,087.06 |
| set | retained | 100 | try-extend-existing-32 | 32 / keys | 1 | 499,775 | 414,158 | 15,617.97 | 12,942.44 |
| set | retained | 100 | try-extend-new-32 | 32 / keys | 1 | 836,860 | 751,243 | 26,151.88 | 23,476.34 |
| set | retained | 100 | try-fold-full | 100 / keys | 1 | 239,090 | 153,816 | 2,390.90 | 1,538.16 |
| set | retained | 100 | try-next-prefix-32 | 32 / keys | 1 | 122,863 | 37,589 | 3,839.47 | 1,174.66 |
| set | retained | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 125,323 | 40,049 | 3,916.34 | 1,251.53 |
| set | retained | 100 | union-half-overlap | 100 / keys | 1 | 2,996,342 | 2,908,594 | 29,963.42 | 29,085.94 |
| set | retained | 100 | union-half-overlap-bounded | 200 / keys | 2 | 3,762,995 | 3,591,471 | 18,814.97 | 17,957.35 |
| set | retained | 10,000 | all-false-first | 1 / keys | 1 | 190,797 | 105,523 | 190,797 | 105,523 |
| set | retained | 10,000 | all-true-full | 10,000 / keys | 1 | 6,692,425 | 6,607,151 | 669.24 | 660.72 |
| set | retained | 10,000 | any-first | 1 / keys | 1 | 190,779 | 105,505 | 190,779 | 105,505 |
| set | retained | 10,000 | any-miss | 10,000 / keys | 1 | 6,692,405 | 6,607,131 | 669.24 | 660.71 |
| set | retained | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 126,289,763 | 125,432,154 | 12,628.98 | 12,543.22 |
| set | retained | 10,000 | clear-prefix-32 | 32 / keys | 1 | 1,103,287 | 1,017,525 | 34,477.72 | 31,797.66 |
| set | retained | 10,000 | clear-zero | 1 / call | 1 | 91,592 | 6,214 | 91,592 | 6,214 |
| set | retained | 10,000 | contains-hit-32 | 32 / keys | 1 | 401,062 | 315,933 | 12,533.19 | 9,872.91 |
| set | retained | 10,000 | contains-miss-32 | 32 / keys | 1 | 480,755 | 395,626 | 15,023.59 | 12,363.31 |
| set | retained | 10,000 | copied-full | 10,000 / keys | 1 | 200,445,611 | 200,357,950 | 20,044.56 | 20,035.79 |
| set | retained | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 205,406,348 | 204,548,739 | 20,540.63 | 20,454.87 |
| set | retained | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 104,194,876 | 104,107,128 | 10,419.49 | 10,410.71 |
| set | retained | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 159,681,320 | 158,823,700 | 15,968.13 | 15,882.37 |
| set | retained | 10,000 | extend-existing-32 | 32 / keys | 1 | 818,028 | 732,266 | 25,563.38 | 22,883.31 |
| set | retained | 10,000 | extend-new-32 | 32 / keys | 1 | 1,315,259 | 1,229,497 | 41,101.84 | 38,421.78 |
| set | retained | 10,000 | find-first | 1 / keys | 1 | 190,745 | 105,471 | 190,745 | 105,471 |
| set | retained | 10,000 | find-last | 10,000 / keys | 1 | 6,672,286 | 6,587,012 | 667.23 | 658.70 |
| set | retained | 10,000 | find-miss | 10,000 / keys | 1 | 6,672,374 | 6,587,100 | 667.24 | 658.71 |
| set | retained | 10,000 | first | 1 / call | 1 | 191,146 | 105,872 | 191,146 | 105,872 |
| set | retained | 10,000 | fold-full | 10,000 / keys | 1 | 6,661,589 | 6,576,315 | 666.16 | 657.63 |
| set | retained | 10,000 | for-each-full | 10,000 / keys | 1 | 6,721,680 | 6,636,406 | 672.17 | 663.64 |
| set | retained | 10,000 | from-iter-full | 10,000 / keys | 1 | 189,715,584 | 189,627,923 | 18,971.56 | 18,962.79 |
| set | retained | 10,000 | get-hit-32 | 32 / keys | 1 | 401,031 | 315,902 | 12,532.22 | 9,871.94 |
| set | retained | 10,000 | get-miss-32 | 32 / keys | 1 | 480,020 | 394,891 | 15,000.62 | 12,340.34 |
| set | retained | 10,000 | insert-existing-32 | 32 / keys | 1 | 821,671 | 736,054 | 25,677.22 | 23,001.69 |
| set | retained | 10,000 | insert-new-32 | 32 / keys | 1 | 1,316,437 | 1,230,820 | 41,138.66 | 38,463.12 |
| set | retained | 10,000 | insert-new-one | 1 / keys | 1 | 509,558 | 423,796 | 509,558 | 423,796 |
| set | retained | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 104,136,331 | 104,048,583 | 10,413.63 | 10,404.86 |
| set | retained | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 159,501,868 | 158,644,248 | 15,950.19 | 15,864.42 |
| set | retained | 10,000 | is-empty | 1 / call | 1 | 95,257 | 10,367 | 95,257 | 10,367 |
| set | retained | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 456,074 | 370,800 | 14,252.31 | 11,587.50 |
| set | retained | 10,000 | iter-full | 10,000 / keys | 1 | 6,782,266 | 6,696,992 | 678.23 | 669.70 |
| set | retained | 10,000 | iter-prefix-32 | 32 / keys | 1 | 284,987 | 199,713 | 8,905.84 | 6,241.03 |
| set | retained | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 487,041 | 401,767 | 15,220.03 | 12,555.22 |
| set | retained | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 7,102,288 | 7,017,014 | 710.23 | 701.70 |
| set | retained | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 478,118 | 392,844 | 14,941.19 | 12,276.38 |
| set | retained | 10,000 | last | 1 / call | 1 | 382,532 | 297,258 | 382,532 | 297,258 |
| set | retained | 10,000 | len | 1 / call | 1 | 95,266 | 10,376 | 95,266 | 10,376 |
| set | retained | 10,000 | new-empty | 1 / call | 1 | 254,564 | 167,301 | 254,564 | 167,301 |
| set | retained | 10,000 | pop-first-32 | 32 / keys | 1 | 2,572,878 | 2,487,116 | 80,402.44 | 77,722.38 |
| set | retained | 10,000 | pop-last-32 | 32 / keys | 1 | 2,663,982 | 2,578,220 | 83,249.44 | 80,569.38 |
| set | retained | 10,000 | populate | 10,000 / entry | 20 | 184,237,190 | 182,522,972 | 18,423.72 | 18,252.30 |
| set | retained | 10,000 | range-empty | 1 / call | 1 | 355,693 | 270,419 | 355,693 | 270,419 |
| set | retained | 10,000 | range-middle-32 | 32 / keys | 1 | 455,789 | 370,515 | 14,243.41 | 11,578.59 |
| set | retained | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 482,495 | 397,221 | 15,077.97 | 12,413.16 |
| set | retained | 10,000 | read-page-middle-32 | 32 / keys | 1 | 455,399 | 370,125 | 14,231.22 | 11,566.41 |
| set | retained | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 482,055 | 396,781 | 15,064.22 | 12,399.41 |
| set | retained | 10,000 | read-page-zero | 1 / call | 1 | 90,943 | 6,053 | 90,943 | 6,053 |
| set | retained | 10,000 | remove-miss-32 | 32 / keys | 1 | 1,243,896 | 1,158,279 | 38,871.75 | 36,196.22 |
| set | retained | 10,000 | remove-present-32 | 32 / keys | 1 | 2,574,362 | 2,488,745 | 80,448.81 | 77,773.28 |
| set | retained | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 449,546,280 | 448,688,671 | 44,954.63 | 44,868.87 |
| set | retained | 10,000 | take-miss-32 | 32 / keys | 1 | 1,243,468 | 1,157,851 | 38,858.38 | 36,182.84 |
| set | retained | 10,000 | take-present-32 | 32 / keys | 1 | 2,582,966 | 2,497,349 | 80,717.69 | 78,042.16 |
| set | retained | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 816,225 | 730,463 | 25,507.03 | 22,826.97 |
| set | retained | 10,000 | try-extend-new-32 | 32 / keys | 1 | 1,309,356 | 1,223,594 | 40,917.38 | 38,237.31 |
| set | retained | 10,000 | try-fold-full | 10,000 / keys | 1 | 14,412,042 | 14,326,768 | 1,441.20 | 1,432.68 |
| set | retained | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 284,184 | 198,910 | 8,880.75 | 6,215.94 |
| set | retained | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 476,959 | 391,685 | 14,904.97 | 12,240.16 |
| set | retained | 10,000 | union-half-overlap | 10,000 / keys | 1 | 305,242,191 | 305,154,443 | 30,524.22 | 30,515.44 |
| set | retained | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 385,789,638 | 384,074,398 | 19,289.48 | 19,203.72 |
| set | retained | 100,000 | all-false-first | 1 / keys | 1 | 193,994 | 108,720 | 193,994 | 108,720 |
| set | retained | 100,000 | all-true-full | 100,000 / keys | 1 | 65,580,008 | 65,494,734 | 655.80 | 654.95 |
| set | retained | 100,000 | any-first | 1 / keys | 1 | 193,976 | 108,702 | 193,976 | 108,702 |
| set | retained | 100,000 | any-miss | 100,000 / keys | 1 | 65,579,988 | 65,494,714 | 655.80 | 654.95 |
| set | retained | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 2,052,174,412 | 2,043,769,747 | 20,521.74 | 20,437.70 |
| set | retained | 100,000 | clear-prefix-32 | 32 / keys | 1 | 1,198,263 | 1,112,501 | 37,445.72 | 34,765.66 |
| set | retained | 100,000 | clear-zero | 1 / call | 1 | 91,592 | 6,214 | 91,592 | 6,214 |
| set | retained | 100,000 | contains-hit-32 | 32 / keys | 1 | 405,627 | 320,498 | 12,675.84 | 10,015.56 |
| set | retained | 100,000 | contains-miss-32 | 32 / keys | 1 | 485,363 | 400,234 | 15,167.59 | 12,507.31 |
| set | retained | 100,000 | copied-full | 100,000 / keys | 1 | 2,036,566,981 | 2,036,479,337 | 20,365.67 | 20,364.79 |
| set | retained | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 2,334,659,397 | 2,326,254,732 | 23,346.59 | 23,262.55 |
| set | retained | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 1,094,431,912 | 1,094,344,164 | 10,944.32 | 10,943.44 |
| set | retained | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 1,876,583,549 | 1,868,178,873 | 18,765.84 | 18,681.79 |
| set | retained | 100,000 | extend-existing-32 | 32 / keys | 1 | 990,581 | 904,819 | 30,955.66 | 28,275.59 |
| set | retained | 100,000 | extend-new-32 | 32 / keys | 1 | 1,478,434 | 1,392,672 | 46,201.06 | 43,521 |
| set | retained | 100,000 | find-first | 1 / keys | 1 | 193,942 | 108,668 | 193,942 | 108,668 |
| set | retained | 100,000 | find-last | 100,000 / keys | 1 | 65,379,869 | 65,294,595 | 653.80 | 652.95 |
| set | retained | 100,000 | find-miss | 100,000 / keys | 1 | 65,379,957 | 65,294,683 | 653.80 | 652.95 |
| set | retained | 100,000 | first | 1 / call | 1 | 194,343 | 109,069 | 194,343 | 109,069 |
| set | retained | 100,000 | fold-full | 100,000 / keys | 1 | 65,279,172 | 65,193,898 | 652.79 | 651.94 |
| set | retained | 100,000 | for-each-full | 100,000 / keys | 1 | 65,879,263 | 65,793,989 | 658.79 | 657.94 |
| set | retained | 100,000 | from-iter-full | 100,000 / keys | 1 | 1,947,859,660 | 1,947,771,999 | 19,478.60 | 19,477.72 |
| set | retained | 100,000 | get-hit-32 | 32 / keys | 1 | 405,596 | 320,467 | 12,674.88 | 10,014.59 |
| set | retained | 100,000 | get-miss-32 | 32 / keys | 1 | 484,628 | 399,499 | 15,144.62 | 12,484.34 |
| set | retained | 100,000 | insert-existing-32 | 32 / keys | 1 | 994,004 | 908,387 | 31,062.62 | 28,387.09 |
| set | retained | 100,000 | insert-new-32 | 32 / keys | 1 | 1,482,433 | 1,396,816 | 46,326.03 | 43,650.50 |
| set | retained | 100,000 | insert-new-one | 1 / keys | 1 | 509,662 | 423,900 | 509,662 | 423,900 |
| set | retained | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 1,094,028,265 | 1,093,940,517 | 10,940.28 | 10,939.41 |
| set | retained | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 1,881,212,460 | 1,872,807,784 | 18,812.12 | 18,728.08 |
| set | retained | 100,000 | is-empty | 1 / call | 1 | 95,257 | 10,367 | 95,257 | 10,367 |
| set | retained | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 532,586 | 447,312 | 16,643.31 | 13,978.50 |
| set | retained | 100,000 | iter-full | 100,000 / keys | 1 | 66,479,849 | 66,394,575 | 664.80 | 663.95 |
| set | retained | 100,000 | iter-prefix-32 | 32 / keys | 1 | 368,603 | 283,329 | 11,518.84 | 8,854.03 |
| set | retained | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 498,569 | 413,295 | 15,580.28 | 12,915.47 |
| set | retained | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 69,657,156 | 69,571,882 | 696.57 | 695.72 |
| set | retained | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 501,483 | 416,209 | 15,671.34 | 13,006.53 |
| set | retained | 100,000 | last | 1 / call | 1 | 402,493 | 317,219 | 402,493 | 317,219 |
| set | retained | 100,000 | len | 1 / call | 1 | 95,266 | 10,376 | 95,266 | 10,376 |
| set | retained | 100,000 | new-empty | 1 / call | 1 | 254,564 | 167,301 | 254,564 | 167,301 |
| set | retained | 100,000 | pop-first-32 | 32 / keys | 1 | 2,783,718 | 2,697,956 | 86,991.19 | 84,311.12 |
| set | retained | 100,000 | pop-last-32 | 32 / keys | 1 | 3,288,232 | 3,202,470 | 102,757.25 | 100,077.19 |
| set | retained | 100,000 | populate | 100,000 / entry | 196 | 2,974,922,404 | 2,958,121,828 | 29,749.22 | 29,581.22 |
| set | retained | 100,000 | range-empty | 1 / call | 1 | 355,361 | 270,087 | 355,361 | 270,087 |
| set | retained | 100,000 | range-middle-32 | 32 / keys | 1 | 539,581 | 454,307 | 16,861.91 | 14,197.09 |
| set | retained | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 587,646 | 502,372 | 18,363.94 | 15,699.12 |
| set | retained | 100,000 | read-page-middle-32 | 32 / keys | 1 | 539,117 | 453,843 | 16,847.41 | 14,182.59 |
| set | retained | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 587,265 | 501,991 | 18,352.03 | 15,687.22 |
| set | retained | 100,000 | read-page-zero | 1 / call | 1 | 90,943 | 6,053 | 90,943 | 6,053 |
| set | retained | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,223,192 | 1,137,575 | 38,224.75 | 35,549.22 |
| set | retained | 100,000 | remove-present-32 | 32 / keys | 1 | 2,789,725 | 2,704,108 | 87,178.91 | 84,503.38 |
| set | retained | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 5,115,917,628 | 5,107,512,963 | 51,159.18 | 51,075.13 |
| set | retained | 100,000 | take-miss-32 | 32 / keys | 1 | 1,222,764 | 1,137,147 | 38,211.38 | 35,535.84 |
| set | retained | 100,000 | take-present-32 | 32 / keys | 1 | 2,798,313 | 2,712,696 | 87,447.28 | 84,771.75 |
| set | retained | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 989,322 | 903,560 | 30,916.31 | 28,236.25 |
| set | retained | 100,000 | try-extend-new-32 | 32 / keys | 1 | 1,478,147 | 1,392,385 | 46,192.09 | 43,512.03 |
| set | retained | 100,000 | try-fold-full | 100,000 / keys | 1 | 142,779,625 | 142,694,351 | 1,427.80 | 1,426.94 |
| set | retained | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 367,800 | 282,526 | 11,493.75 | 8,828.94 |
| set | retained | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 500,324 | 415,050 | 15,635.12 | 12,970.31 |
| set | retained | 100,000 | union-half-overlap | 100,000 / keys | 1 | 3,178,001,720 | 3,177,913,972 | 31,780.02 | 31,779.14 |
| set | retained | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 4,165,246,266 | 4,148,436,914 | 20,826.23 | 20,742.18 |
| set | stable | 100 | all-false-first | 1 / keys | 1 | 199,453 | 113,840 | 199,453 | 113,840 |
| set | stable | 100 | all-true-full | 100 / keys | 1 | 254,963 | 169,350 | 2,549.63 | 1,693.50 |
| set | stable | 100 | any-first | 1 / keys | 1 | 199,435 | 113,822 | 199,435 | 113,822 |
| set | stable | 100 | any-miss | 100 / keys | 1 | 254,943 | 169,330 | 2,549.43 | 1,693.30 |
| set | stable | 100 | clear-full-bounded | 100 / keys | 1 | 1,300,528 | 1,214,427 | 13,005.28 | 12,144.27 |
| set | stable | 100 | clear-prefix-32 | 32 / keys | 1 | 764,430 | 678,329 | 23,888.44 | 21,197.78 |
| set | stable | 100 | clear-zero | 1 / call | 1 | 92,521 | 6,921 | 92,521 | 6,921 |
| set | stable | 100 | contains-hit-32 | 32 / keys | 1 | 427,905 | 342,312 | 13,372.03 | 10,697.25 |
| set | stable | 100 | contains-miss-32 | 32 / keys | 1 | 425,741 | 340,148 | 13,304.41 | 10,629.62 |
| set | stable | 100 | copied-full | 100 / keys | 1 | 2,385,540 | 2,297,545 | 23,855.40 | 22,975.45 |
| set | stable | 100 | copy-into-full-bounded | 100 / keys | 1 | 2,291,237 | 2,205,136 | 22,912.37 | 22,051.36 |
| set | stable | 100 | difference-half-overlap | 100 / keys | 1 | 1,580,870 | 1,492,761 | 15,808.70 | 14,927.61 |
| set | stable | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 2,269,517 | 2,183,416 | 22,695.17 | 21,834.16 |
| set | stable | 100 | extend-existing-32 | 32 / keys | 1 | 797,431 | 711,464 | 24,919.72 | 22,233.25 |
| set | stable | 100 | extend-new-32 | 32 / keys | 1 | 970,134 | 884,167 | 30,316.69 | 27,630.22 |
| set | stable | 100 | find-first | 1 / keys | 1 | 199,401 | 113,788 | 199,401 | 113,788 |
| set | stable | 100 | find-last | 100 / keys | 1 | 254,624 | 169,011 | 2,546.24 | 1,690.11 |
| set | stable | 100 | find-miss | 100 / keys | 1 | 254,712 | 169,099 | 2,547.12 | 1,690.99 |
| set | stable | 100 | first | 1 / call | 1 | 199,802 | 114,189 | 199,802 | 114,189 |
| set | stable | 100 | fold-full | 100 / keys | 1 | 253,947 | 168,334 | 2,539.47 | 1,683.34 |
| set | stable | 100 | for-each-full | 100 / keys | 1 | 254,638 | 169,025 | 2,546.38 | 1,690.25 |
| set | stable | 100 | from-iter-full | 100 / keys | 1 | 2,268,192 | 2,180,192 | 22,681.92 | 21,801.92 |
| set | stable | 100 | get-hit-32 | 32 / keys | 1 | 427,554 | 341,961 | 13,361.06 | 10,686.28 |
| set | stable | 100 | get-miss-32 | 32 / keys | 1 | 424,686 | 339,093 | 13,271.44 | 10,596.66 |
| set | stable | 100 | insert-existing-32 | 32 / keys | 1 | 802,498 | 716,417 | 25,078.06 | 22,388.03 |
| set | stable | 100 | insert-new-32 | 32 / keys | 1 | 974,088 | 888,007 | 30,440.25 | 27,750.22 |
| set | stable | 100 | insert-new-one | 1 / keys | 1 | 356,486 | 270,385 | 356,486 | 270,385 |
| set | stable | 100 | intersection-half-overlap | 100 / keys | 1 | 1,586,783 | 1,498,674 | 15,867.83 | 14,986.74 |
| set | stable | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 2,260,461 | 2,174,360 | 22,604.61 | 21,743.60 |
| set | stable | 100 | is-empty | 1 / call | 1 | 95,997 | 10,885 | 95,997 | 10,885 |
| set | stable | 100 | iter-from-75pct-32 | 25 / keys | 1 | 210,999 | 125,386 | 8,439.96 | 5,015.44 |
| set | stable | 100 | iter-full | 100 / keys | 1 | 255,824 | 170,211 | 2,558.24 | 1,702.11 |
| set | stable | 100 | iter-prefix-32 | 32 / keys | 1 | 214,127 | 128,514 | 6,691.47 | 4,016.06 |
| set | stable | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 221,626 | 136,013 | 6,925.81 | 4,250.41 |
| set | stable | 100 | iter-reverse-full | 100 / keys | 1 | 262,629 | 177,016 | 2,626.29 | 1,770.16 |
| set | stable | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 216,721 | 131,108 | 6,772.53 | 4,097.12 |
| set | stable | 100 | last | 1 / call | 1 | 123,584 | 37,971 | 123,584 | 37,971 |
| set | stable | 100 | len | 1 / call | 1 | 96,006 | 10,894 | 96,006 | 10,894 |
| set | stable | 100 | new-empty | 1 / call | 1 | 408,104 | 320,619 | 408,104 | 320,619 |
| set | stable | 100 | pop-first-32 | 32 / keys | 1 | 2,682,593 | 2,596,492 | 83,831.03 | 81,140.38 |
| set | stable | 100 | pop-last-32 | 32 / keys | 1 | 2,677,580 | 2,591,479 | 83,674.38 | 80,983.72 |
| set | stable | 100 | populate | 100 / entry | 1 | 2,104,079 | 2,018,144 | 21,040.79 | 20,181.44 |
| set | stable | 100 | range-empty | 1 / call | 1 | 119,450 | 33,837 | 119,450 | 33,837 |
| set | stable | 100 | range-middle-32 | 32 / keys | 1 | 226,797 | 141,184 | 7,087.41 | 4,412 |
| set | stable | 100 | range-reverse-middle-32 | 32 / keys | 1 | 232,670 | 147,057 | 7,270.94 | 4,595.53 |
| set | stable | 100 | read-page-middle-32 | 32 / keys | 1 | 226,357 | 140,744 | 7,073.66 | 4,398.25 |
| set | stable | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 232,884 | 147,271 | 7,277.62 | 4,602.22 |
| set | stable | 100 | read-page-zero | 1 / call | 1 | 91,803 | 6,691 | 91,803 | 6,691 |
| set | stable | 100 | remove-miss-32 | 32 / keys | 1 | 929,617 | 843,536 | 29,050.53 | 26,360.50 |
| set | stable | 100 | remove-present-32 | 32 / keys | 1 | 2,675,830 | 2,589,749 | 83,619.69 | 80,929.66 |
| set | stable | 100 | retain-even-full-bounded | 100 / keys | 1 | 3,946,048 | 3,859,947 | 39,460.48 | 38,599.47 |
| set | stable | 100 | take-miss-32 | 32 / keys | 1 | 929,093 | 843,012 | 29,034.16 | 26,344.12 |
| set | stable | 100 | take-present-32 | 32 / keys | 1 | 2,684,434 | 2,598,353 | 83,888.56 | 81,198.53 |
| set | stable | 100 | try-extend-existing-32 | 32 / keys | 1 | 797,269 | 711,302 | 24,914.66 | 22,228.19 |
| set | stable | 100 | try-extend-new-32 | 32 / keys | 1 | 969,972 | 884,005 | 30,311.62 | 27,625.16 |
| set | stable | 100 | try-fold-full | 100 / keys | 1 | 331,900 | 246,287 | 3,319 | 2,462.87 |
| set | stable | 100 | try-next-prefix-32 | 32 / keys | 1 | 213,324 | 127,711 | 6,666.38 | 3,990.97 |
| set | stable | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 215,784 | 130,171 | 6,743.25 | 4,067.84 |
| set | stable | 100 | union-half-overlap | 100 / keys | 1 | 3,677,716 | 3,589,607 | 36,777.16 | 35,896.07 |
| set | stable | 100 | union-half-overlap-bounded | 200 / keys | 2 | 4,659,266 | 4,487,064 | 23,296.33 | 22,435.32 |
| set | stable | 10,000 | all-false-first | 1 / keys | 1 | 204,196 | 118,583 | 204,196 | 118,583 |
| set | stable | 10,000 | all-true-full | 10,000 / keys | 1 | 7,126,429 | 7,040,816 | 712.64 | 704.08 |
| set | stable | 10,000 | any-first | 1 / keys | 1 | 204,178 | 118,565 | 204,178 | 118,565 |
| set | stable | 10,000 | any-miss | 10,000 / keys | 1 | 7,126,409 | 7,040,796 | 712.64 | 704.08 |
| set | stable | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 137,903,173 | 137,042,163 | 13,790.32 | 13,704.22 |
| set | stable | 10,000 | clear-prefix-32 | 32 / keys | 1 | 1,324,614 | 1,238,513 | 41,394.19 | 38,703.53 |
| set | stable | 10,000 | clear-zero | 1 / call | 1 | 92,866 | 7,152 | 92,866 | 7,152 |
| set | stable | 10,000 | contains-hit-32 | 32 / keys | 1 | 733,761 | 648,282 | 22,930.03 | 20,258.81 |
| set | stable | 10,000 | contains-miss-32 | 32 / keys | 1 | 733,454 | 647,975 | 22,920.44 | 20,249.22 |
| set | stable | 10,000 | copied-full | 10,000 / keys | 1 | 270,029,493 | 269,941,493 | 27,002.95 | 26,994.15 |
| set | stable | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 273,845,017 | 272,984,007 | 27,384.50 | 27,298.40 |
| set | stable | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 135,829,204 | 135,741,095 | 13,582.92 | 13,574.11 |
| set | stable | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 266,753,184 | 265,892,174 | 26,675.32 | 26,589.22 |
| set | stable | 10,000 | extend-existing-32 | 32 / keys | 1 | 1,227,067 | 1,140,966 | 38,345.84 | 35,655.19 |
| set | stable | 10,000 | extend-new-32 | 32 / keys | 1 | 1,726,585 | 1,640,484 | 53,955.78 | 51,265.12 |
| set | stable | 10,000 | find-first | 1 / keys | 1 | 204,144 | 118,531 | 204,144 | 118,531 |
| set | stable | 10,000 | find-last | 10,000 / keys | 1 | 7,106,290 | 7,020,677 | 710.63 | 702.07 |
| set | stable | 10,000 | find-miss | 10,000 / keys | 1 | 7,106,378 | 7,020,765 | 710.64 | 702.08 |
| set | stable | 10,000 | first | 1 / call | 1 | 204,545 | 118,932 | 204,545 | 118,932 |
| set | stable | 10,000 | fold-full | 10,000 / keys | 1 | 7,095,593 | 7,009,980 | 709.56 | 701.00 |
| set | stable | 10,000 | for-each-full | 10,000 / keys | 1 | 7,155,684 | 7,070,071 | 715.57 | 707.01 |
| set | stable | 10,000 | from-iter-full | 10,000 / keys | 1 | 258,953,567 | 258,865,567 | 25,895.36 | 25,886.56 |
| set | stable | 10,000 | get-hit-32 | 32 / keys | 1 | 733,730 | 648,251 | 22,929.06 | 20,257.84 |
| set | stable | 10,000 | get-miss-32 | 32 / keys | 1 | 732,719 | 647,240 | 22,897.47 | 20,226.25 |
| set | stable | 10,000 | insert-existing-32 | 32 / keys | 1 | 1,230,721 | 1,144,754 | 38,460.03 | 35,773.56 |
| set | stable | 10,000 | insert-new-32 | 32 / keys | 1 | 1,727,774 | 1,641,807 | 53,992.94 | 51,306.47 |
| set | stable | 10,000 | insert-new-one | 1 / keys | 1 | 363,028 | 276,927 | 363,028 | 276,927 |
| set | stable | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 135,770,659 | 135,682,550 | 13,577.07 | 13,568.25 |
| set | stable | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 266,573,288 | 265,712,278 | 26,657.33 | 26,571.23 |
| set | stable | 10,000 | is-empty | 1 / call | 1 | 96,342 | 11,116 | 96,342 | 11,116 |
| set | stable | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 151,039 | 65,426 | 4,719.97 | 2,044.56 |
| set | stable | 10,000 | iter-full | 10,000 / keys | 1 | 7,216,270 | 7,130,657 | 721.63 | 713.07 |
| set | stable | 10,000 | iter-prefix-32 | 32 / keys | 1 | 219,169 | 133,556 | 6,849.03 | 4,173.62 |
| set | stable | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 182,006 | 96,393 | 5,687.69 | 3,012.28 |
| set | stable | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 7,550,240 | 7,464,627 | 755.02 | 746.46 |
| set | stable | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 172,300 | 86,687 | 5,384.38 | 2,708.97 |
| set | stable | 10,000 | last | 1 / call | 1 | 155,931 | 70,318 | 155,931 | 70,318 |
| set | stable | 10,000 | len | 1 / call | 1 | 96,351 | 11,125 | 96,351 | 11,125 |
| set | stable | 10,000 | new-empty | 1 / call | 1 | 408,104 | 320,505 | 408,104 | 320,505 |
| set | stable | 10,000 | pop-first-32 | 32 / keys | 1 | 3,022,368 | 2,936,267 | 94,449 | 91,758.34 |
| set | stable | 10,000 | pop-last-32 | 32 / keys | 1 | 3,113,978 | 3,027,877 | 97,311.81 | 94,621.16 |
| set | stable | 10,000 | populate | 10,000 / entry | 20 | 253,387,493 | 251,668,783 | 25,338.75 | 25,166.88 |
| set | stable | 10,000 | range-empty | 1 / call | 1 | 129,092 | 43,479 | 129,092 | 43,479 |
| set | stable | 10,000 | range-middle-32 | 32 / keys | 1 | 150,754 | 65,141 | 4,711.06 | 2,035.66 |
| set | stable | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 177,226 | 91,613 | 5,538.31 | 2,862.91 |
| set | stable | 10,000 | read-page-middle-32 | 32 / keys | 1 | 150,130 | 64,517 | 4,691.56 | 2,016.16 |
| set | stable | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 176,786 | 91,173 | 5,524.56 | 2,849.16 |
| set | stable | 10,000 | read-page-zero | 1 / call | 1 | 92,028 | 6,802 | 92,028 | 6,802 |
| set | stable | 10,000 | remove-miss-32 | 32 / keys | 1 | 1,495,922 | 1,409,955 | 46,747.56 | 44,061.09 |
| set | stable | 10,000 | remove-present-32 | 32 / keys | 1 | 3,023,863 | 2,937,896 | 94,495.72 | 91,809.25 |
| set | stable | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 504,617,279 | 503,756,269 | 50,461.73 | 50,375.63 |
| set | stable | 10,000 | take-miss-32 | 32 / keys | 1 | 1,495,494 | 1,409,527 | 46,734.19 | 44,047.72 |
| set | stable | 10,000 | take-present-32 | 32 / keys | 1 | 3,032,467 | 2,946,500 | 94,764.59 | 92,078.12 |
| set | stable | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 1,225,264 | 1,139,163 | 38,289.50 | 35,598.84 |
| set | stable | 10,000 | try-extend-new-32 | 32 / keys | 1 | 1,720,682 | 1,634,581 | 53,771.31 | 51,080.66 |
| set | stable | 10,000 | try-fold-full | 10,000 / keys | 1 | 14,846,046 | 14,760,433 | 1,484.60 | 1,476.04 |
| set | stable | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 218,366 | 132,753 | 6,823.94 | 4,148.53 |
| set | stable | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 171,141 | 85,528 | 5,348.16 | 2,672.75 |
| set | stable | 10,000 | union-half-overlap | 10,000 / keys | 1 | 413,605,004 | 413,516,895 | 41,360.50 | 41,351.69 |
| set | stable | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 531,934,200 | 530,212,180 | 26,596.71 | 26,510.61 |
| set | stable | 100,000 | all-false-first | 1 / keys | 1 | 207,393 | 121,780 | 207,393 | 121,780 |
| set | stable | 100,000 | all-true-full | 100,000 / keys | 1 | 69,145,229 | 69,059,616 | 691.45 | 690.60 |
| set | stable | 100,000 | any-first | 1 / keys | 1 | 207,375 | 121,762 | 207,375 | 121,762 |
| set | stable | 100,000 | any-miss | 100,000 / keys | 1 | 69,145,209 | 69,059,596 | 691.45 | 690.60 |
| set | stable | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 2,181,453,919 | 2,173,016,021 | 21,814.54 | 21,730.16 |
| set | stable | 100,000 | clear-prefix-32 | 32 / keys | 1 | 1,395,621 | 1,309,520 | 43,613.16 | 40,922.50 |
| set | stable | 100,000 | clear-zero | 1 / call | 1 | 92,866 | 7,152 | 92,866 | 7,152 |
| set | stable | 100,000 | contains-hit-32 | 32 / keys | 1 | 818,326 | 732,847 | 25,572.69 | 22,901.47 |
| set | stable | 100,000 | contains-miss-32 | 32 / keys | 1 | 738,062 | 652,583 | 23,064.44 | 20,393.22 |
| set | stable | 100,000 | copied-full | 100,000 / keys | 1 | 2,797,792,668 | 2,797,704,663 | 27,977.93 | 27,977.05 |
| set | stable | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 2,839,311,809 | 2,830,873,911 | 28,393.12 | 28,308.74 |
| set | stable | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 1,475,655,557 | 1,475,567,448 | 14,756.56 | 14,755.67 |
| set | stable | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 2,766,303,539 | 2,757,865,641 | 27,663.04 | 27,578.66 |
| set | stable | 100,000 | extend-existing-32 | 32 / keys | 1 | 1,399,620 | 1,313,519 | 43,738.12 | 41,047.47 |
| set | stable | 100,000 | extend-new-32 | 32 / keys | 1 | 1,889,760 | 1,803,659 | 59,055 | 56,364.34 |
| set | stable | 100,000 | find-first | 1 / keys | 1 | 207,341 | 121,728 | 207,341 | 121,728 |
| set | stable | 100,000 | find-last | 100,000 / keys | 1 | 68,945,090 | 68,859,477 | 689.45 | 688.59 |
| set | stable | 100,000 | find-miss | 100,000 / keys | 1 | 68,945,178 | 68,859,565 | 689.45 | 688.60 |
| set | stable | 100,000 | first | 1 / call | 1 | 207,742 | 122,129 | 207,742 | 122,129 |
| set | stable | 100,000 | fold-full | 100,000 / keys | 1 | 68,844,393 | 68,758,780 | 688.44 | 687.59 |
| set | stable | 100,000 | for-each-full | 100,000 / keys | 1 | 69,444,484 | 69,358,871 | 694.44 | 693.59 |
| set | stable | 100,000 | from-iter-full | 100,000 / keys | 1 | 2,705,608,209 | 2,705,520,209 | 27,056.08 | 27,055.20 |
| set | stable | 100,000 | get-hit-32 | 32 / keys | 1 | 818,295 | 732,816 | 25,571.72 | 22,900.50 |
| set | stable | 100,000 | get-miss-32 | 32 / keys | 1 | 737,327 | 651,848 | 23,041.47 | 20,370.25 |
| set | stable | 100,000 | insert-existing-32 | 32 / keys | 1 | 1,403,054 | 1,317,087 | 43,845.44 | 41,158.97 |
| set | stable | 100,000 | insert-new-32 | 32 / keys | 1 | 1,893,770 | 1,807,803 | 59,180.31 | 56,493.84 |
| set | stable | 100,000 | insert-new-one | 1 / keys | 1 | 363,132 | 277,031 | 363,132 | 277,031 |
| set | stable | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 1,475,251,910 | 1,475,163,801 | 14,752.52 | 14,751.64 |
| set | stable | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 2,770,848,574 | 2,762,410,676 | 27,708.49 | 27,624.11 |
| set | stable | 100,000 | is-empty | 1 / call | 1 | 96,342 | 11,116 | 96,342 | 11,116 |
| set | stable | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 147,551 | 61,938 | 4,610.97 | 1,935.56 |
| set | stable | 100,000 | iter-full | 100,000 / keys | 1 | 70,045,070 | 69,959,457 | 700.45 | 699.59 |
| set | stable | 100,000 | iter-prefix-32 | 32 / keys | 1 | 222,785 | 137,172 | 6,962.03 | 4,286.62 |
| set | stable | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 192,018 | 106,405 | 6,000.56 | 3,325.16 |
| set | stable | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 73,371,585 | 73,285,972 | 733.72 | 732.86 |
| set | stable | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 194,932 | 109,319 | 6,091.62 | 3,416.22 |
| set | stable | 100,000 | last | 1 / call | 1 | 175,159 | 89,546 | 175,159 | 89,546 |
| set | stable | 100,000 | len | 1 / call | 1 | 96,351 | 11,125 | 96,351 | 11,125 |
| set | stable | 100,000 | new-empty | 1 / call | 1 | 408,104 | 320,505 | 408,104 | 320,505 |
| set | stable | 100,000 | pop-first-32 | 32 / keys | 1 | 3,224,437 | 3,138,336 | 100,763.66 | 98,073 |
| set | stable | 100,000 | pop-last-32 | 32 / keys | 1 | 3,756,539 | 3,670,438 | 117,391.84 | 114,701.19 |
| set | stable | 100,000 | populate | 100,000 / entry | 196 | 3,760,484,825 | 3,743,641,037 | 37,604.85 | 37,436.41 |
| set | stable | 100,000 | range-empty | 1 / call | 1 | 128,760 | 43,147 | 128,760 | 43,147 |
| set | stable | 100,000 | range-middle-32 | 32 / keys | 1 | 154,546 | 68,933 | 4,829.56 | 2,154.16 |
| set | stable | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 200,918 | 115,305 | 6,278.69 | 3,603.28 |
| set | stable | 100,000 | read-page-middle-32 | 32 / keys | 1 | 153,848 | 68,235 | 4,807.75 | 2,132.34 |
| set | stable | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 200,495 | 114,882 | 6,265.47 | 3,590.06 |
| set | stable | 100,000 | read-page-zero | 1 / call | 1 | 92,028 | 6,802 | 92,028 | 6,802 |
| set | stable | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,475,218 | 1,389,251 | 46,100.56 | 43,414.09 |
| set | stable | 100,000 | remove-present-32 | 32 / keys | 1 | 3,230,455 | 3,144,488 | 100,951.72 | 98,265.25 |
| set | stable | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 5,672,970,598 | 5,664,532,700 | 56,729.71 | 56,645.33 |
| set | stable | 100,000 | take-miss-32 | 32 / keys | 1 | 1,474,790 | 1,388,823 | 46,087.19 | 43,400.72 |
| set | stable | 100,000 | take-present-32 | 32 / keys | 1 | 3,239,043 | 3,153,076 | 101,220.09 | 98,533.62 |
| set | stable | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 1,398,361 | 1,312,260 | 43,698.78 | 41,008.12 |
| set | stable | 100,000 | try-extend-new-32 | 32 / keys | 1 | 1,889,473 | 1,803,372 | 59,046.03 | 56,355.38 |
| set | stable | 100,000 | try-fold-full | 100,000 / keys | 1 | 146,344,846 | 146,259,233 | 1,463.45 | 1,462.59 |
| set | stable | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 221,982 | 136,369 | 6,936.94 | 4,261.53 |
| set | stable | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 193,773 | 108,160 | 6,055.41 | 3,380 |
| set | stable | 100,000 | union-half-overlap | 100,000 / keys | 1 | 4,378,314,195 | 4,378,226,086 | 43,783.14 | 43,782.26 |
| set | stable | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 5,494,039,038 | 5,477,163,242 | 27,470.20 | 27,385.82 |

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
- Archived raw-file SHA-256: `44421cb2cc889148c7a3f945b87dd838d7dff39b0820baa178835a4478918fca` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [append-log-retained](artifacts/append-log-retained.wasm) | 1,031,291 | `414d5aaf2b4df656af7762d08ec5924aa713cad50b3b9ad30c05655c55977bff` |
| [append-log-stable](artifacts/append-log-stable.wasm) | 1,031,336 | `c47353f1521e86b17cc401d5311e8db5387de424e754a2df3b5f6706de9afd26` |
| [blob-retained](artifacts/blob-retained.wasm) | 983,838 | `e934a3b11510753791eb4b074449a65529f6eb699da25142a8723749d98eeaa7` |
| [blob-stable](artifacts/blob-stable.wasm) | 983,862 | `bd81a1481df4211bfcb7717bac960520b65c323b209dfae92b8ae179c76a8567` |
| [bloom-filter-retained](artifacts/bloom-filter-retained.wasm) | 1,027,254 | `75e3fcd8a7f2e671a87084a64b42bfc8b2dbe7d0489aa04eddc7b220b5c5f168` |
| [bloom-filter-stable](artifacts/bloom-filter-stable.wasm) | 1,027,179 | `344548420a39f9b43ca377dbe4e3c2bc9ee21a2c114a8dba8febc76d604eb81b` |
| [cell-retained](artifacts/cell-retained.wasm) | 982,924 | `e4897df79efbaf01de33e927f0beefa9bc6d8153a160f925ebf312e5b0c2111f` |
| [cell-stable](artifacts/cell-stable.wasm) | 982,969 | `076a348685bf9911426c14e5de6ba87b73b236f20bbabe6183c6dea6dc610d9f` |
| [deque-retained](artifacts/deque-retained.wasm) | 1,031,059 | `32a2bc6246a3167902a5683ea23368b5dfdd226bbd8348488692e6f0b5e38dab` |
| [deque-stable](artifacts/deque-stable.wasm) | 1,031,104 | `26f64899852d8df4f658ae016799447ddd64befe7638a4910286f192060be372` |
| [hash-map-retained](artifacts/hash-map-retained.wasm) | 1,090,183 | `27180e50f227e0b280c462fb37125ad80cd457d035608490a0f84870ae72de04` |
| [hash-map-stable](artifacts/hash-map-stable.wasm) | 1,090,236 | `9d89ca0b300845f61d68451deafbe7f50e2cae068ed11a05ef84535b1522c72a` |
| [hash-set-retained](artifacts/hash-set-retained.wasm) | 1,072,314 | `0a5290927a82365dd88b66562e771e3a0ecaeb6a640ecc548073863bb082fbe8` |
| [hash-set-stable](artifacts/hash-set-stable.wasm) | 1,072,367 | `117cf291ac92b25c61b128a787b8b5f860240e20d56e9063357fd92396c7c1a0` |
| [history-ring-retained](artifacts/history-ring-retained.wasm) | 1,027,810 | `147cde89187e0104c0f4f987490009d29ebe2b9591bb3a26efb587e05cd74171` |
| [history-ring-stable](artifacts/history-ring-stable.wasm) | 1,027,855 | `67f9d0e0021628fcc30844d5001603b07b8303dc866d0bac1fa9dae6a1f924f6` |
| [map-retained](artifacts/map-retained.wasm) | 1,261,762 | `e5d5defb2befd890cbc1716d06220d2d33206a8f4daf8e85d3b5409b7c487d5c` |
| [map-stable](artifacts/map-stable.wasm) | 1,260,754 | `0191e9b673a2e2caa9c4eeab9e8cf8fbb0c4ce3e6399b2129c92ef2a2b89f962` |
| [node-store-retained](artifacts/node-store-retained.wasm) | 1,093,273 | `cc5963e2696ab57de535239a0421ad1af37d6761045486164f1d780eefed2b60` |
| [node-store-stable](artifacts/node-store-stable.wasm) | 1,093,328 | `5406b583ef475e8013b99bad3e405649a4b17dd417ce038011a7207b5e738016` |
| [radix-map-retained](artifacts/radix-map-retained.wasm) | 1,081,072 | `e6d47b1d8abc242d9481d0c2319678b83c8209e858937517f531cf32e44ff9e4` |
| [radix-map-stable](artifacts/radix-map-stable.wasm) | 1,081,125 | `6c0d40810996b8c386e3ac9084f72475badfa0bba969755ebef35d30e7bf0a7a` |
| [rtree-retained](artifacts/rtree-retained.wasm) | 1,010,401 | `2163b6786ed512788231d8d28b27b7524304547eef3884c8b818a884873548ef` |
| [rtree-stable](artifacts/rtree-stable.wasm) | 1,010,425 | `d41c36cb76bea6407e4b847f39e3ac3dc40cba007c0c12b36125ee89e375dabb` |
| [set-retained](artifacts/set-retained.wasm) | 1,185,687 | `ee2c38413fe5fe5c6df62358f936d51a5a02783ebd63e3d2b457a240d2367a9d` |
| [set-stable](artifacts/set-stable.wasm) | 1,185,759 | `1868856fa31c2c22d0c444ac31bca2a06c1741832e21665e17558eb04cda42e1` |
